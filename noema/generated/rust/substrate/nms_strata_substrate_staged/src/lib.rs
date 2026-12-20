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
use nms_std_crypto::*;
use nms_std_eq::*;
use nms_std_f64::*;
use nms_std_int::*;
use nms_std_json::*;
use nms_std_set::*;
use nms_std_utf8::*;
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
pub fn __nm_zero() -> Self { Tstd_Tuple2_8731ca93 { f_0: Tstrata_substrate_staged_Notice { f_0: Arc::<str>::from(""), f_1: Arc::<str>::from("") }, f_1: Tstrata_substrate_staged_StagedJob { f_0: Arc::<str>::from(""), f_1: Tstd_Option_dd6e64c0 { v: Arc::new(__nm_Tstd_Option_dd6e64c0::C0) }, f_2: Tstrata_substrate_stages_StagePlan { f_0: Arc::new(Vec::new()), f_1: Tstrata_substrate_product_SegmentChanges { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()) } }, f_3: 0u8, f_4: Big::default(), f_5: Tstrata_substrate_staged_Approval { f_0: Arc::<str>::from(""), f_1: Big::default(), f_2: 0i64 }, f_6: Tstrata_substrate_staged_JobState { v: Arc::new(__nm_Tstrata_substrate_staged_JobState::C0) } } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_8ad48585 {
pub f_0: Tstrata_types_Result_3a53b8bc,
pub f_1: Tstrata_substrate_staged_StagedJob,
}

impl Tstd_Tuple2_8ad48585 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_8ad48585 { f_0: Tstrata_types_Result_3a53b8bc { v: Arc::new(__nm_Tstrata_types_Result_3a53b8bc::C0(0u8)) }, f_1: Tstrata_substrate_staged_StagedJob { f_0: Arc::<str>::from(""), f_1: Tstd_Option_dd6e64c0 { v: Arc::new(__nm_Tstd_Option_dd6e64c0::C0) }, f_2: Tstrata_substrate_stages_StagePlan { f_0: Arc::new(Vec::new()), f_1: Tstrata_substrate_product_SegmentChanges { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()) } }, f_3: 0u8, f_4: Big::default(), f_5: Tstrata_substrate_staged_Approval { f_0: Arc::<str>::from(""), f_1: Big::default(), f_2: 0i64 }, f_6: Tstrata_substrate_staged_JobState { v: Arc::new(__nm_Tstrata_substrate_staged_JobState::C0) } } } }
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
pub fn __nm_zero() -> Self { Tstrata_substrate_staged_AbandonBy { v: Arc::new(__nm_Tstrata_substrate_staged_AbandonBy::C0(Tstrata_substrate_staged_Authority { f_0: Arc::<str>::from(""), f_1: 0u8, f_2: 0u8 })) } }
}

#[derive(Clone)]
pub struct Tstrata_substrate_staged_Approval {
pub f_0: Arc<str>,
pub f_1: Big,
pub f_2: i64,
}

impl Tstrata_substrate_staged_Approval {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_substrate_staged_Approval { f_0: Arc::<str>::from(""), f_1: Big::default(), f_2: 0i64 } }
}

#[derive(Clone)]
pub struct Tstrata_substrate_staged_Authority {
pub f_0: Arc<str>,
pub f_1: u8,
pub f_2: u8,
}

impl Tstrata_substrate_staged_Authority {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_substrate_staged_Authority { f_0: Arc::<str>::from(""), f_1: 0u8, f_2: 0u8 } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_substrate_staged_JobState {
C0,
C1(i64),
C2,
C3(Arc<str>),
}
#[derive(Clone)]
pub struct Tstrata_substrate_staged_JobState { pub v: Arc<__nm_Tstrata_substrate_staged_JobState> }

impl Tstrata_substrate_staged_JobState {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_substrate_staged_JobState { v: Arc::new(__nm_Tstrata_substrate_staged_JobState::C0) } }
}

#[derive(Clone)]
pub struct Tstrata_substrate_staged_Notice {
pub f_0: Arc<str>,
pub f_1: Arc<str>,
}

impl Tstrata_substrate_staged_Notice {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_substrate_staged_Notice { f_0: Arc::<str>::from(""), f_1: Arc::<str>::from("") } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_substrate_staged_StagedError {
C0(Arc<str>),
C1(Arc<str>),
C2(Arc<str>),
C3(Arc<str>),
C4(Arc<str>),
}
#[derive(Clone)]
pub struct Tstrata_substrate_staged_StagedError { pub v: Arc<__nm_Tstrata_substrate_staged_StagedError> }

impl Tstrata_substrate_staged_StagedError {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C0(Arc::<str>::from(""))) } }
}

#[derive(Clone)]
pub struct Tstrata_substrate_staged_StagedJob {
pub f_0: Arc<str>,
pub f_1: Tstd_Option_dd6e64c0,
pub f_2: Tstrata_substrate_stages_StagePlan,
pub f_3: u8,
pub f_4: Big,
pub f_5: Tstrata_substrate_staged_Approval,
pub f_6: Tstrata_substrate_staged_JobState,
}

impl Tstrata_substrate_staged_StagedJob {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_substrate_staged_StagedJob { f_0: Arc::<str>::from(""), f_1: Tstd_Option_dd6e64c0 { v: Arc::new(__nm_Tstd_Option_dd6e64c0::C0) }, f_2: Tstrata_substrate_stages_StagePlan { f_0: Arc::new(Vec::new()), f_1: Tstrata_substrate_product_SegmentChanges { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()) } }, f_3: 0u8, f_4: Big::default(), f_5: Tstrata_substrate_staged_Approval { f_0: Arc::<str>::from(""), f_1: Big::default(), f_2: 0i64 }, f_6: Tstrata_substrate_staged_JobState { v: Arc::new(__nm_Tstrata_substrate_staged_JobState::C0) } } }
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
pub fn __nm_zero() -> Self { Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C0(Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C0(Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, Arc::<str>::from(""))) })) } }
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

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_l_0(mut cp_8: Tstrata_substrate_staged_StagedJob, mut a0: Tstrata_substrate_staged_AbandonBy) -> Tstrata_types_Result_fa8d2163 {
let mut v_1: Tstrata_substrate_staged_Authority = Tstrata_substrate_staged_Authority::__nm_zero();
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut r_6: u8 = 0u8;
let mut t_7: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut t_9: Tstrata_substrate_stages_StagePlan = Tstrata_substrate_stages_StagePlan::__nm_zero();
let mut x_10: Arc<Vec<Tstrata_substrate_stages_Stage>> = Arc::new(Vec::new());
let mut x_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: Tstrata_substrate_stages_Stage = Tstrata_substrate_stages_Stage::__nm_zero();
let mut r_18: Arc<str> = Arc::<str>::from("");
let mut x_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut x_22: Big = Big::default();
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Tstrata_types_Result_6609bc17 = Tstrata_types_Result_6609bc17::__nm_zero();
let mut v_26: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_27: Big = Big::default();
let mut x_28: Big = Big::default();
let mut t_29: Big = Big::default();
let mut t_30: Big = Big::default();
let mut t_31: Arc<Vec<Tstrata_substrate_stages_Stage>> = Arc::new(Vec::new());
let mut t_32: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_33: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_34: Tstrata_substrate_stages_Stage = Tstrata_substrate_stages_Stage::__nm_zero();
let mut t_35: u64 = 0u64;
let mut t_36: u64 = 0u64;
let mut t_38: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut x_39: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_47: Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_substrate_product_OwnedEntity| -> Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering>>);
let mut x_48: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_49: Arc<Vec<Tstd_Tuple2_2c085439>> = Arc::new(Vec::new());
let mut t_50: Tstrata_types_Result_67718ba6 = Tstrata_types_Result_67718ba6::__nm_zero();
let mut t_51: Tstrata_types_Result_67718ba6 = Tstrata_types_Result_67718ba6::__nm_zero();
let mut t_52: Tstrata_substrate_product_OwnedEntity = Tstrata_substrate_product_OwnedEntity::__nm_zero();
let mut t_53: u64 = 0u64;
let mut t_54: u64 = 0u64;
let mut v_56: Arc<Vec<Tstd_Tuple2_2c085439>> = Arc::new(Vec::new());
let mut t_57: Tstrata_types_Result_0cd21f3c = Tstrata_types_Result_0cd21f3c::__nm_zero();
let mut v_58: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Tstd_Tuple2_2c085439 = Tstd_Tuple2_2c085439::__nm_zero();
let mut t_64: Arc<Vec<Tstd_Tuple2_2c085439>> = Arc::new(Vec::new());
let mut v_65: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_66: Tstrata_types_Result_67718ba6 = Tstrata_types_Result_67718ba6::__nm_zero();
let mut v_67: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_68: Tstrata_types_Result_67718ba6 = Tstrata_types_Result_67718ba6::__nm_zero();
let mut x_69: Tstrata_types_Result_67718ba6 = Tstrata_types_Result_67718ba6::__nm_zero();
let mut v_70: Arc<Vec<Tstd_Tuple2_2c085439>> = Arc::new(Vec::new());
let mut t_71: Big = Big::default();
let mut t_72: Big = Big::default();
let mut x_73: u8 = 0u8;
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_77: Tstd_Tuple2_2c085439 = Tstd_Tuple2_2c085439::__nm_zero();
let mut r_78: Arc<Vec<Tstd_Tuple2_2c085439>> = Arc::new(Vec::new());
let mut x_79: Arc<Vec<Tstd_Tuple2_2c085439>> = Arc::new(Vec::new());
let mut t_80: Tstd_Option_dd6e64c0 = Tstd_Option_dd6e64c0::__nm_zero();
let mut v_81: Tstrata_substrate_product_InstalledRecord = Tstrata_substrate_product_InstalledRecord::__nm_zero();
let mut r_82: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut x_83: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut x_84: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Tstrata_substrate_product_OwnedEntity = Tstrata_substrate_product_OwnedEntity::__nm_zero();
let mut r_87: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut x_88: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut x_89: Big = Big::default();
let mut t_90: Big = Big::default();
let mut t_91: Big = Big::default();
let mut t_92: Big = Big::default();
let mut x_93: Big = Big::default();
let mut t_94: Big = Big::default();
let mut t_95: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_96: Arc<Vec<Arc<Vec<Tstrata_types_SchemaChange>>>> = Arc::new(Vec::new());
let mut t_97: Tstd_Tuple2_e4779fb4 = Tstd_Tuple2_e4779fb4::__nm_zero();
let mut t_98: Tstrata_types_Result_29bd0a64 = Tstrata_types_Result_29bd0a64::__nm_zero();
let mut t_99: Tstrata_types_Result_29bd0a64 = Tstrata_types_Result_29bd0a64::__nm_zero();
let mut t_100: Big = Big::default();
let mut t_101: u64 = 0u64;
let mut t_102: u64 = 0u64;
let mut v_104: Tstd_Tuple2_e4779fb4 = Tstd_Tuple2_e4779fb4::__nm_zero();
let mut x_105: Big = Big::default();
let mut t_106: Big = Big::default();
let mut x_107: Big = Big::default();
let mut t_108: Big = Big::default();
let mut x_109: Arc<Vec<Tstd_Tuple2_2c085439>> = Arc::new(Vec::new());
let mut t_111: Arc<dyn Fn(Tstd_Tuple2_2c085439) -> Arc<str>> = (Arc::new(|_p0: Tstd_Tuple2_2c085439| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_2c085439) -> Arc<str>>);
let mut t_112: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_113: u64 = 0u64;
let mut t_114: u64 = 0u64;
let mut x_116: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_127: Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> u8> = (Arc::new(|_p0: Tstrata_substrate_product_OwnedEntity| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> u8>);
let mut t_128: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut x_129: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_130: Arc<str> = Arc::<str>::from("");
let mut t_131: Big = Big::default();
let mut t_132: Big = Big::default();
let mut t_133: Arc<str> = Arc::<str>::from("");
let mut x_134: Arc<str> = Arc::<str>::from("");
let mut t_135: Tstd_Option_dd6e64c0 = Tstd_Option_dd6e64c0::__nm_zero();
let mut v_136: Tstrata_substrate_product_InstalledRecord = Tstrata_substrate_product_InstalledRecord::__nm_zero();
let mut r_137: Tstd_Option_85a400cc = Tstd_Option_85a400cc::__nm_zero();
let mut x_138: Tstd_Option_85a400cc = Tstd_Option_85a400cc::__nm_zero();
let mut t_139: Arc<str> = Arc::<str>::from("");
let mut t_140: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut x_141: Tstrata_substrate_product_InstalledRecord = Tstrata_substrate_product_InstalledRecord::__nm_zero();
let mut x_142: Tstrata_types_Result_d7f4570e = Tstrata_types_Result_d7f4570e::__nm_zero();
let mut v_143: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_145: Arc<dyn Fn(Tstd_Tuple2_2c085439) -> Tstrata_types_SchemaChange> = (Arc::new(|_p0: Tstd_Tuple2_2c085439| -> Tstrata_types_SchemaChange { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_2c085439) -> Tstrata_types_SchemaChange>);
let mut t_146: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_147: u64 = 0u64;
let mut t_148: u64 = 0u64;
let mut x_150: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_151: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut x_152: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_153: Arc<Vec<Arc<Vec<Tstrata_types_SchemaChange>>>> = Arc::new(Vec::new());
let mut t_154: Arc<Vec<Arc<Vec<Tstrata_types_SchemaChange>>>> = Arc::new(Vec::new());
let mut t_155: Tstd_Tuple2_e4779fb4 = Tstd_Tuple2_e4779fb4::__nm_zero();
let mut v_156: Arc<str> = Arc::<str>::from("");
let mut t_157: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_158: Tstrata_types_Result_29bd0a64 = Tstrata_types_Result_29bd0a64::__nm_zero();
let mut v_159: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_160: Tstrata_types_Result_29bd0a64 = Tstrata_types_Result_29bd0a64::__nm_zero();
let mut x_161: Tstrata_types_Result_29bd0a64 = Tstrata_types_Result_29bd0a64::__nm_zero();
let mut v_162: Tstd_Tuple2_e4779fb4 = Tstd_Tuple2_e4779fb4::__nm_zero();
let mut t_163: Tstd_Option_dd6e64c0 = Tstd_Option_dd6e64c0::__nm_zero();
let mut t_164: Arc<str> = Arc::<str>::from("");
let mut t_165: Tstrata_types_Result_5f6c40d2 = Tstrata_types_Result_5f6c40d2::__nm_zero();
let mut v_166: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_167: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut v_168: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_169: Arc<str> = Arc::<str>::from("");
let mut t_170: Arc<str> = Arc::<str>::from("");
let mut t_171: Arc<str> = Arc::<str>::from("");
let mut t_172: Arc<str> = Arc::<str>::from("");
let mut t_173: Arc<str> = Arc::<str>::from("");
let mut t_174: Arc<str> = Arc::<str>::from("");
let mut t_175: Arc<str> = Arc::<str>::from("");
let mut t_176: Arc<str> = Arc::<str>::from("");
let mut t_177: Arc<str> = Arc::<str>::from("");
let mut t_178: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_179: Tstrata_types_Result_0cd21f3c = Tstrata_types_Result_0cd21f3c::__nm_zero();
let mut v_180: Tstrata_substrate_product_InstalledRecord = Tstrata_substrate_product_InstalledRecord::__nm_zero();
let mut t_181: Tstrata_types_Result_d7f4570e = Tstrata_types_Result_d7f4570e::__nm_zero();
let mut v_182: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_183: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut v_184: Arc<str> = Arc::<str>::from("");
let mut t_185: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_186: Tstrata_types_Result_0cd21f3c = Tstrata_types_Result_0cd21f3c::__nm_zero();
let mut r_187: Tstrata_types_Result_0cd21f3c = Tstrata_types_Result_0cd21f3c::__nm_zero();
let mut x_188: Tstrata_types_Result_0cd21f3c = Tstrata_types_Result_0cd21f3c::__nm_zero();
let mut v_189: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_190: Arc<Vec<Arc<Vec<Tstrata_types_SchemaChange>>>> = Arc::new(Vec::new());
let mut x_191: Big = Big::default();
let mut t_192: Big = Big::default();
let mut t_193: u8 = 0u8;
let mut t_194: Arc<Vec<Arc<Vec<Tstrata_types_SchemaChange>>>> = Arc::new(Vec::new());
let mut t_195: Arc<Vec<Arc<Vec<Tstrata_types_SchemaChange>>>> = Arc::new(Vec::new());
let mut t_196: Big = Big::default();
let mut t_197: Big = Big::default();
let mut t_198: Big = Big::default();
let mut x_199: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut x_200: Big = Big::default();
let mut t_201: Big = Big::default();
let mut t_202: Big = Big::default();
let mut t_203: Big = Big::default();
let mut t_204: Big = Big::default();
let mut x_205: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut x_206: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_207: Arc<Vec<Arc<Vec<Tstrata_types_SchemaChange>>>> = Arc::new(Vec::new());
let mut t_208: Big = Big::default();
let mut t_209: Big = Big::default();
let mut t_210: Big = Big::default();
let mut t_211: Big = Big::default();
let mut t_212: Arc<Vec<Arc<Vec<Tstrata_types_SchemaChange>>>> = Arc::new(Vec::new());
let mut x_213: Arc<Vec<Arc<Vec<Tstrata_types_SchemaChange>>>> = Arc::new(Vec::new());
let mut r_214: Tstrata_types_Result_fa8d2163 = Tstrata_types_Result_fa8d2163::__nm_zero();
let mut v_215: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_216: Tstrata_types_Result_fa8d2163 = Tstrata_types_Result_fa8d2163::__nm_zero();
let mut v_217: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_218: Tstrata_types_Result_fa8d2163 = Tstrata_types_Result_fa8d2163::__nm_zero();
let mut v_219: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_220: Tstrata_types_Result_fa8d2163 = Tstrata_types_Result_fa8d2163::__nm_zero();
let mut v_221: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_222: Arc<str> = Arc::<str>::from("");
let mut t_223: Arc<str> = Arc::<str>::from("");
let mut t_224: Arc<str> = Arc::<str>::from("");
let mut t_225: Arc<str> = Arc::<str>::from("");
let mut t_226: Arc<str> = Arc::<str>::from("");
let mut t_227: Arc<str> = Arc::<str>::from("");
let mut t_228: Arc<str> = Arc::<str>::from("");
let mut t_229: Arc<str> = Arc::<str>::from("");
let mut t_230: Arc<str> = Arc::<str>::from("");
let mut t_231: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_232: Tstrata_types_Result_fa8d2163 = Tstrata_types_Result_fa8d2163::__nm_zero();
let mut r_233: Tstrata_types_Result_fa8d2163 = Tstrata_types_Result_fa8d2163::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_substrate_staged_AbandonBy::C0(__f0) => {
v_1 = __f0.clone();
t_2 = v_1.f_1.clone();
t_3 = ((t_2) ^ (1u8));
t_4 = v_1.f_2.clone();
t_5 = ((t_4) ^ (1u8));
r_6 = ((t_3) | (t_5));
}
__nm_Tstrata_substrate_staged_AbandonBy::C1 => {
r_6 = 0u8;
}
__nm_Tstrata_substrate_staged_AbandonBy::C2 => {
r_6 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_6) != 0 {
t_7 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C2(Arc::<str>::from("abandoning a staged upgrade needs an owner with step-up"))) };
r_233 = Tstrata_types_Result_fa8d2163 { v: Arc::new(__nm_Tstrata_types_Result_fa8d2163::C1(t_7)) };
} else {
t_9 = cp_8.f_2.clone();
x_10 = t_9.f_0.clone();
x_11 = __nm_bofu((((x_10.len() as u64)) as u128));
t_12 = Big::S(0i64);
t_13 = __nm_beq(x_11.clone(), t_12);
if (t_13) != 0 {
r_18 = Arc::<str>::from("");
} else {
t_14 = Big::S(1i64);
t_15 = __nm_bsub(x_11.clone(), t_14);
t_16 = __nm_bofu((((x_10.len() as u64)) as u128));
if (((__nm_blt(t_15.clone(), Big::S(0i64))) | (__nm_ble(t_16, t_15.clone())))) != 0 {
__nm_fail("strata.substrate.staged.abandon_plan", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_17 = x_10[__nm_ix(((__nm_btos(t_15)) as u64))].clone();
r_18 = t_17.f_0.clone();
}
x_19 = r_18;
t_20 = k_strata_kernel_limits_MAX_SCHEMA_CHANGES_7b96acc7(0u8);
t_21 = Big::S(1i64);
x_22 = __nm_bsub(t_20, t_21);
t_23 = cp_8.f_0.clone();
t_24 = k_strata_substrate_stages_staging_role_b2a884d3(t_23);
t_25 = k_strata_kernel_model_RoleId_new_e9c8ab63(t_24);
{ let __nm_s = t_25;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6609bc17::C0(__f0) => {
v_26 = __f0.clone();
t_27 = cp_8.f_4.clone();
x_28 = k_std_int_min_dc475d91_u(t_27, x_11);
t_29 = Big::S(0i64);
t_30 = __nm_bofu((((x_10.len() as u64)) as u128));
if (((__nm_blt(t_29.clone(), Big::S(0i64))) | (((__nm_blt(x_28.clone(), Big::S(0i64))) | (((__nm_blt(t_30.clone(), t_29.clone())) | (__nm_blt(__nm_bsub(t_30.clone(), t_29.clone()), x_28.clone())))))))) != 0 {
__nm_fail("strata.substrate.staged.abandon_plan", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_31 = __nm_arr_slice("strata.substrate.staged.abandon_plan", x_10, ((__nm_btos(t_29)) as u64), ((__nm_btos(x_28)) as u64));
t_32 = Arc::new(Vec::<Tstrata_substrate_product_OwnedEntity>::new());
t_33 = t_32;
t_35 = 0u64;
t_36 = (t_31.len() as u64);
'l_L_37: loop {
__nm_tick("strata.substrate.staged.abandon_plan");
if ((((t_35) >= (t_36)) as u8)) != 0 {
break 'l_L_37;
} else {
}
t_34 = t_31[__nm_ix(t_35)].clone();
t_38 = t_34.f_2.clone();
t_33 = k_std_array_concat_e9ba1a9f_u(t_33, t_38);
t_35 = (t_35).wrapping_add(1u64);
}
x_39 = t_33;
t_47 = { (Arc::new(move |_a0: Tstrata_substrate_product_OwnedEntity| -> Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering> { k_strata_substrate_staged_abandon_plan_88d8b879_l_40(_a0) }) as Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering>>) };
x_48 = k_std_array_sort_c01fad24_u(t_47, x_39);
t_49 = Arc::new(Vec::<Tstd_Tuple2_2c085439>::new());
t_50 = Tstrata_types_Result_67718ba6 { v: Arc::new(__nm_Tstrata_types_Result_67718ba6::C0(t_49)) };
t_51 = t_50;
t_53 = 0u64;
t_54 = (x_48.len() as u64);
'l_L_55: loop {
__nm_tick("strata.substrate.staged.abandon_plan");
if ((((t_53) >= (t_54)) as u8)) != 0 {
break 'l_L_55;
} else {
}
t_52 = x_48[__nm_ix(t_53)].clone();
{ let __nm_s = t_51.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_67718ba6::C0(__f0) => {
v_56 = __f0.clone();
t_57 = k_strata_substrate_staged_removal_of_436a5267(t_52.clone());
{ let __nm_s = t_57;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0cd21f3c::C0(__f0) => {
v_58 = __f0.clone();
t_59 = t_52.f_0.clone();
t_60 = __nm_cat(&*(t_59), &*(Arc::<str>::from(":")));
t_61 = t_52.f_1.clone();
t_62 = __nm_cat(&*(t_60), &*(t_61));
t_63 = Tstd_Tuple2_2c085439 { f_0: t_62, f_1: v_58 };
t_64 = { let mut __t = v_56; let __v = t_63; __nm_push("strata.substrate.staged.abandon_plan", &mut __t, __v); __t };
r_66 = Tstrata_types_Result_67718ba6 { v: Arc::new(__nm_Tstrata_types_Result_67718ba6::C0(t_64)) };
}
__nm_Tstrata_types_Result_0cd21f3c::C1(__f0) => {
v_65 = __f0.clone();
r_66 = Tstrata_types_Result_67718ba6 { v: Arc::new(__nm_Tstrata_types_Result_67718ba6::C1(v_65)) };
}
_ => {
__nm_trap();
}
}
}
r_68 = r_66;
}
__nm_Tstrata_types_Result_67718ba6::C1(__f0) => {
v_67 = __f0.clone();
r_68 = t_51;
}
_ => {
__nm_trap();
}
}
}
t_51 = r_68;
t_53 = (t_53).wrapping_add(1u64);
}
x_69 = t_51;
{ let __nm_s = x_69;
match &*__nm_s.v {
__nm_Tstrata_types_Result_67718ba6::C0(__f0) => {
v_70 = __f0.clone();
t_71 = Big::S(0i64);
t_72 = cp_8.f_4.clone();
x_73 = __nm_blt(t_71, t_72);
if (x_73) != 0 {
t_74 = v_26.f_0.clone();
t_75 = __nm_cat(&*(Arc::<str>::from("role:")), &*(t_74));
t_76 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C41(v_26.clone())) };
t_77 = Tstd_Tuple2_2c085439 { f_0: t_75, f_1: t_76 };
r_78 = { let mut __t = v_70; let __v = t_77; __nm_push("strata.substrate.staged.abandon_plan", &mut __t, __v); __t };
} else {
r_78 = v_70;
}
x_79 = r_78;
t_80 = cp_8.f_1.clone();
{ let __nm_s = t_80;
match &*__nm_s.v {
__nm_Tstd_Option_dd6e64c0::C0 => {
r_82 = Arc::new(Vec::<Tstrata_substrate_product_OwnedEntity>::new());
}
__nm_Tstd_Option_dd6e64c0::C1(__f0) => {
v_81 = __f0.clone();
r_82 = v_81.f_3.clone();
}
_ => {
__nm_trap();
}
}
}
x_83 = r_82;
x_84 = k_std_array_concat_e9ba1a9f_u(x_83, x_48);
if (x_73) != 0 {
t_85 = v_26.f_0.clone();
t_86 = Tstrata_substrate_product_OwnedEntity { f_0: Arc::<str>::from("role"), f_1: t_85 };
r_87 = { let mut __t = x_84; let __v = t_86; __nm_push("strata.substrate.staged.abandon_plan", &mut __t, __v); __t };
} else {
r_87 = x_84;
}
x_88 = r_87;
x_89 = __nm_bofu((((x_79.len() as u64)) as u128));
t_90 = Big::S(1i64);
t_91 = __nm_bsub(x_22.clone(), t_90);
t_92 = __nm_badd(x_89.clone(), t_91);
if (__nm_beq(x_22.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.substrate.staged.abandon_plan", &*(Arc::<str>::from("division by zero")));
} else {
}
x_93 = __nm_bediv(t_92, x_22.clone());
t_94 = Big::S(0i64);
t_95 = k_std_array_range_b5e8a0dd_u(t_94, x_93);
t_96 = Arc::new(Vec::<Arc<Vec<Tstrata_types_SchemaChange>>>::new());
t_97 = Tstd_Tuple2_e4779fb4 { f_0: x_88, f_1: t_96 };
t_98 = Tstrata_types_Result_29bd0a64 { v: Arc::new(__nm_Tstrata_types_Result_29bd0a64::C0(t_97)) };
t_99 = t_98;
t_101 = 0u64;
t_102 = (t_95.len() as u64);
'l_L_103: loop {
__nm_tick("strata.substrate.staged.abandon_plan");
if ((((t_101) >= (t_102)) as u8)) != 0 {
break 'l_L_103;
} else {
}
t_100 = t_95[__nm_ix(t_101)].clone();
{ let __nm_s = t_99.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_29bd0a64::C0(__f0) => {
v_104 = __f0.clone();
x_105 = __nm_bmul(t_100.clone(), x_22.clone());
t_106 = __nm_bsub(x_89.clone(), x_105.clone());
x_107 = k_std_int_min_dc475d91_u(x_22.clone(), t_106);
t_108 = __nm_bofu((((x_79.len() as u64)) as u128));
if (((__nm_blt(x_105.clone(), Big::S(0i64))) | (((__nm_blt(x_107.clone(), Big::S(0i64))) | (((__nm_blt(t_108.clone(), x_105.clone())) | (__nm_blt(__nm_bsub(t_108.clone(), x_105.clone()), x_107.clone())))))))) != 0 {
__nm_fail("strata.substrate.staged.abandon_plan", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_109 = __nm_arr_slice("strata.substrate.staged.abandon_plan", x_79.clone(), ((__nm_btos(x_105)) as u64), ((__nm_btos(x_107)) as u64));
t_111 = { (Arc::new(move |_a0: Tstd_Tuple2_2c085439| -> Arc<str> { k_strata_substrate_staged_abandon_plan_88d8b879_l_110(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_2c085439) -> Arc<str>>) };
t_112 = Arc::new(Vec::<Arc<str>>::new());
t_113 = 0u64;
t_114 = (x_109.len() as u64);
'l_L_115: loop {
__nm_tick("strata.substrate.staged.abandon_plan");
if ((((t_113) >= (t_114)) as u8)) != 0 {
break 'l_L_115;
} else {
}
{ let __v = (&*(t_111.clone()))(x_109[__nm_ix(t_113)].clone()); __nm_push("strata.substrate.staged.abandon_plan", &mut t_112, __v); }
t_113 = (t_113).wrapping_add(1u64);
}
x_116 = t_112;
t_127 = { let __c0 = x_116; (Arc::new(move |_a0: Tstrata_substrate_product_OwnedEntity| -> u8 { k_strata_substrate_staged_abandon_plan_88d8b879_l_117(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> u8>) };
t_128 = v_104.f_0.clone();
x_129 = k_std_array_filter_5daa710c_u(t_127, t_128);
t_130 = __nm_cat(&*(x_19.clone()), &*(Arc::<str>::from("-abandon.")));
t_131 = Big::S(1i64);
t_132 = __nm_badd(t_100, t_131);
t_133 = __nm_bdec(t_132);
x_134 = __nm_cat(&*(t_130), &*(t_133));
t_135 = cp_8.f_1.clone();
{ let __nm_s = t_135;
match &*__nm_s.v {
__nm_Tstd_Option_dd6e64c0::C0 => {
r_137 = Tstd_Option_85a400cc { v: Arc::new(__nm_Tstd_Option_85a400cc::C0) };
}
__nm_Tstd_Option_dd6e64c0::C1(__f0) => {
v_136 = __f0.clone();
r_137 = v_136.f_2.clone();
}
_ => {
__nm_trap();
}
}
}
x_138 = r_137;
t_139 = cp_8.f_0.clone();
t_140 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
x_141 = Tstrata_substrate_product_InstalledRecord { f_0: t_139, f_1: x_134, f_2: x_138, f_3: x_129.clone(), f_4: t_140 };
x_142 = k_strata_substrate_product_InstalledRecord_b5b3db08(x_141);
{ let __nm_s = x_142;
match &*__nm_s.v {
__nm_Tstrata_types_Result_d7f4570e::C0(__f0) => {
v_143 = __f0.clone();
t_145 = { (Arc::new(move |_a0: Tstd_Tuple2_2c085439| -> Tstrata_types_SchemaChange { k_strata_substrate_staged_abandon_plan_88d8b879_l_144(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_2c085439) -> Tstrata_types_SchemaChange>) };
t_146 = Arc::new(Vec::<Tstrata_types_SchemaChange>::new());
t_147 = 0u64;
t_148 = (x_109.len() as u64);
'l_L_149: loop {
__nm_tick("strata.substrate.staged.abandon_plan");
if ((((t_147) >= (t_148)) as u8)) != 0 {
break 'l_L_149;
} else {
}
{ let __v = (&*(t_145.clone()))(x_109[__nm_ix(t_147)].clone()); __nm_push("strata.substrate.staged.abandon_plan", &mut t_146, __v); }
t_147 = (t_147).wrapping_add(1u64);
}
x_150 = t_146;
t_151 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C48(v_143)) };
x_152 = { let mut __t = x_150; let __v = t_151; __nm_push("strata.substrate.staged.abandon_plan", &mut __t, __v); __t };
t_153 = v_104.f_1.clone();
t_154 = { let mut __t = t_153; let __v = x_152; __nm_push("strata.substrate.staged.abandon_plan", &mut __t, __v); __t };
t_155 = Tstd_Tuple2_e4779fb4 { f_0: x_129, f_1: t_154 };
r_158 = Tstrata_types_Result_29bd0a64 { v: Arc::new(__nm_Tstrata_types_Result_29bd0a64::C0(t_155)) };
}
__nm_Tstrata_types_Result_d7f4570e::C1(__f0) => {
v_156 = __f0.clone();
t_157 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C3(v_156)) };
r_158 = Tstrata_types_Result_29bd0a64 { v: Arc::new(__nm_Tstrata_types_Result_29bd0a64::C1(t_157)) };
}
_ => {
__nm_trap();
}
}
}
r_160 = r_158;
}
__nm_Tstrata_types_Result_29bd0a64::C1(__f0) => {
v_159 = __f0.clone();
r_160 = t_99;
}
_ => {
__nm_trap();
}
}
}
t_99 = r_160;
t_101 = (t_101).wrapping_add(1u64);
}
x_161 = t_99;
{ let __nm_s = x_161;
match &*__nm_s.v {
__nm_Tstrata_types_Result_29bd0a64::C0(__f0) => {
v_162 = __f0.clone();
t_163 = cp_8.f_1.clone();
{ let __nm_s = t_163;
match &*__nm_s.v {
__nm_Tstd_Option_dd6e64c0::C0 => {
t_164 = cp_8.f_0.clone();
t_165 = k_strata_kernel_model_ProductId_new_fad5771e(t_164);
{ let __nm_s = t_165;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5f6c40d2::C0(__f0) => {
v_166 = __f0.clone();
t_167 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C49(v_166)) };
r_179 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C0(t_167)) };
}
__nm_Tstrata_types_Result_5f6c40d2::C1(__f0) => {
v_168 = __f0.clone();
t_169 = v_168.f_0.clone();
t_170 = k_strata_kernel_debug_str_366768f8(t_169);
t_171 = __nm_cat(&*(Arc::<str>::from("TypeConstraintViolation { type_id: ")), &*(t_170));
t_172 = __nm_cat(&*(t_171), &*(Arc::<str>::from(", constraint: ")));
t_173 = v_168.f_1.clone();
t_174 = k_strata_kernel_debug_str_366768f8(t_173);
t_175 = __nm_cat(&*(t_172), &*(t_174));
t_176 = __nm_cat(&*(t_175), &*(Arc::<str>::from(" }")));
t_177 = __nm_cat(&*(Arc::<str>::from("the product id: ")), &*(t_176));
t_178 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C3(t_177)) };
r_179 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C1(t_178)) };
}
_ => {
__nm_trap();
}
}
}
r_187 = r_179;
}
__nm_Tstd_Option_dd6e64c0::C1(__f0) => {
v_180 = __f0.clone();
t_181 = k_strata_substrate_product_InstalledRecord_b5b3db08(v_180);
{ let __nm_s = t_181;
match &*__nm_s.v {
__nm_Tstrata_types_Result_d7f4570e::C0(__f0) => {
v_182 = __f0.clone();
t_183 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C48(v_182)) };
r_186 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C0(t_183)) };
}
__nm_Tstrata_types_Result_d7f4570e::C1(__f0) => {
v_184 = __f0.clone();
t_185 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C3(v_184)) };
r_186 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C1(t_185)) };
}
_ => {
__nm_trap();
}
}
}
r_187 = r_186;
}
_ => {
__nm_trap();
}
}
}
x_188 = r_187;
{ let __nm_s = x_188;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0cd21f3c::C0(__f0) => {
v_189 = __f0.clone();
t_190 = v_162.f_1.clone();
x_191 = __nm_bofu((((t_190.len() as u64)) as u128));
t_192 = Big::S(0i64);
t_193 = __nm_beq(x_191.clone(), t_192);
if (t_193) != 0 {
t_194 = v_162.f_1.clone();
r_214 = Tstrata_types_Result_fa8d2163 { v: Arc::new(__nm_Tstrata_types_Result_fa8d2163::C0(t_194)) };
} else {
t_195 = v_162.f_1.clone();
t_196 = Big::S(1i64);
t_197 = __nm_bsub(x_191.clone(), t_196);
t_198 = __nm_bofu((((t_195.len() as u64)) as u128));
if (((__nm_blt(t_197.clone(), Big::S(0i64))) | (__nm_ble(t_198, t_197.clone())))) != 0 {
__nm_fail("strata.substrate.staged.abandon_plan", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_199 = t_195[__nm_ix(((__nm_btos(t_197)) as u64))].clone();
x_200 = __nm_bofu((((x_199.len() as u64)) as u128));
t_201 = Big::S(0i64);
t_202 = Big::S(1i64);
t_203 = __nm_bsub(x_200, t_202);
t_204 = __nm_bofu((((x_199.len() as u64)) as u128));
if (((__nm_blt(t_201.clone(), Big::S(0i64))) | (((__nm_blt(t_203.clone(), Big::S(0i64))) | (((__nm_blt(t_204.clone(), t_201.clone())) | (__nm_blt(__nm_bsub(t_204.clone(), t_201.clone()), t_203.clone())))))))) != 0 {
__nm_fail("strata.substrate.staged.abandon_plan", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_205 = __nm_arr_slice("strata.substrate.staged.abandon_plan", x_199, ((__nm_btos(t_201)) as u64), ((__nm_btos(t_203)) as u64));
x_206 = { let mut __t = x_205; let __v = v_189; __nm_push("strata.substrate.staged.abandon_plan", &mut __t, __v); __t };
t_207 = v_162.f_1.clone();
t_208 = Big::S(0i64);
t_209 = Big::S(1i64);
t_210 = __nm_bsub(x_191, t_209);
t_211 = __nm_bofu((((t_207.len() as u64)) as u128));
if (((__nm_blt(t_208.clone(), Big::S(0i64))) | (((__nm_blt(t_210.clone(), Big::S(0i64))) | (((__nm_blt(t_211.clone(), t_208.clone())) | (__nm_blt(__nm_bsub(t_211.clone(), t_208.clone()), t_210.clone())))))))) != 0 {
__nm_fail("strata.substrate.staged.abandon_plan", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_212 = __nm_arr_slice("strata.substrate.staged.abandon_plan", t_207, ((__nm_btos(t_208)) as u64), ((__nm_btos(t_210)) as u64));
x_213 = { let mut __t = t_212; let __v = x_206; __nm_push("strata.substrate.staged.abandon_plan", &mut __t, __v); __t };
r_214 = Tstrata_types_Result_fa8d2163 { v: Arc::new(__nm_Tstrata_types_Result_fa8d2163::C0(x_213)) };
}
r_216 = r_214;
}
__nm_Tstrata_types_Result_0cd21f3c::C1(__f0) => {
v_215 = __f0.clone();
r_216 = Tstrata_types_Result_fa8d2163 { v: Arc::new(__nm_Tstrata_types_Result_fa8d2163::C1(v_215)) };
}
_ => {
__nm_trap();
}
}
}
r_218 = r_216;
}
__nm_Tstrata_types_Result_29bd0a64::C1(__f0) => {
v_217 = __f0.clone();
r_218 = Tstrata_types_Result_fa8d2163 { v: Arc::new(__nm_Tstrata_types_Result_fa8d2163::C1(v_217)) };
}
_ => {
__nm_trap();
}
}
}
r_220 = r_218;
}
__nm_Tstrata_types_Result_67718ba6::C1(__f0) => {
v_219 = __f0.clone();
r_220 = Tstrata_types_Result_fa8d2163 { v: Arc::new(__nm_Tstrata_types_Result_fa8d2163::C1(v_219)) };
}
_ => {
__nm_trap();
}
}
}
r_232 = r_220;
}
__nm_Tstrata_types_Result_6609bc17::C1(__f0) => {
v_221 = __f0.clone();
t_222 = v_221.f_0.clone();
t_223 = k_strata_kernel_debug_str_366768f8(t_222);
t_224 = __nm_cat(&*(Arc::<str>::from("TypeConstraintViolation { type_id: ")), &*(t_223));
t_225 = __nm_cat(&*(t_224), &*(Arc::<str>::from(", constraint: ")));
t_226 = v_221.f_1.clone();
t_227 = k_strata_kernel_debug_str_366768f8(t_226);
t_228 = __nm_cat(&*(t_225), &*(t_227));
t_229 = __nm_cat(&*(t_228), &*(Arc::<str>::from(" }")));
t_230 = __nm_cat(&*(Arc::<str>::from("the staging role name: ")), &*(t_229));
t_231 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C3(t_230)) };
r_232 = Tstrata_types_Result_fa8d2163 { v: Arc::new(__nm_Tstrata_types_Result_fa8d2163::C1(t_231)) };
}
_ => {
__nm_trap();
}
}
}
r_233 = r_232;
}
return r_233;
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_l_110(mut a0: Tstd_Tuple2_2c085439) -> Arc<str> {
return a0.f_0.clone();
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_l_117(mut cp_125: Arc<Vec<Arc<str>>>, mut a0: Tstrata_substrate_product_OwnedEntity) -> u8 {
let mut t_124: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_126: u8 = 0u8;
t_124 = { let __c0 = a0; (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_substrate_staged_abandon_plan_88d8b879_l_118(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_126 = k_std_array_any_2cbde623_u(t_124, cp_125);
return ((t_126) ^ (1u8));
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_l_118(mut cp_119: Tstrata_substrate_product_OwnedEntity, mut a0: Arc<str>) -> u8 {
let mut t_120: Arc<str> = Arc::<str>::from("");
let mut t_121: Arc<str> = Arc::<str>::from("");
let mut t_122: Arc<str> = Arc::<str>::from("");
let mut t_123: Arc<str> = Arc::<str>::from("");
t_120 = cp_119.f_0.clone();
t_121 = __nm_cat(&*(t_120), &*(Arc::<str>::from(":")));
t_122 = cp_119.f_1.clone();
t_123 = __nm_cat(&*(t_121), &*(t_122));
return __nm_seq(&*(a0), &*(t_123));
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_l_144(mut a0: Tstd_Tuple2_2c085439) -> Tstrata_types_SchemaChange {
return a0.f_1.clone();
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_l_40(mut a0: Tstrata_substrate_product_OwnedEntity) -> Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_substrate_product_OwnedEntity| -> Tstd_Ordering { k_strata_substrate_staged_abandon_plan_88d8b879_l_41(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering>) };
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_l_41(mut cp_42: Tstrata_substrate_product_OwnedEntity, mut a0: Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering {
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: u8 = 0u8;
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: u8 = 0u8;
t_43 = cp_42.f_0.clone();
t_44 = k_strata_substrate_staged_removal_rank_9bd9ab7a(t_43);
t_45 = a0.f_0.clone();
t_46 = k_strata_substrate_staged_removal_rank_9bd9ab7a(t_45);
return k_std_cmp_u8_a8bc51a4_u(t_44, t_46);
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_u(mut a0: Tstrata_substrate_staged_StagedJob, mut a1: Tstrata_substrate_staged_AbandonBy) -> Tstrata_types_Result_fa8d2163 {
let mut v_0: Tstrata_substrate_staged_Authority = Tstrata_substrate_staged_Authority::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut r_5: u8 = 0u8;
let mut t_6: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut t_7: Tstrata_substrate_stages_StagePlan = Tstrata_substrate_stages_StagePlan::__nm_zero();
let mut x_8: Arc<Vec<Tstrata_substrate_stages_Stage>> = Arc::new(Vec::new());
let mut x_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: u8 = 0u8;
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: Tstrata_substrate_stages_Stage = Tstrata_substrate_stages_Stage::__nm_zero();
let mut r_16: Arc<str> = Arc::<str>::from("");
let mut x_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut x_20: Big = Big::default();
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Tstrata_types_Result_6609bc17 = Tstrata_types_Result_6609bc17::__nm_zero();
let mut v_24: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_25: Big = Big::default();
let mut x_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut t_29: Arc<Vec<Tstrata_substrate_stages_Stage>> = Arc::new(Vec::new());
let mut t_30: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_31: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_32: Tstrata_substrate_stages_Stage = Tstrata_substrate_stages_Stage::__nm_zero();
let mut t_33: u64 = 0u64;
let mut t_34: u64 = 0u64;
let mut t_36: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut x_37: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_45: Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_substrate_product_OwnedEntity| -> Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering>>);
let mut x_46: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_47: Arc<Vec<Tstd_Tuple2_2c085439>> = Arc::new(Vec::new());
let mut t_48: Tstrata_types_Result_67718ba6 = Tstrata_types_Result_67718ba6::__nm_zero();
let mut t_49: Tstrata_types_Result_67718ba6 = Tstrata_types_Result_67718ba6::__nm_zero();
let mut t_50: Tstrata_substrate_product_OwnedEntity = Tstrata_substrate_product_OwnedEntity::__nm_zero();
let mut t_51: u64 = 0u64;
let mut t_52: u64 = 0u64;
let mut v_54: Arc<Vec<Tstd_Tuple2_2c085439>> = Arc::new(Vec::new());
let mut t_55: Tstrata_types_Result_0cd21f3c = Tstrata_types_Result_0cd21f3c::__nm_zero();
let mut v_56: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Tstd_Tuple2_2c085439 = Tstd_Tuple2_2c085439::__nm_zero();
let mut t_62: Arc<Vec<Tstd_Tuple2_2c085439>> = Arc::new(Vec::new());
let mut v_63: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_64: Tstrata_types_Result_67718ba6 = Tstrata_types_Result_67718ba6::__nm_zero();
let mut v_65: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_66: Tstrata_types_Result_67718ba6 = Tstrata_types_Result_67718ba6::__nm_zero();
let mut x_67: Tstrata_types_Result_67718ba6 = Tstrata_types_Result_67718ba6::__nm_zero();
let mut v_68: Arc<Vec<Tstd_Tuple2_2c085439>> = Arc::new(Vec::new());
let mut t_69: Big = Big::default();
let mut t_70: Big = Big::default();
let mut x_71: u8 = 0u8;
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_75: Tstd_Tuple2_2c085439 = Tstd_Tuple2_2c085439::__nm_zero();
let mut r_76: Arc<Vec<Tstd_Tuple2_2c085439>> = Arc::new(Vec::new());
let mut x_77: Arc<Vec<Tstd_Tuple2_2c085439>> = Arc::new(Vec::new());
let mut t_78: Tstd_Option_dd6e64c0 = Tstd_Option_dd6e64c0::__nm_zero();
let mut v_79: Tstrata_substrate_product_InstalledRecord = Tstrata_substrate_product_InstalledRecord::__nm_zero();
let mut r_80: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut x_81: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut x_82: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Tstrata_substrate_product_OwnedEntity = Tstrata_substrate_product_OwnedEntity::__nm_zero();
let mut r_85: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut x_86: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut x_87: Big = Big::default();
let mut t_88: Big = Big::default();
let mut t_89: Big = Big::default();
let mut t_90: Big = Big::default();
let mut x_91: Big = Big::default();
let mut t_92: Big = Big::default();
let mut t_93: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_94: Arc<Vec<Arc<Vec<Tstrata_types_SchemaChange>>>> = Arc::new(Vec::new());
let mut t_95: Tstd_Tuple2_e4779fb4 = Tstd_Tuple2_e4779fb4::__nm_zero();
let mut t_96: Tstrata_types_Result_29bd0a64 = Tstrata_types_Result_29bd0a64::__nm_zero();
let mut t_97: Tstrata_types_Result_29bd0a64 = Tstrata_types_Result_29bd0a64::__nm_zero();
let mut t_98: Big = Big::default();
let mut t_99: u64 = 0u64;
let mut t_100: u64 = 0u64;
let mut v_102: Tstd_Tuple2_e4779fb4 = Tstd_Tuple2_e4779fb4::__nm_zero();
let mut x_103: Big = Big::default();
let mut t_104: Big = Big::default();
let mut x_105: Big = Big::default();
let mut t_106: Big = Big::default();
let mut x_107: Arc<Vec<Tstd_Tuple2_2c085439>> = Arc::new(Vec::new());
let mut t_109: Arc<dyn Fn(Tstd_Tuple2_2c085439) -> Arc<str>> = (Arc::new(|_p0: Tstd_Tuple2_2c085439| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_2c085439) -> Arc<str>>);
let mut t_110: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_111: u64 = 0u64;
let mut t_112: u64 = 0u64;
let mut x_114: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_125: Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> u8> = (Arc::new(|_p0: Tstrata_substrate_product_OwnedEntity| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> u8>);
let mut t_126: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut x_127: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_128: Arc<str> = Arc::<str>::from("");
let mut t_129: Big = Big::default();
let mut t_130: Big = Big::default();
let mut t_131: Arc<str> = Arc::<str>::from("");
let mut x_132: Arc<str> = Arc::<str>::from("");
let mut t_133: Tstd_Option_dd6e64c0 = Tstd_Option_dd6e64c0::__nm_zero();
let mut v_134: Tstrata_substrate_product_InstalledRecord = Tstrata_substrate_product_InstalledRecord::__nm_zero();
let mut r_135: Tstd_Option_85a400cc = Tstd_Option_85a400cc::__nm_zero();
let mut x_136: Tstd_Option_85a400cc = Tstd_Option_85a400cc::__nm_zero();
let mut t_137: Arc<str> = Arc::<str>::from("");
let mut t_138: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut x_139: Tstrata_substrate_product_InstalledRecord = Tstrata_substrate_product_InstalledRecord::__nm_zero();
let mut x_140: Tstrata_types_Result_d7f4570e = Tstrata_types_Result_d7f4570e::__nm_zero();
let mut v_141: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_143: Arc<dyn Fn(Tstd_Tuple2_2c085439) -> Tstrata_types_SchemaChange> = (Arc::new(|_p0: Tstd_Tuple2_2c085439| -> Tstrata_types_SchemaChange { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_2c085439) -> Tstrata_types_SchemaChange>);
let mut t_144: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_145: u64 = 0u64;
let mut t_146: u64 = 0u64;
let mut x_148: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_149: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut x_150: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_151: Arc<Vec<Arc<Vec<Tstrata_types_SchemaChange>>>> = Arc::new(Vec::new());
let mut t_152: Arc<Vec<Arc<Vec<Tstrata_types_SchemaChange>>>> = Arc::new(Vec::new());
let mut t_153: Tstd_Tuple2_e4779fb4 = Tstd_Tuple2_e4779fb4::__nm_zero();
let mut v_154: Arc<str> = Arc::<str>::from("");
let mut t_155: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_156: Tstrata_types_Result_29bd0a64 = Tstrata_types_Result_29bd0a64::__nm_zero();
let mut v_157: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_158: Tstrata_types_Result_29bd0a64 = Tstrata_types_Result_29bd0a64::__nm_zero();
let mut x_159: Tstrata_types_Result_29bd0a64 = Tstrata_types_Result_29bd0a64::__nm_zero();
let mut v_160: Tstd_Tuple2_e4779fb4 = Tstd_Tuple2_e4779fb4::__nm_zero();
let mut t_161: Tstd_Option_dd6e64c0 = Tstd_Option_dd6e64c0::__nm_zero();
let mut t_162: Arc<str> = Arc::<str>::from("");
let mut t_163: Tstrata_types_Result_5f6c40d2 = Tstrata_types_Result_5f6c40d2::__nm_zero();
let mut v_164: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_165: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut v_166: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_167: Arc<str> = Arc::<str>::from("");
let mut t_168: Arc<str> = Arc::<str>::from("");
let mut t_169: Arc<str> = Arc::<str>::from("");
let mut t_170: Arc<str> = Arc::<str>::from("");
let mut t_171: Arc<str> = Arc::<str>::from("");
let mut t_172: Arc<str> = Arc::<str>::from("");
let mut t_173: Arc<str> = Arc::<str>::from("");
let mut t_174: Arc<str> = Arc::<str>::from("");
let mut t_175: Arc<str> = Arc::<str>::from("");
let mut t_176: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_177: Tstrata_types_Result_0cd21f3c = Tstrata_types_Result_0cd21f3c::__nm_zero();
let mut v_178: Tstrata_substrate_product_InstalledRecord = Tstrata_substrate_product_InstalledRecord::__nm_zero();
let mut t_179: Tstrata_types_Result_d7f4570e = Tstrata_types_Result_d7f4570e::__nm_zero();
let mut v_180: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_181: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut v_182: Arc<str> = Arc::<str>::from("");
let mut t_183: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_184: Tstrata_types_Result_0cd21f3c = Tstrata_types_Result_0cd21f3c::__nm_zero();
let mut r_185: Tstrata_types_Result_0cd21f3c = Tstrata_types_Result_0cd21f3c::__nm_zero();
let mut x_186: Tstrata_types_Result_0cd21f3c = Tstrata_types_Result_0cd21f3c::__nm_zero();
let mut v_187: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_188: Arc<Vec<Arc<Vec<Tstrata_types_SchemaChange>>>> = Arc::new(Vec::new());
let mut x_189: Big = Big::default();
let mut t_190: Big = Big::default();
let mut t_191: u8 = 0u8;
let mut t_192: Arc<Vec<Arc<Vec<Tstrata_types_SchemaChange>>>> = Arc::new(Vec::new());
let mut t_193: Arc<Vec<Arc<Vec<Tstrata_types_SchemaChange>>>> = Arc::new(Vec::new());
let mut t_194: Big = Big::default();
let mut t_195: Big = Big::default();
let mut t_196: Big = Big::default();
let mut x_197: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut x_198: Big = Big::default();
let mut t_199: Big = Big::default();
let mut t_200: Big = Big::default();
let mut t_201: Big = Big::default();
let mut t_202: Big = Big::default();
let mut x_203: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut x_204: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_205: Arc<Vec<Arc<Vec<Tstrata_types_SchemaChange>>>> = Arc::new(Vec::new());
let mut t_206: Big = Big::default();
let mut t_207: Big = Big::default();
let mut t_208: Big = Big::default();
let mut t_209: Big = Big::default();
let mut t_210: Arc<Vec<Arc<Vec<Tstrata_types_SchemaChange>>>> = Arc::new(Vec::new());
let mut x_211: Arc<Vec<Arc<Vec<Tstrata_types_SchemaChange>>>> = Arc::new(Vec::new());
let mut r_212: Tstrata_types_Result_fa8d2163 = Tstrata_types_Result_fa8d2163::__nm_zero();
let mut v_213: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_214: Tstrata_types_Result_fa8d2163 = Tstrata_types_Result_fa8d2163::__nm_zero();
let mut v_215: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_216: Tstrata_types_Result_fa8d2163 = Tstrata_types_Result_fa8d2163::__nm_zero();
let mut v_217: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_218: Tstrata_types_Result_fa8d2163 = Tstrata_types_Result_fa8d2163::__nm_zero();
let mut v_219: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_220: Arc<str> = Arc::<str>::from("");
let mut t_221: Arc<str> = Arc::<str>::from("");
let mut t_222: Arc<str> = Arc::<str>::from("");
let mut t_223: Arc<str> = Arc::<str>::from("");
let mut t_224: Arc<str> = Arc::<str>::from("");
let mut t_225: Arc<str> = Arc::<str>::from("");
let mut t_226: Arc<str> = Arc::<str>::from("");
let mut t_227: Arc<str> = Arc::<str>::from("");
let mut t_228: Arc<str> = Arc::<str>::from("");
let mut t_229: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_230: Tstrata_types_Result_fa8d2163 = Tstrata_types_Result_fa8d2163::__nm_zero();
let mut r_231: Tstrata_types_Result_fa8d2163 = Tstrata_types_Result_fa8d2163::__nm_zero();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_substrate_staged_AbandonBy::C0(__f0) => {
v_0 = __f0.clone();
t_1 = v_0.f_1.clone();
t_2 = ((t_1) ^ (1u8));
t_3 = v_0.f_2.clone();
t_4 = ((t_3) ^ (1u8));
r_5 = ((t_2) | (t_4));
}
__nm_Tstrata_substrate_staged_AbandonBy::C1 => {
r_5 = 0u8;
}
__nm_Tstrata_substrate_staged_AbandonBy::C2 => {
r_5 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_5) != 0 {
t_6 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C2(Arc::<str>::from("abandoning a staged upgrade needs an owner with step-up"))) };
r_231 = Tstrata_types_Result_fa8d2163 { v: Arc::new(__nm_Tstrata_types_Result_fa8d2163::C1(t_6)) };
} else {
t_7 = a0.f_2.clone();
x_8 = t_7.f_0.clone();
x_9 = __nm_bofu((((x_8.len() as u64)) as u128));
t_10 = Big::S(0i64);
t_11 = __nm_beq(x_9.clone(), t_10);
if (t_11) != 0 {
r_16 = Arc::<str>::from("");
} else {
t_12 = Big::S(1i64);
t_13 = __nm_bsub(x_9.clone(), t_12);
t_14 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_13.clone(), Big::S(0i64))) | (__nm_ble(t_14, t_13.clone())))) != 0 {
__nm_fail("strata.substrate.staged.abandon_plan", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_15 = x_8[__nm_ix(((__nm_btos(t_13)) as u64))].clone();
r_16 = t_15.f_0.clone();
}
x_17 = r_16;
t_18 = k_strata_kernel_limits_MAX_SCHEMA_CHANGES_7b96acc7(0u8);
t_19 = Big::S(1i64);
x_20 = __nm_bsub(t_18, t_19);
t_21 = a0.f_0.clone();
t_22 = k_strata_substrate_stages_staging_role_b2a884d3(t_21);
t_23 = k_strata_kernel_model_RoleId_new_e9c8ab63(t_22);
{ let __nm_s = t_23;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6609bc17::C0(__f0) => {
v_24 = __f0.clone();
t_25 = a0.f_4.clone();
x_26 = k_std_int_min_dc475d91_u(t_25, x_9);
t_27 = Big::S(0i64);
t_28 = __nm_bofu((((x_8.len() as u64)) as u128));
if (((__nm_blt(t_27.clone(), Big::S(0i64))) | (((__nm_blt(x_26.clone(), Big::S(0i64))) | (((__nm_blt(t_28.clone(), t_27.clone())) | (__nm_blt(__nm_bsub(t_28.clone(), t_27.clone()), x_26.clone())))))))) != 0 {
__nm_fail("strata.substrate.staged.abandon_plan", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_29 = __nm_arr_slice("strata.substrate.staged.abandon_plan", x_8, ((__nm_btos(t_27)) as u64), ((__nm_btos(x_26)) as u64));
t_30 = Arc::new(Vec::<Tstrata_substrate_product_OwnedEntity>::new());
t_31 = t_30;
t_33 = 0u64;
t_34 = (t_29.len() as u64);
'l_L_35: loop {
__nm_tick("strata.substrate.staged.abandon_plan");
if ((((t_33) >= (t_34)) as u8)) != 0 {
break 'l_L_35;
} else {
}
t_32 = t_29[__nm_ix(t_33)].clone();
t_36 = t_32.f_2.clone();
t_31 = k_std_array_concat_e9ba1a9f_u(t_31, t_36);
t_33 = (t_33).wrapping_add(1u64);
}
x_37 = t_31;
t_45 = { (Arc::new(move |_a0: Tstrata_substrate_product_OwnedEntity| -> Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering> { k_strata_substrate_staged_abandon_plan_88d8b879_u_l_38(_a0) }) as Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering>>) };
x_46 = k_std_array_sort_c01fad24_u(t_45, x_37);
t_47 = Arc::new(Vec::<Tstd_Tuple2_2c085439>::new());
t_48 = Tstrata_types_Result_67718ba6 { v: Arc::new(__nm_Tstrata_types_Result_67718ba6::C0(t_47)) };
t_49 = t_48;
t_51 = 0u64;
t_52 = (x_46.len() as u64);
'l_L_53: loop {
__nm_tick("strata.substrate.staged.abandon_plan");
if ((((t_51) >= (t_52)) as u8)) != 0 {
break 'l_L_53;
} else {
}
t_50 = x_46[__nm_ix(t_51)].clone();
{ let __nm_s = t_49.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_67718ba6::C0(__f0) => {
v_54 = __f0.clone();
t_55 = k_strata_substrate_staged_removal_of_436a5267(t_50.clone());
{ let __nm_s = t_55;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0cd21f3c::C0(__f0) => {
v_56 = __f0.clone();
t_57 = t_50.f_0.clone();
t_58 = __nm_cat(&*(t_57), &*(Arc::<str>::from(":")));
t_59 = t_50.f_1.clone();
t_60 = __nm_cat(&*(t_58), &*(t_59));
t_61 = Tstd_Tuple2_2c085439 { f_0: t_60, f_1: v_56 };
t_62 = { let mut __t = v_54; let __v = t_61; __nm_push("strata.substrate.staged.abandon_plan", &mut __t, __v); __t };
r_64 = Tstrata_types_Result_67718ba6 { v: Arc::new(__nm_Tstrata_types_Result_67718ba6::C0(t_62)) };
}
__nm_Tstrata_types_Result_0cd21f3c::C1(__f0) => {
v_63 = __f0.clone();
r_64 = Tstrata_types_Result_67718ba6 { v: Arc::new(__nm_Tstrata_types_Result_67718ba6::C1(v_63)) };
}
_ => {
__nm_trap();
}
}
}
r_66 = r_64;
}
__nm_Tstrata_types_Result_67718ba6::C1(__f0) => {
v_65 = __f0.clone();
r_66 = t_49;
}
_ => {
__nm_trap();
}
}
}
t_49 = r_66;
t_51 = (t_51).wrapping_add(1u64);
}
x_67 = t_49;
{ let __nm_s = x_67;
match &*__nm_s.v {
__nm_Tstrata_types_Result_67718ba6::C0(__f0) => {
v_68 = __f0.clone();
t_69 = Big::S(0i64);
t_70 = a0.f_4.clone();
x_71 = __nm_blt(t_69, t_70);
if (x_71) != 0 {
t_72 = v_24.f_0.clone();
t_73 = __nm_cat(&*(Arc::<str>::from("role:")), &*(t_72));
t_74 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C41(v_24.clone())) };
t_75 = Tstd_Tuple2_2c085439 { f_0: t_73, f_1: t_74 };
r_76 = { let mut __t = v_68; let __v = t_75; __nm_push("strata.substrate.staged.abandon_plan", &mut __t, __v); __t };
} else {
r_76 = v_68;
}
x_77 = r_76;
t_78 = a0.f_1.clone();
{ let __nm_s = t_78;
match &*__nm_s.v {
__nm_Tstd_Option_dd6e64c0::C0 => {
r_80 = Arc::new(Vec::<Tstrata_substrate_product_OwnedEntity>::new());
}
__nm_Tstd_Option_dd6e64c0::C1(__f0) => {
v_79 = __f0.clone();
r_80 = v_79.f_3.clone();
}
_ => {
__nm_trap();
}
}
}
x_81 = r_80;
x_82 = k_std_array_concat_e9ba1a9f_u(x_81, x_46);
if (x_71) != 0 {
t_83 = v_24.f_0.clone();
t_84 = Tstrata_substrate_product_OwnedEntity { f_0: Arc::<str>::from("role"), f_1: t_83 };
r_85 = { let mut __t = x_82; let __v = t_84; __nm_push("strata.substrate.staged.abandon_plan", &mut __t, __v); __t };
} else {
r_85 = x_82;
}
x_86 = r_85;
x_87 = __nm_bofu((((x_77.len() as u64)) as u128));
t_88 = Big::S(1i64);
t_89 = __nm_bsub(x_20.clone(), t_88);
t_90 = __nm_badd(x_87.clone(), t_89);
if (__nm_beq(x_20.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.substrate.staged.abandon_plan", &*(Arc::<str>::from("division by zero")));
} else {
}
x_91 = __nm_bediv(t_90, x_20.clone());
t_92 = Big::S(0i64);
t_93 = k_std_array_range_b5e8a0dd_u(t_92, x_91);
t_94 = Arc::new(Vec::<Arc<Vec<Tstrata_types_SchemaChange>>>::new());
t_95 = Tstd_Tuple2_e4779fb4 { f_0: x_86, f_1: t_94 };
t_96 = Tstrata_types_Result_29bd0a64 { v: Arc::new(__nm_Tstrata_types_Result_29bd0a64::C0(t_95)) };
t_97 = t_96;
t_99 = 0u64;
t_100 = (t_93.len() as u64);
'l_L_101: loop {
__nm_tick("strata.substrate.staged.abandon_plan");
if ((((t_99) >= (t_100)) as u8)) != 0 {
break 'l_L_101;
} else {
}
t_98 = t_93[__nm_ix(t_99)].clone();
{ let __nm_s = t_97.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_29bd0a64::C0(__f0) => {
v_102 = __f0.clone();
x_103 = __nm_bmul(t_98.clone(), x_20.clone());
t_104 = __nm_bsub(x_87.clone(), x_103.clone());
x_105 = k_std_int_min_dc475d91_u(x_20.clone(), t_104);
t_106 = __nm_bofu((((x_77.len() as u64)) as u128));
if (((__nm_blt(x_103.clone(), Big::S(0i64))) | (((__nm_blt(x_105.clone(), Big::S(0i64))) | (((__nm_blt(t_106.clone(), x_103.clone())) | (__nm_blt(__nm_bsub(t_106.clone(), x_103.clone()), x_105.clone())))))))) != 0 {
__nm_fail("strata.substrate.staged.abandon_plan", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_107 = __nm_arr_slice("strata.substrate.staged.abandon_plan", x_77.clone(), ((__nm_btos(x_103)) as u64), ((__nm_btos(x_105)) as u64));
t_109 = { (Arc::new(move |_a0: Tstd_Tuple2_2c085439| -> Arc<str> { k_strata_substrate_staged_abandon_plan_88d8b879_u_l_108(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_2c085439) -> Arc<str>>) };
t_110 = Arc::new(Vec::<Arc<str>>::new());
t_111 = 0u64;
t_112 = (x_107.len() as u64);
'l_L_113: loop {
__nm_tick("strata.substrate.staged.abandon_plan");
if ((((t_111) >= (t_112)) as u8)) != 0 {
break 'l_L_113;
} else {
}
{ let __v = (&*(t_109.clone()))(x_107[__nm_ix(t_111)].clone()); __nm_push("strata.substrate.staged.abandon_plan", &mut t_110, __v); }
t_111 = (t_111).wrapping_add(1u64);
}
x_114 = t_110;
t_125 = { let __c0 = x_114; (Arc::new(move |_a0: Tstrata_substrate_product_OwnedEntity| -> u8 { k_strata_substrate_staged_abandon_plan_88d8b879_u_l_115(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> u8>) };
t_126 = v_102.f_0.clone();
x_127 = k_std_array_filter_5daa710c_u(t_125, t_126);
t_128 = __nm_cat(&*(x_17.clone()), &*(Arc::<str>::from("-abandon.")));
t_129 = Big::S(1i64);
t_130 = __nm_badd(t_98, t_129);
t_131 = __nm_bdec(t_130);
x_132 = __nm_cat(&*(t_128), &*(t_131));
t_133 = a0.f_1.clone();
{ let __nm_s = t_133;
match &*__nm_s.v {
__nm_Tstd_Option_dd6e64c0::C0 => {
r_135 = Tstd_Option_85a400cc { v: Arc::new(__nm_Tstd_Option_85a400cc::C0) };
}
__nm_Tstd_Option_dd6e64c0::C1(__f0) => {
v_134 = __f0.clone();
r_135 = v_134.f_2.clone();
}
_ => {
__nm_trap();
}
}
}
x_136 = r_135;
t_137 = a0.f_0.clone();
t_138 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
x_139 = Tstrata_substrate_product_InstalledRecord { f_0: t_137, f_1: x_132, f_2: x_136, f_3: x_127.clone(), f_4: t_138 };
x_140 = k_strata_substrate_product_InstalledRecord_b5b3db08(x_139);
{ let __nm_s = x_140;
match &*__nm_s.v {
__nm_Tstrata_types_Result_d7f4570e::C0(__f0) => {
v_141 = __f0.clone();
t_143 = { (Arc::new(move |_a0: Tstd_Tuple2_2c085439| -> Tstrata_types_SchemaChange { k_strata_substrate_staged_abandon_plan_88d8b879_u_l_142(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_2c085439) -> Tstrata_types_SchemaChange>) };
t_144 = Arc::new(Vec::<Tstrata_types_SchemaChange>::new());
t_145 = 0u64;
t_146 = (x_107.len() as u64);
'l_L_147: loop {
__nm_tick("strata.substrate.staged.abandon_plan");
if ((((t_145) >= (t_146)) as u8)) != 0 {
break 'l_L_147;
} else {
}
{ let __v = (&*(t_143.clone()))(x_107[__nm_ix(t_145)].clone()); __nm_push("strata.substrate.staged.abandon_plan", &mut t_144, __v); }
t_145 = (t_145).wrapping_add(1u64);
}
x_148 = t_144;
t_149 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C48(v_141)) };
x_150 = { let mut __t = x_148; let __v = t_149; __nm_push("strata.substrate.staged.abandon_plan", &mut __t, __v); __t };
t_151 = v_102.f_1.clone();
t_152 = { let mut __t = t_151; let __v = x_150; __nm_push("strata.substrate.staged.abandon_plan", &mut __t, __v); __t };
t_153 = Tstd_Tuple2_e4779fb4 { f_0: x_127, f_1: t_152 };
r_156 = Tstrata_types_Result_29bd0a64 { v: Arc::new(__nm_Tstrata_types_Result_29bd0a64::C0(t_153)) };
}
__nm_Tstrata_types_Result_d7f4570e::C1(__f0) => {
v_154 = __f0.clone();
t_155 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C3(v_154)) };
r_156 = Tstrata_types_Result_29bd0a64 { v: Arc::new(__nm_Tstrata_types_Result_29bd0a64::C1(t_155)) };
}
_ => {
__nm_trap();
}
}
}
r_158 = r_156;
}
__nm_Tstrata_types_Result_29bd0a64::C1(__f0) => {
v_157 = __f0.clone();
r_158 = t_97;
}
_ => {
__nm_trap();
}
}
}
t_97 = r_158;
t_99 = (t_99).wrapping_add(1u64);
}
x_159 = t_97;
{ let __nm_s = x_159;
match &*__nm_s.v {
__nm_Tstrata_types_Result_29bd0a64::C0(__f0) => {
v_160 = __f0.clone();
t_161 = a0.f_1.clone();
{ let __nm_s = t_161;
match &*__nm_s.v {
__nm_Tstd_Option_dd6e64c0::C0 => {
t_162 = a0.f_0.clone();
t_163 = k_strata_kernel_model_ProductId_new_fad5771e(t_162);
{ let __nm_s = t_163;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5f6c40d2::C0(__f0) => {
v_164 = __f0.clone();
t_165 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C49(v_164)) };
r_177 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C0(t_165)) };
}
__nm_Tstrata_types_Result_5f6c40d2::C1(__f0) => {
v_166 = __f0.clone();
t_167 = v_166.f_0.clone();
t_168 = k_strata_kernel_debug_str_366768f8(t_167);
t_169 = __nm_cat(&*(Arc::<str>::from("TypeConstraintViolation { type_id: ")), &*(t_168));
t_170 = __nm_cat(&*(t_169), &*(Arc::<str>::from(", constraint: ")));
t_171 = v_166.f_1.clone();
t_172 = k_strata_kernel_debug_str_366768f8(t_171);
t_173 = __nm_cat(&*(t_170), &*(t_172));
t_174 = __nm_cat(&*(t_173), &*(Arc::<str>::from(" }")));
t_175 = __nm_cat(&*(Arc::<str>::from("the product id: ")), &*(t_174));
t_176 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C3(t_175)) };
r_177 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C1(t_176)) };
}
_ => {
__nm_trap();
}
}
}
r_185 = r_177;
}
__nm_Tstd_Option_dd6e64c0::C1(__f0) => {
v_178 = __f0.clone();
t_179 = k_strata_substrate_product_InstalledRecord_b5b3db08(v_178);
{ let __nm_s = t_179;
match &*__nm_s.v {
__nm_Tstrata_types_Result_d7f4570e::C0(__f0) => {
v_180 = __f0.clone();
t_181 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C48(v_180)) };
r_184 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C0(t_181)) };
}
__nm_Tstrata_types_Result_d7f4570e::C1(__f0) => {
v_182 = __f0.clone();
t_183 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C3(v_182)) };
r_184 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C1(t_183)) };
}
_ => {
__nm_trap();
}
}
}
r_185 = r_184;
}
_ => {
__nm_trap();
}
}
}
x_186 = r_185;
{ let __nm_s = x_186;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0cd21f3c::C0(__f0) => {
v_187 = __f0.clone();
t_188 = v_160.f_1.clone();
x_189 = __nm_bofu((((t_188.len() as u64)) as u128));
t_190 = Big::S(0i64);
t_191 = __nm_beq(x_189.clone(), t_190);
if (t_191) != 0 {
t_192 = v_160.f_1.clone();
r_212 = Tstrata_types_Result_fa8d2163 { v: Arc::new(__nm_Tstrata_types_Result_fa8d2163::C0(t_192)) };
} else {
t_193 = v_160.f_1.clone();
t_194 = Big::S(1i64);
t_195 = __nm_bsub(x_189.clone(), t_194);
t_196 = __nm_bofu((((t_193.len() as u64)) as u128));
if (((__nm_blt(t_195.clone(), Big::S(0i64))) | (__nm_ble(t_196, t_195.clone())))) != 0 {
__nm_fail("strata.substrate.staged.abandon_plan", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_197 = t_193[__nm_ix(((__nm_btos(t_195)) as u64))].clone();
x_198 = __nm_bofu((((x_197.len() as u64)) as u128));
t_199 = Big::S(0i64);
t_200 = Big::S(1i64);
t_201 = __nm_bsub(x_198, t_200);
t_202 = __nm_bofu((((x_197.len() as u64)) as u128));
if (((__nm_blt(t_199.clone(), Big::S(0i64))) | (((__nm_blt(t_201.clone(), Big::S(0i64))) | (((__nm_blt(t_202.clone(), t_199.clone())) | (__nm_blt(__nm_bsub(t_202.clone(), t_199.clone()), t_201.clone())))))))) != 0 {
__nm_fail("strata.substrate.staged.abandon_plan", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_203 = __nm_arr_slice("strata.substrate.staged.abandon_plan", x_197, ((__nm_btos(t_199)) as u64), ((__nm_btos(t_201)) as u64));
x_204 = { let mut __t = x_203; let __v = v_187; __nm_push("strata.substrate.staged.abandon_plan", &mut __t, __v); __t };
t_205 = v_160.f_1.clone();
t_206 = Big::S(0i64);
t_207 = Big::S(1i64);
t_208 = __nm_bsub(x_189, t_207);
t_209 = __nm_bofu((((t_205.len() as u64)) as u128));
if (((__nm_blt(t_206.clone(), Big::S(0i64))) | (((__nm_blt(t_208.clone(), Big::S(0i64))) | (((__nm_blt(t_209.clone(), t_206.clone())) | (__nm_blt(__nm_bsub(t_209.clone(), t_206.clone()), t_208.clone())))))))) != 0 {
__nm_fail("strata.substrate.staged.abandon_plan", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_210 = __nm_arr_slice("strata.substrate.staged.abandon_plan", t_205, ((__nm_btos(t_206)) as u64), ((__nm_btos(t_208)) as u64));
x_211 = { let mut __t = t_210; let __v = x_204; __nm_push("strata.substrate.staged.abandon_plan", &mut __t, __v); __t };
r_212 = Tstrata_types_Result_fa8d2163 { v: Arc::new(__nm_Tstrata_types_Result_fa8d2163::C0(x_211)) };
}
r_214 = r_212;
}
__nm_Tstrata_types_Result_0cd21f3c::C1(__f0) => {
v_213 = __f0.clone();
r_214 = Tstrata_types_Result_fa8d2163 { v: Arc::new(__nm_Tstrata_types_Result_fa8d2163::C1(v_213)) };
}
_ => {
__nm_trap();
}
}
}
r_216 = r_214;
}
__nm_Tstrata_types_Result_29bd0a64::C1(__f0) => {
v_215 = __f0.clone();
r_216 = Tstrata_types_Result_fa8d2163 { v: Arc::new(__nm_Tstrata_types_Result_fa8d2163::C1(v_215)) };
}
_ => {
__nm_trap();
}
}
}
r_218 = r_216;
}
__nm_Tstrata_types_Result_67718ba6::C1(__f0) => {
v_217 = __f0.clone();
r_218 = Tstrata_types_Result_fa8d2163 { v: Arc::new(__nm_Tstrata_types_Result_fa8d2163::C1(v_217)) };
}
_ => {
__nm_trap();
}
}
}
r_230 = r_218;
}
__nm_Tstrata_types_Result_6609bc17::C1(__f0) => {
v_219 = __f0.clone();
t_220 = v_219.f_0.clone();
t_221 = k_strata_kernel_debug_str_366768f8(t_220);
t_222 = __nm_cat(&*(Arc::<str>::from("TypeConstraintViolation { type_id: ")), &*(t_221));
t_223 = __nm_cat(&*(t_222), &*(Arc::<str>::from(", constraint: ")));
t_224 = v_219.f_1.clone();
t_225 = k_strata_kernel_debug_str_366768f8(t_224);
t_226 = __nm_cat(&*(t_223), &*(t_225));
t_227 = __nm_cat(&*(t_226), &*(Arc::<str>::from(" }")));
t_228 = __nm_cat(&*(Arc::<str>::from("the staging role name: ")), &*(t_227));
t_229 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C3(t_228)) };
r_230 = Tstrata_types_Result_fa8d2163 { v: Arc::new(__nm_Tstrata_types_Result_fa8d2163::C1(t_229)) };
}
_ => {
__nm_trap();
}
}
}
r_231 = r_230;
}
return r_231;
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_u_l_108(mut a0: Tstd_Tuple2_2c085439) -> Arc<str> {
return a0.f_0.clone();
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_u_l_115(mut cp_123: Arc<Vec<Arc<str>>>, mut a0: Tstrata_substrate_product_OwnedEntity) -> u8 {
let mut t_122: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_124: u8 = 0u8;
t_122 = { let __c0 = a0; (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_substrate_staged_abandon_plan_88d8b879_u_l_116(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_124 = k_std_array_any_2cbde623_u(t_122, cp_123);
return ((t_124) ^ (1u8));
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_u_l_116(mut cp_117: Tstrata_substrate_product_OwnedEntity, mut a0: Arc<str>) -> u8 {
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut t_120: Arc<str> = Arc::<str>::from("");
let mut t_121: Arc<str> = Arc::<str>::from("");
t_118 = cp_117.f_0.clone();
t_119 = __nm_cat(&*(t_118), &*(Arc::<str>::from(":")));
t_120 = cp_117.f_1.clone();
t_121 = __nm_cat(&*(t_119), &*(t_120));
return __nm_seq(&*(a0), &*(t_121));
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_u_l_142(mut a0: Tstd_Tuple2_2c085439) -> Tstrata_types_SchemaChange {
return a0.f_1.clone();
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_u_l_38(mut a0: Tstrata_substrate_product_OwnedEntity) -> Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_substrate_product_OwnedEntity| -> Tstd_Ordering { k_strata_substrate_staged_abandon_plan_88d8b879_u_l_39(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering>) };
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_u_l_39(mut cp_40: Tstrata_substrate_product_OwnedEntity, mut a0: Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering {
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: u8 = 0u8;
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: u8 = 0u8;
t_41 = cp_40.f_0.clone();
t_42 = k_strata_substrate_staged_removal_rank_9bd9ab7a(t_41);
t_43 = a0.f_0.clone();
t_44 = k_strata_substrate_staged_removal_rank_9bd9ab7a(t_43);
return k_std_cmp_u8_a8bc51a4_u(t_42, t_44);
}

pub fn k_strata_substrate_staged_expire_6104e5b1(mut a0: Tstrata_substrate_staged_StagedJob) -> Arc<dyn Fn(i64) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: i64| -> u8 { k_strata_substrate_staged_expire_6104e5b1_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(i64) -> u8>) };
}

pub fn k_strata_substrate_staged_expire_6104e5b1_l_0(mut cp_1: Tstrata_substrate_staged_StagedJob, mut a0: i64) -> u8 {
let mut t_2: Tstrata_substrate_staged_Approval = Tstrata_substrate_staged_Approval::__nm_zero();
let mut t_3: Tstrata_substrate_staged_JobState = Tstrata_substrate_staged_JobState::__nm_zero();
let mut v_4: i64 = 0i64;
let mut v_5: Arc<str> = Arc::<str>::from("");
let mut r_6: u8 = 0u8;
let mut t_7: i64 = 0i64;
let mut t_8: u8 = 0u8;
t_2 = cp_1.f_5.clone();
t_3 = cp_1.f_6.clone();
{ let __nm_s = t_3;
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
t_7 = t_2.f_2.clone();
t_8 = (((a0) > (t_7)) as u8);
return ((r_6) & (t_8));
}

pub fn k_strata_substrate_staged_expire_6104e5b1_u(mut a0: Tstrata_substrate_staged_StagedJob, mut a1: i64) -> u8 {
let mut t_0: Tstrata_substrate_staged_Approval = Tstrata_substrate_staged_Approval::__nm_zero();
let mut t_1: Tstrata_substrate_staged_JobState = Tstrata_substrate_staged_JobState::__nm_zero();
let mut v_2: i64 = 0i64;
let mut v_3: Arc<str> = Arc::<str>::from("");
let mut r_4: u8 = 0u8;
let mut t_5: i64 = 0i64;
let mut t_6: u8 = 0u8;
t_0 = a0.f_5.clone();
t_1 = a0.f_6.clone();
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstrata_substrate_staged_JobState::C0 => {
r_4 = 0u8;
}
__nm_Tstrata_substrate_staged_JobState::C1(__f0) => {
v_2 = __f0.clone();
r_4 = 1u8;
}
__nm_Tstrata_substrate_staged_JobState::C2 => {
r_4 = 0u8;
}
__nm_Tstrata_substrate_staged_JobState::C3(__f0) => {
v_3 = __f0.clone();
r_4 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_5 = t_0.f_2.clone();
t_6 = (((a1) > (t_5)) as u8);
return ((r_4) & (t_6));
}

pub fn k_strata_substrate_staged_mark_abandoned_2d1bbd56(mut a0: Tstrata_substrate_staged_StagedJob) -> Arc<dyn Fn(Tstrata_substrate_staged_AbandonBy) -> Tstd_Tuple2_8731ca93> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_substrate_staged_AbandonBy| -> Tstd_Tuple2_8731ca93 { k_strata_substrate_staged_mark_abandoned_2d1bbd56_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_substrate_staged_AbandonBy) -> Tstd_Tuple2_8731ca93>) };
}

pub fn k_strata_substrate_staged_mark_abandoned_2d1bbd56_l_0(mut cp_5: Tstrata_substrate_staged_StagedJob, mut a0: Tstrata_substrate_staged_AbandonBy) -> Tstd_Tuple2_8731ca93 {
let mut v_1: Tstrata_substrate_staged_Authority = Tstrata_substrate_staged_Authority::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
let mut x_4: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_substrate_staged_Notice = Tstrata_substrate_staged_Notice::__nm_zero();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstd_Option_dd6e64c0 = Tstd_Option_dd6e64c0::__nm_zero();
let mut t_10: Tstrata_substrate_stages_StagePlan = Tstrata_substrate_stages_StagePlan::__nm_zero();
let mut t_11: u8 = 0u8;
let mut t_12: Big = Big::default();
let mut t_13: Tstrata_substrate_staged_Approval = Tstrata_substrate_staged_Approval::__nm_zero();
let mut t_14: Tstrata_substrate_staged_JobState = Tstrata_substrate_staged_JobState::__nm_zero();
let mut t_15: Tstrata_substrate_staged_StagedJob = Tstrata_substrate_staged_StagedJob::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_substrate_staged_AbandonBy::C0(__f0) => {
v_1 = __f0.clone();
t_2 = v_1.f_0.clone();
r_3 = __nm_cat(&*(Arc::<str>::from("abandoned by ")), &*(t_2));
}
__nm_Tstrata_substrate_staged_AbandonBy::C1 => {
r_3 = Arc::<str>::from("abandoned for a security upgrade under the pre-authorisation");
}
__nm_Tstrata_substrate_staged_AbandonBy::C2 => {
r_3 = Arc::<str>::from("abandoned automatically after the approval period");
}
_ => {
__nm_trap();
}
}
}
x_4 = r_3;
t_6 = cp_5.f_0.clone();
t_7 = Tstrata_substrate_staged_Notice { f_0: t_6, f_1: x_4.clone() };
t_8 = cp_5.f_0.clone();
t_9 = cp_5.f_1.clone();
t_10 = cp_5.f_2.clone();
t_11 = cp_5.f_3.clone();
t_12 = cp_5.f_4.clone();
t_13 = cp_5.f_5.clone();
t_14 = Tstrata_substrate_staged_JobState { v: Arc::new(__nm_Tstrata_substrate_staged_JobState::C3(x_4)) };
t_15 = Tstrata_substrate_staged_StagedJob { f_0: t_8, f_1: t_9, f_2: t_10, f_3: t_11, f_4: t_12, f_5: t_13, f_6: t_14 };
return Tstd_Tuple2_8731ca93 { f_0: t_7, f_1: t_15 };
}

pub fn k_strata_substrate_staged_mark_abandoned_2d1bbd56_u(mut a0: Tstrata_substrate_staged_StagedJob, mut a1: Tstrata_substrate_staged_AbandonBy) -> Tstd_Tuple2_8731ca93 {
let mut v_0: Tstrata_substrate_staged_Authority = Tstrata_substrate_staged_Authority::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut r_2: Arc<str> = Arc::<str>::from("");
let mut x_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Tstrata_substrate_staged_Notice = Tstrata_substrate_staged_Notice::__nm_zero();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstd_Option_dd6e64c0 = Tstd_Option_dd6e64c0::__nm_zero();
let mut t_8: Tstrata_substrate_stages_StagePlan = Tstrata_substrate_stages_StagePlan::__nm_zero();
let mut t_9: u8 = 0u8;
let mut t_10: Big = Big::default();
let mut t_11: Tstrata_substrate_staged_Approval = Tstrata_substrate_staged_Approval::__nm_zero();
let mut t_12: Tstrata_substrate_staged_JobState = Tstrata_substrate_staged_JobState::__nm_zero();
let mut t_13: Tstrata_substrate_staged_StagedJob = Tstrata_substrate_staged_StagedJob::__nm_zero();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_substrate_staged_AbandonBy::C0(__f0) => {
v_0 = __f0.clone();
t_1 = v_0.f_0.clone();
r_2 = __nm_cat(&*(Arc::<str>::from("abandoned by ")), &*(t_1));
}
__nm_Tstrata_substrate_staged_AbandonBy::C1 => {
r_2 = Arc::<str>::from("abandoned for a security upgrade under the pre-authorisation");
}
__nm_Tstrata_substrate_staged_AbandonBy::C2 => {
r_2 = Arc::<str>::from("abandoned automatically after the approval period");
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
t_4 = a0.f_0.clone();
t_5 = Tstrata_substrate_staged_Notice { f_0: t_4, f_1: x_3.clone() };
t_6 = a0.f_0.clone();
t_7 = a0.f_1.clone();
t_8 = a0.f_2.clone();
t_9 = a0.f_3.clone();
t_10 = a0.f_4.clone();
t_11 = a0.f_5.clone();
t_12 = Tstrata_substrate_staged_JobState { v: Arc::new(__nm_Tstrata_substrate_staged_JobState::C3(x_3)) };
t_13 = Tstrata_substrate_staged_StagedJob { f_0: t_6, f_1: t_7, f_2: t_8, f_3: t_9, f_4: t_10, f_5: t_11, f_6: t_12 };
return Tstd_Tuple2_8731ca93 { f_0: t_5, f_1: t_13 };
}

pub fn k_strata_substrate_staged_pre_authorised_a_ddcab20b(mut a0: Tstrata_substrate_staged_StagedJob) -> Arc<dyn Fn(Tstrata_substrate_staged_StagingPolicy) -> Arc<dyn Fn(u8) -> u8>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_substrate_staged_StagingPolicy| -> Arc<dyn Fn(u8) -> u8> { k_strata_substrate_staged_pre_authorised_a_ddcab20b_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_substrate_staged_StagingPolicy) -> Arc<dyn Fn(u8) -> u8>>) };
}

pub fn k_strata_substrate_staged_pre_authorised_a_ddcab20b_l_0(mut cp_10: Tstrata_substrate_staged_StagedJob, mut a0: Tstrata_substrate_staged_StagingPolicy) -> Arc<dyn Fn(u8) -> u8> {
return { let __c0 = a0; let __c1 = cp_10; (Arc::new(move |_a0: u8| -> u8 { k_strata_substrate_staged_pre_authorised_a_ddcab20b_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(u8) -> u8>) };
}

pub fn k_strata_substrate_staged_pre_authorised_a_ddcab20b_l_1(mut cp_2: Tstrata_substrate_staged_StagingPolicy, mut cp_3: Tstrata_substrate_staged_StagedJob, mut a0: u8) -> u8 {
let mut t_4: u8 = 0u8;
let mut t_5: Tstrata_substrate_staged_JobState = Tstrata_substrate_staged_JobState::__nm_zero();
let mut v_6: i64 = 0i64;
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut r_8: u8 = 0u8;
let mut t_9: u8 = 0u8;
t_4 = cp_2.f_2.clone();
t_5 = cp_3.f_6.clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstrata_substrate_staged_JobState::C0 => {
r_8 = 0u8;
}
__nm_Tstrata_substrate_staged_JobState::C1(__f0) => {
v_6 = __f0.clone();
r_8 = 1u8;
}
__nm_Tstrata_substrate_staged_JobState::C2 => {
r_8 = 0u8;
}
__nm_Tstrata_substrate_staged_JobState::C3(__f0) => {
v_7 = __f0.clone();
r_8 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_9 = ((a0) & (r_8));
return ((t_4) & (t_9));
}

pub fn k_strata_substrate_staged_pre_authorised_a_ddcab20b_u(mut a0: Tstrata_substrate_staged_StagedJob, mut a1: Tstrata_substrate_staged_StagingPolicy, mut a2: u8) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_substrate_staged_JobState = Tstrata_substrate_staged_JobState::__nm_zero();
let mut v_2: i64 = 0i64;
let mut v_3: Arc<str> = Arc::<str>::from("");
let mut r_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
t_0 = a1.f_2.clone();
t_1 = a0.f_6.clone();
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstrata_substrate_staged_JobState::C0 => {
r_4 = 0u8;
}
__nm_Tstrata_substrate_staged_JobState::C1(__f0) => {
v_2 = __f0.clone();
r_4 = 1u8;
}
__nm_Tstrata_substrate_staged_JobState::C2 => {
r_4 = 0u8;
}
__nm_Tstrata_substrate_staged_JobState::C3(__f0) => {
v_3 = __f0.clone();
r_4 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_5 = ((a2) & (r_4));
return ((t_0) & (t_5));
}

pub fn k_strata_substrate_staged_refuse_while_sta_10fa760a(mut a0: Tstd_Option_a4ec3792) -> Tstrata_types_Result_3a53b8bc {
let mut v_0: Tstrata_substrate_staged_StagedJob = Tstrata_substrate_staged_StagedJob::__nm_zero();
let mut t_1: Tstrata_substrate_staged_JobState = Tstrata_substrate_staged_JobState::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut v_6: i64 = 0i64;
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut v_11: Arc<str> = Arc::<str>::from("");
let mut r_12: Tstrata_types_Result_3a53b8bc = Tstrata_types_Result_3a53b8bc::__nm_zero();
let mut r_13: Tstrata_types_Result_3a53b8bc = Tstrata_types_Result_3a53b8bc::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_a4ec3792::C0 => {
r_13 = Tstrata_types_Result_3a53b8bc { v: Arc::new(__nm_Tstrata_types_Result_3a53b8bc::C0(0u8)) };
}
__nm_Tstd_Option_a4ec3792::C1(__f0) => {
v_0 = __f0.clone();
t_1 = v_0.f_6.clone();
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstrata_substrate_staged_JobState::C0 => {
t_2 = v_0.f_0.clone();
t_3 = __nm_cat(&*(Arc::<str>::from("the product ")), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(" is being upgraded in stages; the owner may abandon the upgrade")));
t_5 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C1(t_4)) };
r_12 = Tstrata_types_Result_3a53b8bc { v: Arc::new(__nm_Tstrata_types_Result_3a53b8bc::C1(t_5)) };
}
__nm_Tstrata_substrate_staged_JobState::C1(__f0) => {
v_6 = __f0.clone();
t_7 = v_0.f_0.clone();
t_8 = __nm_cat(&*(Arc::<str>::from("the product ")), &*(t_7));
t_9 = __nm_cat(&*(t_8), &*(Arc::<str>::from(" is being upgraded in stages; the owner may abandon the upgrade")));
t_10 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C1(t_9)) };
r_12 = Tstrata_types_Result_3a53b8bc { v: Arc::new(__nm_Tstrata_types_Result_3a53b8bc::C1(t_10)) };
}
__nm_Tstrata_substrate_staged_JobState::C2 => {
r_12 = Tstrata_types_Result_3a53b8bc { v: Arc::new(__nm_Tstrata_types_Result_3a53b8bc::C0(0u8)) };
}
__nm_Tstrata_substrate_staged_JobState::C3(__f0) => {
v_11 = __f0.clone();
r_12 = Tstrata_types_Result_3a53b8bc { v: Arc::new(__nm_Tstrata_types_Result_3a53b8bc::C0(0u8)) };
}
_ => {
__nm_trap();
}
}
}
r_13 = r_12;
}
_ => {
__nm_trap();
}
}
}
return r_13;
}

pub fn k_strata_substrate_staged_removal_of_436a5267(mut a0: Tstrata_substrate_product_OwnedEntity) -> Tstrata_types_Result_0cd21f3c {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: u8 = 0u8;
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_types_Result_865db7f6 = Tstrata_types_Result_865db7f6::__nm_zero();
let mut v_4: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_5: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut v_6: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_19: Tstrata_types_Result_0cd21f3c = Tstrata_types_Result_0cd21f3c::__nm_zero();
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: u8 = 0u8;
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Tstrata_types_Result_1c3ddf09 = Tstrata_types_Result_1c3ddf09::__nm_zero();
let mut v_24: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_25: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut v_26: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_39: Tstrata_types_Result_0cd21f3c = Tstrata_types_Result_0cd21f3c::__nm_zero();
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: u8 = 0u8;
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Tstrata_types_Result_b9edf8d0 = Tstrata_types_Result_b9edf8d0::__nm_zero();
let mut v_44: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_45: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut v_46: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_59: Tstrata_types_Result_0cd21f3c = Tstrata_types_Result_0cd21f3c::__nm_zero();
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: u8 = 0u8;
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Tstrata_types_Result_0b321b9f = Tstrata_types_Result_0b321b9f::__nm_zero();
let mut v_64: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_65: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut v_66: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_79: Tstrata_types_Result_0cd21f3c = Tstrata_types_Result_0cd21f3c::__nm_zero();
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: u8 = 0u8;
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_84: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: u8 = 0u8;
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut t_88: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_89: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_90: Arc<str> = Arc::<str>::from("");
let mut t_91: u8 = 0u8;
let mut t_92: Arc<str> = Arc::<str>::from("");
let mut t_93: Tstrata_types_Result_7a93bc8b = Tstrata_types_Result_7a93bc8b::__nm_zero();
let mut v_94: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_95: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut v_96: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: Arc<str> = Arc::<str>::from("");
let mut t_104: Arc<str> = Arc::<str>::from("");
let mut t_105: Arc<str> = Arc::<str>::from("");
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_109: Tstrata_types_Result_0cd21f3c = Tstrata_types_Result_0cd21f3c::__nm_zero();
let mut t_110: Arc<str> = Arc::<str>::from("");
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut t_112: Arc<str> = Arc::<str>::from("");
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut t_116: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut r_117: Tstrata_types_Result_0cd21f3c = Tstrata_types_Result_0cd21f3c::__nm_zero();
let mut r_118: Tstrata_types_Result_0cd21f3c = Tstrata_types_Result_0cd21f3c::__nm_zero();
let mut r_119: Tstrata_types_Result_0cd21f3c = Tstrata_types_Result_0cd21f3c::__nm_zero();
let mut r_120: Tstrata_types_Result_0cd21f3c = Tstrata_types_Result_0cd21f3c::__nm_zero();
let mut r_121: Tstrata_types_Result_0cd21f3c = Tstrata_types_Result_0cd21f3c::__nm_zero();
let mut r_122: Tstrata_types_Result_0cd21f3c = Tstrata_types_Result_0cd21f3c::__nm_zero();
let mut r_123: Tstrata_types_Result_0cd21f3c = Tstrata_types_Result_0cd21f3c::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = __nm_seq(&*(t_0), &*(Arc::<str>::from("operation")));
if (t_1) != 0 {
t_2 = a0.f_1.clone();
t_3 = k_strata_kernel_model_TenantOperationId_ne_9495c60e(t_2);
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstrata_types_Result_865db7f6::C0(__f0) => {
v_4 = __f0.clone();
t_5 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C21(v_4)) };
r_19 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C0(t_5)) };
}
__nm_Tstrata_types_Result_865db7f6::C1(__f0) => {
v_6 = __f0.clone();
t_7 = a0.f_1.clone();
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(": ")));
t_9 = v_6.f_0.clone();
t_10 = k_strata_kernel_debug_str_366768f8(t_9);
t_11 = __nm_cat(&*(Arc::<str>::from("TypeConstraintViolation { type_id: ")), &*(t_10));
t_12 = __nm_cat(&*(t_11), &*(Arc::<str>::from(", constraint: ")));
t_13 = v_6.f_1.clone();
t_14 = k_strata_kernel_debug_str_366768f8(t_13);
t_15 = __nm_cat(&*(t_12), &*(t_14));
t_16 = __nm_cat(&*(t_15), &*(Arc::<str>::from(" }")));
t_17 = __nm_cat(&*(t_8), &*(t_16));
t_18 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C3(t_17)) };
r_19 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C1(t_18)) };
}
_ => {
__nm_trap();
}
}
}
r_123 = r_19;
} else {
t_20 = a0.f_0.clone();
t_21 = __nm_seq(&*(t_20), &*(Arc::<str>::from("query")));
if (t_21) != 0 {
t_22 = a0.f_1.clone();
t_23 = k_strata_kernel_model_QueryId_new_c545d61a(t_22);
{ let __nm_s = t_23;
match &*__nm_s.v {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
v_24 = __f0.clone();
t_25 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C13(v_24)) };
r_39 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C0(t_25)) };
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
v_26 = __f0.clone();
t_27 = a0.f_1.clone();
t_28 = __nm_cat(&*(t_27), &*(Arc::<str>::from(": ")));
t_29 = v_26.f_0.clone();
t_30 = k_strata_kernel_debug_str_366768f8(t_29);
t_31 = __nm_cat(&*(Arc::<str>::from("TypeConstraintViolation { type_id: ")), &*(t_30));
t_32 = __nm_cat(&*(t_31), &*(Arc::<str>::from(", constraint: ")));
t_33 = v_26.f_1.clone();
t_34 = k_strata_kernel_debug_str_366768f8(t_33);
t_35 = __nm_cat(&*(t_32), &*(t_34));
t_36 = __nm_cat(&*(t_35), &*(Arc::<str>::from(" }")));
t_37 = __nm_cat(&*(t_28), &*(t_36));
t_38 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C3(t_37)) };
r_39 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C1(t_38)) };
}
_ => {
__nm_trap();
}
}
}
r_122 = r_39;
} else {
t_40 = a0.f_0.clone();
t_41 = __nm_seq(&*(t_40), &*(Arc::<str>::from("view")));
if (t_41) != 0 {
t_42 = a0.f_1.clone();
t_43 = k_strata_kernel_model_ViewId_new_6587dc4d(t_42);
{ let __nm_s = t_43;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b9edf8d0::C0(__f0) => {
v_44 = __f0.clone();
t_45 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C15(v_44)) };
r_59 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C0(t_45)) };
}
__nm_Tstrata_types_Result_b9edf8d0::C1(__f0) => {
v_46 = __f0.clone();
t_47 = a0.f_1.clone();
t_48 = __nm_cat(&*(t_47), &*(Arc::<str>::from(": ")));
t_49 = v_46.f_0.clone();
t_50 = k_strata_kernel_debug_str_366768f8(t_49);
t_51 = __nm_cat(&*(Arc::<str>::from("TypeConstraintViolation { type_id: ")), &*(t_50));
t_52 = __nm_cat(&*(t_51), &*(Arc::<str>::from(", constraint: ")));
t_53 = v_46.f_1.clone();
t_54 = k_strata_kernel_debug_str_366768f8(t_53);
t_55 = __nm_cat(&*(t_52), &*(t_54));
t_56 = __nm_cat(&*(t_55), &*(Arc::<str>::from(" }")));
t_57 = __nm_cat(&*(t_48), &*(t_56));
t_58 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C3(t_57)) };
r_59 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C1(t_58)) };
}
_ => {
__nm_trap();
}
}
}
r_121 = r_59;
} else {
t_60 = a0.f_0.clone();
t_61 = __nm_seq(&*(t_60), &*(Arc::<str>::from("workflow")));
if (t_61) != 0 {
t_62 = a0.f_1.clone();
t_63 = k_strata_kernel_model_WorkflowId_new_3c628c64(t_62);
{ let __nm_s = t_63;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0b321b9f::C0(__f0) => {
v_64 = __f0.clone();
t_65 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C11(v_64)) };
r_79 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C0(t_65)) };
}
__nm_Tstrata_types_Result_0b321b9f::C1(__f0) => {
v_66 = __f0.clone();
t_67 = a0.f_1.clone();
t_68 = __nm_cat(&*(t_67), &*(Arc::<str>::from(": ")));
t_69 = v_66.f_0.clone();
t_70 = k_strata_kernel_debug_str_366768f8(t_69);
t_71 = __nm_cat(&*(Arc::<str>::from("TypeConstraintViolation { type_id: ")), &*(t_70));
t_72 = __nm_cat(&*(t_71), &*(Arc::<str>::from(", constraint: ")));
t_73 = v_66.f_1.clone();
t_74 = k_strata_kernel_debug_str_366768f8(t_73);
t_75 = __nm_cat(&*(t_72), &*(t_74));
t_76 = __nm_cat(&*(t_75), &*(Arc::<str>::from(" }")));
t_77 = __nm_cat(&*(t_68), &*(t_76));
t_78 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C3(t_77)) };
r_79 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C1(t_78)) };
}
_ => {
__nm_trap();
}
}
}
r_120 = r_79;
} else {
t_80 = a0.f_0.clone();
t_81 = __nm_seq(&*(t_80), &*(Arc::<str>::from("mail-template")));
if (t_81) != 0 {
t_82 = a0.f_1.clone();
t_83 = Tstrata_types_TemplateId { f_0: t_82 };
t_84 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C43(t_83)) };
r_119 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C0(t_84)) };
} else {
t_85 = a0.f_0.clone();
t_86 = __nm_seq(&*(t_85), &*(Arc::<str>::from("notice-template")));
if (t_86) != 0 {
t_87 = a0.f_1.clone();
t_88 = Tstrata_types_TemplateId { f_0: t_87 };
t_89 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C45(t_88)) };
r_118 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C0(t_89)) };
} else {
t_90 = a0.f_0.clone();
t_91 = __nm_seq(&*(t_90), &*(Arc::<str>::from("object")));
if (t_91) != 0 {
t_92 = a0.f_1.clone();
t_93 = k_strata_kernel_model_ObjectTypeId_new_a0bd6147(t_92);
{ let __nm_s = t_93;
match &*__nm_s.v {
__nm_Tstrata_types_Result_7a93bc8b::C0(__f0) => {
v_94 = __f0.clone();
t_95 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C40(v_94, 1u8)) };
r_109 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C0(t_95)) };
}
__nm_Tstrata_types_Result_7a93bc8b::C1(__f0) => {
v_96 = __f0.clone();
t_97 = a0.f_1.clone();
t_98 = __nm_cat(&*(t_97), &*(Arc::<str>::from(": ")));
t_99 = v_96.f_0.clone();
t_100 = k_strata_kernel_debug_str_366768f8(t_99);
t_101 = __nm_cat(&*(Arc::<str>::from("TypeConstraintViolation { type_id: ")), &*(t_100));
t_102 = __nm_cat(&*(t_101), &*(Arc::<str>::from(", constraint: ")));
t_103 = v_96.f_1.clone();
t_104 = k_strata_kernel_debug_str_366768f8(t_103);
t_105 = __nm_cat(&*(t_102), &*(t_104));
t_106 = __nm_cat(&*(t_105), &*(Arc::<str>::from(" }")));
t_107 = __nm_cat(&*(t_98), &*(t_106));
t_108 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C3(t_107)) };
r_109 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C1(t_108)) };
}
_ => {
__nm_trap();
}
}
}
r_117 = r_109;
} else {
t_110 = a0.f_1.clone();
t_111 = __nm_cat(&*(t_110), &*(Arc::<str>::from(": ")));
t_112 = a0.f_0.clone();
t_113 = __nm_cat(&*(Arc::<str>::from("a ")), &*(t_112));
t_114 = __nm_cat(&*(t_113), &*(Arc::<str>::from(" is not a staged entity")));
t_115 = __nm_cat(&*(t_111), &*(t_114));
t_116 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C3(t_115)) };
r_117 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C1(t_116)) };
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
r_123 = r_122;
}
return r_123;
}

pub fn k_strata_substrate_staged_removal_rank_9bd9ab7a(mut a0: Arc<str>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: u8 = 0u8;
let mut t_7: u8 = 0u8;
let mut r_8: u8 = 0u8;
let mut r_9: u8 = 0u8;
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
let mut r_13: u8 = 0u8;
t_0 = __nm_seq(&*(a0.clone()), &*(Arc::<str>::from("operation")));
if (t_0) != 0 {
r_13 = 0u8;
} else {
t_1 = __nm_seq(&*(a0.clone()), &*(Arc::<str>::from("view")));
if (t_1) != 0 {
r_12 = 1u8;
} else {
t_2 = __nm_seq(&*(a0.clone()), &*(Arc::<str>::from("query")));
if (t_2) != 0 {
r_11 = 2u8;
} else {
t_3 = __nm_seq(&*(a0.clone()), &*(Arc::<str>::from("workflow")));
if (t_3) != 0 {
r_10 = 3u8;
} else {
t_4 = __nm_seq(&*(a0.clone()), &*(Arc::<str>::from("mail-template")));
t_5 = __nm_seq(&*(a0.clone()), &*(Arc::<str>::from("notice-template")));
t_6 = ((t_4) | (t_5));
if (t_6) != 0 {
r_9 = 4u8;
} else {
t_7 = __nm_seq(&*(a0), &*(Arc::<str>::from("object")));
if (t_7) != 0 {
r_8 = 5u8;
} else {
r_8 = 6u8;
}
r_9 = r_8;
}
r_10 = r_9;
}
r_11 = r_10;
}
r_12 = r_11;
}
r_13 = r_12;
}
return r_13;
}

pub fn k_strata_substrate_staged_resume_7f00ea61(mut a0: Tstrata_substrate_staged_StagedJob) -> Arc<dyn Fn(Tstrata_substrate_staged_Authority) -> Arc<dyn Fn(Tstrata_substrate_staged_Approval) -> Arc<dyn Fn(i64) -> Tstd_Tuple2_8ad48585>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_substrate_staged_Authority| -> Arc<dyn Fn(Tstrata_substrate_staged_Approval) -> Arc<dyn Fn(i64) -> Tstd_Tuple2_8ad48585>> { k_strata_substrate_staged_resume_7f00ea61_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_substrate_staged_Authority) -> Arc<dyn Fn(Tstrata_substrate_staged_Approval) -> Arc<dyn Fn(i64) -> Tstd_Tuple2_8ad48585>>>) };
}

pub fn k_strata_substrate_staged_resume_7f00ea61_l_0(mut cp_44: Tstrata_substrate_staged_StagedJob, mut a0: Tstrata_substrate_staged_Authority) -> Arc<dyn Fn(Tstrata_substrate_staged_Approval) -> Arc<dyn Fn(i64) -> Tstd_Tuple2_8ad48585>> {
return { let __c0 = a0; let __c1 = cp_44; (Arc::new(move |_a0: Tstrata_substrate_staged_Approval| -> Arc<dyn Fn(i64) -> Tstd_Tuple2_8ad48585> { k_strata_substrate_staged_resume_7f00ea61_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_substrate_staged_Approval) -> Arc<dyn Fn(i64) -> Tstd_Tuple2_8ad48585>>) };
}

pub fn k_strata_substrate_staged_resume_7f00ea61_l_1(mut cp_42: Tstrata_substrate_staged_Authority, mut cp_43: Tstrata_substrate_staged_StagedJob, mut a0: Tstrata_substrate_staged_Approval) -> Arc<dyn Fn(i64) -> Tstd_Tuple2_8ad48585> {
return { let __c0 = cp_42; let __c1 = cp_43; let __c2 = a0; (Arc::new(move |_a0: i64| -> Tstd_Tuple2_8ad48585 { k_strata_substrate_staged_resume_7f00ea61_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(i64) -> Tstd_Tuple2_8ad48585>) };
}

pub fn k_strata_substrate_staged_resume_7f00ea61_l_2(mut cp_3: Tstrata_substrate_staged_Authority, mut cp_4: Tstrata_substrate_staged_StagedJob, mut cp_5: Tstrata_substrate_staged_Approval, mut a0: i64) -> Tstd_Tuple2_8ad48585 {
let mut t_6: u8 = 0u8;
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: u8 = 0u8;
let mut t_10: u8 = 0u8;
let mut t_11: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut t_12: Tstrata_types_Result_3a53b8bc = Tstrata_types_Result_3a53b8bc::__nm_zero();
let mut t_13: Tstrata_substrate_staged_JobState = Tstrata_substrate_staged_JobState::__nm_zero();
let mut v_14: i64 = 0i64;
let mut v_15: Arc<str> = Arc::<str>::from("");
let mut r_16: u8 = 0u8;
let mut t_17: u8 = 0u8;
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut t_22: Tstrata_types_Result_3a53b8bc = Tstrata_types_Result_3a53b8bc::__nm_zero();
let mut t_23: i64 = 0i64;
let mut t_24: u8 = 0u8;
let mut t_25: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut t_26: Tstrata_types_Result_3a53b8bc = Tstrata_types_Result_3a53b8bc::__nm_zero();
let mut t_27: Tstrata_types_Result_3a53b8bc = Tstrata_types_Result_3a53b8bc::__nm_zero();
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Tstd_Option_dd6e64c0 = Tstd_Option_dd6e64c0::__nm_zero();
let mut t_30: Tstrata_substrate_stages_StagePlan = Tstrata_substrate_stages_StagePlan::__nm_zero();
let mut t_31: u8 = 0u8;
let mut t_32: Big = Big::default();
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Big = Big::default();
let mut t_35: i64 = 0i64;
let mut t_36: Tstrata_substrate_staged_Approval = Tstrata_substrate_staged_Approval::__nm_zero();
let mut t_37: Tstrata_substrate_staged_JobState = Tstrata_substrate_staged_JobState::__nm_zero();
let mut t_38: Tstrata_substrate_staged_StagedJob = Tstrata_substrate_staged_StagedJob::__nm_zero();
let mut r_39: Tstd_Tuple2_8ad48585 = Tstd_Tuple2_8ad48585::__nm_zero();
let mut r_40: Tstd_Tuple2_8ad48585 = Tstd_Tuple2_8ad48585::__nm_zero();
let mut r_41: Tstd_Tuple2_8ad48585 = Tstd_Tuple2_8ad48585::__nm_zero();
t_6 = cp_3.f_1.clone();
t_7 = ((t_6) ^ (1u8));
t_8 = cp_3.f_2.clone();
t_9 = ((t_8) ^ (1u8));
t_10 = ((t_7) | (t_9));
if (t_10) != 0 {
t_11 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C2(Arc::<str>::from("resuming a staged upgrade needs an owner with step-up"))) };
t_12 = Tstrata_types_Result_3a53b8bc { v: Arc::new(__nm_Tstrata_types_Result_3a53b8bc::C1(t_11)) };
r_41 = Tstd_Tuple2_8ad48585 { f_0: t_12, f_1: cp_4 };
} else {
t_13 = cp_4.f_6.clone();
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstrata_substrate_staged_JobState::C0 => {
r_16 = 0u8;
}
__nm_Tstrata_substrate_staged_JobState::C1(__f0) => {
v_14 = __f0.clone();
r_16 = 1u8;
}
__nm_Tstrata_substrate_staged_JobState::C2 => {
r_16 = 0u8;
}
__nm_Tstrata_substrate_staged_JobState::C3(__f0) => {
v_15 = __f0.clone();
r_16 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_17 = ((r_16) ^ (1u8));
if (t_17) != 0 {
t_18 = cp_4.f_0.clone();
t_19 = __nm_cat(&*(Arc::<str>::from("the job of ")), &*(t_18));
t_20 = __nm_cat(&*(t_19), &*(Arc::<str>::from(" is not stopped")));
t_21 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C4(t_20)) };
t_22 = Tstrata_types_Result_3a53b8bc { v: Arc::new(__nm_Tstrata_types_Result_3a53b8bc::C1(t_21)) };
r_40 = Tstd_Tuple2_8ad48585 { f_0: t_22, f_1: cp_4 };
} else {
t_23 = cp_5.f_2.clone();
t_24 = (((t_23) <= (a0)) as u8);
if (t_24) != 0 {
t_25 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C2(Arc::<str>::from("the approval has already run out"))) };
t_26 = Tstrata_types_Result_3a53b8bc { v: Arc::new(__nm_Tstrata_types_Result_3a53b8bc::C1(t_25)) };
r_39 = Tstd_Tuple2_8ad48585 { f_0: t_26, f_1: cp_4 };
} else {
t_27 = Tstrata_types_Result_3a53b8bc { v: Arc::new(__nm_Tstrata_types_Result_3a53b8bc::C0(0u8)) };
t_28 = cp_4.f_0.clone();
t_29 = cp_4.f_1.clone();
t_30 = cp_4.f_2.clone();
t_31 = cp_4.f_3.clone();
t_32 = cp_4.f_4.clone();
t_33 = cp_3.f_0.clone();
t_34 = cp_5.f_1.clone();
t_35 = cp_5.f_2.clone();
t_36 = Tstrata_substrate_staged_Approval { f_0: t_33, f_1: t_34, f_2: t_35 };
t_37 = Tstrata_substrate_staged_JobState { v: Arc::new(__nm_Tstrata_substrate_staged_JobState::C0) };
t_38 = Tstrata_substrate_staged_StagedJob { f_0: t_28, f_1: t_29, f_2: t_30, f_3: t_31, f_4: t_32, f_5: t_36, f_6: t_37 };
r_39 = Tstd_Tuple2_8ad48585 { f_0: t_27, f_1: t_38 };
}
r_40 = r_39;
}
r_41 = r_40;
}
return r_41;
}

pub fn k_strata_substrate_staged_resume_7f00ea61_u(mut a0: Tstrata_substrate_staged_StagedJob, mut a1: Tstrata_substrate_staged_Authority, mut a2: Tstrata_substrate_staged_Approval, mut a3: i64) -> Tstd_Tuple2_8ad48585 {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut t_5: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut t_6: Tstrata_types_Result_3a53b8bc = Tstrata_types_Result_3a53b8bc::__nm_zero();
let mut t_7: Tstrata_substrate_staged_JobState = Tstrata_substrate_staged_JobState::__nm_zero();
let mut v_8: i64 = 0i64;
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut r_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut t_16: Tstrata_types_Result_3a53b8bc = Tstrata_types_Result_3a53b8bc::__nm_zero();
let mut t_17: i64 = 0i64;
let mut t_18: u8 = 0u8;
let mut t_19: Tstrata_substrate_staged_StagedError = Tstrata_substrate_staged_StagedError::__nm_zero();
let mut t_20: Tstrata_types_Result_3a53b8bc = Tstrata_types_Result_3a53b8bc::__nm_zero();
let mut t_21: Tstrata_types_Result_3a53b8bc = Tstrata_types_Result_3a53b8bc::__nm_zero();
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Tstd_Option_dd6e64c0 = Tstd_Option_dd6e64c0::__nm_zero();
let mut t_24: Tstrata_substrate_stages_StagePlan = Tstrata_substrate_stages_StagePlan::__nm_zero();
let mut t_25: u8 = 0u8;
let mut t_26: Big = Big::default();
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Big = Big::default();
let mut t_29: i64 = 0i64;
let mut t_30: Tstrata_substrate_staged_Approval = Tstrata_substrate_staged_Approval::__nm_zero();
let mut t_31: Tstrata_substrate_staged_JobState = Tstrata_substrate_staged_JobState::__nm_zero();
let mut t_32: Tstrata_substrate_staged_StagedJob = Tstrata_substrate_staged_StagedJob::__nm_zero();
let mut r_33: Tstd_Tuple2_8ad48585 = Tstd_Tuple2_8ad48585::__nm_zero();
let mut r_34: Tstd_Tuple2_8ad48585 = Tstd_Tuple2_8ad48585::__nm_zero();
let mut r_35: Tstd_Tuple2_8ad48585 = Tstd_Tuple2_8ad48585::__nm_zero();
t_0 = a1.f_1.clone();
t_1 = ((t_0) ^ (1u8));
t_2 = a1.f_2.clone();
t_3 = ((t_2) ^ (1u8));
t_4 = ((t_1) | (t_3));
if (t_4) != 0 {
t_5 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C2(Arc::<str>::from("resuming a staged upgrade needs an owner with step-up"))) };
t_6 = Tstrata_types_Result_3a53b8bc { v: Arc::new(__nm_Tstrata_types_Result_3a53b8bc::C1(t_5)) };
r_35 = Tstd_Tuple2_8ad48585 { f_0: t_6, f_1: a0 };
} else {
t_7 = a0.f_6.clone();
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstrata_substrate_staged_JobState::C0 => {
r_10 = 0u8;
}
__nm_Tstrata_substrate_staged_JobState::C1(__f0) => {
v_8 = __f0.clone();
r_10 = 1u8;
}
__nm_Tstrata_substrate_staged_JobState::C2 => {
r_10 = 0u8;
}
__nm_Tstrata_substrate_staged_JobState::C3(__f0) => {
v_9 = __f0.clone();
r_10 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_11 = ((r_10) ^ (1u8));
if (t_11) != 0 {
t_12 = a0.f_0.clone();
t_13 = __nm_cat(&*(Arc::<str>::from("the job of ")), &*(t_12));
t_14 = __nm_cat(&*(t_13), &*(Arc::<str>::from(" is not stopped")));
t_15 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C4(t_14)) };
t_16 = Tstrata_types_Result_3a53b8bc { v: Arc::new(__nm_Tstrata_types_Result_3a53b8bc::C1(t_15)) };
r_34 = Tstd_Tuple2_8ad48585 { f_0: t_16, f_1: a0 };
} else {
t_17 = a2.f_2.clone();
t_18 = (((t_17) <= (a3)) as u8);
if (t_18) != 0 {
t_19 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C2(Arc::<str>::from("the approval has already run out"))) };
t_20 = Tstrata_types_Result_3a53b8bc { v: Arc::new(__nm_Tstrata_types_Result_3a53b8bc::C1(t_19)) };
r_33 = Tstd_Tuple2_8ad48585 { f_0: t_20, f_1: a0 };
} else {
t_21 = Tstrata_types_Result_3a53b8bc { v: Arc::new(__nm_Tstrata_types_Result_3a53b8bc::C0(0u8)) };
t_22 = a0.f_0.clone();
t_23 = a0.f_1.clone();
t_24 = a0.f_2.clone();
t_25 = a0.f_3.clone();
t_26 = a0.f_4.clone();
t_27 = a1.f_0.clone();
t_28 = a2.f_1.clone();
t_29 = a2.f_2.clone();
t_30 = Tstrata_substrate_staged_Approval { f_0: t_27, f_1: t_28, f_2: t_29 };
t_31 = Tstrata_substrate_staged_JobState { v: Arc::new(__nm_Tstrata_substrate_staged_JobState::C0) };
t_32 = Tstrata_substrate_staged_StagedJob { f_0: t_22, f_1: t_23, f_2: t_24, f_3: t_25, f_4: t_26, f_5: t_30, f_6: t_31 };
r_33 = Tstd_Tuple2_8ad48585 { f_0: t_21, f_1: t_32 };
}
r_34 = r_33;
}
r_35 = r_34;
}
return r_35;
}

