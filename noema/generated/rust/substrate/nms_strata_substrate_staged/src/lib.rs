#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
use nms_strata_kernel_agents::*;
use nms_strata_kernel_aggregates::*;
use nms_strata_kernel_approvals::*;
use nms_strata_kernel_automation::*;
use nms_strata_kernel_canon::*;
use nms_strata_kernel_debug_cyc::*;
use nms_strata_kernel_declared_types::*;
use nms_strata_kernel_definitions::*;
use nms_strata_kernel_expr_cyc::*;
use nms_strata_kernel_holds::*;
use nms_strata_kernel_intent::*;
use nms_strata_kernel_json::*;
use nms_strata_kernel_ledger::*;
use nms_strata_kernel_ledger_policy::*;
use nms_strata_kernel_limits::*;
use nms_strata_kernel_model::*;
use nms_strata_kernel_products::*;
use nms_strata_kernel_read::*;
use nms_strata_kernel_schema::*;
use nms_strata_kernel_scoped::*;
use nms_strata_kernel_segments::*;
use nms_strata_kernel_settings::*;
use nms_strata_kernel_state::*;
use nms_strata_kernel_types::*;
use nms_strata_kernel_ui::*;
use nms_strata_substrate_json_cyc::*;
use nms_strata_substrate_project::*;
use nms_strata_substrate_stages::*;
use nms_strata_types_1::*;
use nms_strata_types_2::*;

#[derive(Clone)]
pub enum __nm_Tstd_Option_a4ec3792 {
C0,
C1(Tstrata_substrate_staged_StagedJob),
}
#[derive(Clone)]
pub struct Tstd_Option_a4ec3792 { pub v: Arc<__nm_Tstd_Option_a4ec3792> }

impl Tstd_Option_a4ec3792 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_a4ec3792 { v: Arc::new(__nm_Tstd_Option_a4ec3792::C0) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_8731ca93 {
pub f_0: Tstrata_substrate_staged_Notice,
pub f_1: Tstrata_substrate_staged_StagedJob,
}

impl Tstd_Tuple2_8731ca93 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_8731ca93 { f_0: Tstrata_substrate_staged_Notice { f_0: Arc::new(String::new()), f_1: Arc::new(String::new()) }, f_1: Tstrata_substrate_staged_StagedJob { f_0: Arc::new(String::new()), f_1: Tstd_Option_dd6e64c0 { v: Arc::new(__nm_Tstd_Option_dd6e64c0::C0) }, f_2: Tstrata_substrate_stages_StagePlan { f_0: Arc::new(Vec::new()), f_1: Tstrata_substrate_product_SegmentChanges { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()) } }, f_3: 0u8, f_4: Big::default(), f_5: Tstrata_substrate_staged_Approval { f_0: Arc::new(String::new()), f_1: Big::default(), f_2: 0i64 }, f_6: Tstrata_substrate_staged_JobState { v: Arc::new(__nm_Tstrata_substrate_staged_JobState::C0) } } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_8ad48585 {
pub f_0: Tstrata_types_Result_3a53b8bc,
pub f_1: Tstrata_substrate_staged_StagedJob,
}

impl Tstd_Tuple2_8ad48585 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_8ad48585 { f_0: Tstrata_types_Result_3a53b8bc { v: Arc::new(__nm_Tstrata_types_Result_3a53b8bc::C0(0u8)) }, f_1: Tstrata_substrate_staged_StagedJob { f_0: Arc::new(String::new()), f_1: Tstd_Option_dd6e64c0 { v: Arc::new(__nm_Tstd_Option_dd6e64c0::C0) }, f_2: Tstrata_substrate_stages_StagePlan { f_0: Arc::new(Vec::new()), f_1: Tstrata_substrate_product_SegmentChanges { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()) } }, f_3: 0u8, f_4: Big::default(), f_5: Tstrata_substrate_staged_Approval { f_0: Arc::new(String::new()), f_1: Big::default(), f_2: 0i64 }, f_6: Tstrata_substrate_staged_JobState { v: Arc::new(__nm_Tstrata_substrate_staged_JobState::C0) } } } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_substrate_staged_AbandonBy {
C0(Tstrata_substrate_staged_Authority),
C1,
C2,
}
#[derive(Clone)]
pub struct Tstrata_substrate_staged_AbandonBy { pub v: Arc<__nm_Tstrata_substrate_staged_AbandonBy> }

impl Tstrata_substrate_staged_AbandonBy {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_substrate_staged_AbandonBy { v: Arc::new(__nm_Tstrata_substrate_staged_AbandonBy::C0(Tstrata_substrate_staged_Authority { f_0: Arc::new(String::new()), f_1: 0u8, f_2: 0u8 })) } }
}

#[derive(Clone)]
pub struct Tstrata_substrate_staged_Approval {
pub f_0: Arc<String>,
pub f_1: Big,
pub f_2: i64,
}

impl Tstrata_substrate_staged_Approval {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_substrate_staged_Approval { f_0: Arc::new(String::new()), f_1: Big::default(), f_2: 0i64 } }
}

#[derive(Clone)]
pub struct Tstrata_substrate_staged_Authority {
pub f_0: Arc<String>,
pub f_1: u8,
pub f_2: u8,
}

impl Tstrata_substrate_staged_Authority {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_substrate_staged_Authority { f_0: Arc::new(String::new()), f_1: 0u8, f_2: 0u8 } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_substrate_staged_JobState {
C0,
C1(i64),
C2,
C3(Arc<String>),
}
#[derive(Clone)]
pub struct Tstrata_substrate_staged_JobState { pub v: Arc<__nm_Tstrata_substrate_staged_JobState> }

impl Tstrata_substrate_staged_JobState {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_substrate_staged_JobState { v: Arc::new(__nm_Tstrata_substrate_staged_JobState::C0) } }
}

#[derive(Clone)]
pub struct Tstrata_substrate_staged_Notice {
pub f_0: Arc<String>,
pub f_1: Arc<String>,
}

impl Tstrata_substrate_staged_Notice {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_substrate_staged_Notice { f_0: Arc::new(String::new()), f_1: Arc::new(String::new()) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_substrate_staged_StagedError {
C0(Arc<String>),
C1(Arc<String>),
C2(Arc<String>),
C3(Arc<String>),
C4(Arc<String>),
}
#[derive(Clone)]
pub struct Tstrata_substrate_staged_StagedError { pub v: Arc<__nm_Tstrata_substrate_staged_StagedError> }

impl Tstrata_substrate_staged_StagedError {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C0(Arc::new(String::new()))) } }
}

#[derive(Clone)]
pub struct Tstrata_substrate_staged_StagedJob {
pub f_0: Arc<String>,
pub f_1: Tstd_Option_dd6e64c0,
pub f_2: Tstrata_substrate_stages_StagePlan,
pub f_3: u8,
pub f_4: Big,
pub f_5: Tstrata_substrate_staged_Approval,
pub f_6: Tstrata_substrate_staged_JobState,
}

impl Tstrata_substrate_staged_StagedJob {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_substrate_staged_StagedJob { f_0: Arc::new(String::new()), f_1: Tstd_Option_dd6e64c0 { v: Arc::new(__nm_Tstd_Option_dd6e64c0::C0) }, f_2: Tstrata_substrate_stages_StagePlan { f_0: Arc::new(Vec::new()), f_1: Tstrata_substrate_product_SegmentChanges { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()) } }, f_3: 0u8, f_4: Big::default(), f_5: Tstrata_substrate_staged_Approval { f_0: Arc::new(String::new()), f_1: Big::default(), f_2: 0i64 }, f_6: Tstrata_substrate_staged_JobState { v: Arc::new(__nm_Tstrata_substrate_staged_JobState::C0) } } }
}

#[derive(Clone)]
pub struct Tstrata_substrate_staged_StagingPolicy {
pub f_0: Big,
pub f_1: i64,
pub f_2: u8,
}

impl Tstrata_substrate_staged_StagingPolicy {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_substrate_staged_StagingPolicy { f_0: Big::default(), f_1: 0i64, f_2: 0u8 } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_0cd21f3c {
C0(Tstrata_types_SchemaChange),
C1(Tstrata_substrate_staged_StagedError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_0cd21f3c { pub v: Arc<__nm_Tstrata_types_Result_0cd21f3c> }

impl Tstrata_types_Result_0cd21f3c {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C0(Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C0(Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, Arc::new(String::new()))) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_29bd0a64 {
C0(Tstd_Tuple2_e4779fb4),
C1(Tstrata_substrate_staged_StagedError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_29bd0a64 { pub v: Arc<__nm_Tstrata_types_Result_29bd0a64> }

impl Tstrata_types_Result_29bd0a64 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_29bd0a64 { v: Arc::new(__nm_Tstrata_types_Result_29bd0a64::C0(Tstd_Tuple2_e4779fb4 { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_3a53b8bc {
C0(u8),
C1(Tstrata_substrate_staged_StagedError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_3a53b8bc { pub v: Arc<__nm_Tstrata_types_Result_3a53b8bc> }

impl Tstrata_types_Result_3a53b8bc {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_3a53b8bc { v: Arc::new(__nm_Tstrata_types_Result_3a53b8bc::C0(0u8)) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_67718ba6 {
C0(Arc<Vec<Tstd_Tuple2_2c085439>>),
C1(Tstrata_substrate_staged_StagedError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_67718ba6 { pub v: Arc<__nm_Tstrata_types_Result_67718ba6> }

impl Tstrata_types_Result_67718ba6 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_67718ba6 { v: Arc::new(__nm_Tstrata_types_Result_67718ba6::C0(Arc::new(Vec::new()))) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_fa8d2163 {
C0(Arc<Vec<Arc<Vec<Tstrata_types_SchemaChange>>>>),
C1(Tstrata_substrate_staged_StagedError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_fa8d2163 { pub v: Arc<__nm_Tstrata_types_Result_fa8d2163> }

impl Tstrata_types_Result_fa8d2163 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_fa8d2163 { v: Arc::new(__nm_Tstrata_types_Result_fa8d2163::C0(Arc::new(Vec::new()))) } }
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879(mut a0: Tstrata_substrate_staged_StagedJob) -> Arc<dyn Fn(Tstrata_substrate_staged_AbandonBy) -> Tstrata_types_Result_fa8d2163> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_substrate_staged_AbandonBy| -> Tstrata_types_Result_fa8d2163 { k_strata_substrate_staged_abandon_plan_88d8b879_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_substrate_staged_AbandonBy) -> Tstrata_types_Result_fa8d2163>) };
}

fn k_strata_substrate_staged_abandon_plan_88d8b879_k290b6134__nm_init() -> Tstd_Option_dc91a3d8 {
return Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_k290b6134() -> Tstd_Option_dc91a3d8 { __nm_konst(7136814730604484750u64, "k_strata_substrate_staged_abandon_plan_88d8b879_k290b6134", k_strata_substrate_staged_abandon_plan_88d8b879_k290b6134__nm_init) }

fn k_strata_substrate_staged_abandon_plan_88d8b879_k39bebba6__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_k39bebba6() -> Arc<String> { __nm_konst(17060404712073286819u64, "k_strata_substrate_staged_abandon_plan_88d8b879_k39bebba6", k_strata_substrate_staged_abandon_plan_88d8b879_k39bebba6__nm_init) }

fn k_strata_substrate_staged_abandon_plan_88d8b879_k5a731cd2__nm_init() -> Arc<String> {
return Arc::new(String::from("the product id: "));
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_k5a731cd2() -> Arc<String> { __nm_konst(1627942661454788247u64, "k_strata_substrate_staged_abandon_plan_88d8b879_k5a731cd2", k_strata_substrate_staged_abandon_plan_88d8b879_k5a731cd2__nm_init) }

fn k_strata_substrate_staged_abandon_plan_88d8b879_k628c81e4__nm_init() -> Arc<Vec<Arc<Vec<Tstrata_types_SchemaChange>>>> {
return Arc::new(Vec::<Arc<Vec<Tstrata_types_SchemaChange>>>::new());
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_k628c81e4() -> Arc<Vec<Arc<Vec<Tstrata_types_SchemaChange>>>> { __nm_konst(16844598323126409711u64, "k_strata_substrate_staged_abandon_plan_88d8b879_k628c81e4", k_strata_substrate_staged_abandon_plan_88d8b879_k628c81e4__nm_init) }

fn k_strata_substrate_staged_abandon_plan_88d8b879_k7ac840ce__nm_init() -> Tstrata_types_Result_67718ba6 {
let mut t_0: Arc<Vec<Tstd_Tuple2_2c085439>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_2c085439>::new());
return Tstrata_types_Result_67718ba6 { v: Arc::new(__nm_Tstrata_types_Result_67718ba6::C0(t_0)) };
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_k7ac840ce() -> Tstrata_types_Result_67718ba6 { __nm_konst(3288627314186659453u64, "k_strata_substrate_staged_abandon_plan_88d8b879_k7ac840ce", k_strata_substrate_staged_abandon_plan_88d8b879_k7ac840ce__nm_init) }

fn k_strata_substrate_staged_abandon_plan_88d8b879_k8b580aa3__nm_init() -> Arc<String> {
return Arc::new(String::from("role"));
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_k8b580aa3() -> Arc<String> { __nm_konst(11515160409639836700u64, "k_strata_substrate_staged_abandon_plan_88d8b879_k8b580aa3", k_strata_substrate_staged_abandon_plan_88d8b879_k8b580aa3__nm_init) }

fn k_strata_substrate_staged_abandon_plan_88d8b879_k8bfd4b75__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_k8bfd4b75() -> Arc<String> { __nm_konst(8990940058399280368u64, "k_strata_substrate_staged_abandon_plan_88d8b879_k8bfd4b75", k_strata_substrate_staged_abandon_plan_88d8b879_k8bfd4b75__nm_init) }

fn k_strata_substrate_staged_abandon_plan_88d8b879_k9a086d36__nm_init() -> Arc<String> {
return Arc::new(String::from("role:"));
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_k9a086d36() -> Arc<String> { __nm_konst(13675448035112357464u64, "k_strata_substrate_staged_abandon_plan_88d8b879_k9a086d36", k_strata_substrate_staged_abandon_plan_88d8b879_k9a086d36__nm_init) }

fn k_strata_substrate_staged_abandon_plan_88d8b879_ka279f0c9__nm_init() -> Arc<Vec<Tstrata_substrate_product_OwnedEntity>> {
return Arc::new(Vec::<Tstrata_substrate_product_OwnedEntity>::new());
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_ka279f0c9() -> Arc<Vec<Tstrata_substrate_product_OwnedEntity>> { __nm_konst(16585757874909660646u64, "k_strata_substrate_staged_abandon_plan_88d8b879_ka279f0c9", k_strata_substrate_staged_abandon_plan_88d8b879_ka279f0c9__nm_init) }

fn k_strata_substrate_staged_abandon_plan_88d8b879_kb5a69ec2__nm_init() -> Arc<String> {
return Arc::new(String::from("TypeConstraintViolation { type_id: "));
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_kb5a69ec2() -> Arc<String> { __nm_konst(7968412377869640299u64, "k_strata_substrate_staged_abandon_plan_88d8b879_kb5a69ec2", k_strata_substrate_staged_abandon_plan_88d8b879_kb5a69ec2__nm_init) }

fn k_strata_substrate_staged_abandon_plan_88d8b879_kc0efc236__nm_init() -> Arc<String> {
return Arc::new(String::from(":"));
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_kc0efc236() -> Arc<String> { __nm_konst(9438916166063687933u64, "k_strata_substrate_staged_abandon_plan_88d8b879_kc0efc236", k_strata_substrate_staged_abandon_plan_88d8b879_kc0efc236__nm_init) }

fn k_strata_substrate_staged_abandon_plan_88d8b879_kc4d5523b__nm_init() -> Arc<String> {
return Arc::new(String::from("-abandon."));
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_kc4d5523b() -> Arc<String> { __nm_konst(10544937318106041361u64, "k_strata_substrate_staged_abandon_plan_88d8b879_kc4d5523b", k_strata_substrate_staged_abandon_plan_88d8b879_kc4d5523b__nm_init) }

fn k_strata_substrate_staged_abandon_plan_88d8b879_kc752360f__nm_init() -> Arc<String> {
return Arc::new(String::from("the staging role name: "));
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_kc752360f() -> Arc<String> { __nm_konst(6107212069185491960u64, "k_strata_substrate_staged_abandon_plan_88d8b879_kc752360f", k_strata_substrate_staged_abandon_plan_88d8b879_kc752360f__nm_init) }

fn k_strata_substrate_staged_abandon_plan_88d8b879_kc8c4a577__nm_init() -> Tstrata_types_Result_fa8d2163 {
let mut t_0: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
t_0 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C2(Arc::new(String::from("abandoning a staged upgrade needs an owner with step-up")))) };
return Tstrata_types_Result_fa8d2163 { v: Arc::new(__nm_Tstrata_types_Result_fa8d2163::C1(t_0)) };
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_kc8c4a577() -> Tstrata_types_Result_fa8d2163 { __nm_konst(6234033582252811800u64, "k_strata_substrate_staged_abandon_plan_88d8b879_kc8c4a577", k_strata_substrate_staged_abandon_plan_88d8b879_kc8c4a577__nm_init) }

fn k_strata_substrate_staged_abandon_plan_88d8b879_kd3fb8837__nm_init() -> Tstd_Option_85a400cc {
return Tstd_Option_85a400cc { v: Arc::new(__nm_Tstd_Option_85a400cc::C0) };
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_kd3fb8837() -> Tstd_Option_85a400cc { __nm_konst(1045853841517782353u64, "k_strata_substrate_staged_abandon_plan_88d8b879_kd3fb8837", k_strata_substrate_staged_abandon_plan_88d8b879_kd3fb8837__nm_init) }

fn k_strata_substrate_staged_abandon_plan_88d8b879_kda960c48__nm_init() -> Arc<String> {
return Arc::new(String::from(", constraint: "));
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_kda960c48() -> Arc<String> { __nm_konst(18276983354287451081u64, "k_strata_substrate_staged_abandon_plan_88d8b879_kda960c48", k_strata_substrate_staged_abandon_plan_88d8b879_kda960c48__nm_init) }

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_l_0(mut cp_5: Tstrata_substrate_staged_StagedJob, mut a0: Tstrata_substrate_staged_AbandonBy) -> Tstrata_types_Result_fa8d2163 {
let mut v_1: Tstrata_substrate_staged_Authority = Tstrata_substrate_staged_Authority::__nm_zero();
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut r_4: u8 = 0u8;
let mut x_6: Arc<Vec<Tstrata_substrate_stages_Stage>> = Arc::new(Vec::new());
let mut x_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: u8 = 0u8;
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: Tstrata_substrate_stages_Stage = Tstrata_substrate_stages_Stage::__nm_zero();
let mut r_14: Arc<String> = Arc::new(String::new());
let mut x_15: Arc<String> = Arc::new(String::new());
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut x_18: Big = Big::default();
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Tstrata_types_Result_6609bc17 = Tstrata_types_Result_6609bc17::__nm_zero();
let mut v_21: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut x_22: Big = Big::default();
let mut t_23: Big = Big::default();
let mut t_24: Big = Big::default();
let mut t_25: Arc<Vec<Tstrata_substrate_stages_Stage>> = Arc::new(Vec::new());
let mut t_26: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_27: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_28: Tstrata_substrate_stages_Stage = Tstrata_substrate_stages_Stage::__nm_zero();
let mut t_29: u64 = 0u64;
let mut t_30: u64 = 0u64;
let mut x_32: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_38: Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_substrate_product_OwnedEntity| -> Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering>>);
let mut x_39: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_40: Tstrata_types_Result_67718ba6 = Tstrata_types_Result_67718ba6::__nm_zero();
let mut t_41: Tstrata_types_Result_67718ba6 = Tstrata_types_Result_67718ba6::__nm_zero();
let mut t_42: Tstrata_substrate_product_OwnedEntity = Tstrata_substrate_product_OwnedEntity::__nm_zero();
let mut t_43: u64 = 0u64;
let mut t_44: u64 = 0u64;
let mut v_46: Arc<Vec<Tstd_Tuple2_2c085439>> = Arc::new(Vec::new());
let mut t_47: Tstrata_types_Result_0cd21f3c = Tstrata_types_Result_0cd21f3c::__nm_zero();
let mut v_48: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Tstd_Tuple2_2c085439 = Tstd_Tuple2_2c085439::__nm_zero();
let mut t_53: Arc<Vec<Tstd_Tuple2_2c085439>> = Arc::new(Vec::new());
let mut v_54: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_55: Tstrata_types_Result_67718ba6 = Tstrata_types_Result_67718ba6::__nm_zero();
let mut v_56: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_57: Tstrata_types_Result_67718ba6 = Tstrata_types_Result_67718ba6::__nm_zero();
let mut x_58: Tstrata_types_Result_67718ba6 = Tstrata_types_Result_67718ba6::__nm_zero();
let mut v_59: Arc<Vec<Tstd_Tuple2_2c085439>> = Arc::new(Vec::new());
let mut t_60: Big = Big::default();
let mut x_61: u8 = 0u8;
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_65: Tstd_Tuple2_2c085439 = Tstd_Tuple2_2c085439::__nm_zero();
let mut r_66: Arc<Vec<Tstd_Tuple2_2c085439>> = Arc::new(Vec::new());
let mut x_67: Arc<Vec<Tstd_Tuple2_2c085439>> = Arc::new(Vec::new());
let mut v_68: Tstrata_substrate_product_InstalledRecord = Tstrata_substrate_product_InstalledRecord::__nm_zero();
let mut r_69: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut x_70: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut x_71: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Tstrata_substrate_product_OwnedEntity = Tstrata_substrate_product_OwnedEntity::__nm_zero();
let mut r_74: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut x_75: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut x_76: Big = Big::default();
let mut t_77: Big = Big::default();
let mut t_78: Big = Big::default();
let mut t_79: Big = Big::default();
let mut x_80: Big = Big::default();
let mut t_81: Big = Big::default();
let mut t_82: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_83: Arc<Vec<Arc<Vec<Tstrata_types_SchemaChange>>>> = Arc::new(Vec::new());
let mut t_84: Tstd_Tuple2_e4779fb4 = Tstd_Tuple2_e4779fb4::__nm_zero();
let mut t_85: Tstrata_types_Result_29bd0a64 = Tstrata_types_Result_29bd0a64::__nm_zero();
let mut t_86: Tstrata_types_Result_29bd0a64 = Tstrata_types_Result_29bd0a64::__nm_zero();
let mut t_87: Big = Big::default();
let mut t_88: u64 = 0u64;
let mut t_89: u64 = 0u64;
let mut v_91: Tstd_Tuple2_e4779fb4 = Tstd_Tuple2_e4779fb4::__nm_zero();
let mut x_92: Big = Big::default();
let mut t_93: Big = Big::default();
let mut x_94: Big = Big::default();
let mut t_95: Big = Big::default();
let mut x_96: Arc<Vec<Tstd_Tuple2_2c085439>> = Arc::new(Vec::new());
let mut t_98: Arc<dyn Fn(Tstd_Tuple2_2c085439) -> Arc<String>> = (Arc::new(|_p0: Tstd_Tuple2_2c085439| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_2c085439) -> Arc<String>>);
let mut t_99: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_100: u64 = 0u64;
let mut t_101: u64 = 0u64;
let mut x_103: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_113: Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> u8> = (Arc::new(|_p0: Tstrata_substrate_product_OwnedEntity| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> u8>);
let mut x_114: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_115: Arc<String> = Arc::new(String::new());
let mut t_116: Arc<String> = Arc::new(String::new());
let mut t_117: Big = Big::default();
let mut t_118: Big = Big::default();
let mut t_119: Arc<String> = Arc::new(String::new());
let mut x_120: Arc<String> = Arc::new(String::new());
let mut v_121: Tstrata_substrate_product_InstalledRecord = Tstrata_substrate_product_InstalledRecord::__nm_zero();
let mut r_122: Tstd_Option_85a400cc = Tstd_Option_85a400cc::__nm_zero();
let mut x_123: Tstd_Option_85a400cc = Tstd_Option_85a400cc::__nm_zero();
let mut t_124: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut x_125: Tstrata_substrate_product_InstalledRecord = Tstrata_substrate_product_InstalledRecord::__nm_zero();
let mut x_126: Tstrata_types_Result_d7f4570e = Tstrata_types_Result_d7f4570e::__nm_zero();
let mut v_127: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_129: Arc<dyn Fn(Tstd_Tuple2_2c085439) -> Tstrata_types_SchemaChange> = (Arc::new(|_p0: Tstd_Tuple2_2c085439| -> Tstrata_types_SchemaChange { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_2c085439) -> Tstrata_types_SchemaChange>);
let mut t_130: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_131: u64 = 0u64;
let mut t_132: u64 = 0u64;
let mut x_134: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_135: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut x_136: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_137: Arc<Vec<Arc<Vec<Tstrata_types_SchemaChange>>>> = Arc::new(Vec::new());
let mut t_138: Tstd_Tuple2_e4779fb4 = Tstd_Tuple2_e4779fb4::__nm_zero();
let mut v_139: Arc<String> = Arc::new(String::new());
let mut t_140: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_141: Tstrata_types_Result_29bd0a64 = Tstrata_types_Result_29bd0a64::__nm_zero();
let mut v_142: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_143: Tstrata_types_Result_29bd0a64 = Tstrata_types_Result_29bd0a64::__nm_zero();
let mut x_144: Tstrata_types_Result_29bd0a64 = Tstrata_types_Result_29bd0a64::__nm_zero();
let mut v_145: Tstd_Tuple2_e4779fb4 = Tstd_Tuple2_e4779fb4::__nm_zero();
let mut t_146: Tstrata_types_Result_5f6c40d2 = Tstrata_types_Result_5f6c40d2::__nm_zero();
let mut v_147: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_148: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut v_149: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_150: Arc<String> = Arc::new(String::new());
let mut t_151: Arc<String> = Arc::new(String::new());
let mut t_152: Arc<String> = Arc::new(String::new());
let mut t_153: Arc<String> = Arc::new(String::new());
let mut t_154: Arc<String> = Arc::new(String::new());
let mut t_155: Arc<String> = Arc::new(String::new());
let mut t_156: Arc<String> = Arc::new(String::new());
let mut t_157: Arc<String> = Arc::new(String::new());
let mut t_158: Arc<String> = Arc::new(String::new());
let mut t_159: Arc<String> = Arc::new(String::new());
let mut t_160: Arc<String> = Arc::new(String::new());
let mut t_161: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_162: Tstrata_types_Result_0cd21f3c = Tstrata_types_Result_0cd21f3c::__nm_zero();
let mut v_163: Tstrata_substrate_product_InstalledRecord = Tstrata_substrate_product_InstalledRecord::__nm_zero();
let mut t_164: Tstrata_types_Result_d7f4570e = Tstrata_types_Result_d7f4570e::__nm_zero();
let mut v_165: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_166: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut v_167: Arc<String> = Arc::new(String::new());
let mut t_168: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_169: Tstrata_types_Result_0cd21f3c = Tstrata_types_Result_0cd21f3c::__nm_zero();
let mut r_170: Tstrata_types_Result_0cd21f3c = Tstrata_types_Result_0cd21f3c::__nm_zero();
let mut x_171: Tstrata_types_Result_0cd21f3c = Tstrata_types_Result_0cd21f3c::__nm_zero();
let mut v_172: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut x_173: Big = Big::default();
let mut t_174: Big = Big::default();
let mut t_175: u8 = 0u8;
let mut t_176: Big = Big::default();
let mut t_177: Big = Big::default();
let mut t_178: Big = Big::default();
let mut x_179: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut x_180: Big = Big::default();
let mut t_181: Big = Big::default();
let mut t_182: Big = Big::default();
let mut t_183: Big = Big::default();
let mut t_184: Big = Big::default();
let mut x_185: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut x_186: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_187: Big = Big::default();
let mut t_188: Big = Big::default();
let mut t_189: Big = Big::default();
let mut t_190: Big = Big::default();
let mut t_191: Arc<Vec<Arc<Vec<Tstrata_types_SchemaChange>>>> = Arc::new(Vec::new());
let mut x_192: Arc<Vec<Arc<Vec<Tstrata_types_SchemaChange>>>> = Arc::new(Vec::new());
let mut r_193: Tstrata_types_Result_fa8d2163 = Tstrata_types_Result_fa8d2163::__nm_zero();
let mut v_194: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_195: Tstrata_types_Result_fa8d2163 = Tstrata_types_Result_fa8d2163::__nm_zero();
let mut v_196: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_197: Tstrata_types_Result_fa8d2163 = Tstrata_types_Result_fa8d2163::__nm_zero();
let mut v_198: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_199: Tstrata_types_Result_fa8d2163 = Tstrata_types_Result_fa8d2163::__nm_zero();
let mut v_200: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_201: Arc<String> = Arc::new(String::new());
let mut t_202: Arc<String> = Arc::new(String::new());
let mut t_203: Arc<String> = Arc::new(String::new());
let mut t_204: Arc<String> = Arc::new(String::new());
let mut t_205: Arc<String> = Arc::new(String::new());
let mut t_206: Arc<String> = Arc::new(String::new());
let mut t_207: Arc<String> = Arc::new(String::new());
let mut t_208: Arc<String> = Arc::new(String::new());
let mut t_209: Arc<String> = Arc::new(String::new());
let mut t_210: Arc<String> = Arc::new(String::new());
let mut t_211: Arc<String> = Arc::new(String::new());
let mut t_212: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_213: Tstrata_types_Result_fa8d2163 = Tstrata_types_Result_fa8d2163::__nm_zero();
let mut r_214: Tstrata_types_Result_fa8d2163 = Tstrata_types_Result_fa8d2163::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_substrate_staged_AbandonBy::C0(__f0) => {
v_1 = __f0;
t_2 = ((v_1.f_1) ^ (1u8));
t_3 = ((v_1.f_2) ^ (1u8));
r_4 = ((t_2) | (t_3));
}
__nm_Tstrata_substrate_staged_AbandonBy::C1 => {
r_4 = 0u8;
}
__nm_Tstrata_substrate_staged_AbandonBy::C2 => {
r_4 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_4) != 0 {
r_214 = k_strata_substrate_staged_abandon_plan_88d8b879_kc8c4a577();
} else {
x_6 = cp_5.f_2.f_0;
x_7 = __nm_bofu((((x_6.len() as u64)) as u128));
t_8 = Big::S(0i64);
t_9 = __nm_beq(x_7.clone(), t_8);
if (t_9) != 0 {
r_14 = k_strata_substrate_staged_abandon_plan_88d8b879_k8bfd4b75();
} else {
t_10 = Big::S(1i64);
t_11 = __nm_bsub(x_7.clone(), t_10);
t_12 = __nm_bofu((((x_6.len() as u64)) as u128));
if (((__nm_blt(t_11.clone(), Big::S(0i64))) | (__nm_ble(t_12, t_11.clone())))) != 0 {
__nm_fail("strata.substrate.staged.abandon_plan", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = x_6[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = t_13.f_0;
}
x_15 = r_14;
t_16 = k_strata_kernel_limits_MAX_SCHEMA_CHANGES_7b96acc7(0u8);
t_17 = Big::S(1i64);
x_18 = __nm_bsub(t_16, t_17);
t_19 = k_strata_substrate_stages_staging_role_b2a884d3(cp_5.f_0.clone());
t_20 = k_strata_kernel_model_RoleId_new_e9c8ab63(t_19);
{ let __nm_s = t_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6609bc17::C0(__f0) => {
v_21 = __f0;
x_22 = k_std_int_min_dc475d91_u(cp_5.f_4.clone(), x_7);
t_23 = Big::S(0i64);
t_24 = __nm_bofu((((x_6.len() as u64)) as u128));
if (((__nm_blt(t_23.clone(), Big::S(0i64))) | (((__nm_blt(x_22.clone(), Big::S(0i64))) | (((__nm_blt(t_24.clone(), t_23.clone())) | (__nm_blt(__nm_bsub(t_24.clone(), t_23.clone()), x_22.clone())))))))) != 0 {
__nm_fail("strata.substrate.staged.abandon_plan", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_25 = __nm_arr_slice("strata.substrate.staged.abandon_plan", x_6, ((__nm_btos(t_23)) as u64), ((__nm_btos(x_22)) as u64));
t_26 = k_strata_substrate_staged_abandon_plan_88d8b879_ka279f0c9();
t_27 = t_26;
t_29 = 0u64;
t_30 = (t_25.len() as u64);
'l_L_31: loop {
__nm_tick("strata.substrate.staged.abandon_plan");
if ((((t_29) >= (t_30)) as u8)) != 0 {
break 'l_L_31;
} else {
}
t_28 = t_25[__nm_ix(t_29)].clone();
t_27 = k_std_array_concat_e9ba1a9f_u(t_27, t_28.f_2);
t_29 = (t_29).wrapping_add(1u64);
}
x_32 = t_27;
t_38 = { (Arc::new(move |_a0: Tstrata_substrate_product_OwnedEntity| -> Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering> { k_strata_substrate_staged_abandon_plan_88d8b879_l_33(_a0) }) as Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering>>) };
x_39 = k_std_array_sort_c01fad24_u(t_38, x_32);
t_40 = k_strata_substrate_staged_abandon_plan_88d8b879_k7ac840ce();
t_41 = t_40;
t_43 = 0u64;
t_44 = (x_39.len() as u64);
'l_L_45: loop {
__nm_tick("strata.substrate.staged.abandon_plan");
if ((((t_43) >= (t_44)) as u8)) != 0 {
break 'l_L_45;
} else {
}
t_42 = x_39[__nm_ix(t_43)].clone();
{ let __nm_s = t_41.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_67718ba6::C0(__f0) => {
v_46 = __f0.clone();
t_47 = k_strata_substrate_staged_removal_of_436a5267(t_42.clone());
{ let __nm_s = t_47;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0cd21f3c::C0(__f0) => {
v_48 = __f0;
t_49 = k_strata_substrate_staged_abandon_plan_88d8b879_kc0efc236();
t_50 = __nm_cat(t_42.f_0, &*{t_49});
t_51 = __nm_cat(t_50, &*{t_42.f_1});
t_52 = Tstd_Tuple2_2c085439 { f_0: t_51, f_1: v_48 };
t_53 = { let mut __t = v_46; let __v = t_52; __nm_push("strata.substrate.staged.abandon_plan", &mut __t, __v); __t };
r_55 = Tstrata_types_Result_67718ba6 { v: Arc::new(__nm_Tstrata_types_Result_67718ba6::C0(t_53)) };
}
__nm_Tstrata_types_Result_0cd21f3c::C1(__f0) => {
v_54 = __f0;
r_55 = Tstrata_types_Result_67718ba6 { v: Arc::new(__nm_Tstrata_types_Result_67718ba6::C1(v_54)) };
}
_ => {
__nm_trap();
}
}
}
r_57 = r_55;
}
__nm_Tstrata_types_Result_67718ba6::C1(__f0) => {
v_56 = __f0.clone();
r_57 = t_41;
}
_ => {
__nm_trap();
}
}
}
t_41 = r_57;
t_43 = (t_43).wrapping_add(1u64);
}
x_58 = t_41;
{ let __nm_s = x_58;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_67718ba6::C0(__f0) => {
v_59 = __f0;
t_60 = Big::S(0i64);
x_61 = __nm_blt(t_60, cp_5.f_4);
if (x_61) != 0 {
t_62 = k_strata_substrate_staged_abandon_plan_88d8b879_k9a086d36();
t_63 = __nm_cat(t_62, &*{v_21.f_0.clone()});
t_64 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C41(v_21.clone())) };
t_65 = Tstd_Tuple2_2c085439 { f_0: t_63, f_1: t_64 };
r_66 = { let mut __t = v_59; let __v = t_65; __nm_push("strata.substrate.staged.abandon_plan", &mut __t, __v); __t };
} else {
r_66 = v_59;
}
x_67 = r_66;
{ let __nm_s = cp_5.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_dd6e64c0::C0 => {
r_69 = k_strata_substrate_staged_abandon_plan_88d8b879_ka279f0c9();
}
__nm_Tstd_Option_dd6e64c0::C1(__f0) => {
v_68 = __f0.clone();
r_69 = v_68.f_3;
}
_ => {
__nm_trap();
}
}
}
x_70 = r_69;
x_71 = k_std_array_concat_e9ba1a9f_u(x_70, x_39);
if (x_61) != 0 {
t_72 = k_strata_substrate_staged_abandon_plan_88d8b879_k8b580aa3();
t_73 = Tstrata_substrate_product_OwnedEntity { f_0: t_72, f_1: v_21.f_0 };
r_74 = { let mut __t = x_71; let __v = t_73; __nm_push("strata.substrate.staged.abandon_plan", &mut __t, __v); __t };
} else {
r_74 = x_71;
}
x_75 = r_74;
x_76 = __nm_bofu((((x_67.len() as u64)) as u128));
t_77 = Big::S(1i64);
t_78 = __nm_bsub(x_18.clone(), t_77);
t_79 = __nm_badd(x_76.clone(), t_78);
if (__nm_beq(x_18.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.substrate.staged.abandon_plan", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_80 = __nm_bediv(t_79, x_18.clone());
t_81 = Big::S(0i64);
t_82 = k_std_array_range_b5e8a0dd_u(t_81, x_80);
t_83 = k_strata_substrate_staged_abandon_plan_88d8b879_k628c81e4();
t_84 = Tstd_Tuple2_e4779fb4 { f_0: x_75, f_1: t_83 };
t_85 = Tstrata_types_Result_29bd0a64 { v: Arc::new(__nm_Tstrata_types_Result_29bd0a64::C0(t_84)) };
t_86 = t_85;
t_88 = 0u64;
t_89 = (t_82.len() as u64);
'l_L_90: loop {
__nm_tick("strata.substrate.staged.abandon_plan");
if ((((t_88) >= (t_89)) as u8)) != 0 {
break 'l_L_90;
} else {
}
t_87 = t_82[__nm_ix(t_88)].clone();
{ let __nm_s = t_86.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_29bd0a64::C0(__f0) => {
v_91 = __f0.clone();
x_92 = __nm_bmul(t_87.clone(), x_18.clone());
t_93 = __nm_bsub(x_76.clone(), x_92.clone());
x_94 = k_std_int_min_dc475d91_u(x_18.clone(), t_93);
t_95 = __nm_bofu((((x_67.len() as u64)) as u128));
if (((__nm_blt(x_92.clone(), Big::S(0i64))) | (((__nm_blt(x_94.clone(), Big::S(0i64))) | (((__nm_blt(t_95.clone(), x_92.clone())) | (__nm_blt(__nm_bsub(t_95.clone(), x_92.clone()), x_94.clone())))))))) != 0 {
__nm_fail("strata.substrate.staged.abandon_plan", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_96 = __nm_arr_slice("strata.substrate.staged.abandon_plan", x_67.clone(), ((__nm_btos(x_92)) as u64), ((__nm_btos(x_94)) as u64));
t_98 = { (Arc::new(move |_a0: Tstd_Tuple2_2c085439| -> Arc<String> { k_strata_substrate_staged_abandon_plan_88d8b879_l_97(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_2c085439) -> Arc<String>>) };
t_99 = Arc::new(Vec::<Arc<String>>::new());
t_100 = 0u64;
t_101 = (x_96.len() as u64);
'l_L_102: loop {
__nm_tick("strata.substrate.staged.abandon_plan");
if ((((t_100) >= (t_101)) as u8)) != 0 {
break 'l_L_102;
} else {
}
{ let __v = (&*(t_98.clone()))(x_96[__nm_ix(t_100)].clone()); __nm_push("strata.substrate.staged.abandon_plan", &mut t_99, __v); }
t_100 = (t_100).wrapping_add(1u64);
}
x_103 = t_99;
t_113 = { let __c0 = x_103; (Arc::new(move |_a0: Tstrata_substrate_product_OwnedEntity| -> u8 { k_strata_substrate_staged_abandon_plan_88d8b879_l_104(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> u8>) };
x_114 = k_std_array_filter_5daa710c_u(t_113, v_91.f_0);
t_115 = k_strata_substrate_staged_abandon_plan_88d8b879_kc4d5523b();
t_116 = __nm_cat(x_15.clone(), &*{t_115});
t_117 = Big::S(1i64);
t_118 = __nm_badd(t_87, t_117);
t_119 = __nm_bdec(t_118);
x_120 = __nm_cat(t_116, &*{t_119});
{ let __nm_s = cp_5.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_dd6e64c0::C0 => {
r_122 = k_strata_substrate_staged_abandon_plan_88d8b879_kd3fb8837();
}
__nm_Tstd_Option_dd6e64c0::C1(__f0) => {
v_121 = __f0.clone();
r_122 = v_121.f_2;
}
_ => {
__nm_trap();
}
}
}
x_123 = r_122;
t_124 = k_strata_substrate_staged_abandon_plan_88d8b879_k290b6134();
x_125 = Tstrata_substrate_product_InstalledRecord { f_0: cp_5.f_0.clone(), f_1: x_120, f_2: x_123, f_3: x_114.clone(), f_4: t_124 };
x_126 = k_strata_substrate_product_InstalledRecord_b5b3db08(x_125);
{ let __nm_s = x_126;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d7f4570e::C0(__f0) => {
v_127 = __f0;
t_129 = { (Arc::new(move |_a0: Tstd_Tuple2_2c085439| -> Tstrata_types_SchemaChange { k_strata_substrate_staged_abandon_plan_88d8b879_l_128(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_2c085439) -> Tstrata_types_SchemaChange>) };
t_130 = Arc::new(Vec::<Tstrata_types_SchemaChange>::new());
t_131 = 0u64;
t_132 = (x_96.len() as u64);
'l_L_133: loop {
__nm_tick("strata.substrate.staged.abandon_plan");
if ((((t_131) >= (t_132)) as u8)) != 0 {
break 'l_L_133;
} else {
}
{ let __v = (&*(t_129.clone()))(x_96[__nm_ix(t_131)].clone()); __nm_push("strata.substrate.staged.abandon_plan", &mut t_130, __v); }
t_131 = (t_131).wrapping_add(1u64);
}
x_134 = t_130;
t_135 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C48(v_127)) };
x_136 = { let mut __t = x_134; let __v = t_135; __nm_push("strata.substrate.staged.abandon_plan", &mut __t, __v); __t };
t_137 = { let mut __t = v_91.f_1; let __v = x_136; __nm_push("strata.substrate.staged.abandon_plan", &mut __t, __v); __t };
t_138 = Tstd_Tuple2_e4779fb4 { f_0: x_114, f_1: t_137 };
r_141 = Tstrata_types_Result_29bd0a64 { v: Arc::new(__nm_Tstrata_types_Result_29bd0a64::C0(t_138)) };
}
__nm_Tstrata_types_Result_d7f4570e::C1(__f0) => {
v_139 = __f0;
t_140 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C3(v_139)) };
r_141 = Tstrata_types_Result_29bd0a64 { v: Arc::new(__nm_Tstrata_types_Result_29bd0a64::C1(t_140)) };
}
_ => {
__nm_trap();
}
}
}
r_143 = r_141;
}
__nm_Tstrata_types_Result_29bd0a64::C1(__f0) => {
v_142 = __f0.clone();
r_143 = t_86;
}
_ => {
__nm_trap();
}
}
}
t_86 = r_143;
t_88 = (t_88).wrapping_add(1u64);
}
x_144 = t_86;
{ let __nm_s = x_144;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_29bd0a64::C0(__f0) => {
v_145 = __f0;
{ let __nm_s = cp_5.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dd6e64c0::C0 => {
t_146 = k_strata_kernel_model_ProductId_new_fad5771e(cp_5.f_0);
{ let __nm_s = t_146;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5f6c40d2::C0(__f0) => {
v_147 = __f0;
t_148 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C49(v_147)) };
r_162 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C0(t_148)) };
}
__nm_Tstrata_types_Result_5f6c40d2::C1(__f0) => {
v_149 = __f0;
t_150 = k_strata_substrate_staged_abandon_plan_88d8b879_k5a731cd2();
t_151 = k_strata_substrate_staged_abandon_plan_88d8b879_kb5a69ec2();
t_152 = k_strata_kernel_debug_str_366768f8(v_149.f_0);
t_153 = __nm_cat(t_151, &*{t_152});
t_154 = k_strata_substrate_staged_abandon_plan_88d8b879_kda960c48();
t_155 = __nm_cat(t_153, &*{t_154});
t_156 = k_strata_kernel_debug_str_366768f8(v_149.f_1);
t_157 = __nm_cat(t_155, &*{t_156});
t_158 = k_strata_substrate_staged_abandon_plan_88d8b879_k39bebba6();
t_159 = __nm_cat(t_157, &*{t_158});
t_160 = __nm_cat(t_150, &*{t_159});
t_161 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C3(t_160)) };
r_162 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C1(t_161)) };
}
_ => {
__nm_trap();
}
}
}
r_170 = r_162;
}
__nm_Tstd_Option_dd6e64c0::C1(__f0) => {
v_163 = __f0;
t_164 = k_strata_substrate_product_InstalledRecord_b5b3db08(v_163);
{ let __nm_s = t_164;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d7f4570e::C0(__f0) => {
v_165 = __f0;
t_166 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C48(v_165)) };
r_169 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C0(t_166)) };
}
__nm_Tstrata_types_Result_d7f4570e::C1(__f0) => {
v_167 = __f0;
t_168 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C3(v_167)) };
r_169 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C1(t_168)) };
}
_ => {
__nm_trap();
}
}
}
r_170 = r_169;
}
_ => {
__nm_trap();
}
}
}
x_171 = r_170;
{ let __nm_s = x_171;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0cd21f3c::C0(__f0) => {
v_172 = __f0;
x_173 = __nm_bofu((((v_145.f_1.len() as u64)) as u128));
t_174 = Big::S(0i64);
t_175 = __nm_beq(x_173.clone(), t_174);
if (t_175) != 0 {
r_193 = Tstrata_types_Result_fa8d2163 { v: Arc::new(__nm_Tstrata_types_Result_fa8d2163::C0(v_145.f_1)) };
} else {
t_176 = Big::S(1i64);
t_177 = __nm_bsub(x_173.clone(), t_176);
t_178 = __nm_bofu((((v_145.f_1.len() as u64)) as u128));
if (((__nm_blt(t_177.clone(), Big::S(0i64))) | (__nm_ble(t_178, t_177.clone())))) != 0 {
__nm_fail("strata.substrate.staged.abandon_plan", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_179 = v_145.f_1[__nm_ix(((__nm_btos(t_177)) as u64))].clone();
x_180 = __nm_bofu((((x_179.len() as u64)) as u128));
t_181 = Big::S(0i64);
t_182 = Big::S(1i64);
t_183 = __nm_bsub(x_180, t_182);
t_184 = __nm_bofu((((x_179.len() as u64)) as u128));
if (((__nm_blt(t_181.clone(), Big::S(0i64))) | (((__nm_blt(t_183.clone(), Big::S(0i64))) | (((__nm_blt(t_184.clone(), t_181.clone())) | (__nm_blt(__nm_bsub(t_184.clone(), t_181.clone()), t_183.clone())))))))) != 0 {
__nm_fail("strata.substrate.staged.abandon_plan", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_185 = __nm_arr_slice("strata.substrate.staged.abandon_plan", x_179, ((__nm_btos(t_181)) as u64), ((__nm_btos(t_183)) as u64));
x_186 = { let mut __t = x_185; let __v = v_172; __nm_push("strata.substrate.staged.abandon_plan", &mut __t, __v); __t };
t_187 = Big::S(0i64);
t_188 = Big::S(1i64);
t_189 = __nm_bsub(x_173, t_188);
t_190 = __nm_bofu((((v_145.f_1.len() as u64)) as u128));
if (((__nm_blt(t_187.clone(), Big::S(0i64))) | (((__nm_blt(t_189.clone(), Big::S(0i64))) | (((__nm_blt(t_190.clone(), t_187.clone())) | (__nm_blt(__nm_bsub(t_190.clone(), t_187.clone()), t_189.clone())))))))) != 0 {
__nm_fail("strata.substrate.staged.abandon_plan", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_191 = __nm_arr_slice("strata.substrate.staged.abandon_plan", v_145.f_1, ((__nm_btos(t_187)) as u64), ((__nm_btos(t_189)) as u64));
x_192 = { let mut __t = t_191; let __v = x_186; __nm_push("strata.substrate.staged.abandon_plan", &mut __t, __v); __t };
r_193 = Tstrata_types_Result_fa8d2163 { v: Arc::new(__nm_Tstrata_types_Result_fa8d2163::C0(x_192)) };
}
r_195 = r_193;
}
__nm_Tstrata_types_Result_0cd21f3c::C1(__f0) => {
v_194 = __f0;
r_195 = Tstrata_types_Result_fa8d2163 { v: Arc::new(__nm_Tstrata_types_Result_fa8d2163::C1(v_194)) };
}
_ => {
__nm_trap();
}
}
}
r_197 = r_195;
}
__nm_Tstrata_types_Result_29bd0a64::C1(__f0) => {
v_196 = __f0;
r_197 = Tstrata_types_Result_fa8d2163 { v: Arc::new(__nm_Tstrata_types_Result_fa8d2163::C1(v_196)) };
}
_ => {
__nm_trap();
}
}
}
r_199 = r_197;
}
__nm_Tstrata_types_Result_67718ba6::C1(__f0) => {
v_198 = __f0;
r_199 = Tstrata_types_Result_fa8d2163 { v: Arc::new(__nm_Tstrata_types_Result_fa8d2163::C1(v_198)) };
}
_ => {
__nm_trap();
}
}
}
r_213 = r_199;
}
__nm_Tstrata_types_Result_6609bc17::C1(__f0) => {
v_200 = __f0;
t_201 = k_strata_substrate_staged_abandon_plan_88d8b879_kc752360f();
t_202 = k_strata_substrate_staged_abandon_plan_88d8b879_kb5a69ec2();
t_203 = k_strata_kernel_debug_str_366768f8(v_200.f_0);
t_204 = __nm_cat(t_202, &*{t_203});
t_205 = k_strata_substrate_staged_abandon_plan_88d8b879_kda960c48();
t_206 = __nm_cat(t_204, &*{t_205});
t_207 = k_strata_kernel_debug_str_366768f8(v_200.f_1);
t_208 = __nm_cat(t_206, &*{t_207});
t_209 = k_strata_substrate_staged_abandon_plan_88d8b879_k39bebba6();
t_210 = __nm_cat(t_208, &*{t_209});
t_211 = __nm_cat(t_201, &*{t_210});
t_212 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C3(t_211)) };
r_213 = Tstrata_types_Result_fa8d2163 { v: Arc::new(__nm_Tstrata_types_Result_fa8d2163::C1(t_212)) };
}
_ => {
__nm_trap();
}
}
}
r_214 = r_213;
}
return r_214;
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_l_104(mut cp_111: Arc<Vec<Arc<String>>>, mut a0: Tstrata_substrate_product_OwnedEntity) -> u8 {
let mut t_110: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_112: u8 = 0u8;
t_110 = { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_substrate_staged_abandon_plan_88d8b879_l_105(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_112 = k_std_array_any_2cbde623_u(t_110, cp_111);
return ((t_112) ^ (1u8));
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_l_105(mut cp_106: Tstrata_substrate_product_OwnedEntity, mut a0: Arc<String>) -> u8 {
let mut t_107: Arc<String> = Arc::new(String::new());
let mut t_108: Arc<String> = Arc::new(String::new());
let mut t_109: Arc<String> = Arc::new(String::new());
t_107 = k_strata_substrate_staged_abandon_plan_88d8b879_kc0efc236();
t_108 = __nm_cat(cp_106.f_0, &*{t_107});
t_109 = __nm_cat(t_108, &*{cp_106.f_1});
return __nm_seq(&*{a0}, &*{t_109});
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_l_128(mut a0: Tstd_Tuple2_2c085439) -> Tstrata_types_SchemaChange {
return a0.f_1;
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_l_33(mut a0: Tstrata_substrate_product_OwnedEntity) -> Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_substrate_product_OwnedEntity| -> Tstd_Ordering { k_strata_substrate_staged_abandon_plan_88d8b879_l_34(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering>) };
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_l_34(mut cp_35: Tstrata_substrate_product_OwnedEntity, mut a0: Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering {
let mut t_36: u8 = 0u8;
let mut t_37: u8 = 0u8;
t_36 = k_strata_substrate_staged_removal_rank_9bd9ab7a(cp_35.f_0);
t_37 = k_strata_substrate_staged_removal_rank_9bd9ab7a(a0.f_0);
return k_std_cmp_u8_a8bc51a4_u(t_36, t_37);
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_l_97(mut a0: Tstd_Tuple2_2c085439) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_u(mut a0: Tstrata_substrate_staged_StagedJob, mut a1: Tstrata_substrate_staged_AbandonBy) -> Tstrata_types_Result_fa8d2163 {
let mut v_0: Tstrata_substrate_staged_Authority = Tstrata_substrate_staged_Authority::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: u8 = 0u8;
let mut r_3: u8 = 0u8;
let mut x_4: Arc<Vec<Tstrata_substrate_stages_Stage>> = Arc::new(Vec::new());
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: u8 = 0u8;
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: Tstrata_substrate_stages_Stage = Tstrata_substrate_stages_Stage::__nm_zero();
let mut r_12: Arc<String> = Arc::new(String::new());
let mut x_13: Arc<String> = Arc::new(String::new());
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut x_16: Big = Big::default();
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Tstrata_types_Result_6609bc17 = Tstrata_types_Result_6609bc17::__nm_zero();
let mut v_19: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut x_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut t_23: Arc<Vec<Tstrata_substrate_stages_Stage>> = Arc::new(Vec::new());
let mut t_24: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_25: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_26: Tstrata_substrate_stages_Stage = Tstrata_substrate_stages_Stage::__nm_zero();
let mut t_27: u64 = 0u64;
let mut t_28: u64 = 0u64;
let mut x_30: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_36: Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_substrate_product_OwnedEntity| -> Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering>>);
let mut x_37: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_38: Tstrata_types_Result_67718ba6 = Tstrata_types_Result_67718ba6::__nm_zero();
let mut t_39: Tstrata_types_Result_67718ba6 = Tstrata_types_Result_67718ba6::__nm_zero();
let mut t_40: Tstrata_substrate_product_OwnedEntity = Tstrata_substrate_product_OwnedEntity::__nm_zero();
let mut t_41: u64 = 0u64;
let mut t_42: u64 = 0u64;
let mut v_44: Arc<Vec<Tstd_Tuple2_2c085439>> = Arc::new(Vec::new());
let mut t_45: Tstrata_types_Result_0cd21f3c = Tstrata_types_Result_0cd21f3c::__nm_zero();
let mut v_46: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Tstd_Tuple2_2c085439 = Tstd_Tuple2_2c085439::__nm_zero();
let mut t_51: Arc<Vec<Tstd_Tuple2_2c085439>> = Arc::new(Vec::new());
let mut v_52: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_53: Tstrata_types_Result_67718ba6 = Tstrata_types_Result_67718ba6::__nm_zero();
let mut v_54: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_55: Tstrata_types_Result_67718ba6 = Tstrata_types_Result_67718ba6::__nm_zero();
let mut x_56: Tstrata_types_Result_67718ba6 = Tstrata_types_Result_67718ba6::__nm_zero();
let mut v_57: Arc<Vec<Tstd_Tuple2_2c085439>> = Arc::new(Vec::new());
let mut t_58: Big = Big::default();
let mut x_59: u8 = 0u8;
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_63: Tstd_Tuple2_2c085439 = Tstd_Tuple2_2c085439::__nm_zero();
let mut r_64: Arc<Vec<Tstd_Tuple2_2c085439>> = Arc::new(Vec::new());
let mut x_65: Arc<Vec<Tstd_Tuple2_2c085439>> = Arc::new(Vec::new());
let mut v_66: Tstrata_substrate_product_InstalledRecord = Tstrata_substrate_product_InstalledRecord::__nm_zero();
let mut r_67: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut x_68: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut x_69: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Tstrata_substrate_product_OwnedEntity = Tstrata_substrate_product_OwnedEntity::__nm_zero();
let mut r_72: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut x_73: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut x_74: Big = Big::default();
let mut t_75: Big = Big::default();
let mut t_76: Big = Big::default();
let mut t_77: Big = Big::default();
let mut x_78: Big = Big::default();
let mut t_79: Big = Big::default();
let mut t_80: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_81: Arc<Vec<Arc<Vec<Tstrata_types_SchemaChange>>>> = Arc::new(Vec::new());
let mut t_82: Tstd_Tuple2_e4779fb4 = Tstd_Tuple2_e4779fb4::__nm_zero();
let mut t_83: Tstrata_types_Result_29bd0a64 = Tstrata_types_Result_29bd0a64::__nm_zero();
let mut t_84: Tstrata_types_Result_29bd0a64 = Tstrata_types_Result_29bd0a64::__nm_zero();
let mut t_85: Big = Big::default();
let mut t_86: u64 = 0u64;
let mut t_87: u64 = 0u64;
let mut v_89: Tstd_Tuple2_e4779fb4 = Tstd_Tuple2_e4779fb4::__nm_zero();
let mut x_90: Big = Big::default();
let mut t_91: Big = Big::default();
let mut x_92: Big = Big::default();
let mut t_93: Big = Big::default();
let mut x_94: Arc<Vec<Tstd_Tuple2_2c085439>> = Arc::new(Vec::new());
let mut t_96: Arc<dyn Fn(Tstd_Tuple2_2c085439) -> Arc<String>> = (Arc::new(|_p0: Tstd_Tuple2_2c085439| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_2c085439) -> Arc<String>>);
let mut t_97: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_98: u64 = 0u64;
let mut t_99: u64 = 0u64;
let mut x_101: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_111: Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> u8> = (Arc::new(|_p0: Tstrata_substrate_product_OwnedEntity| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> u8>);
let mut x_112: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_113: Arc<String> = Arc::new(String::new());
let mut t_114: Arc<String> = Arc::new(String::new());
let mut t_115: Big = Big::default();
let mut t_116: Big = Big::default();
let mut t_117: Arc<String> = Arc::new(String::new());
let mut x_118: Arc<String> = Arc::new(String::new());
let mut v_119: Tstrata_substrate_product_InstalledRecord = Tstrata_substrate_product_InstalledRecord::__nm_zero();
let mut r_120: Tstd_Option_85a400cc = Tstd_Option_85a400cc::__nm_zero();
let mut x_121: Tstd_Option_85a400cc = Tstd_Option_85a400cc::__nm_zero();
let mut t_122: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut x_123: Tstrata_substrate_product_InstalledRecord = Tstrata_substrate_product_InstalledRecord::__nm_zero();
let mut x_124: Tstrata_types_Result_d7f4570e = Tstrata_types_Result_d7f4570e::__nm_zero();
let mut v_125: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_127: Arc<dyn Fn(Tstd_Tuple2_2c085439) -> Tstrata_types_SchemaChange> = (Arc::new(|_p0: Tstd_Tuple2_2c085439| -> Tstrata_types_SchemaChange { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_2c085439) -> Tstrata_types_SchemaChange>);
let mut t_128: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_129: u64 = 0u64;
let mut t_130: u64 = 0u64;
let mut x_132: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_133: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut x_134: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_135: Arc<Vec<Arc<Vec<Tstrata_types_SchemaChange>>>> = Arc::new(Vec::new());
let mut t_136: Tstd_Tuple2_e4779fb4 = Tstd_Tuple2_e4779fb4::__nm_zero();
let mut v_137: Arc<String> = Arc::new(String::new());
let mut t_138: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_139: Tstrata_types_Result_29bd0a64 = Tstrata_types_Result_29bd0a64::__nm_zero();
let mut v_140: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_141: Tstrata_types_Result_29bd0a64 = Tstrata_types_Result_29bd0a64::__nm_zero();
let mut x_142: Tstrata_types_Result_29bd0a64 = Tstrata_types_Result_29bd0a64::__nm_zero();
let mut v_143: Tstd_Tuple2_e4779fb4 = Tstd_Tuple2_e4779fb4::__nm_zero();
let mut t_144: Tstrata_types_Result_5f6c40d2 = Tstrata_types_Result_5f6c40d2::__nm_zero();
let mut v_145: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_146: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut v_147: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_148: Arc<String> = Arc::new(String::new());
let mut t_149: Arc<String> = Arc::new(String::new());
let mut t_150: Arc<String> = Arc::new(String::new());
let mut t_151: Arc<String> = Arc::new(String::new());
let mut t_152: Arc<String> = Arc::new(String::new());
let mut t_153: Arc<String> = Arc::new(String::new());
let mut t_154: Arc<String> = Arc::new(String::new());
let mut t_155: Arc<String> = Arc::new(String::new());
let mut t_156: Arc<String> = Arc::new(String::new());
let mut t_157: Arc<String> = Arc::new(String::new());
let mut t_158: Arc<String> = Arc::new(String::new());
let mut t_159: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_160: Tstrata_types_Result_0cd21f3c = Tstrata_types_Result_0cd21f3c::__nm_zero();
let mut v_161: Tstrata_substrate_product_InstalledRecord = Tstrata_substrate_product_InstalledRecord::__nm_zero();
let mut t_162: Tstrata_types_Result_d7f4570e = Tstrata_types_Result_d7f4570e::__nm_zero();
let mut v_163: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_164: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut v_165: Arc<String> = Arc::new(String::new());
let mut t_166: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_167: Tstrata_types_Result_0cd21f3c = Tstrata_types_Result_0cd21f3c::__nm_zero();
let mut r_168: Tstrata_types_Result_0cd21f3c = Tstrata_types_Result_0cd21f3c::__nm_zero();
let mut x_169: Tstrata_types_Result_0cd21f3c = Tstrata_types_Result_0cd21f3c::__nm_zero();
let mut v_170: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut x_171: Big = Big::default();
let mut t_172: Big = Big::default();
let mut t_173: u8 = 0u8;
let mut t_174: Big = Big::default();
let mut t_175: Big = Big::default();
let mut t_176: Big = Big::default();
let mut x_177: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut x_178: Big = Big::default();
let mut t_179: Big = Big::default();
let mut t_180: Big = Big::default();
let mut t_181: Big = Big::default();
let mut t_182: Big = Big::default();
let mut x_183: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut x_184: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_185: Big = Big::default();
let mut t_186: Big = Big::default();
let mut t_187: Big = Big::default();
let mut t_188: Big = Big::default();
let mut t_189: Arc<Vec<Arc<Vec<Tstrata_types_SchemaChange>>>> = Arc::new(Vec::new());
let mut x_190: Arc<Vec<Arc<Vec<Tstrata_types_SchemaChange>>>> = Arc::new(Vec::new());
let mut r_191: Tstrata_types_Result_fa8d2163 = Tstrata_types_Result_fa8d2163::__nm_zero();
let mut v_192: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_193: Tstrata_types_Result_fa8d2163 = Tstrata_types_Result_fa8d2163::__nm_zero();
let mut v_194: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_195: Tstrata_types_Result_fa8d2163 = Tstrata_types_Result_fa8d2163::__nm_zero();
let mut v_196: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_197: Tstrata_types_Result_fa8d2163 = Tstrata_types_Result_fa8d2163::__nm_zero();
let mut v_198: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_199: Arc<String> = Arc::new(String::new());
let mut t_200: Arc<String> = Arc::new(String::new());
let mut t_201: Arc<String> = Arc::new(String::new());
let mut t_202: Arc<String> = Arc::new(String::new());
let mut t_203: Arc<String> = Arc::new(String::new());
let mut t_204: Arc<String> = Arc::new(String::new());
let mut t_205: Arc<String> = Arc::new(String::new());
let mut t_206: Arc<String> = Arc::new(String::new());
let mut t_207: Arc<String> = Arc::new(String::new());
let mut t_208: Arc<String> = Arc::new(String::new());
let mut t_209: Arc<String> = Arc::new(String::new());
let mut t_210: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_211: Tstrata_types_Result_fa8d2163 = Tstrata_types_Result_fa8d2163::__nm_zero();
let mut r_212: Tstrata_types_Result_fa8d2163 = Tstrata_types_Result_fa8d2163::__nm_zero();
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_substrate_staged_AbandonBy::C0(__f0) => {
v_0 = __f0;
t_1 = ((v_0.f_1) ^ (1u8));
t_2 = ((v_0.f_2) ^ (1u8));
r_3 = ((t_1) | (t_2));
}
__nm_Tstrata_substrate_staged_AbandonBy::C1 => {
r_3 = 0u8;
}
__nm_Tstrata_substrate_staged_AbandonBy::C2 => {
r_3 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_3) != 0 {
r_212 = k_strata_substrate_staged_abandon_plan_88d8b879_u_k7bee0e1e();
} else {
x_4 = a0.f_2.f_0;
x_5 = __nm_bofu((((x_4.len() as u64)) as u128));
t_6 = Big::S(0i64);
t_7 = __nm_beq(x_5.clone(), t_6);
if (t_7) != 0 {
r_12 = k_strata_substrate_staged_abandon_plan_88d8b879_u_kbb15cc2c();
} else {
t_8 = Big::S(1i64);
t_9 = __nm_bsub(x_5.clone(), t_8);
t_10 = __nm_bofu((((x_4.len() as u64)) as u128));
if (((__nm_blt(t_9.clone(), Big::S(0i64))) | (__nm_ble(t_10, t_9.clone())))) != 0 {
__nm_fail("strata.substrate.staged.abandon_plan", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_11 = x_4[__nm_ix(((__nm_btos(t_9)) as u64))].clone();
r_12 = t_11.f_0;
}
x_13 = r_12;
t_14 = k_strata_kernel_limits_MAX_SCHEMA_CHANGES_7b96acc7(0u8);
t_15 = Big::S(1i64);
x_16 = __nm_bsub(t_14, t_15);
t_17 = k_strata_substrate_stages_staging_role_b2a884d3(a0.f_0.clone());
t_18 = k_strata_kernel_model_RoleId_new_e9c8ab63(t_17);
{ let __nm_s = t_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6609bc17::C0(__f0) => {
v_19 = __f0;
x_20 = k_std_int_min_dc475d91_u(a0.f_4.clone(), x_5);
t_21 = Big::S(0i64);
t_22 = __nm_bofu((((x_4.len() as u64)) as u128));
if (((__nm_blt(t_21.clone(), Big::S(0i64))) | (((__nm_blt(x_20.clone(), Big::S(0i64))) | (((__nm_blt(t_22.clone(), t_21.clone())) | (__nm_blt(__nm_bsub(t_22.clone(), t_21.clone()), x_20.clone())))))))) != 0 {
__nm_fail("strata.substrate.staged.abandon_plan", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_23 = __nm_arr_slice("strata.substrate.staged.abandon_plan", x_4, ((__nm_btos(t_21)) as u64), ((__nm_btos(x_20)) as u64));
t_24 = k_strata_substrate_staged_abandon_plan_88d8b879_u_kb8110d0a();
t_25 = t_24;
t_27 = 0u64;
t_28 = (t_23.len() as u64);
'l_L_29: loop {
__nm_tick("strata.substrate.staged.abandon_plan");
if ((((t_27) >= (t_28)) as u8)) != 0 {
break 'l_L_29;
} else {
}
t_26 = t_23[__nm_ix(t_27)].clone();
t_25 = k_std_array_concat_e9ba1a9f_u(t_25, t_26.f_2);
t_27 = (t_27).wrapping_add(1u64);
}
x_30 = t_25;
t_36 = { (Arc::new(move |_a0: Tstrata_substrate_product_OwnedEntity| -> Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering> { k_strata_substrate_staged_abandon_plan_88d8b879_u_l_31(_a0) }) as Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering>>) };
x_37 = k_std_array_sort_c01fad24_u(t_36, x_30);
t_38 = k_strata_substrate_staged_abandon_plan_88d8b879_u_k663d5f6d();
t_39 = t_38;
t_41 = 0u64;
t_42 = (x_37.len() as u64);
'l_L_43: loop {
__nm_tick("strata.substrate.staged.abandon_plan");
if ((((t_41) >= (t_42)) as u8)) != 0 {
break 'l_L_43;
} else {
}
t_40 = x_37[__nm_ix(t_41)].clone();
{ let __nm_s = t_39.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_67718ba6::C0(__f0) => {
v_44 = __f0.clone();
t_45 = k_strata_substrate_staged_removal_of_436a5267(t_40.clone());
{ let __nm_s = t_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0cd21f3c::C0(__f0) => {
v_46 = __f0;
t_47 = k_strata_substrate_staged_abandon_plan_88d8b879_u_k04ae217e();
t_48 = __nm_cat(t_40.f_0, &*{t_47});
t_49 = __nm_cat(t_48, &*{t_40.f_1});
t_50 = Tstd_Tuple2_2c085439 { f_0: t_49, f_1: v_46 };
t_51 = { let mut __t = v_44; let __v = t_50; __nm_push("strata.substrate.staged.abandon_plan", &mut __t, __v); __t };
r_53 = Tstrata_types_Result_67718ba6 { v: Arc::new(__nm_Tstrata_types_Result_67718ba6::C0(t_51)) };
}
__nm_Tstrata_types_Result_0cd21f3c::C1(__f0) => {
v_52 = __f0;
r_53 = Tstrata_types_Result_67718ba6 { v: Arc::new(__nm_Tstrata_types_Result_67718ba6::C1(v_52)) };
}
_ => {
__nm_trap();
}
}
}
r_55 = r_53;
}
__nm_Tstrata_types_Result_67718ba6::C1(__f0) => {
v_54 = __f0.clone();
r_55 = t_39;
}
_ => {
__nm_trap();
}
}
}
t_39 = r_55;
t_41 = (t_41).wrapping_add(1u64);
}
x_56 = t_39;
{ let __nm_s = x_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_67718ba6::C0(__f0) => {
v_57 = __f0;
t_58 = Big::S(0i64);
x_59 = __nm_blt(t_58, a0.f_4);
if (x_59) != 0 {
t_60 = k_strata_substrate_staged_abandon_plan_88d8b879_u_kd6b3ba35();
t_61 = __nm_cat(t_60, &*{v_19.f_0.clone()});
t_62 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C41(v_19.clone())) };
t_63 = Tstd_Tuple2_2c085439 { f_0: t_61, f_1: t_62 };
r_64 = { let mut __t = v_57; let __v = t_63; __nm_push("strata.substrate.staged.abandon_plan", &mut __t, __v); __t };
} else {
r_64 = v_57;
}
x_65 = r_64;
{ let __nm_s = a0.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_dd6e64c0::C0 => {
r_67 = k_strata_substrate_staged_abandon_plan_88d8b879_u_kb8110d0a();
}
__nm_Tstd_Option_dd6e64c0::C1(__f0) => {
v_66 = __f0.clone();
r_67 = v_66.f_3;
}
_ => {
__nm_trap();
}
}
}
x_68 = r_67;
x_69 = k_std_array_concat_e9ba1a9f_u(x_68, x_37);
if (x_59) != 0 {
t_70 = k_strata_substrate_staged_abandon_plan_88d8b879_u_k928b0ff1();
t_71 = Tstrata_substrate_product_OwnedEntity { f_0: t_70, f_1: v_19.f_0 };
r_72 = { let mut __t = x_69; let __v = t_71; __nm_push("strata.substrate.staged.abandon_plan", &mut __t, __v); __t };
} else {
r_72 = x_69;
}
x_73 = r_72;
x_74 = __nm_bofu((((x_65.len() as u64)) as u128));
t_75 = Big::S(1i64);
t_76 = __nm_bsub(x_16.clone(), t_75);
t_77 = __nm_badd(x_74.clone(), t_76);
if (__nm_beq(x_16.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.substrate.staged.abandon_plan", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_78 = __nm_bediv(t_77, x_16.clone());
t_79 = Big::S(0i64);
t_80 = k_std_array_range_b5e8a0dd_u(t_79, x_78);
t_81 = k_strata_substrate_staged_abandon_plan_88d8b879_u_k4051a9a2();
t_82 = Tstd_Tuple2_e4779fb4 { f_0: x_73, f_1: t_81 };
t_83 = Tstrata_types_Result_29bd0a64 { v: Arc::new(__nm_Tstrata_types_Result_29bd0a64::C0(t_82)) };
t_84 = t_83;
t_86 = 0u64;
t_87 = (t_80.len() as u64);
'l_L_88: loop {
__nm_tick("strata.substrate.staged.abandon_plan");
if ((((t_86) >= (t_87)) as u8)) != 0 {
break 'l_L_88;
} else {
}
t_85 = t_80[__nm_ix(t_86)].clone();
{ let __nm_s = t_84.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_29bd0a64::C0(__f0) => {
v_89 = __f0.clone();
x_90 = __nm_bmul(t_85.clone(), x_16.clone());
t_91 = __nm_bsub(x_74.clone(), x_90.clone());
x_92 = k_std_int_min_dc475d91_u(x_16.clone(), t_91);
t_93 = __nm_bofu((((x_65.len() as u64)) as u128));
if (((__nm_blt(x_90.clone(), Big::S(0i64))) | (((__nm_blt(x_92.clone(), Big::S(0i64))) | (((__nm_blt(t_93.clone(), x_90.clone())) | (__nm_blt(__nm_bsub(t_93.clone(), x_90.clone()), x_92.clone())))))))) != 0 {
__nm_fail("strata.substrate.staged.abandon_plan", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_94 = __nm_arr_slice("strata.substrate.staged.abandon_plan", x_65.clone(), ((__nm_btos(x_90)) as u64), ((__nm_btos(x_92)) as u64));
t_96 = { (Arc::new(move |_a0: Tstd_Tuple2_2c085439| -> Arc<String> { k_strata_substrate_staged_abandon_plan_88d8b879_u_l_95(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_2c085439) -> Arc<String>>) };
t_97 = Arc::new(Vec::<Arc<String>>::new());
t_98 = 0u64;
t_99 = (x_94.len() as u64);
'l_L_100: loop {
__nm_tick("strata.substrate.staged.abandon_plan");
if ((((t_98) >= (t_99)) as u8)) != 0 {
break 'l_L_100;
} else {
}
{ let __v = (&*(t_96.clone()))(x_94[__nm_ix(t_98)].clone()); __nm_push("strata.substrate.staged.abandon_plan", &mut t_97, __v); }
t_98 = (t_98).wrapping_add(1u64);
}
x_101 = t_97;
t_111 = { let __c0 = x_101; (Arc::new(move |_a0: Tstrata_substrate_product_OwnedEntity| -> u8 { k_strata_substrate_staged_abandon_plan_88d8b879_u_l_102(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> u8>) };
x_112 = k_std_array_filter_5daa710c_u(t_111, v_89.f_0);
t_113 = k_strata_substrate_staged_abandon_plan_88d8b879_u_kb8ea2c1f();
t_114 = __nm_cat(x_13.clone(), &*{t_113});
t_115 = Big::S(1i64);
t_116 = __nm_badd(t_85, t_115);
t_117 = __nm_bdec(t_116);
x_118 = __nm_cat(t_114, &*{t_117});
{ let __nm_s = a0.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_dd6e64c0::C0 => {
r_120 = k_strata_substrate_staged_abandon_plan_88d8b879_u_k176ab509();
}
__nm_Tstd_Option_dd6e64c0::C1(__f0) => {
v_119 = __f0.clone();
r_120 = v_119.f_2;
}
_ => {
__nm_trap();
}
}
}
x_121 = r_120;
t_122 = k_strata_substrate_staged_abandon_plan_88d8b879_u_kd1b9b22d();
x_123 = Tstrata_substrate_product_InstalledRecord { f_0: a0.f_0.clone(), f_1: x_118, f_2: x_121, f_3: x_112.clone(), f_4: t_122 };
x_124 = k_strata_substrate_product_InstalledRecord_b5b3db08(x_123);
{ let __nm_s = x_124;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d7f4570e::C0(__f0) => {
v_125 = __f0;
t_127 = { (Arc::new(move |_a0: Tstd_Tuple2_2c085439| -> Tstrata_types_SchemaChange { k_strata_substrate_staged_abandon_plan_88d8b879_u_l_126(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_2c085439) -> Tstrata_types_SchemaChange>) };
t_128 = Arc::new(Vec::<Tstrata_types_SchemaChange>::new());
t_129 = 0u64;
t_130 = (x_94.len() as u64);
'l_L_131: loop {
__nm_tick("strata.substrate.staged.abandon_plan");
if ((((t_129) >= (t_130)) as u8)) != 0 {
break 'l_L_131;
} else {
}
{ let __v = (&*(t_127.clone()))(x_94[__nm_ix(t_129)].clone()); __nm_push("strata.substrate.staged.abandon_plan", &mut t_128, __v); }
t_129 = (t_129).wrapping_add(1u64);
}
x_132 = t_128;
t_133 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C48(v_125)) };
x_134 = { let mut __t = x_132; let __v = t_133; __nm_push("strata.substrate.staged.abandon_plan", &mut __t, __v); __t };
t_135 = { let mut __t = v_89.f_1; let __v = x_134; __nm_push("strata.substrate.staged.abandon_plan", &mut __t, __v); __t };
t_136 = Tstd_Tuple2_e4779fb4 { f_0: x_112, f_1: t_135 };
r_139 = Tstrata_types_Result_29bd0a64 { v: Arc::new(__nm_Tstrata_types_Result_29bd0a64::C0(t_136)) };
}
__nm_Tstrata_types_Result_d7f4570e::C1(__f0) => {
v_137 = __f0;
t_138 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C3(v_137)) };
r_139 = Tstrata_types_Result_29bd0a64 { v: Arc::new(__nm_Tstrata_types_Result_29bd0a64::C1(t_138)) };
}
_ => {
__nm_trap();
}
}
}
r_141 = r_139;
}
__nm_Tstrata_types_Result_29bd0a64::C1(__f0) => {
v_140 = __f0.clone();
r_141 = t_84;
}
_ => {
__nm_trap();
}
}
}
t_84 = r_141;
t_86 = (t_86).wrapping_add(1u64);
}
x_142 = t_84;
{ let __nm_s = x_142;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_29bd0a64::C0(__f0) => {
v_143 = __f0;
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dd6e64c0::C0 => {
t_144 = k_strata_kernel_model_ProductId_new_fad5771e(a0.f_0);
{ let __nm_s = t_144;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5f6c40d2::C0(__f0) => {
v_145 = __f0;
t_146 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C49(v_145)) };
r_160 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C0(t_146)) };
}
__nm_Tstrata_types_Result_5f6c40d2::C1(__f0) => {
v_147 = __f0;
t_148 = k_strata_substrate_staged_abandon_plan_88d8b879_u_kc6392c68();
t_149 = k_strata_substrate_staged_abandon_plan_88d8b879_u_k8a06c075();
t_150 = k_strata_kernel_debug_str_366768f8(v_147.f_0);
t_151 = __nm_cat(t_149, &*{t_150});
t_152 = k_strata_substrate_staged_abandon_plan_88d8b879_u_k612809f6();
t_153 = __nm_cat(t_151, &*{t_152});
t_154 = k_strata_kernel_debug_str_366768f8(v_147.f_1);
t_155 = __nm_cat(t_153, &*{t_154});
t_156 = k_strata_substrate_staged_abandon_plan_88d8b879_u_kae2e19a6();
t_157 = __nm_cat(t_155, &*{t_156});
t_158 = __nm_cat(t_148, &*{t_157});
t_159 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C3(t_158)) };
r_160 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C1(t_159)) };
}
_ => {
__nm_trap();
}
}
}
r_168 = r_160;
}
__nm_Tstd_Option_dd6e64c0::C1(__f0) => {
v_161 = __f0;
t_162 = k_strata_substrate_product_InstalledRecord_b5b3db08(v_161);
{ let __nm_s = t_162;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d7f4570e::C0(__f0) => {
v_163 = __f0;
t_164 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C48(v_163)) };
r_167 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C0(t_164)) };
}
__nm_Tstrata_types_Result_d7f4570e::C1(__f0) => {
v_165 = __f0;
t_166 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C3(v_165)) };
r_167 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C1(t_166)) };
}
_ => {
__nm_trap();
}
}
}
r_168 = r_167;
}
_ => {
__nm_trap();
}
}
}
x_169 = r_168;
{ let __nm_s = x_169;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0cd21f3c::C0(__f0) => {
v_170 = __f0;
x_171 = __nm_bofu((((v_143.f_1.len() as u64)) as u128));
t_172 = Big::S(0i64);
t_173 = __nm_beq(x_171.clone(), t_172);
if (t_173) != 0 {
r_191 = Tstrata_types_Result_fa8d2163 { v: Arc::new(__nm_Tstrata_types_Result_fa8d2163::C0(v_143.f_1)) };
} else {
t_174 = Big::S(1i64);
t_175 = __nm_bsub(x_171.clone(), t_174);
t_176 = __nm_bofu((((v_143.f_1.len() as u64)) as u128));
if (((__nm_blt(t_175.clone(), Big::S(0i64))) | (__nm_ble(t_176, t_175.clone())))) != 0 {
__nm_fail("strata.substrate.staged.abandon_plan", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_177 = v_143.f_1[__nm_ix(((__nm_btos(t_175)) as u64))].clone();
x_178 = __nm_bofu((((x_177.len() as u64)) as u128));
t_179 = Big::S(0i64);
t_180 = Big::S(1i64);
t_181 = __nm_bsub(x_178, t_180);
t_182 = __nm_bofu((((x_177.len() as u64)) as u128));
if (((__nm_blt(t_179.clone(), Big::S(0i64))) | (((__nm_blt(t_181.clone(), Big::S(0i64))) | (((__nm_blt(t_182.clone(), t_179.clone())) | (__nm_blt(__nm_bsub(t_182.clone(), t_179.clone()), t_181.clone())))))))) != 0 {
__nm_fail("strata.substrate.staged.abandon_plan", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_183 = __nm_arr_slice("strata.substrate.staged.abandon_plan", x_177, ((__nm_btos(t_179)) as u64), ((__nm_btos(t_181)) as u64));
x_184 = { let mut __t = x_183; let __v = v_170; __nm_push("strata.substrate.staged.abandon_plan", &mut __t, __v); __t };
t_185 = Big::S(0i64);
t_186 = Big::S(1i64);
t_187 = __nm_bsub(x_171, t_186);
t_188 = __nm_bofu((((v_143.f_1.len() as u64)) as u128));
if (((__nm_blt(t_185.clone(), Big::S(0i64))) | (((__nm_blt(t_187.clone(), Big::S(0i64))) | (((__nm_blt(t_188.clone(), t_185.clone())) | (__nm_blt(__nm_bsub(t_188.clone(), t_185.clone()), t_187.clone())))))))) != 0 {
__nm_fail("strata.substrate.staged.abandon_plan", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_189 = __nm_arr_slice("strata.substrate.staged.abandon_plan", v_143.f_1, ((__nm_btos(t_185)) as u64), ((__nm_btos(t_187)) as u64));
x_190 = { let mut __t = t_189; let __v = x_184; __nm_push("strata.substrate.staged.abandon_plan", &mut __t, __v); __t };
r_191 = Tstrata_types_Result_fa8d2163 { v: Arc::new(__nm_Tstrata_types_Result_fa8d2163::C0(x_190)) };
}
r_193 = r_191;
}
__nm_Tstrata_types_Result_0cd21f3c::C1(__f0) => {
v_192 = __f0;
r_193 = Tstrata_types_Result_fa8d2163 { v: Arc::new(__nm_Tstrata_types_Result_fa8d2163::C1(v_192)) };
}
_ => {
__nm_trap();
}
}
}
r_195 = r_193;
}
__nm_Tstrata_types_Result_29bd0a64::C1(__f0) => {
v_194 = __f0;
r_195 = Tstrata_types_Result_fa8d2163 { v: Arc::new(__nm_Tstrata_types_Result_fa8d2163::C1(v_194)) };
}
_ => {
__nm_trap();
}
}
}
r_197 = r_195;
}
__nm_Tstrata_types_Result_67718ba6::C1(__f0) => {
v_196 = __f0;
r_197 = Tstrata_types_Result_fa8d2163 { v: Arc::new(__nm_Tstrata_types_Result_fa8d2163::C1(v_196)) };
}
_ => {
__nm_trap();
}
}
}
r_211 = r_197;
}
__nm_Tstrata_types_Result_6609bc17::C1(__f0) => {
v_198 = __f0;
t_199 = k_strata_substrate_staged_abandon_plan_88d8b879_u_k088d32e1();
t_200 = k_strata_substrate_staged_abandon_plan_88d8b879_u_k8a06c075();
t_201 = k_strata_kernel_debug_str_366768f8(v_198.f_0);
t_202 = __nm_cat(t_200, &*{t_201});
t_203 = k_strata_substrate_staged_abandon_plan_88d8b879_u_k612809f6();
t_204 = __nm_cat(t_202, &*{t_203});
t_205 = k_strata_kernel_debug_str_366768f8(v_198.f_1);
t_206 = __nm_cat(t_204, &*{t_205});
t_207 = k_strata_substrate_staged_abandon_plan_88d8b879_u_kae2e19a6();
t_208 = __nm_cat(t_206, &*{t_207});
t_209 = __nm_cat(t_199, &*{t_208});
t_210 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C3(t_209)) };
r_211 = Tstrata_types_Result_fa8d2163 { v: Arc::new(__nm_Tstrata_types_Result_fa8d2163::C1(t_210)) };
}
_ => {
__nm_trap();
}
}
}
r_212 = r_211;
}
return r_212;
}

fn k_strata_substrate_staged_abandon_plan_88d8b879_u_k04ae217e__nm_init() -> Arc<String> {
return Arc::new(String::from(":"));
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_u_k04ae217e() -> Arc<String> { __nm_konst(5407459161883084835u64, "k_strata_substrate_staged_abandon_plan_88d8b879_u_k04ae217e", k_strata_substrate_staged_abandon_plan_88d8b879_u_k04ae217e__nm_init) }

fn k_strata_substrate_staged_abandon_plan_88d8b879_u_k088d32e1__nm_init() -> Arc<String> {
return Arc::new(String::from("the staging role name: "));
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_u_k088d32e1() -> Arc<String> { __nm_konst(8043114934864753575u64, "k_strata_substrate_staged_abandon_plan_88d8b879_u_k088d32e1", k_strata_substrate_staged_abandon_plan_88d8b879_u_k088d32e1__nm_init) }

fn k_strata_substrate_staged_abandon_plan_88d8b879_u_k176ab509__nm_init() -> Tstd_Option_85a400cc {
return Tstd_Option_85a400cc { v: Arc::new(__nm_Tstd_Option_85a400cc::C0) };
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_u_k176ab509() -> Tstd_Option_85a400cc { __nm_konst(12655880187948455250u64, "k_strata_substrate_staged_abandon_plan_88d8b879_u_k176ab509", k_strata_substrate_staged_abandon_plan_88d8b879_u_k176ab509__nm_init) }

fn k_strata_substrate_staged_abandon_plan_88d8b879_u_k4051a9a2__nm_init() -> Arc<Vec<Arc<Vec<Tstrata_types_SchemaChange>>>> {
return Arc::new(Vec::<Arc<Vec<Tstrata_types_SchemaChange>>>::new());
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_u_k4051a9a2() -> Arc<Vec<Arc<Vec<Tstrata_types_SchemaChange>>>> { __nm_konst(2194090873284170507u64, "k_strata_substrate_staged_abandon_plan_88d8b879_u_k4051a9a2", k_strata_substrate_staged_abandon_plan_88d8b879_u_k4051a9a2__nm_init) }

fn k_strata_substrate_staged_abandon_plan_88d8b879_u_k612809f6__nm_init() -> Arc<String> {
return Arc::new(String::from(", constraint: "));
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_u_k612809f6() -> Arc<String> { __nm_konst(14310284033226806459u64, "k_strata_substrate_staged_abandon_plan_88d8b879_u_k612809f6", k_strata_substrate_staged_abandon_plan_88d8b879_u_k612809f6__nm_init) }

fn k_strata_substrate_staged_abandon_plan_88d8b879_u_k663d5f6d__nm_init() -> Tstrata_types_Result_67718ba6 {
let mut t_0: Arc<Vec<Tstd_Tuple2_2c085439>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_2c085439>::new());
return Tstrata_types_Result_67718ba6 { v: Arc::new(__nm_Tstrata_types_Result_67718ba6::C0(t_0)) };
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_u_k663d5f6d() -> Tstrata_types_Result_67718ba6 { __nm_konst(8327380144300219883u64, "k_strata_substrate_staged_abandon_plan_88d8b879_u_k663d5f6d", k_strata_substrate_staged_abandon_plan_88d8b879_u_k663d5f6d__nm_init) }

fn k_strata_substrate_staged_abandon_plan_88d8b879_u_k7bee0e1e__nm_init() -> Tstrata_types_Result_fa8d2163 {
let mut t_0: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
t_0 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C2(Arc::new(String::from("abandoning a staged upgrade needs an owner with step-up")))) };
return Tstrata_types_Result_fa8d2163 { v: Arc::new(__nm_Tstrata_types_Result_fa8d2163::C1(t_0)) };
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_u_k7bee0e1e() -> Tstrata_types_Result_fa8d2163 { __nm_konst(13570890358633446252u64, "k_strata_substrate_staged_abandon_plan_88d8b879_u_k7bee0e1e", k_strata_substrate_staged_abandon_plan_88d8b879_u_k7bee0e1e__nm_init) }

fn k_strata_substrate_staged_abandon_plan_88d8b879_u_k8a06c075__nm_init() -> Arc<String> {
return Arc::new(String::from("TypeConstraintViolation { type_id: "));
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_u_k8a06c075() -> Arc<String> { __nm_konst(15784093311213150162u64, "k_strata_substrate_staged_abandon_plan_88d8b879_u_k8a06c075", k_strata_substrate_staged_abandon_plan_88d8b879_u_k8a06c075__nm_init) }

fn k_strata_substrate_staged_abandon_plan_88d8b879_u_k928b0ff1__nm_init() -> Arc<String> {
return Arc::new(String::from("role"));
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_u_k928b0ff1() -> Arc<String> { __nm_konst(17720107787421852565u64, "k_strata_substrate_staged_abandon_plan_88d8b879_u_k928b0ff1", k_strata_substrate_staged_abandon_plan_88d8b879_u_k928b0ff1__nm_init) }

fn k_strata_substrate_staged_abandon_plan_88d8b879_u_kae2e19a6__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_u_kae2e19a6() -> Arc<String> { __nm_konst(6396976211218152787u64, "k_strata_substrate_staged_abandon_plan_88d8b879_u_kae2e19a6", k_strata_substrate_staged_abandon_plan_88d8b879_u_kae2e19a6__nm_init) }

fn k_strata_substrate_staged_abandon_plan_88d8b879_u_kb8110d0a__nm_init() -> Arc<Vec<Tstrata_substrate_product_OwnedEntity>> {
return Arc::new(Vec::<Tstrata_substrate_product_OwnedEntity>::new());
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_u_kb8110d0a() -> Arc<Vec<Tstrata_substrate_product_OwnedEntity>> { __nm_konst(1277043943360668978u64, "k_strata_substrate_staged_abandon_plan_88d8b879_u_kb8110d0a", k_strata_substrate_staged_abandon_plan_88d8b879_u_kb8110d0a__nm_init) }

fn k_strata_substrate_staged_abandon_plan_88d8b879_u_kb8ea2c1f__nm_init() -> Arc<String> {
return Arc::new(String::from("-abandon."));
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_u_kb8ea2c1f() -> Arc<String> { __nm_konst(18321056794774207322u64, "k_strata_substrate_staged_abandon_plan_88d8b879_u_kb8ea2c1f", k_strata_substrate_staged_abandon_plan_88d8b879_u_kb8ea2c1f__nm_init) }

fn k_strata_substrate_staged_abandon_plan_88d8b879_u_kbb15cc2c__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_u_kbb15cc2c() -> Arc<String> { __nm_konst(17543028421391037223u64, "k_strata_substrate_staged_abandon_plan_88d8b879_u_kbb15cc2c", k_strata_substrate_staged_abandon_plan_88d8b879_u_kbb15cc2c__nm_init) }

fn k_strata_substrate_staged_abandon_plan_88d8b879_u_kc6392c68__nm_init() -> Arc<String> {
return Arc::new(String::from("the product id: "));
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_u_kc6392c68() -> Arc<String> { __nm_konst(15068354224403345591u64, "k_strata_substrate_staged_abandon_plan_88d8b879_u_kc6392c68", k_strata_substrate_staged_abandon_plan_88d8b879_u_kc6392c68__nm_init) }

fn k_strata_substrate_staged_abandon_plan_88d8b879_u_kd1b9b22d__nm_init() -> Tstd_Option_dc91a3d8 {
return Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_u_kd1b9b22d() -> Tstd_Option_dc91a3d8 { __nm_konst(14533547917631790228u64, "k_strata_substrate_staged_abandon_plan_88d8b879_u_kd1b9b22d", k_strata_substrate_staged_abandon_plan_88d8b879_u_kd1b9b22d__nm_init) }

fn k_strata_substrate_staged_abandon_plan_88d8b879_u_kd6b3ba35__nm_init() -> Arc<String> {
return Arc::new(String::from("role:"));
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_u_kd6b3ba35() -> Arc<String> { __nm_konst(8001877987218397681u64, "k_strata_substrate_staged_abandon_plan_88d8b879_u_kd6b3ba35", k_strata_substrate_staged_abandon_plan_88d8b879_u_kd6b3ba35__nm_init) }

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_u_l_102(mut cp_109: Arc<Vec<Arc<String>>>, mut a0: Tstrata_substrate_product_OwnedEntity) -> u8 {
let mut t_108: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_110: u8 = 0u8;
t_108 = { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_substrate_staged_abandon_plan_88d8b879_u_l_103(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_110 = k_std_array_any_2cbde623_u(t_108, cp_109);
return ((t_110) ^ (1u8));
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_u_l_103(mut cp_104: Tstrata_substrate_product_OwnedEntity, mut a0: Arc<String>) -> u8 {
let mut t_105: Arc<String> = Arc::new(String::new());
let mut t_106: Arc<String> = Arc::new(String::new());
let mut t_107: Arc<String> = Arc::new(String::new());
t_105 = k_strata_substrate_staged_abandon_plan_88d8b879_u_k04ae217e();
t_106 = __nm_cat(cp_104.f_0, &*{t_105});
t_107 = __nm_cat(t_106, &*{cp_104.f_1});
return __nm_seq(&*{a0}, &*{t_107});
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_u_l_126(mut a0: Tstd_Tuple2_2c085439) -> Tstrata_types_SchemaChange {
return a0.f_1;
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_u_l_31(mut a0: Tstrata_substrate_product_OwnedEntity) -> Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_substrate_product_OwnedEntity| -> Tstd_Ordering { k_strata_substrate_staged_abandon_plan_88d8b879_u_l_32(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering>) };
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_u_l_32(mut cp_33: Tstrata_substrate_product_OwnedEntity, mut a0: Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering {
let mut t_34: u8 = 0u8;
let mut t_35: u8 = 0u8;
t_34 = k_strata_substrate_staged_removal_rank_9bd9ab7a(cp_33.f_0);
t_35 = k_strata_substrate_staged_removal_rank_9bd9ab7a(a0.f_0);
return k_std_cmp_u8_a8bc51a4_u(t_34, t_35);
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_u_l_95(mut a0: Tstd_Tuple2_2c085439) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_substrate_staged_expire_6104e5b1(mut a0: Tstrata_substrate_staged_StagedJob) -> Arc<dyn Fn(i64) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: i64| -> u8 { k_strata_substrate_staged_expire_6104e5b1_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(i64) -> u8>) };
}

pub fn k_strata_substrate_staged_expire_6104e5b1_l_0(mut cp_1: Tstrata_substrate_staged_StagedJob, mut a0: i64) -> u8 {
let mut v_2: i64 = 0i64;
let mut v_3: Arc<String> = Arc::new(String::new());
let mut r_4: u8 = 0u8;
let mut t_5: i64 = 0i64;
let mut t_6: u8 = 0u8;
{ let __nm_s = cp_1.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_substrate_staged_JobState::C0 => {
r_4 = 0u8;
}
__nm_Tstrata_substrate_staged_JobState::C1(__f0) => {
v_2 = __f0;
r_4 = 1u8;
}
__nm_Tstrata_substrate_staged_JobState::C2 => {
r_4 = 0u8;
}
__nm_Tstrata_substrate_staged_JobState::C3(__f0) => {
v_3 = __f0;
r_4 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_5 = cp_1.f_5.f_2;
t_6 = (((a0) > (t_5)) as u8);
return ((r_4) & (t_6));
}

pub fn k_strata_substrate_staged_expire_6104e5b1_u(mut a0: Tstrata_substrate_staged_StagedJob, mut a1: i64) -> u8 {
let mut v_0: i64 = 0i64;
let mut v_1: Arc<String> = Arc::new(String::new());
let mut r_2: u8 = 0u8;
let mut t_3: i64 = 0i64;
let mut t_4: u8 = 0u8;
{ let __nm_s = a0.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_substrate_staged_JobState::C0 => {
r_2 = 0u8;
}
__nm_Tstrata_substrate_staged_JobState::C1(__f0) => {
v_0 = __f0;
r_2 = 1u8;
}
__nm_Tstrata_substrate_staged_JobState::C2 => {
r_2 = 0u8;
}
__nm_Tstrata_substrate_staged_JobState::C3(__f0) => {
v_1 = __f0;
r_2 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_3 = a0.f_5.f_2;
t_4 = (((a1) > (t_3)) as u8);
return ((r_2) & (t_4));
}

pub fn k_strata_substrate_staged_mark_abandoned_2d1bbd56(mut a0: Tstrata_substrate_staged_StagedJob) -> Arc<dyn Fn(Tstrata_substrate_staged_AbandonBy) -> Tstd_Tuple2_8731ca93> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_substrate_staged_AbandonBy| -> Tstd_Tuple2_8731ca93 { k_strata_substrate_staged_mark_abandoned_2d1bbd56_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_substrate_staged_AbandonBy) -> Tstd_Tuple2_8731ca93>) };
}

fn k_strata_substrate_staged_mark_abandoned_2d1bbd56_k2c45e1e0__nm_init() -> Arc<String> {
return Arc::new(String::from("abandoned by "));
}

pub fn k_strata_substrate_staged_mark_abandoned_2d1bbd56_k2c45e1e0() -> Arc<String> { __nm_konst(7290846801400294207u64, "k_strata_substrate_staged_mark_abandoned_2d1bbd56_k2c45e1e0", k_strata_substrate_staged_mark_abandoned_2d1bbd56_k2c45e1e0__nm_init) }

fn k_strata_substrate_staged_mark_abandoned_2d1bbd56_k50d801c6__nm_init() -> Arc<String> {
return Arc::new(String::from("abandoned for a security upgrade under the pre-authorisation"));
}

pub fn k_strata_substrate_staged_mark_abandoned_2d1bbd56_k50d801c6() -> Arc<String> { __nm_konst(6874588536562348572u64, "k_strata_substrate_staged_mark_abandoned_2d1bbd56_k50d801c6", k_strata_substrate_staged_mark_abandoned_2d1bbd56_k50d801c6__nm_init) }

fn k_strata_substrate_staged_mark_abandoned_2d1bbd56_kd52560cf__nm_init() -> Arc<String> {
return Arc::new(String::from("abandoned automatically after the approval period"));
}

pub fn k_strata_substrate_staged_mark_abandoned_2d1bbd56_kd52560cf() -> Arc<String> { __nm_konst(11419477115673423611u64, "k_strata_substrate_staged_mark_abandoned_2d1bbd56_kd52560cf", k_strata_substrate_staged_mark_abandoned_2d1bbd56_kd52560cf__nm_init) }

pub fn k_strata_substrate_staged_mark_abandoned_2d1bbd56_l_0(mut cp_5: Tstrata_substrate_staged_StagedJob, mut a0: Tstrata_substrate_staged_AbandonBy) -> Tstd_Tuple2_8731ca93 {
let mut v_1: Tstrata_substrate_staged_Authority = Tstrata_substrate_staged_Authority::__nm_zero();
let mut t_2: Arc<String> = Arc::new(String::new());
let mut r_3: Arc<String> = Arc::new(String::new());
let mut x_4: Arc<String> = Arc::new(String::new());
let mut t_6: Tstrata_substrate_staged_Notice = Tstrata_substrate_staged_Notice::__nm_zero();
let mut t_7: Tstrata_substrate_staged_JobState = Tstrata_substrate_staged_JobState::__nm_zero();
let mut t_8: Tstrata_substrate_staged_StagedJob = Tstrata_substrate_staged_StagedJob::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_substrate_staged_AbandonBy::C0(__f0) => {
v_1 = __f0;
t_2 = k_strata_substrate_staged_mark_abandoned_2d1bbd56_k2c45e1e0();
r_3 = __nm_cat(t_2, &*{v_1.f_0});
}
__nm_Tstrata_substrate_staged_AbandonBy::C1 => {
r_3 = k_strata_substrate_staged_mark_abandoned_2d1bbd56_k50d801c6();
}
__nm_Tstrata_substrate_staged_AbandonBy::C2 => {
r_3 = k_strata_substrate_staged_mark_abandoned_2d1bbd56_kd52560cf();
}
_ => {
__nm_trap();
}
}
}
x_4 = r_3;
t_6 = Tstrata_substrate_staged_Notice { f_0: cp_5.f_0.clone(), f_1: x_4.clone() };
t_7 = Tstrata_substrate_staged_JobState { v: Arc::new(__nm_Tstrata_substrate_staged_JobState::C3(x_4)) };
t_8 = Tstrata_substrate_staged_StagedJob { f_0: cp_5.f_0, f_1: cp_5.f_1, f_2: cp_5.f_2, f_3: cp_5.f_3, f_4: cp_5.f_4, f_5: cp_5.f_5, f_6: t_7 };
return Tstd_Tuple2_8731ca93 { f_0: t_6, f_1: t_8 };
}

pub fn k_strata_substrate_staged_mark_abandoned_2d1bbd56_u(mut a0: Tstrata_substrate_staged_StagedJob, mut a1: Tstrata_substrate_staged_AbandonBy) -> Tstd_Tuple2_8731ca93 {
let mut v_0: Tstrata_substrate_staged_Authority = Tstrata_substrate_staged_Authority::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut r_2: Arc<String> = Arc::new(String::new());
let mut x_3: Arc<String> = Arc::new(String::new());
let mut t_4: Tstrata_substrate_staged_Notice = Tstrata_substrate_staged_Notice::__nm_zero();
let mut t_5: Tstrata_substrate_staged_JobState = Tstrata_substrate_staged_JobState::__nm_zero();
let mut t_6: Tstrata_substrate_staged_StagedJob = Tstrata_substrate_staged_StagedJob::__nm_zero();
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_substrate_staged_AbandonBy::C0(__f0) => {
v_0 = __f0;
t_1 = k_strata_substrate_staged_mark_abandoned_2d1bbd56_u_kbdd12545();
r_2 = __nm_cat(t_1, &*{v_0.f_0});
}
__nm_Tstrata_substrate_staged_AbandonBy::C1 => {
r_2 = k_strata_substrate_staged_mark_abandoned_2d1bbd56_u_kf085b880();
}
__nm_Tstrata_substrate_staged_AbandonBy::C2 => {
r_2 = k_strata_substrate_staged_mark_abandoned_2d1bbd56_u_k75dc4e60();
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
t_4 = Tstrata_substrate_staged_Notice { f_0: a0.f_0.clone(), f_1: x_3.clone() };
t_5 = Tstrata_substrate_staged_JobState { v: Arc::new(__nm_Tstrata_substrate_staged_JobState::C3(x_3)) };
t_6 = Tstrata_substrate_staged_StagedJob { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: t_5 };
return Tstd_Tuple2_8731ca93 { f_0: t_4, f_1: t_6 };
}

fn k_strata_substrate_staged_mark_abandoned_2d1bbd56_u_k75dc4e60__nm_init() -> Arc<String> {
return Arc::new(String::from("abandoned automatically after the approval period"));
}

pub fn k_strata_substrate_staged_mark_abandoned_2d1bbd56_u_k75dc4e60() -> Arc<String> { __nm_konst(5589932581143101777u64, "k_strata_substrate_staged_mark_abandoned_2d1bbd56_u_k75dc4e60", k_strata_substrate_staged_mark_abandoned_2d1bbd56_u_k75dc4e60__nm_init) }

fn k_strata_substrate_staged_mark_abandoned_2d1bbd56_u_kbdd12545__nm_init() -> Arc<String> {
return Arc::new(String::from("abandoned by "));
}

pub fn k_strata_substrate_staged_mark_abandoned_2d1bbd56_u_kbdd12545() -> Arc<String> { __nm_konst(7829975791761860192u64, "k_strata_substrate_staged_mark_abandoned_2d1bbd56_u_kbdd12545", k_strata_substrate_staged_mark_abandoned_2d1bbd56_u_kbdd12545__nm_init) }

fn k_strata_substrate_staged_mark_abandoned_2d1bbd56_u_kf085b880__nm_init() -> Arc<String> {
return Arc::new(String::from("abandoned for a security upgrade under the pre-authorisation"));
}

pub fn k_strata_substrate_staged_mark_abandoned_2d1bbd56_u_kf085b880() -> Arc<String> { __nm_konst(18084665192746972492u64, "k_strata_substrate_staged_mark_abandoned_2d1bbd56_u_kf085b880", k_strata_substrate_staged_mark_abandoned_2d1bbd56_u_kf085b880__nm_init) }

pub fn k_strata_substrate_staged_pre_authorised_a_ddcab20b(mut a0: Tstrata_substrate_staged_StagedJob) -> Arc<dyn Fn(Tstrata_substrate_staged_StagingPolicy) -> Arc<dyn Fn(u8) -> u8>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_substrate_staged_StagingPolicy| -> Arc<dyn Fn(u8) -> u8> { k_strata_substrate_staged_pre_authorised_a_ddcab20b_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_substrate_staged_StagingPolicy) -> Arc<dyn Fn(u8) -> u8>>) };
}

pub fn k_strata_substrate_staged_pre_authorised_a_ddcab20b_l_0(mut cp_8: Tstrata_substrate_staged_StagedJob, mut a0: Tstrata_substrate_staged_StagingPolicy) -> Arc<dyn Fn(u8) -> u8> {
return { let __c0 = a0; let __c1 = cp_8; (Arc::new(move |_a0: u8| -> u8 { k_strata_substrate_staged_pre_authorised_a_ddcab20b_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(u8) -> u8>) };
}

pub fn k_strata_substrate_staged_pre_authorised_a_ddcab20b_l_1(mut cp_2: Tstrata_substrate_staged_StagingPolicy, mut cp_3: Tstrata_substrate_staged_StagedJob, mut a0: u8) -> u8 {
let mut v_4: i64 = 0i64;
let mut v_5: Arc<String> = Arc::new(String::new());
let mut r_6: u8 = 0u8;
let mut t_7: u8 = 0u8;
{ let __nm_s = cp_3.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_substrate_staged_JobState::C0 => {
r_6 = 0u8;
}
__nm_Tstrata_substrate_staged_JobState::C1(__f0) => {
v_4 = __f0;
r_6 = 1u8;
}
__nm_Tstrata_substrate_staged_JobState::C2 => {
r_6 = 0u8;
}
__nm_Tstrata_substrate_staged_JobState::C3(__f0) => {
v_5 = __f0;
r_6 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_7 = ((a0) & (r_6));
return ((cp_2.f_2) & (t_7));
}

pub fn k_strata_substrate_staged_pre_authorised_a_ddcab20b_u(mut a0: Tstrata_substrate_staged_StagedJob, mut a1: Tstrata_substrate_staged_StagingPolicy, mut a2: u8) -> u8 {
let mut v_0: i64 = 0i64;
let mut v_1: Arc<String> = Arc::new(String::new());
let mut r_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
{ let __nm_s = a0.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_substrate_staged_JobState::C0 => {
r_2 = 0u8;
}
__nm_Tstrata_substrate_staged_JobState::C1(__f0) => {
v_0 = __f0;
r_2 = 1u8;
}
__nm_Tstrata_substrate_staged_JobState::C2 => {
r_2 = 0u8;
}
__nm_Tstrata_substrate_staged_JobState::C3(__f0) => {
v_1 = __f0;
r_2 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_3 = ((a2) & (r_2));
return ((a1.f_2) & (t_3));
}

pub fn k_strata_substrate_staged_refuse_while_sta_10fa760a(mut a0: Tstd_Option_a4ec3792) -> Tstrata_types_Result_3a53b8bc {
let mut v_0: Tstrata_substrate_staged_StagedJob = Tstrata_substrate_staged_StagedJob::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut v_6: i64 = 0i64;
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut v_12: Arc<String> = Arc::new(String::new());
let mut r_13: Tstrata_types_Result_3a53b8bc = Tstrata_types_Result_3a53b8bc::__nm_zero();
let mut r_14: Tstrata_types_Result_3a53b8bc = Tstrata_types_Result_3a53b8bc::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a4ec3792::C0 => {
r_14 = k_strata_substrate_staged_refuse_while_sta_10fa760a_k06f57153();
}
__nm_Tstd_Option_a4ec3792::C1(__f0) => {
v_0 = __f0;
{ let __nm_s = v_0.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_substrate_staged_JobState::C0 => {
t_1 = k_strata_substrate_staged_refuse_while_sta_10fa760a_k9d2cf0f0();
t_2 = __nm_cat(t_1, &*{v_0.f_0});
t_3 = k_strata_substrate_staged_refuse_while_sta_10fa760a_k66253653();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C1(t_4)) };
r_13 = Tstrata_types_Result_3a53b8bc { v: Arc::new(__nm_Tstrata_types_Result_3a53b8bc::C1(t_5)) };
}
__nm_Tstrata_substrate_staged_JobState::C1(__f0) => {
v_6 = __f0;
t_7 = k_strata_substrate_staged_refuse_while_sta_10fa760a_k9d2cf0f0();
t_8 = __nm_cat(t_7, &*{v_0.f_0});
t_9 = k_strata_substrate_staged_refuse_while_sta_10fa760a_k66253653();
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C1(t_10)) };
r_13 = Tstrata_types_Result_3a53b8bc { v: Arc::new(__nm_Tstrata_types_Result_3a53b8bc::C1(t_11)) };
}
__nm_Tstrata_substrate_staged_JobState::C2 => {
r_13 = k_strata_substrate_staged_refuse_while_sta_10fa760a_k06f57153();
}
__nm_Tstrata_substrate_staged_JobState::C3(__f0) => {
v_12 = __f0;
r_13 = k_strata_substrate_staged_refuse_while_sta_10fa760a_k06f57153();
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

fn k_strata_substrate_staged_refuse_while_sta_10fa760a_k06f57153__nm_init() -> Tstrata_types_Result_3a53b8bc {
return Tstrata_types_Result_3a53b8bc { v: Arc::new(__nm_Tstrata_types_Result_3a53b8bc::C0(0u8)) };
}

pub fn k_strata_substrate_staged_refuse_while_sta_10fa760a_k06f57153() -> Tstrata_types_Result_3a53b8bc { __nm_konst(12598398625561675663u64, "k_strata_substrate_staged_refuse_while_sta_10fa760a_k06f57153", k_strata_substrate_staged_refuse_while_sta_10fa760a_k06f57153__nm_init) }

fn k_strata_substrate_staged_refuse_while_sta_10fa760a_k66253653__nm_init() -> Arc<String> {
return Arc::new(String::from(" is being upgraded in stages; the owner may abandon the upgrade"));
}

pub fn k_strata_substrate_staged_refuse_while_sta_10fa760a_k66253653() -> Arc<String> { __nm_konst(6124868365390140329u64, "k_strata_substrate_staged_refuse_while_sta_10fa760a_k66253653", k_strata_substrate_staged_refuse_while_sta_10fa760a_k66253653__nm_init) }

fn k_strata_substrate_staged_refuse_while_sta_10fa760a_k9d2cf0f0__nm_init() -> Arc<String> {
return Arc::new(String::from("the product "));
}

pub fn k_strata_substrate_staged_refuse_while_sta_10fa760a_k9d2cf0f0() -> Arc<String> { __nm_konst(4911769116468678831u64, "k_strata_substrate_staged_refuse_while_sta_10fa760a_k9d2cf0f0", k_strata_substrate_staged_refuse_while_sta_10fa760a_k9d2cf0f0__nm_init) }

pub fn k_strata_substrate_staged_removal_of_436a5267(mut a0: Tstrata_substrate_product_OwnedEntity) -> Tstrata_types_Result_0cd21f3c {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: u8 = 0u8;
let mut t_2: Tstrata_types_Result_865db7f6 = Tstrata_types_Result_865db7f6::__nm_zero();
let mut v_3: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_4: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut v_5: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_19: Tstrata_types_Result_0cd21f3c = Tstrata_types_Result_0cd21f3c::__nm_zero();
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: u8 = 0u8;
let mut t_22: Tstrata_types_Result_1c3ddf09 = Tstrata_types_Result_1c3ddf09::__nm_zero();
let mut v_23: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_24: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut v_25: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_39: Tstrata_types_Result_0cd21f3c = Tstrata_types_Result_0cd21f3c::__nm_zero();
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: u8 = 0u8;
let mut t_42: Tstrata_types_Result_b9edf8d0 = Tstrata_types_Result_b9edf8d0::__nm_zero();
let mut v_43: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_44: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut v_45: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Arc<String> = Arc::new(String::new());
let mut t_54: Arc<String> = Arc::new(String::new());
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_59: Tstrata_types_Result_0cd21f3c = Tstrata_types_Result_0cd21f3c::__nm_zero();
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: u8 = 0u8;
let mut t_62: Tstrata_types_Result_0b321b9f = Tstrata_types_Result_0b321b9f::__nm_zero();
let mut v_63: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_64: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut v_65: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: Arc<String> = Arc::new(String::new());
let mut t_75: Arc<String> = Arc::new(String::new());
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_79: Tstrata_types_Result_0cd21f3c = Tstrata_types_Result_0cd21f3c::__nm_zero();
let mut t_80: Arc<String> = Arc::new(String::new());
let mut t_81: u8 = 0u8;
let mut t_82: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_83: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: u8 = 0u8;
let mut t_86: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_87: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: u8 = 0u8;
let mut t_90: Tstrata_types_Result_7a93bc8b = Tstrata_types_Result_7a93bc8b::__nm_zero();
let mut v_91: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_92: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut v_93: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: Arc<String> = Arc::new(String::new());
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: Arc<String> = Arc::new(String::new());
let mut t_99: Arc<String> = Arc::new(String::new());
let mut t_100: Arc<String> = Arc::new(String::new());
let mut t_101: Arc<String> = Arc::new(String::new());
let mut t_102: Arc<String> = Arc::new(String::new());
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Arc<String> = Arc::new(String::new());
let mut t_106: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_107: Tstrata_types_Result_0cd21f3c = Tstrata_types_Result_0cd21f3c::__nm_zero();
let mut t_108: Arc<String> = Arc::new(String::new());
let mut t_109: Arc<String> = Arc::new(String::new());
let mut t_110: Arc<String> = Arc::new(String::new());
let mut t_111: Arc<String> = Arc::new(String::new());
let mut t_112: Arc<String> = Arc::new(String::new());
let mut t_113: Arc<String> = Arc::new(String::new());
let mut t_114: Arc<String> = Arc::new(String::new());
let mut t_115: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_116: Tstrata_types_Result_0cd21f3c = Tstrata_types_Result_0cd21f3c::__nm_zero();
let mut r_117: Tstrata_types_Result_0cd21f3c = Tstrata_types_Result_0cd21f3c::__nm_zero();
let mut r_118: Tstrata_types_Result_0cd21f3c = Tstrata_types_Result_0cd21f3c::__nm_zero();
let mut r_119: Tstrata_types_Result_0cd21f3c = Tstrata_types_Result_0cd21f3c::__nm_zero();
let mut r_120: Tstrata_types_Result_0cd21f3c = Tstrata_types_Result_0cd21f3c::__nm_zero();
let mut r_121: Tstrata_types_Result_0cd21f3c = Tstrata_types_Result_0cd21f3c::__nm_zero();
let mut r_122: Tstrata_types_Result_0cd21f3c = Tstrata_types_Result_0cd21f3c::__nm_zero();
t_0 = k_strata_substrate_staged_removal_of_436a5267_k072e9d50();
t_1 = __nm_seq(&*{a0.f_0.clone()}, &*{t_0});
if (t_1) != 0 {
t_2 = k_strata_kernel_model_TenantOperationId_ne_9495c60e(a0.f_1.clone());
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_865db7f6::C0(__f0) => {
v_3 = __f0;
t_4 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C21(v_3)) };
r_19 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C0(t_4)) };
}
__nm_Tstrata_types_Result_865db7f6::C1(__f0) => {
v_5 = __f0;
t_6 = k_strata_substrate_staged_removal_of_436a5267_k41803170();
t_7 = __nm_cat(a0.f_1, &*{t_6});
t_8 = k_strata_substrate_staged_removal_of_436a5267_k36675a90();
t_9 = k_strata_kernel_debug_str_366768f8(v_5.f_0);
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = k_strata_substrate_staged_removal_of_436a5267_k48d8b894();
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = k_strata_kernel_debug_str_366768f8(v_5.f_1);
t_14 = __nm_cat(t_12, &*{t_13});
t_15 = k_strata_substrate_staged_removal_of_436a5267_kf0617163();
t_16 = __nm_cat(t_14, &*{t_15});
t_17 = __nm_cat(t_7, &*{t_16});
t_18 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C3(t_17)) };
r_19 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C1(t_18)) };
}
_ => {
__nm_trap();
}
}
}
r_122 = r_19;
} else {
t_20 = k_strata_substrate_staged_removal_of_436a5267_k63d2c0ec();
t_21 = __nm_seq(&*{a0.f_0.clone()}, &*{t_20});
if (t_21) != 0 {
t_22 = k_strata_kernel_model_QueryId_new_c545d61a(a0.f_1.clone());
{ let __nm_s = t_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
v_23 = __f0;
t_24 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C13(v_23)) };
r_39 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C0(t_24)) };
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
v_25 = __f0;
t_26 = k_strata_substrate_staged_removal_of_436a5267_k41803170();
t_27 = __nm_cat(a0.f_1, &*{t_26});
t_28 = k_strata_substrate_staged_removal_of_436a5267_k36675a90();
t_29 = k_strata_kernel_debug_str_366768f8(v_25.f_0);
t_30 = __nm_cat(t_28, &*{t_29});
t_31 = k_strata_substrate_staged_removal_of_436a5267_k48d8b894();
t_32 = __nm_cat(t_30, &*{t_31});
t_33 = k_strata_kernel_debug_str_366768f8(v_25.f_1);
t_34 = __nm_cat(t_32, &*{t_33});
t_35 = k_strata_substrate_staged_removal_of_436a5267_kf0617163();
t_36 = __nm_cat(t_34, &*{t_35});
t_37 = __nm_cat(t_27, &*{t_36});
t_38 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C3(t_37)) };
r_39 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C1(t_38)) };
}
_ => {
__nm_trap();
}
}
}
r_121 = r_39;
} else {
t_40 = k_strata_substrate_staged_removal_of_436a5267_k36d09e6b();
t_41 = __nm_seq(&*{a0.f_0.clone()}, &*{t_40});
if (t_41) != 0 {
t_42 = k_strata_kernel_model_ViewId_new_6587dc4d(a0.f_1.clone());
{ let __nm_s = t_42;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b9edf8d0::C0(__f0) => {
v_43 = __f0;
t_44 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C15(v_43)) };
r_59 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C0(t_44)) };
}
__nm_Tstrata_types_Result_b9edf8d0::C1(__f0) => {
v_45 = __f0;
t_46 = k_strata_substrate_staged_removal_of_436a5267_k41803170();
t_47 = __nm_cat(a0.f_1, &*{t_46});
t_48 = k_strata_substrate_staged_removal_of_436a5267_k36675a90();
t_49 = k_strata_kernel_debug_str_366768f8(v_45.f_0);
t_50 = __nm_cat(t_48, &*{t_49});
t_51 = k_strata_substrate_staged_removal_of_436a5267_k48d8b894();
t_52 = __nm_cat(t_50, &*{t_51});
t_53 = k_strata_kernel_debug_str_366768f8(v_45.f_1);
t_54 = __nm_cat(t_52, &*{t_53});
t_55 = k_strata_substrate_staged_removal_of_436a5267_kf0617163();
t_56 = __nm_cat(t_54, &*{t_55});
t_57 = __nm_cat(t_47, &*{t_56});
t_58 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C3(t_57)) };
r_59 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C1(t_58)) };
}
_ => {
__nm_trap();
}
}
}
r_120 = r_59;
} else {
t_60 = k_strata_substrate_staged_removal_of_436a5267_k76a3e401();
t_61 = __nm_seq(&*{a0.f_0.clone()}, &*{t_60});
if (t_61) != 0 {
t_62 = k_strata_kernel_model_WorkflowId_new_3c628c64(a0.f_1.clone());
{ let __nm_s = t_62;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0b321b9f::C0(__f0) => {
v_63 = __f0;
t_64 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C11(v_63)) };
r_79 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C0(t_64)) };
}
__nm_Tstrata_types_Result_0b321b9f::C1(__f0) => {
v_65 = __f0;
t_66 = k_strata_substrate_staged_removal_of_436a5267_k41803170();
t_67 = __nm_cat(a0.f_1, &*{t_66});
t_68 = k_strata_substrate_staged_removal_of_436a5267_k36675a90();
t_69 = k_strata_kernel_debug_str_366768f8(v_65.f_0);
t_70 = __nm_cat(t_68, &*{t_69});
t_71 = k_strata_substrate_staged_removal_of_436a5267_k48d8b894();
t_72 = __nm_cat(t_70, &*{t_71});
t_73 = k_strata_kernel_debug_str_366768f8(v_65.f_1);
t_74 = __nm_cat(t_72, &*{t_73});
t_75 = k_strata_substrate_staged_removal_of_436a5267_kf0617163();
t_76 = __nm_cat(t_74, &*{t_75});
t_77 = __nm_cat(t_67, &*{t_76});
t_78 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C3(t_77)) };
r_79 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C1(t_78)) };
}
_ => {
__nm_trap();
}
}
}
r_119 = r_79;
} else {
t_80 = k_strata_substrate_staged_removal_of_436a5267_k0b36e1ca();
t_81 = __nm_seq(&*{a0.f_0.clone()}, &*{t_80});
if (t_81) != 0 {
t_82 = Tstrata_types_TemplateId { f_0: a0.f_1 };
t_83 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C43(t_82)) };
r_118 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C0(t_83)) };
} else {
t_84 = k_strata_substrate_staged_removal_of_436a5267_kde4acbbb();
t_85 = __nm_seq(&*{a0.f_0.clone()}, &*{t_84});
if (t_85) != 0 {
t_86 = Tstrata_types_TemplateId { f_0: a0.f_1 };
t_87 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C45(t_86)) };
r_117 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C0(t_87)) };
} else {
t_88 = k_strata_substrate_staged_removal_of_436a5267_k2a7b6b46();
t_89 = __nm_seq(&*{a0.f_0.clone()}, &*{t_88});
if (t_89) != 0 {
t_90 = k_strata_kernel_model_ObjectTypeId_new_a0bd6147(a0.f_1.clone());
{ let __nm_s = t_90;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_7a93bc8b::C0(__f0) => {
v_91 = __f0;
t_92 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C40(v_91, 1u8)) };
r_107 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C0(t_92)) };
}
__nm_Tstrata_types_Result_7a93bc8b::C1(__f0) => {
v_93 = __f0;
t_94 = k_strata_substrate_staged_removal_of_436a5267_k41803170();
t_95 = __nm_cat(a0.f_1, &*{t_94});
t_96 = k_strata_substrate_staged_removal_of_436a5267_k36675a90();
t_97 = k_strata_kernel_debug_str_366768f8(v_93.f_0);
t_98 = __nm_cat(t_96, &*{t_97});
t_99 = k_strata_substrate_staged_removal_of_436a5267_k48d8b894();
t_100 = __nm_cat(t_98, &*{t_99});
t_101 = k_strata_kernel_debug_str_366768f8(v_93.f_1);
t_102 = __nm_cat(t_100, &*{t_101});
t_103 = k_strata_substrate_staged_removal_of_436a5267_kf0617163();
t_104 = __nm_cat(t_102, &*{t_103});
t_105 = __nm_cat(t_95, &*{t_104});
t_106 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C3(t_105)) };
r_107 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C1(t_106)) };
}
_ => {
__nm_trap();
}
}
}
r_116 = r_107;
} else {
t_108 = k_strata_substrate_staged_removal_of_436a5267_k41803170();
t_109 = __nm_cat(a0.f_1, &*{t_108});
t_110 = k_strata_substrate_staged_removal_of_436a5267_k7894adaf();
t_111 = __nm_cat(t_110, &*{a0.f_0});
t_112 = k_strata_substrate_staged_removal_of_436a5267_k2104e7e0();
t_113 = __nm_cat(t_111, &*{t_112});
t_114 = __nm_cat(t_109, &*{t_113});
t_115 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C3(t_114)) };
r_116 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C1(t_115)) };
}
r_117 = r_116;
}
r_118 = r_117;
}
r_119 = r_118;
}
r_120 = r_119;
}
r_121 = r_120;
}
r_122 = r_121;
}
return r_122;
}

fn k_strata_substrate_staged_removal_of_436a5267_k072e9d50__nm_init() -> Arc<String> {
return Arc::new(String::from("operation"));
}

pub fn k_strata_substrate_staged_removal_of_436a5267_k072e9d50() -> Arc<String> { __nm_konst(14312180387554568305u64, "k_strata_substrate_staged_removal_of_436a5267_k072e9d50", k_strata_substrate_staged_removal_of_436a5267_k072e9d50__nm_init) }

fn k_strata_substrate_staged_removal_of_436a5267_k0b36e1ca__nm_init() -> Arc<String> {
return Arc::new(String::from("mail-template"));
}

pub fn k_strata_substrate_staged_removal_of_436a5267_k0b36e1ca() -> Arc<String> { __nm_konst(6598784374625879894u64, "k_strata_substrate_staged_removal_of_436a5267_k0b36e1ca", k_strata_substrate_staged_removal_of_436a5267_k0b36e1ca__nm_init) }

fn k_strata_substrate_staged_removal_of_436a5267_k2104e7e0__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a staged entity"));
}

pub fn k_strata_substrate_staged_removal_of_436a5267_k2104e7e0() -> Arc<String> { __nm_konst(12890404919969187590u64, "k_strata_substrate_staged_removal_of_436a5267_k2104e7e0", k_strata_substrate_staged_removal_of_436a5267_k2104e7e0__nm_init) }

fn k_strata_substrate_staged_removal_of_436a5267_k2a7b6b46__nm_init() -> Arc<String> {
return Arc::new(String::from("object"));
}

pub fn k_strata_substrate_staged_removal_of_436a5267_k2a7b6b46() -> Arc<String> { __nm_konst(18324103746126454348u64, "k_strata_substrate_staged_removal_of_436a5267_k2a7b6b46", k_strata_substrate_staged_removal_of_436a5267_k2a7b6b46__nm_init) }

fn k_strata_substrate_staged_removal_of_436a5267_k36675a90__nm_init() -> Arc<String> {
return Arc::new(String::from("TypeConstraintViolation { type_id: "));
}

pub fn k_strata_substrate_staged_removal_of_436a5267_k36675a90() -> Arc<String> { __nm_konst(4394322784054381595u64, "k_strata_substrate_staged_removal_of_436a5267_k36675a90", k_strata_substrate_staged_removal_of_436a5267_k36675a90__nm_init) }

fn k_strata_substrate_staged_removal_of_436a5267_k36d09e6b__nm_init() -> Arc<String> {
return Arc::new(String::from("view"));
}

pub fn k_strata_substrate_staged_removal_of_436a5267_k36d09e6b() -> Arc<String> { __nm_konst(8892607490970717976u64, "k_strata_substrate_staged_removal_of_436a5267_k36d09e6b", k_strata_substrate_staged_removal_of_436a5267_k36d09e6b__nm_init) }

fn k_strata_substrate_staged_removal_of_436a5267_k41803170__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_substrate_staged_removal_of_436a5267_k41803170() -> Arc<String> { __nm_konst(16496038685002190645u64, "k_strata_substrate_staged_removal_of_436a5267_k41803170", k_strata_substrate_staged_removal_of_436a5267_k41803170__nm_init) }

fn k_strata_substrate_staged_removal_of_436a5267_k48d8b894__nm_init() -> Arc<String> {
return Arc::new(String::from(", constraint: "));
}

pub fn k_strata_substrate_staged_removal_of_436a5267_k48d8b894() -> Arc<String> { __nm_konst(1127182801671267807u64, "k_strata_substrate_staged_removal_of_436a5267_k48d8b894", k_strata_substrate_staged_removal_of_436a5267_k48d8b894__nm_init) }

fn k_strata_substrate_staged_removal_of_436a5267_k63d2c0ec__nm_init() -> Arc<String> {
return Arc::new(String::from("query"));
}

pub fn k_strata_substrate_staged_removal_of_436a5267_k63d2c0ec() -> Arc<String> { __nm_konst(16794595706393010171u64, "k_strata_substrate_staged_removal_of_436a5267_k63d2c0ec", k_strata_substrate_staged_removal_of_436a5267_k63d2c0ec__nm_init) }

fn k_strata_substrate_staged_removal_of_436a5267_k76a3e401__nm_init() -> Arc<String> {
return Arc::new(String::from("workflow"));
}

pub fn k_strata_substrate_staged_removal_of_436a5267_k76a3e401() -> Arc<String> { __nm_konst(16030685376403889282u64, "k_strata_substrate_staged_removal_of_436a5267_k76a3e401", k_strata_substrate_staged_removal_of_436a5267_k76a3e401__nm_init) }

fn k_strata_substrate_staged_removal_of_436a5267_k7894adaf__nm_init() -> Arc<String> {
return Arc::new(String::from("a "));
}

pub fn k_strata_substrate_staged_removal_of_436a5267_k7894adaf() -> Arc<String> { __nm_konst(13087008220748545149u64, "k_strata_substrate_staged_removal_of_436a5267_k7894adaf", k_strata_substrate_staged_removal_of_436a5267_k7894adaf__nm_init) }

fn k_strata_substrate_staged_removal_of_436a5267_kde4acbbb__nm_init() -> Arc<String> {
return Arc::new(String::from("notice-template"));
}

pub fn k_strata_substrate_staged_removal_of_436a5267_kde4acbbb() -> Arc<String> { __nm_konst(17234027732327052778u64, "k_strata_substrate_staged_removal_of_436a5267_kde4acbbb", k_strata_substrate_staged_removal_of_436a5267_kde4acbbb__nm_init) }

fn k_strata_substrate_staged_removal_of_436a5267_kf0617163__nm_init() -> Arc<String> {
return Arc::new(String::from(" }"));
}

pub fn k_strata_substrate_staged_removal_of_436a5267_kf0617163() -> Arc<String> { __nm_konst(11232878496178461946u64, "k_strata_substrate_staged_removal_of_436a5267_kf0617163", k_strata_substrate_staged_removal_of_436a5267_kf0617163__nm_init) }

pub fn k_strata_substrate_staged_removal_rank_9bd9ab7a(mut a0: Arc<String>) -> u8 {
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
let mut t_12: u8 = 0u8;
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: u8 = 0u8;
let mut r_15: u8 = 0u8;
let mut r_16: u8 = 0u8;
let mut r_17: u8 = 0u8;
let mut r_18: u8 = 0u8;
let mut r_19: u8 = 0u8;
let mut r_20: u8 = 0u8;
t_0 = k_strata_substrate_staged_removal_rank_9bd9ab7a_kf53f6122();
t_1 = __nm_seq(&*{a0.clone()}, &*{t_0});
if (t_1) != 0 {
r_20 = 0u8;
} else {
t_2 = k_strata_substrate_staged_removal_rank_9bd9ab7a_k12f57a8c();
t_3 = __nm_seq(&*{a0.clone()}, &*{t_2});
if (t_3) != 0 {
r_19 = 1u8;
} else {
t_4 = k_strata_substrate_staged_removal_rank_9bd9ab7a_k3edc7c2b();
t_5 = __nm_seq(&*{a0.clone()}, &*{t_4});
if (t_5) != 0 {
r_18 = 2u8;
} else {
t_6 = k_strata_substrate_staged_removal_rank_9bd9ab7a_kb6b8c2fc();
t_7 = __nm_seq(&*{a0.clone()}, &*{t_6});
if (t_7) != 0 {
r_17 = 3u8;
} else {
t_8 = k_strata_substrate_staged_removal_rank_9bd9ab7a_k0acdebc6();
t_9 = __nm_seq(&*{a0.clone()}, &*{t_8});
t_10 = k_strata_substrate_staged_removal_rank_9bd9ab7a_ka85c062d();
t_11 = __nm_seq(&*{a0.clone()}, &*{t_10});
t_12 = ((t_9) | (t_11));
if (t_12) != 0 {
r_16 = 4u8;
} else {
t_13 = k_strata_substrate_staged_removal_rank_9bd9ab7a_k7f46e108();
t_14 = __nm_seq(&*{a0}, &*{t_13});
if (t_14) != 0 {
r_15 = 5u8;
} else {
r_15 = 6u8;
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

fn k_strata_substrate_staged_removal_rank_9bd9ab7a_k0acdebc6__nm_init() -> Arc<String> {
return Arc::new(String::from("mail-template"));
}

pub fn k_strata_substrate_staged_removal_rank_9bd9ab7a_k0acdebc6() -> Arc<String> { __nm_konst(166245041336327057u64, "k_strata_substrate_staged_removal_rank_9bd9ab7a_k0acdebc6", k_strata_substrate_staged_removal_rank_9bd9ab7a_k0acdebc6__nm_init) }

fn k_strata_substrate_staged_removal_rank_9bd9ab7a_k12f57a8c__nm_init() -> Arc<String> {
return Arc::new(String::from("view"));
}

pub fn k_strata_substrate_staged_removal_rank_9bd9ab7a_k12f57a8c() -> Arc<String> { __nm_konst(4493113366768212598u64, "k_strata_substrate_staged_removal_rank_9bd9ab7a_k12f57a8c", k_strata_substrate_staged_removal_rank_9bd9ab7a_k12f57a8c__nm_init) }

fn k_strata_substrate_staged_removal_rank_9bd9ab7a_k3edc7c2b__nm_init() -> Arc<String> {
return Arc::new(String::from("query"));
}

pub fn k_strata_substrate_staged_removal_rank_9bd9ab7a_k3edc7c2b() -> Arc<String> { __nm_konst(2404891663619599829u64, "k_strata_substrate_staged_removal_rank_9bd9ab7a_k3edc7c2b", k_strata_substrate_staged_removal_rank_9bd9ab7a_k3edc7c2b__nm_init) }

fn k_strata_substrate_staged_removal_rank_9bd9ab7a_k7f46e108__nm_init() -> Arc<String> {
return Arc::new(String::from("object"));
}

pub fn k_strata_substrate_staged_removal_rank_9bd9ab7a_k7f46e108() -> Arc<String> { __nm_konst(8407641684711574909u64, "k_strata_substrate_staged_removal_rank_9bd9ab7a_k7f46e108", k_strata_substrate_staged_removal_rank_9bd9ab7a_k7f46e108__nm_init) }

fn k_strata_substrate_staged_removal_rank_9bd9ab7a_ka85c062d__nm_init() -> Arc<String> {
return Arc::new(String::from("notice-template"));
}

pub fn k_strata_substrate_staged_removal_rank_9bd9ab7a_ka85c062d() -> Arc<String> { __nm_konst(16734711655901991060u64, "k_strata_substrate_staged_removal_rank_9bd9ab7a_ka85c062d", k_strata_substrate_staged_removal_rank_9bd9ab7a_ka85c062d__nm_init) }

fn k_strata_substrate_staged_removal_rank_9bd9ab7a_kb6b8c2fc__nm_init() -> Arc<String> {
return Arc::new(String::from("workflow"));
}

pub fn k_strata_substrate_staged_removal_rank_9bd9ab7a_kb6b8c2fc() -> Arc<String> { __nm_konst(15840070003957903400u64, "k_strata_substrate_staged_removal_rank_9bd9ab7a_kb6b8c2fc", k_strata_substrate_staged_removal_rank_9bd9ab7a_kb6b8c2fc__nm_init) }

fn k_strata_substrate_staged_removal_rank_9bd9ab7a_kf53f6122__nm_init() -> Arc<String> {
return Arc::new(String::from("operation"));
}

pub fn k_strata_substrate_staged_removal_rank_9bd9ab7a_kf53f6122() -> Arc<String> { __nm_konst(11737023550873639889u64, "k_strata_substrate_staged_removal_rank_9bd9ab7a_kf53f6122", k_strata_substrate_staged_removal_rank_9bd9ab7a_kf53f6122__nm_init) }

pub fn k_strata_substrate_staged_resume_7f00ea61(mut a0: Tstrata_substrate_staged_StagedJob) -> Arc<dyn Fn(Tstrata_substrate_staged_Authority) -> Arc<dyn Fn(Tstrata_substrate_staged_Approval) -> Arc<dyn Fn(i64) -> Tstd_Tuple2_8ad48585>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_substrate_staged_Authority| -> Arc<dyn Fn(Tstrata_substrate_staged_Approval) -> Arc<dyn Fn(i64) -> Tstd_Tuple2_8ad48585>> { k_strata_substrate_staged_resume_7f00ea61_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_substrate_staged_Authority) -> Arc<dyn Fn(Tstrata_substrate_staged_Approval) -> Arc<dyn Fn(i64) -> Tstd_Tuple2_8ad48585>>>) };
}

fn k_strata_substrate_staged_resume_7f00ea61_k0b561a0a__nm_init() -> Tstrata_types_Result_3a53b8bc {
let mut t_0: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
t_0 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C2(Arc::new(String::from("the approval has already run out")))) };
return Tstrata_types_Result_3a53b8bc { v: Arc::new(__nm_Tstrata_types_Result_3a53b8bc::C1(t_0)) };
}

pub fn k_strata_substrate_staged_resume_7f00ea61_k0b561a0a() -> Tstrata_types_Result_3a53b8bc { __nm_konst(2863100619026821973u64, "k_strata_substrate_staged_resume_7f00ea61_k0b561a0a", k_strata_substrate_staged_resume_7f00ea61_k0b561a0a__nm_init) }

fn k_strata_substrate_staged_resume_7f00ea61_k362a4b74__nm_init() -> Tstrata_types_Result_3a53b8bc {
let mut t_0: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
t_0 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C2(Arc::new(String::from("resuming a staged upgrade needs an owner with step-up")))) };
return Tstrata_types_Result_3a53b8bc { v: Arc::new(__nm_Tstrata_types_Result_3a53b8bc::C1(t_0)) };
}

pub fn k_strata_substrate_staged_resume_7f00ea61_k362a4b74() -> Tstrata_types_Result_3a53b8bc { __nm_konst(8717395696459936174u64, "k_strata_substrate_staged_resume_7f00ea61_k362a4b74", k_strata_substrate_staged_resume_7f00ea61_k362a4b74__nm_init) }

fn k_strata_substrate_staged_resume_7f00ea61_k49a09cce__nm_init() -> Arc<String> {
return Arc::new(String::from("the job of "));
}

pub fn k_strata_substrate_staged_resume_7f00ea61_k49a09cce() -> Arc<String> { __nm_konst(15425465752208316566u64, "k_strata_substrate_staged_resume_7f00ea61_k49a09cce", k_strata_substrate_staged_resume_7f00ea61_k49a09cce__nm_init) }

fn k_strata_substrate_staged_resume_7f00ea61_k7fd12161__nm_init() -> Tstrata_substrate_staged_JobState {
return Tstrata_substrate_staged_JobState { v: Arc::new(__nm_Tstrata_substrate_staged_JobState::C0) };
}

pub fn k_strata_substrate_staged_resume_7f00ea61_k7fd12161() -> Tstrata_substrate_staged_JobState { __nm_konst(11898314242909759962u64, "k_strata_substrate_staged_resume_7f00ea61_k7fd12161", k_strata_substrate_staged_resume_7f00ea61_k7fd12161__nm_init) }

fn k_strata_substrate_staged_resume_7f00ea61_kd2ccc280__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not stopped"));
}

pub fn k_strata_substrate_staged_resume_7f00ea61_kd2ccc280() -> Arc<String> { __nm_konst(13413505921721123621u64, "k_strata_substrate_staged_resume_7f00ea61_kd2ccc280", k_strata_substrate_staged_resume_7f00ea61_kd2ccc280__nm_init) }

fn k_strata_substrate_staged_resume_7f00ea61_kfda8686b__nm_init() -> Tstrata_types_Result_3a53b8bc {
return Tstrata_types_Result_3a53b8bc { v: Arc::new(__nm_Tstrata_types_Result_3a53b8bc::C0(0u8)) };
}

pub fn k_strata_substrate_staged_resume_7f00ea61_kfda8686b() -> Tstrata_types_Result_3a53b8bc { __nm_konst(6459050293568176217u64, "k_strata_substrate_staged_resume_7f00ea61_kfda8686b", k_strata_substrate_staged_resume_7f00ea61_kfda8686b__nm_init) }

pub fn k_strata_substrate_staged_resume_7f00ea61_l_0(mut cp_31: Tstrata_substrate_staged_StagedJob, mut a0: Tstrata_substrate_staged_Authority) -> Arc<dyn Fn(Tstrata_substrate_staged_Approval) -> Arc<dyn Fn(i64) -> Tstd_Tuple2_8ad48585>> {
return { let __c0 = a0; let __c1 = cp_31; (Arc::new(move |_a0: Tstrata_substrate_staged_Approval| -> Arc<dyn Fn(i64) -> Tstd_Tuple2_8ad48585> { k_strata_substrate_staged_resume_7f00ea61_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_substrate_staged_Approval) -> Arc<dyn Fn(i64) -> Tstd_Tuple2_8ad48585>>) };
}

pub fn k_strata_substrate_staged_resume_7f00ea61_l_1(mut cp_29: Tstrata_substrate_staged_Authority, mut cp_30: Tstrata_substrate_staged_StagedJob, mut a0: Tstrata_substrate_staged_Approval) -> Arc<dyn Fn(i64) -> Tstd_Tuple2_8ad48585> {
return { let __c0 = cp_29; let __c1 = cp_30; let __c2 = a0; (Arc::new(move |_a0: i64| -> Tstd_Tuple2_8ad48585 { k_strata_substrate_staged_resume_7f00ea61_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(i64) -> Tstd_Tuple2_8ad48585>) };
}

pub fn k_strata_substrate_staged_resume_7f00ea61_l_2(mut cp_3: Tstrata_substrate_staged_Authority, mut cp_4: Tstrata_substrate_staged_StagedJob, mut cp_5: Tstrata_substrate_staged_Approval, mut a0: i64) -> Tstd_Tuple2_8ad48585 {
let mut t_6: u8 = 0u8;
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: Tstrata_types_Result_3a53b8bc = Tstrata_types_Result_3a53b8bc::__nm_zero();
let mut v_10: i64 = 0i64;
let mut v_11: Arc<String> = Arc::new(String::new());
let mut r_12: u8 = 0u8;
let mut t_13: u8 = 0u8;
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut t_19: Tstrata_types_Result_3a53b8bc = Tstrata_types_Result_3a53b8bc::__nm_zero();
let mut t_20: u8 = 0u8;
let mut t_21: Tstrata_types_Result_3a53b8bc = Tstrata_types_Result_3a53b8bc::__nm_zero();
let mut t_22: Tstrata_types_Result_3a53b8bc = Tstrata_types_Result_3a53b8bc::__nm_zero();
let mut t_23: Tstrata_substrate_staged_Approval = Tstrata_substrate_staged_Approval::__nm_zero();
let mut t_24: Tstrata_substrate_staged_JobState = Tstrata_substrate_staged_JobState::__nm_zero();
let mut t_25: Tstrata_substrate_staged_StagedJob = Tstrata_substrate_staged_StagedJob::__nm_zero();
let mut r_26: Tstd_Tuple2_8ad48585 = Tstd_Tuple2_8ad48585::__nm_zero();
let mut r_27: Tstd_Tuple2_8ad48585 = Tstd_Tuple2_8ad48585::__nm_zero();
let mut r_28: Tstd_Tuple2_8ad48585 = Tstd_Tuple2_8ad48585::__nm_zero();
t_6 = ((cp_3.f_1) ^ (1u8));
t_7 = ((cp_3.f_2) ^ (1u8));
t_8 = ((t_6) | (t_7));
if (t_8) != 0 {
t_9 = k_strata_substrate_staged_resume_7f00ea61_k362a4b74();
r_28 = Tstd_Tuple2_8ad48585 { f_0: t_9, f_1: cp_4 };
} else {
{ let __nm_s = cp_4.f_6.clone();
match &*__nm_s.v {
__nm_Tstrata_substrate_staged_JobState::C0 => {
r_12 = 0u8;
}
__nm_Tstrata_substrate_staged_JobState::C1(__f0) => {
v_10 = __f0.clone();
r_12 = 1u8;
}
__nm_Tstrata_substrate_staged_JobState::C2 => {
r_12 = 0u8;
}
__nm_Tstrata_substrate_staged_JobState::C3(__f0) => {
v_11 = __f0.clone();
r_12 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_13 = ((r_12) ^ (1u8));
if (t_13) != 0 {
t_14 = k_strata_substrate_staged_resume_7f00ea61_k49a09cce();
t_15 = __nm_cat(t_14, &*{cp_4.f_0.clone()});
t_16 = k_strata_substrate_staged_resume_7f00ea61_kd2ccc280();
t_17 = __nm_cat(t_15, &*{t_16});
t_18 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C4(t_17)) };
t_19 = Tstrata_types_Result_3a53b8bc { v: Arc::new(__nm_Tstrata_types_Result_3a53b8bc::C1(t_18)) };
r_27 = Tstd_Tuple2_8ad48585 { f_0: t_19, f_1: cp_4 };
} else {
t_20 = (((cp_5.f_2.clone()) <= (a0)) as u8);
if (t_20) != 0 {
t_21 = k_strata_substrate_staged_resume_7f00ea61_k0b561a0a();
r_26 = Tstd_Tuple2_8ad48585 { f_0: t_21, f_1: cp_4 };
} else {
t_22 = k_strata_substrate_staged_resume_7f00ea61_kfda8686b();
t_23 = Tstrata_substrate_staged_Approval { f_0: cp_3.f_0, f_1: cp_5.f_1, f_2: cp_5.f_2 };
t_24 = k_strata_substrate_staged_resume_7f00ea61_k7fd12161();
t_25 = Tstrata_substrate_staged_StagedJob { f_0: cp_4.f_0, f_1: cp_4.f_1, f_2: cp_4.f_2, f_3: cp_4.f_3, f_4: cp_4.f_4, f_5: t_23, f_6: t_24 };
r_26 = Tstd_Tuple2_8ad48585 { f_0: t_22, f_1: t_25 };
}
r_27 = r_26;
}
r_28 = r_27;
}
return r_28;
}

pub fn k_strata_substrate_staged_resume_7f00ea61_u(mut a0: Tstrata_substrate_staged_StagedJob, mut a1: Tstrata_substrate_staged_Authority, mut a2: Tstrata_substrate_staged_Approval, mut a3: i64) -> Tstd_Tuple2_8ad48585 {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut t_2: u8 = 0u8;
let mut t_3: Tstrata_types_Result_3a53b8bc = Tstrata_types_Result_3a53b8bc::__nm_zero();
let mut v_4: i64 = 0i64;
let mut v_5: Arc<String> = Arc::new(String::new());
let mut r_6: u8 = 0u8;
let mut t_7: u8 = 0u8;
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut t_13: Tstrata_types_Result_3a53b8bc = Tstrata_types_Result_3a53b8bc::__nm_zero();
let mut t_14: u8 = 0u8;
let mut t_15: Tstrata_types_Result_3a53b8bc = Tstrata_types_Result_3a53b8bc::__nm_zero();
let mut t_16: Tstrata_types_Result_3a53b8bc = Tstrata_types_Result_3a53b8bc::__nm_zero();
let mut t_17: Tstrata_substrate_staged_Approval = Tstrata_substrate_staged_Approval::__nm_zero();
let mut t_18: Tstrata_substrate_staged_JobState = Tstrata_substrate_staged_JobState::__nm_zero();
let mut t_19: Tstrata_substrate_staged_StagedJob = Tstrata_substrate_staged_StagedJob::__nm_zero();
let mut r_20: Tstd_Tuple2_8ad48585 = Tstd_Tuple2_8ad48585::__nm_zero();
let mut r_21: Tstd_Tuple2_8ad48585 = Tstd_Tuple2_8ad48585::__nm_zero();
let mut r_22: Tstd_Tuple2_8ad48585 = Tstd_Tuple2_8ad48585::__nm_zero();
t_0 = ((a1.f_1) ^ (1u8));
t_1 = ((a1.f_2) ^ (1u8));
t_2 = ((t_0) | (t_1));
if (t_2) != 0 {
t_3 = k_strata_substrate_staged_resume_7f00ea61_u_k1b95c7dd();
r_22 = Tstd_Tuple2_8ad48585 { f_0: t_3, f_1: a0 };
} else {
{ let __nm_s = a0.f_6.clone();
match &*__nm_s.v {
__nm_Tstrata_substrate_staged_JobState::C0 => {
r_6 = 0u8;
}
__nm_Tstrata_substrate_staged_JobState::C1(__f0) => {
v_4 = __f0.clone();
r_6 = 1u8;
}
__nm_Tstrata_substrate_staged_JobState::C2 => {
r_6 = 0u8;
}
__nm_Tstrata_substrate_staged_JobState::C3(__f0) => {
v_5 = __f0.clone();
r_6 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_7 = ((r_6) ^ (1u8));
if (t_7) != 0 {
t_8 = k_strata_substrate_staged_resume_7f00ea61_u_k7f5fd946();
t_9 = __nm_cat(t_8, &*{a0.f_0.clone()});
t_10 = k_strata_substrate_staged_resume_7f00ea61_u_k4f3a89c7();
t_11 = __nm_cat(t_9, &*{t_10});
t_12 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C4(t_11)) };
t_13 = Tstrata_types_Result_3a53b8bc { v: Arc::new(__nm_Tstrata_types_Result_3a53b8bc::C1(t_12)) };
r_21 = Tstd_Tuple2_8ad48585 { f_0: t_13, f_1: a0 };
} else {
t_14 = (((a2.f_2.clone()) <= (a3)) as u8);
if (t_14) != 0 {
t_15 = k_strata_substrate_staged_resume_7f00ea61_u_k670ed050();
r_20 = Tstd_Tuple2_8ad48585 { f_0: t_15, f_1: a0 };
} else {
t_16 = k_strata_substrate_staged_resume_7f00ea61_u_kb6936a73();
t_17 = Tstrata_substrate_staged_Approval { f_0: a1.f_0, f_1: a2.f_1, f_2: a2.f_2 };
t_18 = k_strata_substrate_staged_resume_7f00ea61_u_k999a5257();
t_19 = Tstrata_substrate_staged_StagedJob { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: t_17, f_6: t_18 };
r_20 = Tstd_Tuple2_8ad48585 { f_0: t_16, f_1: t_19 };
}
r_21 = r_20;
}
r_22 = r_21;
}
return r_22;
}

fn k_strata_substrate_staged_resume_7f00ea61_u_k1b95c7dd__nm_init() -> Tstrata_types_Result_3a53b8bc {
let mut t_0: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
t_0 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C2(Arc::new(String::from("resuming a staged upgrade needs an owner with step-up")))) };
return Tstrata_types_Result_3a53b8bc { v: Arc::new(__nm_Tstrata_types_Result_3a53b8bc::C1(t_0)) };
}

pub fn k_strata_substrate_staged_resume_7f00ea61_u_k1b95c7dd() -> Tstrata_types_Result_3a53b8bc { __nm_konst(5641799043760540968u64, "k_strata_substrate_staged_resume_7f00ea61_u_k1b95c7dd", k_strata_substrate_staged_resume_7f00ea61_u_k1b95c7dd__nm_init) }

fn k_strata_substrate_staged_resume_7f00ea61_u_k4f3a89c7__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not stopped"));
}

pub fn k_strata_substrate_staged_resume_7f00ea61_u_k4f3a89c7() -> Arc<String> { __nm_konst(11495624990250412376u64, "k_strata_substrate_staged_resume_7f00ea61_u_k4f3a89c7", k_strata_substrate_staged_resume_7f00ea61_u_k4f3a89c7__nm_init) }

fn k_strata_substrate_staged_resume_7f00ea61_u_k670ed050__nm_init() -> Tstrata_types_Result_3a53b8bc {
let mut t_0: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
t_0 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C2(Arc::new(String::from("the approval has already run out")))) };
return Tstrata_types_Result_3a53b8bc { v: Arc::new(__nm_Tstrata_types_Result_3a53b8bc::C1(t_0)) };
}

pub fn k_strata_substrate_staged_resume_7f00ea61_u_k670ed050() -> Tstrata_types_Result_3a53b8bc { __nm_konst(6045220078982013981u64, "k_strata_substrate_staged_resume_7f00ea61_u_k670ed050", k_strata_substrate_staged_resume_7f00ea61_u_k670ed050__nm_init) }

fn k_strata_substrate_staged_resume_7f00ea61_u_k7f5fd946__nm_init() -> Arc<String> {
return Arc::new(String::from("the job of "));
}

pub fn k_strata_substrate_staged_resume_7f00ea61_u_k7f5fd946() -> Arc<String> { __nm_konst(5626509823818769832u64, "k_strata_substrate_staged_resume_7f00ea61_u_k7f5fd946", k_strata_substrate_staged_resume_7f00ea61_u_k7f5fd946__nm_init) }

fn k_strata_substrate_staged_resume_7f00ea61_u_k999a5257__nm_init() -> Tstrata_substrate_staged_JobState {
return Tstrata_substrate_staged_JobState { v: Arc::new(__nm_Tstrata_substrate_staged_JobState::C0) };
}

pub fn k_strata_substrate_staged_resume_7f00ea61_u_k999a5257() -> Tstrata_substrate_staged_JobState { __nm_konst(8817073752701188341u64, "k_strata_substrate_staged_resume_7f00ea61_u_k999a5257", k_strata_substrate_staged_resume_7f00ea61_u_k999a5257__nm_init) }

fn k_strata_substrate_staged_resume_7f00ea61_u_kb6936a73__nm_init() -> Tstrata_types_Result_3a53b8bc {
return Tstrata_types_Result_3a53b8bc { v: Arc::new(__nm_Tstrata_types_Result_3a53b8bc::C0(0u8)) };
}

pub fn k_strata_substrate_staged_resume_7f00ea61_u_kb6936a73() -> Tstrata_types_Result_3a53b8bc { __nm_konst(2382686150035579700u64, "k_strata_substrate_staged_resume_7f00ea61_u_kb6936a73", k_strata_substrate_staged_resume_7f00ea61_u_kb6936a73__nm_init) }

