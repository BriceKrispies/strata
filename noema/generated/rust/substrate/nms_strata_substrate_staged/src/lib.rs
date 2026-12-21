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
use nms_strata_kernel_json_de::*;
use nms_strata_kernel_json_de_types_1::*;
use nms_strata_kernel_json_de_types_2::*;
use nms_strata_kernel_json_de_types_3::*;
use nms_strata_kernel_json_decodes::*;
use nms_strata_kernel_json_str::*;
use nms_strata_kernel_json_types::*;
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
use nms_strata_substrate_bundle::*;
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
pub fn __nm_zero() -> Self { __nm_cbb0afbf75af479e5() }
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
pub fn __nm_zero() -> Self { __nm_c0af4dd701c6e4102() }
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

fn k_strata_substrate_staged_abandon_plan_88d8b879_k628c81e4__nm_init() -> Arc<Vec<Arc<Vec<Tstrata_types_SchemaChange>>>> {
return Arc::new(Vec::<Arc<Vec<Tstrata_types_SchemaChange>>>::new());
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_k628c81e4() -> Arc<Vec<Arc<Vec<Tstrata_types_SchemaChange>>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_staged_abandon_plan_88d8b879_k628c81e4, k_strata_substrate_staged_abandon_plan_88d8b879_k628c81e4__nm_init)) }

fn k_strata_substrate_staged_abandon_plan_88d8b879_k7ac840ce__nm_init() -> Tstrata_types_Result_67718ba6 {
let mut t_0: Arc<Vec<Tstd_Tuple2_2c085439>>;
t_0 = Arc::new(Vec::<Tstd_Tuple2_2c085439>::new());
return Tstrata_types_Result_67718ba6 { v: Arc::new(__nm_Tstrata_types_Result_67718ba6::C0(t_0)) };
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_k7ac840ce() -> Tstrata_types_Result_67718ba6 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_staged_abandon_plan_88d8b879_k7ac840ce, k_strata_substrate_staged_abandon_plan_88d8b879_k7ac840ce__nm_init)) }

fn k_strata_substrate_staged_abandon_plan_88d8b879_ka279f0c9__nm_init() -> Arc<Vec<Tstrata_substrate_product_OwnedEntity>> {
return Arc::new(Vec::<Tstrata_substrate_product_OwnedEntity>::new());
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_ka279f0c9() -> Arc<Vec<Tstrata_substrate_product_OwnedEntity>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_staged_abandon_plan_88d8b879_ka279f0c9, k_strata_substrate_staged_abandon_plan_88d8b879_ka279f0c9__nm_init)) }

fn k_strata_substrate_staged_abandon_plan_88d8b879_kc8c4a577__nm_init() -> Tstrata_types_Result_fa8d2163 {
let mut t_0: Tstrata_substrate_staged_StagedError;
t_0 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C2(__nm_tc7be4f57e20518bf())) };
return Tstrata_types_Result_fa8d2163 { v: Arc::new(__nm_Tstrata_types_Result_fa8d2163::C1(t_0)) };
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_kc8c4a577() -> Tstrata_types_Result_fa8d2163 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_staged_abandon_plan_88d8b879_kc8c4a577, k_strata_substrate_staged_abandon_plan_88d8b879_kc8c4a577__nm_init)) }

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_l_0(mut cp_5: Tstrata_substrate_staged_StagedJob, mut a0: Tstrata_substrate_staged_AbandonBy) -> Tstrata_types_Result_fa8d2163 {
let mut r_4: u8;
let mut r_201: Tstrata_types_Result_fa8d2163;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_substrate_staged_AbandonBy::C0(__f0) => {
let mut v_1: Tstrata_substrate_staged_Authority;
let mut t_2: u8;
let mut t_3: u8;
v_1 = __f0;
t_2 = ((v_1.f_1) ^ (1u8));
t_3 = ((v_1.f_2) ^ (1u8));
r_4 = ((t_2) | (t_3));
}
_ => {
r_4 = 0u8;
}
}
}
if (r_4) != 0 {
r_201 = k_strata_substrate_staged_abandon_plan_88d8b879_kc8c4a577();
} else {
r_201 = k_strata_substrate_staged_abandon_plan_88d8b879_l_0_o0(cp_5);
}
return r_201;
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_l_0_o0(mut cp_5: Tstrata_substrate_staged_StagedJob) -> Tstrata_types_Result_fa8d2163 {
let mut x_6: Arc<Vec<Tstrata_substrate_stages_Stage>>;
let mut x_7: Big;
let mut t_8: Big;
let mut t_9: u8;
let mut r_14: Arc<String>;
let mut x_15: Arc<String>;
let mut t_16: Big;
let mut t_17: Big;
let mut x_18: Big;
let mut t_19: Arc<String>;
let mut t_20: Tstrata_types_Result_6609bc17;
let mut r_200: Tstrata_types_Result_fa8d2163;
let mut r_201: Tstrata_types_Result_fa8d2163;
x_6 = cp_5.f_2.f_0.clone();
x_7 = __nm_bofu((((x_6.len() as u64)) as u128));
t_8 = Big::S(0i64);
t_9 = __nm_beq(x_7.clone(), t_8);
if (t_9) != 0 {
r_14 = __nm_t3776096e9733584b();
} else {
let mut t_10: Big;
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: Tstrata_substrate_stages_Stage;
t_10 = Big::S(1i64);
t_11 = __nm_bsub(x_7.clone(), t_10);
t_12 = __nm_bofu((((x_6.len() as u64)) as u128));
if (((__nm_blt(t_11.clone(), Big::S(0i64))) | (__nm_ble(t_12, t_11.clone())))) != 0 {
__nm_fail("strata.substrate.staged.abandon_plan", &*{"array: out of bounds"});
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
let mut v_21: Tstrata_types_RoleId;
v_21 = __f0;
r_200 = k_strata_substrate_staged_abandon_plan_88d8b879_l_0_o1(cp_5, x_7, x_6, v_21, x_18, x_15);
}
__nm_Tstrata_types_Result_6609bc17::C1(__f0) => {
let mut v_191: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_192: Arc<String>;
let mut t_193: Arc<String>;
let mut t_194: Arc<String>;
let mut t_195: Arc<String>;
let mut t_196: Arc<String>;
let mut t_197: Arc<String>;
let mut t_198: Arc<String>;
let mut t_199: Tstrata_substrate_staged_StagedError;
v_191 = __f0;
t_192 = k_strata_kernel_debug_str_366768f8(v_191.f_0);
t_193 = __nm_cat(__nm_t371a8dc542e856b1(), &*{t_192});
t_194 = __nm_cat(t_193, &*{", constraint: "});
t_195 = k_strata_kernel_debug_str_366768f8(v_191.f_1);
t_196 = __nm_cat(t_194, &*{t_195});
t_197 = __nm_cat(t_196, &*{" }"});
t_198 = __nm_cat(__nm_t3f8e2626972f3221(), &*{t_197});
t_199 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C3(t_198)) };
r_200 = Tstrata_types_Result_fa8d2163 { v: Arc::new(__nm_Tstrata_types_Result_fa8d2163::C1(t_199)) };
}
_ => {
__nm_trap();
}
}
}
r_201 = r_200;
return r_201;
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_l_0_o1(mut cp_5: Tstrata_substrate_staged_StagedJob, mut x_7: Big, mut x_6: Arc<Vec<Tstrata_substrate_stages_Stage>>, mut v_21: Tstrata_types_RoleId, mut x_18: Big, mut x_15: Arc<String>) -> Tstrata_types_Result_fa8d2163 {
let mut x_22: Big;
let mut t_23: Big;
let mut t_24: Big;
let mut t_25: Arc<Vec<Tstrata_substrate_stages_Stage>>;
let mut t_26: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>;
let mut t_27: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>;
let mut t_29: u64;
let mut t_30: u64;
let mut x_32: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>;
let mut t_38: Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering>>;
let mut x_39: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>;
let mut t_40: Tstrata_types_Result_67718ba6;
let mut t_41: Tstrata_types_Result_67718ba6;
let mut t_43: u64;
let mut t_44: u64;
let mut x_57: Tstrata_types_Result_67718ba6;
let mut r_190: Tstrata_types_Result_fa8d2163;
let mut r_200: Tstrata_types_Result_fa8d2163;
x_22 = k_std_int_min_dc475d91_u(cp_5.f_4.clone(), x_7);
t_23 = Big::S(0i64);
t_24 = __nm_bofu((((x_6.len() as u64)) as u128));
if (((__nm_blt(t_23.clone(), Big::S(0i64))) | (((__nm_blt(x_22.clone(), Big::S(0i64))) | (((__nm_blt(t_24.clone(), t_23.clone())) | (__nm_blt(__nm_bsub(t_24.clone(), t_23.clone()), x_22.clone())))))))) != 0 {
__nm_fail("strata.substrate.staged.abandon_plan", &*{"array: out of bounds"});
} else {
}
t_25 = __nm_arr_slice("strata.substrate.staged.abandon_plan", x_6, ((__nm_btos(t_23)) as u64), ((__nm_btos(x_22)) as u64));
t_26 = k_strata_substrate_staged_abandon_plan_88d8b879_ka279f0c9();
t_27 = t_26;
t_29 = 0u64;
t_30 = (t_25.len() as u64);
'l_L_31: loop {
__nm_tick("strata.substrate.staged.abandon_plan");
let mut t_28: Tstrata_substrate_stages_Stage;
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
let mut t_42: Tstrata_substrate_product_OwnedEntity;
let mut r_56: Tstrata_types_Result_67718ba6;
if ((((t_43) >= (t_44)) as u8)) != 0 {
break 'l_L_45;
} else {
}
t_42 = x_39[__nm_ix(t_43)].clone();
{ let __nm_s = t_41.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_67718ba6::C0(__f0) => {
let mut v_46: Arc<Vec<Tstd_Tuple2_2c085439>>;
let mut t_47: Tstrata_types_Result_0cd21f3c;
let mut r_54: Tstrata_types_Result_67718ba6;
v_46 = __f0.clone();
t_47 = k_strata_substrate_staged_removal_of_436a5267(t_42.clone());
{ let __nm_s = t_47;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0cd21f3c::C0(__f0) => {
let mut v_48: Tstrata_types_SchemaChange;
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Tstd_Tuple2_2c085439;
let mut t_52: Arc<Vec<Tstd_Tuple2_2c085439>>;
v_48 = __f0;
t_49 = __nm_cat(t_42.f_0, &*{":"});
t_50 = __nm_cat(t_49, &*{t_42.f_1});
t_51 = Tstd_Tuple2_2c085439 { f_0: t_50, f_1: v_48 };
t_52 = { let mut __t = v_46; let __v = t_51; __nm_push("strata.substrate.staged.abandon_plan", &mut __t, __v); __t };
r_54 = Tstrata_types_Result_67718ba6 { v: Arc::new(__nm_Tstrata_types_Result_67718ba6::C0(t_52)) };
}
__nm_Tstrata_types_Result_0cd21f3c::C1(__f0) => {
let mut v_53: Tstrata_substrate_staged_StagedError;
v_53 = __f0;
r_54 = Tstrata_types_Result_67718ba6 { v: Arc::new(__nm_Tstrata_types_Result_67718ba6::C1(v_53)) };
}
_ => {
__nm_trap();
}
}
}
r_56 = r_54;
}
__nm_Tstrata_types_Result_67718ba6::C1(__f0) => {
r_56 = t_41;
}
_ => {
__nm_trap();
}
}
}
t_41 = r_56;
t_43 = (t_43).wrapping_add(1u64);
}
x_57 = t_41;
{ let __nm_s = x_57;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_67718ba6::C0(__f0) => {
let mut v_58: Arc<Vec<Tstd_Tuple2_2c085439>>;
v_58 = __f0;
r_190 = k_strata_substrate_staged_abandon_plan_88d8b879_l_0_o2(cp_5, v_21, v_58, x_39, x_18, x_15);
}
__nm_Tstrata_types_Result_67718ba6::C1(__f0) => {
let mut v_189: Tstrata_substrate_staged_StagedError;
v_189 = __f0;
r_190 = Tstrata_types_Result_fa8d2163 { v: Arc::new(__nm_Tstrata_types_Result_fa8d2163::C1(v_189)) };
}
_ => {
__nm_trap();
}
}
}
r_200 = r_190;
return r_200;
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_l_0_o2(mut cp_5: Tstrata_substrate_staged_StagedJob, mut v_21: Tstrata_types_RoleId, mut v_58: Arc<Vec<Tstd_Tuple2_2c085439>>, mut x_39: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>, mut x_18: Big, mut x_15: Arc<String>) -> Tstrata_types_Result_fa8d2163 {
let mut t_59: Big;
let mut x_60: u8;
let mut r_64: Arc<Vec<Tstd_Tuple2_2c085439>>;
let mut x_65: Arc<Vec<Tstd_Tuple2_2c085439>>;
let mut r_67: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>;
let mut x_68: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>;
let mut x_69: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>;
let mut r_71: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>;
let mut x_72: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>;
let mut x_73: Big;
let mut t_74: Big;
let mut t_75: Big;
let mut t_76: Big;
let mut x_77: Big;
let mut t_78: Big;
let mut t_79: Arc<Vec<Big>>;
let mut t_80: Arc<Vec<Arc<Vec<Tstrata_types_SchemaChange>>>>;
let mut t_81: Tstd_Tuple2_e4779fb4;
let mut t_82: Tstrata_types_Result_29bd0a64;
let mut t_83: Tstrata_types_Result_29bd0a64;
let mut t_85: u64;
let mut t_86: u64;
let mut x_139: Tstrata_types_Result_29bd0a64;
let mut r_188: Tstrata_types_Result_fa8d2163;
let mut r_190: Tstrata_types_Result_fa8d2163;
t_59 = Big::S(0i64);
x_60 = __nm_blt(t_59, cp_5.f_4.clone());
if (x_60) != 0 {
let mut t_61: Arc<String>;
let mut t_62: Tstrata_types_SchemaChange;
let mut t_63: Tstd_Tuple2_2c085439;
t_61 = __nm_cat(__nm_t2ca1a004ef2d78f8(), &*{v_21.f_0.clone()});
t_62 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C41(v_21.clone())) };
t_63 = Tstd_Tuple2_2c085439 { f_0: t_61, f_1: t_62 };
r_64 = { let mut __t = v_58; let __v = t_63; __nm_push("strata.substrate.staged.abandon_plan", &mut __t, __v); __t };
} else {
r_64 = v_58;
}
x_65 = r_64;
{ let __nm_s = cp_5.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_dd6e64c0::C0 => {
r_67 = k_strata_substrate_staged_abandon_plan_88d8b879_ka279f0c9();
}
__nm_Tstd_Option_dd6e64c0::C1(__f0) => {
let mut v_66: Tstrata_substrate_product_InstalledRecord;
v_66 = __f0.clone();
r_67 = v_66.f_3;
}
_ => {
__nm_trap();
}
}
}
x_68 = r_67;
x_69 = k_std_array_concat_e9ba1a9f_u(x_68, x_39);
if (x_60) != 0 {
let mut t_70: Tstrata_substrate_product_OwnedEntity;
t_70 = Tstrata_substrate_product_OwnedEntity { f_0: __nm_t2553fbc59d76041a(), f_1: v_21.f_0 };
r_71 = { let mut __t = x_69; let __v = t_70; __nm_push("strata.substrate.staged.abandon_plan", &mut __t, __v); __t };
} else {
r_71 = x_69;
}
x_72 = r_71;
x_73 = __nm_bofu((((x_65.len() as u64)) as u128));
t_74 = Big::S(1i64);
t_75 = __nm_bsub(x_18.clone(), t_74);
t_76 = __nm_badd(x_73.clone(), t_75);
if (__nm_beq(x_18.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.substrate.staged.abandon_plan", &*{"division by zero"});
} else {
}
x_77 = __nm_bediv(t_76, x_18.clone());
t_78 = Big::S(0i64);
t_79 = k_std_array_range_b5e8a0dd_u(t_78, x_77);
t_80 = k_strata_substrate_staged_abandon_plan_88d8b879_k628c81e4();
t_81 = Tstd_Tuple2_e4779fb4 { f_0: x_72, f_1: t_80 };
t_82 = Tstrata_types_Result_29bd0a64 { v: Arc::new(__nm_Tstrata_types_Result_29bd0a64::C0(t_81)) };
t_83 = t_82;
t_85 = 0u64;
t_86 = (t_79.len() as u64);
'l_L_87: loop {
__nm_tick("strata.substrate.staged.abandon_plan");
let mut t_84: Big;
let mut r_138: Tstrata_types_Result_29bd0a64;
if ((((t_85) >= (t_86)) as u8)) != 0 {
break 'l_L_87;
} else {
}
t_84 = t_79[__nm_ix(t_85)].clone();
{ let __nm_s = t_83.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_29bd0a64::C0(__f0) => {
let mut v_88: Tstd_Tuple2_e4779fb4;
v_88 = __f0.clone();
r_138 = k_strata_substrate_staged_abandon_plan_88d8b879_l_0_o3(t_84, x_18.clone(), x_73.clone(), x_65.clone(), v_88, x_15.clone(), cp_5.clone());
}
__nm_Tstrata_types_Result_29bd0a64::C1(__f0) => {
r_138 = t_83;
}
_ => {
__nm_trap();
}
}
}
t_83 = r_138;
t_85 = (t_85).wrapping_add(1u64);
}
x_139 = t_83;
{ let __nm_s = x_139;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_29bd0a64::C0(__f0) => {
let mut v_140: Tstd_Tuple2_e4779fb4;
v_140 = __f0;
r_188 = k_strata_substrate_staged_abandon_plan_88d8b879_l_0_o4(cp_5, v_140);
}
__nm_Tstrata_types_Result_29bd0a64::C1(__f0) => {
let mut v_187: Tstrata_substrate_staged_StagedError;
v_187 = __f0;
r_188 = Tstrata_types_Result_fa8d2163 { v: Arc::new(__nm_Tstrata_types_Result_fa8d2163::C1(v_187)) };
}
_ => {
__nm_trap();
}
}
}
r_190 = r_188;
return r_190;
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_l_0_o3(mut t_84: Big, mut x_18: Big, mut x_73: Big, mut x_65: Arc<Vec<Tstd_Tuple2_2c085439>>, mut v_88: Tstd_Tuple2_e4779fb4, mut x_15: Arc<String>, mut cp_5: Tstrata_substrate_staged_StagedJob) -> Tstrata_types_Result_29bd0a64 {
let mut x_89: Big;
let mut t_90: Big;
let mut x_91: Big;
let mut t_92: Big;
let mut x_93: Arc<Vec<Tstd_Tuple2_2c085439>>;
let mut t_95: Arc<dyn Fn(Tstd_Tuple2_2c085439) -> Arc<String>>;
let mut t_96: Arc<Vec<Arc<String>>>;
let mut t_97: u64;
let mut t_98: u64;
let mut x_100: Arc<Vec<Arc<String>>>;
let mut t_109: Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> u8>;
let mut x_110: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>;
let mut t_111: Arc<String>;
let mut t_112: Big;
let mut t_113: Big;
let mut t_114: Arc<String>;
let mut x_115: Arc<String>;
let mut r_117: Tstd_Option_85a400cc;
let mut x_118: Tstd_Option_85a400cc;
let mut t_119: Tstd_Option_dc91a3d8;
let mut x_120: Tstrata_substrate_product_InstalledRecord;
let mut x_121: Tstrata_types_Result_d7f4570e;
let mut r_136: Tstrata_types_Result_29bd0a64;
let mut r_138: Tstrata_types_Result_29bd0a64;
x_89 = __nm_bmul(t_84.clone(), x_18.clone());
t_90 = __nm_bsub(x_73, x_89.clone());
x_91 = k_std_int_min_dc475d91_u(x_18, t_90);
t_92 = __nm_bofu((((x_65.len() as u64)) as u128));
if (((__nm_blt(x_89.clone(), Big::S(0i64))) | (((__nm_blt(x_91.clone(), Big::S(0i64))) | (((__nm_blt(t_92.clone(), x_89.clone())) | (__nm_blt(__nm_bsub(t_92.clone(), x_89.clone()), x_91.clone())))))))) != 0 {
__nm_fail("strata.substrate.staged.abandon_plan", &*{"array: out of bounds"});
} else {
}
x_93 = __nm_arr_slice("strata.substrate.staged.abandon_plan", x_65, ((__nm_btos(x_89)) as u64), ((__nm_btos(x_91)) as u64));
t_95 = { (Arc::new(move |_a0: Tstd_Tuple2_2c085439| -> Arc<String> { k_strata_substrate_staged_abandon_plan_88d8b879_l_94(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_2c085439) -> Arc<String>>) };
t_96 = Arc::new(Vec::<Arc<String>>::new());
t_97 = 0u64;
t_98 = (x_93.len() as u64);
'l_L_99: loop {
__nm_tick("strata.substrate.staged.abandon_plan");
if ((((t_97) >= (t_98)) as u8)) != 0 {
break 'l_L_99;
} else {
}
{ let __v = (&*(t_95.clone()))(x_93[__nm_ix(t_97)].clone()); __nm_push("strata.substrate.staged.abandon_plan", &mut t_96, __v); }
t_97 = (t_97).wrapping_add(1u64);
}
x_100 = t_96;
t_109 = { let __c0 = x_100; (Arc::new(move |_a0: Tstrata_substrate_product_OwnedEntity| -> u8 { k_strata_substrate_staged_abandon_plan_88d8b879_l_101(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> u8>) };
x_110 = k_std_array_filter_5daa710c_u(t_109, v_88.f_0);
t_111 = __nm_cat(x_15, &*{"-abandon."});
t_112 = Big::S(1i64);
t_113 = __nm_badd(t_84, t_112);
t_114 = __nm_bdec(t_113);
x_115 = __nm_cat(t_111, &*{t_114});
{ let __nm_s = cp_5.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dd6e64c0::C0 => {
r_117 = __nm_c0e5e25a44e392996();
}
__nm_Tstd_Option_dd6e64c0::C1(__f0) => {
let mut v_116: Tstrata_substrate_product_InstalledRecord;
v_116 = __f0;
r_117 = v_116.f_2;
}
_ => {
__nm_trap();
}
}
}
x_118 = r_117;
t_119 = __nm_c80391f55008301ea();
x_120 = Tstrata_substrate_product_InstalledRecord { f_0: cp_5.f_0, f_1: x_115, f_2: x_118, f_3: x_110.clone(), f_4: t_119 };
x_121 = k_strata_substrate_product_InstalledRecord_b5b3db08(x_120);
{ let __nm_s = x_121;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d7f4570e::C0(__f0) => {
let mut v_122: Tstrata_types_InstalledProduct;
let mut t_124: Arc<dyn Fn(Tstd_Tuple2_2c085439) -> Tstrata_types_SchemaChange>;
let mut t_125: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_126: u64;
let mut t_127: u64;
let mut x_129: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_130: Tstrata_types_SchemaChange;
let mut x_131: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_132: Arc<Vec<Arc<Vec<Tstrata_types_SchemaChange>>>>;
let mut t_133: Tstd_Tuple2_e4779fb4;
v_122 = __f0;
t_124 = { (Arc::new(move |_a0: Tstd_Tuple2_2c085439| -> Tstrata_types_SchemaChange { k_strata_substrate_staged_abandon_plan_88d8b879_l_123(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_2c085439) -> Tstrata_types_SchemaChange>) };
t_125 = Arc::new(Vec::<Tstrata_types_SchemaChange>::new());
t_126 = 0u64;
t_127 = (x_93.len() as u64);
'l_L_128: loop {
__nm_tick("strata.substrate.staged.abandon_plan");
if ((((t_126) >= (t_127)) as u8)) != 0 {
break 'l_L_128;
} else {
}
{ let __v = (&*(t_124.clone()))(x_93[__nm_ix(t_126)].clone()); __nm_push("strata.substrate.staged.abandon_plan", &mut t_125, __v); }
t_126 = (t_126).wrapping_add(1u64);
}
x_129 = t_125;
t_130 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C48(v_122)) };
x_131 = { let mut __t = x_129; let __v = t_130; __nm_push("strata.substrate.staged.abandon_plan", &mut __t, __v); __t };
t_132 = { let mut __t = v_88.f_1; let __v = x_131; __nm_push("strata.substrate.staged.abandon_plan", &mut __t, __v); __t };
t_133 = Tstd_Tuple2_e4779fb4 { f_0: x_110, f_1: t_132 };
r_136 = Tstrata_types_Result_29bd0a64 { v: Arc::new(__nm_Tstrata_types_Result_29bd0a64::C0(t_133)) };
}
__nm_Tstrata_types_Result_d7f4570e::C1(__f0) => {
let mut v_134: Arc<String>;
let mut t_135: Tstrata_substrate_staged_StagedError;
v_134 = __f0;
t_135 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C3(v_134)) };
r_136 = Tstrata_types_Result_29bd0a64 { v: Arc::new(__nm_Tstrata_types_Result_29bd0a64::C1(t_135)) };
}
_ => {
__nm_trap();
}
}
}
r_138 = r_136;
return r_138;
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_l_0_o4(mut cp_5: Tstrata_substrate_staged_StagedJob, mut v_140: Tstd_Tuple2_e4779fb4) -> Tstrata_types_Result_fa8d2163 {
let mut r_161: Tstrata_types_Result_0cd21f3c;
let mut x_162: Tstrata_types_Result_0cd21f3c;
let mut r_186: Tstrata_types_Result_fa8d2163;
let mut r_188: Tstrata_types_Result_fa8d2163;
{ let __nm_s = cp_5.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dd6e64c0::C0 => {
let mut t_141: Tstrata_types_Result_5f6c40d2;
let mut r_153: Tstrata_types_Result_0cd21f3c;
t_141 = k_strata_kernel_model_ProductId_new_fad5771e(cp_5.f_0);
{ let __nm_s = t_141;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5f6c40d2::C0(__f0) => {
let mut v_142: Tstrata_types_ProductId;
let mut t_143: Tstrata_types_SchemaChange;
v_142 = __f0;
t_143 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C49(v_142)) };
r_153 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C0(t_143)) };
}
__nm_Tstrata_types_Result_5f6c40d2::C1(__f0) => {
let mut v_144: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_145: Arc<String>;
let mut t_146: Arc<String>;
let mut t_147: Arc<String>;
let mut t_148: Arc<String>;
let mut t_149: Arc<String>;
let mut t_150: Arc<String>;
let mut t_151: Arc<String>;
let mut t_152: Tstrata_substrate_staged_StagedError;
v_144 = __f0;
t_145 = k_strata_kernel_debug_str_366768f8(v_144.f_0);
t_146 = __nm_cat(__nm_t371a8dc542e856b1(), &*{t_145});
t_147 = __nm_cat(t_146, &*{", constraint: "});
t_148 = k_strata_kernel_debug_str_366768f8(v_144.f_1);
t_149 = __nm_cat(t_147, &*{t_148});
t_150 = __nm_cat(t_149, &*{" }"});
t_151 = __nm_cat(__nm_t40ff77023c77f9d1(), &*{t_150});
t_152 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C3(t_151)) };
r_153 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C1(t_152)) };
}
_ => {
__nm_trap();
}
}
}
r_161 = r_153;
}
__nm_Tstd_Option_dd6e64c0::C1(__f0) => {
let mut v_154: Tstrata_substrate_product_InstalledRecord;
let mut t_155: Tstrata_types_Result_d7f4570e;
let mut r_160: Tstrata_types_Result_0cd21f3c;
v_154 = __f0;
t_155 = k_strata_substrate_product_InstalledRecord_b5b3db08(v_154);
{ let __nm_s = t_155;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d7f4570e::C0(__f0) => {
let mut v_156: Tstrata_types_InstalledProduct;
let mut t_157: Tstrata_types_SchemaChange;
v_156 = __f0;
t_157 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C48(v_156)) };
r_160 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C0(t_157)) };
}
__nm_Tstrata_types_Result_d7f4570e::C1(__f0) => {
let mut v_158: Arc<String>;
let mut t_159: Tstrata_substrate_staged_StagedError;
v_158 = __f0;
t_159 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C3(v_158)) };
r_160 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C1(t_159)) };
}
_ => {
__nm_trap();
}
}
}
r_161 = r_160;
}
_ => {
__nm_trap();
}
}
}
x_162 = r_161;
{ let __nm_s = x_162;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0cd21f3c::C0(__f0) => {
let mut v_163: Tstrata_types_SchemaChange;
let mut x_164: Big;
let mut t_165: Big;
let mut t_166: u8;
let mut r_184: Tstrata_types_Result_fa8d2163;
v_163 = __f0;
x_164 = __nm_bofu((((v_140.f_1.len() as u64)) as u128));
t_165 = Big::S(0i64);
t_166 = __nm_beq(x_164.clone(), t_165);
if (t_166) != 0 {
r_184 = Tstrata_types_Result_fa8d2163 { v: Arc::new(__nm_Tstrata_types_Result_fa8d2163::C0(v_140.f_1)) };
} else {
let mut t_167: Big;
let mut t_168: Big;
let mut t_169: Big;
let mut x_170: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut x_171: Big;
let mut t_172: Big;
let mut t_173: Big;
let mut t_174: Big;
let mut t_175: Big;
let mut x_176: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut x_177: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_178: Big;
let mut t_179: Big;
let mut t_180: Big;
let mut t_181: Big;
let mut t_182: Arc<Vec<Arc<Vec<Tstrata_types_SchemaChange>>>>;
let mut x_183: Arc<Vec<Arc<Vec<Tstrata_types_SchemaChange>>>>;
t_167 = Big::S(1i64);
t_168 = __nm_bsub(x_164.clone(), t_167);
t_169 = __nm_bofu((((v_140.f_1.len() as u64)) as u128));
if (((__nm_blt(t_168.clone(), Big::S(0i64))) | (__nm_ble(t_169, t_168.clone())))) != 0 {
__nm_fail("strata.substrate.staged.abandon_plan", &*{"array: out of bounds"});
} else {
}
x_170 = v_140.f_1[__nm_ix(((__nm_btos(t_168)) as u64))].clone();
x_171 = __nm_bofu((((x_170.len() as u64)) as u128));
t_172 = Big::S(0i64);
t_173 = Big::S(1i64);
t_174 = __nm_bsub(x_171, t_173);
t_175 = __nm_bofu((((x_170.len() as u64)) as u128));
if (((__nm_blt(t_172.clone(), Big::S(0i64))) | (((__nm_blt(t_174.clone(), Big::S(0i64))) | (((__nm_blt(t_175.clone(), t_172.clone())) | (__nm_blt(__nm_bsub(t_175.clone(), t_172.clone()), t_174.clone())))))))) != 0 {
__nm_fail("strata.substrate.staged.abandon_plan", &*{"array: out of bounds"});
} else {
}
x_176 = __nm_arr_slice("strata.substrate.staged.abandon_plan", x_170, ((__nm_btos(t_172)) as u64), ((__nm_btos(t_174)) as u64));
x_177 = { let mut __t = x_176; let __v = v_163; __nm_push("strata.substrate.staged.abandon_plan", &mut __t, __v); __t };
t_178 = Big::S(0i64);
t_179 = Big::S(1i64);
t_180 = __nm_bsub(x_164, t_179);
t_181 = __nm_bofu((((v_140.f_1.len() as u64)) as u128));
if (((__nm_blt(t_178.clone(), Big::S(0i64))) | (((__nm_blt(t_180.clone(), Big::S(0i64))) | (((__nm_blt(t_181.clone(), t_178.clone())) | (__nm_blt(__nm_bsub(t_181.clone(), t_178.clone()), t_180.clone())))))))) != 0 {
__nm_fail("strata.substrate.staged.abandon_plan", &*{"array: out of bounds"});
} else {
}
t_182 = __nm_arr_slice("strata.substrate.staged.abandon_plan", v_140.f_1, ((__nm_btos(t_178)) as u64), ((__nm_btos(t_180)) as u64));
x_183 = { let mut __t = t_182; let __v = x_177; __nm_push("strata.substrate.staged.abandon_plan", &mut __t, __v); __t };
r_184 = Tstrata_types_Result_fa8d2163 { v: Arc::new(__nm_Tstrata_types_Result_fa8d2163::C0(x_183)) };
}
r_186 = r_184;
}
__nm_Tstrata_types_Result_0cd21f3c::C1(__f0) => {
let mut v_185: Tstrata_substrate_staged_StagedError;
v_185 = __f0;
r_186 = Tstrata_types_Result_fa8d2163 { v: Arc::new(__nm_Tstrata_types_Result_fa8d2163::C1(v_185)) };
}
_ => {
__nm_trap();
}
}
}
r_188 = r_186;
return r_188;
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_l_101(mut cp_107: Arc<Vec<Arc<String>>>, mut a0: Tstrata_substrate_product_OwnedEntity) -> u8 {
let mut t_106: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_108: u8;
t_106 = { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_substrate_staged_abandon_plan_88d8b879_l_102(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_108 = k_std_array_any_2cbde623_u(t_106, cp_107);
return ((t_108) ^ (1u8));
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_l_102(mut cp_103: Tstrata_substrate_product_OwnedEntity, mut a0: Arc<String>) -> u8 {
let mut t_104: Arc<String>;
let mut t_105: Arc<String>;
t_104 = __nm_cat(cp_103.f_0, &*{":"});
t_105 = __nm_cat(t_104, &*{cp_103.f_1});
return __nm_seq(&*{a0}, &*{t_105});
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_l_123(mut a0: Tstd_Tuple2_2c085439) -> Tstrata_types_SchemaChange {
return a0.f_1;
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_l_33(mut a0: Tstrata_substrate_product_OwnedEntity) -> Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_substrate_product_OwnedEntity| -> Tstd_Ordering { k_strata_substrate_staged_abandon_plan_88d8b879_l_34(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering>) };
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_l_34(mut cp_35: Tstrata_substrate_product_OwnedEntity, mut a0: Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering {
let mut t_36: u8;
let mut t_37: u8;
t_36 = k_strata_substrate_staged_removal_rank_9bd9ab7a(cp_35.f_0);
t_37 = k_strata_substrate_staged_removal_rank_9bd9ab7a(a0.f_0);
return k_std_cmp_u8_a8bc51a4_u(t_36, t_37);
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_l_94(mut a0: Tstd_Tuple2_2c085439) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_u(mut a0: Tstrata_substrate_staged_StagedJob, mut a1: Tstrata_substrate_staged_AbandonBy) -> Tstrata_types_Result_fa8d2163 {
let mut r_3: u8;
let mut r_199: Tstrata_types_Result_fa8d2163;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_substrate_staged_AbandonBy::C0(__f0) => {
let mut v_0: Tstrata_substrate_staged_Authority;
let mut t_1: u8;
let mut t_2: u8;
v_0 = __f0;
t_1 = ((v_0.f_1) ^ (1u8));
t_2 = ((v_0.f_2) ^ (1u8));
r_3 = ((t_1) | (t_2));
}
_ => {
r_3 = 0u8;
}
}
}
if (r_3) != 0 {
r_199 = k_strata_substrate_staged_abandon_plan_88d8b879_u_k7bee0e1e();
} else {
r_199 = k_strata_substrate_staged_abandon_plan_88d8b879_u_o0(a0);
}
return r_199;
}

fn k_strata_substrate_staged_abandon_plan_88d8b879_u_k4051a9a2__nm_init() -> Arc<Vec<Arc<Vec<Tstrata_types_SchemaChange>>>> {
return Arc::new(Vec::<Arc<Vec<Tstrata_types_SchemaChange>>>::new());
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_u_k4051a9a2() -> Arc<Vec<Arc<Vec<Tstrata_types_SchemaChange>>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_staged_abandon_plan_88d8b879_u_k4051a9a2, k_strata_substrate_staged_abandon_plan_88d8b879_u_k4051a9a2__nm_init)) }

fn k_strata_substrate_staged_abandon_plan_88d8b879_u_k663d5f6d__nm_init() -> Tstrata_types_Result_67718ba6 {
let mut t_0: Arc<Vec<Tstd_Tuple2_2c085439>>;
t_0 = Arc::new(Vec::<Tstd_Tuple2_2c085439>::new());
return Tstrata_types_Result_67718ba6 { v: Arc::new(__nm_Tstrata_types_Result_67718ba6::C0(t_0)) };
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_u_k663d5f6d() -> Tstrata_types_Result_67718ba6 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_staged_abandon_plan_88d8b879_u_k663d5f6d, k_strata_substrate_staged_abandon_plan_88d8b879_u_k663d5f6d__nm_init)) }

fn k_strata_substrate_staged_abandon_plan_88d8b879_u_k7bee0e1e__nm_init() -> Tstrata_types_Result_fa8d2163 {
let mut t_0: Tstrata_substrate_staged_StagedError;
t_0 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C2(__nm_tc7be4f57e20518bf())) };
return Tstrata_types_Result_fa8d2163 { v: Arc::new(__nm_Tstrata_types_Result_fa8d2163::C1(t_0)) };
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_u_k7bee0e1e() -> Tstrata_types_Result_fa8d2163 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_staged_abandon_plan_88d8b879_u_k7bee0e1e, k_strata_substrate_staged_abandon_plan_88d8b879_u_k7bee0e1e__nm_init)) }

fn k_strata_substrate_staged_abandon_plan_88d8b879_u_kb8110d0a__nm_init() -> Arc<Vec<Tstrata_substrate_product_OwnedEntity>> {
return Arc::new(Vec::<Tstrata_substrate_product_OwnedEntity>::new());
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_u_kb8110d0a() -> Arc<Vec<Tstrata_substrate_product_OwnedEntity>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_staged_abandon_plan_88d8b879_u_kb8110d0a, k_strata_substrate_staged_abandon_plan_88d8b879_u_kb8110d0a__nm_init)) }

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_u_l_100(mut cp_101: Tstrata_substrate_product_OwnedEntity, mut a0: Arc<String>) -> u8 {
let mut t_102: Arc<String>;
let mut t_103: Arc<String>;
t_102 = __nm_cat(cp_101.f_0, &*{":"});
t_103 = __nm_cat(t_102, &*{cp_101.f_1});
return __nm_seq(&*{a0}, &*{t_103});
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_u_l_121(mut a0: Tstd_Tuple2_2c085439) -> Tstrata_types_SchemaChange {
return a0.f_1;
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_u_l_31(mut a0: Tstrata_substrate_product_OwnedEntity) -> Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_substrate_product_OwnedEntity| -> Tstd_Ordering { k_strata_substrate_staged_abandon_plan_88d8b879_u_l_32(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering>) };
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_u_l_32(mut cp_33: Tstrata_substrate_product_OwnedEntity, mut a0: Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering {
let mut t_34: u8;
let mut t_35: u8;
t_34 = k_strata_substrate_staged_removal_rank_9bd9ab7a(cp_33.f_0);
t_35 = k_strata_substrate_staged_removal_rank_9bd9ab7a(a0.f_0);
return k_std_cmp_u8_a8bc51a4_u(t_34, t_35);
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_u_l_92(mut a0: Tstd_Tuple2_2c085439) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_u_l_99(mut cp_105: Arc<Vec<Arc<String>>>, mut a0: Tstrata_substrate_product_OwnedEntity) -> u8 {
let mut t_104: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_106: u8;
t_104 = { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_substrate_staged_abandon_plan_88d8b879_u_l_100(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_106 = k_std_array_any_2cbde623_u(t_104, cp_105);
return ((t_106) ^ (1u8));
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_u_o0(mut a0: Tstrata_substrate_staged_StagedJob) -> Tstrata_types_Result_fa8d2163 {
let mut x_4: Arc<Vec<Tstrata_substrate_stages_Stage>>;
let mut x_5: Big;
let mut t_6: Big;
let mut t_7: u8;
let mut r_12: Arc<String>;
let mut x_13: Arc<String>;
let mut t_14: Big;
let mut t_15: Big;
let mut x_16: Big;
let mut t_17: Arc<String>;
let mut t_18: Tstrata_types_Result_6609bc17;
let mut r_198: Tstrata_types_Result_fa8d2163;
let mut r_199: Tstrata_types_Result_fa8d2163;
x_4 = a0.f_2.f_0.clone();
x_5 = __nm_bofu((((x_4.len() as u64)) as u128));
t_6 = Big::S(0i64);
t_7 = __nm_beq(x_5.clone(), t_6);
if (t_7) != 0 {
r_12 = __nm_t3776096e9733584b();
} else {
let mut t_8: Big;
let mut t_9: Big;
let mut t_10: Big;
let mut t_11: Tstrata_substrate_stages_Stage;
t_8 = Big::S(1i64);
t_9 = __nm_bsub(x_5.clone(), t_8);
t_10 = __nm_bofu((((x_4.len() as u64)) as u128));
if (((__nm_blt(t_9.clone(), Big::S(0i64))) | (__nm_ble(t_10, t_9.clone())))) != 0 {
__nm_fail("strata.substrate.staged.abandon_plan", &*{"array: out of bounds"});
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
let mut v_19: Tstrata_types_RoleId;
v_19 = __f0;
r_198 = k_strata_substrate_staged_abandon_plan_88d8b879_u_o1(a0, x_5, x_4, v_19, x_16, x_13);
}
__nm_Tstrata_types_Result_6609bc17::C1(__f0) => {
let mut v_189: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_190: Arc<String>;
let mut t_191: Arc<String>;
let mut t_192: Arc<String>;
let mut t_193: Arc<String>;
let mut t_194: Arc<String>;
let mut t_195: Arc<String>;
let mut t_196: Arc<String>;
let mut t_197: Tstrata_substrate_staged_StagedError;
v_189 = __f0;
t_190 = k_strata_kernel_debug_str_366768f8(v_189.f_0);
t_191 = __nm_cat(__nm_t371a8dc542e856b1(), &*{t_190});
t_192 = __nm_cat(t_191, &*{", constraint: "});
t_193 = k_strata_kernel_debug_str_366768f8(v_189.f_1);
t_194 = __nm_cat(t_192, &*{t_193});
t_195 = __nm_cat(t_194, &*{" }"});
t_196 = __nm_cat(__nm_t3f8e2626972f3221(), &*{t_195});
t_197 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C3(t_196)) };
r_198 = Tstrata_types_Result_fa8d2163 { v: Arc::new(__nm_Tstrata_types_Result_fa8d2163::C1(t_197)) };
}
_ => {
__nm_trap();
}
}
}
r_199 = r_198;
return r_199;
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_u_o1(mut a0: Tstrata_substrate_staged_StagedJob, mut x_5: Big, mut x_4: Arc<Vec<Tstrata_substrate_stages_Stage>>, mut v_19: Tstrata_types_RoleId, mut x_16: Big, mut x_13: Arc<String>) -> Tstrata_types_Result_fa8d2163 {
let mut x_20: Big;
let mut t_21: Big;
let mut t_22: Big;
let mut t_23: Arc<Vec<Tstrata_substrate_stages_Stage>>;
let mut t_24: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>;
let mut t_25: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>;
let mut t_27: u64;
let mut t_28: u64;
let mut x_30: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>;
let mut t_36: Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering>>;
let mut x_37: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>;
let mut t_38: Tstrata_types_Result_67718ba6;
let mut t_39: Tstrata_types_Result_67718ba6;
let mut t_41: u64;
let mut t_42: u64;
let mut x_55: Tstrata_types_Result_67718ba6;
let mut r_188: Tstrata_types_Result_fa8d2163;
let mut r_198: Tstrata_types_Result_fa8d2163;
x_20 = k_std_int_min_dc475d91_u(a0.f_4.clone(), x_5);
t_21 = Big::S(0i64);
t_22 = __nm_bofu((((x_4.len() as u64)) as u128));
if (((__nm_blt(t_21.clone(), Big::S(0i64))) | (((__nm_blt(x_20.clone(), Big::S(0i64))) | (((__nm_blt(t_22.clone(), t_21.clone())) | (__nm_blt(__nm_bsub(t_22.clone(), t_21.clone()), x_20.clone())))))))) != 0 {
__nm_fail("strata.substrate.staged.abandon_plan", &*{"array: out of bounds"});
} else {
}
t_23 = __nm_arr_slice("strata.substrate.staged.abandon_plan", x_4, ((__nm_btos(t_21)) as u64), ((__nm_btos(x_20)) as u64));
t_24 = k_strata_substrate_staged_abandon_plan_88d8b879_u_kb8110d0a();
t_25 = t_24;
t_27 = 0u64;
t_28 = (t_23.len() as u64);
'l_L_29: loop {
__nm_tick("strata.substrate.staged.abandon_plan");
let mut t_26: Tstrata_substrate_stages_Stage;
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
let mut t_40: Tstrata_substrate_product_OwnedEntity;
let mut r_54: Tstrata_types_Result_67718ba6;
if ((((t_41) >= (t_42)) as u8)) != 0 {
break 'l_L_43;
} else {
}
t_40 = x_37[__nm_ix(t_41)].clone();
{ let __nm_s = t_39.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_67718ba6::C0(__f0) => {
let mut v_44: Arc<Vec<Tstd_Tuple2_2c085439>>;
let mut t_45: Tstrata_types_Result_0cd21f3c;
let mut r_52: Tstrata_types_Result_67718ba6;
v_44 = __f0.clone();
t_45 = k_strata_substrate_staged_removal_of_436a5267(t_40.clone());
{ let __nm_s = t_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0cd21f3c::C0(__f0) => {
let mut v_46: Tstrata_types_SchemaChange;
let mut t_47: Arc<String>;
let mut t_48: Arc<String>;
let mut t_49: Tstd_Tuple2_2c085439;
let mut t_50: Arc<Vec<Tstd_Tuple2_2c085439>>;
v_46 = __f0;
t_47 = __nm_cat(t_40.f_0, &*{":"});
t_48 = __nm_cat(t_47, &*{t_40.f_1});
t_49 = Tstd_Tuple2_2c085439 { f_0: t_48, f_1: v_46 };
t_50 = { let mut __t = v_44; let __v = t_49; __nm_push("strata.substrate.staged.abandon_plan", &mut __t, __v); __t };
r_52 = Tstrata_types_Result_67718ba6 { v: Arc::new(__nm_Tstrata_types_Result_67718ba6::C0(t_50)) };
}
__nm_Tstrata_types_Result_0cd21f3c::C1(__f0) => {
let mut v_51: Tstrata_substrate_staged_StagedError;
v_51 = __f0;
r_52 = Tstrata_types_Result_67718ba6 { v: Arc::new(__nm_Tstrata_types_Result_67718ba6::C1(v_51)) };
}
_ => {
__nm_trap();
}
}
}
r_54 = r_52;
}
__nm_Tstrata_types_Result_67718ba6::C1(__f0) => {
r_54 = t_39;
}
_ => {
__nm_trap();
}
}
}
t_39 = r_54;
t_41 = (t_41).wrapping_add(1u64);
}
x_55 = t_39;
{ let __nm_s = x_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_67718ba6::C0(__f0) => {
let mut v_56: Arc<Vec<Tstd_Tuple2_2c085439>>;
v_56 = __f0;
r_188 = k_strata_substrate_staged_abandon_plan_88d8b879_u_o2(a0, v_19, v_56, x_37, x_16, x_13);
}
__nm_Tstrata_types_Result_67718ba6::C1(__f0) => {
let mut v_187: Tstrata_substrate_staged_StagedError;
v_187 = __f0;
r_188 = Tstrata_types_Result_fa8d2163 { v: Arc::new(__nm_Tstrata_types_Result_fa8d2163::C1(v_187)) };
}
_ => {
__nm_trap();
}
}
}
r_198 = r_188;
return r_198;
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_u_o2(mut a0: Tstrata_substrate_staged_StagedJob, mut v_19: Tstrata_types_RoleId, mut v_56: Arc<Vec<Tstd_Tuple2_2c085439>>, mut x_37: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>, mut x_16: Big, mut x_13: Arc<String>) -> Tstrata_types_Result_fa8d2163 {
let mut t_57: Big;
let mut x_58: u8;
let mut r_62: Arc<Vec<Tstd_Tuple2_2c085439>>;
let mut x_63: Arc<Vec<Tstd_Tuple2_2c085439>>;
let mut r_65: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>;
let mut x_66: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>;
let mut x_67: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>;
let mut r_69: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>;
let mut x_70: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>;
let mut x_71: Big;
let mut t_72: Big;
let mut t_73: Big;
let mut t_74: Big;
let mut x_75: Big;
let mut t_76: Big;
let mut t_77: Arc<Vec<Big>>;
let mut t_78: Arc<Vec<Arc<Vec<Tstrata_types_SchemaChange>>>>;
let mut t_79: Tstd_Tuple2_e4779fb4;
let mut t_80: Tstrata_types_Result_29bd0a64;
let mut t_81: Tstrata_types_Result_29bd0a64;
let mut t_83: u64;
let mut t_84: u64;
let mut x_137: Tstrata_types_Result_29bd0a64;
let mut r_186: Tstrata_types_Result_fa8d2163;
let mut r_188: Tstrata_types_Result_fa8d2163;
t_57 = Big::S(0i64);
x_58 = __nm_blt(t_57, a0.f_4.clone());
if (x_58) != 0 {
let mut t_59: Arc<String>;
let mut t_60: Tstrata_types_SchemaChange;
let mut t_61: Tstd_Tuple2_2c085439;
t_59 = __nm_cat(__nm_t2ca1a004ef2d78f8(), &*{v_19.f_0.clone()});
t_60 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C41(v_19.clone())) };
t_61 = Tstd_Tuple2_2c085439 { f_0: t_59, f_1: t_60 };
r_62 = { let mut __t = v_56; let __v = t_61; __nm_push("strata.substrate.staged.abandon_plan", &mut __t, __v); __t };
} else {
r_62 = v_56;
}
x_63 = r_62;
{ let __nm_s = a0.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_dd6e64c0::C0 => {
r_65 = k_strata_substrate_staged_abandon_plan_88d8b879_u_kb8110d0a();
}
__nm_Tstd_Option_dd6e64c0::C1(__f0) => {
let mut v_64: Tstrata_substrate_product_InstalledRecord;
v_64 = __f0.clone();
r_65 = v_64.f_3;
}
_ => {
__nm_trap();
}
}
}
x_66 = r_65;
x_67 = k_std_array_concat_e9ba1a9f_u(x_66, x_37);
if (x_58) != 0 {
let mut t_68: Tstrata_substrate_product_OwnedEntity;
t_68 = Tstrata_substrate_product_OwnedEntity { f_0: __nm_t2553fbc59d76041a(), f_1: v_19.f_0 };
r_69 = { let mut __t = x_67; let __v = t_68; __nm_push("strata.substrate.staged.abandon_plan", &mut __t, __v); __t };
} else {
r_69 = x_67;
}
x_70 = r_69;
x_71 = __nm_bofu((((x_63.len() as u64)) as u128));
t_72 = Big::S(1i64);
t_73 = __nm_bsub(x_16.clone(), t_72);
t_74 = __nm_badd(x_71.clone(), t_73);
if (__nm_beq(x_16.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.substrate.staged.abandon_plan", &*{"division by zero"});
} else {
}
x_75 = __nm_bediv(t_74, x_16.clone());
t_76 = Big::S(0i64);
t_77 = k_std_array_range_b5e8a0dd_u(t_76, x_75);
t_78 = k_strata_substrate_staged_abandon_plan_88d8b879_u_k4051a9a2();
t_79 = Tstd_Tuple2_e4779fb4 { f_0: x_70, f_1: t_78 };
t_80 = Tstrata_types_Result_29bd0a64 { v: Arc::new(__nm_Tstrata_types_Result_29bd0a64::C0(t_79)) };
t_81 = t_80;
t_83 = 0u64;
t_84 = (t_77.len() as u64);
'l_L_85: loop {
__nm_tick("strata.substrate.staged.abandon_plan");
let mut t_82: Big;
let mut r_136: Tstrata_types_Result_29bd0a64;
if ((((t_83) >= (t_84)) as u8)) != 0 {
break 'l_L_85;
} else {
}
t_82 = t_77[__nm_ix(t_83)].clone();
{ let __nm_s = t_81.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_29bd0a64::C0(__f0) => {
let mut v_86: Tstd_Tuple2_e4779fb4;
v_86 = __f0.clone();
r_136 = k_strata_substrate_staged_abandon_plan_88d8b879_u_o3(t_82, x_16.clone(), x_71.clone(), x_63.clone(), v_86, x_13.clone(), a0.clone());
}
__nm_Tstrata_types_Result_29bd0a64::C1(__f0) => {
r_136 = t_81;
}
_ => {
__nm_trap();
}
}
}
t_81 = r_136;
t_83 = (t_83).wrapping_add(1u64);
}
x_137 = t_81;
{ let __nm_s = x_137;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_29bd0a64::C0(__f0) => {
let mut v_138: Tstd_Tuple2_e4779fb4;
v_138 = __f0;
r_186 = k_strata_substrate_staged_abandon_plan_88d8b879_u_o4(a0, v_138);
}
__nm_Tstrata_types_Result_29bd0a64::C1(__f0) => {
let mut v_185: Tstrata_substrate_staged_StagedError;
v_185 = __f0;
r_186 = Tstrata_types_Result_fa8d2163 { v: Arc::new(__nm_Tstrata_types_Result_fa8d2163::C1(v_185)) };
}
_ => {
__nm_trap();
}
}
}
r_188 = r_186;
return r_188;
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_u_o3(mut t_82: Big, mut x_16: Big, mut x_71: Big, mut x_63: Arc<Vec<Tstd_Tuple2_2c085439>>, mut v_86: Tstd_Tuple2_e4779fb4, mut x_13: Arc<String>, mut a0: Tstrata_substrate_staged_StagedJob) -> Tstrata_types_Result_29bd0a64 {
let mut x_87: Big;
let mut t_88: Big;
let mut x_89: Big;
let mut t_90: Big;
let mut x_91: Arc<Vec<Tstd_Tuple2_2c085439>>;
let mut t_93: Arc<dyn Fn(Tstd_Tuple2_2c085439) -> Arc<String>>;
let mut t_94: Arc<Vec<Arc<String>>>;
let mut t_95: u64;
let mut t_96: u64;
let mut x_98: Arc<Vec<Arc<String>>>;
let mut t_107: Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> u8>;
let mut x_108: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>;
let mut t_109: Arc<String>;
let mut t_110: Big;
let mut t_111: Big;
let mut t_112: Arc<String>;
let mut x_113: Arc<String>;
let mut r_115: Tstd_Option_85a400cc;
let mut x_116: Tstd_Option_85a400cc;
let mut t_117: Tstd_Option_dc91a3d8;
let mut x_118: Tstrata_substrate_product_InstalledRecord;
let mut x_119: Tstrata_types_Result_d7f4570e;
let mut r_134: Tstrata_types_Result_29bd0a64;
let mut r_136: Tstrata_types_Result_29bd0a64;
x_87 = __nm_bmul(t_82.clone(), x_16.clone());
t_88 = __nm_bsub(x_71, x_87.clone());
x_89 = k_std_int_min_dc475d91_u(x_16, t_88);
t_90 = __nm_bofu((((x_63.len() as u64)) as u128));
if (((__nm_blt(x_87.clone(), Big::S(0i64))) | (((__nm_blt(x_89.clone(), Big::S(0i64))) | (((__nm_blt(t_90.clone(), x_87.clone())) | (__nm_blt(__nm_bsub(t_90.clone(), x_87.clone()), x_89.clone())))))))) != 0 {
__nm_fail("strata.substrate.staged.abandon_plan", &*{"array: out of bounds"});
} else {
}
x_91 = __nm_arr_slice("strata.substrate.staged.abandon_plan", x_63, ((__nm_btos(x_87)) as u64), ((__nm_btos(x_89)) as u64));
t_93 = { (Arc::new(move |_a0: Tstd_Tuple2_2c085439| -> Arc<String> { k_strata_substrate_staged_abandon_plan_88d8b879_u_l_92(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_2c085439) -> Arc<String>>) };
t_94 = Arc::new(Vec::<Arc<String>>::new());
t_95 = 0u64;
t_96 = (x_91.len() as u64);
'l_L_97: loop {
__nm_tick("strata.substrate.staged.abandon_plan");
if ((((t_95) >= (t_96)) as u8)) != 0 {
break 'l_L_97;
} else {
}
{ let __v = (&*(t_93.clone()))(x_91[__nm_ix(t_95)].clone()); __nm_push("strata.substrate.staged.abandon_plan", &mut t_94, __v); }
t_95 = (t_95).wrapping_add(1u64);
}
x_98 = t_94;
t_107 = { let __c0 = x_98; (Arc::new(move |_a0: Tstrata_substrate_product_OwnedEntity| -> u8 { k_strata_substrate_staged_abandon_plan_88d8b879_u_l_99(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> u8>) };
x_108 = k_std_array_filter_5daa710c_u(t_107, v_86.f_0);
t_109 = __nm_cat(x_13, &*{"-abandon."});
t_110 = Big::S(1i64);
t_111 = __nm_badd(t_82, t_110);
t_112 = __nm_bdec(t_111);
x_113 = __nm_cat(t_109, &*{t_112});
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dd6e64c0::C0 => {
r_115 = __nm_c0e5e25a44e392996();
}
__nm_Tstd_Option_dd6e64c0::C1(__f0) => {
let mut v_114: Tstrata_substrate_product_InstalledRecord;
v_114 = __f0;
r_115 = v_114.f_2;
}
_ => {
__nm_trap();
}
}
}
x_116 = r_115;
t_117 = __nm_c80391f55008301ea();
x_118 = Tstrata_substrate_product_InstalledRecord { f_0: a0.f_0, f_1: x_113, f_2: x_116, f_3: x_108.clone(), f_4: t_117 };
x_119 = k_strata_substrate_product_InstalledRecord_b5b3db08(x_118);
{ let __nm_s = x_119;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d7f4570e::C0(__f0) => {
let mut v_120: Tstrata_types_InstalledProduct;
let mut t_122: Arc<dyn Fn(Tstd_Tuple2_2c085439) -> Tstrata_types_SchemaChange>;
let mut t_123: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_124: u64;
let mut t_125: u64;
let mut x_127: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_128: Tstrata_types_SchemaChange;
let mut x_129: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_130: Arc<Vec<Arc<Vec<Tstrata_types_SchemaChange>>>>;
let mut t_131: Tstd_Tuple2_e4779fb4;
v_120 = __f0;
t_122 = { (Arc::new(move |_a0: Tstd_Tuple2_2c085439| -> Tstrata_types_SchemaChange { k_strata_substrate_staged_abandon_plan_88d8b879_u_l_121(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_2c085439) -> Tstrata_types_SchemaChange>) };
t_123 = Arc::new(Vec::<Tstrata_types_SchemaChange>::new());
t_124 = 0u64;
t_125 = (x_91.len() as u64);
'l_L_126: loop {
__nm_tick("strata.substrate.staged.abandon_plan");
if ((((t_124) >= (t_125)) as u8)) != 0 {
break 'l_L_126;
} else {
}
{ let __v = (&*(t_122.clone()))(x_91[__nm_ix(t_124)].clone()); __nm_push("strata.substrate.staged.abandon_plan", &mut t_123, __v); }
t_124 = (t_124).wrapping_add(1u64);
}
x_127 = t_123;
t_128 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C48(v_120)) };
x_129 = { let mut __t = x_127; let __v = t_128; __nm_push("strata.substrate.staged.abandon_plan", &mut __t, __v); __t };
t_130 = { let mut __t = v_86.f_1; let __v = x_129; __nm_push("strata.substrate.staged.abandon_plan", &mut __t, __v); __t };
t_131 = Tstd_Tuple2_e4779fb4 { f_0: x_108, f_1: t_130 };
r_134 = Tstrata_types_Result_29bd0a64 { v: Arc::new(__nm_Tstrata_types_Result_29bd0a64::C0(t_131)) };
}
__nm_Tstrata_types_Result_d7f4570e::C1(__f0) => {
let mut v_132: Arc<String>;
let mut t_133: Tstrata_substrate_staged_StagedError;
v_132 = __f0;
t_133 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C3(v_132)) };
r_134 = Tstrata_types_Result_29bd0a64 { v: Arc::new(__nm_Tstrata_types_Result_29bd0a64::C1(t_133)) };
}
_ => {
__nm_trap();
}
}
}
r_136 = r_134;
return r_136;
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_u_o4(mut a0: Tstrata_substrate_staged_StagedJob, mut v_138: Tstd_Tuple2_e4779fb4) -> Tstrata_types_Result_fa8d2163 {
let mut r_159: Tstrata_types_Result_0cd21f3c;
let mut x_160: Tstrata_types_Result_0cd21f3c;
let mut r_184: Tstrata_types_Result_fa8d2163;
let mut r_186: Tstrata_types_Result_fa8d2163;
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dd6e64c0::C0 => {
let mut t_139: Tstrata_types_Result_5f6c40d2;
let mut r_151: Tstrata_types_Result_0cd21f3c;
t_139 = k_strata_kernel_model_ProductId_new_fad5771e(a0.f_0);
{ let __nm_s = t_139;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5f6c40d2::C0(__f0) => {
let mut v_140: Tstrata_types_ProductId;
let mut t_141: Tstrata_types_SchemaChange;
v_140 = __f0;
t_141 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C49(v_140)) };
r_151 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C0(t_141)) };
}
__nm_Tstrata_types_Result_5f6c40d2::C1(__f0) => {
let mut v_142: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_143: Arc<String>;
let mut t_144: Arc<String>;
let mut t_145: Arc<String>;
let mut t_146: Arc<String>;
let mut t_147: Arc<String>;
let mut t_148: Arc<String>;
let mut t_149: Arc<String>;
let mut t_150: Tstrata_substrate_staged_StagedError;
v_142 = __f0;
t_143 = k_strata_kernel_debug_str_366768f8(v_142.f_0);
t_144 = __nm_cat(__nm_t371a8dc542e856b1(), &*{t_143});
t_145 = __nm_cat(t_144, &*{", constraint: "});
t_146 = k_strata_kernel_debug_str_366768f8(v_142.f_1);
t_147 = __nm_cat(t_145, &*{t_146});
t_148 = __nm_cat(t_147, &*{" }"});
t_149 = __nm_cat(__nm_t40ff77023c77f9d1(), &*{t_148});
t_150 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C3(t_149)) };
r_151 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C1(t_150)) };
}
_ => {
__nm_trap();
}
}
}
r_159 = r_151;
}
__nm_Tstd_Option_dd6e64c0::C1(__f0) => {
let mut v_152: Tstrata_substrate_product_InstalledRecord;
let mut t_153: Tstrata_types_Result_d7f4570e;
let mut r_158: Tstrata_types_Result_0cd21f3c;
v_152 = __f0;
t_153 = k_strata_substrate_product_InstalledRecord_b5b3db08(v_152);
{ let __nm_s = t_153;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d7f4570e::C0(__f0) => {
let mut v_154: Tstrata_types_InstalledProduct;
let mut t_155: Tstrata_types_SchemaChange;
v_154 = __f0;
t_155 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C48(v_154)) };
r_158 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C0(t_155)) };
}
__nm_Tstrata_types_Result_d7f4570e::C1(__f0) => {
let mut v_156: Arc<String>;
let mut t_157: Tstrata_substrate_staged_StagedError;
v_156 = __f0;
t_157 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C3(v_156)) };
r_158 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C1(t_157)) };
}
_ => {
__nm_trap();
}
}
}
r_159 = r_158;
}
_ => {
__nm_trap();
}
}
}
x_160 = r_159;
{ let __nm_s = x_160;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0cd21f3c::C0(__f0) => {
let mut v_161: Tstrata_types_SchemaChange;
let mut x_162: Big;
let mut t_163: Big;
let mut t_164: u8;
let mut r_182: Tstrata_types_Result_fa8d2163;
v_161 = __f0;
x_162 = __nm_bofu((((v_138.f_1.len() as u64)) as u128));
t_163 = Big::S(0i64);
t_164 = __nm_beq(x_162.clone(), t_163);
if (t_164) != 0 {
r_182 = Tstrata_types_Result_fa8d2163 { v: Arc::new(__nm_Tstrata_types_Result_fa8d2163::C0(v_138.f_1)) };
} else {
let mut t_165: Big;
let mut t_166: Big;
let mut t_167: Big;
let mut x_168: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut x_169: Big;
let mut t_170: Big;
let mut t_171: Big;
let mut t_172: Big;
let mut t_173: Big;
let mut x_174: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut x_175: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_176: Big;
let mut t_177: Big;
let mut t_178: Big;
let mut t_179: Big;
let mut t_180: Arc<Vec<Arc<Vec<Tstrata_types_SchemaChange>>>>;
let mut x_181: Arc<Vec<Arc<Vec<Tstrata_types_SchemaChange>>>>;
t_165 = Big::S(1i64);
t_166 = __nm_bsub(x_162.clone(), t_165);
t_167 = __nm_bofu((((v_138.f_1.len() as u64)) as u128));
if (((__nm_blt(t_166.clone(), Big::S(0i64))) | (__nm_ble(t_167, t_166.clone())))) != 0 {
__nm_fail("strata.substrate.staged.abandon_plan", &*{"array: out of bounds"});
} else {
}
x_168 = v_138.f_1[__nm_ix(((__nm_btos(t_166)) as u64))].clone();
x_169 = __nm_bofu((((x_168.len() as u64)) as u128));
t_170 = Big::S(0i64);
t_171 = Big::S(1i64);
t_172 = __nm_bsub(x_169, t_171);
t_173 = __nm_bofu((((x_168.len() as u64)) as u128));
if (((__nm_blt(t_170.clone(), Big::S(0i64))) | (((__nm_blt(t_172.clone(), Big::S(0i64))) | (((__nm_blt(t_173.clone(), t_170.clone())) | (__nm_blt(__nm_bsub(t_173.clone(), t_170.clone()), t_172.clone())))))))) != 0 {
__nm_fail("strata.substrate.staged.abandon_plan", &*{"array: out of bounds"});
} else {
}
x_174 = __nm_arr_slice("strata.substrate.staged.abandon_plan", x_168, ((__nm_btos(t_170)) as u64), ((__nm_btos(t_172)) as u64));
x_175 = { let mut __t = x_174; let __v = v_161; __nm_push("strata.substrate.staged.abandon_plan", &mut __t, __v); __t };
t_176 = Big::S(0i64);
t_177 = Big::S(1i64);
t_178 = __nm_bsub(x_162, t_177);
t_179 = __nm_bofu((((v_138.f_1.len() as u64)) as u128));
if (((__nm_blt(t_176.clone(), Big::S(0i64))) | (((__nm_blt(t_178.clone(), Big::S(0i64))) | (((__nm_blt(t_179.clone(), t_176.clone())) | (__nm_blt(__nm_bsub(t_179.clone(), t_176.clone()), t_178.clone())))))))) != 0 {
__nm_fail("strata.substrate.staged.abandon_plan", &*{"array: out of bounds"});
} else {
}
t_180 = __nm_arr_slice("strata.substrate.staged.abandon_plan", v_138.f_1, ((__nm_btos(t_176)) as u64), ((__nm_btos(t_178)) as u64));
x_181 = { let mut __t = t_180; let __v = x_175; __nm_push("strata.substrate.staged.abandon_plan", &mut __t, __v); __t };
r_182 = Tstrata_types_Result_fa8d2163 { v: Arc::new(__nm_Tstrata_types_Result_fa8d2163::C0(x_181)) };
}
r_184 = r_182;
}
__nm_Tstrata_types_Result_0cd21f3c::C1(__f0) => {
let mut v_183: Tstrata_substrate_staged_StagedError;
v_183 = __f0;
r_184 = Tstrata_types_Result_fa8d2163 { v: Arc::new(__nm_Tstrata_types_Result_fa8d2163::C1(v_183)) };
}
_ => {
__nm_trap();
}
}
}
r_186 = r_184;
return r_186;
}

pub fn k_strata_substrate_staged_expire_6104e5b1(mut a0: Tstrata_substrate_staged_StagedJob) -> Arc<dyn Fn(i64) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: i64| -> u8 { k_strata_substrate_staged_expire_6104e5b1_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(i64) -> u8>) };
}

pub fn k_strata_substrate_staged_expire_6104e5b1_l_0(mut cp_1: Tstrata_substrate_staged_StagedJob, mut a0: i64) -> u8 {
let mut r_4: u8;
let mut t_5: i64;
let mut t_6: u8;
{ let __nm_s = cp_1.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_substrate_staged_JobState::C1(__f0) => {
r_4 = 1u8;
}
_ => {
r_4 = 0u8;
}
}
}
t_5 = cp_1.f_5.f_2;
t_6 = (((a0) > (t_5)) as u8);
return ((r_4) & (t_6));
}

pub fn k_strata_substrate_staged_expire_6104e5b1_u(mut a0: Tstrata_substrate_staged_StagedJob, mut a1: i64) -> u8 {
let mut r_2: u8;
let mut t_3: i64;
let mut t_4: u8;
{ let __nm_s = a0.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_substrate_staged_JobState::C1(__f0) => {
r_2 = 1u8;
}
_ => {
r_2 = 0u8;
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

pub fn k_strata_substrate_staged_mark_abandoned_2d1bbd56_l_0(mut cp_4: Tstrata_substrate_staged_StagedJob, mut a0: Tstrata_substrate_staged_AbandonBy) -> Tstd_Tuple2_8731ca93 {
let mut r_2: Arc<String>;
let mut x_3: Arc<String>;
let mut t_5: Tstrata_substrate_staged_Notice;
let mut t_6: Tstrata_substrate_staged_JobState;
let mut t_7: Tstrata_substrate_staged_StagedJob;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_substrate_staged_AbandonBy::C0(__f0) => {
let mut v_1: Tstrata_substrate_staged_Authority;
v_1 = __f0;
r_2 = __nm_cat(__nm_ted2f4b9c24820c9a(), &*{v_1.f_0});
}
__nm_Tstrata_substrate_staged_AbandonBy::C1 => {
r_2 = __nm_t4cadd4b6db5830ae();
}
__nm_Tstrata_substrate_staged_AbandonBy::C2 => {
r_2 = __nm_t972e294bde716c03();
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
t_5 = Tstrata_substrate_staged_Notice { f_0: cp_4.f_0.clone(), f_1: x_3.clone() };
t_6 = Tstrata_substrate_staged_JobState { v: Arc::new(__nm_Tstrata_substrate_staged_JobState::C3(x_3)) };
t_7 = Tstrata_substrate_staged_StagedJob { f_0: cp_4.f_0, f_1: cp_4.f_1, f_2: cp_4.f_2, f_3: cp_4.f_3, f_4: cp_4.f_4, f_5: cp_4.f_5, f_6: t_6 };
return Tstd_Tuple2_8731ca93 { f_0: t_5, f_1: t_7 };
}

pub fn k_strata_substrate_staged_mark_abandoned_2d1bbd56_u(mut a0: Tstrata_substrate_staged_StagedJob, mut a1: Tstrata_substrate_staged_AbandonBy) -> Tstd_Tuple2_8731ca93 {
let mut r_1: Arc<String>;
let mut x_2: Arc<String>;
let mut t_3: Tstrata_substrate_staged_Notice;
let mut t_4: Tstrata_substrate_staged_JobState;
let mut t_5: Tstrata_substrate_staged_StagedJob;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_substrate_staged_AbandonBy::C0(__f0) => {
let mut v_0: Tstrata_substrate_staged_Authority;
v_0 = __f0;
r_1 = __nm_cat(__nm_ted2f4b9c24820c9a(), &*{v_0.f_0});
}
__nm_Tstrata_substrate_staged_AbandonBy::C1 => {
r_1 = __nm_t4cadd4b6db5830ae();
}
__nm_Tstrata_substrate_staged_AbandonBy::C2 => {
r_1 = __nm_t972e294bde716c03();
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
t_3 = Tstrata_substrate_staged_Notice { f_0: a0.f_0.clone(), f_1: x_2.clone() };
t_4 = Tstrata_substrate_staged_JobState { v: Arc::new(__nm_Tstrata_substrate_staged_JobState::C3(x_2)) };
t_5 = Tstrata_substrate_staged_StagedJob { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: t_4 };
return Tstd_Tuple2_8731ca93 { f_0: t_3, f_1: t_5 };
}

pub fn k_strata_substrate_staged_pre_authorised_a_ddcab20b(mut a0: Tstrata_substrate_staged_StagedJob) -> Arc<dyn Fn(Tstrata_substrate_staged_StagingPolicy) -> Arc<dyn Fn(u8) -> u8>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_substrate_staged_StagingPolicy| -> Arc<dyn Fn(u8) -> u8> { k_strata_substrate_staged_pre_authorised_a_ddcab20b_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_substrate_staged_StagingPolicy) -> Arc<dyn Fn(u8) -> u8>>) };
}

pub fn k_strata_substrate_staged_pre_authorised_a_ddcab20b_l_0(mut cp_8: Tstrata_substrate_staged_StagedJob, mut a0: Tstrata_substrate_staged_StagingPolicy) -> Arc<dyn Fn(u8) -> u8> {
return { let __c0 = a0; let __c1 = cp_8; (Arc::new(move |_a0: u8| -> u8 { k_strata_substrate_staged_pre_authorised_a_ddcab20b_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(u8) -> u8>) };
}

pub fn k_strata_substrate_staged_pre_authorised_a_ddcab20b_l_1(mut cp_2: Tstrata_substrate_staged_StagingPolicy, mut cp_3: Tstrata_substrate_staged_StagedJob, mut a0: u8) -> u8 {
let mut r_6: u8;
let mut t_7: u8;
{ let __nm_s = cp_3.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_substrate_staged_JobState::C1(__f0) => {
r_6 = 1u8;
}
_ => {
r_6 = 0u8;
}
}
}
t_7 = ((a0) & (r_6));
return ((cp_2.f_2) & (t_7));
}

pub fn k_strata_substrate_staged_pre_authorised_a_ddcab20b_u(mut a0: Tstrata_substrate_staged_StagedJob, mut a1: Tstrata_substrate_staged_StagingPolicy, mut a2: u8) -> u8 {
let mut r_2: u8;
let mut t_3: u8;
{ let __nm_s = a0.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_substrate_staged_JobState::C1(__f0) => {
r_2 = 1u8;
}
_ => {
r_2 = 0u8;
}
}
}
t_3 = ((a2) & (r_2));
return ((a1.f_2) & (t_3));
}

pub fn k_strata_substrate_staged_refuse_while_sta_10fa760a(mut a0: Tstd_Option_a4ec3792) -> Tstrata_types_Result_3a53b8bc {
let mut r_10: Tstrata_types_Result_3a53b8bc;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a4ec3792::C0 => {
r_10 = k_strata_substrate_staged_refuse_while_sta_10fa760a_k06f57153();
}
__nm_Tstd_Option_a4ec3792::C1(__f0) => {
let mut v_0: Tstrata_substrate_staged_StagedJob;
let mut r_9: Tstrata_types_Result_3a53b8bc;
v_0 = __f0;
{ let __nm_s = v_0.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_substrate_staged_JobState::C2 => {
r_9 = k_strata_substrate_staged_refuse_while_sta_10fa760a_k06f57153();
}
__nm_Tstrata_substrate_staged_JobState::C3(__f0) => {
r_9 = k_strata_substrate_staged_refuse_while_sta_10fa760a_k06f57153();
}
_ => {
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Tstrata_substrate_staged_StagedError;
t_1 = __nm_cat(__nm_t9aef515a71ebcb1c(), &*{v_0.f_0});
t_2 = __nm_cat(t_1, &*{" is being upgraded in stages; the owner may abandon the upgrade"});
t_3 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C1(t_2)) };
r_9 = Tstrata_types_Result_3a53b8bc { v: Arc::new(__nm_Tstrata_types_Result_3a53b8bc::C1(t_3)) };
}
}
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

fn k_strata_substrate_staged_refuse_while_sta_10fa760a_k06f57153__nm_init() -> Tstrata_types_Result_3a53b8bc {
return Tstrata_types_Result_3a53b8bc { v: Arc::new(__nm_Tstrata_types_Result_3a53b8bc::C0(0u8)) };
}

pub fn k_strata_substrate_staged_refuse_while_sta_10fa760a_k06f57153() -> Tstrata_types_Result_3a53b8bc { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_staged_refuse_while_sta_10fa760a_k06f57153, k_strata_substrate_staged_refuse_while_sta_10fa760a_k06f57153__nm_init)) }

pub fn k_strata_substrate_staged_removal_of_436a5267(mut a0: Tstrata_substrate_product_OwnedEntity) -> Tstrata_types_Result_0cd21f3c {
let mut t_0: u8;
let mut r_92: Tstrata_types_Result_0cd21f3c;
t_0 = __nm_seq(&*{a0.f_0.clone()}, &*{"operation"});
if (t_0) != 0 {
let mut t_1: Tstrata_types_Result_865db7f6;
let mut r_14: Tstrata_types_Result_0cd21f3c;
t_1 = k_strata_kernel_model_TenantOperationId_ne_9495c60e(a0.f_1.clone());
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_865db7f6::C0(__f0) => {
let mut v_2: Tstrata_types_TenantOperationId;
let mut t_3: Tstrata_types_SchemaChange;
v_2 = __f0;
t_3 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C21(v_2)) };
r_14 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C0(t_3)) };
}
__nm_Tstrata_types_Result_865db7f6::C1(__f0) => {
let mut v_4: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Tstrata_substrate_staged_StagedError;
v_4 = __f0;
t_5 = __nm_cat(a0.f_1, &*{": "});
t_6 = k_strata_kernel_debug_str_366768f8(v_4.f_0);
t_7 = __nm_cat(__nm_t371a8dc542e856b1(), &*{t_6});
t_8 = __nm_cat(t_7, &*{", constraint: "});
t_9 = k_strata_kernel_debug_str_366768f8(v_4.f_1);
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = __nm_cat(t_10, &*{" }"});
t_12 = __nm_cat(t_5, &*{t_11});
t_13 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C3(t_12)) };
r_14 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C1(t_13)) };
}
_ => {
__nm_trap();
}
}
}
r_92 = r_14;
} else {
let mut t_15: u8;
let mut r_91: Tstrata_types_Result_0cd21f3c;
t_15 = __nm_seq(&*{a0.f_0.clone()}, &*{"query"});
if (t_15) != 0 {
let mut t_16: Tstrata_types_Result_1c3ddf09;
let mut r_29: Tstrata_types_Result_0cd21f3c;
t_16 = k_strata_kernel_model_QueryId_new_c545d61a(a0.f_1.clone());
{ let __nm_s = t_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
let mut v_17: Tstrata_types_QueryId;
let mut t_18: Tstrata_types_SchemaChange;
v_17 = __f0;
t_18 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C13(v_17)) };
r_29 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C0(t_18)) };
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
let mut v_19: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Tstrata_substrate_staged_StagedError;
v_19 = __f0;
t_20 = __nm_cat(a0.f_1, &*{": "});
t_21 = k_strata_kernel_debug_str_366768f8(v_19.f_0);
t_22 = __nm_cat(__nm_t371a8dc542e856b1(), &*{t_21});
t_23 = __nm_cat(t_22, &*{", constraint: "});
t_24 = k_strata_kernel_debug_str_366768f8(v_19.f_1);
t_25 = __nm_cat(t_23, &*{t_24});
t_26 = __nm_cat(t_25, &*{" }"});
t_27 = __nm_cat(t_20, &*{t_26});
t_28 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C3(t_27)) };
r_29 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C1(t_28)) };
}
_ => {
__nm_trap();
}
}
}
r_91 = r_29;
} else {
let mut t_30: u8;
let mut r_90: Tstrata_types_Result_0cd21f3c;
t_30 = __nm_seq(&*{a0.f_0.clone()}, &*{"view"});
if (t_30) != 0 {
let mut t_31: Tstrata_types_Result_b9edf8d0;
let mut r_44: Tstrata_types_Result_0cd21f3c;
t_31 = k_strata_kernel_model_ViewId_new_6587dc4d(a0.f_1.clone());
{ let __nm_s = t_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b9edf8d0::C0(__f0) => {
let mut v_32: Tstrata_types_ViewId;
let mut t_33: Tstrata_types_SchemaChange;
v_32 = __f0;
t_33 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C15(v_32)) };
r_44 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C0(t_33)) };
}
__nm_Tstrata_types_Result_b9edf8d0::C1(__f0) => {
let mut v_34: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
let mut t_43: Tstrata_substrate_staged_StagedError;
v_34 = __f0;
t_35 = __nm_cat(a0.f_1, &*{": "});
t_36 = k_strata_kernel_debug_str_366768f8(v_34.f_0);
t_37 = __nm_cat(__nm_t371a8dc542e856b1(), &*{t_36});
t_38 = __nm_cat(t_37, &*{", constraint: "});
t_39 = k_strata_kernel_debug_str_366768f8(v_34.f_1);
t_40 = __nm_cat(t_38, &*{t_39});
t_41 = __nm_cat(t_40, &*{" }"});
t_42 = __nm_cat(t_35, &*{t_41});
t_43 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C3(t_42)) };
r_44 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C1(t_43)) };
}
_ => {
__nm_trap();
}
}
}
r_90 = r_44;
} else {
let mut t_45: u8;
let mut r_89: Tstrata_types_Result_0cd21f3c;
t_45 = __nm_seq(&*{a0.f_0.clone()}, &*{"workflow"});
if (t_45) != 0 {
let mut t_46: Tstrata_types_Result_0b321b9f;
let mut r_59: Tstrata_types_Result_0cd21f3c;
t_46 = k_strata_kernel_model_WorkflowId_new_3c628c64(a0.f_1.clone());
{ let __nm_s = t_46;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0b321b9f::C0(__f0) => {
let mut v_47: Tstrata_types_WorkflowId;
let mut t_48: Tstrata_types_SchemaChange;
v_47 = __f0;
t_48 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C11(v_47)) };
r_59 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C0(t_48)) };
}
__nm_Tstrata_types_Result_0b321b9f::C1(__f0) => {
let mut v_49: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
let mut t_53: Arc<String>;
let mut t_54: Arc<String>;
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Tstrata_substrate_staged_StagedError;
v_49 = __f0;
t_50 = __nm_cat(a0.f_1, &*{": "});
t_51 = k_strata_kernel_debug_str_366768f8(v_49.f_0);
t_52 = __nm_cat(__nm_t371a8dc542e856b1(), &*{t_51});
t_53 = __nm_cat(t_52, &*{", constraint: "});
t_54 = k_strata_kernel_debug_str_366768f8(v_49.f_1);
t_55 = __nm_cat(t_53, &*{t_54});
t_56 = __nm_cat(t_55, &*{" }"});
t_57 = __nm_cat(t_50, &*{t_56});
t_58 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C3(t_57)) };
r_59 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C1(t_58)) };
}
_ => {
__nm_trap();
}
}
}
r_89 = r_59;
} else {
let mut t_60: u8;
let mut r_88: Tstrata_types_Result_0cd21f3c;
t_60 = __nm_seq(&*{a0.f_0.clone()}, &*{"mail-template"});
if (t_60) != 0 {
let mut t_61: Tstrata_types_TemplateId;
let mut t_62: Tstrata_types_SchemaChange;
t_61 = Tstrata_types_TemplateId { f_0: a0.f_1 };
t_62 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C43(t_61)) };
r_88 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C0(t_62)) };
} else {
let mut t_63: u8;
let mut r_87: Tstrata_types_Result_0cd21f3c;
t_63 = __nm_seq(&*{a0.f_0.clone()}, &*{"notice-template"});
if (t_63) != 0 {
let mut t_64: Tstrata_types_TemplateId;
let mut t_65: Tstrata_types_SchemaChange;
t_64 = Tstrata_types_TemplateId { f_0: a0.f_1 };
t_65 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C45(t_64)) };
r_87 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C0(t_65)) };
} else {
let mut t_66: u8;
let mut r_86: Tstrata_types_Result_0cd21f3c;
t_66 = __nm_seq(&*{a0.f_0.clone()}, &*{"object"});
if (t_66) != 0 {
let mut t_67: Tstrata_types_Result_7a93bc8b;
let mut r_80: Tstrata_types_Result_0cd21f3c;
t_67 = k_strata_kernel_model_ObjectTypeId_new_a0bd6147(a0.f_1.clone());
{ let __nm_s = t_67;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_7a93bc8b::C0(__f0) => {
let mut v_68: Tstrata_types_ObjectTypeId;
let mut t_69: Tstrata_types_SchemaChange;
v_68 = __f0;
t_69 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C40(v_68, 1u8)) };
r_80 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C0(t_69)) };
}
__nm_Tstrata_types_Result_7a93bc8b::C1(__f0) => {
let mut v_70: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Arc<String>;
let mut t_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Tstrata_substrate_staged_StagedError;
v_70 = __f0;
t_71 = __nm_cat(a0.f_1, &*{": "});
t_72 = k_strata_kernel_debug_str_366768f8(v_70.f_0);
t_73 = __nm_cat(__nm_t371a8dc542e856b1(), &*{t_72});
t_74 = __nm_cat(t_73, &*{", constraint: "});
t_75 = k_strata_kernel_debug_str_366768f8(v_70.f_1);
t_76 = __nm_cat(t_74, &*{t_75});
t_77 = __nm_cat(t_76, &*{" }"});
t_78 = __nm_cat(t_71, &*{t_77});
t_79 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C3(t_78)) };
r_80 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C1(t_79)) };
}
_ => {
__nm_trap();
}
}
}
r_86 = r_80;
} else {
let mut t_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut t_84: Arc<String>;
let mut t_85: Tstrata_substrate_staged_StagedError;
t_81 = __nm_cat(a0.f_1, &*{": "});
t_82 = __nm_cat(__nm_t8488a049f9c039d3(), &*{a0.f_0});
t_83 = __nm_cat(t_82, &*{" is not a staged entity"});
t_84 = __nm_cat(t_81, &*{t_83});
t_85 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C3(t_84)) };
r_86 = Tstrata_types_Result_0cd21f3c { v: Arc::new(__nm_Tstrata_types_Result_0cd21f3c::C1(t_85)) };
}
r_87 = r_86;
}
r_88 = r_87;
}
r_89 = r_88;
}
r_90 = r_89;
}
r_91 = r_90;
}
r_92 = r_91;
}
return r_92;
}

pub fn k_strata_substrate_staged_removal_rank_9bd9ab7a(mut a0: Arc<String>) -> u8 {
let mut t_0: u8;
let mut r_13: u8;
t_0 = __nm_seq(&*{a0.clone()}, &*{"operation"});
if (t_0) != 0 {
r_13 = 0u8;
} else {
let mut t_1: u8;
let mut r_12: u8;
t_1 = __nm_seq(&*{a0.clone()}, &*{"view"});
if (t_1) != 0 {
r_12 = 1u8;
} else {
let mut t_2: u8;
let mut r_11: u8;
t_2 = __nm_seq(&*{a0.clone()}, &*{"query"});
if (t_2) != 0 {
r_11 = 2u8;
} else {
let mut t_3: u8;
let mut r_10: u8;
t_3 = __nm_seq(&*{a0.clone()}, &*{"workflow"});
if (t_3) != 0 {
r_10 = 3u8;
} else {
let mut t_4: u8;
let mut t_5: u8;
let mut t_6: u8;
let mut r_9: u8;
t_4 = __nm_seq(&*{a0.clone()}, &*{"mail-template"});
t_5 = __nm_seq(&*{a0.clone()}, &*{"notice-template"});
t_6 = ((t_4) | (t_5));
if (t_6) != 0 {
r_9 = 4u8;
} else {
let mut t_7: u8;
let mut r_8: u8;
t_7 = __nm_seq(&*{a0}, &*{"object"});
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

fn k_strata_substrate_staged_resume_7f00ea61_k0b561a0a__nm_init() -> Tstrata_types_Result_3a53b8bc {
let mut t_0: Tstrata_substrate_staged_StagedError;
t_0 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C2(__nm_t62c30d2fd3c6d0dd())) };
return Tstrata_types_Result_3a53b8bc { v: Arc::new(__nm_Tstrata_types_Result_3a53b8bc::C1(t_0)) };
}

pub fn k_strata_substrate_staged_resume_7f00ea61_k0b561a0a() -> Tstrata_types_Result_3a53b8bc { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_staged_resume_7f00ea61_k0b561a0a, k_strata_substrate_staged_resume_7f00ea61_k0b561a0a__nm_init)) }

fn k_strata_substrate_staged_resume_7f00ea61_k362a4b74__nm_init() -> Tstrata_types_Result_3a53b8bc {
let mut t_0: Tstrata_substrate_staged_StagedError;
t_0 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C2(__nm_tdec231c72b2bc2ad())) };
return Tstrata_types_Result_3a53b8bc { v: Arc::new(__nm_Tstrata_types_Result_3a53b8bc::C1(t_0)) };
}

pub fn k_strata_substrate_staged_resume_7f00ea61_k362a4b74() -> Tstrata_types_Result_3a53b8bc { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_staged_resume_7f00ea61_k362a4b74, k_strata_substrate_staged_resume_7f00ea61_k362a4b74__nm_init)) }

fn k_strata_substrate_staged_resume_7f00ea61_kfda8686b__nm_init() -> Tstrata_types_Result_3a53b8bc {
return Tstrata_types_Result_3a53b8bc { v: Arc::new(__nm_Tstrata_types_Result_3a53b8bc::C0(0u8)) };
}

pub fn k_strata_substrate_staged_resume_7f00ea61_kfda8686b() -> Tstrata_types_Result_3a53b8bc { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_staged_resume_7f00ea61_kfda8686b, k_strata_substrate_staged_resume_7f00ea61_kfda8686b__nm_init)) }

pub fn k_strata_substrate_staged_resume_7f00ea61_l_0(mut cp_29: Tstrata_substrate_staged_StagedJob, mut a0: Tstrata_substrate_staged_Authority) -> Arc<dyn Fn(Tstrata_substrate_staged_Approval) -> Arc<dyn Fn(i64) -> Tstd_Tuple2_8ad48585>> {
return { let __c0 = a0; let __c1 = cp_29; (Arc::new(move |_a0: Tstrata_substrate_staged_Approval| -> Arc<dyn Fn(i64) -> Tstd_Tuple2_8ad48585> { k_strata_substrate_staged_resume_7f00ea61_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_substrate_staged_Approval) -> Arc<dyn Fn(i64) -> Tstd_Tuple2_8ad48585>>) };
}

pub fn k_strata_substrate_staged_resume_7f00ea61_l_1(mut cp_27: Tstrata_substrate_staged_Authority, mut cp_28: Tstrata_substrate_staged_StagedJob, mut a0: Tstrata_substrate_staged_Approval) -> Arc<dyn Fn(i64) -> Tstd_Tuple2_8ad48585> {
return { let __c0 = cp_27; let __c1 = cp_28; let __c2 = a0; (Arc::new(move |_a0: i64| -> Tstd_Tuple2_8ad48585 { k_strata_substrate_staged_resume_7f00ea61_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(i64) -> Tstd_Tuple2_8ad48585>) };
}

pub fn k_strata_substrate_staged_resume_7f00ea61_l_2(mut cp_3: Tstrata_substrate_staged_Authority, mut cp_4: Tstrata_substrate_staged_StagedJob, mut cp_5: Tstrata_substrate_staged_Approval, mut a0: i64) -> Tstd_Tuple2_8ad48585 {
let mut t_6: u8;
let mut t_7: u8;
let mut t_8: u8;
let mut r_26: Tstd_Tuple2_8ad48585;
t_6 = ((cp_3.f_1) ^ (1u8));
t_7 = ((cp_3.f_2) ^ (1u8));
t_8 = ((t_6) | (t_7));
if (t_8) != 0 {
let mut t_9: Tstrata_types_Result_3a53b8bc;
t_9 = k_strata_substrate_staged_resume_7f00ea61_k362a4b74();
r_26 = Tstd_Tuple2_8ad48585 { f_0: t_9, f_1: cp_4 };
} else {
let mut r_12: u8;
let mut t_13: u8;
let mut r_25: Tstd_Tuple2_8ad48585;
{ let __nm_s = cp_4.f_6.clone();
match &*__nm_s.v {
__nm_Tstrata_substrate_staged_JobState::C1(__f0) => {
r_12 = 1u8;
}
_ => {
r_12 = 0u8;
}
}
}
t_13 = ((r_12) ^ (1u8));
if (t_13) != 0 {
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Tstrata_substrate_staged_StagedError;
let mut t_17: Tstrata_types_Result_3a53b8bc;
t_14 = __nm_cat(__nm_td2ebb6dbd31cf60f(), &*{cp_4.f_0.clone()});
t_15 = __nm_cat(t_14, &*{" is not stopped"});
t_16 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C4(t_15)) };
t_17 = Tstrata_types_Result_3a53b8bc { v: Arc::new(__nm_Tstrata_types_Result_3a53b8bc::C1(t_16)) };
r_25 = Tstd_Tuple2_8ad48585 { f_0: t_17, f_1: cp_4 };
} else {
let mut t_18: u8;
let mut r_24: Tstd_Tuple2_8ad48585;
t_18 = (((cp_5.f_2.clone()) <= (a0)) as u8);
if (t_18) != 0 {
let mut t_19: Tstrata_types_Result_3a53b8bc;
t_19 = k_strata_substrate_staged_resume_7f00ea61_k0b561a0a();
r_24 = Tstd_Tuple2_8ad48585 { f_0: t_19, f_1: cp_4 };
} else {
let mut t_20: Tstrata_types_Result_3a53b8bc;
let mut t_21: Tstrata_substrate_staged_Approval;
let mut t_22: Tstrata_substrate_staged_JobState;
let mut t_23: Tstrata_substrate_staged_StagedJob;
t_20 = k_strata_substrate_staged_resume_7f00ea61_kfda8686b();
t_21 = Tstrata_substrate_staged_Approval { f_0: cp_3.f_0, f_1: cp_5.f_1, f_2: cp_5.f_2 };
t_22 = __nm_c0af4dd701c6e4102();
t_23 = Tstrata_substrate_staged_StagedJob { f_0: cp_4.f_0, f_1: cp_4.f_1, f_2: cp_4.f_2, f_3: cp_4.f_3, f_4: cp_4.f_4, f_5: t_21, f_6: t_22 };
r_24 = Tstd_Tuple2_8ad48585 { f_0: t_20, f_1: t_23 };
}
r_25 = r_24;
}
r_26 = r_25;
}
return r_26;
}

pub fn k_strata_substrate_staged_resume_7f00ea61_u(mut a0: Tstrata_substrate_staged_StagedJob, mut a1: Tstrata_substrate_staged_Authority, mut a2: Tstrata_substrate_staged_Approval, mut a3: i64) -> Tstd_Tuple2_8ad48585 {
let mut t_0: u8;
let mut t_1: u8;
let mut t_2: u8;
let mut r_20: Tstd_Tuple2_8ad48585;
t_0 = ((a1.f_1) ^ (1u8));
t_1 = ((a1.f_2) ^ (1u8));
t_2 = ((t_0) | (t_1));
if (t_2) != 0 {
let mut t_3: Tstrata_types_Result_3a53b8bc;
t_3 = k_strata_substrate_staged_resume_7f00ea61_u_k1b95c7dd();
r_20 = Tstd_Tuple2_8ad48585 { f_0: t_3, f_1: a0 };
} else {
let mut r_6: u8;
let mut t_7: u8;
let mut r_19: Tstd_Tuple2_8ad48585;
{ let __nm_s = a0.f_6.clone();
match &*__nm_s.v {
__nm_Tstrata_substrate_staged_JobState::C1(__f0) => {
r_6 = 1u8;
}
_ => {
r_6 = 0u8;
}
}
}
t_7 = ((r_6) ^ (1u8));
if (t_7) != 0 {
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Tstrata_substrate_staged_StagedError;
let mut t_11: Tstrata_types_Result_3a53b8bc;
t_8 = __nm_cat(__nm_td2ebb6dbd31cf60f(), &*{a0.f_0.clone()});
t_9 = __nm_cat(t_8, &*{" is not stopped"});
t_10 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C4(t_9)) };
t_11 = Tstrata_types_Result_3a53b8bc { v: Arc::new(__nm_Tstrata_types_Result_3a53b8bc::C1(t_10)) };
r_19 = Tstd_Tuple2_8ad48585 { f_0: t_11, f_1: a0 };
} else {
let mut t_12: u8;
let mut r_18: Tstd_Tuple2_8ad48585;
t_12 = (((a2.f_2.clone()) <= (a3)) as u8);
if (t_12) != 0 {
let mut t_13: Tstrata_types_Result_3a53b8bc;
t_13 = k_strata_substrate_staged_resume_7f00ea61_u_k670ed050();
r_18 = Tstd_Tuple2_8ad48585 { f_0: t_13, f_1: a0 };
} else {
let mut t_14: Tstrata_types_Result_3a53b8bc;
let mut t_15: Tstrata_substrate_staged_Approval;
let mut t_16: Tstrata_substrate_staged_JobState;
let mut t_17: Tstrata_substrate_staged_StagedJob;
t_14 = k_strata_substrate_staged_resume_7f00ea61_u_kb6936a73();
t_15 = Tstrata_substrate_staged_Approval { f_0: a1.f_0, f_1: a2.f_1, f_2: a2.f_2 };
t_16 = __nm_c0af4dd701c6e4102();
t_17 = Tstrata_substrate_staged_StagedJob { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: t_15, f_6: t_16 };
r_18 = Tstd_Tuple2_8ad48585 { f_0: t_14, f_1: t_17 };
}
r_19 = r_18;
}
r_20 = r_19;
}
return r_20;
}

fn k_strata_substrate_staged_resume_7f00ea61_u_k1b95c7dd__nm_init() -> Tstrata_types_Result_3a53b8bc {
let mut t_0: Tstrata_substrate_staged_StagedError;
t_0 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C2(__nm_tdec231c72b2bc2ad())) };
return Tstrata_types_Result_3a53b8bc { v: Arc::new(__nm_Tstrata_types_Result_3a53b8bc::C1(t_0)) };
}

pub fn k_strata_substrate_staged_resume_7f00ea61_u_k1b95c7dd() -> Tstrata_types_Result_3a53b8bc { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_staged_resume_7f00ea61_u_k1b95c7dd, k_strata_substrate_staged_resume_7f00ea61_u_k1b95c7dd__nm_init)) }

fn k_strata_substrate_staged_resume_7f00ea61_u_k670ed050__nm_init() -> Tstrata_types_Result_3a53b8bc {
let mut t_0: Tstrata_substrate_staged_StagedError;
t_0 = Tstrata_substrate_staged_StagedError { v: Arc::new(__nm_Tstrata_substrate_staged_StagedError::C2(__nm_t62c30d2fd3c6d0dd())) };
return Tstrata_types_Result_3a53b8bc { v: Arc::new(__nm_Tstrata_types_Result_3a53b8bc::C1(t_0)) };
}

pub fn k_strata_substrate_staged_resume_7f00ea61_u_k670ed050() -> Tstrata_types_Result_3a53b8bc { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_staged_resume_7f00ea61_u_k670ed050, k_strata_substrate_staged_resume_7f00ea61_u_k670ed050__nm_init)) }

fn k_strata_substrate_staged_resume_7f00ea61_u_kb6936a73__nm_init() -> Tstrata_types_Result_3a53b8bc {
return Tstrata_types_Result_3a53b8bc { v: Arc::new(__nm_Tstrata_types_Result_3a53b8bc::C0(0u8)) };
}

pub fn k_strata_substrate_staged_resume_7f00ea61_u_kb6936a73() -> Tstrata_types_Result_3a53b8bc { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_staged_resume_7f00ea61_u_kb6936a73, k_strata_substrate_staged_resume_7f00ea61_u_kb6936a73__nm_init)) }

struct __nm_Ks {
__nm_c0af4dd701c6e4102: std::cell::RefCell<Option<Tstrata_substrate_staged_JobState>>,
__nm_c0e5e25a44e392996: std::cell::RefCell<Option<Tstd_Option_85a400cc>>,
__nm_c80391f55008301ea: std::cell::RefCell<Option<Tstd_Option_dc91a3d8>>,
__nm_cbb0afbf75af479e5: std::cell::RefCell<Option<Tstd_Option_a4ec3792>>,
__nm_t2553fbc59d76041a: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2ca1a004ef2d78f8: std::cell::RefCell<Option<Arc<String>>>,
__nm_t371a8dc542e856b1: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3776096e9733584b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3f8e2626972f3221: std::cell::RefCell<Option<Arc<String>>>,
__nm_t40ff77023c77f9d1: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4cadd4b6db5830ae: std::cell::RefCell<Option<Arc<String>>>,
__nm_t62c30d2fd3c6d0dd: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8488a049f9c039d3: std::cell::RefCell<Option<Arc<String>>>,
__nm_t972e294bde716c03: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9aef515a71ebcb1c: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc7be4f57e20518bf: std::cell::RefCell<Option<Arc<String>>>,
__nm_td2ebb6dbd31cf60f: std::cell::RefCell<Option<Arc<String>>>,
__nm_tdec231c72b2bc2ad: std::cell::RefCell<Option<Arc<String>>>,
__nm_ted2f4b9c24820c9a: std::cell::RefCell<Option<Arc<String>>>,
k_strata_substrate_staged_abandon_plan_88d8b879_k628c81e4: std::cell::RefCell<Option<Arc<Vec<Arc<Vec<Tstrata_types_SchemaChange>>>>>>,
k_strata_substrate_staged_abandon_plan_88d8b879_k7ac840ce: std::cell::RefCell<Option<Tstrata_types_Result_67718ba6>>,
k_strata_substrate_staged_abandon_plan_88d8b879_ka279f0c9: std::cell::RefCell<Option<Arc<Vec<Tstrata_substrate_product_OwnedEntity>>>>,
k_strata_substrate_staged_abandon_plan_88d8b879_kc8c4a577: std::cell::RefCell<Option<Tstrata_types_Result_fa8d2163>>,
k_strata_substrate_staged_abandon_plan_88d8b879_u_k4051a9a2: std::cell::RefCell<Option<Arc<Vec<Arc<Vec<Tstrata_types_SchemaChange>>>>>>,
k_strata_substrate_staged_abandon_plan_88d8b879_u_k663d5f6d: std::cell::RefCell<Option<Tstrata_types_Result_67718ba6>>,
k_strata_substrate_staged_abandon_plan_88d8b879_u_k7bee0e1e: std::cell::RefCell<Option<Tstrata_types_Result_fa8d2163>>,
k_strata_substrate_staged_abandon_plan_88d8b879_u_kb8110d0a: std::cell::RefCell<Option<Arc<Vec<Tstrata_substrate_product_OwnedEntity>>>>,
k_strata_substrate_staged_refuse_while_sta_10fa760a_k06f57153: std::cell::RefCell<Option<Tstrata_types_Result_3a53b8bc>>,
k_strata_substrate_staged_resume_7f00ea61_k0b561a0a: std::cell::RefCell<Option<Tstrata_types_Result_3a53b8bc>>,
k_strata_substrate_staged_resume_7f00ea61_k362a4b74: std::cell::RefCell<Option<Tstrata_types_Result_3a53b8bc>>,
k_strata_substrate_staged_resume_7f00ea61_kfda8686b: std::cell::RefCell<Option<Tstrata_types_Result_3a53b8bc>>,
k_strata_substrate_staged_resume_7f00ea61_u_k1b95c7dd: std::cell::RefCell<Option<Tstrata_types_Result_3a53b8bc>>,
k_strata_substrate_staged_resume_7f00ea61_u_k670ed050: std::cell::RefCell<Option<Tstrata_types_Result_3a53b8bc>>,
k_strata_substrate_staged_resume_7f00ea61_u_kb6936a73: std::cell::RefCell<Option<Tstrata_types_Result_3a53b8bc>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_c0af4dd701c6e4102: std::cell::RefCell::new(None), __nm_c0e5e25a44e392996: std::cell::RefCell::new(None), __nm_c80391f55008301ea: std::cell::RefCell::new(None), __nm_cbb0afbf75af479e5: std::cell::RefCell::new(None), __nm_t2553fbc59d76041a: std::cell::RefCell::new(None), __nm_t2ca1a004ef2d78f8: std::cell::RefCell::new(None), __nm_t371a8dc542e856b1: std::cell::RefCell::new(None), __nm_t3776096e9733584b: std::cell::RefCell::new(None), __nm_t3f8e2626972f3221: std::cell::RefCell::new(None), __nm_t40ff77023c77f9d1: std::cell::RefCell::new(None), __nm_t4cadd4b6db5830ae: std::cell::RefCell::new(None), __nm_t62c30d2fd3c6d0dd: std::cell::RefCell::new(None), __nm_t8488a049f9c039d3: std::cell::RefCell::new(None), __nm_t972e294bde716c03: std::cell::RefCell::new(None), __nm_t9aef515a71ebcb1c: std::cell::RefCell::new(None), __nm_tc7be4f57e20518bf: std::cell::RefCell::new(None), __nm_td2ebb6dbd31cf60f: std::cell::RefCell::new(None), __nm_tdec231c72b2bc2ad: std::cell::RefCell::new(None), __nm_ted2f4b9c24820c9a: std::cell::RefCell::new(None), k_strata_substrate_staged_abandon_plan_88d8b879_k628c81e4: std::cell::RefCell::new(None), k_strata_substrate_staged_abandon_plan_88d8b879_k7ac840ce: std::cell::RefCell::new(None), k_strata_substrate_staged_abandon_plan_88d8b879_ka279f0c9: std::cell::RefCell::new(None), k_strata_substrate_staged_abandon_plan_88d8b879_kc8c4a577: std::cell::RefCell::new(None), k_strata_substrate_staged_abandon_plan_88d8b879_u_k4051a9a2: std::cell::RefCell::new(None), k_strata_substrate_staged_abandon_plan_88d8b879_u_k663d5f6d: std::cell::RefCell::new(None), k_strata_substrate_staged_abandon_plan_88d8b879_u_k7bee0e1e: std::cell::RefCell::new(None), k_strata_substrate_staged_abandon_plan_88d8b879_u_kb8110d0a: std::cell::RefCell::new(None), k_strata_substrate_staged_refuse_while_sta_10fa760a_k06f57153: std::cell::RefCell::new(None), k_strata_substrate_staged_resume_7f00ea61_k0b561a0a: std::cell::RefCell::new(None), k_strata_substrate_staged_resume_7f00ea61_k362a4b74: std::cell::RefCell::new(None), k_strata_substrate_staged_resume_7f00ea61_kfda8686b: std::cell::RefCell::new(None), k_strata_substrate_staged_resume_7f00ea61_u_k1b95c7dd: std::cell::RefCell::new(None), k_strata_substrate_staged_resume_7f00ea61_u_k670ed050: std::cell::RefCell::new(None), k_strata_substrate_staged_resume_7f00ea61_u_kb6936a73: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_c0af4dd701c6e4102() -> Tstrata_substrate_staged_JobState { __NM_KS.with(|k| __nm_kget(&k.__nm_c0af4dd701c6e4102, || Tstrata_substrate_staged_JobState { v: Arc::new(__nm_Tstrata_substrate_staged_JobState::C0) })) }
#[inline]
fn __nm_c0e5e25a44e392996() -> Tstd_Option_85a400cc { __NM_KS.with(|k| __nm_kget(&k.__nm_c0e5e25a44e392996, || Tstd_Option_85a400cc { v: Arc::new(__nm_Tstd_Option_85a400cc::C0) })) }
#[inline]
fn __nm_c80391f55008301ea() -> Tstd_Option_dc91a3d8 { __NM_KS.with(|k| __nm_kget(&k.__nm_c80391f55008301ea, || Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) })) }
#[inline]
fn __nm_cbb0afbf75af479e5() -> Tstd_Option_a4ec3792 { __NM_KS.with(|k| __nm_kget(&k.__nm_cbb0afbf75af479e5, || Tstd_Option_a4ec3792 { v: Arc::new(__nm_Tstd_Option_a4ec3792::C0) })) }
#[inline]
fn __nm_t2553fbc59d76041a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2553fbc59d76041a, || Arc::new(String::from("role")))) }
#[inline]
fn __nm_t2ca1a004ef2d78f8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2ca1a004ef2d78f8, || Arc::new(String::from("role:")))) }
#[inline]
fn __nm_t371a8dc542e856b1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t371a8dc542e856b1, || Arc::new(String::from("TypeConstraintViolation { type_id: ")))) }
#[inline]
fn __nm_t3776096e9733584b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3776096e9733584b, || Arc::new(String::from("")))) }
#[inline]
fn __nm_t3f8e2626972f3221() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3f8e2626972f3221, || Arc::new(String::from("the staging role name: ")))) }
#[inline]
fn __nm_t40ff77023c77f9d1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t40ff77023c77f9d1, || Arc::new(String::from("the product id: ")))) }
#[inline]
fn __nm_t4cadd4b6db5830ae() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4cadd4b6db5830ae, || Arc::new(String::from("abandoned for a security upgrade under the pre-authorisation")))) }
#[inline]
fn __nm_t62c30d2fd3c6d0dd() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t62c30d2fd3c6d0dd, || Arc::new(String::from("the approval has already run out")))) }
#[inline]
fn __nm_t8488a049f9c039d3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8488a049f9c039d3, || Arc::new(String::from("a ")))) }
#[inline]
fn __nm_t972e294bde716c03() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t972e294bde716c03, || Arc::new(String::from("abandoned automatically after the approval period")))) }
#[inline]
fn __nm_t9aef515a71ebcb1c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9aef515a71ebcb1c, || Arc::new(String::from("the product ")))) }
#[inline]
fn __nm_tc7be4f57e20518bf() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc7be4f57e20518bf, || Arc::new(String::from("abandoning a staged upgrade needs an owner with step-up")))) }
#[inline]
fn __nm_td2ebb6dbd31cf60f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td2ebb6dbd31cf60f, || Arc::new(String::from("the job of ")))) }
#[inline]
fn __nm_tdec231c72b2bc2ad() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tdec231c72b2bc2ad, || Arc::new(String::from("resuming a staged upgrade needs an owner with step-up")))) }
#[inline]
fn __nm_ted2f4b9c24820c9a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ted2f4b9c24820c9a, || Arc::new(String::from("abandoned by ")))) }

