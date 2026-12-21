#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmv_rt::*;
use nmv_std::*;
use nmv_std_array::*;
use nmv_std_char_cyc_1::*;
use nmv_std_char_cyc_2::*;
use nmv_std_char_cyc_3::*;
use nmv_std_char_cyc_4::*;
use nmv_std_cmp::*;
use nmv_std_crypto::*;
use nmv_std_eq::*;
use nmv_std_f64::*;
use nmv_std_int::*;
use nmv_std_json::*;
use nmv_std_set::*;
use nmv_std_utf8::*;
use nmv_strata_fn::*;
use nmv_strata_kernel_activation::*;
use nmv_strata_kernel_agents_cyc_1::*;
use nmv_strata_kernel_agents_cyc_2::*;
use nmv_strata_kernel_agents_cyc_3::*;
use nmv_strata_kernel_agents_cyc_4::*;
use nmv_strata_kernel_aggregates::*;
use nmv_strata_kernel_append_only::*;
use nmv_strata_kernel_approvals::*;
use nmv_strata_kernel_automation::*;
use nmv_strata_kernel_blocks::*;
use nmv_strata_kernel_canon::*;
use nmv_strata_kernel_capabilities::*;
use nmv_strata_kernel_debug_cyc::*;
use nmv_strata_kernel_declared_types::*;
use nmv_strata_kernel_intent::*;
use nmv_strata_kernel_json::*;
use nmv_strata_kernel_ledger_chain::*;
use nmv_strata_kernel_ledger_policy::*;
use nmv_strata_kernel_limits::*;
use nmv_strata_kernel_model::*;
use nmv_strata_kernel_normalise::*;
use nmv_strata_kernel_products::*;
use nmv_strata_kernel_query_plan::*;
use nmv_strata_kernel_search::*;
use nmv_strata_kernel_segments::*;
use nmv_strata_kernel_state::*;
use nmv_strata_kernel_templates::*;
use nmv_strata_kernel_types::*;
use nmv_strata_kernel_ui::*;
use nmv_strata_kernel_world::*;
use nmv_strata_types_1::*;
use nmv_strata_types_2::*;
use nmv_strata_verification_lean_diff_Op::*;
use nmv_strata_verification_lean_diff_cyc_1::*;

#[derive(Clone)]
pub struct Tstd_Tuple2_2679c202 {
pub f_0: Arc<Vec<Arc<String>>>,
pub f_1: Tstrata_verification_lean_Lcg,
}

impl Tstd_Tuple2_2679c202 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_2679c202 { f_0: Arc::new(Vec::new()), f_1: Tstrata_verification_lean_Lcg { f_0: 0u64 } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_3c389b07 {
pub f_0: Big,
pub f_1: Tstrata_verification_lean_Lcg,
}

impl Tstd_Tuple2_3c389b07 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_3c389b07 { f_0: Big::default(), f_1: Tstrata_verification_lean_Lcg { f_0: 0u64 } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_4d246892 {
pub f_0: u64,
pub f_1: Tstrata_verification_lean_Lcg,
}

impl Tstd_Tuple2_4d246892 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_4d246892 { f_0: 0u64, f_1: Tstrata_verification_lean_Lcg { f_0: 0u64 } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_66602d5b {
pub f_0: Arc<String>,
pub f_1: Tstrata_verification_lean_ScenarioStream,
}

impl Tstd_Tuple2_66602d5b {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_66602d5b { f_0: Arc::new(String::new()), f_1: Tstrata_verification_lean_ScenarioStream { f_0: Tstrata_verification_lean_Lcg { f_0: 0u64 }, f_1: Big::default(), f_2: 0u64, f_3: Tstrata_verification_lean_Generator { v: Arc::new(__nm_Tstrata_verification_lean_Generator::C0) } } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_66af64d6 {
pub f_0: Arc<String>,
pub f_1: Tstrata_verification_lean_Lcg,
}

impl Tstd_Tuple2_66af64d6 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_66af64d6 { f_0: Arc::new(String::new()), f_1: Tstrata_verification_lean_Lcg { f_0: 0u64 } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_6d9f6a0b {
pub f_0: Tstrata_verification_lean_Lcg,
pub f_1: Arc<String>,
}

impl Tstd_Tuple2_6d9f6a0b {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_6d9f6a0b { f_0: Tstrata_verification_lean_Lcg { f_0: 0u64 }, f_1: Arc::new(String::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_f6d9fba0 {
pub f_0: u8,
pub f_1: Tstrata_verification_lean_Lcg,
}

impl Tstd_Tuple2_f6d9fba0 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_f6d9fba0 { f_0: 0u8, f_1: Tstrata_verification_lean_Lcg { f_0: 0u64 } } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_verification_lean_Generator {
C0,
C1,
}
#[derive(Clone)]
pub struct Tstrata_verification_lean_Generator { pub v: Arc<__nm_Tstrata_verification_lean_Generator> }

impl Tstrata_verification_lean_Generator {
#[inline(never)]
pub fn __nm_zero() -> Self { __nm_c70108f0f55c15855() }
}

#[derive(Clone)]
pub struct Tstrata_verification_lean_Lcg {
pub f_0: u64,
}

impl Tstrata_verification_lean_Lcg {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_verification_lean_Lcg { f_0: 0u64 } }
}

#[derive(Clone)]
pub struct Tstrata_verification_lean_ScenarioStream {
pub f_0: Tstrata_verification_lean_Lcg,
pub f_1: Big,
pub f_2: u64,
pub f_3: Tstrata_verification_lean_Generator,
}

impl Tstrata_verification_lean_ScenarioStream {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_verification_lean_ScenarioStream { f_0: Tstrata_verification_lean_Lcg { f_0: 0u64 }, f_1: Big::default(), f_2: 0u64, f_3: Tstrata_verification_lean_Generator { v: Arc::new(__nm_Tstrata_verification_lean_Generator::C0) } } }
}

pub fn k_strata_verification_lean_Lcg_below_48a167a6_u(mut a0: Tstrata_verification_lean_Lcg, mut a1: u64) -> Tstd_Tuple2_4d246892 {
let mut t_0: u64;
let mut x_1: u64;
let mut x_2: u64;
let mut t_3: u64;
let mut t_4: Tstrata_verification_lean_Lcg;
t_0 = (a0.f_0).wrapping_mul(6364136223846793005u64);
x_1 = (t_0).wrapping_add(1442695040888963407u64);
if ((((33u64) >= (64u64)) as u8)) != 0 {
__nm_fail("strata.verification.lean.Lcg.below", &*{"shift amount out of range"});
} else {
}
x_2 = (x_1).wrapping_shr((33u64) as u32);
if ((((a1) == (0u64)) as u8)) != 0 {
__nm_fail("strata.verification.lean.Lcg.below", &*{"division by zero"});
} else {
}
t_3 = ((x_2) % (a1));
t_4 = Tstrata_verification_lean_Lcg { f_0: x_1 };
return Tstd_Tuple2_4d246892 { f_0: t_3, f_1: t_4 };
}

pub fn k_strata_verification_lean_Lcg_pick_65d4f4b8_u(mut a0: Tstrata_verification_lean_Lcg, mut a1: Arc<Vec<Arc<String>>>) -> Tstd_Tuple2_66af64d6 {
let mut t_0: Big;
let mut t_1: u64;
let mut t_2: Tstd_Tuple2_4d246892;
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: Arc<String>;
t_0 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_0.clone())))) != 0 {
__nm_fail("strata.verification.lean.Lcg.pick", &*{"u64 out of range"});
} else {
}
t_1 = ((__nm_btos(t_0)) as u64);
t_2 = k_strata_verification_lean_Lcg_below_48a167a6_u(a0, t_1);
t_3 = __nm_bofu(((t_2.f_0) as u128));
t_4 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_3.clone(), Big::S(0i64))) | (__nm_ble(t_4, t_3.clone())))) != 0 {
__nm_fail("strata.verification.lean.Lcg.pick", &*{"array: out of bounds"});
} else {
}
t_5 = {a1}[__nm_ix(((__nm_btos(t_3)) as u64))].clone();
return Tstd_Tuple2_66af64d6 { f_0: t_5, f_1: t_2.f_1 };
}

pub fn k_strata_verification_lean_RESERVED_FROM_4eef60dc(mut a0: u8) -> u64 {
return 1000000u64;
}

pub fn k_strata_verification_lean_ScenarioStream__1c8a4591(mut a0: u64) -> Tstrata_verification_lean_ScenarioStream {
let mut t_0: Tstrata_verification_lean_Generator;
t_0 = __nm_c70108f0f55c15855();
return k_strata_verification_lean_ScenarioStream__9dd966ad_u(a0, t_0);
}

pub fn k_strata_verification_lean_ScenarioStream__33050b82_u(mut a0: Tstrata_verification_lean_ScenarioStream, mut a1: Big) -> Tstd_Tuple2_66602d5b {
let mut x_0: Big;
let mut t_1: Arc<Vec<Big>>;
let mut t_2: Tstd_Tuple2_6d9f6a0b;
let mut t_3: Tstd_Tuple2_6d9f6a0b;
let mut t_5: u64;
let mut t_6: u64;
let mut t_10: Tstrata_verification_lean_ScenarioStream;
x_0 = __nm_badd(a0.f_1.clone(), a1);
t_1 = k_std_array_range_b5e8a0dd_u(a0.f_1, x_0.clone());
t_2 = Tstd_Tuple2_6d9f6a0b { f_0: a0.f_0, f_1: __nm_t3776096e9733584b() };
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.verification.lean.ScenarioStream.batch");
let mut t_4: Big;
let mut r_9: Tstd_Tuple2_6d9f6a0b;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
{ let __nm_s = a0.f_3.clone();
match &*__nm_s.v {
__nm_Tstrata_verification_lean_Generator::C0 => {
r_9 = k_strata_verification_lean_write_scenario_08f568bd_u(t_3.f_0, t_4, t_3.f_1);
}
__nm_Tstrata_verification_lean_Generator::C1 => {
let mut t_8: Arc<String>;
t_8 = k_strata_verification_lean_write_full_scen_330aa8b4_u(a0.f_2.clone(), t_4, t_3.f_1);
r_9 = Tstd_Tuple2_6d9f6a0b { f_0: t_3.f_0, f_1: t_8 };
}
_ => {
__nm_trap();
}
}
}
t_3 = r_9;
t_5 = (t_5).wrapping_add(1u64);
}
t_10 = Tstrata_verification_lean_ScenarioStream { f_0: t_3.f_0, f_1: x_0, f_2: a0.f_2, f_3: a0.f_3 };
return Tstd_Tuple2_66602d5b { f_0: t_3.f_1, f_1: t_10 };
}

pub fn k_strata_verification_lean_ScenarioStream__9dd966ad_u(mut a0: u64, mut a1: Tstrata_verification_lean_Generator) -> Tstrata_verification_lean_ScenarioStream {
let mut t_0: Tstrata_verification_lean_Lcg;
let mut t_1: Big;
t_0 = Tstrata_verification_lean_Lcg { f_0: a0 };
t_1 = Big::S(0i64);
return Tstrata_verification_lean_ScenarioStream { f_0: t_0, f_1: t_1, f_2: a0, f_3: a1 };
}

pub fn k_strata_verification_lean_field_def_0dfa2c22_u(mut a0: u64, mut a1: u8) -> Tstrata_types_FieldDef {
let mut t_0: Tstrata_types_FieldId;
let mut t_1: Big;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Tstrata_types_FieldType;
let mut t_5: u8;
let mut t_6: Tstd_Option_28e54c83;
let mut t_7: Tstd_Option_28e54c83;
let mut t_8: Tstd_Option_d492c3dc;
let mut t_9: Tstd_Option_256324a5;
let mut t_10: Tstd_Option_28e54c83;
t_0 = k_strata_verification_lean_field_id_86ce08b0(a0);
t_1 = __nm_bofu(((a0) as u128));
t_2 = __nm_bdec(t_1);
t_3 = __nm_cat(__nm_tce0661039c591c44(), &*{t_2});
t_4 = k_strata_verification_lean_field_type_374e3816(a0);
t_5 = (((a0) == (10u64)) as u8);
t_6 = k_strata_verification_lean_item_default_38cdd556(a0);
t_7 = k_strata_verification_lean_item_read_d576ef0b(a0);
t_8 = __nm_cc5c4fd67eee07975();
t_9 = __nm_c0c70941ebc9111a9();
t_10 = __nm_c1cb97e7aea4839a7();
return Tstrata_types_FieldDef { f_0: t_0, f_1: t_3, f_2: t_4, f_3: a1, f_4: t_5, f_5: t_6, f_6: t_7, f_7: t_8, f_8: t_9, f_9: t_10 };
}

pub fn k_strata_verification_lean_field_id_86ce08b0(mut a0: u64) -> Tstrata_types_FieldId {
let mut t_0: u8;
let mut r_5: Arc<String>;
let mut t_6: Tstrata_types_Result_b389dc1d;
let mut r_10: Tstrata_types_FieldId;
t_0 = (((a0) < (10u64)) as u8);
if (t_0) != 0 {
let mut t_1: Big;
let mut t_2: Arc<String>;
t_1 = __nm_bofu(((a0) as u128));
t_2 = __nm_bdec(t_1);
r_5 = __nm_cat(__nm_t12bffdeca6f64f57(), &*{t_2});
} else {
let mut t_3: Big;
let mut t_4: Arc<String>;
t_3 = __nm_bofu(((a0) as u128));
t_4 = __nm_bdec(t_3);
r_5 = __nm_cat(__nm_tce0661039c591c44(), &*{t_4});
}
t_6 = k_strata_kernel_model_FieldId_new_e8fb91f0(r_5);
{ let __nm_s = t_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
let mut v_7: Tstrata_types_FieldId;
v_7 = __f0;
r_10 = v_7;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
let mut r_9: Tstrata_types_FieldId;
__nm_fail("strata.verification.lean.field_id", &*{"fixture identifiers are valid"});
r_10 = r_9;
}
_ => {
__nm_trap();
}
}
}
return r_10;
}

pub fn k_strata_verification_lean_field_tokens_0bd5f7df(mut a0: Tstrata_verification_lean_Lcg) -> Tstd_Tuple2_66af64d6 {
let mut t_0: Arc<Vec<u64>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_2: Tstd_Tuple2_2679c202;
let mut t_3: Tstd_Tuple2_2679c202;
let mut t_5: u64;
let mut t_6: u64;
let mut t_22: Tstd_Tuple2_4d246892;
let mut t_23: u8;
let mut r_24: Arc<Vec<Arc<String>>>;
let mut x_25: Arc<Vec<Arc<String>>>;
let mut t_26: Tstd_Option_ac72a09a;
let mut t_27: Tstd_Option_ac72a09a;
let mut t_29: u64;
let mut t_30: u64;
let mut r_37: Arc<String>;
t_0 = k_strata_verification_lean_field_tokens_0bd5f7df_k9fc2e7dd();
t_1 = k_strata_verification_lean_field_tokens_0bd5f7df_k39fe4f6d();
t_2 = Tstd_Tuple2_2679c202 { f_0: t_1, f_1: a0 };
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_0.len() as u64);
'l_L_7: loop {
__nm_tick("strata.verification.lean.field_tokens");
let mut t_4: u64;
let mut t_8: u8;
let mut r_14: Tstd_Tuple2_f6d9fba0;
let mut r_21: Tstd_Tuple2_2679c202;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_0[__nm_ix(t_5)].clone();
t_8 = (((t_4) == (1u64)) as u8);
if (t_8) != 0 {
let mut t_9: Tstd_Tuple2_4d246892;
let mut t_10: u8;
let mut t_11: u8;
t_9 = k_strata_verification_lean_Lcg_below_48a167a6_u(t_3.f_1, 8u64);
t_10 = (((t_9.f_0) == (0u64)) as u8);
t_11 = ((t_10) ^ (1u8));
r_14 = Tstd_Tuple2_f6d9fba0 { f_0: t_11, f_1: t_9.f_1 };
} else {
let mut t_12: Tstd_Tuple2_4d246892;
let mut t_13: u8;
t_12 = k_strata_verification_lean_Lcg_below_48a167a6_u(t_3.f_1, 2u64);
t_13 = (((t_12.f_0) == (0u64)) as u8);
r_14 = Tstd_Tuple2_f6d9fba0 { f_0: t_13, f_1: t_12.f_1 };
}
if (r_14.f_0) != 0 {
let mut t_15: Tstd_Tuple2_66af64d6;
let mut t_16: Big;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<Vec<Arc<String>>>;
t_15 = k_strata_verification_lean_value_token_911cc50d_u(r_14.f_1, t_4);
t_16 = __nm_bofu(((t_4) as u128));
t_17 = __nm_bdec(t_16);
t_18 = __nm_cat(t_17, &*{"="});
t_19 = __nm_cat(t_18, &*{t_15.f_0});
t_20 = { let mut __t = t_3.f_0; let __v = t_19; __nm_push("strata.verification.lean.field_tokens", &mut __t, __v); __t };
r_21 = Tstd_Tuple2_2679c202 { f_0: t_20, f_1: t_15.f_1 };
} else {
r_21 = Tstd_Tuple2_2679c202 { f_0: t_3.f_0, f_1: r_14.f_1 };
}
t_3 = r_21;
t_5 = (t_5).wrapping_add(1u64);
}
t_22 = k_strata_verification_lean_Lcg_below_48a167a6_u(t_3.f_1, 25u64);
t_23 = (((t_22.f_0) == (0u64)) as u8);
if (t_23) != 0 {
r_24 = { let mut __t = t_3.f_0; let __v = __nm_t818ad3f79d055f46(); __nm_push("strata.verification.lean.field_tokens", &mut __t, __v); __t };
} else {
r_24 = t_3.f_0;
}
x_25 = r_24;
t_26 = __nm_ce976b50b3a22bcf2();
t_27 = t_26;
t_29 = 0u64;
t_30 = (x_25.len() as u64);
'l_L_31: loop {
__nm_tick("strata.verification.lean.field_tokens");
let mut t_28: Arc<String>;
let mut r_35: Tstd_Option_ac72a09a;
if ((((t_29) >= (t_30)) as u8)) != 0 {
break 'l_L_31;
} else {
}
t_28 = x_25[__nm_ix(t_29)].clone();
{ let __nm_s = t_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_35 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_28)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_32: Arc<String>;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
v_32 = __f0;
t_33 = __nm_cat(v_32, &*{" "});
t_34 = __nm_cat(t_33, &*{t_28});
r_35 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_34)) };
}
_ => {
__nm_trap();
}
}
}
t_27 = r_35;
t_29 = (t_29).wrapping_add(1u64);
}
{ let __nm_s = t_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_37 = __nm_t3776096e9733584b();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_36: Arc<String>;
v_36 = __f0;
r_37 = v_36;
}
_ => {
__nm_trap();
}
}
}
return Tstd_Tuple2_66af64d6 { f_0: r_37, f_1: t_22.f_1 };
}

fn k_strata_verification_lean_field_tokens_0bd5f7df_k39fe4f6d__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_verification_lean_field_tokens_0bd5f7df_k39fe4f6d() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_field_tokens_0bd5f7df_k39fe4f6d, k_strata_verification_lean_field_tokens_0bd5f7df_k39fe4f6d__nm_init)) }

fn k_strata_verification_lean_field_tokens_0bd5f7df_k9fc2e7dd__nm_init() -> Arc<Vec<u64>> {
let mut t_0: Arc<Vec<u64>>;
let mut t_1: Arc<Vec<u64>>;
let mut t_2: Arc<Vec<u64>>;
t_0 = Arc::new(Vec::<u64>::new());
t_1 = { let mut __t = t_0; let __v = 1u64; __nm_push("strata.verification.lean.field_tokens", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = 2u64; __nm_push("strata.verification.lean.field_tokens", &mut __t, __v); __t };
return { let mut __t = t_2; let __v = 3u64; __nm_push("strata.verification.lean.field_tokens", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_field_tokens_0bd5f7df_k9fc2e7dd() -> Arc<Vec<u64>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_field_tokens_0bd5f7df_k9fc2e7dd, k_strata_verification_lean_field_tokens_0bd5f7df_k9fc2e7dd__nm_init)) }

pub fn k_strata_verification_lean_field_type_374e3816(mut a0: u64) -> Tstrata_types_FieldType {
let mut t_0: u8;
let mut r_39: Tstrata_types_FieldType;
t_0 = (((a0) == (11u64)) as u8);
if (t_0) != 0 {
let mut t_1: Tstrata_types_ObjectTypeId;
let mut t_2: Tstrata_types_OnDelete;
t_1 = k_strata_verification_lean_part_4e1f474d(0u8);
t_2 = __nm_c01f06a80c7df4636();
r_39 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C4(t_1, t_2)) };
} else {
let mut t_3: u8;
let mut r_38: Tstrata_types_FieldType;
t_3 = (((a0) == (12u64)) as u8);
if (t_3) != 0 {
let mut t_4: Tstrata_types_ObjectTypeId;
let mut t_5: Tstrata_types_OnDelete;
t_4 = k_strata_verification_lean_part_4e1f474d(0u8);
t_5 = __nm_c9d6c6506b0844b39();
r_38 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C4(t_4, t_5)) };
} else {
let mut t_6: u8;
let mut r_37: Tstrata_types_FieldType;
t_6 = (((a0) == (0u64)) as u8);
if (t_6) != 0 {
let mut t_7: Tstrata_types_ObjectTypeId;
let mut t_8: Tstrata_types_OnDelete;
let mut t_9: Tstrata_types_FieldType;
t_7 = k_strata_verification_lean_item_b13d8266(0u8);
t_8 = __nm_c01f06a80c7df4636();
t_9 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C4(t_7, t_8)) };
r_37 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C5(t_9)) };
} else {
let mut t_10: u8;
let mut r_36: Tstrata_types_FieldType;
t_10 = (((a0) == (1u64)) as u8);
if (t_10) != 0 {
r_36 = __nm_c96f629b3518b08f7();
} else {
let mut t_11: u8;
let mut t_12: u8;
let mut t_13: u8;
let mut r_35: Tstrata_types_FieldType;
t_11 = (((a0) == (2u64)) as u8);
t_12 = (((a0) == (6u64)) as u8);
t_13 = ((t_11) | (t_12));
if (t_13) != 0 {
r_35 = __nm_c17caf4bfbb899dae();
} else {
let mut t_14: u8;
let mut r_34: Tstrata_types_FieldType;
t_14 = (((a0) == (3u64)) as u8);
if (t_14) != 0 {
r_34 = __nm_c538cb636b2cb926f();
} else {
let mut t_15: u8;
let mut r_33: Tstrata_types_FieldType;
t_15 = (((a0) == (4u64)) as u8);
if (t_15) != 0 {
let mut t_16: Tstrata_types_ObjectTypeId;
let mut t_17: Tstrata_types_OnDelete;
t_16 = k_strata_verification_lean_item_b13d8266(0u8);
t_17 = __nm_c9d6c6506b0844b39();
r_33 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C4(t_16, t_17)) };
} else {
let mut t_18: u8;
let mut r_32: Tstrata_types_FieldType;
t_18 = (((a0) == (5u64)) as u8);
if (t_18) != 0 {
let mut t_19: Tstrata_types_ObjectTypeId;
let mut t_20: Tstrata_types_OnDelete;
t_19 = k_strata_verification_lean_item_b13d8266(0u8);
t_20 = __nm_c01f06a80c7df4636();
r_32 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C4(t_19, t_20)) };
} else {
let mut t_21: u8;
let mut r_31: Tstrata_types_FieldType;
t_21 = (((a0) == (7u64)) as u8);
if (t_21) != 0 {
r_31 = k_strata_verification_lean_field_type_374e3816_kcbd47d13();
} else {
let mut t_22: u8;
let mut r_30: Tstrata_types_FieldType;
t_22 = (((a0) == (8u64)) as u8);
if (t_22) != 0 {
let mut t_23: Tstrata_types_ObjectTypeId;
let mut t_24: Tstrata_types_OnDelete;
let mut t_25: Tstrata_types_FieldType;
t_23 = k_strata_verification_lean_item_b13d8266(0u8);
t_24 = __nm_c9d6c6506b0844b39();
t_25 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C4(t_23, t_24)) };
r_30 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C5(t_25)) };
} else {
let mut t_26: u8;
let mut r_29: Tstrata_types_FieldType;
t_26 = (((a0) == (9u64)) as u8);
if (t_26) != 0 {
r_29 = __nm_c96f629b3518b08f7();
} else {
let mut t_27: u8;
let mut r_28: Tstrata_types_FieldType;
t_27 = (((a0) == (10u64)) as u8);
if (t_27) != 0 {
r_28 = __nm_c96f629b3518b08f7();
} else {
r_28 = __nm_c538cb636b2cb926f();
}
r_29 = r_28;
}
r_30 = r_29;
}
r_31 = r_30;
}
r_32 = r_31;
}
r_33 = r_32;
}
r_34 = r_33;
}
r_35 = r_34;
}
r_36 = r_35;
}
r_37 = r_36;
}
r_38 = r_37;
}
r_39 = r_38;
}
return r_39;
}

fn k_strata_verification_lean_field_type_374e3816_kcbd47d13__nm_init() -> Tstrata_types_FieldType {
let mut t_0: Tstrata_types_FieldType;
t_0 = __nm_c96f629b3518b08f7();
return Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C5(t_0)) };
}

pub fn k_strata_verification_lean_field_type_374e3816_kcbd47d13() -> Tstrata_types_FieldType { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_field_type_374e3816_kcbd47d13, k_strata_verification_lean_field_type_374e3816_kcbd47d13__nm_init)) }

pub fn k_strata_verification_lean_fixture_automat_22d1aad7_u(mut a0: u64, mut a1: u64, mut a2: Arc<Vec<u64>>, mut a3: Tstd_Option_28e54c83, mut a4: Tstd_Option_7689685b) -> Tstrata_types_AutomationDef {
let mut t_0: Big;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Tstrata_types_Result_0b321b9f;
let mut r_7: Tstrata_types_WorkflowId;
let mut x_8: Tstrata_types_WorkflowId;
let mut t_9: Tstrata_types_Result_d19aec26;
let mut r_13: Tstrata_types_StepName;
let mut x_14: Tstrata_types_StepName;
let mut t_15: Big;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_20: Arc<dyn Fn(u64) -> Tstrata_types_RoleId>;
let mut t_21: Arc<Vec<Tstrata_types_RoleId>>;
let mut t_22: u64;
let mut t_23: u64;
let mut t_25: Tstd_Set_a4e5261e;
let mut t_26: Tstrata_types_RunAs;
let mut t_27: Tstrata_types_AutomationStep;
let mut t_28: Tstd_Option_aee9d329;
let mut t_29: Tstd_Option_8bec8ae4;
let mut t_30: Tstd_Option_a74aeb0f;
let mut t_31: Tstd_Option_aee9d329;
let mut t_32: Tstrata_types_AutomationStepDef;
let mut t_33: Tstd_Map_24ea284f;
let mut t_34: Tstrata_types_PrincipalId;
let mut t_35: Tstd_Option_1e1b3699;
let mut t_36: Tstd_Option_b2614e51;
let mut t_37: Tstd_Option_9106fc70;
t_0 = __nm_bofu(((a0) as u128));
t_1 = __nm_bdec(t_0);
t_2 = __nm_cat(__nm_ta5db6b756309302f(), &*{t_1});
t_3 = k_strata_kernel_model_WorkflowId_new_3c628c64(t_2);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0b321b9f::C0(__f0) => {
let mut v_4: Tstrata_types_WorkflowId;
v_4 = __f0;
r_7 = v_4;
}
__nm_Tstrata_types_Result_0b321b9f::C1(__f0) => {
let mut r_6: Tstrata_types_WorkflowId;
__nm_fail("strata.verification.lean.fixture_automation", &*{"the automation id is valid"});
r_7 = r_6;
}
_ => {
__nm_trap();
}
}
}
x_8 = r_7;
t_9 = k_strata_kernel_model_StepName_new_c7430468(__nm_t23aeb759f9047d7d());
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d19aec26::C0(__f0) => {
let mut v_10: Tstrata_types_StepName;
v_10 = __f0;
r_13 = v_10;
}
__nm_Tstrata_types_Result_d19aec26::C1(__f0) => {
let mut r_12: Tstrata_types_StepName;
__nm_fail("strata.verification.lean.fixture_automation", &*{"the step name is valid"});
r_13 = r_12;
}
_ => {
__nm_trap();
}
}
}
x_14 = r_13;
t_15 = __nm_bofu(((a0) as u128));
t_16 = __nm_bdec(t_15);
t_17 = __nm_cat(__nm_t1a93fad4f08a1429(), &*{t_16});
t_18 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_20 = { (Arc::new(move |_a0: u64| -> Tstrata_types_RoleId { k_strata_verification_lean_fixture_automat_22d1aad7_u_l_19(_a0) }) as Arc<dyn Fn(u64) -> Tstrata_types_RoleId>) };
t_21 = Arc::new(Vec::<Tstrata_types_RoleId>::new());
t_22 = 0u64;
t_23 = (a2.len() as u64);
'l_L_24: loop {
__nm_tick("strata.verification.lean.fixture_automation");
if ((((t_22) >= (t_23)) as u8)) != 0 {
break 'l_L_24;
} else {
}
{ let __v = (&*(t_20.clone()))(a2[__nm_ix(t_22)].clone()); __nm_push("strata.verification.lean.fixture_automation", &mut t_21, __v); }
t_22 = (t_22).wrapping_add(1u64);
}
t_25 = k_std_set_of_array_d69bd383_u(t_18, t_21);
t_26 = Tstrata_types_RunAs { f_0: t_25 };
t_27 = __nm_cb871fc21db11017d();
t_28 = __nm_c901a544a98bfa5b2();
t_29 = __nm_cb4ac2cb344b8d942();
t_30 = __nm_cc819b355bafe4504();
t_31 = __nm_c901a544a98bfa5b2();
t_32 = Tstrata_types_AutomationStepDef { f_0: t_27, f_1: t_28, f_2: t_29, f_3: t_30, f_4: t_31 };
t_33 = k_std_map_singleton_cafe3af6_u(x_14.clone(), t_32);
t_34 = k_strata_verification_lean_principal_id_757ee9eb(a1);
t_35 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(t_34)) };
t_36 = __nm_c1fc3093bbf8bbf02();
t_37 = __nm_cc43cd3152c0146d5();
return Tstrata_types_AutomationDef { f_0: x_8, f_1: t_17, f_2: t_26, f_3: a3, f_4: x_14, f_5: t_33, f_6: t_35, f_7: t_36, f_8: t_37, f_9: a4 };
}

pub fn k_strata_verification_lean_fixture_automat_22d1aad7_u_l_19(mut a0: u64) -> Tstrata_types_RoleId {
return k_strata_verification_lean_role_id_4f85ac18(a0);
}

pub fn k_strata_verification_lean_fixture_automat_5fd7ab3b(mut a0: u64) -> Arc<Vec<Tstrata_types_SchemaChange>> {
let mut t_0: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_1: Arc<Vec<u64>>;
let mut t_2: Tstd_Option_28e54c83;
let mut t_3: Tstd_Option_7689685b;
let mut t_4: Tstrata_types_AutomationDef;
let mut t_5: Tstrata_types_SchemaChange;
let mut t_6: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_7: Arc<Vec<u64>>;
let mut t_8: Tstd_Option_28e54c83;
let mut t_9: Tstd_Option_7689685b;
let mut t_10: Tstrata_types_AutomationDef;
let mut t_11: Tstrata_types_SchemaChange;
let mut t_12: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_13: Arc<Vec<u64>>;
let mut t_14: Tstd_Option_28e54c83;
let mut t_15: Tstd_Option_7689685b;
let mut t_16: Tstrata_types_AutomationDef;
let mut t_17: Tstrata_types_SchemaChange;
let mut t_18: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_19: Arc<Vec<u64>>;
let mut t_20: Tstd_Option_28e54c83;
let mut t_21: Tstd_Option_7689685b;
let mut t_22: Tstrata_types_AutomationDef;
let mut t_23: Tstrata_types_SchemaChange;
let mut t_24: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_25: Arc<Vec<u64>>;
let mut t_26: Tstd_Option_28e54c83;
let mut t_27: Tstd_Option_7689685b;
let mut t_28: Tstrata_types_AutomationDef;
let mut t_29: Tstrata_types_SchemaChange;
t_0 = k_strata_verification_lean_fixture_automat_5fd7ab3b_ka6dd2130();
t_1 = k_strata_verification_lean_fixture_automat_5fd7ab3b_k2a86a5be();
t_2 = __nm_c1cb97e7aea4839a7();
t_3 = __nm_c04b7aa6365dbd676();
t_4 = k_strata_verification_lean_fixture_automat_22d1aad7_u(1u64, a0, t_1, t_2, t_3);
t_5 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C18(t_4)) };
t_6 = { let mut __t = t_0; let __v = t_5; __nm_push("strata.verification.lean.fixture_automation_changes", &mut __t, __v); __t };
t_7 = k_strata_verification_lean_fixture_automat_5fd7ab3b_k1f40de96();
t_8 = k_strata_verification_lean_fixture_automat_5fd7ab3b_kdab0de64();
t_9 = __nm_c04b7aa6365dbd676();
t_10 = k_strata_verification_lean_fixture_automat_22d1aad7_u(2u64, a0, t_7, t_8, t_9);
t_11 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C18(t_10)) };
t_12 = { let mut __t = t_6; let __v = t_11; __nm_push("strata.verification.lean.fixture_automation_changes", &mut __t, __v); __t };
t_13 = k_strata_verification_lean_fixture_automat_5fd7ab3b_k1f40de96();
t_14 = k_strata_verification_lean_fixture_automat_5fd7ab3b_k42cb0b66();
t_15 = __nm_c04b7aa6365dbd676();
t_16 = k_strata_verification_lean_fixture_automat_22d1aad7_u(3u64, a0, t_13, t_14, t_15);
t_17 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C18(t_16)) };
t_18 = { let mut __t = t_12; let __v = t_17; __nm_push("strata.verification.lean.fixture_automation_changes", &mut __t, __v); __t };
t_19 = k_strata_verification_lean_fixture_automat_5fd7ab3b_k2a86a5be();
t_20 = __nm_c1cb97e7aea4839a7();
t_21 = k_strata_verification_lean_fixture_automat_5fd7ab3b_kf2594173();
t_22 = k_strata_verification_lean_fixture_automat_22d1aad7_u(4u64, a0, t_19, t_20, t_21);
t_23 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C18(t_22)) };
t_24 = { let mut __t = t_18; let __v = t_23; __nm_push("strata.verification.lean.fixture_automation_changes", &mut __t, __v); __t };
t_25 = k_strata_verification_lean_fixture_automat_5fd7ab3b_k42605a99();
t_26 = __nm_c1cb97e7aea4839a7();
t_27 = __nm_c04b7aa6365dbd676();
t_28 = k_strata_verification_lean_fixture_automat_22d1aad7_u(5u64, a0, t_25, t_26, t_27);
t_29 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C18(t_28)) };
return { let mut __t = t_24; let __v = t_29; __nm_push("strata.verification.lean.fixture_automation_changes", &mut __t, __v); __t };
}

fn k_strata_verification_lean_fixture_automat_5fd7ab3b_k1f40de96__nm_init() -> Arc<Vec<u64>> {
let mut t_0: Arc<Vec<u64>>;
t_0 = Arc::new(Vec::<u64>::new());
return { let mut __t = t_0; let __v = 2u64; __nm_push("strata.verification.lean.fixture_automation_changes", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_automat_5fd7ab3b_k1f40de96() -> Arc<Vec<u64>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_automat_5fd7ab3b_k1f40de96, k_strata_verification_lean_fixture_automat_5fd7ab3b_k1f40de96__nm_init)) }

fn k_strata_verification_lean_fixture_automat_5fd7ab3b_k2a86a5be__nm_init() -> Arc<Vec<u64>> {
let mut t_0: Arc<Vec<u64>>;
t_0 = Arc::new(Vec::<u64>::new());
return { let mut __t = t_0; let __v = 3u64; __nm_push("strata.verification.lean.fixture_automation_changes", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_automat_5fd7ab3b_k2a86a5be() -> Arc<Vec<u64>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_automat_5fd7ab3b_k2a86a5be, k_strata_verification_lean_fixture_automat_5fd7ab3b_k2a86a5be__nm_init)) }

fn k_strata_verification_lean_fixture_automat_5fd7ab3b_k42605a99__nm_init() -> Arc<Vec<u64>> {
let mut t_0: Arc<Vec<u64>>;
t_0 = Arc::new(Vec::<u64>::new());
return { let mut __t = t_0; let __v = 0u64; __nm_push("strata.verification.lean.fixture_automation_changes", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_automat_5fd7ab3b_k42605a99() -> Arc<Vec<u64>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_automat_5fd7ab3b_k42605a99, k_strata_verification_lean_fixture_automat_5fd7ab3b_k42605a99__nm_init)) }

fn k_strata_verification_lean_fixture_automat_5fd7ab3b_k42cb0b66__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_Expr;
t_0 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(__nm_tff36f26fe0d22cf1())) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_0)) };
}

pub fn k_strata_verification_lean_fixture_automat_5fd7ab3b_k42cb0b66() -> Tstd_Option_28e54c83 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_automat_5fd7ab3b_k42cb0b66, k_strata_verification_lean_fixture_automat_5fd7ab3b_k42cb0b66__nm_init)) }

fn k_strata_verification_lean_fixture_automat_5fd7ab3b_ka6dd2130__nm_init() -> Arc<Vec<Tstrata_types_SchemaChange>> {
return Arc::new(Vec::<Tstrata_types_SchemaChange>::new());
}

pub fn k_strata_verification_lean_fixture_automat_5fd7ab3b_ka6dd2130() -> Arc<Vec<Tstrata_types_SchemaChange>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_automat_5fd7ab3b_ka6dd2130, k_strata_verification_lean_fixture_automat_5fd7ab3b_ka6dd2130__nm_init)) }

fn k_strata_verification_lean_fixture_automat_5fd7ab3b_kdab0de64__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_Expr;
t_0 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(__nm_t96f984919dbd5782())) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_0)) };
}

pub fn k_strata_verification_lean_fixture_automat_5fd7ab3b_kdab0de64() -> Tstd_Option_28e54c83 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_automat_5fd7ab3b_kdab0de64, k_strata_verification_lean_fixture_automat_5fd7ab3b_kdab0de64__nm_init)) }

fn k_strata_verification_lean_fixture_automat_5fd7ab3b_kf2594173__nm_init() -> Tstd_Option_7689685b {
let mut t_0: Tstrata_types_AutomationState;
t_0 = __nm_c088cc12bc31cacb4();
return Tstd_Option_7689685b { v: Arc::new(__nm_Tstd_Option_7689685b::C1(t_0)) };
}

pub fn k_strata_verification_lean_fixture_automat_5fd7ab3b_kf2594173() -> Tstd_Option_7689685b { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_automat_5fd7ab3b_kf2594173, k_strata_verification_lean_fixture_automat_5fd7ab3b_kf2594173__nm_init)) }

pub fn k_strata_verification_lean_fixture_ledger__ad27ffa4(mut a0: u8) -> Tstrata_types_LedgerDeclarations {
let mut t_0: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>;
let mut t_1: Arc<Vec<Tstd_Tuple2_6b78a7a0>>;
let mut t_2: Tstrata_types_LedgerUnit;
let mut t_3: Tstrata_types_LedgerUnit;
let mut t_4: Tstd_Option_28ed1865;
let mut t_5: Tstd_Option_eb0c804e;
let mut t_6: Tstrata_types_LedgerUnitDecl;
let mut t_7: Tstd_Tuple2_6b78a7a0;
let mut t_8: Arc<Vec<Tstd_Tuple2_6b78a7a0>>;
let mut t_9: Tstrata_types_LedgerUnit;
let mut t_10: Tstrata_types_LedgerUnit;
let mut t_11: Tstd_Option_28ed1865;
let mut t_12: Tstd_Option_eb0c804e;
let mut t_13: Tstrata_types_LedgerUnitDecl;
let mut t_14: Tstd_Tuple2_6b78a7a0;
let mut t_15: Arc<Vec<Tstd_Tuple2_6b78a7a0>>;
let mut t_16: Tstrata_types_LedgerUnit;
let mut t_17: Tstrata_types_LedgerUnit;
let mut t_18: Tstd_Option_28ed1865;
let mut t_19: Tstd_Option_eb0c804e;
let mut t_20: Tstrata_types_LedgerUnitDecl;
let mut t_21: Tstd_Tuple2_6b78a7a0;
let mut t_22: Arc<Vec<Tstd_Tuple2_6b78a7a0>>;
let mut t_23: Tstd_Map_918c0c4a;
let mut t_24: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>;
let mut t_25: Arc<Vec<Tstd_Tuple2_44ac1e82>>;
let mut t_26: Tstrata_types_LedgerPoolName;
let mut t_27: Tstrata_types_LedgerPoolName;
let mut t_28: Tstd_Option_be921c6a;
let mut t_29: Tstrata_types_LedgerPoolDecl;
let mut t_30: Tstd_Tuple2_44ac1e82;
let mut t_31: Arc<Vec<Tstd_Tuple2_44ac1e82>>;
let mut t_32: Tstd_Map_19741f96;
let mut t_33: Arc<Vec<Tstrata_types_LedgerLimit>>;
let mut t_34: Tstrata_types_LedgerUnit;
let mut t_35: Tstd_Option_fa0a2375;
let mut t_36: Tstd_Option_04403683;
let mut t_37: Tstd_Option_04403683;
let mut t_38: Tstd_Option_dc91a3d8;
let mut t_39: Tstd_Option_3e83249f;
let mut t_40: Tstd_Option_19a690c6;
let mut t_41: Tstd_Option_eb5e3c8e;
let mut t_42: Tstrata_types_LedgerLimit;
let mut t_43: Arc<Vec<Tstrata_types_LedgerLimit>>;
let mut t_44: Tstrata_types_LedgerUnit;
let mut t_45: Tstd_Option_fa0a2375;
let mut t_46: Tstd_Option_04403683;
let mut t_47: Tstd_Option_04403683;
let mut t_48: Tstd_Option_dc91a3d8;
let mut t_49: Tstd_Option_3e83249f;
let mut t_50: Tstd_Option_19a690c6;
let mut t_51: Tstd_Option_eb5e3c8e;
let mut t_52: Tstrata_types_LedgerLimit;
let mut t_53: Arc<Vec<Tstrata_types_LedgerLimit>>;
t_0 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
t_1 = k_strata_verification_lean_fixture_ledger__ad27ffa4_k1b6b44bd();
t_2 = k_strata_verification_lean_ledger_unit_952fc23c(1u64);
t_3 = k_strata_verification_lean_ledger_unit_952fc23c(1u64);
t_4 = __nm_cdda5b5c22cf363ca();
t_5 = __nm_cf14bdeac570b5fc6();
t_6 = Tstrata_types_LedgerUnitDecl { f_0: t_3, f_1: __nm_t3776096e9733584b(), f_2: t_4, f_3: t_5 };
t_7 = Tstd_Tuple2_6b78a7a0 { f_0: t_2, f_1: t_6 };
t_8 = { let mut __t = t_1; let __v = t_7; __nm_push("strata.verification.lean.fixture_ledger_decls", &mut __t, __v); __t };
t_9 = k_strata_verification_lean_ledger_unit_952fc23c(2u64);
t_10 = k_strata_verification_lean_ledger_unit_952fc23c(2u64);
t_11 = __nm_cdda5b5c22cf363ca();
t_12 = __nm_cf14bdeac570b5fc6();
t_13 = Tstrata_types_LedgerUnitDecl { f_0: t_10, f_1: __nm_t3776096e9733584b(), f_2: t_11, f_3: t_12 };
t_14 = Tstd_Tuple2_6b78a7a0 { f_0: t_9, f_1: t_13 };
t_15 = { let mut __t = t_8; let __v = t_14; __nm_push("strata.verification.lean.fixture_ledger_decls", &mut __t, __v); __t };
t_16 = k_strata_verification_lean_ledger_unit_952fc23c(3u64);
t_17 = k_strata_verification_lean_ledger_unit_952fc23c(3u64);
t_18 = k_strata_verification_lean_fixture_ledger__ad27ffa4_k7cde6129();
t_19 = __nm_cf14bdeac570b5fc6();
t_20 = Tstrata_types_LedgerUnitDecl { f_0: t_17, f_1: __nm_t3776096e9733584b(), f_2: t_18, f_3: t_19 };
t_21 = Tstd_Tuple2_6b78a7a0 { f_0: t_16, f_1: t_20 };
t_22 = { let mut __t = t_15; let __v = t_21; __nm_push("strata.verification.lean.fixture_ledger_decls", &mut __t, __v); __t };
t_23 = k_std_map_of_entries_bd2db699_u(t_0, t_22);
t_24 = { (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { k_strata_types_LedgerPoolName_cmp_98c5684b(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>) };
t_25 = k_strata_verification_lean_fixture_ledger__ad27ffa4_k2ee68f9e();
t_26 = k_strata_verification_lean_ledger_pool_2edab92a(1u64);
t_27 = k_strata_verification_lean_ledger_pool_2edab92a(1u64);
t_28 = __nm_ca78685c94f98e359();
t_29 = Tstrata_types_LedgerPoolDecl { f_0: t_27, f_1: __nm_t3776096e9733584b(), f_2: t_28 };
t_30 = Tstd_Tuple2_44ac1e82 { f_0: t_26, f_1: t_29 };
t_31 = { let mut __t = t_25; let __v = t_30; __nm_push("strata.verification.lean.fixture_ledger_decls", &mut __t, __v); __t };
t_32 = k_std_map_of_entries_c2c0ff20_u(t_24, t_31);
t_33 = k_strata_verification_lean_fixture_ledger__ad27ffa4_k07f2c0fd();
t_34 = k_strata_verification_lean_ledger_unit_952fc23c(1u64);
t_35 = __nm_c239b28cdd2cf68a0();
t_36 = __nm_c2325485237902844();
t_37 = k_strata_verification_lean_fixture_ledger__ad27ffa4_k787730d7();
t_38 = __nm_c80391f55008301ea();
t_39 = __nm_cc6906b13912e76c0();
t_40 = __nm_c034dd81fc0ce8f0a();
t_41 = __nm_c55222d24c48abbd7();
t_42 = Tstrata_types_LedgerLimit { f_0: t_34, f_1: t_35, f_2: t_36, f_3: t_37, f_4: t_38, f_5: t_39, f_6: t_40, f_7: t_41 };
t_43 = { let mut __t = t_33; let __v = t_42; __nm_push("strata.verification.lean.fixture_ledger_decls", &mut __t, __v); __t };
t_44 = k_strata_verification_lean_ledger_unit_952fc23c(2u64);
t_45 = __nm_c239b28cdd2cf68a0();
t_46 = k_strata_verification_lean_fixture_ledger__ad27ffa4_kdb708292();
t_47 = __nm_c2325485237902844();
t_48 = __nm_c80391f55008301ea();
t_49 = __nm_cc6906b13912e76c0();
t_50 = __nm_c034dd81fc0ce8f0a();
t_51 = __nm_c55222d24c48abbd7();
t_52 = Tstrata_types_LedgerLimit { f_0: t_44, f_1: t_45, f_2: t_46, f_3: t_47, f_4: t_48, f_5: t_49, f_6: t_50, f_7: t_51 };
t_53 = { let mut __t = t_43; let __v = t_52; __nm_push("strata.verification.lean.fixture_ledger_decls", &mut __t, __v); __t };
return Tstrata_types_LedgerDeclarations { f_0: t_23, f_1: t_32, f_2: t_53 };
}

fn k_strata_verification_lean_fixture_ledger__ad27ffa4_k07f2c0fd__nm_init() -> Arc<Vec<Tstrata_types_LedgerLimit>> {
return Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
}

pub fn k_strata_verification_lean_fixture_ledger__ad27ffa4_k07f2c0fd() -> Arc<Vec<Tstrata_types_LedgerLimit>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_ledger__ad27ffa4_k07f2c0fd, k_strata_verification_lean_fixture_ledger__ad27ffa4_k07f2c0fd__nm_init)) }

fn k_strata_verification_lean_fixture_ledger__ad27ffa4_k1b6b44bd__nm_init() -> Arc<Vec<Tstd_Tuple2_6b78a7a0>> {
return Arc::new(Vec::<Tstd_Tuple2_6b78a7a0>::new());
}

pub fn k_strata_verification_lean_fixture_ledger__ad27ffa4_k1b6b44bd() -> Arc<Vec<Tstd_Tuple2_6b78a7a0>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_ledger__ad27ffa4_k1b6b44bd, k_strata_verification_lean_fixture_ledger__ad27ffa4_k1b6b44bd__nm_init)) }

fn k_strata_verification_lean_fixture_ledger__ad27ffa4_k2ee68f9e__nm_init() -> Arc<Vec<Tstd_Tuple2_44ac1e82>> {
return Arc::new(Vec::<Tstd_Tuple2_44ac1e82>::new());
}

pub fn k_strata_verification_lean_fixture_ledger__ad27ffa4_k2ee68f9e() -> Arc<Vec<Tstd_Tuple2_44ac1e82>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_ledger__ad27ffa4_k2ee68f9e, k_strata_verification_lean_fixture_ledger__ad27ffa4_k2ee68f9e__nm_init)) }

fn k_strata_verification_lean_fixture_ledger__ad27ffa4_k787730d7__nm_init() -> Tstd_Option_04403683 {
let mut t_0: Tstrata_types_LedgerAmount;
t_0 = Tstrata_types_LedgerAmount { f_0: (1000u64 as i64) };
return Tstd_Option_04403683 { v: Arc::new(__nm_Tstd_Option_04403683::C1(t_0)) };
}

pub fn k_strata_verification_lean_fixture_ledger__ad27ffa4_k787730d7() -> Tstd_Option_04403683 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_ledger__ad27ffa4_k787730d7, k_strata_verification_lean_fixture_ledger__ad27ffa4_k787730d7__nm_init)) }

fn k_strata_verification_lean_fixture_ledger__ad27ffa4_k7cde6129__nm_init() -> Tstd_Option_28ed1865 {
let mut t_0: Tstrata_types_LedgerPeriod;
let mut t_1: Tstrata_types_LedgerExpiry;
t_0 = __nm_c18ad046b1c35570a();
t_1 = Tstrata_types_LedgerExpiry { f_0: t_0, f_1: 2u32 };
return Tstd_Option_28ed1865 { v: Arc::new(__nm_Tstd_Option_28ed1865::C1(t_1)) };
}

pub fn k_strata_verification_lean_fixture_ledger__ad27ffa4_k7cde6129() -> Tstd_Option_28ed1865 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_ledger__ad27ffa4_k7cde6129, k_strata_verification_lean_fixture_ledger__ad27ffa4_k7cde6129__nm_init)) }

fn k_strata_verification_lean_fixture_ledger__ad27ffa4_kdb708292__nm_init() -> Tstd_Option_04403683 {
let mut t_0: Tstrata_types_LedgerAmount;
t_0 = Tstrata_types_LedgerAmount { f_0: (0u64 as i64) };
return Tstd_Option_04403683 { v: Arc::new(__nm_Tstd_Option_04403683::C1(t_0)) };
}

pub fn k_strata_verification_lean_fixture_ledger__ad27ffa4_kdb708292() -> Tstd_Option_04403683 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_ledger__ad27ffa4_kdb708292, k_strata_verification_lean_fixture_ledger__ad27ffa4_kdb708292__nm_init)) }

pub fn k_strata_verification_lean_fixture_operati_eb08e6cf(mut a0: u8) -> Arc<Vec<Tstrata_types_SchemaChange>> {
let mut t_0: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_1: Arc<Vec<Tstrata_types_TenantOperationInput>>;
let mut t_2: Tstrata_types_FieldType;
let mut t_3: Tstrata_types_TenantOperationInput;
let mut t_4: Arc<Vec<Tstrata_types_TenantOperationInput>>;
let mut t_5: Tstd_Set_a4e5261e;
let mut t_6: Tstrata_types_TenantOperationInvokers;
let mut t_7: Tstd_Option_36a743c9;
let mut t_8: Arc<Vec<Tstrata_types_TenantOperationCondition>>;
let mut t_9: Arc<Vec<Tstrata_types_TenantOperationStep>>;
let mut t_10: Tstrata_types_ObjectTypeId;
let mut t_11: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_12: Arc<Vec<Tstd_Tuple2_a2ca5eaf>>;
let mut t_13: Tstrata_types_FieldId;
let mut t_14: Tstrata_types_Expr;
let mut t_15: Tstd_Tuple2_a2ca5eaf;
let mut t_16: Arc<Vec<Tstd_Tuple2_a2ca5eaf>>;
let mut t_17: Tstd_Map_43abfc77;
let mut t_18: Tstrata_types_TenantOperationStep;
let mut t_19: Arc<Vec<Tstrata_types_TenantOperationStep>>;
let mut t_20: Tstrata_types_SchemaChange;
let mut t_21: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_22: Arc<Vec<Tstrata_types_TenantOperationInput>>;
let mut t_23: Tstrata_types_FieldType;
let mut t_24: Tstrata_types_TenantOperationInput;
let mut t_25: Arc<Vec<Tstrata_types_TenantOperationInput>>;
let mut t_26: Tstrata_types_FieldType;
let mut t_27: Tstrata_types_TenantOperationInput;
let mut t_28: Arc<Vec<Tstrata_types_TenantOperationInput>>;
let mut t_29: Tstd_Set_a4e5261e;
let mut t_30: Tstrata_types_TenantOperationInvokers;
let mut t_31: Tstd_Option_36a743c9;
let mut t_32: Arc<Vec<Tstrata_types_TenantOperationCondition>>;
let mut t_33: Arc<Vec<Tstrata_types_TenantOperationStep>>;
let mut t_34: Tstrata_types_ObjectTypeId;
let mut t_35: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_36: Arc<Vec<Tstd_Tuple2_a2ca5eaf>>;
let mut t_37: Tstrata_types_FieldId;
let mut t_38: Tstrata_types_Expr;
let mut t_39: Tstd_Tuple2_a2ca5eaf;
let mut t_40: Arc<Vec<Tstd_Tuple2_a2ca5eaf>>;
let mut t_41: Tstrata_types_FieldId;
let mut t_42: Tstrata_types_Expr;
let mut t_43: Tstd_Tuple2_a2ca5eaf;
let mut t_44: Arc<Vec<Tstd_Tuple2_a2ca5eaf>>;
let mut t_45: Tstd_Map_43abfc77;
let mut t_46: Tstrata_types_TenantOperationStep;
let mut t_47: Arc<Vec<Tstrata_types_TenantOperationStep>>;
let mut t_48: Tstrata_types_SchemaChange;
let mut t_49: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_50: Arc<Vec<Tstrata_types_TenantOperationInput>>;
let mut t_51: Tstrata_types_ObjectTypeId;
let mut t_52: Tstrata_types_OnDelete;
let mut t_53: Tstrata_types_FieldType;
let mut t_54: Tstrata_types_TenantOperationInput;
let mut t_55: Arc<Vec<Tstrata_types_TenantOperationInput>>;
let mut t_56: Tstrata_types_FieldType;
let mut t_57: Tstrata_types_TenantOperationInput;
let mut t_58: Arc<Vec<Tstrata_types_TenantOperationInput>>;
let mut t_59: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_60: Arc<Vec<Tstrata_types_RoleId>>;
let mut t_61: Tstrata_types_RoleId;
let mut t_62: Arc<Vec<Tstrata_types_RoleId>>;
let mut t_63: Tstd_Set_a4e5261e;
let mut t_64: Tstrata_types_TenantOperationInvokers;
let mut t_65: Tstrata_types_ObjectTypeId;
let mut t_66: Tstd_Option_e67dac91;
let mut t_67: Tstrata_types_TenantOperationSubject;
let mut t_68: Tstd_Option_36a743c9;
let mut t_69: Arc<Vec<Tstrata_types_TenantOperationCondition>>;
let mut t_70: Arc<Vec<Tstrata_types_TenantOperationStep>>;
let mut t_71: Tstrata_types_ObjectTypeId;
let mut t_72: Tstrata_types_Expr;
let mut t_73: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_74: Arc<Vec<Tstd_Tuple2_a2ca5eaf>>;
let mut t_75: Tstrata_types_FieldId;
let mut t_76: Tstrata_types_Expr;
let mut t_77: Tstd_Tuple2_a2ca5eaf;
let mut t_78: Arc<Vec<Tstd_Tuple2_a2ca5eaf>>;
let mut t_79: Tstd_Map_43abfc77;
let mut t_80: Tstrata_types_TenantOperationStep;
let mut t_81: Arc<Vec<Tstrata_types_TenantOperationStep>>;
let mut t_82: Tstrata_types_SchemaChange;
let mut t_83: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_84: Arc<Vec<Tstrata_types_TenantOperationInput>>;
let mut t_85: Tstrata_types_ObjectTypeId;
let mut t_86: Tstrata_types_OnDelete;
let mut t_87: Tstrata_types_FieldType;
let mut t_88: Tstrata_types_TenantOperationInput;
let mut t_89: Arc<Vec<Tstrata_types_TenantOperationInput>>;
let mut t_90: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_91: Arc<Vec<Tstrata_types_RoleId>>;
let mut t_92: Tstrata_types_RoleId;
let mut t_93: Arc<Vec<Tstrata_types_RoleId>>;
let mut t_94: Tstd_Set_a4e5261e;
let mut t_95: Tstrata_types_TenantOperationInvokers;
let mut t_96: Tstrata_types_ObjectTypeId;
let mut t_97: Tstd_Option_e67dac91;
let mut t_98: Tstrata_types_TenantOperationSubject;
let mut t_99: Tstd_Option_36a743c9;
let mut t_100: Arc<Vec<Tstrata_types_TenantOperationCondition>>;
let mut t_101: Arc<Vec<Tstrata_types_TenantOperationStep>>;
let mut t_102: Tstrata_types_ObjectTypeId;
let mut t_103: Tstrata_types_Expr;
let mut t_104: Tstrata_types_TenantOperationStep;
let mut t_105: Arc<Vec<Tstrata_types_TenantOperationStep>>;
let mut t_106: Tstrata_types_SchemaChange;
let mut t_107: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_108: Arc<Vec<Tstrata_types_TenantOperationInput>>;
let mut t_109: Tstrata_types_FieldType;
let mut t_110: Tstrata_types_TenantOperationInput;
let mut t_111: Arc<Vec<Tstrata_types_TenantOperationInput>>;
let mut t_112: Tstd_Set_a4e5261e;
let mut t_113: Tstrata_types_TenantOperationInvokers;
let mut t_114: Tstd_Option_36a743c9;
let mut t_115: Arc<Vec<Tstrata_types_TenantOperationCondition>>;
let mut t_116: Arc<Vec<Tstrata_types_TenantOperationStep>>;
let mut t_117: Tstrata_types_TenantOperationPostingOwner;
let mut t_118: Tstrata_types_LedgerUnit;
let mut t_119: Tstd_Option_28e54c83;
let mut t_120: Tstrata_types_Expr;
let mut t_121: Tstd_Option_28e54c83;
let mut t_122: Tstrata_types_TenantOperationStep;
let mut t_123: Arc<Vec<Tstrata_types_TenantOperationStep>>;
let mut t_124: Tstrata_types_SchemaChange;
let mut t_125: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_126: Arc<Vec<Tstrata_types_TenantOperationInput>>;
let mut t_127: Tstrata_types_FieldType;
let mut t_128: Tstrata_types_TenantOperationInput;
let mut t_129: Arc<Vec<Tstrata_types_TenantOperationInput>>;
let mut t_130: Tstrata_types_FieldType;
let mut t_131: Tstrata_types_TenantOperationInput;
let mut t_132: Arc<Vec<Tstrata_types_TenantOperationInput>>;
let mut t_133: Tstd_Set_a4e5261e;
let mut t_134: Tstrata_types_TenantOperationInvokers;
let mut t_135: Tstd_Option_36a743c9;
let mut t_136: Arc<Vec<Tstrata_types_TenantOperationCondition>>;
let mut t_137: Arc<Vec<Tstrata_types_TenantOperationStep>>;
let mut t_138: Tstrata_types_ObjectTypeId;
let mut t_139: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_140: Arc<Vec<Tstd_Tuple2_a2ca5eaf>>;
let mut t_141: Tstrata_types_FieldId;
let mut t_142: Tstrata_types_Expr;
let mut t_143: Tstd_Tuple2_a2ca5eaf;
let mut t_144: Arc<Vec<Tstd_Tuple2_a2ca5eaf>>;
let mut t_145: Tstd_Map_43abfc77;
let mut t_146: Tstrata_types_TenantOperationStep;
let mut t_147: Arc<Vec<Tstrata_types_TenantOperationStep>>;
let mut t_148: Tstrata_types_TenantOperationPostingOwner;
let mut t_149: Tstrata_types_LedgerUnit;
let mut t_150: Tstd_Option_28e54c83;
let mut t_151: Tstrata_types_Expr;
let mut t_152: Tstd_Option_28e54c83;
let mut t_153: Tstrata_types_TenantOperationStep;
let mut t_154: Arc<Vec<Tstrata_types_TenantOperationStep>>;
let mut t_155: Tstrata_types_SchemaChange;
t_0 = k_strata_verification_lean_fixture_operati_eb08e6cf_ke26aa742();
t_1 = k_strata_verification_lean_fixture_operati_eb08e6cf_k13de899d();
t_2 = __nm_c96f629b3518b08f7();
t_3 = k_strata_verification_lean_operation_input_9e9e9466_u(__nm_t147bb94a94d87089(), t_2, 1u8);
t_4 = { let mut __t = t_1; let __v = t_3; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_5 = k_std_set_empty_1c7e9b02();
t_6 = Tstrata_types_TenantOperationInvokers { f_0: 1u8, f_1: t_5 };
t_7 = __nm_cd46d4b78f3292d7b();
t_8 = k_strata_verification_lean_fixture_operati_eb08e6cf_k60018fe3();
t_9 = k_strata_verification_lean_fixture_operati_eb08e6cf_kb91db22b();
t_10 = k_strata_verification_lean_item_b13d8266(0u8);
t_11 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_12 = k_strata_verification_lean_fixture_operati_eb08e6cf_k2e3d0c92();
t_13 = k_strata_verification_lean_field_id_86ce08b0(1u64);
t_14 = k_strata_verification_lean_fixture_operati_eb08e6cf_k5607bfc3();
t_15 = Tstd_Tuple2_a2ca5eaf { f_0: t_13, f_1: t_14 };
t_16 = { let mut __t = t_12; let __v = t_15; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_17 = k_std_map_of_entries_cb2aeb41_u(t_11, t_16);
t_18 = Tstrata_types_TenantOperationStep { v: Arc::new(__nm_Tstrata_types_TenantOperationStep::C0(__nm_t6ddbb70841566b0d(), t_10, t_17)) };
t_19 = { let mut __t = t_9; let __v = t_18; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_20 = k_strata_verification_lean_operation_def_e2e659b2_u(__nm_t75d72c7ff3132846(), t_4, t_6, t_7, t_8, t_19);
t_21 = { let mut __t = t_0; let __v = t_20; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_22 = k_strata_verification_lean_fixture_operati_eb08e6cf_k13de899d();
t_23 = __nm_c96f629b3518b08f7();
t_24 = k_strata_verification_lean_operation_input_9e9e9466_u(__nm_t147bb94a94d87089(), t_23, 1u8);
t_25 = { let mut __t = t_22; let __v = t_24; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_26 = __nm_c17caf4bfbb899dae();
t_27 = k_strata_verification_lean_operation_input_9e9e9466_u(__nm_t991a18b1bd070677(), t_26, 0u8);
t_28 = { let mut __t = t_25; let __v = t_27; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_29 = k_std_set_empty_1c7e9b02();
t_30 = Tstrata_types_TenantOperationInvokers { f_0: 1u8, f_1: t_29 };
t_31 = __nm_cd46d4b78f3292d7b();
t_32 = k_strata_verification_lean_fixture_operati_eb08e6cf_kedbd3f1c();
t_33 = k_strata_verification_lean_fixture_operati_eb08e6cf_kb91db22b();
t_34 = k_strata_verification_lean_item_b13d8266(0u8);
t_35 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_36 = k_strata_verification_lean_fixture_operati_eb08e6cf_k2e3d0c92();
t_37 = k_strata_verification_lean_field_id_86ce08b0(1u64);
t_38 = k_strata_verification_lean_fixture_operati_eb08e6cf_k5607bfc3();
t_39 = Tstd_Tuple2_a2ca5eaf { f_0: t_37, f_1: t_38 };
t_40 = { let mut __t = t_36; let __v = t_39; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_41 = k_strata_verification_lean_field_id_86ce08b0(2u64);
t_42 = k_strata_verification_lean_fixture_operati_eb08e6cf_ke8217ba4();
t_43 = Tstd_Tuple2_a2ca5eaf { f_0: t_41, f_1: t_42 };
t_44 = { let mut __t = t_40; let __v = t_43; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_45 = k_std_map_of_entries_cb2aeb41_u(t_35, t_44);
t_46 = Tstrata_types_TenantOperationStep { v: Arc::new(__nm_Tstrata_types_TenantOperationStep::C0(__nm_t6ddbb70841566b0d(), t_34, t_45)) };
t_47 = { let mut __t = t_33; let __v = t_46; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_48 = k_strata_verification_lean_operation_def_e2e659b2_u(__nm_t883e8f9f23dfeff9(), t_28, t_30, t_31, t_32, t_47);
t_49 = { let mut __t = t_21; let __v = t_48; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_50 = k_strata_verification_lean_fixture_operati_eb08e6cf_k13de899d();
t_51 = k_strata_verification_lean_item_b13d8266(0u8);
t_52 = __nm_c01f06a80c7df4636();
t_53 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C4(t_51, t_52)) };
t_54 = k_strata_verification_lean_operation_input_9e9e9466_u(__nm_td7ebccbcedf99647(), t_53, 1u8);
t_55 = { let mut __t = t_50; let __v = t_54; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_56 = __nm_c96f629b3518b08f7();
t_57 = k_strata_verification_lean_operation_input_9e9e9466_u(__nm_t147bb94a94d87089(), t_56, 1u8);
t_58 = { let mut __t = t_55; let __v = t_57; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_59 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_60 = k_strata_verification_lean_fixture_operati_eb08e6cf_k64f640a3();
t_61 = k_strata_verification_lean_role_id_4f85ac18(2u64);
t_62 = { let mut __t = t_60; let __v = t_61; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_63 = k_std_set_of_array_d69bd383_u(t_59, t_62);
t_64 = Tstrata_types_TenantOperationInvokers { f_0: 0u8, f_1: t_63 };
t_65 = k_strata_verification_lean_item_b13d8266(0u8);
t_66 = __nm_c7d08040f59e2978b();
t_67 = Tstrata_types_TenantOperationSubject { f_0: t_65, f_1: __nm_td7ebccbcedf99647(), f_2: t_66 };
t_68 = Tstd_Option_36a743c9 { v: Arc::new(__nm_Tstd_Option_36a743c9::C1(t_67)) };
t_69 = k_strata_verification_lean_fixture_operati_eb08e6cf_k60018fe3();
t_70 = k_strata_verification_lean_fixture_operati_eb08e6cf_kb91db22b();
t_71 = k_strata_verification_lean_item_b13d8266(0u8);
t_72 = k_strata_verification_lean_fixture_operati_eb08e6cf_k39633a0b();
t_73 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_74 = k_strata_verification_lean_fixture_operati_eb08e6cf_k2e3d0c92();
t_75 = k_strata_verification_lean_field_id_86ce08b0(1u64);
t_76 = k_strata_verification_lean_fixture_operati_eb08e6cf_k5607bfc3();
t_77 = Tstd_Tuple2_a2ca5eaf { f_0: t_75, f_1: t_76 };
t_78 = { let mut __t = t_74; let __v = t_77; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_79 = k_std_map_of_entries_cb2aeb41_u(t_73, t_78);
t_80 = Tstrata_types_TenantOperationStep { v: Arc::new(__nm_Tstrata_types_TenantOperationStep::C1(__nm_t65660eec8677b1d1(), t_71, t_72, t_79)) };
t_81 = { let mut __t = t_70; let __v = t_80; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_82 = k_strata_verification_lean_operation_def_e2e659b2_u(__nm_t1e960975f78a3cde(), t_58, t_64, t_68, t_69, t_81);
t_83 = { let mut __t = t_49; let __v = t_82; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_84 = k_strata_verification_lean_fixture_operati_eb08e6cf_k13de899d();
t_85 = k_strata_verification_lean_item_b13d8266(0u8);
t_86 = __nm_c01f06a80c7df4636();
t_87 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C4(t_85, t_86)) };
t_88 = k_strata_verification_lean_operation_input_9e9e9466_u(__nm_td7ebccbcedf99647(), t_87, 1u8);
t_89 = { let mut __t = t_84; let __v = t_88; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_90 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_91 = k_strata_verification_lean_fixture_operati_eb08e6cf_k64f640a3();
t_92 = k_strata_verification_lean_role_id_4f85ac18(2u64);
t_93 = { let mut __t = t_91; let __v = t_92; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_94 = k_std_set_of_array_d69bd383_u(t_90, t_93);
t_95 = Tstrata_types_TenantOperationInvokers { f_0: 0u8, f_1: t_94 };
t_96 = k_strata_verification_lean_item_b13d8266(0u8);
t_97 = __nm_c7d08040f59e2978b();
t_98 = Tstrata_types_TenantOperationSubject { f_0: t_96, f_1: __nm_td7ebccbcedf99647(), f_2: t_97 };
t_99 = Tstd_Option_36a743c9 { v: Arc::new(__nm_Tstd_Option_36a743c9::C1(t_98)) };
t_100 = k_strata_verification_lean_fixture_operati_eb08e6cf_k60018fe3();
t_101 = k_strata_verification_lean_fixture_operati_eb08e6cf_kb91db22b();
t_102 = k_strata_verification_lean_item_b13d8266(0u8);
t_103 = k_strata_verification_lean_fixture_operati_eb08e6cf_k39633a0b();
t_104 = Tstrata_types_TenantOperationStep { v: Arc::new(__nm_Tstrata_types_TenantOperationStep::C2(__nm_t0bf5b9fd8828040f(), t_102, t_103)) };
t_105 = { let mut __t = t_101; let __v = t_104; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_106 = k_strata_verification_lean_operation_def_e2e659b2_u(__nm_t28cbb20dd2e1ff5e(), t_89, t_95, t_99, t_100, t_105);
t_107 = { let mut __t = t_83; let __v = t_106; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_108 = k_strata_verification_lean_fixture_operati_eb08e6cf_k13de899d();
t_109 = __nm_c17caf4bfbb899dae();
t_110 = k_strata_verification_lean_operation_input_9e9e9466_u(__nm_tac9c631e85ff6ca5(), t_109, 1u8);
t_111 = { let mut __t = t_108; let __v = t_110; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_112 = k_std_set_empty_1c7e9b02();
t_113 = Tstrata_types_TenantOperationInvokers { f_0: 1u8, f_1: t_112 };
t_114 = __nm_cd46d4b78f3292d7b();
t_115 = k_strata_verification_lean_fixture_operati_eb08e6cf_k60018fe3();
t_116 = k_strata_verification_lean_fixture_operati_eb08e6cf_kb91db22b();
t_117 = __nm_c9366d91ae77ec9d3();
t_118 = k_strata_verification_lean_ledger_unit_952fc23c(1u64);
t_119 = __nm_c1cb97e7aea4839a7();
t_120 = k_strata_verification_lean_fixture_operati_eb08e6cf_k07fec290();
t_121 = __nm_c1cb97e7aea4839a7();
t_122 = Tstrata_types_TenantOperationStep { v: Arc::new(__nm_Tstrata_types_TenantOperationStep::C3(__nm_t4989da3d3249b909(), t_117, t_118, t_119, t_120, __nm_t3382ce5e18f64bbd(), t_121)) };
t_123 = { let mut __t = t_116; let __v = t_122; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_124 = k_strata_verification_lean_operation_def_e2e659b2_u(__nm_t3382ce5e18f64bbd(), t_111, t_113, t_114, t_115, t_123);
t_125 = { let mut __t = t_107; let __v = t_124; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_126 = k_strata_verification_lean_fixture_operati_eb08e6cf_k13de899d();
t_127 = __nm_c96f629b3518b08f7();
t_128 = k_strata_verification_lean_operation_input_9e9e9466_u(__nm_t147bb94a94d87089(), t_127, 1u8);
t_129 = { let mut __t = t_126; let __v = t_128; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_130 = __nm_c17caf4bfbb899dae();
t_131 = k_strata_verification_lean_operation_input_9e9e9466_u(__nm_tac9c631e85ff6ca5(), t_130, 1u8);
t_132 = { let mut __t = t_129; let __v = t_131; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_133 = k_std_set_empty_1c7e9b02();
t_134 = Tstrata_types_TenantOperationInvokers { f_0: 1u8, f_1: t_133 };
t_135 = __nm_cd46d4b78f3292d7b();
t_136 = k_strata_verification_lean_fixture_operati_eb08e6cf_k60018fe3();
t_137 = k_strata_verification_lean_fixture_operati_eb08e6cf_kb91db22b();
t_138 = k_strata_verification_lean_item_b13d8266(0u8);
t_139 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_140 = k_strata_verification_lean_fixture_operati_eb08e6cf_k2e3d0c92();
t_141 = k_strata_verification_lean_field_id_86ce08b0(1u64);
t_142 = k_strata_verification_lean_fixture_operati_eb08e6cf_k5607bfc3();
t_143 = Tstd_Tuple2_a2ca5eaf { f_0: t_141, f_1: t_142 };
t_144 = { let mut __t = t_140; let __v = t_143; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_145 = k_std_map_of_entries_cb2aeb41_u(t_139, t_144);
t_146 = Tstrata_types_TenantOperationStep { v: Arc::new(__nm_Tstrata_types_TenantOperationStep::C0(__nm_t6ddbb70841566b0d(), t_138, t_145)) };
t_147 = { let mut __t = t_137; let __v = t_146; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_148 = __nm_c9366d91ae77ec9d3();
t_149 = k_strata_verification_lean_ledger_unit_952fc23c(1u64);
t_150 = __nm_c1cb97e7aea4839a7();
t_151 = k_strata_verification_lean_fixture_operati_eb08e6cf_k07fec290();
t_152 = __nm_c1cb97e7aea4839a7();
t_153 = Tstrata_types_TenantOperationStep { v: Arc::new(__nm_Tstrata_types_TenantOperationStep::C3(__nm_t4989da3d3249b909(), t_148, t_149, t_150, t_151, __nm_t3382ce5e18f64bbd(), t_152)) };
t_154 = { let mut __t = t_147; let __v = t_153; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_155 = k_strata_verification_lean_operation_def_e2e659b2_u(__nm_tf0b702e4ec57b661(), t_132, t_134, t_135, t_136, t_154);
return { let mut __t = t_125; let __v = t_155; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
}

fn k_strata_verification_lean_fixture_operati_eb08e6cf_k07fec290__nm_init() -> Tstrata_types_Expr {
return Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(__nm_tac9c631e85ff6ca5())) };
}

pub fn k_strata_verification_lean_fixture_operati_eb08e6cf_k07fec290() -> Tstrata_types_Expr { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_operati_eb08e6cf_k07fec290, k_strata_verification_lean_fixture_operati_eb08e6cf_k07fec290__nm_init)) }

fn k_strata_verification_lean_fixture_operati_eb08e6cf_k13de899d__nm_init() -> Arc<Vec<Tstrata_types_TenantOperationInput>> {
return Arc::new(Vec::<Tstrata_types_TenantOperationInput>::new());
}

pub fn k_strata_verification_lean_fixture_operati_eb08e6cf_k13de899d() -> Arc<Vec<Tstrata_types_TenantOperationInput>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_operati_eb08e6cf_k13de899d, k_strata_verification_lean_fixture_operati_eb08e6cf_k13de899d__nm_init)) }

fn k_strata_verification_lean_fixture_operati_eb08e6cf_k2e3d0c92__nm_init() -> Arc<Vec<Tstd_Tuple2_a2ca5eaf>> {
return Arc::new(Vec::<Tstd_Tuple2_a2ca5eaf>::new());
}

pub fn k_strata_verification_lean_fixture_operati_eb08e6cf_k2e3d0c92() -> Arc<Vec<Tstd_Tuple2_a2ca5eaf>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_operati_eb08e6cf_k2e3d0c92, k_strata_verification_lean_fixture_operati_eb08e6cf_k2e3d0c92__nm_init)) }

fn k_strata_verification_lean_fixture_operati_eb08e6cf_k39633a0b__nm_init() -> Tstrata_types_Expr {
return Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(__nm_td7ebccbcedf99647())) };
}

pub fn k_strata_verification_lean_fixture_operati_eb08e6cf_k39633a0b() -> Tstrata_types_Expr { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_operati_eb08e6cf_k39633a0b, k_strata_verification_lean_fixture_operati_eb08e6cf_k39633a0b__nm_init)) }

fn k_strata_verification_lean_fixture_operati_eb08e6cf_k5607bfc3__nm_init() -> Tstrata_types_Expr {
return Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(__nm_t147bb94a94d87089())) };
}

pub fn k_strata_verification_lean_fixture_operati_eb08e6cf_k5607bfc3() -> Tstrata_types_Expr { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_operati_eb08e6cf_k5607bfc3, k_strata_verification_lean_fixture_operati_eb08e6cf_k5607bfc3__nm_init)) }

fn k_strata_verification_lean_fixture_operati_eb08e6cf_k60018fe3__nm_init() -> Arc<Vec<Tstrata_types_TenantOperationCondition>> {
return Arc::new(Vec::<Tstrata_types_TenantOperationCondition>::new());
}

pub fn k_strata_verification_lean_fixture_operati_eb08e6cf_k60018fe3() -> Arc<Vec<Tstrata_types_TenantOperationCondition>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_operati_eb08e6cf_k60018fe3, k_strata_verification_lean_fixture_operati_eb08e6cf_k60018fe3__nm_init)) }

fn k_strata_verification_lean_fixture_operati_eb08e6cf_k64f640a3__nm_init() -> Arc<Vec<Tstrata_types_RoleId>> {
return Arc::new(Vec::<Tstrata_types_RoleId>::new());
}

pub fn k_strata_verification_lean_fixture_operati_eb08e6cf_k64f640a3() -> Arc<Vec<Tstrata_types_RoleId>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_operati_eb08e6cf_k64f640a3, k_strata_verification_lean_fixture_operati_eb08e6cf_k64f640a3__nm_init)) }

fn k_strata_verification_lean_fixture_operati_eb08e6cf_kb91db22b__nm_init() -> Arc<Vec<Tstrata_types_TenantOperationStep>> {
return Arc::new(Vec::<Tstrata_types_TenantOperationStep>::new());
}

pub fn k_strata_verification_lean_fixture_operati_eb08e6cf_kb91db22b() -> Arc<Vec<Tstrata_types_TenantOperationStep>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_operati_eb08e6cf_kb91db22b, k_strata_verification_lean_fixture_operati_eb08e6cf_kb91db22b__nm_init)) }

fn k_strata_verification_lean_fixture_operati_eb08e6cf_ke26aa742__nm_init() -> Arc<Vec<Tstrata_types_SchemaChange>> {
return Arc::new(Vec::<Tstrata_types_SchemaChange>::new());
}

pub fn k_strata_verification_lean_fixture_operati_eb08e6cf_ke26aa742() -> Arc<Vec<Tstrata_types_SchemaChange>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_operati_eb08e6cf_ke26aa742, k_strata_verification_lean_fixture_operati_eb08e6cf_ke26aa742__nm_init)) }

fn k_strata_verification_lean_fixture_operati_eb08e6cf_ke8217ba4__nm_init() -> Tstrata_types_Expr {
return Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(__nm_t991a18b1bd070677())) };
}

pub fn k_strata_verification_lean_fixture_operati_eb08e6cf_ke8217ba4() -> Tstrata_types_Expr { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_operati_eb08e6cf_ke8217ba4, k_strata_verification_lean_fixture_operati_eb08e6cf_ke8217ba4__nm_init)) }

fn k_strata_verification_lean_fixture_operati_eb08e6cf_kedbd3f1c__nm_init() -> Arc<Vec<Tstrata_types_TenantOperationCondition>> {
let mut t_0: Arc<Vec<Tstrata_types_TenantOperationCondition>>;
let mut t_1: Tstrata_types_CmpOp;
let mut t_2: Tstrata_types_Expr;
let mut t_3: Tstrata_types_Value;
let mut t_4: Tstrata_types_Expr;
let mut t_5: Tstrata_types_Expr;
let mut t_6: Tstrata_types_TenantOperationCondition;
t_0 = Arc::new(Vec::<Tstrata_types_TenantOperationCondition>::new());
t_1 = __nm_c4d585f84faff0289();
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(__nm_t991a18b1bd070677())) };
t_3 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2((0u64 as i64))) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_3)) };
t_5 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_1, t_2, t_4)) };
t_6 = Tstrata_types_TenantOperationCondition { f_0: __nm_t5f677fd09bd76c2e(), f_1: t_5, f_2: __nm_ta6c2a2deb8aaf161(), f_3: __nm_t8d45d006ee338695() };
return { let mut __t = t_0; let __v = t_6; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_operati_eb08e6cf_kedbd3f1c() -> Arc<Vec<Tstrata_types_TenantOperationCondition>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_operati_eb08e6cf_kedbd3f1c, k_strata_verification_lean_fixture_operati_eb08e6cf_kedbd3f1c__nm_init)) }

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc(mut a0: u8) -> Arc<Vec<Tstrata_types_SchemaChange>> {
let mut t_0: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_1: Tstrata_types_Result_1c3ddf09;
let mut r_5: Tstrata_types_QueryId;
let mut t_6: Tstrata_types_ObjectTypeId;
let mut t_7: Tstd_Option_28e54c83;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_9: Arc<Vec<Arc<String>>>;
let mut t_10: Tstd_Set_284063f7;
let mut t_11: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_12: Tstd_Option_e029f5cd;
let mut t_13: Tstd_Option_b7a94a80;
let mut t_14: Tstd_Option_a1c65d1b;
let mut t_15: Tstd_Option_1397fb54;
let mut t_16: Tstrata_types_QueryDef;
let mut t_17: Tstrata_types_SchemaChange;
let mut t_18: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_19: Tstrata_types_Result_1c3ddf09;
let mut r_23: Tstrata_types_QueryId;
let mut t_24: Tstrata_types_ObjectTypeId;
let mut t_25: Tstd_Option_28e54c83;
let mut t_26: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_27: Arc<Vec<Arc<String>>>;
let mut t_28: Tstd_Set_284063f7;
let mut t_29: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_30: Tstd_Option_e029f5cd;
let mut t_31: Tstd_Option_b7a94a80;
let mut t_32: Tstd_Option_a1c65d1b;
let mut t_33: Tstd_Option_1397fb54;
let mut t_34: Tstrata_types_QueryDef;
let mut t_35: Tstrata_types_SchemaChange;
let mut t_36: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_37: Tstrata_types_Result_1c3ddf09;
let mut r_41: Tstrata_types_QueryId;
let mut t_42: Tstrata_types_ObjectTypeId;
let mut t_43: Tstd_Option_28e54c83;
let mut t_44: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_45: Arc<Vec<Arc<String>>>;
let mut t_46: Tstd_Set_284063f7;
let mut t_47: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_48: Tstd_Option_e029f5cd;
let mut t_49: Tstd_Option_b7a94a80;
let mut t_50: Tstd_Option_a1c65d1b;
let mut t_51: Tstd_Option_1397fb54;
let mut t_52: Tstrata_types_QueryDef;
let mut t_53: Tstrata_types_SchemaChange;
let mut t_54: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_55: Tstrata_types_Result_1c3ddf09;
let mut r_59: Tstrata_types_QueryId;
let mut t_60: Tstrata_types_ObjectTypeId;
let mut t_61: Tstd_Option_28e54c83;
let mut t_62: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_63: Arc<Vec<Arc<String>>>;
let mut t_64: Tstd_Set_284063f7;
let mut t_65: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_66: Tstd_Option_e029f5cd;
let mut t_67: Tstd_Option_b7a94a80;
let mut t_68: Tstd_Option_a1c65d1b;
let mut t_69: Tstd_Option_1397fb54;
let mut t_70: Tstrata_types_QueryDef;
let mut t_71: Tstrata_types_SchemaChange;
let mut t_72: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_73: Tstrata_types_Result_1c3ddf09;
let mut r_77: Tstrata_types_QueryId;
let mut t_78: Tstrata_types_ObjectTypeId;
let mut t_79: Tstd_Option_28e54c83;
let mut t_80: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_81: Arc<Vec<Arc<String>>>;
let mut t_82: Tstd_Set_284063f7;
let mut t_83: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_84: Tstd_Option_e029f5cd;
let mut t_85: Tstd_Option_b7a94a80;
let mut t_86: Tstd_Option_a1c65d1b;
let mut t_87: Tstd_Option_1397fb54;
let mut t_88: Tstrata_types_QueryDef;
let mut t_89: Tstrata_types_SchemaChange;
let mut t_90: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_91: Tstrata_types_Result_1c3ddf09;
let mut r_95: Tstrata_types_QueryId;
let mut t_96: Tstrata_types_ObjectTypeId;
let mut t_97: Tstd_Option_28e54c83;
let mut t_98: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_99: Arc<Vec<Arc<String>>>;
let mut t_100: Tstd_Set_284063f7;
let mut t_101: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_102: Tstd_Option_e029f5cd;
let mut t_103: Tstd_Option_b7a94a80;
let mut t_104: Tstd_Option_a1c65d1b;
let mut t_105: Tstd_Option_1397fb54;
let mut t_106: Tstrata_types_QueryDef;
let mut t_107: Tstrata_types_SchemaChange;
let mut t_108: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_109: Tstrata_types_Result_1c3ddf09;
let mut r_113: Tstrata_types_QueryId;
let mut t_114: Tstrata_types_ObjectTypeId;
let mut t_115: Tstd_Option_28e54c83;
let mut t_116: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_117: Arc<Vec<Arc<String>>>;
let mut t_118: Tstd_Set_284063f7;
let mut t_119: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_120: Tstd_Option_e029f5cd;
let mut t_121: Tstd_Option_b7a94a80;
let mut t_122: Tstd_Option_a1c65d1b;
let mut t_123: Tstd_Option_1397fb54;
let mut t_124: Tstrata_types_QueryDef;
let mut t_125: Tstrata_types_SchemaChange;
let mut t_126: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_127: Tstrata_types_Result_1c3ddf09;
let mut r_131: Tstrata_types_QueryId;
let mut t_132: Tstrata_types_ObjectTypeId;
let mut t_133: Tstd_Option_28e54c83;
let mut t_134: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_135: Arc<Vec<Arc<String>>>;
let mut t_136: Tstd_Set_284063f7;
let mut t_137: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_138: Tstd_Option_e029f5cd;
let mut t_139: Tstd_Option_b7a94a80;
let mut t_140: Tstd_Option_a1c65d1b;
let mut t_141: Tstd_Option_1397fb54;
let mut t_142: Tstrata_types_QueryDef;
let mut t_143: Tstrata_types_SchemaChange;
let mut t_144: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_145: Tstrata_types_Result_1c3ddf09;
let mut r_149: Tstrata_types_QueryId;
let mut t_150: Tstrata_types_ObjectTypeId;
let mut t_151: Tstd_Option_28e54c83;
let mut t_152: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_153: Arc<Vec<Arc<String>>>;
let mut t_154: Tstd_Set_284063f7;
let mut t_155: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_156: Tstd_Option_e029f5cd;
let mut t_157: Tstd_Option_b7a94a80;
let mut t_158: Tstd_Option_a1c65d1b;
let mut t_159: Tstd_Option_1397fb54;
let mut t_160: Tstrata_types_QueryDef;
let mut t_161: Tstrata_types_SchemaChange;
let mut t_162: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_163: Tstrata_types_Result_1c3ddf09;
let mut r_167: Tstrata_types_QueryId;
let mut t_168: Tstrata_types_ObjectTypeId;
let mut t_169: Tstd_Option_28e54c83;
let mut t_170: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_171: Arc<Vec<Arc<String>>>;
let mut t_172: Tstd_Set_284063f7;
let mut t_173: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_174: Tstd_Option_e029f5cd;
let mut t_175: Tstd_Option_b7a94a80;
let mut t_176: Tstd_Option_a1c65d1b;
let mut t_177: Tstd_Option_1397fb54;
let mut t_178: Tstrata_types_QueryDef;
let mut t_179: Tstrata_types_SchemaChange;
let mut t_180: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_181: Tstrata_types_Result_1c3ddf09;
let mut r_185: Tstrata_types_QueryId;
let mut t_186: Tstrata_types_ObjectTypeId;
let mut t_187: Tstd_Option_28e54c83;
let mut t_188: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_189: Arc<Vec<Arc<String>>>;
let mut t_190: Tstd_Set_284063f7;
let mut t_191: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_192: Tstd_Option_e029f5cd;
let mut t_193: Tstd_Option_b7a94a80;
let mut t_194: Tstd_Option_a1c65d1b;
let mut t_195: Tstd_Option_1397fb54;
let mut t_196: Tstrata_types_QueryDef;
let mut t_197: Tstrata_types_SchemaChange;
let mut t_198: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_199: Tstrata_types_Result_1c3ddf09;
let mut r_203: Tstrata_types_QueryId;
let mut t_204: Tstrata_types_ObjectTypeId;
let mut t_205: Tstd_Option_28e54c83;
let mut t_206: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_207: Arc<Vec<Arc<String>>>;
let mut t_208: Tstd_Set_284063f7;
let mut t_209: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_210: Tstd_Option_e029f5cd;
let mut t_211: Tstd_Option_b7a94a80;
let mut t_212: Tstd_Option_a1c65d1b;
let mut t_213: Tstd_Option_1397fb54;
let mut t_214: Tstrata_types_QueryDef;
let mut t_215: Tstrata_types_SchemaChange;
let mut t_216: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_217: Tstrata_types_Result_1c3ddf09;
let mut r_221: Tstrata_types_QueryId;
let mut t_222: Tstrata_types_ObjectTypeId;
let mut t_223: Tstd_Option_28e54c83;
let mut t_224: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_225: Arc<Vec<Arc<String>>>;
let mut t_226: Tstd_Set_284063f7;
let mut t_227: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_228: Tstd_Option_e029f5cd;
let mut t_229: Tstd_Option_b7a94a80;
let mut t_230: Tstd_Option_a1c65d1b;
let mut t_231: Tstd_Option_1397fb54;
let mut t_232: Tstrata_types_QueryDef;
let mut t_233: Tstrata_types_SchemaChange;
let mut t_234: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_235: Tstrata_types_Result_1c3ddf09;
let mut r_239: Tstrata_types_QueryId;
let mut t_240: Tstrata_types_ObjectTypeId;
let mut t_241: Tstd_Option_28e54c83;
let mut t_242: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_243: Arc<Vec<Arc<String>>>;
let mut t_244: Tstd_Set_284063f7;
let mut t_245: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_246: Tstd_Option_e029f5cd;
let mut t_247: Tstd_Option_b7a94a80;
let mut t_248: Tstd_Option_a1c65d1b;
let mut t_249: Tstd_Option_1397fb54;
let mut t_250: Tstrata_types_QueryDef;
let mut t_251: Tstrata_types_SchemaChange;
let mut t_252: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_253: Tstrata_types_Result_1c3ddf09;
let mut r_257: Tstrata_types_QueryId;
let mut t_258: Tstrata_types_ObjectTypeId;
let mut t_259: Tstd_Option_28e54c83;
let mut t_260: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_261: Arc<Vec<Arc<String>>>;
let mut t_262: Tstd_Set_284063f7;
let mut t_263: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_264: Tstd_Option_e029f5cd;
let mut t_265: Tstd_Option_b7a94a80;
let mut t_266: Tstd_Option_a1c65d1b;
let mut t_267: Tstd_Option_1397fb54;
let mut t_268: Tstrata_types_QueryDef;
let mut t_269: Tstrata_types_SchemaChange;
let mut t_270: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_271: Tstrata_types_Result_1c3ddf09;
let mut r_275: Tstrata_types_QueryId;
let mut t_276: Tstrata_types_ObjectTypeId;
let mut t_277: Tstd_Option_28e54c83;
let mut t_278: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_279: Arc<Vec<Arc<String>>>;
let mut t_280: Tstd_Set_284063f7;
let mut t_281: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_282: Tstd_Option_e029f5cd;
let mut t_283: Tstd_Option_b7a94a80;
let mut t_284: Tstd_Option_a1c65d1b;
let mut t_285: Tstd_Option_1397fb54;
let mut t_286: Tstrata_types_QueryDef;
let mut t_287: Tstrata_types_SchemaChange;
let mut t_288: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_289: Tstrata_types_Result_1c3ddf09;
let mut r_293: Tstrata_types_QueryId;
let mut t_294: Tstrata_types_ObjectTypeId;
let mut t_295: Tstd_Option_28e54c83;
let mut t_296: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_297: Arc<Vec<Arc<String>>>;
let mut t_298: Tstd_Set_284063f7;
let mut t_299: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_300: Tstd_Option_e029f5cd;
let mut t_301: Tstd_Option_b7a94a80;
let mut t_302: Tstd_Option_a1c65d1b;
let mut t_303: Tstd_Option_1397fb54;
let mut t_304: Tstrata_types_QueryDef;
let mut t_305: Tstrata_types_SchemaChange;
let mut t_306: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_307: Tstrata_types_Result_1c3ddf09;
let mut r_311: Tstrata_types_QueryId;
let mut t_312: Tstrata_types_ObjectTypeId;
let mut t_313: Tstd_Option_28e54c83;
let mut t_314: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_315: Arc<Vec<Arc<String>>>;
let mut t_316: Tstd_Set_284063f7;
let mut t_317: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_318: Tstd_Option_e029f5cd;
let mut t_319: Tstd_Option_b7a94a80;
let mut t_320: Tstd_Option_a1c65d1b;
let mut t_321: Tstd_Option_1397fb54;
let mut t_322: Tstrata_types_QueryDef;
let mut t_323: Tstrata_types_SchemaChange;
let mut t_324: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_325: Tstrata_types_Result_1c3ddf09;
let mut r_329: Tstrata_types_QueryId;
let mut t_330: Tstrata_types_ObjectTypeId;
let mut t_331: Tstd_Option_28e54c83;
let mut t_332: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_333: Arc<Vec<Arc<String>>>;
let mut t_334: Tstd_Set_284063f7;
let mut t_335: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_336: Tstd_Option_e029f5cd;
let mut t_337: Tstd_Option_b7a94a80;
let mut t_338: Tstd_Option_a1c65d1b;
let mut t_339: Tstd_Option_1397fb54;
let mut t_340: Tstrata_types_QueryDef;
let mut t_341: Tstrata_types_SchemaChange;
let mut t_342: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_343: Tstrata_types_Result_1c3ddf09;
let mut r_347: Tstrata_types_QueryId;
let mut t_348: Tstrata_types_ObjectTypeId;
let mut t_349: Tstd_Option_28e54c83;
let mut t_350: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_351: Arc<Vec<Arc<String>>>;
let mut t_352: Tstd_Set_284063f7;
let mut t_353: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_354: Tstd_Option_e029f5cd;
let mut t_355: Tstd_Option_b7a94a80;
let mut t_356: Tstd_Option_a1c65d1b;
let mut t_357: Tstd_Option_1397fb54;
let mut t_358: Tstrata_types_QueryDef;
let mut t_359: Tstrata_types_SchemaChange;
let mut t_360: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_361: Tstrata_types_Result_1c3ddf09;
let mut r_365: Tstrata_types_QueryId;
let mut t_366: Tstrata_types_ObjectTypeId;
let mut t_367: Tstd_Option_28e54c83;
let mut t_368: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_369: Arc<Vec<Arc<String>>>;
let mut t_370: Tstd_Set_284063f7;
let mut t_371: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_372: Tstd_Option_e029f5cd;
let mut t_373: Tstd_Option_b7a94a80;
let mut t_374: Tstd_Option_a1c65d1b;
let mut t_375: Tstd_Option_1397fb54;
let mut t_376: Tstrata_types_QueryDef;
let mut t_377: Tstrata_types_SchemaChange;
let mut t_378: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_379: Tstrata_types_Result_1c3ddf09;
let mut r_383: Tstrata_types_QueryId;
let mut t_384: Tstrata_types_ObjectTypeId;
let mut t_385: Tstd_Option_28e54c83;
let mut t_386: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_387: Arc<Vec<Arc<String>>>;
let mut t_388: Tstd_Set_284063f7;
let mut t_389: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_390: Tstd_Option_e029f5cd;
let mut t_391: Tstd_Option_b7a94a80;
let mut t_392: Tstd_Option_a1c65d1b;
let mut t_393: Tstd_Option_1397fb54;
let mut t_394: Tstrata_types_QueryDef;
let mut t_395: Tstrata_types_SchemaChange;
let mut t_396: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_397: Tstrata_types_Result_1c3ddf09;
let mut r_401: Tstrata_types_QueryId;
let mut t_402: Tstrata_types_ObjectTypeId;
let mut t_403: Tstd_Option_28e54c83;
let mut t_404: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_405: Arc<Vec<Arc<String>>>;
let mut t_406: Tstd_Set_284063f7;
let mut t_407: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_408: Tstd_Option_e029f5cd;
let mut t_409: Tstd_Option_b7a94a80;
let mut t_410: Tstd_Option_a1c65d1b;
let mut t_411: Tstd_Option_1397fb54;
let mut t_412: Tstrata_types_QueryDef;
let mut t_413: Tstrata_types_SchemaChange;
let mut t_414: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_415: Tstrata_types_Result_1c3ddf09;
let mut r_419: Tstrata_types_QueryId;
let mut t_420: Tstrata_types_ObjectTypeId;
let mut t_421: Tstd_Option_28e54c83;
let mut t_422: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_423: Arc<Vec<Arc<String>>>;
let mut t_424: Tstd_Set_284063f7;
let mut t_425: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_426: Tstd_Option_e029f5cd;
let mut t_427: Tstd_Option_b7a94a80;
let mut t_428: Tstd_Option_a1c65d1b;
let mut t_429: Tstd_Option_1397fb54;
let mut t_430: Tstrata_types_QueryDef;
let mut t_431: Tstrata_types_SchemaChange;
let mut t_432: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_433: Tstrata_types_Result_1c3ddf09;
let mut r_437: Tstrata_types_QueryId;
let mut t_438: Tstrata_types_ObjectTypeId;
let mut t_439: Tstd_Option_28e54c83;
let mut t_440: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_441: Arc<Vec<Arc<String>>>;
let mut t_442: Tstd_Set_284063f7;
let mut t_443: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_444: Tstd_Option_e029f5cd;
let mut t_445: Tstd_Option_b7a94a80;
let mut t_446: Tstd_Option_a1c65d1b;
let mut t_447: Tstd_Option_1397fb54;
let mut t_448: Tstrata_types_QueryDef;
let mut t_449: Tstrata_types_SchemaChange;
let mut t_450: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_451: Tstrata_types_Result_1c3ddf09;
let mut r_455: Tstrata_types_QueryId;
let mut t_456: Tstrata_types_ObjectTypeId;
let mut t_457: Tstd_Option_28e54c83;
let mut t_458: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_459: Arc<Vec<Arc<String>>>;
let mut t_460: Tstd_Set_284063f7;
let mut t_461: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_462: Tstd_Option_e029f5cd;
let mut t_463: Tstd_Option_b7a94a80;
let mut t_464: Tstd_Option_a1c65d1b;
let mut t_465: Tstd_Option_1397fb54;
let mut t_466: Tstrata_types_QueryDef;
let mut t_467: Tstrata_types_SchemaChange;
let mut t_468: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_469: Tstrata_types_Result_1c3ddf09;
let mut r_473: Tstrata_types_QueryId;
let mut t_474: Tstrata_types_ObjectTypeId;
let mut t_475: Tstd_Option_28e54c83;
let mut t_476: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_477: Arc<Vec<Arc<String>>>;
let mut t_478: Tstd_Set_284063f7;
let mut t_479: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_480: Tstd_Option_e029f5cd;
let mut t_481: Tstd_Option_b7a94a80;
let mut t_482: Tstd_Option_a1c65d1b;
let mut t_483: Tstd_Option_1397fb54;
let mut t_484: Tstrata_types_QueryDef;
let mut t_485: Tstrata_types_SchemaChange;
let mut t_486: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_487: Tstrata_types_Result_1c3ddf09;
let mut r_491: Tstrata_types_QueryId;
let mut t_492: Tstrata_types_ObjectTypeId;
let mut t_493: Tstd_Option_28e54c83;
let mut t_494: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_495: Arc<Vec<Arc<String>>>;
let mut t_496: Tstd_Set_284063f7;
let mut t_497: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_498: Tstd_Option_e029f5cd;
let mut t_499: Tstd_Option_b7a94a80;
let mut t_500: Tstd_Option_a1c65d1b;
let mut t_501: Tstd_Option_1397fb54;
let mut t_502: Tstrata_types_QueryDef;
let mut t_503: Tstrata_types_SchemaChange;
let mut t_504: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_506: Arc<dyn Fn(Tstrata_types_SchemaChange) -> Tstrata_types_SchemaChange>;
let mut t_507: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_508: u64;
let mut t_509: u64;
t_0 = k_strata_verification_lean_fixture_queries_ad53c6bc_ka2c51432();
t_1 = k_strata_kernel_model_QueryId_new_c545d61a(__nm_ta03ff0155a78756a());
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
let mut v_2: Tstrata_types_QueryId;
v_2 = __f0;
r_5 = v_2;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
let mut r_4: Tstrata_types_QueryId;
__nm_fail("strata.verification.lean.fixture_queries", &*{"fixture identifiers are valid"});
r_5 = r_4;
}
_ => {
__nm_trap();
}
}
}
t_6 = k_strata_verification_lean_item_b13d8266(0u8);
t_7 = __nm_c1cb97e7aea4839a7();
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_9 = k_strata_verification_lean_fixture_queries_ad53c6bc_kbb51a74e();
t_10 = k_std_set_of_array_7ceb5b19_u(t_8, t_9);
t_11 = k_strata_verification_lean_fixture_queries_ad53c6bc_k34bab357();
t_12 = __nm_c7b2276ccfbf317bf();
t_13 = __nm_cf63642b0f68bb548();
t_14 = __nm_c47aed6b0e14f986c();
t_15 = __nm_c8d5ad45241275453();
t_16 = Tstrata_types_QueryDef { f_0: r_5, f_1: t_6, f_2: t_7, f_3: t_10, f_4: t_11, f_5: t_12, f_6: t_13, f_7: t_14, f_8: t_15 };
t_17 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_16)) };
t_18 = { let mut __t = t_0; let __v = t_17; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_19 = k_strata_kernel_model_QueryId_new_c545d61a(__nm_tb77236606967a284());
{ let __nm_s = t_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
let mut v_20: Tstrata_types_QueryId;
v_20 = __f0;
r_23 = v_20;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
let mut r_22: Tstrata_types_QueryId;
__nm_fail("strata.verification.lean.fixture_queries", &*{"fixture identifiers are valid"});
r_23 = r_22;
}
_ => {
__nm_trap();
}
}
}
t_24 = k_strata_verification_lean_item_b13d8266(0u8);
t_25 = k_strata_verification_lean_fixture_queries_ad53c6bc_k512d0cc2();
t_26 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_27 = k_strata_verification_lean_fixture_queries_ad53c6bc_k75bd5980();
t_28 = k_std_set_of_array_7ceb5b19_u(t_26, t_27);
t_29 = k_strata_verification_lean_fixture_queries_ad53c6bc_k13a3ea41();
t_30 = k_strata_verification_lean_fixture_queries_ad53c6bc_kaeb68e26();
t_31 = __nm_cf63642b0f68bb548();
t_32 = __nm_c47aed6b0e14f986c();
t_33 = __nm_c8d5ad45241275453();
t_34 = Tstrata_types_QueryDef { f_0: r_23, f_1: t_24, f_2: t_25, f_3: t_28, f_4: t_29, f_5: t_30, f_6: t_31, f_7: t_32, f_8: t_33 };
t_35 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_34)) };
t_36 = { let mut __t = t_18; let __v = t_35; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_37 = k_strata_kernel_model_QueryId_new_c545d61a(__nm_t6ec7fc5bdffb5550());
{ let __nm_s = t_37;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
let mut v_38: Tstrata_types_QueryId;
v_38 = __f0;
r_41 = v_38;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
let mut r_40: Tstrata_types_QueryId;
__nm_fail("strata.verification.lean.fixture_queries", &*{"fixture identifiers are valid"});
r_41 = r_40;
}
_ => {
__nm_trap();
}
}
}
t_42 = k_strata_verification_lean_part_4e1f474d(0u8);
t_43 = __nm_c1cb97e7aea4839a7();
t_44 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_45 = k_strata_verification_lean_fixture_queries_ad53c6bc_kbb51a74e();
t_46 = k_std_set_of_array_7ceb5b19_u(t_44, t_45);
t_47 = k_strata_verification_lean_fixture_queries_ad53c6bc_k1f0551f7();
t_48 = __nm_c7b2276ccfbf317bf();
t_49 = __nm_cf63642b0f68bb548();
t_50 = __nm_c47aed6b0e14f986c();
t_51 = __nm_c8d5ad45241275453();
t_52 = Tstrata_types_QueryDef { f_0: r_41, f_1: t_42, f_2: t_43, f_3: t_46, f_4: t_47, f_5: t_48, f_6: t_49, f_7: t_50, f_8: t_51 };
t_53 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_52)) };
t_54 = { let mut __t = t_36; let __v = t_53; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_55 = k_strata_kernel_model_QueryId_new_c545d61a(__nm_t0ab91f08f8902b43());
{ let __nm_s = t_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
let mut v_56: Tstrata_types_QueryId;
v_56 = __f0;
r_59 = v_56;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
let mut r_58: Tstrata_types_QueryId;
__nm_fail("strata.verification.lean.fixture_queries", &*{"fixture identifiers are valid"});
r_59 = r_58;
}
_ => {
__nm_trap();
}
}
}
t_60 = k_strata_verification_lean_ticket_7ef6042d(0u8);
t_61 = k_strata_verification_lean_fixture_queries_ad53c6bc_ka8309f87();
t_62 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_63 = k_strata_verification_lean_fixture_queries_ad53c6bc_kbb51a74e();
t_64 = k_std_set_of_array_7ceb5b19_u(t_62, t_63);
t_65 = k_strata_verification_lean_fixture_queries_ad53c6bc_ka35b780f();
t_66 = k_strata_verification_lean_fixture_queries_ad53c6bc_kdaee912c();
t_67 = __nm_cf63642b0f68bb548();
t_68 = __nm_c47aed6b0e14f986c();
t_69 = __nm_c8d5ad45241275453();
t_70 = Tstrata_types_QueryDef { f_0: r_59, f_1: t_60, f_2: t_61, f_3: t_64, f_4: t_65, f_5: t_66, f_6: t_67, f_7: t_68, f_8: t_69 };
t_71 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_70)) };
t_72 = { let mut __t = t_54; let __v = t_71; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_73 = k_strata_kernel_model_QueryId_new_c545d61a(__nm_tca97b8cb9d38587d());
{ let __nm_s = t_73;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
let mut v_74: Tstrata_types_QueryId;
v_74 = __f0;
r_77 = v_74;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
let mut r_76: Tstrata_types_QueryId;
__nm_fail("strata.verification.lean.fixture_queries", &*{"fixture identifiers are valid"});
r_77 = r_76;
}
_ => {
__nm_trap();
}
}
}
t_78 = k_strata_verification_lean_item_b13d8266(0u8);
t_79 = __nm_c1cb97e7aea4839a7();
t_80 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_81 = k_strata_verification_lean_fixture_queries_ad53c6bc_kbb51a74e();
t_82 = k_std_set_of_array_7ceb5b19_u(t_80, t_81);
t_83 = k_strata_verification_lean_fixture_queries_ad53c6bc_kedd5525a();
t_84 = __nm_c7b2276ccfbf317bf();
t_85 = __nm_cf63642b0f68bb548();
t_86 = __nm_c47aed6b0e14f986c();
t_87 = __nm_c8d5ad45241275453();
t_88 = Tstrata_types_QueryDef { f_0: r_77, f_1: t_78, f_2: t_79, f_3: t_82, f_4: t_83, f_5: t_84, f_6: t_85, f_7: t_86, f_8: t_87 };
t_89 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_88)) };
t_90 = { let mut __t = t_72; let __v = t_89; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_91 = k_strata_kernel_model_QueryId_new_c545d61a(__nm_td3b58224656e682c());
{ let __nm_s = t_91;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
let mut v_92: Tstrata_types_QueryId;
v_92 = __f0;
r_95 = v_92;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
let mut r_94: Tstrata_types_QueryId;
__nm_fail("strata.verification.lean.fixture_queries", &*{"fixture identifiers are valid"});
r_95 = r_94;
}
_ => {
__nm_trap();
}
}
}
t_96 = k_strata_verification_lean_item_b13d8266(0u8);
t_97 = __nm_c1cb97e7aea4839a7();
t_98 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_99 = k_strata_verification_lean_fixture_queries_ad53c6bc_kbb51a74e();
t_100 = k_std_set_of_array_7ceb5b19_u(t_98, t_99);
t_101 = k_strata_verification_lean_fixture_queries_ad53c6bc_kedd5525a();
t_102 = k_strata_verification_lean_fixture_queries_ad53c6bc_kaeb68e26();
t_103 = __nm_cf63642b0f68bb548();
t_104 = __nm_c47aed6b0e14f986c();
t_105 = __nm_c8d5ad45241275453();
t_106 = Tstrata_types_QueryDef { f_0: r_95, f_1: t_96, f_2: t_97, f_3: t_100, f_4: t_101, f_5: t_102, f_6: t_103, f_7: t_104, f_8: t_105 };
t_107 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_106)) };
t_108 = { let mut __t = t_90; let __v = t_107; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_109 = k_strata_kernel_model_QueryId_new_c545d61a(__nm_tda7d143d58bdd290());
{ let __nm_s = t_109;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
let mut v_110: Tstrata_types_QueryId;
v_110 = __f0;
r_113 = v_110;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
let mut r_112: Tstrata_types_QueryId;
__nm_fail("strata.verification.lean.fixture_queries", &*{"fixture identifiers are valid"});
r_113 = r_112;
}
_ => {
__nm_trap();
}
}
}
t_114 = k_strata_verification_lean_item_b13d8266(0u8);
t_115 = k_strata_verification_lean_fixture_queries_ad53c6bc_k7c5b8df0();
t_116 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_117 = k_strata_verification_lean_fixture_queries_ad53c6bc_k013eb318();
t_118 = k_std_set_of_array_7ceb5b19_u(t_116, t_117);
t_119 = k_strata_verification_lean_fixture_queries_ad53c6bc_k6e3c409a();
t_120 = __nm_c7b2276ccfbf317bf();
t_121 = __nm_cf63642b0f68bb548();
t_122 = __nm_c47aed6b0e14f986c();
t_123 = __nm_c8d5ad45241275453();
t_124 = Tstrata_types_QueryDef { f_0: r_113, f_1: t_114, f_2: t_115, f_3: t_118, f_4: t_119, f_5: t_120, f_6: t_121, f_7: t_122, f_8: t_123 };
t_125 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_124)) };
t_126 = { let mut __t = t_108; let __v = t_125; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_127 = k_strata_kernel_model_QueryId_new_c545d61a(__nm_t934c7abc2d574053());
{ let __nm_s = t_127;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
let mut v_128: Tstrata_types_QueryId;
v_128 = __f0;
r_131 = v_128;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
let mut r_130: Tstrata_types_QueryId;
__nm_fail("strata.verification.lean.fixture_queries", &*{"fixture identifiers are valid"});
r_131 = r_130;
}
_ => {
__nm_trap();
}
}
}
t_132 = k_strata_verification_lean_item_b13d8266(0u8);
t_133 = k_strata_verification_lean_fixture_queries_ad53c6bc_ke5019d33();
t_134 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_135 = k_strata_verification_lean_fixture_queries_ad53c6bc_kfb0ee748();
t_136 = k_std_set_of_array_7ceb5b19_u(t_134, t_135);
t_137 = k_strata_verification_lean_fixture_queries_ad53c6bc_kedd5525a();
t_138 = __nm_c7b2276ccfbf317bf();
t_139 = __nm_cf63642b0f68bb548();
t_140 = __nm_c47aed6b0e14f986c();
t_141 = __nm_c8d5ad45241275453();
t_142 = Tstrata_types_QueryDef { f_0: r_131, f_1: t_132, f_2: t_133, f_3: t_136, f_4: t_137, f_5: t_138, f_6: t_139, f_7: t_140, f_8: t_141 };
t_143 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_142)) };
t_144 = { let mut __t = t_126; let __v = t_143; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_145 = k_strata_kernel_model_QueryId_new_c545d61a(__nm_tf03b0a0b86661b3f());
{ let __nm_s = t_145;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
let mut v_146: Tstrata_types_QueryId;
v_146 = __f0;
r_149 = v_146;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
let mut r_148: Tstrata_types_QueryId;
__nm_fail("strata.verification.lean.fixture_queries", &*{"fixture identifiers are valid"});
r_149 = r_148;
}
_ => {
__nm_trap();
}
}
}
t_150 = k_strata_verification_lean_item_b13d8266(0u8);
t_151 = k_strata_verification_lean_fixture_queries_ad53c6bc_kdbaca51c();
t_152 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_153 = k_strata_verification_lean_fixture_queries_ad53c6bc_kbb51a74e();
t_154 = k_std_set_of_array_7ceb5b19_u(t_152, t_153);
t_155 = k_strata_verification_lean_fixture_queries_ad53c6bc_kedd5525a();
t_156 = k_strata_verification_lean_fixture_queries_ad53c6bc_kdaee912c();
t_157 = __nm_cf63642b0f68bb548();
t_158 = __nm_c47aed6b0e14f986c();
t_159 = __nm_c8d5ad45241275453();
t_160 = Tstrata_types_QueryDef { f_0: r_149, f_1: t_150, f_2: t_151, f_3: t_154, f_4: t_155, f_5: t_156, f_6: t_157, f_7: t_158, f_8: t_159 };
t_161 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_160)) };
t_162 = { let mut __t = t_144; let __v = t_161; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_163 = k_strata_kernel_model_QueryId_new_c545d61a(__nm_tc63e88ae08a9c426());
{ let __nm_s = t_163;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
let mut v_164: Tstrata_types_QueryId;
v_164 = __f0;
r_167 = v_164;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
let mut r_166: Tstrata_types_QueryId;
__nm_fail("strata.verification.lean.fixture_queries", &*{"fixture identifiers are valid"});
r_167 = r_166;
}
_ => {
__nm_trap();
}
}
}
t_168 = k_strata_verification_lean_item_b13d8266(0u8);
t_169 = k_strata_verification_lean_fixture_queries_ad53c6bc_ke5019d33();
t_170 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_171 = k_strata_verification_lean_fixture_queries_ad53c6bc_kfb0ee748();
t_172 = k_std_set_of_array_7ceb5b19_u(t_170, t_171);
t_173 = k_strata_verification_lean_fixture_queries_ad53c6bc_k34bab357();
t_174 = k_strata_verification_lean_fixture_queries_ad53c6bc_kaeb68e26();
t_175 = __nm_cf63642b0f68bb548();
t_176 = __nm_c47aed6b0e14f986c();
t_177 = __nm_c8d5ad45241275453();
t_178 = Tstrata_types_QueryDef { f_0: r_167, f_1: t_168, f_2: t_169, f_3: t_172, f_4: t_173, f_5: t_174, f_6: t_175, f_7: t_176, f_8: t_177 };
t_179 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_178)) };
t_180 = { let mut __t = t_162; let __v = t_179; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_181 = k_strata_kernel_model_QueryId_new_c545d61a(__nm_t3c1f038914510f37());
{ let __nm_s = t_181;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
let mut v_182: Tstrata_types_QueryId;
v_182 = __f0;
r_185 = v_182;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
let mut r_184: Tstrata_types_QueryId;
__nm_fail("strata.verification.lean.fixture_queries", &*{"fixture identifiers are valid"});
r_185 = r_184;
}
_ => {
__nm_trap();
}
}
}
t_186 = k_strata_verification_lean_item_b13d8266(0u8);
t_187 = k_strata_verification_lean_fixture_queries_ad53c6bc_k92cb0d8c();
t_188 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_189 = k_strata_verification_lean_fixture_queries_ad53c6bc_kbb51a74e();
t_190 = k_std_set_of_array_7ceb5b19_u(t_188, t_189);
t_191 = k_strata_verification_lean_fixture_queries_ad53c6bc_k34bab357();
t_192 = __nm_c7b2276ccfbf317bf();
t_193 = __nm_cf63642b0f68bb548();
t_194 = __nm_c47aed6b0e14f986c();
t_195 = __nm_c8d5ad45241275453();
t_196 = Tstrata_types_QueryDef { f_0: r_185, f_1: t_186, f_2: t_187, f_3: t_190, f_4: t_191, f_5: t_192, f_6: t_193, f_7: t_194, f_8: t_195 };
t_197 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_196)) };
t_198 = { let mut __t = t_180; let __v = t_197; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_199 = k_strata_kernel_model_QueryId_new_c545d61a(__nm_t35e0454eb8f3fdb2());
{ let __nm_s = t_199;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
let mut v_200: Tstrata_types_QueryId;
v_200 = __f0;
r_203 = v_200;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
let mut r_202: Tstrata_types_QueryId;
__nm_fail("strata.verification.lean.fixture_queries", &*{"fixture identifiers are valid"});
r_203 = r_202;
}
_ => {
__nm_trap();
}
}
}
t_204 = k_strata_verification_lean_item_b13d8266(0u8);
t_205 = k_strata_verification_lean_fixture_queries_ad53c6bc_k5e59c168();
t_206 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_207 = k_strata_verification_lean_fixture_queries_ad53c6bc_kbb51a74e();
t_208 = k_std_set_of_array_7ceb5b19_u(t_206, t_207);
t_209 = k_strata_verification_lean_fixture_queries_ad53c6bc_kedd5525a();
t_210 = __nm_c7b2276ccfbf317bf();
t_211 = __nm_cf63642b0f68bb548();
t_212 = __nm_c47aed6b0e14f986c();
t_213 = __nm_c8d5ad45241275453();
t_214 = Tstrata_types_QueryDef { f_0: r_203, f_1: t_204, f_2: t_205, f_3: t_208, f_4: t_209, f_5: t_210, f_6: t_211, f_7: t_212, f_8: t_213 };
t_215 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_214)) };
t_216 = { let mut __t = t_198; let __v = t_215; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_217 = k_strata_kernel_model_QueryId_new_c545d61a(__nm_ta248963b624926d0());
{ let __nm_s = t_217;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
let mut v_218: Tstrata_types_QueryId;
v_218 = __f0;
r_221 = v_218;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
let mut r_220: Tstrata_types_QueryId;
__nm_fail("strata.verification.lean.fixture_queries", &*{"fixture identifiers are valid"});
r_221 = r_220;
}
_ => {
__nm_trap();
}
}
}
t_222 = k_strata_verification_lean_item_b13d8266(0u8);
t_223 = k_strata_verification_lean_fixture_queries_ad53c6bc_k61c9259c();
t_224 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_225 = k_strata_verification_lean_fixture_queries_ad53c6bc_kfb0ee748();
t_226 = k_std_set_of_array_7ceb5b19_u(t_224, t_225);
t_227 = k_strata_verification_lean_fixture_queries_ad53c6bc_kedd5525a();
t_228 = __nm_c7b2276ccfbf317bf();
t_229 = __nm_cf63642b0f68bb548();
t_230 = __nm_c47aed6b0e14f986c();
t_231 = __nm_c8d5ad45241275453();
t_232 = Tstrata_types_QueryDef { f_0: r_221, f_1: t_222, f_2: t_223, f_3: t_226, f_4: t_227, f_5: t_228, f_6: t_229, f_7: t_230, f_8: t_231 };
t_233 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_232)) };
t_234 = { let mut __t = t_216; let __v = t_233; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_235 = k_strata_kernel_model_QueryId_new_c545d61a(__nm_t8afff1a16e00ec3f());
{ let __nm_s = t_235;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
let mut v_236: Tstrata_types_QueryId;
v_236 = __f0;
r_239 = v_236;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
let mut r_238: Tstrata_types_QueryId;
__nm_fail("strata.verification.lean.fixture_queries", &*{"fixture identifiers are valid"});
r_239 = r_238;
}
_ => {
__nm_trap();
}
}
}
t_240 = k_strata_verification_lean_item_b13d8266(0u8);
t_241 = k_strata_verification_lean_fixture_queries_ad53c6bc_kf2909660();
t_242 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_243 = k_strata_verification_lean_fixture_queries_ad53c6bc_k10f08744();
t_244 = k_std_set_of_array_7ceb5b19_u(t_242, t_243);
t_245 = k_strata_verification_lean_fixture_queries_ad53c6bc_kedd5525a();
t_246 = k_strata_verification_lean_fixture_queries_ad53c6bc_kcd42ed32();
t_247 = __nm_cf63642b0f68bb548();
t_248 = __nm_c47aed6b0e14f986c();
t_249 = __nm_c8d5ad45241275453();
t_250 = Tstrata_types_QueryDef { f_0: r_239, f_1: t_240, f_2: t_241, f_3: t_244, f_4: t_245, f_5: t_246, f_6: t_247, f_7: t_248, f_8: t_249 };
t_251 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_250)) };
t_252 = { let mut __t = t_234; let __v = t_251; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_253 = k_strata_kernel_model_QueryId_new_c545d61a(__nm_t3b338e7e44621101());
{ let __nm_s = t_253;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
let mut v_254: Tstrata_types_QueryId;
v_254 = __f0;
r_257 = v_254;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
let mut r_256: Tstrata_types_QueryId;
__nm_fail("strata.verification.lean.fixture_queries", &*{"fixture identifiers are valid"});
r_257 = r_256;
}
_ => {
__nm_trap();
}
}
}
t_258 = k_strata_verification_lean_item_b13d8266(0u8);
t_259 = k_strata_verification_lean_fixture_queries_ad53c6bc_k0bb557b7();
t_260 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_261 = k_strata_verification_lean_fixture_queries_ad53c6bc_kef7ac27a();
t_262 = k_std_set_of_array_7ceb5b19_u(t_260, t_261);
t_263 = k_strata_verification_lean_fixture_queries_ad53c6bc_k34bab357();
t_264 = __nm_c7b2276ccfbf317bf();
t_265 = __nm_cf63642b0f68bb548();
t_266 = __nm_c47aed6b0e14f986c();
t_267 = __nm_c8d5ad45241275453();
t_268 = Tstrata_types_QueryDef { f_0: r_257, f_1: t_258, f_2: t_259, f_3: t_262, f_4: t_263, f_5: t_264, f_6: t_265, f_7: t_266, f_8: t_267 };
t_269 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_268)) };
t_270 = { let mut __t = t_252; let __v = t_269; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_271 = k_strata_kernel_model_QueryId_new_c545d61a(__nm_tfc1a5e9ba2aa552d());
{ let __nm_s = t_271;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
let mut v_272: Tstrata_types_QueryId;
v_272 = __f0;
r_275 = v_272;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
let mut r_274: Tstrata_types_QueryId;
__nm_fail("strata.verification.lean.fixture_queries", &*{"fixture identifiers are valid"});
r_275 = r_274;
}
_ => {
__nm_trap();
}
}
}
t_276 = k_strata_verification_lean_item_b13d8266(0u8);
t_277 = k_strata_verification_lean_fixture_queries_ad53c6bc_kab09f597();
t_278 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_279 = k_strata_verification_lean_fixture_queries_ad53c6bc_kbb51a74e();
t_280 = k_std_set_of_array_7ceb5b19_u(t_278, t_279);
t_281 = k_strata_verification_lean_fixture_queries_ad53c6bc_kedd5525a();
t_282 = __nm_c7b2276ccfbf317bf();
t_283 = __nm_cf63642b0f68bb548();
t_284 = __nm_c47aed6b0e14f986c();
t_285 = __nm_c8d5ad45241275453();
t_286 = Tstrata_types_QueryDef { f_0: r_275, f_1: t_276, f_2: t_277, f_3: t_280, f_4: t_281, f_5: t_282, f_6: t_283, f_7: t_284, f_8: t_285 };
t_287 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_286)) };
t_288 = { let mut __t = t_270; let __v = t_287; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_289 = k_strata_kernel_model_QueryId_new_c545d61a(__nm_tdb427a8ec74a6466());
{ let __nm_s = t_289;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
let mut v_290: Tstrata_types_QueryId;
v_290 = __f0;
r_293 = v_290;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
let mut r_292: Tstrata_types_QueryId;
__nm_fail("strata.verification.lean.fixture_queries", &*{"fixture identifiers are valid"});
r_293 = r_292;
}
_ => {
__nm_trap();
}
}
}
t_294 = k_strata_verification_lean_item_b13d8266(0u8);
t_295 = k_strata_verification_lean_fixture_queries_ad53c6bc_ka3ae68f5();
t_296 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_297 = k_strata_verification_lean_fixture_queries_ad53c6bc_kfb0ee748();
t_298 = k_std_set_of_array_7ceb5b19_u(t_296, t_297);
t_299 = k_strata_verification_lean_fixture_queries_ad53c6bc_k83cd4e45();
t_300 = __nm_c7b2276ccfbf317bf();
t_301 = __nm_cf63642b0f68bb548();
t_302 = __nm_c47aed6b0e14f986c();
t_303 = __nm_c8d5ad45241275453();
t_304 = Tstrata_types_QueryDef { f_0: r_293, f_1: t_294, f_2: t_295, f_3: t_298, f_4: t_299, f_5: t_300, f_6: t_301, f_7: t_302, f_8: t_303 };
t_305 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_304)) };
t_306 = { let mut __t = t_288; let __v = t_305; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_307 = k_strata_kernel_model_QueryId_new_c545d61a(__nm_tab4233c747be8fd0());
{ let __nm_s = t_307;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
let mut v_308: Tstrata_types_QueryId;
v_308 = __f0;
r_311 = v_308;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
let mut r_310: Tstrata_types_QueryId;
__nm_fail("strata.verification.lean.fixture_queries", &*{"fixture identifiers are valid"});
r_311 = r_310;
}
_ => {
__nm_trap();
}
}
}
t_312 = k_strata_verification_lean_item_b13d8266(0u8);
t_313 = k_strata_verification_lean_fixture_queries_ad53c6bc_k9a73d680();
t_314 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_315 = k_strata_verification_lean_fixture_queries_ad53c6bc_k013eb318();
t_316 = k_std_set_of_array_7ceb5b19_u(t_314, t_315);
t_317 = k_strata_verification_lean_fixture_queries_ad53c6bc_k6e3c409a();
t_318 = k_strata_verification_lean_fixture_queries_ad53c6bc_kdaee912c();
t_319 = __nm_cf63642b0f68bb548();
t_320 = __nm_c47aed6b0e14f986c();
t_321 = __nm_c8d5ad45241275453();
t_322 = Tstrata_types_QueryDef { f_0: r_311, f_1: t_312, f_2: t_313, f_3: t_316, f_4: t_317, f_5: t_318, f_6: t_319, f_7: t_320, f_8: t_321 };
t_323 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_322)) };
t_324 = { let mut __t = t_306; let __v = t_323; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_325 = k_strata_kernel_model_QueryId_new_c545d61a(__nm_t5564a603d484244a());
{ let __nm_s = t_325;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
let mut v_326: Tstrata_types_QueryId;
v_326 = __f0;
r_329 = v_326;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
let mut r_328: Tstrata_types_QueryId;
__nm_fail("strata.verification.lean.fixture_queries", &*{"fixture identifiers are valid"});
r_329 = r_328;
}
_ => {
__nm_trap();
}
}
}
t_330 = k_strata_verification_lean_item_b13d8266(0u8);
t_331 = k_strata_verification_lean_fixture_queries_ad53c6bc_k85decfc8();
t_332 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_333 = k_strata_verification_lean_fixture_queries_ad53c6bc_kbb51a74e();
t_334 = k_std_set_of_array_7ceb5b19_u(t_332, t_333);
t_335 = k_strata_verification_lean_fixture_queries_ad53c6bc_kedd5525a();
t_336 = k_strata_verification_lean_fixture_queries_ad53c6bc_kaeb68e26();
t_337 = __nm_cf63642b0f68bb548();
t_338 = __nm_c47aed6b0e14f986c();
t_339 = __nm_c8d5ad45241275453();
t_340 = Tstrata_types_QueryDef { f_0: r_329, f_1: t_330, f_2: t_331, f_3: t_334, f_4: t_335, f_5: t_336, f_6: t_337, f_7: t_338, f_8: t_339 };
t_341 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_340)) };
t_342 = { let mut __t = t_324; let __v = t_341; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_343 = k_strata_kernel_model_QueryId_new_c545d61a(__nm_t5c5fc2964d52143f());
{ let __nm_s = t_343;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
let mut v_344: Tstrata_types_QueryId;
v_344 = __f0;
r_347 = v_344;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
let mut r_346: Tstrata_types_QueryId;
__nm_fail("strata.verification.lean.fixture_queries", &*{"fixture identifiers are valid"});
r_347 = r_346;
}
_ => {
__nm_trap();
}
}
}
t_348 = k_strata_verification_lean_item_b13d8266(0u8);
t_349 = k_strata_verification_lean_fixture_queries_ad53c6bc_kf47bb42d();
t_350 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_351 = k_strata_verification_lean_fixture_queries_ad53c6bc_kfe3d1772();
t_352 = k_std_set_of_array_7ceb5b19_u(t_350, t_351);
t_353 = k_strata_verification_lean_fixture_queries_ad53c6bc_kedd5525a();
t_354 = __nm_c7b2276ccfbf317bf();
t_355 = __nm_cf63642b0f68bb548();
t_356 = __nm_c47aed6b0e14f986c();
t_357 = __nm_c8d5ad45241275453();
t_358 = Tstrata_types_QueryDef { f_0: r_347, f_1: t_348, f_2: t_349, f_3: t_352, f_4: t_353, f_5: t_354, f_6: t_355, f_7: t_356, f_8: t_357 };
t_359 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_358)) };
t_360 = { let mut __t = t_342; let __v = t_359; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_361 = k_strata_kernel_model_QueryId_new_c545d61a(__nm_t6696d874fb3457cc());
{ let __nm_s = t_361;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
let mut v_362: Tstrata_types_QueryId;
v_362 = __f0;
r_365 = v_362;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
let mut r_364: Tstrata_types_QueryId;
__nm_fail("strata.verification.lean.fixture_queries", &*{"fixture identifiers are valid"});
r_365 = r_364;
}
_ => {
__nm_trap();
}
}
}
t_366 = k_strata_verification_lean_item_b13d8266(0u8);
t_367 = k_strata_verification_lean_fixture_queries_ad53c6bc_ka2d6d3a9();
t_368 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_369 = k_strata_verification_lean_fixture_queries_ad53c6bc_k9771436a();
t_370 = k_std_set_of_array_7ceb5b19_u(t_368, t_369);
t_371 = k_strata_verification_lean_fixture_queries_ad53c6bc_k34bab357();
t_372 = __nm_c7b2276ccfbf317bf();
t_373 = __nm_cf63642b0f68bb548();
t_374 = __nm_c47aed6b0e14f986c();
t_375 = __nm_c8d5ad45241275453();
t_376 = Tstrata_types_QueryDef { f_0: r_365, f_1: t_366, f_2: t_367, f_3: t_370, f_4: t_371, f_5: t_372, f_6: t_373, f_7: t_374, f_8: t_375 };
t_377 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_376)) };
t_378 = { let mut __t = t_360; let __v = t_377; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_379 = k_strata_kernel_model_QueryId_new_c545d61a(__nm_t36f37641e708b880());
{ let __nm_s = t_379;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
let mut v_380: Tstrata_types_QueryId;
v_380 = __f0;
r_383 = v_380;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
let mut r_382: Tstrata_types_QueryId;
__nm_fail("strata.verification.lean.fixture_queries", &*{"fixture identifiers are valid"});
r_383 = r_382;
}
_ => {
__nm_trap();
}
}
}
t_384 = k_strata_verification_lean_item_b13d8266(0u8);
t_385 = k_strata_verification_lean_fixture_queries_ad53c6bc_kf47bb42d();
t_386 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_387 = k_strata_verification_lean_fixture_queries_ad53c6bc_kfe3d1772();
t_388 = k_std_set_of_array_7ceb5b19_u(t_386, t_387);
t_389 = k_strata_verification_lean_fixture_queries_ad53c6bc_k6e3c409a();
t_390 = k_strata_verification_lean_fixture_queries_ad53c6bc_kaeb68e26();
t_391 = __nm_cf63642b0f68bb548();
t_392 = __nm_c47aed6b0e14f986c();
t_393 = __nm_c8d5ad45241275453();
t_394 = Tstrata_types_QueryDef { f_0: r_383, f_1: t_384, f_2: t_385, f_3: t_388, f_4: t_389, f_5: t_390, f_6: t_391, f_7: t_392, f_8: t_393 };
t_395 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_394)) };
t_396 = { let mut __t = t_378; let __v = t_395; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_397 = k_strata_kernel_model_QueryId_new_c545d61a(__nm_t528cd2a4d86701de());
{ let __nm_s = t_397;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
let mut v_398: Tstrata_types_QueryId;
v_398 = __f0;
r_401 = v_398;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
let mut r_400: Tstrata_types_QueryId;
__nm_fail("strata.verification.lean.fixture_queries", &*{"fixture identifiers are valid"});
r_401 = r_400;
}
_ => {
__nm_trap();
}
}
}
t_402 = k_strata_verification_lean_item_b13d8266(0u8);
t_403 = k_strata_verification_lean_fixture_queries_ad53c6bc_k8ed931a4();
t_404 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_405 = k_strata_verification_lean_fixture_queries_ad53c6bc_kbb51a74e();
t_406 = k_std_set_of_array_7ceb5b19_u(t_404, t_405);
t_407 = k_strata_verification_lean_fixture_queries_ad53c6bc_kedd5525a();
t_408 = __nm_c7b2276ccfbf317bf();
t_409 = __nm_cf63642b0f68bb548();
t_410 = __nm_c47aed6b0e14f986c();
t_411 = __nm_c8d5ad45241275453();
t_412 = Tstrata_types_QueryDef { f_0: r_401, f_1: t_402, f_2: t_403, f_3: t_406, f_4: t_407, f_5: t_408, f_6: t_409, f_7: t_410, f_8: t_411 };
t_413 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_412)) };
t_414 = { let mut __t = t_396; let __v = t_413; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_415 = k_strata_kernel_model_QueryId_new_c545d61a(__nm_ta3f0a213ee2113d8());
{ let __nm_s = t_415;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
let mut v_416: Tstrata_types_QueryId;
v_416 = __f0;
r_419 = v_416;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
let mut r_418: Tstrata_types_QueryId;
__nm_fail("strata.verification.lean.fixture_queries", &*{"fixture identifiers are valid"});
r_419 = r_418;
}
_ => {
__nm_trap();
}
}
}
t_420 = k_strata_verification_lean_item_b13d8266(0u8);
t_421 = k_strata_verification_lean_fixture_queries_ad53c6bc_kcdcfbe84();
t_422 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_423 = k_strata_verification_lean_fixture_queries_ad53c6bc_ka1a3d521();
t_424 = k_std_set_of_array_7ceb5b19_u(t_422, t_423);
t_425 = k_strata_verification_lean_fixture_queries_ad53c6bc_kedd5525a();
t_426 = __nm_c7b2276ccfbf317bf();
t_427 = __nm_cf63642b0f68bb548();
t_428 = __nm_c47aed6b0e14f986c();
t_429 = __nm_c8d5ad45241275453();
t_430 = Tstrata_types_QueryDef { f_0: r_419, f_1: t_420, f_2: t_421, f_3: t_424, f_4: t_425, f_5: t_426, f_6: t_427, f_7: t_428, f_8: t_429 };
t_431 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_430)) };
t_432 = { let mut __t = t_414; let __v = t_431; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_433 = k_strata_kernel_model_QueryId_new_c545d61a(__nm_t2ee4c7869b5d31cf());
{ let __nm_s = t_433;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
let mut v_434: Tstrata_types_QueryId;
v_434 = __f0;
r_437 = v_434;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
let mut r_436: Tstrata_types_QueryId;
__nm_fail("strata.verification.lean.fixture_queries", &*{"fixture identifiers are valid"});
r_437 = r_436;
}
_ => {
__nm_trap();
}
}
}
t_438 = k_strata_verification_lean_item_b13d8266(0u8);
t_439 = k_strata_verification_lean_fixture_queries_ad53c6bc_k2954dd5b();
t_440 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_441 = k_strata_verification_lean_fixture_queries_ad53c6bc_kfb0ee748();
t_442 = k_std_set_of_array_7ceb5b19_u(t_440, t_441);
t_443 = k_strata_verification_lean_fixture_queries_ad53c6bc_kedd5525a();
t_444 = __nm_c7b2276ccfbf317bf();
t_445 = __nm_cf63642b0f68bb548();
t_446 = __nm_c47aed6b0e14f986c();
t_447 = __nm_c8d5ad45241275453();
t_448 = Tstrata_types_QueryDef { f_0: r_437, f_1: t_438, f_2: t_439, f_3: t_442, f_4: t_443, f_5: t_444, f_6: t_445, f_7: t_446, f_8: t_447 };
t_449 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_448)) };
t_450 = { let mut __t = t_432; let __v = t_449; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_451 = k_strata_kernel_model_QueryId_new_c545d61a(__nm_t14729022aa1eab5c());
{ let __nm_s = t_451;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
let mut v_452: Tstrata_types_QueryId;
v_452 = __f0;
r_455 = v_452;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
let mut r_454: Tstrata_types_QueryId;
__nm_fail("strata.verification.lean.fixture_queries", &*{"fixture identifiers are valid"});
r_455 = r_454;
}
_ => {
__nm_trap();
}
}
}
t_456 = k_strata_verification_lean_item_b13d8266(0u8);
t_457 = k_strata_verification_lean_fixture_queries_ad53c6bc_k9017f73b();
t_458 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_459 = k_strata_verification_lean_fixture_queries_ad53c6bc_kfe3d1772();
t_460 = k_std_set_of_array_7ceb5b19_u(t_458, t_459);
t_461 = k_strata_verification_lean_fixture_queries_ad53c6bc_kedd5525a();
t_462 = __nm_c7b2276ccfbf317bf();
t_463 = __nm_cf63642b0f68bb548();
t_464 = __nm_c47aed6b0e14f986c();
t_465 = __nm_c8d5ad45241275453();
t_466 = Tstrata_types_QueryDef { f_0: r_455, f_1: t_456, f_2: t_457, f_3: t_460, f_4: t_461, f_5: t_462, f_6: t_463, f_7: t_464, f_8: t_465 };
t_467 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_466)) };
t_468 = { let mut __t = t_450; let __v = t_467; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_469 = k_strata_kernel_model_QueryId_new_c545d61a(__nm_tb5586069e069a165());
{ let __nm_s = t_469;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
let mut v_470: Tstrata_types_QueryId;
v_470 = __f0;
r_473 = v_470;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
let mut r_472: Tstrata_types_QueryId;
__nm_fail("strata.verification.lean.fixture_queries", &*{"fixture identifiers are valid"});
r_473 = r_472;
}
_ => {
__nm_trap();
}
}
}
t_474 = k_strata_verification_lean_item_b13d8266(0u8);
t_475 = k_strata_verification_lean_fixture_queries_ad53c6bc_k31a55bb2();
t_476 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_477 = k_strata_verification_lean_fixture_queries_ad53c6bc_kfe3d1772();
t_478 = k_std_set_of_array_7ceb5b19_u(t_476, t_477);
t_479 = k_strata_verification_lean_fixture_queries_ad53c6bc_k34bab357();
t_480 = k_strata_verification_lean_fixture_queries_ad53c6bc_kaeb68e26();
t_481 = __nm_cf63642b0f68bb548();
t_482 = __nm_c47aed6b0e14f986c();
t_483 = __nm_c8d5ad45241275453();
t_484 = Tstrata_types_QueryDef { f_0: r_473, f_1: t_474, f_2: t_475, f_3: t_478, f_4: t_479, f_5: t_480, f_6: t_481, f_7: t_482, f_8: t_483 };
t_485 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_484)) };
t_486 = { let mut __t = t_468; let __v = t_485; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_487 = k_strata_kernel_model_QueryId_new_c545d61a(__nm_t05f55679ca0d6844());
{ let __nm_s = t_487;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
let mut v_488: Tstrata_types_QueryId;
v_488 = __f0;
r_491 = v_488;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
let mut r_490: Tstrata_types_QueryId;
__nm_fail("strata.verification.lean.fixture_queries", &*{"fixture identifiers are valid"});
r_491 = r_490;
}
_ => {
__nm_trap();
}
}
}
t_492 = k_strata_verification_lean_item_b13d8266(0u8);
t_493 = k_strata_verification_lean_fixture_queries_ad53c6bc_k4ad8aaf5();
t_494 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_495 = k_strata_verification_lean_fixture_queries_ad53c6bc_k9771436a();
t_496 = k_std_set_of_array_7ceb5b19_u(t_494, t_495);
t_497 = k_strata_verification_lean_fixture_queries_ad53c6bc_k6e3c409a();
t_498 = __nm_c7b2276ccfbf317bf();
t_499 = __nm_cf63642b0f68bb548();
t_500 = __nm_c47aed6b0e14f986c();
t_501 = __nm_c8d5ad45241275453();
t_502 = Tstrata_types_QueryDef { f_0: r_491, f_1: t_492, f_2: t_493, f_3: t_496, f_4: t_497, f_5: t_498, f_6: t_499, f_7: t_500, f_8: t_501 };
t_503 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_502)) };
t_504 = { let mut __t = t_486; let __v = t_503; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_506 = { (Arc::new(move |_a0: Tstrata_types_SchemaChange| -> Tstrata_types_SchemaChange { k_strata_verification_lean_fixture_queries_ad53c6bc_l_505(_a0) }) as Arc<dyn Fn(Tstrata_types_SchemaChange) -> Tstrata_types_SchemaChange>) };
t_507 = Arc::new(Vec::<Tstrata_types_SchemaChange>::new());
t_508 = 0u64;
t_509 = (t_504.len() as u64);
'l_L_510: loop {
__nm_tick("strata.verification.lean.fixture_queries");
if ((((t_508) >= (t_509)) as u8)) != 0 {
break 'l_L_510;
} else {
}
{ let __v = (&*(t_506.clone()))(t_504[__nm_ix(t_508)].clone()); __nm_push("strata.verification.lean.fixture_queries", &mut t_507, __v); }
t_508 = (t_508).wrapping_add(1u64);
}
return t_507;
}

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k013eb318__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = __nm_te72f3d6b062fbe63(); __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = __nm_t6d367c912c68a0d0(); __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k013eb318() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_queries_ad53c6bc_k013eb318, k_strata_verification_lean_fixture_queries_ad53c6bc_k013eb318__nm_init)) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k0bb557b7__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_CmpOp;
let mut t_1: Tstrata_types_Expr;
let mut t_2: Tstrata_types_Scope;
let mut t_3: Tstrata_types_Expr;
let mut t_4: Tstrata_types_Expr;
t_0 = __nm_c4dc67e8346867aff();
t_1 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(__nm_te72f3d6b062fbe63())) };
t_2 = __nm_c3009ab5c1d86c946();
t_3 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_2, __nm_tcb6424f4d3eec902())) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_0, t_1, t_3)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_4)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k0bb557b7() -> Tstd_Option_28e54c83 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_queries_ad53c6bc_k0bb557b7, k_strata_verification_lean_fixture_queries_ad53c6bc_k0bb557b7__nm_init)) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k10f08744__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = __nm_te72f3d6b062fbe63(); __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = __nm_tb3567205c278791d(); __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k10f08744() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_queries_ad53c6bc_k10f08744, k_strata_verification_lean_fixture_queries_ad53c6bc_k10f08744__nm_init)) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k13a3ea41__nm_init() -> Arc<Vec<Tstrata_types_OrderKey>> {
let mut t_0: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_1: Tstrata_types_OrderKey;
let mut t_2: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_3: Tstrata_types_OrderKey;
t_0 = Arc::new(Vec::<Tstrata_types_OrderKey>::new());
t_1 = Tstrata_types_OrderKey { f_0: __nm_t3a3ddc5d4dfa944e(), f_1: 0u8 };
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_3 = Tstrata_types_OrderKey { f_0: __nm_tcb6424f4d3eec902(), f_1: 1u8 };
return { let mut __t = t_2; let __v = t_3; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k13a3ea41() -> Arc<Vec<Tstrata_types_OrderKey>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_queries_ad53c6bc_k13a3ea41, k_strata_verification_lean_fixture_queries_ad53c6bc_k13a3ea41__nm_init)) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k1f0551f7__nm_init() -> Arc<Vec<Tstrata_types_OrderKey>> {
let mut t_0: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_1: Tstrata_types_OrderKey;
t_0 = Arc::new(Vec::<Tstrata_types_OrderKey>::new());
t_1 = Tstrata_types_OrderKey { f_0: __nm_t95d6d56e355de648(), f_1: 0u8 };
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k1f0551f7() -> Arc<Vec<Tstrata_types_OrderKey>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_queries_ad53c6bc_k1f0551f7, k_strata_verification_lean_fixture_queries_ad53c6bc_k1f0551f7__nm_init)) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k2954dd5b__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_Expr;
let mut t_1: Tstrata_types_Scope;
let mut t_2: Tstrata_types_Expr;
let mut t_3: Tstrata_types_Expr;
t_0 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(__nm_tb3567205c278791d())) };
t_1 = __nm_c3009ab5c1d86c946();
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_1, __nm_t847d8df606298ad5())) };
t_3 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C11(t_0, t_2)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_3)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k2954dd5b() -> Tstd_Option_28e54c83 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_queries_ad53c6bc_k2954dd5b, k_strata_verification_lean_fixture_queries_ad53c6bc_k2954dd5b__nm_init)) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k31a55bb2__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Arc<Vec<Tstrata_types_Expr>>;
let mut t_1: Tstrata_types_Scope;
let mut t_2: Tstrata_types_Expr;
let mut t_3: Tstrata_types_Expr;
let mut t_4: Tstrata_types_Expr;
let mut t_5: Arc<Vec<Tstrata_types_Expr>>;
let mut t_6: Tstrata_types_CmpOp;
let mut t_7: Tstrata_types_Scope;
let mut t_8: Tstrata_types_Expr;
let mut t_9: Tstrata_types_Value;
let mut t_10: Tstrata_types_Expr;
let mut t_11: Tstrata_types_Expr;
let mut t_12: Arc<Vec<Tstrata_types_Expr>>;
let mut t_13: Tstrata_types_Expr;
t_0 = Arc::new(Vec::<Tstrata_types_Expr>::new());
t_1 = __nm_c3009ab5c1d86c946();
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_1, __nm_tbe188b75699b66be())) };
t_3 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(__nm_td10c8d79ba2fadfd())) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C11(t_2, t_3)) };
t_5 = { let mut __t = t_0; let __v = t_4; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_6 = __nm_c948c4bcc47824dab();
t_7 = __nm_c3009ab5c1d86c946();
t_8 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_7, __nm_t3a3ddc5d4dfa944e())) };
t_9 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(0u8)) };
t_10 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_9)) };
t_11 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_6, t_8, t_10)) };
t_12 = { let mut __t = t_5; let __v = t_11; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_13 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C8(t_12)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_13)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k31a55bb2() -> Tstd_Option_28e54c83 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_queries_ad53c6bc_k31a55bb2, k_strata_verification_lean_fixture_queries_ad53c6bc_k31a55bb2__nm_init)) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k34bab357__nm_init() -> Arc<Vec<Tstrata_types_OrderKey>> {
let mut t_0: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_1: Tstrata_types_OrderKey;
t_0 = Arc::new(Vec::<Tstrata_types_OrderKey>::new());
t_1 = Tstrata_types_OrderKey { f_0: __nm_tcb6424f4d3eec902(), f_1: 1u8 };
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k34bab357() -> Arc<Vec<Tstrata_types_OrderKey>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_queries_ad53c6bc_k34bab357, k_strata_verification_lean_fixture_queries_ad53c6bc_k34bab357__nm_init)) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k4ad8aaf5__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Arc<Vec<Tstrata_types_Expr>>;
let mut t_1: Tstrata_types_Scope;
let mut t_2: Tstrata_types_Expr;
let mut t_3: Tstrata_types_Expr;
let mut t_4: Tstrata_types_Expr;
let mut t_5: Arc<Vec<Tstrata_types_Expr>>;
let mut t_6: Tstrata_types_CmpOp;
let mut t_7: Tstrata_types_Scope;
let mut t_8: Tstrata_types_Expr;
let mut t_9: Tstrata_types_Value;
let mut t_10: Tstrata_types_Expr;
let mut t_11: Tstrata_types_Expr;
let mut t_12: Arc<Vec<Tstrata_types_Expr>>;
let mut t_13: Tstrata_types_Expr;
t_0 = Arc::new(Vec::<Tstrata_types_Expr>::new());
t_1 = __nm_c3009ab5c1d86c946();
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_1, __nm_tcb6424f4d3eec902())) };
t_3 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(__nm_t26da801caf9890cc())) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C11(t_2, t_3)) };
t_5 = { let mut __t = t_0; let __v = t_4; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_6 = __nm_c948c4bcc47824dab();
t_7 = __nm_c3009ab5c1d86c946();
t_8 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_7, __nm_t3a3ddc5d4dfa944e())) };
t_9 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(0u8)) };
t_10 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_9)) };
t_11 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_6, t_8, t_10)) };
t_12 = { let mut __t = t_5; let __v = t_11; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_13 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C8(t_12)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_13)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k4ad8aaf5() -> Tstd_Option_28e54c83 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_queries_ad53c6bc_k4ad8aaf5, k_strata_verification_lean_fixture_queries_ad53c6bc_k4ad8aaf5__nm_init)) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k512d0cc2__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_CmpOp;
let mut t_1: Tstrata_types_Scope;
let mut t_2: Tstrata_types_Expr;
let mut t_3: Tstrata_types_Value;
let mut t_4: Tstrata_types_Expr;
let mut t_5: Tstrata_types_Expr;
t_0 = __nm_c948c4bcc47824dab();
t_1 = __nm_c3009ab5c1d86c946();
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_1, __nm_tbe188b75699b66be())) };
t_3 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(__nm_tbecfc129b6371560())) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_3)) };
t_5 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_0, t_2, t_4)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_5)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k512d0cc2() -> Tstd_Option_28e54c83 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_queries_ad53c6bc_k512d0cc2, k_strata_verification_lean_fixture_queries_ad53c6bc_k512d0cc2__nm_init)) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k5e59c168__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_CmpOp;
let mut t_1: Tstrata_types_Scope;
let mut t_2: Tstrata_types_Expr;
let mut t_3: Tstrata_types_Expr;
let mut t_4: Tstrata_types_Expr;
t_0 = __nm_c39be7b67c33bbd00();
t_1 = __nm_c3009ab5c1d86c946();
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_1, __nm_t67ae41c9411397db())) };
t_3 = __nm_c8980303cc5222626();
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_0, t_2, t_3)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_4)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k5e59c168() -> Tstd_Option_28e54c83 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_queries_ad53c6bc_k5e59c168, k_strata_verification_lean_fixture_queries_ad53c6bc_k5e59c168__nm_init)) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k61c9259c__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_CmpOp;
let mut t_1: Tstrata_types_Scope;
let mut t_2: Tstrata_types_Expr;
let mut t_3: Tstrata_types_Expr;
let mut t_4: Tstrata_types_Expr;
t_0 = __nm_c39be7b67c33bbd00();
t_1 = __nm_c3009ab5c1d86c946();
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_1, __nm_t1f0b60699ac94da9())) };
t_3 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(__nm_tb3567205c278791d())) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_0, t_2, t_3)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_4)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k61c9259c() -> Tstd_Option_28e54c83 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_queries_ad53c6bc_k61c9259c, k_strata_verification_lean_fixture_queries_ad53c6bc_k61c9259c__nm_init)) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k6e3c409a__nm_init() -> Arc<Vec<Tstrata_types_OrderKey>> {
let mut t_0: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_1: Tstrata_types_OrderKey;
t_0 = Arc::new(Vec::<Tstrata_types_OrderKey>::new());
t_1 = Tstrata_types_OrderKey { f_0: __nm_tcb6424f4d3eec902(), f_1: 0u8 };
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k6e3c409a() -> Arc<Vec<Tstrata_types_OrderKey>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_queries_ad53c6bc_k6e3c409a, k_strata_verification_lean_fixture_queries_ad53c6bc_k6e3c409a__nm_init)) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k75bd5980__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = __nm_tf3dd6ab676761f62(); __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k75bd5980() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_queries_ad53c6bc_k75bd5980, k_strata_verification_lean_fixture_queries_ad53c6bc_k75bd5980__nm_init)) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k7c5b8df0__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Arc<Vec<Tstrata_types_Expr>>;
let mut t_1: Tstrata_types_CmpOp;
let mut t_2: Tstrata_types_Scope;
let mut t_3: Tstrata_types_Expr;
let mut t_4: Tstrata_types_Expr;
let mut t_5: Tstrata_types_Expr;
let mut t_6: Arc<Vec<Tstrata_types_Expr>>;
let mut t_7: Tstrata_types_CmpOp;
let mut t_8: Tstrata_types_Scope;
let mut t_9: Tstrata_types_Expr;
let mut t_10: Tstrata_types_Expr;
let mut t_11: Tstrata_types_Expr;
let mut t_12: Arc<Vec<Tstrata_types_Expr>>;
let mut t_13: Tstrata_types_Expr;
t_0 = Arc::new(Vec::<Tstrata_types_Expr>::new());
t_1 = __nm_c4d585f84faff0289();
t_2 = __nm_c3009ab5c1d86c946();
t_3 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_2, __nm_tcb6424f4d3eec902())) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(__nm_te72f3d6b062fbe63())) };
t_5 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_1, t_3, t_4)) };
t_6 = { let mut __t = t_0; let __v = t_5; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_7 = __nm_c079952335442a15b();
t_8 = __nm_c3009ab5c1d86c946();
t_9 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_8, __nm_tcb6424f4d3eec902())) };
t_10 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(__nm_t6d367c912c68a0d0())) };
t_11 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_7, t_9, t_10)) };
t_12 = { let mut __t = t_6; let __v = t_11; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_13 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C8(t_12)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_13)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k7c5b8df0() -> Tstd_Option_28e54c83 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_queries_ad53c6bc_k7c5b8df0, k_strata_verification_lean_fixture_queries_ad53c6bc_k7c5b8df0__nm_init)) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k83cd4e45__nm_init() -> Arc<Vec<Tstrata_types_OrderKey>> {
let mut t_0: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_1: Tstrata_types_OrderKey;
t_0 = Arc::new(Vec::<Tstrata_types_OrderKey>::new());
t_1 = Tstrata_types_OrderKey { f_0: __nm_tbe188b75699b66be(), f_1: 0u8 };
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k83cd4e45() -> Arc<Vec<Tstrata_types_OrderKey>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_queries_ad53c6bc_k83cd4e45, k_strata_verification_lean_fixture_queries_ad53c6bc_k83cd4e45__nm_init)) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k85decfc8__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_Scope;
let mut t_1: Tstrata_types_Expr;
let mut t_2: Arc<Vec<Tstrata_types_Value>>;
let mut t_3: Tstrata_types_Value;
let mut t_4: Arc<Vec<Tstrata_types_Value>>;
let mut t_5: Tstrata_types_Value;
let mut t_6: Arc<Vec<Tstrata_types_Value>>;
let mut t_7: Tstrata_types_Value;
let mut t_8: Arc<Vec<Tstrata_types_Value>>;
let mut t_9: Tstrata_types_Value;
let mut t_10: Arc<Vec<Tstrata_types_Value>>;
let mut t_11: Tstrata_types_Value;
let mut t_12: Tstrata_types_Expr;
let mut t_13: Tstrata_types_Expr;
t_0 = __nm_c3009ab5c1d86c946();
t_1 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_0, __nm_tbe188b75699b66be())) };
t_2 = Arc::new(Vec::<Tstrata_types_Value>::new());
t_3 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(__nm_tbecfc129b6371560())) };
t_4 = { let mut __t = t_2; let __v = t_3; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_5 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(__nm_t6935ac8bfd3d1252())) };
t_6 = { let mut __t = t_4; let __v = t_5; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_7 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(__nm_tbecfc129b6371560())) };
t_8 = { let mut __t = t_6; let __v = t_7; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_9 = __nm_c053eefea213274eb();
t_10 = { let mut __t = t_8; let __v = t_9; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_11 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C6(t_10)) };
t_12 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_11)) };
t_13 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C11(t_1, t_12)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_13)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k85decfc8() -> Tstd_Option_28e54c83 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_queries_ad53c6bc_k85decfc8, k_strata_verification_lean_fixture_queries_ad53c6bc_k85decfc8__nm_init)) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k8ed931a4__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_Scope;
let mut t_1: Tstrata_types_Expr;
let mut t_2: Arc<Vec<Tstrata_types_Value>>;
let mut t_3: Tstrata_types_Value;
let mut t_4: Tstrata_types_Expr;
let mut t_5: Tstrata_types_Expr;
t_0 = __nm_c3009ab5c1d86c946();
t_1 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_0, __nm_tbe188b75699b66be())) };
t_2 = Arc::new(Vec::<Tstrata_types_Value>::new());
t_3 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C6(t_2)) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_3)) };
t_5 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C11(t_1, t_4)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_5)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k8ed931a4() -> Tstd_Option_28e54c83 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_queries_ad53c6bc_k8ed931a4, k_strata_verification_lean_fixture_queries_ad53c6bc_k8ed931a4__nm_init)) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k9017f73b__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_Scope;
let mut t_1: Tstrata_types_Expr;
let mut t_2: Tstrata_types_Expr;
let mut t_3: Tstrata_types_Expr;
t_0 = __nm_c3009ab5c1d86c946();
t_1 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_0, __nm_t1f0b60699ac94da9())) };
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(__nm_td10c8d79ba2fadfd())) };
t_3 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C11(t_1, t_2)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_3)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k9017f73b() -> Tstd_Option_28e54c83 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_queries_ad53c6bc_k9017f73b, k_strata_verification_lean_fixture_queries_ad53c6bc_k9017f73b__nm_init)) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k92cb0d8c__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_CmpOp;
let mut t_1: Tstrata_types_Scope;
let mut t_2: Tstrata_types_Expr;
let mut t_3: Tstrata_types_Value;
let mut t_4: Tstrata_types_Expr;
let mut t_5: Tstrata_types_Expr;
t_0 = __nm_cd97ee056c543aca5();
t_1 = __nm_c3009ab5c1d86c946();
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_1, __nm_tcb6424f4d3eec902())) };
t_3 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2((5u64 as i64))) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_3)) };
t_5 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_0, t_2, t_4)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_5)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k92cb0d8c() -> Tstd_Option_28e54c83 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_queries_ad53c6bc_k92cb0d8c, k_strata_verification_lean_fixture_queries_ad53c6bc_k92cb0d8c__nm_init)) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k9771436a__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = __nm_t26da801caf9890cc(); __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k9771436a() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_queries_ad53c6bc_k9771436a, k_strata_verification_lean_fixture_queries_ad53c6bc_k9771436a__nm_init)) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k9a73d680__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Arc<Vec<Tstrata_types_Expr>>;
let mut t_1: Tstrata_types_CmpOp;
let mut t_2: Tstrata_types_Scope;
let mut t_3: Tstrata_types_Expr;
let mut t_4: Tstrata_types_Expr;
let mut t_5: Tstrata_types_Expr;
let mut t_6: Arc<Vec<Tstrata_types_Expr>>;
let mut t_7: Tstrata_types_CmpOp;
let mut t_8: Tstrata_types_Scope;
let mut t_9: Tstrata_types_Expr;
let mut t_10: Tstrata_types_Expr;
let mut t_11: Tstrata_types_Expr;
let mut t_12: Arc<Vec<Tstrata_types_Expr>>;
let mut t_13: Tstrata_types_Expr;
t_0 = Arc::new(Vec::<Tstrata_types_Expr>::new());
t_1 = __nm_c39be7b67c33bbd00();
t_2 = __nm_c3009ab5c1d86c946();
t_3 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_2, __nm_tcb6424f4d3eec902())) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(__nm_te72f3d6b062fbe63())) };
t_5 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_1, t_3, t_4)) };
t_6 = { let mut __t = t_0; let __v = t_5; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_7 = __nm_c4d585f84faff0289();
t_8 = __nm_c3009ab5c1d86c946();
t_9 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_8, __nm_tcb6424f4d3eec902())) };
t_10 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(__nm_t6d367c912c68a0d0())) };
t_11 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_7, t_9, t_10)) };
t_12 = { let mut __t = t_6; let __v = t_11; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_13 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C8(t_12)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_13)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k9a73d680() -> Tstd_Option_28e54c83 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_queries_ad53c6bc_k9a73d680, k_strata_verification_lean_fixture_queries_ad53c6bc_k9a73d680__nm_init)) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_ka1a3d521__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = __nm_t26da801caf9890cc(); __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = __nm_tb3567205c278791d(); __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_ka1a3d521() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_queries_ad53c6bc_ka1a3d521, k_strata_verification_lean_fixture_queries_ad53c6bc_ka1a3d521__nm_init)) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_ka2c51432__nm_init() -> Arc<Vec<Tstrata_types_SchemaChange>> {
return Arc::new(Vec::<Tstrata_types_SchemaChange>::new());
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_ka2c51432() -> Arc<Vec<Tstrata_types_SchemaChange>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_queries_ad53c6bc_ka2c51432, k_strata_verification_lean_fixture_queries_ad53c6bc_ka2c51432__nm_init)) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_ka2d6d3a9__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_Scope;
let mut t_1: Tstrata_types_Expr;
let mut t_2: Tstrata_types_Expr;
let mut t_3: Tstrata_types_Expr;
t_0 = __nm_c3009ab5c1d86c946();
t_1 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_0, __nm_tcb6424f4d3eec902())) };
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(__nm_t26da801caf9890cc())) };
t_3 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C11(t_1, t_2)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_3)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_ka2d6d3a9() -> Tstd_Option_28e54c83 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_queries_ad53c6bc_ka2d6d3a9, k_strata_verification_lean_fixture_queries_ad53c6bc_ka2d6d3a9__nm_init)) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_ka35b780f__nm_init() -> Arc<Vec<Tstrata_types_OrderKey>> {
let mut t_0: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_1: Tstrata_types_OrderKey;
let mut t_2: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_3: Tstrata_types_OrderKey;
t_0 = Arc::new(Vec::<Tstrata_types_OrderKey>::new());
t_1 = Tstrata_types_OrderKey { f_0: __nm_tcb6424f4d3eec902(), f_1: 0u8 };
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_3 = Tstrata_types_OrderKey { f_0: __nm_t3a3ddc5d4dfa944e(), f_1: 0u8 };
return { let mut __t = t_2; let __v = t_3; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_ka35b780f() -> Arc<Vec<Tstrata_types_OrderKey>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_queries_ad53c6bc_ka35b780f, k_strata_verification_lean_fixture_queries_ad53c6bc_ka35b780f__nm_init)) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_ka3ae68f5__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_CmpOp;
let mut t_1: Tstrata_types_Scope;
let mut t_2: Tstrata_types_Expr;
let mut t_3: Tstrata_types_Expr;
let mut t_4: Tstrata_types_Expr;
t_0 = __nm_cd97ee056c543aca5();
t_1 = __nm_c3009ab5c1d86c946();
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_1, __nm_tbe188b75699b66be())) };
t_3 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(__nm_tb3567205c278791d())) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_0, t_2, t_3)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_4)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_ka3ae68f5() -> Tstd_Option_28e54c83 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_queries_ad53c6bc_ka3ae68f5, k_strata_verification_lean_fixture_queries_ad53c6bc_ka3ae68f5__nm_init)) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_ka8309f87__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_CmpOp;
let mut t_1: Tstrata_types_Scope;
let mut t_2: Tstrata_types_Expr;
let mut t_3: Tstrata_types_Value;
let mut t_4: Tstrata_types_Expr;
let mut t_5: Tstrata_types_Expr;
t_0 = __nm_c39be7b67c33bbd00();
t_1 = __nm_c3009ab5c1d86c946();
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_1, __nm_tbe188b75699b66be())) };
t_3 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(__nm_t9ae8178eff6624b1())) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_3)) };
t_5 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_0, t_2, t_4)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_5)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_ka8309f87() -> Tstd_Option_28e54c83 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_queries_ad53c6bc_ka8309f87, k_strata_verification_lean_fixture_queries_ad53c6bc_ka8309f87__nm_init)) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_kab09f597__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_CmpOp;
let mut t_1: Tstrata_types_Scope;
let mut t_2: Tstrata_types_Expr;
let mut t_3: Tstrata_types_Value;
let mut t_4: Tstrata_types_Expr;
let mut t_5: Tstrata_types_Expr;
t_0 = __nm_c948c4bcc47824dab();
t_1 = __nm_c3009ab5c1d86c946();
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_1, __nm_tbe188b75699b66be())) };
t_3 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(__nm_t6fca3fcfeb33651f())) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_3)) };
t_5 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_0, t_2, t_4)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_5)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_kab09f597() -> Tstd_Option_28e54c83 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_queries_ad53c6bc_kab09f597, k_strata_verification_lean_fixture_queries_ad53c6bc_kab09f597__nm_init)) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_kaeb68e26__nm_init() -> Tstd_Option_e029f5cd {
return Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C1(3u32)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_kaeb68e26() -> Tstd_Option_e029f5cd { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_queries_ad53c6bc_kaeb68e26, k_strata_verification_lean_fixture_queries_ad53c6bc_kaeb68e26__nm_init)) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_kbb51a74e__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_kbb51a74e() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_queries_ad53c6bc_kbb51a74e, k_strata_verification_lean_fixture_queries_ad53c6bc_kbb51a74e__nm_init)) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_kcd42ed32__nm_init() -> Tstd_Option_e029f5cd {
return Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C1(4u32)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_kcd42ed32() -> Tstd_Option_e029f5cd { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_queries_ad53c6bc_kcd42ed32, k_strata_verification_lean_fixture_queries_ad53c6bc_kcd42ed32__nm_init)) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_kcdcfbe84__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Arc<Vec<Tstrata_types_Expr>>;
let mut t_1: Tstrata_types_Scope;
let mut t_2: Tstrata_types_Expr;
let mut t_3: Tstrata_types_Expr;
let mut t_4: Tstrata_types_Expr;
let mut t_5: Arc<Vec<Tstrata_types_Expr>>;
let mut t_6: Tstrata_types_CmpOp;
let mut t_7: Tstrata_types_Scope;
let mut t_8: Tstrata_types_Expr;
let mut t_9: Tstrata_types_Expr;
let mut t_10: Tstrata_types_Expr;
let mut t_11: Arc<Vec<Tstrata_types_Expr>>;
let mut t_12: Tstrata_types_Expr;
t_0 = Arc::new(Vec::<Tstrata_types_Expr>::new());
t_1 = __nm_c3009ab5c1d86c946();
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_1, __nm_tcb6424f4d3eec902())) };
t_3 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(__nm_t26da801caf9890cc())) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C11(t_2, t_3)) };
t_5 = { let mut __t = t_0; let __v = t_4; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_6 = __nm_c39be7b67c33bbd00();
t_7 = __nm_c3009ab5c1d86c946();
t_8 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_7, __nm_tbe188b75699b66be())) };
t_9 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(__nm_tb3567205c278791d())) };
t_10 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_6, t_8, t_9)) };
t_11 = { let mut __t = t_5; let __v = t_10; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_12 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C8(t_11)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_12)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_kcdcfbe84() -> Tstd_Option_28e54c83 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_queries_ad53c6bc_kcdcfbe84, k_strata_verification_lean_fixture_queries_ad53c6bc_kcdcfbe84__nm_init)) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_kdaee912c__nm_init() -> Tstd_Option_e029f5cd {
return Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C1(2u32)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_kdaee912c() -> Tstd_Option_e029f5cd { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_queries_ad53c6bc_kdaee912c, k_strata_verification_lean_fixture_queries_ad53c6bc_kdaee912c__nm_init)) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_kdbaca51c__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_CmpOp;
let mut t_1: Tstrata_types_Scope;
let mut t_2: Tstrata_types_Expr;
let mut t_3: Tstrata_types_Value;
let mut t_4: Tstrata_types_Expr;
let mut t_5: Tstrata_types_Expr;
t_0 = __nm_c39be7b67c33bbd00();
t_1 = __nm_c3009ab5c1d86c946();
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_1, __nm_tbe188b75699b66be())) };
t_3 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(__nm_tbecfc129b6371560())) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_3)) };
t_5 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_0, t_2, t_4)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_5)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_kdbaca51c() -> Tstd_Option_28e54c83 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_queries_ad53c6bc_kdbaca51c, k_strata_verification_lean_fixture_queries_ad53c6bc_kdbaca51c__nm_init)) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_ke5019d33__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_CmpOp;
let mut t_1: Tstrata_types_Scope;
let mut t_2: Tstrata_types_Expr;
let mut t_3: Tstrata_types_Expr;
let mut t_4: Tstrata_types_Expr;
t_0 = __nm_c39be7b67c33bbd00();
t_1 = __nm_c3009ab5c1d86c946();
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_1, __nm_tbe188b75699b66be())) };
t_3 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(__nm_tb3567205c278791d())) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_0, t_2, t_3)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_4)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_ke5019d33() -> Tstd_Option_28e54c83 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_queries_ad53c6bc_ke5019d33, k_strata_verification_lean_fixture_queries_ad53c6bc_ke5019d33__nm_init)) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_kedd5525a__nm_init() -> Arc<Vec<Tstrata_types_OrderKey>> {
return Arc::new(Vec::<Tstrata_types_OrderKey>::new());
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_kedd5525a() -> Arc<Vec<Tstrata_types_OrderKey>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_queries_ad53c6bc_kedd5525a, k_strata_verification_lean_fixture_queries_ad53c6bc_kedd5525a__nm_init)) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_kef7ac27a__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = __nm_te72f3d6b062fbe63(); __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_kef7ac27a() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_queries_ad53c6bc_kef7ac27a, k_strata_verification_lean_fixture_queries_ad53c6bc_kef7ac27a__nm_init)) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_kf2909660__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Arc<Vec<Tstrata_types_Expr>>;
let mut t_1: Arc<Vec<Tstrata_types_Expr>>;
let mut t_2: Tstrata_types_CmpOp;
let mut t_3: Tstrata_types_Scope;
let mut t_4: Tstrata_types_Expr;
let mut t_5: Tstrata_types_Value;
let mut t_6: Tstrata_types_Expr;
let mut t_7: Tstrata_types_Expr;
let mut t_8: Arc<Vec<Tstrata_types_Expr>>;
let mut t_9: Tstrata_types_CmpOp;
let mut t_10: Tstrata_types_Scope;
let mut t_11: Tstrata_types_Expr;
let mut t_12: Tstrata_types_Expr;
let mut t_13: Tstrata_types_Expr;
let mut t_14: Arc<Vec<Tstrata_types_Expr>>;
let mut t_15: Tstrata_types_Expr;
let mut t_16: Arc<Vec<Tstrata_types_Expr>>;
let mut t_17: Tstrata_types_CmpOp;
let mut t_18: Tstrata_types_Scope;
let mut t_19: Tstrata_types_Expr;
let mut t_20: Tstrata_types_Expr;
let mut t_21: Tstrata_types_Expr;
let mut t_22: Arc<Vec<Tstrata_types_Expr>>;
let mut t_23: Tstrata_types_Expr;
t_0 = Arc::new(Vec::<Tstrata_types_Expr>::new());
t_1 = Arc::new(Vec::<Tstrata_types_Expr>::new());
t_2 = __nm_c39be7b67c33bbd00();
t_3 = __nm_c3009ab5c1d86c946();
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_3, __nm_t3a3ddc5d4dfa944e())) };
t_5 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(1u8)) };
t_6 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_5)) };
t_7 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_2, t_4, t_6)) };
t_8 = { let mut __t = t_1; let __v = t_7; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_9 = __nm_c4d585f84faff0289();
t_10 = __nm_c3009ab5c1d86c946();
t_11 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_10, __nm_tcb6424f4d3eec902())) };
t_12 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(__nm_te72f3d6b062fbe63())) };
t_13 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_9, t_11, t_12)) };
t_14 = { let mut __t = t_8; let __v = t_13; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_15 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C8(t_14)) };
t_16 = { let mut __t = t_0; let __v = t_15; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_17 = __nm_c39be7b67c33bbd00();
t_18 = __nm_c3009ab5c1d86c946();
t_19 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_18, __nm_tbe188b75699b66be())) };
t_20 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(__nm_tb3567205c278791d())) };
t_21 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_17, t_19, t_20)) };
t_22 = { let mut __t = t_16; let __v = t_21; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_23 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C8(t_22)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_23)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_kf2909660() -> Tstd_Option_28e54c83 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_queries_ad53c6bc_kf2909660, k_strata_verification_lean_fixture_queries_ad53c6bc_kf2909660__nm_init)) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_kf47bb42d__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_Scope;
let mut t_1: Tstrata_types_Expr;
let mut t_2: Tstrata_types_Expr;
let mut t_3: Tstrata_types_Expr;
t_0 = __nm_c3009ab5c1d86c946();
t_1 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_0, __nm_tbe188b75699b66be())) };
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(__nm_td10c8d79ba2fadfd())) };
t_3 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C11(t_1, t_2)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_3)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_kf47bb42d() -> Tstd_Option_28e54c83 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_queries_ad53c6bc_kf47bb42d, k_strata_verification_lean_fixture_queries_ad53c6bc_kf47bb42d__nm_init)) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_kfb0ee748__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = __nm_tb3567205c278791d(); __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_kfb0ee748() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_queries_ad53c6bc_kfb0ee748, k_strata_verification_lean_fixture_queries_ad53c6bc_kfb0ee748__nm_init)) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_kfe3d1772__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = __nm_td10c8d79ba2fadfd(); __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_kfe3d1772() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_queries_ad53c6bc_kfe3d1772, k_strata_verification_lean_fixture_queries_ad53c6bc_kfe3d1772__nm_init)) }

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_l_505(mut a0: Tstrata_types_SchemaChange) -> Tstrata_types_SchemaChange {
return k_strata_verification_lean_with_aggregates_65473b46(a0);
}

pub fn k_strata_verification_lean_fixture_setting_867683ad(mut a0: u8) -> Arc<Vec<Tstrata_types_SchemaChange>> {
let mut t_0: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_1: Tstrata_types_Result_05a957b3;
let mut r_5: Tstrata_types_SettingId;
let mut t_6: Tstrata_types_Result_df43888f;
let mut r_10: Tstrata_types_SettingType;
let mut t_11: Tstrata_types_Value;
let mut t_12: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>;
let mut t_13: Arc<Vec<Tstrata_types_SettingLevel>>;
let mut t_14: Tstd_Set_be3942e6;
let mut t_15: Tstd_Option_0a901e80;
let mut t_16: Tstd_Option_3c059af0;
let mut t_17: Tstd_Option_ac72a09a;
let mut t_18: Tstd_Option_94b86190;
let mut t_19: Tstrata_types_SettingDef;
let mut t_20: Tstrata_types_SchemaChange;
let mut t_21: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_22: Tstrata_types_Result_05a957b3;
let mut r_26: Tstrata_types_SettingId;
let mut t_27: Tstrata_types_Result_df43888f;
let mut r_31: Tstrata_types_SettingType;
let mut t_32: Tstrata_types_Value;
let mut t_33: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>;
let mut t_34: Arc<Vec<Tstrata_types_SettingLevel>>;
let mut t_35: Tstd_Set_be3942e6;
let mut t_36: Tstd_Option_0a901e80;
let mut t_37: Tstd_Option_3c059af0;
let mut t_38: Tstd_Option_ac72a09a;
let mut t_39: Tstd_Option_94b86190;
let mut t_40: Tstrata_types_SettingDef;
let mut t_41: Tstrata_types_SchemaChange;
let mut t_42: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_43: Tstrata_types_Result_05a957b3;
let mut r_47: Tstrata_types_SettingId;
let mut t_48: Tstrata_types_Result_df43888f;
let mut r_52: Tstrata_types_SettingType;
let mut t_53: Tstrata_types_Value;
let mut t_54: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>;
let mut t_55: Arc<Vec<Tstrata_types_SettingLevel>>;
let mut t_56: Tstd_Set_be3942e6;
let mut t_57: Tstd_Option_0a901e80;
let mut t_58: Tstd_Option_3c059af0;
let mut t_59: Tstd_Option_ac72a09a;
let mut t_60: Tstd_Option_94b86190;
let mut t_61: Tstrata_types_SettingDef;
let mut t_62: Tstrata_types_SchemaChange;
let mut t_63: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_64: Tstrata_types_Result_05a957b3;
let mut r_68: Tstrata_types_SettingId;
let mut t_69: Tstrata_types_Result_df43888f;
let mut r_73: Tstrata_types_SettingType;
let mut t_74: Tstrata_types_Value;
let mut t_75: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>;
let mut t_76: Arc<Vec<Tstrata_types_SettingLevel>>;
let mut t_77: Tstd_Set_be3942e6;
let mut t_78: Tstd_Option_0a901e80;
let mut t_79: Tstd_Option_3c059af0;
let mut t_80: Tstd_Option_ac72a09a;
let mut t_81: Tstd_Option_94b86190;
let mut t_82: Tstrata_types_SettingDef;
let mut t_83: Tstrata_types_SchemaChange;
let mut t_84: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_85: Tstrata_types_Result_05a957b3;
let mut r_89: Tstrata_types_SettingId;
let mut t_90: Tstrata_types_Result_df43888f;
let mut r_94: Tstrata_types_SettingType;
let mut t_95: Tstrata_types_Value;
let mut t_96: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>;
let mut t_97: Arc<Vec<Tstrata_types_SettingLevel>>;
let mut t_98: Tstd_Set_be3942e6;
let mut t_99: Tstd_Option_0a901e80;
let mut t_100: Tstd_Option_3c059af0;
let mut t_101: Tstd_Option_ac72a09a;
let mut t_102: Tstd_Option_94b86190;
let mut t_103: Tstrata_types_SettingDef;
let mut t_104: Tstrata_types_SchemaChange;
t_0 = k_strata_verification_lean_fixture_setting_867683ad_k2fc8e8cc();
t_1 = k_strata_kernel_model_SettingId_new_27e44e8a(__nm_t811a255016f864d9());
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_05a957b3::C0(__f0) => {
let mut v_2: Tstrata_types_SettingId;
v_2 = __f0;
r_5 = v_2;
}
__nm_Tstrata_types_Result_05a957b3::C1(__f0) => {
let mut r_4: Tstrata_types_SettingId;
__nm_fail("strata.verification.lean.fixture_settings", &*{"fixture identifiers are valid"});
r_5 = r_4;
}
_ => {
__nm_trap();
}
}
}
t_6 = k_strata_kernel_model_SettingType_new_38fbcfb4(__nm_t370f94ec1a1f27dc());
{ let __nm_s = t_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_df43888f::C0(__f0) => {
let mut v_7: Tstrata_types_SettingType;
v_7 = __f0;
r_10 = v_7;
}
__nm_Tstrata_types_Result_df43888f::C1(__f0) => {
let mut r_9: Tstrata_types_SettingType;
__nm_fail("strata.verification.lean.fixture_settings", &*{"fixture identifiers are valid"});
r_10 = r_9;
}
_ => {
__nm_trap();
}
}
}
t_11 = k_strata_verification_lean_fixture_setting_867683ad_k4e12ec86();
t_12 = { (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { k_strata_types_SettingLevel_cmp_2e4e54d7(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>) };
t_13 = k_strata_verification_lean_fixture_setting_867683ad_k15bb561f();
t_14 = k_std_set_of_array_98c26e36_u(t_12, t_13);
t_15 = __nm_c5e63f3db2ecfa848();
t_16 = __nm_cde4340c1c9893ec4();
t_17 = __nm_ce976b50b3a22bcf2();
t_18 = __nm_c6981a0a424094c46();
t_19 = Tstrata_types_SettingDef { f_0: r_5, f_1: __nm_t811a255016f864d9(), f_2: r_10, f_3: t_11, f_4: t_14, f_5: t_15, f_6: t_16, f_7: t_17, f_8: t_18 };
t_20 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C24(t_19)) };
t_21 = { let mut __t = t_0; let __v = t_20; __nm_push("strata.verification.lean.fixture_settings", &mut __t, __v); __t };
t_22 = k_strata_kernel_model_SettingId_new_27e44e8a(__nm_t22bc2d38bdf423ef());
{ let __nm_s = t_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_05a957b3::C0(__f0) => {
let mut v_23: Tstrata_types_SettingId;
v_23 = __f0;
r_26 = v_23;
}
__nm_Tstrata_types_Result_05a957b3::C1(__f0) => {
let mut r_25: Tstrata_types_SettingId;
__nm_fail("strata.verification.lean.fixture_settings", &*{"fixture identifiers are valid"});
r_26 = r_25;
}
_ => {
__nm_trap();
}
}
}
t_27 = k_strata_kernel_model_SettingType_new_38fbcfb4(__nm_t02b13dc1e5881542());
{ let __nm_s = t_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_df43888f::C0(__f0) => {
let mut v_28: Tstrata_types_SettingType;
v_28 = __f0;
r_31 = v_28;
}
__nm_Tstrata_types_Result_df43888f::C1(__f0) => {
let mut r_30: Tstrata_types_SettingType;
__nm_fail("strata.verification.lean.fixture_settings", &*{"fixture identifiers are valid"});
r_31 = r_30;
}
_ => {
__nm_trap();
}
}
}
t_32 = k_strata_verification_lean_fixture_setting_867683ad_kfb5fe420();
t_33 = { (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { k_strata_types_SettingLevel_cmp_2e4e54d7(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>) };
t_34 = k_strata_verification_lean_fixture_setting_867683ad_k0200b540();
t_35 = k_std_set_of_array_98c26e36_u(t_33, t_34);
t_36 = __nm_c5e63f3db2ecfa848();
t_37 = __nm_cde4340c1c9893ec4();
t_38 = __nm_ce976b50b3a22bcf2();
t_39 = k_strata_verification_lean_fixture_setting_867683ad_k07c131c2();
t_40 = Tstrata_types_SettingDef { f_0: r_26, f_1: __nm_t22bc2d38bdf423ef(), f_2: r_31, f_3: t_32, f_4: t_35, f_5: t_36, f_6: t_37, f_7: t_38, f_8: t_39 };
t_41 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C24(t_40)) };
t_42 = { let mut __t = t_21; let __v = t_41; __nm_push("strata.verification.lean.fixture_settings", &mut __t, __v); __t };
t_43 = k_strata_kernel_model_SettingId_new_27e44e8a(__nm_t3f7e4ecaad55dada());
{ let __nm_s = t_43;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_05a957b3::C0(__f0) => {
let mut v_44: Tstrata_types_SettingId;
v_44 = __f0;
r_47 = v_44;
}
__nm_Tstrata_types_Result_05a957b3::C1(__f0) => {
let mut r_46: Tstrata_types_SettingId;
__nm_fail("strata.verification.lean.fixture_settings", &*{"fixture identifiers are valid"});
r_47 = r_46;
}
_ => {
__nm_trap();
}
}
}
t_48 = k_strata_kernel_model_SettingType_new_38fbcfb4(__nm_ta59d23c59408040f());
{ let __nm_s = t_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_df43888f::C0(__f0) => {
let mut v_49: Tstrata_types_SettingType;
v_49 = __f0;
r_52 = v_49;
}
__nm_Tstrata_types_Result_df43888f::C1(__f0) => {
let mut r_51: Tstrata_types_SettingType;
__nm_fail("strata.verification.lean.fixture_settings", &*{"fixture identifiers are valid"});
r_52 = r_51;
}
_ => {
__nm_trap();
}
}
}
t_53 = k_strata_verification_lean_fixture_setting_867683ad_kd77c2332();
t_54 = { (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { k_strata_types_SettingLevel_cmp_2e4e54d7(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>) };
t_55 = k_strata_verification_lean_fixture_setting_867683ad_kc1d8aca6();
t_56 = k_std_set_of_array_98c26e36_u(t_54, t_55);
t_57 = __nm_c5e63f3db2ecfa848();
t_58 = __nm_cde4340c1c9893ec4();
t_59 = __nm_ce976b50b3a22bcf2();
t_60 = __nm_c6981a0a424094c46();
t_61 = Tstrata_types_SettingDef { f_0: r_47, f_1: __nm_t3f7e4ecaad55dada(), f_2: r_52, f_3: t_53, f_4: t_56, f_5: t_57, f_6: t_58, f_7: t_59, f_8: t_60 };
t_62 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C24(t_61)) };
t_63 = { let mut __t = t_42; let __v = t_62; __nm_push("strata.verification.lean.fixture_settings", &mut __t, __v); __t };
t_64 = k_strata_kernel_model_SettingId_new_27e44e8a(__nm_t1954ef3113ea3b3d());
{ let __nm_s = t_64;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_05a957b3::C0(__f0) => {
let mut v_65: Tstrata_types_SettingId;
v_65 = __f0;
r_68 = v_65;
}
__nm_Tstrata_types_Result_05a957b3::C1(__f0) => {
let mut r_67: Tstrata_types_SettingId;
__nm_fail("strata.verification.lean.fixture_settings", &*{"fixture identifiers are valid"});
r_68 = r_67;
}
_ => {
__nm_trap();
}
}
}
t_69 = k_strata_kernel_model_SettingType_new_38fbcfb4(__nm_ta59d23c59408040f());
{ let __nm_s = t_69;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_df43888f::C0(__f0) => {
let mut v_70: Tstrata_types_SettingType;
v_70 = __f0;
r_73 = v_70;
}
__nm_Tstrata_types_Result_df43888f::C1(__f0) => {
let mut r_72: Tstrata_types_SettingType;
__nm_fail("strata.verification.lean.fixture_settings", &*{"fixture identifiers are valid"});
r_73 = r_72;
}
_ => {
__nm_trap();
}
}
}
t_74 = k_strata_verification_lean_fixture_setting_867683ad_kb9353cb7();
t_75 = { (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { k_strata_types_SettingLevel_cmp_2e4e54d7(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>) };
t_76 = k_strata_verification_lean_fixture_setting_867683ad_k15bb561f();
t_77 = k_std_set_of_array_98c26e36_u(t_75, t_76);
t_78 = k_strata_verification_lean_fixture_setting_867683ad_kd128a0ae();
t_79 = __nm_cde4340c1c9893ec4();
t_80 = __nm_ce976b50b3a22bcf2();
t_81 = __nm_c6981a0a424094c46();
t_82 = Tstrata_types_SettingDef { f_0: r_68, f_1: __nm_t1954ef3113ea3b3d(), f_2: r_73, f_3: t_74, f_4: t_77, f_5: t_78, f_6: t_79, f_7: t_80, f_8: t_81 };
t_83 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C24(t_82)) };
t_84 = { let mut __t = t_63; let __v = t_83; __nm_push("strata.verification.lean.fixture_settings", &mut __t, __v); __t };
t_85 = k_strata_kernel_model_SettingId_new_27e44e8a(__nm_t704c36c4b400a733());
{ let __nm_s = t_85;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_05a957b3::C0(__f0) => {
let mut v_86: Tstrata_types_SettingId;
v_86 = __f0;
r_89 = v_86;
}
__nm_Tstrata_types_Result_05a957b3::C1(__f0) => {
let mut r_88: Tstrata_types_SettingId;
__nm_fail("strata.verification.lean.fixture_settings", &*{"fixture identifiers are valid"});
r_89 = r_88;
}
_ => {
__nm_trap();
}
}
}
t_90 = k_strata_kernel_model_SettingType_new_38fbcfb4(__nm_ta59d23c59408040f());
{ let __nm_s = t_90;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_df43888f::C0(__f0) => {
let mut v_91: Tstrata_types_SettingType;
v_91 = __f0;
r_94 = v_91;
}
__nm_Tstrata_types_Result_df43888f::C1(__f0) => {
let mut r_93: Tstrata_types_SettingType;
__nm_fail("strata.verification.lean.fixture_settings", &*{"fixture identifiers are valid"});
r_94 = r_93;
}
_ => {
__nm_trap();
}
}
}
t_95 = k_strata_verification_lean_fixture_setting_867683ad_kd77c2332();
t_96 = { (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { k_strata_types_SettingLevel_cmp_2e4e54d7(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>) };
t_97 = k_strata_verification_lean_fixture_setting_867683ad_k6c167194();
t_98 = k_std_set_of_array_98c26e36_u(t_96, t_97);
t_99 = __nm_c5e63f3db2ecfa848();
t_100 = __nm_cde4340c1c9893ec4();
t_101 = __nm_ce976b50b3a22bcf2();
t_102 = k_strata_verification_lean_fixture_setting_867683ad_k22b7df9a();
t_103 = Tstrata_types_SettingDef { f_0: r_89, f_1: __nm_t704c36c4b400a733(), f_2: r_94, f_3: t_95, f_4: t_98, f_5: t_99, f_6: t_100, f_7: t_101, f_8: t_102 };
t_104 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C24(t_103)) };
return { let mut __t = t_84; let __v = t_104; __nm_push("strata.verification.lean.fixture_settings", &mut __t, __v); __t };
}

fn k_strata_verification_lean_fixture_setting_867683ad_k0200b540__nm_init() -> Arc<Vec<Tstrata_types_SettingLevel>> {
let mut t_0: Arc<Vec<Tstrata_types_SettingLevel>>;
let mut t_1: Tstrata_types_SettingLevel;
let mut t_2: Arc<Vec<Tstrata_types_SettingLevel>>;
let mut t_3: Tstrata_types_SettingLevel;
let mut t_4: Arc<Vec<Tstrata_types_SettingLevel>>;
let mut t_5: Tstrata_types_SettingLevel;
t_0 = Arc::new(Vec::<Tstrata_types_SettingLevel>::new());
t_1 = __nm_c2986d3af662507f1();
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.verification.lean.fixture_settings", &mut __t, __v); __t };
t_3 = __nm_c0310264e99d91913();
t_4 = { let mut __t = t_2; let __v = t_3; __nm_push("strata.verification.lean.fixture_settings", &mut __t, __v); __t };
t_5 = __nm_c23da749e11f1c0d4();
return { let mut __t = t_4; let __v = t_5; __nm_push("strata.verification.lean.fixture_settings", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_setting_867683ad_k0200b540() -> Arc<Vec<Tstrata_types_SettingLevel>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_setting_867683ad_k0200b540, k_strata_verification_lean_fixture_setting_867683ad_k0200b540__nm_init)) }

fn k_strata_verification_lean_fixture_setting_867683ad_k07c131c2__nm_init() -> Tstd_Option_94b86190 {
let mut t_0: Tstrata_types_SettingAllowed;
t_0 = Tstrata_types_SettingAllowed { v: Arc::new(__nm_Tstrata_types_SettingAllowed::C1((0u64 as i64), (9u64 as i64))) };
return Tstd_Option_94b86190 { v: Arc::new(__nm_Tstd_Option_94b86190::C1(t_0)) };
}

pub fn k_strata_verification_lean_fixture_setting_867683ad_k07c131c2() -> Tstd_Option_94b86190 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_setting_867683ad_k07c131c2, k_strata_verification_lean_fixture_setting_867683ad_k07c131c2__nm_init)) }

fn k_strata_verification_lean_fixture_setting_867683ad_k15bb561f__nm_init() -> Arc<Vec<Tstrata_types_SettingLevel>> {
let mut t_0: Arc<Vec<Tstrata_types_SettingLevel>>;
let mut t_1: Tstrata_types_SettingLevel;
let mut t_2: Arc<Vec<Tstrata_types_SettingLevel>>;
let mut t_3: Tstrata_types_SettingLevel;
t_0 = Arc::new(Vec::<Tstrata_types_SettingLevel>::new());
t_1 = __nm_c2986d3af662507f1();
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.verification.lean.fixture_settings", &mut __t, __v); __t };
t_3 = __nm_c23da749e11f1c0d4();
return { let mut __t = t_2; let __v = t_3; __nm_push("strata.verification.lean.fixture_settings", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_setting_867683ad_k15bb561f() -> Arc<Vec<Tstrata_types_SettingLevel>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_setting_867683ad_k15bb561f, k_strata_verification_lean_fixture_setting_867683ad_k15bb561f__nm_init)) }

fn k_strata_verification_lean_fixture_setting_867683ad_k22b7df9a__nm_init() -> Tstd_Option_94b86190 {
let mut t_0: Arc<Vec<Tstrata_types_Value>>;
let mut t_1: Tstrata_types_Value;
let mut t_2: Arc<Vec<Tstrata_types_Value>>;
let mut t_3: Tstrata_types_Value;
let mut t_4: Arc<Vec<Tstrata_types_Value>>;
let mut t_5: Tstrata_types_SettingAllowed;
t_0 = Arc::new(Vec::<Tstrata_types_Value>::new());
t_1 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(__nm_te07fafc7630b181e())) };
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.verification.lean.fixture_settings", &mut __t, __v); __t };
t_3 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(__nm_t4056fd94d7f6cf7c())) };
t_4 = { let mut __t = t_2; let __v = t_3; __nm_push("strata.verification.lean.fixture_settings", &mut __t, __v); __t };
t_5 = Tstrata_types_SettingAllowed { v: Arc::new(__nm_Tstrata_types_SettingAllowed::C0(t_4)) };
return Tstd_Option_94b86190 { v: Arc::new(__nm_Tstd_Option_94b86190::C1(t_5)) };
}

pub fn k_strata_verification_lean_fixture_setting_867683ad_k22b7df9a() -> Tstd_Option_94b86190 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_setting_867683ad_k22b7df9a, k_strata_verification_lean_fixture_setting_867683ad_k22b7df9a__nm_init)) }

fn k_strata_verification_lean_fixture_setting_867683ad_k2fc8e8cc__nm_init() -> Arc<Vec<Tstrata_types_SchemaChange>> {
return Arc::new(Vec::<Tstrata_types_SchemaChange>::new());
}

pub fn k_strata_verification_lean_fixture_setting_867683ad_k2fc8e8cc() -> Arc<Vec<Tstrata_types_SchemaChange>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_setting_867683ad_k2fc8e8cc, k_strata_verification_lean_fixture_setting_867683ad_k2fc8e8cc__nm_init)) }

fn k_strata_verification_lean_fixture_setting_867683ad_k4e12ec86__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(0u8)) };
}

pub fn k_strata_verification_lean_fixture_setting_867683ad_k4e12ec86() -> Tstrata_types_Value { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_setting_867683ad_k4e12ec86, k_strata_verification_lean_fixture_setting_867683ad_k4e12ec86__nm_init)) }

fn k_strata_verification_lean_fixture_setting_867683ad_k6c167194__nm_init() -> Arc<Vec<Tstrata_types_SettingLevel>> {
let mut t_0: Arc<Vec<Tstrata_types_SettingLevel>>;
let mut t_1: Tstrata_types_SettingLevel;
let mut t_2: Arc<Vec<Tstrata_types_SettingLevel>>;
let mut t_3: Tstrata_types_SettingLevel;
t_0 = Arc::new(Vec::<Tstrata_types_SettingLevel>::new());
t_1 = __nm_c2986d3af662507f1();
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.verification.lean.fixture_settings", &mut __t, __v); __t };
t_3 = __nm_c0310264e99d91913();
return { let mut __t = t_2; let __v = t_3; __nm_push("strata.verification.lean.fixture_settings", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_setting_867683ad_k6c167194() -> Arc<Vec<Tstrata_types_SettingLevel>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_setting_867683ad_k6c167194, k_strata_verification_lean_fixture_setting_867683ad_k6c167194__nm_init)) }

fn k_strata_verification_lean_fixture_setting_867683ad_kb9353cb7__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(__nm_t6d5b0bdb24e976cf())) };
}

pub fn k_strata_verification_lean_fixture_setting_867683ad_kb9353cb7() -> Tstrata_types_Value { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_setting_867683ad_kb9353cb7, k_strata_verification_lean_fixture_setting_867683ad_kb9353cb7__nm_init)) }

fn k_strata_verification_lean_fixture_setting_867683ad_kc1d8aca6__nm_init() -> Arc<Vec<Tstrata_types_SettingLevel>> {
let mut t_0: Arc<Vec<Tstrata_types_SettingLevel>>;
let mut t_1: Tstrata_types_SettingLevel;
let mut t_2: Arc<Vec<Tstrata_types_SettingLevel>>;
let mut t_3: Tstrata_types_SettingLevel;
t_0 = Arc::new(Vec::<Tstrata_types_SettingLevel>::new());
t_1 = __nm_c0310264e99d91913();
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.verification.lean.fixture_settings", &mut __t, __v); __t };
t_3 = __nm_c23da749e11f1c0d4();
return { let mut __t = t_2; let __v = t_3; __nm_push("strata.verification.lean.fixture_settings", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_setting_867683ad_kc1d8aca6() -> Arc<Vec<Tstrata_types_SettingLevel>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_setting_867683ad_kc1d8aca6, k_strata_verification_lean_fixture_setting_867683ad_kc1d8aca6__nm_init)) }

fn k_strata_verification_lean_fixture_setting_867683ad_kd128a0ae__nm_init() -> Tstd_Option_0a901e80 {
let mut t_0: Tstrata_types_SettingLevel;
t_0 = __nm_c2986d3af662507f1();
return Tstd_Option_0a901e80 { v: Arc::new(__nm_Tstd_Option_0a901e80::C1(t_0)) };
}

pub fn k_strata_verification_lean_fixture_setting_867683ad_kd128a0ae() -> Tstd_Option_0a901e80 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_setting_867683ad_kd128a0ae, k_strata_verification_lean_fixture_setting_867683ad_kd128a0ae__nm_init)) }

fn k_strata_verification_lean_fixture_setting_867683ad_kd77c2332__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(__nm_te07fafc7630b181e())) };
}

pub fn k_strata_verification_lean_fixture_setting_867683ad_kd77c2332() -> Tstrata_types_Value { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_setting_867683ad_kd77c2332, k_strata_verification_lean_fixture_setting_867683ad_kd77c2332__nm_init)) }

fn k_strata_verification_lean_fixture_setting_867683ad_kfb5fe420__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2((3u64 as i64))) };
}

pub fn k_strata_verification_lean_fixture_setting_867683ad_kfb5fe420() -> Tstrata_types_Value { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_setting_867683ad_kfb5fe420, k_strata_verification_lean_fixture_setting_867683ad_kfb5fe420__nm_init)) }

pub fn k_strata_verification_lean_fixture_trigger_bc6e48f5_u(mut a0: u64, mut a1: Tstrata_types_TriggerEvent, mut a2: Tstd_Option_28e54c83, mut a3: u64, mut a4: Tstd_Option_eb5e3c8e, mut a5: u64) -> Tstrata_types_TriggerDef {
let mut t_0: Big;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Tstrata_types_Result_8e327eea;
let mut r_7: Tstrata_types_TriggerId;
let mut x_8: Tstrata_types_TriggerId;
let mut t_9: Big;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Tstrata_types_Result_0b321b9f;
let mut r_16: Tstrata_types_WorkflowId;
let mut x_17: Tstrata_types_WorkflowId;
let mut t_18: Tstrata_types_PrincipalId;
let mut t_19: Tstd_Option_1e1b3699;
let mut t_20: Tstd_Option_b2614e51;
t_0 = __nm_bofu(((a0) as u128));
t_1 = __nm_bdec(t_0);
t_2 = __nm_cat(__nm_t1817b288f513ba98(), &*{t_1});
t_3 = k_strata_kernel_model_TriggerId_new_8e24ae73(t_2);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8e327eea::C0(__f0) => {
let mut v_4: Tstrata_types_TriggerId;
v_4 = __f0;
r_7 = v_4;
}
__nm_Tstrata_types_Result_8e327eea::C1(__f0) => {
let mut r_6: Tstrata_types_TriggerId;
__nm_fail("strata.verification.lean.fixture_trigger", &*{"the trigger id is valid"});
r_7 = r_6;
}
_ => {
__nm_trap();
}
}
}
x_8 = r_7;
t_9 = __nm_bofu(((a3) as u128));
t_10 = __nm_bdec(t_9);
t_11 = __nm_cat(__nm_ta5db6b756309302f(), &*{t_10});
t_12 = k_strata_kernel_model_WorkflowId_new_3c628c64(t_11);
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0b321b9f::C0(__f0) => {
let mut v_13: Tstrata_types_WorkflowId;
v_13 = __f0;
r_16 = v_13;
}
__nm_Tstrata_types_Result_0b321b9f::C1(__f0) => {
let mut r_15: Tstrata_types_WorkflowId;
__nm_fail("strata.verification.lean.fixture_trigger", &*{"the automation id is valid"});
r_16 = r_15;
}
_ => {
__nm_trap();
}
}
}
x_17 = r_16;
t_18 = k_strata_verification_lean_principal_id_757ee9eb(a5);
t_19 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(t_18)) };
t_20 = __nm_c1fc3093bbf8bbf02();
return Tstrata_types_TriggerDef { f_0: x_8, f_1: a1, f_2: a2, f_3: x_17, f_4: a4, f_5: t_19, f_6: t_20 };
}

pub fn k_strata_verification_lean_fixture_trigger_dc61d067_u(mut a0: u64, mut a1: Tstrata_types_TenantId) -> Arc<Vec<Tstrata_types_SchemaChange>> {
let mut t_0: Tstd_Option_34f1e213;
let mut r_3: Tstrata_types_SegmentId;
let mut x_4: Tstrata_types_SegmentId;
let mut t_5: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_6: Tstrata_types_ObjectTypeId;
let mut t_7: Tstrata_types_TriggerEvent;
let mut t_8: Tstd_Option_28e54c83;
let mut t_9: Tstd_Option_eb5e3c8e;
let mut t_10: Tstrata_types_TriggerDef;
let mut t_11: Tstrata_types_SchemaChange;
let mut t_12: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_13: Tstrata_types_ObjectTypeId;
let mut t_14: Tstrata_types_TriggerEvent;
let mut t_15: Tstd_Option_28e54c83;
let mut t_16: Tstd_Option_eb5e3c8e;
let mut t_17: Tstrata_types_TriggerDef;
let mut t_18: Tstrata_types_SchemaChange;
let mut t_19: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_20: Tstrata_types_ObjectTypeId;
let mut t_21: Tstd_Option_ac72a09a;
let mut t_22: Tstrata_types_TriggerEvent;
let mut t_23: Tstd_Option_28e54c83;
let mut t_24: Tstd_Option_eb5e3c8e;
let mut t_25: Tstrata_types_TriggerDef;
let mut t_26: Tstrata_types_SchemaChange;
let mut t_27: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_28: Tstrata_types_ObjectTypeId;
let mut t_29: Tstrata_types_TriggerEvent;
let mut t_30: Tstd_Option_28e54c83;
let mut t_31: Tstd_Option_eb5e3c8e;
let mut t_32: Tstrata_types_TriggerDef;
let mut t_33: Tstrata_types_SchemaChange;
let mut t_34: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_35: Tstrata_types_LedgerUnit;
let mut t_36: Tstrata_types_TriggerEvent;
let mut t_37: Tstd_Option_28e54c83;
let mut t_38: Tstd_Option_eb5e3c8e;
let mut t_39: Tstrata_types_TriggerDef;
let mut t_40: Tstrata_types_SchemaChange;
let mut t_41: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_42: Tstrata_types_ObjectTypeId;
let mut t_43: Tstrata_types_TriggerEvent;
let mut t_44: Tstd_Option_28e54c83;
let mut t_45: Tstd_Option_eb5e3c8e;
let mut t_46: Tstrata_types_TriggerDef;
let mut t_47: Tstrata_types_SchemaChange;
let mut t_48: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_49: Tstrata_types_ObjectTypeId;
let mut t_50: Tstd_Option_ac72a09a;
let mut t_51: Tstrata_types_TriggerEvent;
let mut t_52: Tstd_Option_28e54c83;
let mut t_53: Tstd_Option_eb5e3c8e;
let mut t_54: Tstrata_types_TriggerDef;
let mut t_55: Tstrata_types_SchemaChange;
let mut t_56: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_57: Tstrata_types_ObjectTypeId;
let mut t_58: Tstrata_types_TriggerEvent;
let mut t_59: Tstrata_types_Scope;
let mut t_60: Tstrata_types_FieldId;
let mut t_61: Tstrata_types_Expr;
let mut t_62: Tstrata_types_Expr;
let mut t_63: Tstd_Option_28e54c83;
let mut t_64: Tstd_Option_eb5e3c8e;
let mut t_65: Tstrata_types_TriggerDef;
let mut t_66: Tstrata_types_SchemaChange;
let mut t_67: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_68: Tstrata_types_TriggerEvent;
let mut t_69: Tstd_Option_28e54c83;
let mut t_70: Tstd_Option_eb5e3c8e;
let mut t_71: Tstrata_types_TriggerDef;
let mut t_72: Tstrata_types_SchemaChange;
let mut t_73: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_74: Tstrata_types_TriggerEvent;
let mut t_75: Tstd_Option_28e54c83;
let mut t_76: Tstd_Option_eb5e3c8e;
let mut t_77: Tstrata_types_TriggerDef;
let mut t_78: Tstrata_types_SchemaChange;
t_0 = k_strata_verification_lean_segment_id_df22c6ec_u(a1, 1u64);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_34f1e213::C0 => {
let mut r_1: Tstrata_types_SegmentId;
__nm_fail("strata.verification.lean.fixture_trigger_changes", &*{"segment 1 has an id"});
r_3 = r_1;
}
__nm_Tstd_Option_34f1e213::C1(__f0) => {
let mut v_2: Tstrata_types_SegmentId;
v_2 = __f0;
r_3 = v_2;
}
_ => {
__nm_trap();
}
}
}
x_4 = r_3;
t_5 = k_strata_verification_lean_fixture_trigger_dc61d067_u_k8282d3e8();
t_6 = k_strata_verification_lean_item_b13d8266(0u8);
t_7 = Tstrata_types_TriggerEvent { v: Arc::new(__nm_Tstrata_types_TriggerEvent::C0(t_6)) };
t_8 = __nm_c1cb97e7aea4839a7();
t_9 = __nm_c55222d24c48abbd7();
t_10 = k_strata_verification_lean_fixture_trigger_bc6e48f5_u(1u64, t_7, t_8, 1u64, t_9, a0);
t_11 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C16(t_10)) };
t_12 = { let mut __t = t_5; let __v = t_11; __nm_push("strata.verification.lean.fixture_trigger_changes", &mut __t, __v); __t };
t_13 = k_strata_verification_lean_part_4e1f474d(0u8);
t_14 = Tstrata_types_TriggerEvent { v: Arc::new(__nm_Tstrata_types_TriggerEvent::C0(t_13)) };
t_15 = k_strata_verification_lean_fixture_trigger_dc61d067_u_ka99d75b8();
t_16 = __nm_c55222d24c48abbd7();
t_17 = k_strata_verification_lean_fixture_trigger_bc6e48f5_u(2u64, t_14, t_15, 1u64, t_16, a0);
t_18 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C16(t_17)) };
t_19 = { let mut __t = t_12; let __v = t_18; __nm_push("strata.verification.lean.fixture_trigger_changes", &mut __t, __v); __t };
t_20 = k_strata_verification_lean_item_b13d8266(0u8);
t_21 = __nm_ce976b50b3a22bcf2();
t_22 = Tstrata_types_TriggerEvent { v: Arc::new(__nm_Tstrata_types_TriggerEvent::C1(t_20, t_21)) };
t_23 = __nm_c1cb97e7aea4839a7();
t_24 = __nm_c55222d24c48abbd7();
t_25 = k_strata_verification_lean_fixture_trigger_bc6e48f5_u(3u64, t_22, t_23, 1u64, t_24, a0);
t_26 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C16(t_25)) };
t_27 = { let mut __t = t_19; let __v = t_26; __nm_push("strata.verification.lean.fixture_trigger_changes", &mut __t, __v); __t };
t_28 = k_strata_verification_lean_item_b13d8266(0u8);
t_29 = Tstrata_types_TriggerEvent { v: Arc::new(__nm_Tstrata_types_TriggerEvent::C2(t_28)) };
t_30 = __nm_c1cb97e7aea4839a7();
t_31 = __nm_c55222d24c48abbd7();
t_32 = k_strata_verification_lean_fixture_trigger_bc6e48f5_u(4u64, t_29, t_30, 2u64, t_31, a0);
t_33 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C16(t_32)) };
t_34 = { let mut __t = t_27; let __v = t_33; __nm_push("strata.verification.lean.fixture_trigger_changes", &mut __t, __v); __t };
t_35 = k_strata_verification_lean_ledger_unit_952fc23c(1u64);
t_36 = Tstrata_types_TriggerEvent { v: Arc::new(__nm_Tstrata_types_TriggerEvent::C5(t_35)) };
t_37 = __nm_c1cb97e7aea4839a7();
t_38 = __nm_c55222d24c48abbd7();
t_39 = k_strata_verification_lean_fixture_trigger_bc6e48f5_u(5u64, t_36, t_37, 3u64, t_38, a0);
t_40 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C16(t_39)) };
t_41 = { let mut __t = t_34; let __v = t_40; __nm_push("strata.verification.lean.fixture_trigger_changes", &mut __t, __v); __t };
t_42 = k_strata_verification_lean_ticket_7ef6042d(0u8);
t_43 = Tstrata_types_TriggerEvent { v: Arc::new(__nm_Tstrata_types_TriggerEvent::C0(t_42)) };
t_44 = __nm_c1cb97e7aea4839a7();
t_45 = __nm_c55222d24c48abbd7();
t_46 = k_strata_verification_lean_fixture_trigger_bc6e48f5_u(6u64, t_43, t_44, 4u64, t_45, a0);
t_47 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C16(t_46)) };
t_48 = { let mut __t = t_41; let __v = t_47; __nm_push("strata.verification.lean.fixture_trigger_changes", &mut __t, __v); __t };
t_49 = k_strata_verification_lean_part_4e1f474d(0u8);
t_50 = __nm_ce976b50b3a22bcf2();
t_51 = Tstrata_types_TriggerEvent { v: Arc::new(__nm_Tstrata_types_TriggerEvent::C1(t_49, t_50)) };
t_52 = __nm_c1cb97e7aea4839a7();
t_53 = k_strata_verification_lean_fixture_trigger_dc61d067_u_k29561aa8();
t_54 = k_strata_verification_lean_fixture_trigger_bc6e48f5_u(7u64, t_51, t_52, 2u64, t_53, a0);
t_55 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C16(t_54)) };
t_56 = { let mut __t = t_48; let __v = t_55; __nm_push("strata.verification.lean.fixture_trigger_changes", &mut __t, __v); __t };
t_57 = k_strata_verification_lean_item_b13d8266(0u8);
t_58 = Tstrata_types_TriggerEvent { v: Arc::new(__nm_Tstrata_types_TriggerEvent::C0(t_57)) };
t_59 = __nm_c759e092d0fd62cce();
t_60 = k_strata_verification_lean_field_id_86ce08b0(3u64);
t_61 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_59, t_60.f_0)) };
t_62 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C12(t_61)) };
t_63 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_62)) };
t_64 = __nm_c55222d24c48abbd7();
t_65 = k_strata_verification_lean_fixture_trigger_bc6e48f5_u(8u64, t_58, t_63, 2u64, t_64, a0);
t_66 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C16(t_65)) };
t_67 = { let mut __t = t_56; let __v = t_66; __nm_push("strata.verification.lean.fixture_trigger_changes", &mut __t, __v); __t };
t_68 = Tstrata_types_TriggerEvent { v: Arc::new(__nm_Tstrata_types_TriggerEvent::C3(x_4.clone())) };
t_69 = __nm_c1cb97e7aea4839a7();
t_70 = __nm_c55222d24c48abbd7();
t_71 = k_strata_verification_lean_fixture_trigger_bc6e48f5_u(9u64, t_68, t_69, 5u64, t_70, a0);
t_72 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C16(t_71)) };
t_73 = { let mut __t = t_67; let __v = t_72; __nm_push("strata.verification.lean.fixture_trigger_changes", &mut __t, __v); __t };
t_74 = Tstrata_types_TriggerEvent { v: Arc::new(__nm_Tstrata_types_TriggerEvent::C4(x_4)) };
t_75 = __nm_c1cb97e7aea4839a7();
t_76 = __nm_c55222d24c48abbd7();
t_77 = k_strata_verification_lean_fixture_trigger_bc6e48f5_u(10u64, t_74, t_75, 5u64, t_76, a0);
t_78 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C16(t_77)) };
return { let mut __t = t_73; let __v = t_78; __nm_push("strata.verification.lean.fixture_trigger_changes", &mut __t, __v); __t };
}

fn k_strata_verification_lean_fixture_trigger_dc61d067_u_k29561aa8__nm_init() -> Tstd_Option_eb5e3c8e {
return Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(1u8)) };
}

pub fn k_strata_verification_lean_fixture_trigger_dc61d067_u_k29561aa8() -> Tstd_Option_eb5e3c8e { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_trigger_dc61d067_u_k29561aa8, k_strata_verification_lean_fixture_trigger_dc61d067_u_k29561aa8__nm_init)) }

fn k_strata_verification_lean_fixture_trigger_dc61d067_u_k8282d3e8__nm_init() -> Arc<Vec<Tstrata_types_SchemaChange>> {
return Arc::new(Vec::<Tstrata_types_SchemaChange>::new());
}

pub fn k_strata_verification_lean_fixture_trigger_dc61d067_u_k8282d3e8() -> Arc<Vec<Tstrata_types_SchemaChange>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_trigger_dc61d067_u_k8282d3e8, k_strata_verification_lean_fixture_trigger_dc61d067_u_k8282d3e8__nm_init)) }

fn k_strata_verification_lean_fixture_trigger_dc61d067_u_ka99d75b8__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_CmpOp;
let mut t_1: Tstrata_types_Expr;
let mut t_2: Tstrata_types_Value;
let mut t_3: Tstrata_types_Expr;
let mut t_4: Tstrata_types_Expr;
t_0 = __nm_cd97ee056c543aca5();
t_1 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(__nm_t31c0f884b2fdd60b())) };
t_2 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2((0u64 as i64))) };
t_3 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_2)) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_0, t_1, t_3)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_4)) };
}

pub fn k_strata_verification_lean_fixture_trigger_dc61d067_u_ka99d75b8() -> Tstd_Option_28e54c83 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_trigger_dc61d067_u_ka99d75b8, k_strata_verification_lean_fixture_trigger_dc61d067_u_ka99d75b8__nm_init)) }

pub fn k_strata_verification_lean_fixture_world_f5480239(mut a0: u8) -> Tstd_Tuple2_6c8374cd {
let mut t_0: Arc<Vec<u64>>;
let mut t_1: Tstd_Tuple2_6c8374cd;
let mut t_2: Tstd_Tuple2_6c8374cd;
let mut t_4: u64;
let mut t_5: u64;
t_0 = k_strata_verification_lean_fixture_world_f5480239_k3732ec6a();
t_1 = k_strata_verification_lean_fixture_world_f5480239_k7e0c3aed();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.verification.lean.fixture_world");
let mut t_3: u64;
let mut t_7: Big;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut x_10: Tstrata_types_TenantId;
let mut x_11: u64;
let mut x_41: Arc<dyn Fn(Tstd_Tuple2_6c8374cd) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd>>>;
let mut t_42: Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd>>;
let mut t_43: Tstrata_types_Principal;
let mut t_44: Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd>;
let mut t_45: Big;
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
let mut t_48: Tstrata_types_PrincipalId;
let mut t_49: Tstrata_types_Intent;
let mut x_50: Tstd_Tuple2_6c8374cd;
let mut r_52: Tstd_Tuple2_6c8374cd;
let mut x_53: Tstd_Tuple2_6c8374cd;
let mut r_73: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_74: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_75: Tstrata_types_ObjectTypeId;
let mut t_76: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_77: Tstrata_types_FieldId;
let mut t_78: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_79: Tstrata_types_FieldId;
let mut t_80: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_81: Tstrata_types_FieldId;
let mut t_82: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_83: Tstrata_types_FieldId;
let mut t_84: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_85: Tstrata_types_SchemaChange;
let mut t_86: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_87: Tstrata_types_ObjectTypeId;
let mut t_88: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_89: Tstrata_types_FieldId;
let mut t_90: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_91: Tstrata_types_FieldId;
let mut t_92: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_93: Tstrata_types_SchemaChange;
let mut t_94: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_95: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_96: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_97: Tstrata_types_PolicyId;
let mut t_98: Tstrata_types_RoleId;
let mut t_99: Tstrata_types_ObjectTypeId;
let mut t_100: Tstrata_types_Resource;
let mut t_101: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>;
let mut t_102: Arc<Vec<Tstrata_types_Action>>;
let mut t_103: Tstd_Set_52c34521;
let mut t_104: Tstd_Option_28e54c83;
let mut t_105: Tstrata_types_PolicyDef;
let mut t_106: Tstrata_types_SchemaChange;
let mut t_107: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_108: Tstrata_types_PolicyId;
let mut t_109: Tstrata_types_RoleId;
let mut t_110: Tstrata_types_ObjectTypeId;
let mut t_111: Tstrata_types_Resource;
let mut t_112: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>;
let mut t_113: Arc<Vec<Tstrata_types_Action>>;
let mut t_114: Tstd_Set_52c34521;
let mut t_115: Tstd_Option_28e54c83;
let mut t_116: Tstrata_types_PolicyDef;
let mut t_117: Tstrata_types_SchemaChange;
let mut t_118: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_119: Tstrata_types_PolicyId;
let mut t_120: Tstrata_types_RoleId;
let mut t_121: Tstrata_types_ObjectTypeId;
let mut t_122: Tstrata_types_Resource;
let mut t_123: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>;
let mut t_124: Arc<Vec<Tstrata_types_Action>>;
let mut t_125: Tstd_Set_52c34521;
let mut t_126: Tstd_Option_28e54c83;
let mut t_127: Tstrata_types_PolicyDef;
let mut t_128: Tstrata_types_SchemaChange;
let mut t_129: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_130: Tstrata_types_PolicyId;
let mut t_131: Tstrata_types_RoleId;
let mut t_132: Tstrata_types_ObjectTypeId;
let mut t_133: Tstrata_types_Resource;
let mut t_134: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>;
let mut t_135: Arc<Vec<Tstrata_types_Action>>;
let mut t_136: Tstd_Set_52c34521;
let mut t_137: Tstd_Option_28e54c83;
let mut t_138: Tstrata_types_PolicyDef;
let mut t_139: Tstrata_types_SchemaChange;
let mut t_140: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_141: Tstrata_types_PolicyId;
let mut t_142: Tstrata_types_RoleId;
let mut t_143: Tstrata_types_ObjectTypeId;
let mut t_144: Tstrata_types_Resource;
let mut t_145: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>;
let mut t_146: Arc<Vec<Tstrata_types_Action>>;
let mut t_147: Tstd_Set_52c34521;
let mut t_148: Tstd_Option_28e54c83;
let mut t_149: Tstrata_types_PolicyDef;
let mut t_150: Tstrata_types_SchemaChange;
let mut t_151: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_152: Tstrata_types_PolicyId;
let mut t_153: Tstrata_types_RoleId;
let mut t_154: Tstrata_types_ObjectTypeId;
let mut t_155: Tstrata_types_Resource;
let mut t_156: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>;
let mut t_157: Arc<Vec<Tstrata_types_Action>>;
let mut t_158: Tstd_Set_52c34521;
let mut t_159: Tstd_Option_28e54c83;
let mut t_160: Tstrata_types_PolicyDef;
let mut t_161: Tstrata_types_SchemaChange;
let mut t_162: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_163: Tstrata_types_PolicyId;
let mut t_164: Tstrata_types_RoleId;
let mut t_165: Tstrata_types_ObjectTypeId;
let mut t_166: Tstrata_types_Resource;
let mut t_167: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>;
let mut t_168: Arc<Vec<Tstrata_types_Action>>;
let mut t_169: Tstd_Set_52c34521;
let mut t_170: Tstd_Option_28e54c83;
let mut t_171: Tstrata_types_PolicyDef;
let mut t_172: Tstrata_types_SchemaChange;
let mut t_173: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_174: Tstrata_types_PolicyId;
let mut t_175: Tstrata_types_RoleId;
let mut t_176: Tstrata_types_ObjectTypeId;
let mut t_177: Tstrata_types_Resource;
let mut t_178: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>;
let mut t_179: Arc<Vec<Tstrata_types_Action>>;
let mut t_180: Tstd_Set_52c34521;
let mut t_181: Tstd_Option_28e54c83;
let mut t_182: Tstrata_types_PolicyDef;
let mut t_183: Tstrata_types_SchemaChange;
let mut t_184: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_185: Tstrata_types_PolicyId;
let mut t_186: Tstrata_types_RoleId;
let mut t_187: Tstrata_types_ObjectTypeId;
let mut t_188: Tstrata_types_Resource;
let mut t_189: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>;
let mut t_190: Arc<Vec<Tstrata_types_Action>>;
let mut t_191: Tstd_Set_52c34521;
let mut t_192: Tstd_Option_28e54c83;
let mut t_193: Tstrata_types_PolicyDef;
let mut t_194: Tstrata_types_SchemaChange;
let mut t_195: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_196: Tstrata_types_PolicyId;
let mut t_197: Tstrata_types_RoleId;
let mut t_198: Tstrata_types_ObjectTypeId;
let mut t_199: Tstrata_types_Resource;
let mut t_200: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>;
let mut t_201: Arc<Vec<Tstrata_types_Action>>;
let mut t_202: Tstd_Set_52c34521;
let mut t_203: Tstd_Option_28e54c83;
let mut t_204: Tstrata_types_PolicyDef;
let mut t_205: Tstrata_types_SchemaChange;
let mut t_206: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_207: Tstrata_types_PolicyId;
let mut t_208: Tstrata_types_RoleId;
let mut t_209: Tstrata_types_Resource;
let mut t_210: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>;
let mut t_211: Arc<Vec<Tstrata_types_Action>>;
let mut t_212: Tstd_Set_52c34521;
let mut t_213: Tstd_Option_28e54c83;
let mut t_214: Tstrata_types_PolicyDef;
let mut t_215: Tstrata_types_SchemaChange;
let mut t_216: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_217: Arc<Vec<u64>>;
let mut t_221: Arc<dyn Fn(u64) -> Tstrata_types_SchemaChange>;
let mut t_222: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_223: u64;
let mut t_224: u64;
let mut t_226: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_227: Tstrata_types_ObjectTypeId;
let mut t_228: Tstrata_types_SchemaChange;
let mut t_229: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_230: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_231: Tstrata_types_WorkflowDef;
let mut t_232: Tstrata_types_SchemaChange;
let mut t_233: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_234: Arc<Vec<u64>>;
let mut t_238: Arc<dyn Fn(u64) -> Tstrata_types_SchemaChange>;
let mut t_239: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_240: u64;
let mut t_241: u64;
let mut t_243: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_244: Tstrata_types_ObjectTypeId;
let mut t_245: Tstrata_types_SchemaChange;
let mut t_246: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_247: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_248: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_249: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_251: u64;
let mut t_252: u64;
let mut t_254: Arc<Vec<u64>>;
let mut t_258: Arc<dyn Fn(u64) -> Tstrata_types_SchemaChange>;
let mut t_259: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_260: u64;
let mut t_261: u64;
let mut t_263: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_264: Tstrata_types_ObjectTypeId;
let mut t_265: Tstrata_types_SchemaChange;
let mut t_266: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_267: Arc<Vec<u64>>;
let mut t_271: Arc<dyn Fn(u64) -> Tstrata_types_SchemaChange>;
let mut t_272: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_273: u64;
let mut t_274: u64;
let mut t_276: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_277: Tstrata_types_RoleId;
let mut t_278: Arc<Vec<Tstrata_types_Permission>>;
let mut t_279: Arc<String>;
let mut t_280: Tstrata_types_Permission;
let mut t_281: Arc<Vec<Tstrata_types_Permission>>;
let mut t_282: Tstrata_types_SchemaChange;
let mut t_283: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_284: Tstrata_types_ObjectTypeId;
let mut t_285: Tstrata_types_SchemaChange;
let mut t_286: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_287: Tstrata_types_ObjectTypeId;
let mut t_288: Tstrata_types_FieldDef;
let mut t_289: Tstrata_types_SchemaChange;
let mut t_290: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_291: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_293: u64;
let mut t_294: u64;
let mut t_296: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_298: u64;
let mut t_299: u64;
let mut t_301: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_303: u64;
let mut t_304: u64;
let mut t_306: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_308: u64;
let mut t_309: u64;
let mut t_311: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_313: u64;
let mut t_314: u64;
let mut t_316: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_318: u64;
let mut t_319: u64;
let mut t_321: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_323: u64;
let mut t_324: u64;
let mut t_326: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_328: u64;
let mut t_329: u64;
let mut t_331: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_333: u64;
let mut t_334: u64;
let mut t_336: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_338: u64;
let mut t_339: u64;
let mut t_341: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_343: u64;
let mut t_344: u64;
let mut t_346: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_348: u64;
let mut t_349: u64;
let mut t_351: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_353: u64;
let mut t_354: u64;
let mut x_356: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_357: Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd>>;
let mut t_358: Tstrata_types_Principal;
let mut t_359: Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd>;
let mut t_360: Tstd_Option_5fb31810;
let mut t_361: Tstrata_types_ExistingData;
let mut t_362: Tstrata_types_Intent;
let mut x_363: Tstd_Tuple2_6c8374cd;
let mut t_364: Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd>>;
let mut t_365: Tstrata_types_Principal;
let mut t_366: Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd>;
let mut t_367: Arc<Vec<u64>>;
let mut t_371: Arc<dyn Fn(u64) -> Tstrata_types_SchemaChange>;
let mut t_372: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_373: u64;
let mut t_374: u64;
let mut t_376: Tstd_Option_5fb31810;
let mut t_377: Tstrata_types_ExistingData;
let mut t_378: Tstrata_types_Intent;
let mut x_379: Tstd_Tuple2_6c8374cd;
let mut t_380: Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd>>;
let mut t_381: Tstrata_types_Principal;
let mut t_382: Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd>;
let mut t_383: u64;
let mut t_384: Tstrata_types_PrincipalId;
let mut t_385: Tstrata_types_RoleId;
let mut t_386: Tstrata_types_Intent;
let mut x_387: Tstd_Tuple2_6c8374cd;
let mut t_388: Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd>>;
let mut t_389: Tstrata_types_Principal;
let mut t_390: Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd>;
let mut t_391: u64;
let mut t_392: Tstrata_types_PrincipalId;
let mut t_393: Tstrata_types_RoleId;
let mut t_394: Tstrata_types_Intent;
let mut x_395: Tstd_Tuple2_6c8374cd;
let mut t_396: Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd>>;
let mut t_397: Tstrata_types_Principal;
let mut t_398: Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd>;
let mut t_399: u64;
let mut t_400: Tstrata_types_PrincipalId;
let mut t_401: Tstrata_types_RoleId;
let mut t_402: Tstrata_types_Intent;
let mut x_403: Tstd_Tuple2_6c8374cd;
let mut r_405: Tstd_Tuple2_6c8374cd;
let mut x_406: Tstd_Tuple2_6c8374cd;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = __nm_bofu(((t_3) as u128));
t_8 = __nm_bdec(t_7);
t_9 = __nm_cat(__nm_t1817b288f513ba98(), &*{t_8});
x_10 = Tstrata_types_TenantId { f_0: t_9 };
x_11 = (t_3).wrapping_mul(100u64);
x_41 = { let __c0 = x_10.clone(); (Arc::new(move |_a0: Tstd_Tuple2_6c8374cd| -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd>> { k_strata_verification_lean_fixture_world_f5480239_l_12(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_6c8374cd) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd>>>) };
t_42 = (&*(x_41.clone()))(t_2);
t_43 = __nm_c77900374458a0d90();
t_44 = (&*(t_42))(t_43);
t_45 = __nm_bofu(((t_3) as u128));
t_46 = __nm_bdec(t_45);
t_47 = __nm_cat(__nm_t1817b288f513ba98(), &*{t_46});
t_48 = k_strata_verification_lean_principal_id_757ee9eb(x_11);
t_49 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C0(t_47, t_48)) };
x_50 = (&*(t_44))(t_49);
if (a0) != 0 {
let mut t_51: Tstrata_kernel_world_World;
t_51 = k_strata_verification_lean_set_fixture_led_d538cb8d_u(x_50.f_0, x_10.clone());
r_52 = Tstd_Tuple2_6c8374cd { f_0: t_51, f_1: x_50.f_1 };
} else {
r_52 = x_50;
}
x_53 = r_52;
if (a0) != 0 {
r_73 = k_strata_verification_lean_fixture_world_f5480239_o0(x_11, x_10.clone());
} else {
r_73 = k_strata_verification_lean_fixture_world_f5480239_kafc2e9a0();
}
t_74 = k_strata_verification_lean_fixture_world_f5480239_kafc2e9a0();
t_75 = k_strata_verification_lean_item_b13d8266(0u8);
t_76 = k_strata_verification_lean_fixture_world_f5480239_k0fb82d35();
t_77 = k_strata_verification_lean_field_id_86ce08b0(1u64);
t_78 = { let mut __t = t_76; let __v = t_77; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_79 = k_strata_verification_lean_field_id_86ce08b0(7u64);
t_80 = { let mut __t = t_78; let __v = t_79; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_81 = k_strata_verification_lean_field_id_86ce08b0(9u64);
t_82 = { let mut __t = t_80; let __v = t_81; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_83 = k_strata_verification_lean_field_id_86ce08b0(10u64);
t_84 = { let mut __t = t_82; let __v = t_83; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_85 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C50(t_75, t_84)) };
t_86 = { let mut __t = t_74; let __v = t_85; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_87 = k_strata_verification_lean_ticket_7ef6042d(0u8);
t_88 = k_strata_verification_lean_fixture_world_f5480239_k0fb82d35();
t_89 = k_strata_verification_lean_field_id_86ce08b0(1u64);
t_90 = { let mut __t = t_88; let __v = t_89; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_91 = k_strata_verification_lean_field_id_86ce08b0(3u64);
t_92 = { let mut __t = t_90; let __v = t_91; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_93 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C50(t_87, t_92)) };
t_94 = { let mut __t = t_86; let __v = t_93; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_95 = k_strata_verification_lean_fixture_queries_ad53c6bc(0u8);
t_96 = k_strata_verification_lean_fixture_world_f5480239_kafc2e9a0();
t_97 = k_strata_verification_lean_fixture_world_f5480239_kade9eff7();
t_98 = k_strata_verification_lean_fixture_world_f5480239_k8b4a57c0();
t_99 = k_strata_verification_lean_item_b13d8266(0u8);
t_100 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(t_99)) };
t_101 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_102 = k_strata_verification_lean_fixture_world_f5480239_k7d9d5922();
t_103 = k_std_set_of_array_2785f41e_u(t_101, t_102);
t_104 = __nm_c1cb97e7aea4839a7();
t_105 = Tstrata_types_PolicyDef { f_0: t_97, f_1: t_98, f_2: t_100, f_3: t_103, f_4: t_104 };
t_106 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C8(t_105)) };
t_107 = { let mut __t = t_96; let __v = t_106; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_108 = k_strata_verification_lean_fixture_world_f5480239_k6f24f0a4();
t_109 = k_strata_verification_lean_fixture_world_f5480239_kd853ba7b();
t_110 = k_strata_verification_lean_item_b13d8266(0u8);
t_111 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(t_110)) };
t_112 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_113 = k_strata_verification_lean_fixture_world_f5480239_k1e50d2d5();
t_114 = k_std_set_of_array_2785f41e_u(t_112, t_113);
t_115 = __nm_c1cb97e7aea4839a7();
t_116 = Tstrata_types_PolicyDef { f_0: t_108, f_1: t_109, f_2: t_111, f_3: t_114, f_4: t_115 };
t_117 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C8(t_116)) };
t_118 = { let mut __t = t_107; let __v = t_117; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_119 = k_strata_verification_lean_fixture_world_f5480239_kdb4d1c97();
t_120 = k_strata_verification_lean_fixture_world_f5480239_kd853ba7b();
t_121 = k_strata_verification_lean_item_b13d8266(0u8);
t_122 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(t_121)) };
t_123 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_124 = k_strata_verification_lean_fixture_world_f5480239_kf390ff83();
t_125 = k_std_set_of_array_2785f41e_u(t_123, t_124);
t_126 = k_strata_verification_lean_fixture_world_f5480239_k239e9de8();
t_127 = Tstrata_types_PolicyDef { f_0: t_119, f_1: t_120, f_2: t_122, f_3: t_125, f_4: t_126 };
t_128 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C8(t_127)) };
t_129 = { let mut __t = t_118; let __v = t_128; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_130 = k_strata_verification_lean_fixture_world_f5480239_kc1e94e05();
t_131 = k_strata_verification_lean_fixture_world_f5480239_k8b4a57c0();
t_132 = k_strata_verification_lean_ticket_7ef6042d(0u8);
t_133 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(t_132)) };
t_134 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_135 = k_strata_verification_lean_fixture_world_f5480239_k7d9d5922();
t_136 = k_std_set_of_array_2785f41e_u(t_134, t_135);
t_137 = __nm_c1cb97e7aea4839a7();
t_138 = Tstrata_types_PolicyDef { f_0: t_130, f_1: t_131, f_2: t_133, f_3: t_136, f_4: t_137 };
t_139 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C8(t_138)) };
t_140 = { let mut __t = t_129; let __v = t_139; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_141 = k_strata_verification_lean_fixture_world_f5480239_k83912288();
t_142 = k_strata_verification_lean_fixture_world_f5480239_kd853ba7b();
t_143 = k_strata_verification_lean_ticket_7ef6042d(0u8);
t_144 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(t_143)) };
t_145 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_146 = k_strata_verification_lean_fixture_world_f5480239_k1e50d2d5();
t_147 = k_std_set_of_array_2785f41e_u(t_145, t_146);
t_148 = __nm_c1cb97e7aea4839a7();
t_149 = Tstrata_types_PolicyDef { f_0: t_141, f_1: t_142, f_2: t_144, f_3: t_147, f_4: t_148 };
t_150 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C8(t_149)) };
t_151 = { let mut __t = t_140; let __v = t_150; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_152 = k_strata_verification_lean_fixture_world_f5480239_k999ec1d7();
t_153 = k_strata_verification_lean_fixture_world_f5480239_kd853ba7b();
t_154 = k_strata_verification_lean_ticket_7ef6042d(0u8);
t_155 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(t_154)) };
t_156 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_157 = k_strata_verification_lean_fixture_world_f5480239_kf390ff83();
t_158 = k_std_set_of_array_2785f41e_u(t_156, t_157);
t_159 = k_strata_verification_lean_fixture_world_f5480239_k771ade45();
t_160 = Tstrata_types_PolicyDef { f_0: t_152, f_1: t_153, f_2: t_155, f_3: t_158, f_4: t_159 };
t_161 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C8(t_160)) };
t_162 = { let mut __t = t_151; let __v = t_161; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_163 = k_strata_verification_lean_fixture_world_f5480239_k5a46e542();
t_164 = k_strata_verification_lean_fixture_world_f5480239_k8b4a57c0();
t_165 = k_strata_verification_lean_part_4e1f474d(0u8);
t_166 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(t_165)) };
t_167 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_168 = k_strata_verification_lean_fixture_world_f5480239_k7d9d5922();
t_169 = k_std_set_of_array_2785f41e_u(t_167, t_168);
t_170 = __nm_c1cb97e7aea4839a7();
t_171 = Tstrata_types_PolicyDef { f_0: t_163, f_1: t_164, f_2: t_166, f_3: t_169, f_4: t_170 };
t_172 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C8(t_171)) };
t_173 = { let mut __t = t_162; let __v = t_172; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_174 = k_strata_verification_lean_fixture_world_f5480239_kb3933c78();
t_175 = k_strata_verification_lean_fixture_world_f5480239_kd853ba7b();
t_176 = k_strata_verification_lean_part_4e1f474d(0u8);
t_177 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(t_176)) };
t_178 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_179 = k_strata_verification_lean_fixture_world_f5480239_k1e50d2d5();
t_180 = k_std_set_of_array_2785f41e_u(t_178, t_179);
t_181 = __nm_c1cb97e7aea4839a7();
t_182 = Tstrata_types_PolicyDef { f_0: t_174, f_1: t_175, f_2: t_177, f_3: t_180, f_4: t_181 };
t_183 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C8(t_182)) };
t_184 = { let mut __t = t_173; let __v = t_183; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_185 = k_strata_verification_lean_fixture_world_f5480239_k1074f34c();
t_186 = k_strata_verification_lean_fixture_world_f5480239_kd853ba7b();
t_187 = k_strata_verification_lean_part_4e1f474d(0u8);
t_188 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(t_187)) };
t_189 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_190 = k_strata_verification_lean_fixture_world_f5480239_kf390ff83();
t_191 = k_std_set_of_array_2785f41e_u(t_189, t_190);
t_192 = k_strata_verification_lean_fixture_world_f5480239_k239e9de8();
t_193 = Tstrata_types_PolicyDef { f_0: t_185, f_1: t_186, f_2: t_188, f_3: t_191, f_4: t_192 };
t_194 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C8(t_193)) };
t_195 = { let mut __t = t_184; let __v = t_194; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_196 = k_strata_verification_lean_fixture_world_f5480239_k6fa025e9();
t_197 = k_strata_verification_lean_fixture_world_f5480239_kd9471f78();
t_198 = k_strata_verification_lean_part_4e1f474d(0u8);
t_199 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(t_198)) };
t_200 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_201 = k_strata_verification_lean_fixture_world_f5480239_ke6efbd6b();
t_202 = k_std_set_of_array_2785f41e_u(t_200, t_201);
t_203 = k_strata_verification_lean_fixture_world_f5480239_k8977e958();
t_204 = Tstrata_types_PolicyDef { f_0: t_196, f_1: t_197, f_2: t_199, f_3: t_202, f_4: t_203 };
t_205 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C8(t_204)) };
t_206 = { let mut __t = t_195; let __v = t_205; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_207 = k_strata_verification_lean_fixture_world_f5480239_k6ee12985();
t_208 = k_strata_verification_lean_fixture_world_f5480239_k8b4a57c0();
t_209 = __nm_c27b418a23f25aac2();
t_210 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_211 = k_strata_verification_lean_fixture_world_f5480239_k0896abb2();
t_212 = k_std_set_of_array_2785f41e_u(t_210, t_211);
t_213 = __nm_c1cb97e7aea4839a7();
t_214 = Tstrata_types_PolicyDef { f_0: t_207, f_1: t_208, f_2: t_209, f_3: t_212, f_4: t_213 };
t_215 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C8(t_214)) };
t_216 = { let mut __t = t_206; let __v = t_215; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_217 = k_strata_verification_lean_fixture_world_f5480239_k3732ec6a();
t_221 = { (Arc::new(move |_a0: u64| -> Tstrata_types_SchemaChange { k_strata_verification_lean_fixture_world_f5480239_l_218(_a0) }) as Arc<dyn Fn(u64) -> Tstrata_types_SchemaChange>) };
t_222 = Arc::new(Vec::<Tstrata_types_SchemaChange>::new());
t_223 = 0u64;
t_224 = (t_217.len() as u64);
'l_L_225: loop {
__nm_tick("strata.verification.lean.fixture_world");
if ((((t_223) >= (t_224)) as u8)) != 0 {
break 'l_L_225;
} else {
}
{ let __v = (&*(t_221.clone()))(t_217[__nm_ix(t_223)].clone()); __nm_push("strata.verification.lean.fixture_world", &mut t_222, __v); }
t_223 = (t_223).wrapping_add(1u64);
}
t_226 = k_strata_verification_lean_fixture_world_f5480239_kafc2e9a0();
t_227 = k_strata_verification_lean_profile_a6b643de(0u8);
t_228 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C0(t_227, __nm_t14287665da71f13a())) };
t_229 = { let mut __t = t_226; let __v = t_228; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_230 = k_strata_verification_lean_fixture_world_f5480239_kafc2e9a0();
t_231 = k_strata_verification_lean_ticket_workflow_6507c30f(0u8);
t_232 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C10(t_231)) };
t_233 = { let mut __t = t_230; let __v = t_232; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_234 = k_strata_verification_lean_fixture_world_f5480239_k0bfff4d2();
t_238 = { (Arc::new(move |_a0: u64| -> Tstrata_types_SchemaChange { k_strata_verification_lean_fixture_world_f5480239_l_235(_a0) }) as Arc<dyn Fn(u64) -> Tstrata_types_SchemaChange>) };
t_239 = Arc::new(Vec::<Tstrata_types_SchemaChange>::new());
t_240 = 0u64;
t_241 = (t_234.len() as u64);
'l_L_242: loop {
__nm_tick("strata.verification.lean.fixture_world");
if ((((t_240) >= (t_241)) as u8)) != 0 {
break 'l_L_242;
} else {
}
{ let __v = (&*(t_238.clone()))(t_234[__nm_ix(t_240)].clone()); __nm_push("strata.verification.lean.fixture_world", &mut t_239, __v); }
t_240 = (t_240).wrapping_add(1u64);
}
t_243 = k_strata_verification_lean_fixture_world_f5480239_kafc2e9a0();
t_244 = k_strata_verification_lean_ticket_7ef6042d(0u8);
t_245 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C0(t_244, __nm_t6dbb1c1ff12e4e3d())) };
t_246 = { let mut __t = t_243; let __v = t_245; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_247 = k_strata_verification_lean_part_constraint_3cf9ee85(0u8);
t_248 = k_strata_verification_lean_item_constraint_644a3ded(0u8);
t_249 = t_248;
t_251 = 0u64;
t_252 = (t_247.len() as u64);
'l_L_253: loop {
__nm_tick("strata.verification.lean.fixture_world");
let mut t_250: Tstrata_types_SchemaChange;
if ((((t_251) >= (t_252)) as u8)) != 0 {
break 'l_L_253;
} else {
}
t_250 = t_247[__nm_ix(t_251)].clone();
{ let __v = t_250; __nm_push("strata.verification.lean.fixture_world", &mut t_249, __v); }
t_251 = (t_251).wrapping_add(1u64);
}
t_254 = k_strata_verification_lean_fixture_world_f5480239_k187ab627();
t_258 = { (Arc::new(move |_a0: u64| -> Tstrata_types_SchemaChange { k_strata_verification_lean_fixture_world_f5480239_l_255(_a0) }) as Arc<dyn Fn(u64) -> Tstrata_types_SchemaChange>) };
t_259 = Arc::new(Vec::<Tstrata_types_SchemaChange>::new());
t_260 = 0u64;
t_261 = (t_254.len() as u64);
'l_L_262: loop {
__nm_tick("strata.verification.lean.fixture_world");
if ((((t_260) >= (t_261)) as u8)) != 0 {
break 'l_L_262;
} else {
}
{ let __v = (&*(t_258.clone()))(t_254[__nm_ix(t_260)].clone()); __nm_push("strata.verification.lean.fixture_world", &mut t_259, __v); }
t_260 = (t_260).wrapping_add(1u64);
}
t_263 = k_strata_verification_lean_fixture_world_f5480239_kafc2e9a0();
t_264 = k_strata_verification_lean_part_4e1f474d(0u8);
t_265 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C0(t_264, __nm_t6ed25f9b7e2c6282())) };
t_266 = { let mut __t = t_263; let __v = t_265; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_267 = k_strata_verification_lean_fixture_world_f5480239_kc7d06a58();
t_271 = { (Arc::new(move |_a0: u64| -> Tstrata_types_SchemaChange { k_strata_verification_lean_fixture_world_f5480239_l_268(_a0) }) as Arc<dyn Fn(u64) -> Tstrata_types_SchemaChange>) };
t_272 = Arc::new(Vec::<Tstrata_types_SchemaChange>::new());
t_273 = 0u64;
t_274 = (t_267.len() as u64);
'l_L_275: loop {
__nm_tick("strata.verification.lean.fixture_world");
if ((((t_273) >= (t_274)) as u8)) != 0 {
break 'l_L_275;
} else {
}
{ let __v = (&*(t_271.clone()))(t_267[__nm_ix(t_273)].clone()); __nm_push("strata.verification.lean.fixture_world", &mut t_272, __v); }
t_273 = (t_273).wrapping_add(1u64);
}
t_276 = k_strata_verification_lean_fixture_world_f5480239_k1fb6c7ea();
t_277 = k_strata_verification_lean_fixture_world_f5480239_k8b4a57c0();
t_278 = k_strata_verification_lean_fixture_world_f5480239_kf6ccf2df();
t_279 = k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8(0u8);
t_280 = Tstrata_types_Permission { v: Arc::new(__nm_Tstrata_types_Permission::C0(t_279)) };
t_281 = { let mut __t = t_278; let __v = t_280; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_282 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C7(t_277, t_281)) };
t_283 = { let mut __t = t_276; let __v = t_282; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_284 = k_strata_verification_lean_item_b13d8266(0u8);
t_285 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C0(t_284, __nm_ta35ad4e41e2b06c8())) };
t_286 = { let mut __t = t_283; let __v = t_285; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_287 = k_strata_verification_lean_item_b13d8266(0u8);
t_288 = k_strata_verification_lean_field_def_0dfa2c22_u(1u64, 1u8);
t_289 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C1(t_287, t_288)) };
t_290 = { let mut __t = t_286; let __v = t_289; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_291 = t_290;
t_293 = 0u64;
t_294 = (t_272.len() as u64);
'l_L_295: loop {
__nm_tick("strata.verification.lean.fixture_world");
let mut t_292: Tstrata_types_SchemaChange;
if ((((t_293) >= (t_294)) as u8)) != 0 {
break 'l_L_295;
} else {
}
t_292 = t_272[__nm_ix(t_293)].clone();
{ let __v = t_292; __nm_push("strata.verification.lean.fixture_world", &mut t_291, __v); }
t_293 = (t_293).wrapping_add(1u64);
}
t_296 = t_291;
t_298 = 0u64;
t_299 = (t_266.len() as u64);
'l_L_300: loop {
__nm_tick("strata.verification.lean.fixture_world");
let mut t_297: Tstrata_types_SchemaChange;
if ((((t_298) >= (t_299)) as u8)) != 0 {
break 'l_L_300;
} else {
}
t_297 = t_266[__nm_ix(t_298)].clone();
{ let __v = t_297; __nm_push("strata.verification.lean.fixture_world", &mut t_296, __v); }
t_298 = (t_298).wrapping_add(1u64);
}
t_301 = t_296;
t_303 = 0u64;
t_304 = (t_259.len() as u64);
'l_L_305: loop {
__nm_tick("strata.verification.lean.fixture_world");
let mut t_302: Tstrata_types_SchemaChange;
if ((((t_303) >= (t_304)) as u8)) != 0 {
break 'l_L_305;
} else {
}
t_302 = t_259[__nm_ix(t_303)].clone();
{ let __v = t_302; __nm_push("strata.verification.lean.fixture_world", &mut t_301, __v); }
t_303 = (t_303).wrapping_add(1u64);
}
t_306 = t_301;
t_308 = 0u64;
t_309 = (t_249.len() as u64);
'l_L_310: loop {
__nm_tick("strata.verification.lean.fixture_world");
let mut t_307: Tstrata_types_SchemaChange;
if ((((t_308) >= (t_309)) as u8)) != 0 {
break 'l_L_310;
} else {
}
t_307 = t_249[__nm_ix(t_308)].clone();
{ let __v = t_307; __nm_push("strata.verification.lean.fixture_world", &mut t_306, __v); }
t_308 = (t_308).wrapping_add(1u64);
}
t_311 = t_306;
t_313 = 0u64;
t_314 = (t_246.len() as u64);
'l_L_315: loop {
__nm_tick("strata.verification.lean.fixture_world");
let mut t_312: Tstrata_types_SchemaChange;
if ((((t_313) >= (t_314)) as u8)) != 0 {
break 'l_L_315;
} else {
}
t_312 = t_246[__nm_ix(t_313)].clone();
{ let __v = t_312; __nm_push("strata.verification.lean.fixture_world", &mut t_311, __v); }
t_313 = (t_313).wrapping_add(1u64);
}
t_316 = t_311;
t_318 = 0u64;
t_319 = (t_239.len() as u64);
'l_L_320: loop {
__nm_tick("strata.verification.lean.fixture_world");
let mut t_317: Tstrata_types_SchemaChange;
if ((((t_318) >= (t_319)) as u8)) != 0 {
break 'l_L_320;
} else {
}
t_317 = t_239[__nm_ix(t_318)].clone();
{ let __v = t_317; __nm_push("strata.verification.lean.fixture_world", &mut t_316, __v); }
t_318 = (t_318).wrapping_add(1u64);
}
t_321 = t_316;
t_323 = 0u64;
t_324 = (t_233.len() as u64);
'l_L_325: loop {
__nm_tick("strata.verification.lean.fixture_world");
let mut t_322: Tstrata_types_SchemaChange;
if ((((t_323) >= (t_324)) as u8)) != 0 {
break 'l_L_325;
} else {
}
t_322 = t_233[__nm_ix(t_323)].clone();
{ let __v = t_322; __nm_push("strata.verification.lean.fixture_world", &mut t_321, __v); }
t_323 = (t_323).wrapping_add(1u64);
}
t_326 = t_321;
t_328 = 0u64;
t_329 = (t_229.len() as u64);
'l_L_330: loop {
__nm_tick("strata.verification.lean.fixture_world");
let mut t_327: Tstrata_types_SchemaChange;
if ((((t_328) >= (t_329)) as u8)) != 0 {
break 'l_L_330;
} else {
}
t_327 = t_229[__nm_ix(t_328)].clone();
{ let __v = t_327; __nm_push("strata.verification.lean.fixture_world", &mut t_326, __v); }
t_328 = (t_328).wrapping_add(1u64);
}
t_331 = t_326;
t_333 = 0u64;
t_334 = (t_222.len() as u64);
'l_L_335: loop {
__nm_tick("strata.verification.lean.fixture_world");
let mut t_332: Tstrata_types_SchemaChange;
if ((((t_333) >= (t_334)) as u8)) != 0 {
break 'l_L_335;
} else {
}
t_332 = t_222[__nm_ix(t_333)].clone();
{ let __v = t_332; __nm_push("strata.verification.lean.fixture_world", &mut t_331, __v); }
t_333 = (t_333).wrapping_add(1u64);
}
t_336 = t_331;
t_338 = 0u64;
t_339 = (t_216.len() as u64);
'l_L_340: loop {
__nm_tick("strata.verification.lean.fixture_world");
let mut t_337: Tstrata_types_SchemaChange;
if ((((t_338) >= (t_339)) as u8)) != 0 {
break 'l_L_340;
} else {
}
t_337 = t_216[__nm_ix(t_338)].clone();
{ let __v = t_337; __nm_push("strata.verification.lean.fixture_world", &mut t_336, __v); }
t_338 = (t_338).wrapping_add(1u64);
}
t_341 = t_336;
t_343 = 0u64;
t_344 = (t_95.len() as u64);
'l_L_345: loop {
__nm_tick("strata.verification.lean.fixture_world");
let mut t_342: Tstrata_types_SchemaChange;
if ((((t_343) >= (t_344)) as u8)) != 0 {
break 'l_L_345;
} else {
}
t_342 = t_95[__nm_ix(t_343)].clone();
{ let __v = t_342; __nm_push("strata.verification.lean.fixture_world", &mut t_341, __v); }
t_343 = (t_343).wrapping_add(1u64);
}
t_346 = t_341;
t_348 = 0u64;
t_349 = (t_94.len() as u64);
'l_L_350: loop {
__nm_tick("strata.verification.lean.fixture_world");
let mut t_347: Tstrata_types_SchemaChange;
if ((((t_348) >= (t_349)) as u8)) != 0 {
break 'l_L_350;
} else {
}
t_347 = t_94[__nm_ix(t_348)].clone();
{ let __v = t_347; __nm_push("strata.verification.lean.fixture_world", &mut t_346, __v); }
t_348 = (t_348).wrapping_add(1u64);
}
t_351 = t_346;
t_353 = 0u64;
t_354 = (r_73.len() as u64);
'l_L_355: loop {
__nm_tick("strata.verification.lean.fixture_world");
let mut t_352: Tstrata_types_SchemaChange;
if ((((t_353) >= (t_354)) as u8)) != 0 {
break 'l_L_355;
} else {
}
t_352 = r_73[__nm_ix(t_353)].clone();
{ let __v = t_352; __nm_push("strata.verification.lean.fixture_world", &mut t_351, __v); }
t_353 = (t_353).wrapping_add(1u64);
}
x_356 = t_351;
t_357 = (&*(x_41.clone()))(x_53);
t_358 = k_strata_verification_lean_principal_76a2b6da(x_11);
t_359 = (&*(t_357))(t_358);
t_360 = __nm_cffe6c06d97d8f81a();
t_361 = __nm_c7dfe9fc74b798697();
t_362 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C1(x_356, t_360, t_361)) };
x_363 = (&*(t_359))(t_362);
t_364 = (&*(x_41.clone()))(x_363);
t_365 = k_strata_verification_lean_principal_76a2b6da(x_11);
t_366 = (&*(t_364))(t_365);
t_367 = k_strata_verification_lean_fixture_world_f5480239_ka706499d();
t_371 = { (Arc::new(move |_a0: u64| -> Tstrata_types_SchemaChange { k_strata_verification_lean_fixture_world_f5480239_l_368(_a0) }) as Arc<dyn Fn(u64) -> Tstrata_types_SchemaChange>) };
t_372 = Arc::new(Vec::<Tstrata_types_SchemaChange>::new());
t_373 = 0u64;
t_374 = (t_367.len() as u64);
'l_L_375: loop {
__nm_tick("strata.verification.lean.fixture_world");
if ((((t_373) >= (t_374)) as u8)) != 0 {
break 'l_L_375;
} else {
}
{ let __v = (&*(t_371.clone()))(t_367[__nm_ix(t_373)].clone()); __nm_push("strata.verification.lean.fixture_world", &mut t_372, __v); }
t_373 = (t_373).wrapping_add(1u64);
}
t_376 = __nm_cffe6c06d97d8f81a();
t_377 = __nm_c7dfe9fc74b798697();
t_378 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C1(t_372, t_376, t_377)) };
x_379 = (&*(t_366))(t_378);
t_380 = (&*(x_41.clone()))(x_379);
t_381 = k_strata_verification_lean_principal_76a2b6da(x_11);
t_382 = (&*(t_380))(t_381);
t_383 = (x_11).wrapping_add(1u64);
t_384 = k_strata_verification_lean_principal_id_757ee9eb(t_383);
t_385 = k_strata_verification_lean_fixture_world_f5480239_k8b4a57c0();
t_386 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C2(t_384, t_385)) };
x_387 = (&*(t_382))(t_386);
t_388 = (&*(x_41.clone()))(x_387);
t_389 = k_strata_verification_lean_principal_76a2b6da(x_11);
t_390 = (&*(t_388))(t_389);
t_391 = (x_11).wrapping_add(2u64);
t_392 = k_strata_verification_lean_principal_id_757ee9eb(t_391);
t_393 = k_strata_verification_lean_fixture_world_f5480239_kd853ba7b();
t_394 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C2(t_392, t_393)) };
x_395 = (&*(t_390))(t_394);
t_396 = (&*(x_41))(x_395);
t_397 = k_strata_verification_lean_principal_76a2b6da(x_11);
t_398 = (&*(t_396))(t_397);
t_399 = (x_11).wrapping_add(3u64);
t_400 = k_strata_verification_lean_principal_id_757ee9eb(t_399);
t_401 = k_strata_verification_lean_fixture_world_f5480239_kd853ba7b();
t_402 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C2(t_400, t_401)) };
x_403 = (&*(t_398))(t_402);
if (a0) != 0 {
let mut t_404: Tstrata_kernel_world_World;
t_404 = k_strata_verification_lean_set_fixture_led_d538cb8d_u(x_403.f_0, x_10);
r_405 = Tstd_Tuple2_6c8374cd { f_0: t_404, f_1: x_403.f_1 };
} else {
r_405 = x_403;
}
x_406 = r_405;
t_2 = x_406;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

fn k_strata_verification_lean_fixture_world_f5480239_k0896abb2__nm_init() -> Arc<Vec<Tstrata_types_Action>> {
let mut t_0: Arc<Vec<Tstrata_types_Action>>;
let mut t_1: Tstrata_types_Action;
t_0 = Arc::new(Vec::<Tstrata_types_Action>::new());
t_1 = __nm_c8d067e32915063b8();
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k0896abb2() -> Arc<Vec<Tstrata_types_Action>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_world_f5480239_k0896abb2, k_strata_verification_lean_fixture_world_f5480239_k0896abb2__nm_init)) }

fn k_strata_verification_lean_fixture_world_f5480239_k0bfff4d2__nm_init() -> Arc<Vec<u64>> {
let mut t_0: Arc<Vec<u64>>;
let mut t_1: Arc<Vec<u64>>;
let mut t_2: Arc<Vec<u64>>;
t_0 = Arc::new(Vec::<u64>::new());
t_1 = { let mut __t = t_0; let __v = 1u64; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = 2u64; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
return { let mut __t = t_2; let __v = 3u64; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k0bfff4d2() -> Arc<Vec<u64>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_world_f5480239_k0bfff4d2, k_strata_verification_lean_fixture_world_f5480239_k0bfff4d2__nm_init)) }

fn k_strata_verification_lean_fixture_world_f5480239_k0fb82d35__nm_init() -> Arc<Vec<Tstrata_types_FieldId>> {
return Arc::new(Vec::<Tstrata_types_FieldId>::new());
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k0fb82d35() -> Arc<Vec<Tstrata_types_FieldId>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_world_f5480239_k0fb82d35, k_strata_verification_lean_fixture_world_f5480239_k0fb82d35__nm_init)) }

fn k_strata_verification_lean_fixture_world_f5480239_k1074f34c__nm_init() -> Tstrata_types_PolicyId {
return Tstrata_types_PolicyId { f_0: __nm_t2c0ef169feb2ebad() };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k1074f34c() -> Tstrata_types_PolicyId { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_world_f5480239_k1074f34c, k_strata_verification_lean_fixture_world_f5480239_k1074f34c__nm_init)) }

fn k_strata_verification_lean_fixture_world_f5480239_k187ab627__nm_init() -> Arc<Vec<u64>> {
let mut t_0: Arc<Vec<u64>>;
let mut t_1: Arc<Vec<u64>>;
let mut t_2: Arc<Vec<u64>>;
let mut t_3: Arc<Vec<u64>>;
let mut t_4: Arc<Vec<u64>>;
t_0 = Arc::new(Vec::<u64>::new());
t_1 = { let mut __t = t_0; let __v = 1u64; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = 2u64; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = 3u64; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_4 = { let mut __t = t_3; let __v = 4u64; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
return { let mut __t = t_4; let __v = 5u64; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k187ab627() -> Arc<Vec<u64>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_world_f5480239_k187ab627, k_strata_verification_lean_fixture_world_f5480239_k187ab627__nm_init)) }

fn k_strata_verification_lean_fixture_world_f5480239_k1e50d2d5__nm_init() -> Arc<Vec<Tstrata_types_Action>> {
let mut t_0: Arc<Vec<Tstrata_types_Action>>;
let mut t_1: Tstrata_types_Action;
let mut t_2: Arc<Vec<Tstrata_types_Action>>;
let mut t_3: Tstrata_types_Action;
t_0 = Arc::new(Vec::<Tstrata_types_Action>::new());
t_1 = __nm_cd8553772cad69445();
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_3 = __nm_cd7e907b0be59c8de();
return { let mut __t = t_2; let __v = t_3; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k1e50d2d5() -> Arc<Vec<Tstrata_types_Action>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_world_f5480239_k1e50d2d5, k_strata_verification_lean_fixture_world_f5480239_k1e50d2d5__nm_init)) }

fn k_strata_verification_lean_fixture_world_f5480239_k1fb6c7ea__nm_init() -> Arc<Vec<Tstrata_types_SchemaChange>> {
let mut t_0: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_1: Tstrata_types_RoleId;
let mut t_2: Tstrata_types_RoleDef;
let mut t_3: Tstrata_types_SchemaChange;
let mut t_4: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_5: Tstrata_types_RoleId;
let mut t_6: Tstrata_types_RoleDef;
let mut t_7: Tstrata_types_SchemaChange;
t_0 = Arc::new(Vec::<Tstrata_types_SchemaChange>::new());
t_1 = Tstrata_types_RoleId { f_0: __nm_t917ab95b78409eea() };
t_2 = Tstrata_types_RoleDef { f_0: t_1, f_1: __nm_t917ab95b78409eea() };
t_3 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C6(t_2)) };
t_4 = { let mut __t = t_0; let __v = t_3; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_5 = Tstrata_types_RoleId { f_0: __nm_t7861ebcff2407aaa() };
t_6 = Tstrata_types_RoleDef { f_0: t_5, f_1: __nm_t7861ebcff2407aaa() };
t_7 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C6(t_6)) };
return { let mut __t = t_4; let __v = t_7; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k1fb6c7ea() -> Arc<Vec<Tstrata_types_SchemaChange>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_world_f5480239_k1fb6c7ea, k_strata_verification_lean_fixture_world_f5480239_k1fb6c7ea__nm_init)) }

fn k_strata_verification_lean_fixture_world_f5480239_k239e9de8__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_CmpOp;
let mut t_1: Tstrata_types_Scope;
let mut t_2: Tstrata_types_Expr;
let mut t_3: Tstrata_types_Expr;
let mut t_4: Tstrata_types_Expr;
t_0 = __nm_c39be7b67c33bbd00();
t_1 = __nm_c3009ab5c1d86c946();
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_1, __nm_tddf1143f1c018b26())) };
t_3 = __nm_c8980303cc5222626();
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_0, t_2, t_3)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_4)) };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k239e9de8() -> Tstd_Option_28e54c83 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_world_f5480239_k239e9de8, k_strata_verification_lean_fixture_world_f5480239_k239e9de8__nm_init)) }

fn k_strata_verification_lean_fixture_world_f5480239_k3732ec6a__nm_init() -> Arc<Vec<u64>> {
let mut t_0: Arc<Vec<u64>>;
let mut t_1: Arc<Vec<u64>>;
t_0 = Arc::new(Vec::<u64>::new());
t_1 = { let mut __t = t_0; let __v = 1u64; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = 2u64; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k3732ec6a() -> Arc<Vec<u64>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_world_f5480239_k3732ec6a, k_strata_verification_lean_fixture_world_f5480239_k3732ec6a__nm_init)) }

fn k_strata_verification_lean_fixture_world_f5480239_k5a46e542__nm_init() -> Tstrata_types_PolicyId {
return Tstrata_types_PolicyId { f_0: __nm_tdf069093ee63cc87() };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k5a46e542() -> Tstrata_types_PolicyId { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_world_f5480239_k5a46e542, k_strata_verification_lean_fixture_world_f5480239_k5a46e542__nm_init)) }

fn k_strata_verification_lean_fixture_world_f5480239_k6ee12985__nm_init() -> Tstrata_types_PolicyId {
return Tstrata_types_PolicyId { f_0: __nm_t87d23f078216bf12() };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k6ee12985() -> Tstrata_types_PolicyId { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_world_f5480239_k6ee12985, k_strata_verification_lean_fixture_world_f5480239_k6ee12985__nm_init)) }

fn k_strata_verification_lean_fixture_world_f5480239_k6f24f0a4__nm_init() -> Tstrata_types_PolicyId {
return Tstrata_types_PolicyId { f_0: __nm_tb025a87b0bca04d7() };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k6f24f0a4() -> Tstrata_types_PolicyId { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_world_f5480239_k6f24f0a4, k_strata_verification_lean_fixture_world_f5480239_k6f24f0a4__nm_init)) }

fn k_strata_verification_lean_fixture_world_f5480239_k6fa025e9__nm_init() -> Tstrata_types_PolicyId {
return Tstrata_types_PolicyId { f_0: __nm_t06605643d53f72cf() };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k6fa025e9() -> Tstrata_types_PolicyId { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_world_f5480239_k6fa025e9, k_strata_verification_lean_fixture_world_f5480239_k6fa025e9__nm_init)) }

fn k_strata_verification_lean_fixture_world_f5480239_k771ade45__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Arc<Vec<Tstrata_types_Expr>>;
let mut t_1: Tstrata_types_CmpOp;
let mut t_2: Tstrata_types_Scope;
let mut t_3: Tstrata_types_Expr;
let mut t_4: Tstrata_types_Expr;
let mut t_5: Tstrata_types_Expr;
let mut t_6: Arc<Vec<Tstrata_types_Expr>>;
let mut t_7: Tstrata_types_CmpOp;
let mut t_8: Tstrata_types_Scope;
let mut t_9: Tstrata_types_Expr;
let mut t_10: Tstrata_types_Value;
let mut t_11: Tstrata_types_Expr;
let mut t_12: Tstrata_types_Expr;
let mut t_13: Arc<Vec<Tstrata_types_Expr>>;
let mut t_14: Tstrata_types_Expr;
t_0 = Arc::new(Vec::<Tstrata_types_Expr>::new());
t_1 = __nm_c39be7b67c33bbd00();
t_2 = __nm_c3009ab5c1d86c946();
t_3 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_2, __nm_tddf1143f1c018b26())) };
t_4 = __nm_c8980303cc5222626();
t_5 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_1, t_3, t_4)) };
t_6 = { let mut __t = t_0; let __v = t_5; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_7 = __nm_c079952335442a15b();
t_8 = __nm_c759e092d0fd62cce();
t_9 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_8, __nm_tcb6424f4d3eec902())) };
t_10 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2((5u64 as i64))) };
t_11 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_10)) };
t_12 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_7, t_9, t_11)) };
t_13 = { let mut __t = t_6; let __v = t_12; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_14 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C8(t_13)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_14)) };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k771ade45() -> Tstd_Option_28e54c83 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_world_f5480239_k771ade45, k_strata_verification_lean_fixture_world_f5480239_k771ade45__nm_init)) }

fn k_strata_verification_lean_fixture_world_f5480239_k7d9d5922__nm_init() -> Arc<Vec<Tstrata_types_Action>> {
let mut t_0: Arc<Vec<Tstrata_types_Action>>;
let mut t_1: Tstrata_types_Action;
let mut t_2: Arc<Vec<Tstrata_types_Action>>;
let mut t_3: Tstrata_types_Action;
let mut t_4: Arc<Vec<Tstrata_types_Action>>;
let mut t_5: Tstrata_types_Action;
let mut t_6: Arc<Vec<Tstrata_types_Action>>;
let mut t_7: Tstrata_types_Action;
t_0 = Arc::new(Vec::<Tstrata_types_Action>::new());
t_1 = __nm_cd8553772cad69445();
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_3 = __nm_cd7e907b0be59c8de();
t_4 = { let mut __t = t_2; let __v = t_3; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_5 = __nm_cf4f789ea8d153cdf();
t_6 = { let mut __t = t_4; let __v = t_5; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_7 = __nm_c37854f3762555568();
return { let mut __t = t_6; let __v = t_7; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k7d9d5922() -> Arc<Vec<Tstrata_types_Action>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_world_f5480239_k7d9d5922, k_strata_verification_lean_fixture_world_f5480239_k7d9d5922__nm_init)) }

fn k_strata_verification_lean_fixture_world_f5480239_k7e0c3aed__nm_init() -> Tstd_Tuple2_6c8374cd {
let mut t_0: Tstd_Map_5d3037b4;
let mut t_1: Tstrata_kernel_world_World;
let mut t_2: Arc<Vec<Tstd_Tuple2_8ea368e9>>;
t_0 = k_std_map_empty_3084ab9c();
t_1 = Tstrata_kernel_world_World { f_0: t_0 };
t_2 = Arc::new(Vec::<Tstd_Tuple2_8ea368e9>::new());
return Tstd_Tuple2_6c8374cd { f_0: t_1, f_1: t_2 };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k7e0c3aed() -> Tstd_Tuple2_6c8374cd { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_world_f5480239_k7e0c3aed, k_strata_verification_lean_fixture_world_f5480239_k7e0c3aed__nm_init)) }

fn k_strata_verification_lean_fixture_world_f5480239_k83912288__nm_init() -> Tstrata_types_PolicyId {
return Tstrata_types_PolicyId { f_0: __nm_t3d97559e61ef2769() };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k83912288() -> Tstrata_types_PolicyId { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_world_f5480239_k83912288, k_strata_verification_lean_fixture_world_f5480239_k83912288__nm_init)) }

fn k_strata_verification_lean_fixture_world_f5480239_k8977e958__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_Expr;
let mut t_1: Tstrata_types_Expr;
t_0 = __nm_c8980303cc5222626();
t_1 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C12(t_0)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_1)) };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k8977e958() -> Tstd_Option_28e54c83 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_world_f5480239_k8977e958, k_strata_verification_lean_fixture_world_f5480239_k8977e958__nm_init)) }

fn k_strata_verification_lean_fixture_world_f5480239_k8b4a57c0__nm_init() -> Tstrata_types_RoleId {
return Tstrata_types_RoleId { f_0: __nm_t917ab95b78409eea() };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k8b4a57c0() -> Tstrata_types_RoleId { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_world_f5480239_k8b4a57c0, k_strata_verification_lean_fixture_world_f5480239_k8b4a57c0__nm_init)) }

fn k_strata_verification_lean_fixture_world_f5480239_k999ec1d7__nm_init() -> Tstrata_types_PolicyId {
return Tstrata_types_PolicyId { f_0: __nm_t113a840865d0e16b() };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k999ec1d7() -> Tstrata_types_PolicyId { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_world_f5480239_k999ec1d7, k_strata_verification_lean_fixture_world_f5480239_k999ec1d7__nm_init)) }

fn k_strata_verification_lean_fixture_world_f5480239_ka706499d__nm_init() -> Arc<Vec<u64>> {
let mut t_0: Arc<Vec<u64>>;
let mut t_1: Arc<Vec<u64>>;
t_0 = Arc::new(Vec::<u64>::new());
t_1 = { let mut __t = t_0; let __v = 11u64; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = 12u64; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_ka706499d() -> Arc<Vec<u64>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_world_f5480239_ka706499d, k_strata_verification_lean_fixture_world_f5480239_ka706499d__nm_init)) }

fn k_strata_verification_lean_fixture_world_f5480239_kade9eff7__nm_init() -> Tstrata_types_PolicyId {
return Tstrata_types_PolicyId { f_0: __nm_tdabaa8b00257174e() };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_kade9eff7() -> Tstrata_types_PolicyId { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_world_f5480239_kade9eff7, k_strata_verification_lean_fixture_world_f5480239_kade9eff7__nm_init)) }

fn k_strata_verification_lean_fixture_world_f5480239_kafc2e9a0__nm_init() -> Arc<Vec<Tstrata_types_SchemaChange>> {
return Arc::new(Vec::<Tstrata_types_SchemaChange>::new());
}

pub fn k_strata_verification_lean_fixture_world_f5480239_kafc2e9a0() -> Arc<Vec<Tstrata_types_SchemaChange>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_world_f5480239_kafc2e9a0, k_strata_verification_lean_fixture_world_f5480239_kafc2e9a0__nm_init)) }

fn k_strata_verification_lean_fixture_world_f5480239_kb3933c78__nm_init() -> Tstrata_types_PolicyId {
return Tstrata_types_PolicyId { f_0: __nm_tba94b1b359ccb6de() };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_kb3933c78() -> Tstrata_types_PolicyId { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_world_f5480239_kb3933c78, k_strata_verification_lean_fixture_world_f5480239_kb3933c78__nm_init)) }

fn k_strata_verification_lean_fixture_world_f5480239_kc1e94e05__nm_init() -> Tstrata_types_PolicyId {
return Tstrata_types_PolicyId { f_0: __nm_t0ba453fb4f263619() };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_kc1e94e05() -> Tstrata_types_PolicyId { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_world_f5480239_kc1e94e05, k_strata_verification_lean_fixture_world_f5480239_kc1e94e05__nm_init)) }

fn k_strata_verification_lean_fixture_world_f5480239_kc7d06a58__nm_init() -> Arc<Vec<u64>> {
let mut t_0: Arc<Vec<u64>>;
let mut t_1: Arc<Vec<u64>>;
let mut t_2: Arc<Vec<u64>>;
let mut t_3: Arc<Vec<u64>>;
let mut t_4: Arc<Vec<u64>>;
let mut t_5: Arc<Vec<u64>>;
let mut t_6: Arc<Vec<u64>>;
let mut t_7: Arc<Vec<u64>>;
let mut t_8: Arc<Vec<u64>>;
let mut t_9: Arc<Vec<u64>>;
t_0 = Arc::new(Vec::<u64>::new());
t_1 = { let mut __t = t_0; let __v = 0u64; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = 2u64; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = 3u64; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_4 = { let mut __t = t_3; let __v = 4u64; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_5 = { let mut __t = t_4; let __v = 5u64; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_6 = { let mut __t = t_5; let __v = 6u64; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_7 = { let mut __t = t_6; let __v = 7u64; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_8 = { let mut __t = t_7; let __v = 8u64; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_9 = { let mut __t = t_8; let __v = 9u64; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
return { let mut __t = t_9; let __v = 10u64; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_kc7d06a58() -> Arc<Vec<u64>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_world_f5480239_kc7d06a58, k_strata_verification_lean_fixture_world_f5480239_kc7d06a58__nm_init)) }

fn k_strata_verification_lean_fixture_world_f5480239_kd853ba7b__nm_init() -> Tstrata_types_RoleId {
return Tstrata_types_RoleId { f_0: __nm_t7861ebcff2407aaa() };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_kd853ba7b() -> Tstrata_types_RoleId { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_world_f5480239_kd853ba7b, k_strata_verification_lean_fixture_world_f5480239_kd853ba7b__nm_init)) }

fn k_strata_verification_lean_fixture_world_f5480239_kd9471f78__nm_init() -> Tstrata_types_RoleId {
return Tstrata_types_RoleId { f_0: __nm_t81aab85281e0c45f() };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_kd9471f78() -> Tstrata_types_RoleId { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_world_f5480239_kd9471f78, k_strata_verification_lean_fixture_world_f5480239_kd9471f78__nm_init)) }

fn k_strata_verification_lean_fixture_world_f5480239_kdb4d1c97__nm_init() -> Tstrata_types_PolicyId {
return Tstrata_types_PolicyId { f_0: __nm_tc9c3ce31c562eea8() };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_kdb4d1c97() -> Tstrata_types_PolicyId { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_world_f5480239_kdb4d1c97, k_strata_verification_lean_fixture_world_f5480239_kdb4d1c97__nm_init)) }

fn k_strata_verification_lean_fixture_world_f5480239_ke6efbd6b__nm_init() -> Arc<Vec<Tstrata_types_Action>> {
let mut t_0: Arc<Vec<Tstrata_types_Action>>;
let mut t_1: Tstrata_types_Action;
t_0 = Arc::new(Vec::<Tstrata_types_Action>::new());
t_1 = __nm_cd7e907b0be59c8de();
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_ke6efbd6b() -> Arc<Vec<Tstrata_types_Action>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_world_f5480239_ke6efbd6b, k_strata_verification_lean_fixture_world_f5480239_ke6efbd6b__nm_init)) }

fn k_strata_verification_lean_fixture_world_f5480239_kf390ff83__nm_init() -> Arc<Vec<Tstrata_types_Action>> {
let mut t_0: Arc<Vec<Tstrata_types_Action>>;
let mut t_1: Tstrata_types_Action;
let mut t_2: Arc<Vec<Tstrata_types_Action>>;
let mut t_3: Tstrata_types_Action;
t_0 = Arc::new(Vec::<Tstrata_types_Action>::new());
t_1 = __nm_cf4f789ea8d153cdf();
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_3 = __nm_c37854f3762555568();
return { let mut __t = t_2; let __v = t_3; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_kf390ff83() -> Arc<Vec<Tstrata_types_Action>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_world_f5480239_kf390ff83, k_strata_verification_lean_fixture_world_f5480239_kf390ff83__nm_init)) }

fn k_strata_verification_lean_fixture_world_f5480239_kf6ccf2df__nm_init() -> Arc<Vec<Tstrata_types_Permission>> {
return Arc::new(Vec::<Tstrata_types_Permission>::new());
}

pub fn k_strata_verification_lean_fixture_world_f5480239_kf6ccf2df() -> Arc<Vec<Tstrata_types_Permission>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_fixture_world_f5480239_kf6ccf2df, k_strata_verification_lean_fixture_world_f5480239_kf6ccf2df__nm_init)) }

pub fn k_strata_verification_lean_fixture_world_f5480239_l_12(mut cp_40: Tstrata_types_TenantId, mut a0: Tstd_Tuple2_6c8374cd) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd>> {
return { let __c0 = a0; let __c1 = cp_40; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd> { k_strata_verification_lean_fixture_world_f5480239_l_13(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd>>) };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_l_13(mut cp_38: Tstd_Tuple2_6c8374cd, mut cp_39: Tstrata_types_TenantId, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd> {
return { let __c0 = cp_38; let __c1 = cp_39; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_Intent| -> Tstd_Tuple2_6c8374cd { k_strata_verification_lean_fixture_world_f5480239_l_14(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd>) };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_l_14(mut cp_15: Tstd_Tuple2_6c8374cd, mut cp_19: Tstrata_types_TenantId, mut cp_20: Tstrata_types_Principal, mut a0: Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd {
let mut t_16: Big;
let mut t_17: Big;
let mut x_18: Big;
let mut t_21: Tstd_Option_a1cfebd0;
let mut t_22: i64;
let mut t_23: Tstrata_types_Timestamp;
let mut t_24: Tstd_Option_ac72a09a;
let mut t_25: Tstd_Option_ac72a09a;
let mut t_26: Tstd_Option_5db7c0d0;
let mut t_27: Tstd_Option_e029f5cd;
let mut t_28: Tstd_Option_b1f4c429;
let mut x_29: Tstrata_types_Context;
let mut x_30: Tstrata_types_Result_d1e0ddb8;
let mut r_34: Tstrata_kernel_world_World;
let mut x_35: Tstrata_kernel_world_World;
let mut t_36: Tstd_Tuple2_8ea368e9;
let mut t_37: Arc<Vec<Tstd_Tuple2_8ea368e9>>;
t_16 = __nm_bofu((((cp_15.f_1.len() as u64)) as u128));
t_17 = Big::S(1i64);
x_18 = __nm_badd(t_16, t_17);
t_21 = __nm_cdc2766b90a6f8085();
if (((__nm_blt(x_18.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_18.clone())))) != 0 {
__nm_fail("strata.verification.lean.fixture_world", &*{"i64 out of range"});
} else {
}
t_22 = ((__nm_btos(x_18)) as i64);
t_23 = Tstrata_types_Timestamp { f_0: t_22 };
t_24 = __nm_ce976b50b3a22bcf2();
t_25 = __nm_ce976b50b3a22bcf2();
t_26 = __nm_caca67c6be4e49b2d();
t_27 = __nm_c7b2276ccfbf317bf();
t_28 = __nm_ceac958980ffa14fb();
x_29 = Tstrata_types_Context { f_0: cp_19, f_1: cp_20, f_2: t_21, f_3: t_23, f_4: __nm_t447b9ec05daec6c5(), f_5: t_24, f_6: t_25, f_7: t_26, f_8: t_27, f_9: t_28 };
x_30 = k_strata_kernel_world_World_step_40a55319_u(cp_15.f_0, a0.clone(), x_29.clone());
{ let __nm_s = x_30;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d1e0ddb8::C0(__f0) => {
let mut v_31: Tstd_Tuple2_f320c89e;
v_31 = __f0;
r_34 = v_31.f_0;
}
__nm_Tstrata_types_Result_d1e0ddb8::C1(__f0) => {
let mut r_33: Tstrata_kernel_world_World;
__nm_fail("strata.verification.lean.fixture_world", &*{"the fixture world installs"});
r_34 = r_33;
}
_ => {
__nm_trap();
}
}
}
x_35 = r_34;
t_36 = Tstd_Tuple2_8ea368e9 { f_0: x_29, f_1: a0 };
t_37 = { let mut __t = cp_15.f_1; let __v = t_36; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
return Tstd_Tuple2_6c8374cd { f_0: x_35, f_1: t_37 };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_l_218(mut a0: u64) -> Tstrata_types_SchemaChange {
let mut t_219: Tstrata_types_ObjectTypeId;
let mut t_220: Tstrata_types_FieldDef;
t_219 = k_strata_verification_lean_profile_a6b643de(0u8);
t_220 = k_strata_verification_lean_profile_field_d_1a9184fb(a0);
return Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C1(t_219, t_220)) };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_l_235(mut a0: u64) -> Tstrata_types_SchemaChange {
let mut t_236: Tstrata_types_ObjectTypeId;
let mut t_237: Tstrata_types_FieldDef;
t_236 = k_strata_verification_lean_ticket_7ef6042d(0u8);
t_237 = k_strata_verification_lean_ticket_field_de_07e92ab4(a0);
return Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C1(t_236, t_237)) };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_l_255(mut a0: u64) -> Tstrata_types_SchemaChange {
let mut t_256: Tstrata_types_ObjectTypeId;
let mut t_257: Tstrata_types_FieldDef;
t_256 = k_strata_verification_lean_part_4e1f474d(0u8);
t_257 = k_strata_verification_lean_part_field_def_ac945529(a0);
return Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C1(t_256, t_257)) };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_l_268(mut a0: u64) -> Tstrata_types_SchemaChange {
let mut t_269: Tstrata_types_ObjectTypeId;
let mut t_270: Tstrata_types_FieldDef;
t_269 = k_strata_verification_lean_item_b13d8266(0u8);
t_270 = k_strata_verification_lean_field_def_0dfa2c22_u(a0, 0u8);
return Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C1(t_269, t_270)) };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_l_368(mut a0: u64) -> Tstrata_types_SchemaChange {
let mut t_369: Tstrata_types_ObjectTypeId;
let mut t_370: Tstrata_types_FieldDef;
t_369 = k_strata_verification_lean_item_b13d8266(0u8);
t_370 = k_strata_verification_lean_field_def_0dfa2c22_u(a0, 0u8);
return Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C1(t_369, t_370)) };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_o0(mut x_11: u64, mut x_10: Tstrata_types_TenantId) -> Arc<Vec<Tstrata_types_SchemaChange>> {
let mut t_54: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_55: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_56: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_57: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_58: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_60: u64;
let mut t_61: u64;
let mut t_63: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_65: u64;
let mut t_66: u64;
let mut t_68: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_70: u64;
let mut t_71: u64;
let mut r_73: Arc<Vec<Tstrata_types_SchemaChange>>;
t_54 = k_strata_verification_lean_fixture_trigger_dc61d067_u(x_11, x_10);
t_55 = k_strata_verification_lean_fixture_automat_5fd7ab3b(x_11);
t_56 = k_strata_verification_lean_fixture_operati_eb08e6cf(0u8);
t_57 = k_strata_verification_lean_fixture_setting_867683ad(0u8);
t_58 = t_57;
t_60 = 0u64;
t_61 = (t_56.len() as u64);
'l_L_62: loop {
__nm_tick("strata.verification.lean.fixture_world");
let mut t_59: Tstrata_types_SchemaChange;
if ((((t_60) >= (t_61)) as u8)) != 0 {
break 'l_L_62;
} else {
}
t_59 = t_56[__nm_ix(t_60)].clone();
{ let __v = t_59; __nm_push("strata.verification.lean.fixture_world", &mut t_58, __v); }
t_60 = (t_60).wrapping_add(1u64);
}
t_63 = t_58;
t_65 = 0u64;
t_66 = (t_55.len() as u64);
'l_L_67: loop {
__nm_tick("strata.verification.lean.fixture_world");
let mut t_64: Tstrata_types_SchemaChange;
if ((((t_65) >= (t_66)) as u8)) != 0 {
break 'l_L_67;
} else {
}
t_64 = t_55[__nm_ix(t_65)].clone();
{ let __v = t_64; __nm_push("strata.verification.lean.fixture_world", &mut t_63, __v); }
t_65 = (t_65).wrapping_add(1u64);
}
t_68 = t_63;
t_70 = 0u64;
t_71 = (t_54.len() as u64);
'l_L_72: loop {
__nm_tick("strata.verification.lean.fixture_world");
let mut t_69: Tstrata_types_SchemaChange;
if ((((t_70) >= (t_71)) as u8)) != 0 {
break 'l_L_72;
} else {
}
t_69 = t_54[__nm_ix(t_70)].clone();
{ let __v = t_69; __nm_push("strata.verification.lean.fixture_world", &mut t_68, __v); }
t_70 = (t_70).wrapping_add(1u64);
}
r_73 = t_68;
return r_73;
}

pub fn k_strata_verification_lean_hand_written_ddfe6153(mut a0: Arc<String>) -> Arc<String> {
let mut t_0: u8;
let mut r_16: Arc<String>;
t_0 = k_std_str_starts_with_27c40306_u(a0.clone(), __nm_t5a3ce65663129e8c());
if (t_0) != 0 {
r_16 = a0;
} else {
let mut t_1: Arc<Vec<Big>>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut x_4: Big;
let mut t_5: Big;
let mut t_6: u8;
let mut r_15: Arc<String>;
t_1 = k_strata_verification_lean_hand_written_ddfe6153_kb40e8c5d();
t_2 = k_std_unicode_encode_7dd1ca56(t_1);
t_3 = __nm_cat(t_2, &*{"scenario h-"});
x_4 = k_std_str_find_f01bda8b_u(a0.clone(), t_3);
t_5 = Big::S(0i64);
t_6 = __nm_blt(x_4.clone(), t_5);
if (t_6) != 0 {
r_15 = __nm_t3776096e9733584b();
} else {
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: Big;
let mut t_10: Big;
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: Big;
let mut t_14: u64;
t_7 = Big::S(1i64);
t_8 = __nm_badd(x_4.clone(), t_7);
t_9 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_10 = Big::S(1i64);
t_11 = __nm_badd(x_4, t_10);
t_12 = __nm_bsub(t_9, t_11);
t_13 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_12.clone(), Big::S(0i64))) | (((__nm_blt(t_13.clone(), t_8.clone())) | (__nm_blt(__nm_bsub(t_13.clone(), t_8.clone()), t_12.clone())))))))) != 0 {
__nm_fail("strata.verification.lean.hand_written", &*{"str.slice: range out of bounds"});
} else {
}
t_14 = (((__nm_btos(t_8.clone())) as u64)).wrapping_add(((__nm_btos(t_12.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_8.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_14)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean.hand_written", &*{"str.slice: not on character boundaries"});
} else {
}
r_15 = __nm_sslice(&*{a0}, ((__nm_btos(t_8)) as u64), ((__nm_btos(t_12)) as u64));
}
r_16 = r_15;
}
return r_16;
}

fn k_strata_verification_lean_hand_written_ddfe6153_kb40e8c5d__nm_init() -> Arc<Vec<Big>> {
let mut t_0: Arc<Vec<Big>>;
let mut t_1: Big;
t_0 = Arc::new(Vec::<Big>::new());
t_1 = Big::S(10i64);
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.verification.lean.hand_written", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_hand_written_ddfe6153_kb40e8c5d() -> Arc<Vec<Big>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_hand_written_ddfe6153_kb40e8c5d, k_strata_verification_lean_hand_written_ddfe6153_kb40e8c5d__nm_init)) }

pub fn k_strata_verification_lean_item_b13d8266(mut a0: u8) -> Tstrata_types_ObjectTypeId {
let mut t_0: Tstrata_types_Result_7a93bc8b;
let mut r_4: Tstrata_types_ObjectTypeId;
t_0 = k_strata_kernel_model_ObjectTypeId_new_a0bd6147(__nm_td7ebccbcedf99647());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_7a93bc8b::C0(__f0) => {
let mut v_1: Tstrata_types_ObjectTypeId;
v_1 = __f0;
r_4 = v_1;
}
__nm_Tstrata_types_Result_7a93bc8b::C1(__f0) => {
let mut r_3: Tstrata_types_ObjectTypeId;
__nm_fail("strata.verification.lean.item", &*{"fixture identifiers are valid"});
r_4 = r_3;
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_verification_lean_item_constraint_644a3ded(mut a0: u8) -> Arc<Vec<Tstrata_types_SchemaChange>> {
let mut t_0: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_1: Tstrata_types_ObjectTypeId;
let mut t_2: Tstrata_types_Result_5163a08d;
let mut r_6: Tstrata_types_ConstraintId;
let mut t_7: Tstrata_types_Expr;
let mut t_8: Tstrata_types_ConstraintDef;
let mut t_9: Tstrata_types_SchemaChange;
let mut t_10: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_11: Tstrata_types_ObjectTypeId;
let mut t_12: Tstrata_types_Result_5163a08d;
let mut r_16: Tstrata_types_ConstraintId;
let mut t_17: Tstrata_types_Expr;
let mut t_18: Tstrata_types_ConstraintDef;
let mut t_19: Tstrata_types_SchemaChange;
t_0 = k_strata_verification_lean_item_constraint_644a3ded_k367d9868();
t_1 = k_strata_verification_lean_item_b13d8266(0u8);
t_2 = k_strata_kernel_model_ConstraintId_new_f3b1e0fa(__nm_t299993cdaea2e697());
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5163a08d::C0(__f0) => {
let mut v_3: Tstrata_types_ConstraintId;
v_3 = __f0;
r_6 = v_3;
}
__nm_Tstrata_types_Result_5163a08d::C1(__f0) => {
let mut r_5: Tstrata_types_ConstraintId;
__nm_fail("strata.verification.lean.item_constraints", &*{"fixture identifiers are valid"});
r_6 = r_5;
}
_ => {
__nm_trap();
}
}
}
t_7 = k_strata_verification_lean_item_constraint_644a3ded_k394fa750();
t_8 = Tstrata_types_ConstraintDef { f_0: r_6, f_1: t_7, f_2: __nm_t70f226179c37c83c() };
t_9 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C4(t_1, t_8)) };
t_10 = { let mut __t = t_0; let __v = t_9; __nm_push("strata.verification.lean.item_constraints", &mut __t, __v); __t };
t_11 = k_strata_verification_lean_item_b13d8266(0u8);
t_12 = k_strata_kernel_model_ConstraintId_new_f3b1e0fa(__nm_t24279557c195b03d());
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5163a08d::C0(__f0) => {
let mut v_13: Tstrata_types_ConstraintId;
v_13 = __f0;
r_16 = v_13;
}
__nm_Tstrata_types_Result_5163a08d::C1(__f0) => {
let mut r_15: Tstrata_types_ConstraintId;
__nm_fail("strata.verification.lean.item_constraints", &*{"fixture identifiers are valid"});
r_16 = r_15;
}
_ => {
__nm_trap();
}
}
}
t_17 = k_strata_verification_lean_item_constraint_644a3ded_k4fea1f03();
t_18 = Tstrata_types_ConstraintDef { f_0: r_16, f_1: t_17, f_2: __nm_tb040ec5b025841b8() };
t_19 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C4(t_11, t_18)) };
return { let mut __t = t_10; let __v = t_19; __nm_push("strata.verification.lean.item_constraints", &mut __t, __v); __t };
}

fn k_strata_verification_lean_item_constraint_644a3ded_k367d9868__nm_init() -> Arc<Vec<Tstrata_types_SchemaChange>> {
return Arc::new(Vec::<Tstrata_types_SchemaChange>::new());
}

pub fn k_strata_verification_lean_item_constraint_644a3ded_k367d9868() -> Arc<Vec<Tstrata_types_SchemaChange>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_item_constraint_644a3ded_k367d9868, k_strata_verification_lean_item_constraint_644a3ded_k367d9868__nm_init)) }

fn k_strata_verification_lean_item_constraint_644a3ded_k394fa750__nm_init() -> Tstrata_types_Expr {
let mut t_0: Arc<Vec<Tstrata_types_Expr>>;
let mut t_1: Tstrata_types_Scope;
let mut t_2: Tstrata_types_Expr;
let mut t_3: Tstrata_types_Expr;
let mut t_4: Arc<Vec<Tstrata_types_Expr>>;
let mut t_5: Tstrata_types_CmpOp;
let mut t_6: Tstrata_types_Scope;
let mut t_7: Tstrata_types_Expr;
let mut t_8: Tstrata_types_Value;
let mut t_9: Tstrata_types_Expr;
let mut t_10: Tstrata_types_Expr;
let mut t_11: Arc<Vec<Tstrata_types_Expr>>;
t_0 = Arc::new(Vec::<Tstrata_types_Expr>::new());
t_1 = __nm_c3009ab5c1d86c946();
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_1, __nm_tcb6424f4d3eec902())) };
t_3 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C12(t_2)) };
t_4 = { let mut __t = t_0; let __v = t_3; __nm_push("strata.verification.lean.item_constraints", &mut __t, __v); __t };
t_5 = __nm_c4d585f84faff0289();
t_6 = __nm_c3009ab5c1d86c946();
t_7 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_6, __nm_tcb6424f4d3eec902())) };
t_8 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2((0u64 as i64))) };
t_9 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_8)) };
t_10 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_5, t_7, t_9)) };
t_11 = { let mut __t = t_4; let __v = t_10; __nm_push("strata.verification.lean.item_constraints", &mut __t, __v); __t };
return Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C9(t_11)) };
}

pub fn k_strata_verification_lean_item_constraint_644a3ded_k394fa750() -> Tstrata_types_Expr { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_item_constraint_644a3ded_k394fa750, k_strata_verification_lean_item_constraint_644a3ded_k394fa750__nm_init)) }

fn k_strata_verification_lean_item_constraint_644a3ded_k4fea1f03__nm_init() -> Tstrata_types_Expr {
let mut t_0: Tstrata_types_CmpOp;
let mut t_1: Tstrata_types_Scope;
let mut t_2: Tstrata_types_Expr;
let mut t_3: Tstrata_types_Value;
let mut t_4: Tstrata_types_Expr;
t_0 = __nm_c948c4bcc47824dab();
t_1 = __nm_c3009ab5c1d86c946();
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_1, __nm_tbe188b75699b66be())) };
t_3 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(__nm_t0a73befa42032dc5())) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_3)) };
return Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_0, t_2, t_4)) };
}

pub fn k_strata_verification_lean_item_constraint_644a3ded_k4fea1f03() -> Tstrata_types_Expr { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_item_constraint_644a3ded_k4fea1f03, k_strata_verification_lean_item_constraint_644a3ded_k4fea1f03__nm_init)) }

pub fn k_strata_verification_lean_item_default_38cdd556(mut a0: u64) -> Tstd_Option_28e54c83 {
let mut t_0: u8;
let mut r_3: Tstd_Option_28e54c83;
t_0 = (((a0) == (6u64)) as u8);
if (t_0) != 0 {
r_3 = k_strata_verification_lean_item_default_38cdd556_kf1ace13c();
} else {
let mut t_1: u8;
let mut r_2: Tstd_Option_28e54c83;
t_1 = (((a0) == (9u64)) as u8);
if (t_1) != 0 {
r_2 = k_strata_verification_lean_item_default_38cdd556_kcf105c67();
} else {
r_2 = __nm_c1cb97e7aea4839a7();
}
r_3 = r_2;
}
return r_3;
}

fn k_strata_verification_lean_item_default_38cdd556_kcf105c67__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_Expr;
t_0 = __nm_c8980303cc5222626();
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_0)) };
}

pub fn k_strata_verification_lean_item_default_38cdd556_kcf105c67() -> Tstd_Option_28e54c83 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_item_default_38cdd556_kcf105c67, k_strata_verification_lean_item_default_38cdd556_kcf105c67__nm_init)) }

fn k_strata_verification_lean_item_default_38cdd556_kf1ace13c__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_Value;
let mut t_1: Tstrata_types_Expr;
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2((7u64 as i64))) };
t_1 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_0)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_1)) };
}

pub fn k_strata_verification_lean_item_default_38cdd556_kf1ace13c() -> Tstd_Option_28e54c83 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_item_default_38cdd556_kf1ace13c, k_strata_verification_lean_item_default_38cdd556_kf1ace13c__nm_init)) }

pub fn k_strata_verification_lean_item_read_d576ef0b(mut a0: u64) -> Tstd_Option_28e54c83 {
let mut t_0: u8;
let mut r_1: Tstd_Option_28e54c83;
t_0 = (((a0) == (10u64)) as u8);
if (t_0) != 0 {
r_1 = k_strata_verification_lean_item_read_d576ef0b_k2b1df333();
} else {
r_1 = __nm_c1cb97e7aea4839a7();
}
return r_1;
}

fn k_strata_verification_lean_item_read_d576ef0b_k2b1df333__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_CmpOp;
let mut t_1: Tstrata_types_Scope;
let mut t_2: Tstrata_types_Expr;
let mut t_3: Tstrata_types_Value;
let mut t_4: Tstrata_types_Expr;
let mut t_5: Tstrata_types_Expr;
t_0 = __nm_c39be7b67c33bbd00();
t_1 = __nm_c3009ab5c1d86c946();
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_1, __nm_t3a3ddc5d4dfa944e())) };
t_3 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(1u8)) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_3)) };
t_5 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_0, t_2, t_4)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_5)) };
}

pub fn k_strata_verification_lean_item_read_d576ef0b_k2b1df333() -> Tstd_Option_28e54c83 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_item_read_d576ef0b_k2b1df333, k_strata_verification_lean_item_read_d576ef0b_k2b1df333__nm_init)) }

pub fn k_strata_verification_lean_ledger_pool_2edab92a(mut a0: u64) -> Tstrata_types_LedgerPoolName {
let mut t_0: Big;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
t_0 = __nm_bofu(((a0) as u128));
t_1 = __nm_bdec(t_0);
t_2 = __nm_cat(__nm_t214fb570cff5d0e6(), &*{t_1});
return Tstrata_types_LedgerPoolName { f_0: t_2 };
}

pub fn k_strata_verification_lean_ledger_unit_952fc23c(mut a0: u64) -> Tstrata_types_LedgerUnit {
let mut t_0: Big;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
t_0 = __nm_bofu(((a0) as u128));
t_1 = __nm_bdec(t_0);
t_2 = __nm_cat(__nm_t65660eec8677b1d1(), &*{t_1});
return Tstrata_types_LedgerUnit { f_0: t_2 };
}

pub fn k_strata_verification_lean_numbered_segmen_7b377766_u(mut a0: Big, mut a1: Tstrata_types_TenantId, mut a2: Big) -> Tstrata_types_SegmentId {
'l_tail: loop {
__nm_tick("strata.verification.lean.numbered_segment_ids/loop0");
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Tstrata_types_SegmentKey;
let mut x_6: Tstrata_types_SegmentId;
let mut t_7: u64;
let mut t_8: Big;
let mut t_9: Big;
let mut t_10: u64;
let mut t_11: u8;
let mut r_14: Tstrata_types_SegmentId;
t_0 = __nm_bdec(a0.clone());
t_1 = __nm_cat(__nm_tf19d1e4e1309eba8(), &*{t_0});
t_2 = __nm_cat(t_1, &*{"-"});
t_3 = __nm_bdec(a2.clone());
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = Tstrata_types_SegmentKey { f_0: t_4 };
x_6 = k_strata_kernel_segments_derive_segment_id_5a47b808_u(a1.clone(), t_5);
t_7 = k_strata_verification_lean_segment_slot_13cefc47(x_6.clone());
t_8 = Big::S(1i64);
t_9 = __nm_bsub(a0.clone(), t_8);
if (((__nm_blt(t_9.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_9.clone())))) != 0 {
__nm_fail("strata.verification.lean.numbered_segment_ids/loop0", &*{"u64 out of range"});
} else {
}
t_10 = ((__nm_btos(t_9)) as u64);
t_11 = (((t_7) == (t_10)) as u8);
if (t_11) != 0 {
r_14 = x_6;
} else {
let mut t_12: Big;
let mut t_13: Big;
let mut tcp_a0: Big;
let mut tcp_a1: Tstrata_types_TenantId;
let mut tcp_a2: Big;
t_12 = Big::S(1i64);
t_13 = __nm_badd(a2, t_12);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_13;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
return r_14;
}
}

pub fn k_strata_verification_lean_numbered_segmen_dce74a26(mut a0: Tstrata_types_TenantId) -> Arc<Vec<Tstrata_types_SegmentId>> {
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: Arc<Vec<Big>>;
let mut t_6: Arc<dyn Fn(Big) -> Tstrata_types_SegmentId>;
let mut t_7: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_8: u64;
let mut t_9: u64;
t_0 = Big::S(1i64);
t_1 = Big::S(101i64);
t_2 = k_std_array_range_b5e8a0dd_u(t_0, t_1);
t_6 = { let __c0 = a0; (Arc::new(move |_a0: Big| -> Tstrata_types_SegmentId { k_strata_verification_lean_numbered_segmen_dce74a26_l_3(__c0.clone(), _a0) }) as Arc<dyn Fn(Big) -> Tstrata_types_SegmentId>) };
t_7 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
t_8 = 0u64;
t_9 = (t_2.len() as u64);
'l_L_10: loop {
__nm_tick("strata.verification.lean.numbered_segment_ids");
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
{ let __v = (&*(t_6.clone()))(t_2[__nm_ix(t_8)].clone()); __nm_push("strata.verification.lean.numbered_segment_ids", &mut t_7, __v); }
t_8 = (t_8).wrapping_add(1u64);
}
return t_7;
}

pub fn k_strata_verification_lean_numbered_segmen_dce74a26_l_3(mut cp_4: Tstrata_types_TenantId, mut a0: Big) -> Tstrata_types_SegmentId {
let mut t_5: Big;
t_5 = Big::S(0i64);
return k_strata_verification_lean_numbered_segmen_7b377766_u(a0, cp_4, t_5);
}

pub fn k_strata_verification_lean_operation_def_e2e659b2_u(mut a0: Arc<String>, mut a1: Arc<Vec<Tstrata_types_TenantOperationInput>>, mut a2: Tstrata_types_TenantOperationInvokers, mut a3: Tstd_Option_36a743c9, mut a4: Arc<Vec<Tstrata_types_TenantOperationCondition>>, mut a5: Arc<Vec<Tstrata_types_TenantOperationStep>>) -> Tstrata_types_SchemaChange {
let mut t_0: Tstrata_types_Result_865db7f6;
let mut r_4: Tstrata_types_TenantOperationId;
let mut t_5: Tstd_Option_f2a84d40;
let mut t_6: Tstrata_types_TenantOperationDef;
t_0 = k_strata_kernel_model_TenantOperationId_ne_9495c60e(a0.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_865db7f6::C0(__f0) => {
let mut v_1: Tstrata_types_TenantOperationId;
v_1 = __f0;
r_4 = v_1;
}
__nm_Tstrata_types_Result_865db7f6::C1(__f0) => {
let mut r_3: Tstrata_types_TenantOperationId;
__nm_fail("strata.verification.lean.operation_def", &*{"fixture identifiers are valid"});
r_4 = r_3;
}
_ => {
__nm_trap();
}
}
}
t_5 = __nm_cf519d1af75d0290e();
t_6 = Tstrata_types_TenantOperationDef { f_0: r_4, f_1: a0, f_2: a1, f_3: a2, f_4: a3, f_5: a4, f_6: a5, f_7: t_5 };
return Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C20(t_6)) };
}

pub fn k_strata_verification_lean_operation_input_9e9e9466_u(mut a0: Arc<String>, mut a1: Tstrata_types_FieldType, mut a2: u8) -> Tstrata_types_TenantOperationInput {
let mut t_0: Tstd_Option_ac72a09a;
t_0 = __nm_ce976b50b3a22bcf2();
return Tstrata_types_TenantOperationInput { f_0: a0, f_1: a1, f_2: a2, f_3: t_0 };
}

pub fn k_strata_verification_lean_outcome_lines_1b0bc1d1(mut a0: Arc<String>) -> Arc<String> {
let mut x_0: Big;
let mut t_1: Big;
let mut x_2: Arc<Vec<Big>>;
let mut t_3: Tstd_Tuple2_809a89e4;
let mut t_4: Tstd_Tuple2_809a89e4;
let mut t_6: u64;
let mut t_7: u64;
let mut x_22: Tstd_Tuple2_809a89e4;
let mut t_23: Big;
let mut t_24: Big;
let mut t_25: u64;
let mut t_26: Arc<String>;
let mut x_27: Arc<Vec<Arc<String>>>;
let mut x_28: Big;
let mut t_29: Big;
let mut t_30: Arc<Vec<Big>>;
let mut t_31: Arc<Vec<Arc<String>>>;
let mut t_32: Arc<Vec<Arc<String>>>;
let mut t_34: u64;
let mut t_35: u64;
let mut x_62: Arc<Vec<Arc<String>>>;
let mut t_63: Arc<Vec<Arc<String>>>;
let mut t_64: Arc<Vec<Arc<String>>>;
let mut t_66: u64;
let mut t_67: u64;
let mut t_77: Arc<String>;
let mut t_79: u64;
let mut t_80: u64;
let mut x_83: Arc<String>;
let mut t_84: u8;
let mut r_91: Arc<String>;
x_0 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_1 = Big::S(0i64);
x_2 = k_std_array_range_b5e8a0dd_u(t_1, x_0.clone());
t_3 = k_strata_verification_lean_outcome_lines_1b0bc1d1_kcf281f6e();
t_4 = t_3;
t_6 = 0u64;
t_7 = (x_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.verification.lean.outcome_lines");
let mut t_5: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: u8;
let mut r_21: Tstd_Tuple2_809a89e4;
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = x_2[__nm_ix(t_6)].clone();
t_9 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_5.clone(), Big::S(0i64))) | (__nm_ble(t_9, t_5.clone())))) != 0 {
__nm_fail("strata.verification.lean.outcome_lines", &*{"str.byteAt: index out of range"});
} else {
}
t_10 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_5.clone())) as u64));
t_11 = __nm_bofu(((t_10) as u128));
t_12 = Big::S(10i64);
t_13 = __nm_beq(t_11, t_12);
if (t_13) != 0 {
r_21 = k_strata_verification_lean_outcome_lines_1b0bc1d1_o0(t_5, t_4, a0.clone());
} else {
r_21 = Tstd_Tuple2_809a89e4 { f_0: t_4.f_0, f_1: t_4.f_1 };
}
t_4 = r_21;
t_6 = (t_6).wrapping_add(1u64);
}
x_22 = t_4;
t_23 = __nm_bsub(x_0, x_22.f_1.clone());
t_24 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(x_22.f_1.clone(), Big::S(0i64))) | (((__nm_blt(t_23.clone(), Big::S(0i64))) | (((__nm_blt(t_24.clone(), x_22.f_1.clone())) | (__nm_blt(__nm_bsub(t_24.clone(), x_22.f_1.clone()), t_23.clone())))))))) != 0 {
__nm_fail("strata.verification.lean.outcome_lines", &*{"str.slice: range out of bounds"});
} else {
}
t_25 = (((__nm_btos(x_22.f_1.clone())) as u64)).wrapping_add(((__nm_btos(t_23.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(x_22.f_1.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_25)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean.outcome_lines", &*{"str.slice: not on character boundaries"});
} else {
}
t_26 = __nm_sslice(&*{a0}, ((__nm_btos(x_22.f_1)) as u64), ((__nm_btos(t_23)) as u64));
x_27 = { let mut __t = x_22.f_0; let __v = t_26; __nm_push("strata.verification.lean.outcome_lines", &mut __t, __v); __t };
x_28 = __nm_bofu((((x_27.len() as u64)) as u128));
t_29 = Big::S(0i64);
t_30 = k_std_array_range_b5e8a0dd_u(t_29, x_28.clone());
t_31 = k_strata_verification_lean_outcome_lines_1b0bc1d1_k746b7977();
t_32 = t_31;
t_34 = 0u64;
t_35 = (t_30.len() as u64);
'l_L_36: loop {
__nm_tick("strata.verification.lean.outcome_lines");
let mut t_33: Big;
let mut t_37: Big;
let mut t_38: Big;
let mut t_39: u8;
let mut r_61: Arc<Vec<Arc<String>>>;
if ((((t_34) >= (t_35)) as u8)) != 0 {
break 'l_L_36;
} else {
}
t_33 = t_30[__nm_ix(t_34)].clone();
t_37 = Big::S(1i64);
t_38 = __nm_bsub(x_28.clone(), t_37);
t_39 = __nm_blt(t_33.clone(), t_38);
if (t_39) != 0 {
r_61 = k_strata_verification_lean_outcome_lines_1b0bc1d1_o1(x_27.clone(), t_33, t_32);
} else {
r_61 = k_strata_verification_lean_outcome_lines_1b0bc1d1_o2(x_27.clone(), t_33, t_32);
}
t_32 = r_61;
t_34 = (t_34).wrapping_add(1u64);
}
x_62 = t_32;
t_63 = k_strata_verification_lean_outcome_lines_1b0bc1d1_k746b7977();
t_64 = t_63;
t_66 = 0u64;
t_67 = (x_62.len() as u64);
'l_L_68: loop {
__nm_tick("strata.verification.lean.outcome_lines");
let mut t_65: Arc<String>;
let mut t_69: u8;
let mut t_70: u8;
let mut t_71: u8;
let mut t_72: u8;
let mut t_73: u8;
let mut t_74: u8;
let mut t_75: u8;
let mut r_76: Arc<Vec<Arc<String>>>;
if ((((t_66) >= (t_67)) as u8)) != 0 {
break 'l_L_68;
} else {
}
t_65 = x_62[__nm_ix(t_66)].clone();
t_69 = k_std_str_starts_with_27c40306_u(t_65.clone(), __nm_t1c24ecb73f8d80ed());
t_70 = k_std_str_starts_with_27c40306_u(t_65.clone(), __nm_t682d170b24b281e3());
t_71 = ((t_69) | (t_70));
t_72 = k_std_str_starts_with_27c40306_u(t_65.clone(), __nm_t13965333e82ae881());
t_73 = ((t_71) | (t_72));
t_74 = k_std_str_starts_with_27c40306_u(t_65.clone(), __nm_tc296532dc3cd032d());
t_75 = ((t_73) | (t_74));
if (t_75) != 0 {
r_76 = t_64;
} else {
r_76 = { let mut __t = t_64; let __v = t_65; __nm_push("strata.verification.lean.outcome_lines", &mut __t, __v); __t };
}
t_64 = r_76;
t_66 = (t_66).wrapping_add(1u64);
}
t_77 = __nm_t3776096e9733584b();
t_79 = 0u64;
t_80 = (t_64.len() as u64);
'l_L_81: loop {
__nm_tick("strata.verification.lean.outcome_lines");
let mut t_78: Arc<String>;
let mut t_82: Arc<String>;
if ((((t_79) >= (t_80)) as u8)) != 0 {
break 'l_L_81;
} else {
}
t_78 = t_64[__nm_ix(t_79)].clone();
t_82 = __nm_cat(__nm_t7e34b1e596838f39(), &*{t_78});
t_77 = __nm_cat(t_77, &*{t_82});
t_79 = (t_79).wrapping_add(1u64);
}
x_83 = t_77;
t_84 = __nm_seq(&*{x_83.clone()}, &*{""});
if (t_84) != 0 {
r_91 = __nm_t3776096e9733584b();
} else {
let mut t_85: Big;
let mut t_86: Big;
let mut t_87: Big;
let mut t_88: Big;
let mut t_89: Big;
let mut t_90: u64;
t_85 = Big::S(1i64);
t_86 = __nm_bofu(((__nm_sblen(&*{x_83.clone()})) as u128));
t_87 = Big::S(1i64);
t_88 = __nm_bsub(t_86, t_87);
t_89 = __nm_bofu(((__nm_sblen(&*{x_83.clone()})) as u128));
if (((__nm_blt(t_85.clone(), Big::S(0i64))) | (((__nm_blt(t_88.clone(), Big::S(0i64))) | (((__nm_blt(t_89.clone(), t_85.clone())) | (__nm_blt(__nm_bsub(t_89.clone(), t_85.clone()), t_88.clone())))))))) != 0 {
__nm_fail("strata.verification.lean.outcome_lines", &*{"str.slice: range out of bounds"});
} else {
}
t_90 = (((__nm_btos(t_85.clone())) as u64)).wrapping_add(((__nm_btos(t_88.clone())) as u64));
if ((((((__nm_sbound(&*{x_83.clone()}, ((__nm_btos(t_85.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_83.clone()}, t_90)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean.outcome_lines", &*{"str.slice: not on character boundaries"});
} else {
}
r_91 = __nm_sslice(&*{x_83}, ((__nm_btos(t_85)) as u64), ((__nm_btos(t_88)) as u64));
}
return __nm_cat(r_91, &*{"\u{a}"});
}

fn k_strata_verification_lean_outcome_lines_1b0bc1d1_k746b7977__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_verification_lean_outcome_lines_1b0bc1d1_k746b7977() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_outcome_lines_1b0bc1d1_k746b7977, k_strata_verification_lean_outcome_lines_1b0bc1d1_k746b7977__nm_init)) }

fn k_strata_verification_lean_outcome_lines_1b0bc1d1_kcf281f6e__nm_init() -> Tstd_Tuple2_809a89e4 {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Big;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = Big::S(0i64);
return Tstd_Tuple2_809a89e4 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_verification_lean_outcome_lines_1b0bc1d1_kcf281f6e() -> Tstd_Tuple2_809a89e4 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_outcome_lines_1b0bc1d1_kcf281f6e, k_strata_verification_lean_outcome_lines_1b0bc1d1_kcf281f6e__nm_init)) }

pub fn k_strata_verification_lean_outcome_lines_1b0bc1d1_o0(mut t_5: Big, mut t_4: Tstd_Tuple2_809a89e4, mut a0: Arc<String>) -> Tstd_Tuple2_809a89e4 {
let mut t_14: Big;
let mut t_15: Big;
let mut t_16: u64;
let mut t_17: Arc<String>;
let mut t_18: Arc<Vec<Arc<String>>>;
let mut t_19: Big;
let mut t_20: Big;
let mut r_21: Tstd_Tuple2_809a89e4;
t_14 = __nm_bsub(t_5.clone(), t_4.f_1.clone());
t_15 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_4.f_1.clone(), Big::S(0i64))) | (((__nm_blt(t_14.clone(), Big::S(0i64))) | (((__nm_blt(t_15.clone(), t_4.f_1.clone())) | (__nm_blt(__nm_bsub(t_15.clone(), t_4.f_1.clone()), t_14.clone())))))))) != 0 {
__nm_fail("strata.verification.lean.outcome_lines", &*{"str.slice: range out of bounds"});
} else {
}
t_16 = (((__nm_btos(t_4.f_1.clone())) as u64)).wrapping_add(((__nm_btos(t_14.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_4.f_1.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_16)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean.outcome_lines", &*{"str.slice: not on character boundaries"});
} else {
}
t_17 = __nm_sslice(&*{a0}, ((__nm_btos(t_4.f_1)) as u64), ((__nm_btos(t_14)) as u64));
t_18 = { let mut __t = t_4.f_0; let __v = t_17; __nm_push("strata.verification.lean.outcome_lines", &mut __t, __v); __t };
t_19 = Big::S(1i64);
t_20 = __nm_badd(t_5, t_19);
r_21 = Tstd_Tuple2_809a89e4 { f_0: t_18, f_1: t_20 };
return r_21;
}

pub fn k_strata_verification_lean_outcome_lines_1b0bc1d1_o1(mut x_27: Arc<Vec<Arc<String>>>, mut t_33: Big, mut t_32: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_40: Big;
let mut t_41: Arc<String>;
let mut t_42: u8;
let mut r_54: Arc<String>;
let mut r_61: Arc<Vec<Arc<String>>>;
t_40 = __nm_bofu((((x_27.len() as u64)) as u128));
if (((__nm_blt(t_33.clone(), Big::S(0i64))) | (__nm_ble(t_40, t_33.clone())))) != 0 {
__nm_fail("strata.verification.lean.outcome_lines", &*{"array: out of bounds"});
} else {
}
t_41 = x_27[__nm_ix(((__nm_btos(t_33.clone())) as u64))].clone();
t_42 = k_std_str_ends_with_8b272ed6_u(t_41, __nm_ta3f27f105bc81e10());
if (t_42) != 0 {
let mut t_43: Big;
let mut t_44: Arc<String>;
let mut t_45: Big;
let mut t_46: Big;
let mut t_47: Arc<String>;
let mut t_48: Big;
let mut t_49: Big;
let mut t_50: Big;
let mut t_51: Big;
let mut t_52: u64;
t_43 = __nm_bofu((((x_27.len() as u64)) as u128));
if (((__nm_blt(t_33.clone(), Big::S(0i64))) | (__nm_ble(t_43, t_33.clone())))) != 0 {
__nm_fail("strata.verification.lean.outcome_lines", &*{"array: out of bounds"});
} else {
}
t_44 = x_27[__nm_ix(((__nm_btos(t_33.clone())) as u64))].clone();
t_45 = Big::S(0i64);
t_46 = __nm_bofu((((x_27.len() as u64)) as u128));
if (((__nm_blt(t_33.clone(), Big::S(0i64))) | (__nm_ble(t_46, t_33.clone())))) != 0 {
__nm_fail("strata.verification.lean.outcome_lines", &*{"array: out of bounds"});
} else {
}
t_47 = {x_27}[__nm_ix(((__nm_btos(t_33)) as u64))].clone();
t_48 = __nm_bofu(((__nm_sblen(&*{t_47})) as u128));
t_49 = Big::S(1i64);
t_50 = __nm_bsub(t_48, t_49);
t_51 = __nm_bofu(((__nm_sblen(&*{t_44.clone()})) as u128));
if (((__nm_blt(t_45.clone(), Big::S(0i64))) | (((__nm_blt(t_50.clone(), Big::S(0i64))) | (((__nm_blt(t_51.clone(), t_45.clone())) | (__nm_blt(__nm_bsub(t_51.clone(), t_45.clone()), t_50.clone())))))))) != 0 {
__nm_fail("strata.verification.lean.outcome_lines", &*{"str.slice: range out of bounds"});
} else {
}
t_52 = (((__nm_btos(t_45.clone())) as u64)).wrapping_add(((__nm_btos(t_50.clone())) as u64));
if ((((((__nm_sbound(&*{t_44.clone()}, ((__nm_btos(t_45.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_44.clone()}, t_52)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean.outcome_lines", &*{"str.slice: not on character boundaries"});
} else {
}
r_54 = __nm_sslice(&*{t_44}, ((__nm_btos(t_45)) as u64), ((__nm_btos(t_50)) as u64));
} else {
let mut t_53: Big;
t_53 = __nm_bofu((((x_27.len() as u64)) as u128));
if (((__nm_blt(t_33.clone(), Big::S(0i64))) | (__nm_ble(t_53, t_33.clone())))) != 0 {
__nm_fail("strata.verification.lean.outcome_lines", &*{"array: out of bounds"});
} else {
}
r_54 = {x_27}[__nm_ix(((__nm_btos(t_33)) as u64))].clone();
}
r_61 = { let mut __t = t_32; let __v = r_54; __nm_push("strata.verification.lean.outcome_lines", &mut __t, __v); __t };
return r_61;
}

pub fn k_strata_verification_lean_outcome_lines_1b0bc1d1_o2(mut x_27: Arc<Vec<Arc<String>>>, mut t_33: Big, mut t_32: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_55: Big;
let mut t_56: Arc<String>;
let mut t_57: u8;
let mut r_60: Arc<Vec<Arc<String>>>;
let mut r_61: Arc<Vec<Arc<String>>>;
t_55 = __nm_bofu((((x_27.len() as u64)) as u128));
if (((__nm_blt(t_33.clone(), Big::S(0i64))) | (__nm_ble(t_55, t_33.clone())))) != 0 {
__nm_fail("strata.verification.lean.outcome_lines", &*{"array: out of bounds"});
} else {
}
t_56 = x_27[__nm_ix(((__nm_btos(t_33.clone())) as u64))].clone();
t_57 = __nm_seq(&*{t_56}, &*{""});
if (t_57) != 0 {
r_60 = t_32;
} else {
let mut t_58: Big;
let mut t_59: Arc<String>;
t_58 = __nm_bofu((((x_27.len() as u64)) as u128));
if (((__nm_blt(t_33.clone(), Big::S(0i64))) | (__nm_ble(t_58, t_33.clone())))) != 0 {
__nm_fail("strata.verification.lean.outcome_lines", &*{"array: out of bounds"});
} else {
}
t_59 = {x_27}[__nm_ix(((__nm_btos(t_33)) as u64))].clone();
r_60 = { let mut __t = t_32; let __v = t_59; __nm_push("strata.verification.lean.outcome_lines", &mut __t, __v); __t };
}
r_61 = r_60;
return r_61;
}

pub fn k_strata_verification_lean_part_4e1f474d(mut a0: u8) -> Tstrata_types_ObjectTypeId {
let mut t_0: Tstrata_types_Result_7a93bc8b;
let mut r_4: Tstrata_types_ObjectTypeId;
t_0 = k_strata_kernel_model_ObjectTypeId_new_a0bd6147(__nm_t87a21f0e3615b067());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_7a93bc8b::C0(__f0) => {
let mut v_1: Tstrata_types_ObjectTypeId;
v_1 = __f0;
r_4 = v_1;
}
__nm_Tstrata_types_Result_7a93bc8b::C1(__f0) => {
let mut r_3: Tstrata_types_ObjectTypeId;
__nm_fail("strata.verification.lean.part", &*{"fixture identifiers are valid"});
r_4 = r_3;
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_verification_lean_part_constraint_3cf9ee85(mut a0: u8) -> Arc<Vec<Tstrata_types_SchemaChange>> {
let mut t_0: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut t_1: Tstrata_types_ObjectTypeId;
let mut t_2: Tstrata_types_Result_5163a08d;
let mut r_6: Tstrata_types_ConstraintId;
let mut t_7: Tstrata_types_Expr;
let mut t_8: Tstrata_types_ConstraintDef;
let mut t_9: Tstrata_types_SchemaChange;
t_0 = k_strata_verification_lean_part_constraint_3cf9ee85_k11ff4a31();
t_1 = k_strata_verification_lean_part_4e1f474d(0u8);
t_2 = k_strata_kernel_model_ConstraintId_new_f3b1e0fa(__nm_t299993cdaea2e697());
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5163a08d::C0(__f0) => {
let mut v_3: Tstrata_types_ConstraintId;
v_3 = __f0;
r_6 = v_3;
}
__nm_Tstrata_types_Result_5163a08d::C1(__f0) => {
let mut r_5: Tstrata_types_ConstraintId;
__nm_fail("strata.verification.lean.part_constraints", &*{"fixture identifiers are valid"});
r_6 = r_5;
}
_ => {
__nm_trap();
}
}
}
t_7 = k_strata_verification_lean_part_constraint_3cf9ee85_kf8bac39b();
t_8 = Tstrata_types_ConstraintDef { f_0: r_6, f_1: t_7, f_2: __nm_tcdd49f2a67f16501() };
t_9 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C4(t_1, t_8)) };
return { let mut __t = t_0; let __v = t_9; __nm_push("strata.verification.lean.part_constraints", &mut __t, __v); __t };
}

fn k_strata_verification_lean_part_constraint_3cf9ee85_k11ff4a31__nm_init() -> Arc<Vec<Tstrata_types_SchemaChange>> {
return Arc::new(Vec::<Tstrata_types_SchemaChange>::new());
}

pub fn k_strata_verification_lean_part_constraint_3cf9ee85_k11ff4a31() -> Arc<Vec<Tstrata_types_SchemaChange>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_part_constraint_3cf9ee85_k11ff4a31, k_strata_verification_lean_part_constraint_3cf9ee85_k11ff4a31__nm_init)) }

fn k_strata_verification_lean_part_constraint_3cf9ee85_kf8bac39b__nm_init() -> Tstrata_types_Expr {
let mut t_0: Arc<Vec<Tstrata_types_Expr>>;
let mut t_1: Tstrata_types_Scope;
let mut t_2: Tstrata_types_Expr;
let mut t_3: Tstrata_types_Expr;
let mut t_4: Tstrata_types_Expr;
let mut t_5: Arc<Vec<Tstrata_types_Expr>>;
let mut t_6: Tstrata_types_Scope;
let mut t_7: Tstrata_types_Expr;
let mut t_8: Tstrata_types_Expr;
let mut t_9: Tstrata_types_Expr;
let mut t_10: Arc<Vec<Tstrata_types_Expr>>;
let mut t_11: Tstrata_types_Scope;
let mut t_12: Tstrata_types_Expr;
let mut t_13: Tstrata_types_Expr;
let mut t_14: Tstrata_types_Expr;
let mut t_15: Arc<Vec<Tstrata_types_Expr>>;
let mut t_16: Tstrata_types_CmpOp;
let mut t_17: Tstrata_types_Scope;
let mut t_18: Tstrata_types_Expr;
let mut t_19: Tstrata_types_Value;
let mut t_20: Tstrata_types_Expr;
let mut t_21: Tstrata_types_Expr;
let mut t_22: Arc<Vec<Tstrata_types_Expr>>;
t_0 = Arc::new(Vec::<Tstrata_types_Expr>::new());
t_1 = __nm_c3009ab5c1d86c946();
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_1, __nm_tbe188b75699b66be())) };
t_3 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C12(t_2)) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C7(t_3)) };
t_5 = { let mut __t = t_0; let __v = t_4; __nm_push("strata.verification.lean.part_constraints", &mut __t, __v); __t };
t_6 = __nm_c3009ab5c1d86c946();
t_7 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_6, __nm_tcb6424f4d3eec902())) };
t_8 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C12(t_7)) };
t_9 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C7(t_8)) };
t_10 = { let mut __t = t_5; let __v = t_9; __nm_push("strata.verification.lean.part_constraints", &mut __t, __v); __t };
t_11 = __nm_c3009ab5c1d86c946();
t_12 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_11, __nm_t95d6d56e355de648())) };
t_13 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C12(t_12)) };
t_14 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C7(t_13)) };
t_15 = { let mut __t = t_10; let __v = t_14; __nm_push("strata.verification.lean.part_constraints", &mut __t, __v); __t };
t_16 = __nm_c39be7b67c33bbd00();
t_17 = __nm_c3009ab5c1d86c946();
t_18 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_17, __nm_ta63494ca5844766b())) };
t_19 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(1u8)) };
t_20 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_19)) };
t_21 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_16, t_18, t_20)) };
t_22 = { let mut __t = t_15; let __v = t_21; __nm_push("strata.verification.lean.part_constraints", &mut __t, __v); __t };
return Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C9(t_22)) };
}

pub fn k_strata_verification_lean_part_constraint_3cf9ee85_kf8bac39b() -> Tstrata_types_Expr { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_part_constraint_3cf9ee85_kf8bac39b, k_strata_verification_lean_part_constraint_3cf9ee85_kf8bac39b__nm_init)) }

pub fn k_strata_verification_lean_part_default_9b53acc9(mut a0: u64) -> Tstd_Option_28e54c83 {
let mut t_0: u8;
let mut r_1: Tstd_Option_28e54c83;
t_0 = (((a0) == (5u64)) as u8);
if (t_0) != 0 {
r_1 = k_strata_verification_lean_part_default_9b53acc9_k5d40b6bb();
} else {
r_1 = __nm_c1cb97e7aea4839a7();
}
return r_1;
}

fn k_strata_verification_lean_part_default_9b53acc9_k5d40b6bb__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_CmpOp;
let mut t_1: Tstrata_types_Expr;
let mut t_2: Tstrata_types_Value;
let mut t_3: Tstrata_types_Expr;
let mut t_4: Tstrata_types_Expr;
t_0 = __nm_c39be7b67c33bbd00();
t_1 = __nm_c8980303cc5222626();
t_2 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(__nm_tc1987f6d18812c79())) };
t_3 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_2)) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_0, t_1, t_3)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_4)) };
}

pub fn k_strata_verification_lean_part_default_9b53acc9_k5d40b6bb() -> Tstd_Option_28e54c83 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_part_default_9b53acc9_k5d40b6bb, k_strata_verification_lean_part_default_9b53acc9_k5d40b6bb__nm_init)) }

pub fn k_strata_verification_lean_part_field_def_ac945529(mut a0: u64) -> Tstrata_types_FieldDef {
let mut t_0: Tstrata_types_FieldId;
let mut t_1: Big;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Tstrata_types_FieldType;
let mut t_5: Tstd_Option_28e54c83;
let mut t_6: Tstd_Option_28e54c83;
let mut t_7: Tstd_Option_d492c3dc;
let mut t_8: Tstd_Option_256324a5;
let mut t_9: Tstd_Option_28e54c83;
t_0 = k_strata_verification_lean_field_id_86ce08b0(a0);
t_1 = __nm_bofu(((a0) as u128));
t_2 = __nm_bdec(t_1);
t_3 = __nm_cat(__nm_tce0661039c591c44(), &*{t_2});
t_4 = k_strata_verification_lean_part_field_type_06a6804f(a0);
t_5 = k_strata_verification_lean_part_default_9b53acc9(a0);
t_6 = k_strata_verification_lean_part_read_cb5ed218(a0);
t_7 = __nm_cc5c4fd67eee07975();
t_8 = __nm_c0c70941ebc9111a9();
t_9 = __nm_c1cb97e7aea4839a7();
return Tstrata_types_FieldDef { f_0: t_0, f_1: t_3, f_2: t_4, f_3: 0u8, f_4: 0u8, f_5: t_5, f_6: t_6, f_7: t_7, f_8: t_8, f_9: t_9 };
}

pub fn k_strata_verification_lean_part_field_type_06a6804f(mut a0: u64) -> Tstrata_types_FieldType {
let mut t_0: u8;
let mut r_14: Tstrata_types_FieldType;
t_0 = (((a0) == (1u64)) as u8);
if (t_0) != 0 {
let mut t_1: Tstrata_types_ObjectTypeId;
let mut t_2: Tstrata_types_OnDelete;
t_1 = k_strata_verification_lean_item_b13d8266(0u8);
t_2 = __nm_c01f06a80c7df4636();
r_14 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C4(t_1, t_2)) };
} else {
let mut t_3: u8;
let mut r_13: Tstrata_types_FieldType;
t_3 = (((a0) == (2u64)) as u8);
if (t_3) != 0 {
let mut t_4: Tstrata_types_ObjectTypeId;
let mut t_5: Tstrata_types_OnDelete;
t_4 = k_strata_verification_lean_item_b13d8266(0u8);
t_5 = __nm_c9d6c6506b0844b39();
r_13 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C4(t_4, t_5)) };
} else {
let mut t_6: u8;
let mut r_12: Tstrata_types_FieldType;
t_6 = (((a0) == (3u64)) as u8);
if (t_6) != 0 {
let mut t_7: Tstrata_types_ObjectTypeId;
let mut t_8: Tstrata_types_OnDelete;
let mut t_9: Tstrata_types_FieldType;
t_7 = k_strata_verification_lean_item_b13d8266(0u8);
t_8 = __nm_c9d6c6506b0844b39();
t_9 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C4(t_7, t_8)) };
r_12 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C5(t_9)) };
} else {
let mut t_10: u8;
let mut r_11: Tstrata_types_FieldType;
t_10 = (((a0) == (5u64)) as u8);
if (t_10) != 0 {
r_11 = __nm_c538cb636b2cb926f();
} else {
r_11 = __nm_c17caf4bfbb899dae();
}
r_12 = r_11;
}
r_13 = r_12;
}
r_14 = r_13;
}
return r_14;
}

pub fn k_strata_verification_lean_part_read_cb5ed218(mut a0: u64) -> Tstd_Option_28e54c83 {
let mut t_0: u8;
let mut r_1: Tstd_Option_28e54c83;
t_0 = (((a0) == (4u64)) as u8);
if (t_0) != 0 {
r_1 = k_strata_verification_lean_part_read_cb5ed218_kfa70124a();
} else {
r_1 = __nm_c1cb97e7aea4839a7();
}
return r_1;
}

fn k_strata_verification_lean_part_read_cb5ed218_kfa70124a__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_CmpOp;
let mut t_1: Tstrata_types_Expr;
let mut t_2: Tstrata_types_Value;
let mut t_3: Tstrata_types_Expr;
let mut t_4: Tstrata_types_Expr;
t_0 = __nm_c39be7b67c33bbd00();
t_1 = __nm_c8980303cc5222626();
t_2 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(__nm_tc1987f6d18812c79())) };
t_3 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_2)) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_0, t_1, t_3)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_4)) };
}

pub fn k_strata_verification_lean_part_read_cb5ed218_kfa70124a() -> Tstd_Option_28e54c83 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_part_read_cb5ed218_kfa70124a, k_strata_verification_lean_part_read_cb5ed218_kfa70124a__nm_init)) }

pub fn k_strata_verification_lean_principal_76a2b6da(mut a0: u64) -> Tstrata_types_Principal {
let mut t_0: Tstrata_types_PrincipalId;
t_0 = k_strata_verification_lean_principal_id_757ee9eb(a0);
return Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(t_0)) };
}

pub fn k_strata_verification_lean_principal_id_757ee9eb(mut a0: u64) -> Tstrata_types_PrincipalId {
let mut t_0: u64;
let mut t_1: u8;
let mut t_2: u8;
let mut r_19: Tstrata_types_PrincipalId;
t_0 = k_strata_verification_lean_RESERVED_FROM_4eef60dc(0u8);
t_1 = (((a0) < (t_0)) as u8);
t_2 = ((t_1) ^ (1u8));
if (t_2) != 0 {
let mut t_3: Big;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Tstrata_types_Result_a974e693;
let mut r_10: Tstrata_types_PrincipalId;
t_3 = __nm_bofu(((a0) as u128));
t_4 = __nm_bdec(t_3);
t_5 = __nm_cat(__nm_tbc83e418e3a2355c(), &*{t_4});
t_6 = k_strata_kernel_model_PrincipalId_new_005520f9(t_5);
{ let __nm_s = t_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a974e693::C0(__f0) => {
let mut v_7: Tstrata_types_PrincipalId;
v_7 = __f0;
r_10 = v_7;
}
__nm_Tstrata_types_Result_a974e693::C1(__f0) => {
let mut r_9: Tstrata_types_PrincipalId;
__nm_fail("strata.verification.lean.principal_id", &*{"fixture identifiers are valid"});
r_10 = r_9;
}
_ => {
__nm_trap();
}
}
}
r_19 = r_10;
} else {
let mut t_11: Big;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Tstrata_types_Result_a974e693;
let mut r_18: Tstrata_types_PrincipalId;
t_11 = __nm_bofu(((a0) as u128));
t_12 = __nm_bdec(t_11);
t_13 = __nm_cat(__nm_t4989da3d3249b909(), &*{t_12});
t_14 = k_strata_kernel_model_PrincipalId_new_005520f9(t_13);
{ let __nm_s = t_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a974e693::C0(__f0) => {
let mut v_15: Tstrata_types_PrincipalId;
v_15 = __f0;
r_18 = v_15;
}
__nm_Tstrata_types_Result_a974e693::C1(__f0) => {
let mut r_17: Tstrata_types_PrincipalId;
__nm_fail("strata.verification.lean.principal_id", &*{"fixture identifiers are valid"});
r_18 = r_17;
}
_ => {
__nm_trap();
}
}
}
r_19 = r_18;
}
return r_19;
}

pub fn k_strata_verification_lean_profile_a6b643de(mut a0: u8) -> Tstrata_types_ObjectTypeId {
let mut t_0: Tstrata_types_Result_7a93bc8b;
let mut r_4: Tstrata_types_ObjectTypeId;
t_0 = k_strata_kernel_model_ObjectTypeId_new_a0bd6147(__nm_t4ea4c19663680420());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_7a93bc8b::C0(__f0) => {
let mut v_1: Tstrata_types_ObjectTypeId;
v_1 = __f0;
r_4 = v_1;
}
__nm_Tstrata_types_Result_7a93bc8b::C1(__f0) => {
let mut r_3: Tstrata_types_ObjectTypeId;
__nm_fail("strata.verification.lean.profile", &*{"fixture identifiers are valid"});
r_4 = r_3;
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_verification_lean_profile_field_d_1a9184fb(mut a0: u64) -> Tstrata_types_FieldDef {
let mut t_0: Tstrata_types_FieldId;
let mut t_1: Big;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: u8;
let mut r_5: Tstrata_types_FieldType;
let mut t_6: u8;
let mut t_7: u8;
let mut t_8: Tstd_Option_28e54c83;
let mut t_9: Tstd_Option_28e54c83;
let mut t_10: Tstd_Option_d492c3dc;
let mut t_11: Tstd_Option_256324a5;
let mut t_12: Tstd_Option_28e54c83;
t_0 = k_strata_verification_lean_field_id_86ce08b0(a0);
t_1 = __nm_bofu(((a0) as u128));
t_2 = __nm_bdec(t_1);
t_3 = __nm_cat(__nm_tce0661039c591c44(), &*{t_2});
t_4 = (((a0) == (1u64)) as u8);
if (t_4) != 0 {
r_5 = __nm_c96f629b3518b08f7();
} else {
r_5 = __nm_c17caf4bfbb899dae();
}
t_6 = (((a0) == (1u64)) as u8);
t_7 = (((a0) == (1u64)) as u8);
t_8 = __nm_c1cb97e7aea4839a7();
t_9 = __nm_c1cb97e7aea4839a7();
t_10 = __nm_cc5c4fd67eee07975();
t_11 = __nm_c0c70941ebc9111a9();
t_12 = __nm_c1cb97e7aea4839a7();
return Tstrata_types_FieldDef { f_0: t_0, f_1: t_3, f_2: r_5, f_3: t_6, f_4: t_7, f_5: t_8, f_6: t_9, f_7: t_10, f_8: t_11, f_9: t_12 };
}

pub fn k_strata_verification_lean_record_fixture_05bda5bb(mut a0: u8) -> Arc<Vec<Tstd_Tuple2_8ea368e9>> {
let mut t_0: Tstd_Tuple2_6c8374cd;
t_0 = k_strata_verification_lean_fixture_world_f5480239(0u8);
return t_0.f_1;
}

pub fn k_strata_verification_lean_role_id_4f85ac18(mut a0: u64) -> Tstrata_types_RoleId {
let mut t_0: u8;
let mut r_9: Arc<String>;
let mut t_10: Tstrata_types_Result_6609bc17;
let mut r_14: Tstrata_types_RoleId;
t_0 = (((a0) == (0u64)) as u8);
if (t_0) != 0 {
r_9 = __nm_t1040e350f8141b2e();
} else {
let mut t_1: u8;
let mut r_8: Arc<String>;
t_1 = (((a0) == (1u64)) as u8);
if (t_1) != 0 {
r_8 = __nm_t81aab85281e0c45f();
} else {
let mut t_2: u8;
let mut r_7: Arc<String>;
t_2 = (((a0) == (2u64)) as u8);
if (t_2) != 0 {
r_7 = __nm_t917ab95b78409eea();
} else {
let mut t_3: u8;
let mut r_6: Arc<String>;
t_3 = (((a0) == (3u64)) as u8);
if (t_3) != 0 {
r_6 = __nm_t7861ebcff2407aaa();
} else {
let mut t_4: Big;
let mut t_5: Arc<String>;
t_4 = __nm_bofu(((a0) as u128));
t_5 = __nm_bdec(t_4);
r_6 = __nm_cat(__nm_t2553fbc59d76041a(), &*{t_5});
}
r_7 = r_6;
}
r_8 = r_7;
}
r_9 = r_8;
}
t_10 = k_strata_kernel_model_RoleId_new_e9c8ab63(r_9);
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6609bc17::C0(__f0) => {
let mut v_11: Tstrata_types_RoleId;
v_11 = __f0;
r_14 = v_11;
}
__nm_Tstrata_types_Result_6609bc17::C1(__f0) => {
let mut r_13: Tstrata_types_RoleId;
__nm_fail("strata.verification.lean.role_id", &*{"fixture identifiers are valid"});
r_14 = r_13;
}
_ => {
__nm_trap();
}
}
}
return r_14;
}

pub fn k_strata_verification_lean_scenarios_64e98561(mut a0: u64) -> Arc<dyn Fn(Big) -> Arc<String>> {
return { let __c0 = a0; (Arc::new(move |_a0: Big| -> Arc<String> { k_strata_verification_lean_scenarios_64e98561_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Big) -> Arc<String>>) };
}

pub fn k_strata_verification_lean_scenarios_64e98561_l_0(mut cp_1: u64, mut a0: Big) -> Arc<String> {
let mut t_2: Tstrata_verification_lean_ScenarioStream;
let mut t_3: Tstd_Tuple2_66602d5b;
t_2 = k_strata_verification_lean_ScenarioStream__1c8a4591(cp_1);
t_3 = k_strata_verification_lean_ScenarioStream__33050b82_u(t_2, a0);
return t_3.f_0;
}

pub fn k_strata_verification_lean_scenarios_64e98561_u(mut a0: u64, mut a1: Big) -> Arc<String> {
let mut t_0: Tstrata_verification_lean_ScenarioStream;
let mut t_1: Tstd_Tuple2_66602d5b;
t_0 = k_strata_verification_lean_ScenarioStream__1c8a4591(a0);
t_1 = k_strata_verification_lean_ScenarioStream__33050b82_u(t_0, a1);
return t_1.f_0;
}

pub fn k_strata_verification_lean_segment_id_df22c6ec_u(mut a0: Tstrata_types_TenantId, mut a1: u64) -> Tstd_Option_34f1e213 {
let mut x_0: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_1: Big;
let mut t_2: Big;
let mut x_3: Big;
let mut t_4: Big;
let mut t_5: u8;
let mut r_11: Tstd_Option_34f1e213;
x_0 = k_strata_verification_lean_segment_ids_b0273b24(a0);
t_1 = __nm_bofu(((a1) as u128));
t_2 = Big::S(1i64);
x_3 = __nm_bsub(t_1, t_2);
t_4 = Big::S(0i64);
t_5 = __nm_blt(x_3.clone(), t_4);
if (t_5) != 0 {
r_11 = __nm_cde6acbc2004504bd();
} else {
let mut t_6: Big;
let mut t_7: u8;
let mut r_10: Tstd_Option_34f1e213;
t_6 = __nm_bofu((((x_0.len() as u64)) as u128));
t_7 = __nm_ble(t_6, x_3.clone());
if (t_7) != 0 {
r_10 = __nm_cde6acbc2004504bd();
} else {
let mut t_8: Big;
let mut t_9: Tstrata_types_SegmentId;
t_8 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_3.clone(), Big::S(0i64))) | (__nm_ble(t_8, x_3.clone())))) != 0 {
__nm_fail("strata.verification.lean.segment_id", &*{"array: out of bounds"});
} else {
}
t_9 = {x_0}[__nm_ix(((__nm_btos(x_3)) as u64))].clone();
r_10 = Tstd_Option_34f1e213 { v: Arc::new(__nm_Tstd_Option_34f1e213::C1(t_9)) };
}
r_11 = r_10;
}
return r_11;
}

pub fn k_strata_verification_lean_segment_ids_b0273b24(mut a0: Tstrata_types_TenantId) -> Arc<Vec<Tstrata_types_SegmentId>> {
let mut t_0: u8;
let mut r_8: Arc<Vec<Tstrata_types_SegmentId>>;
t_0 = __nm_seq(&*{a0.f_0.clone()}, &*{"t1"});
if (t_0) != 0 {
let mut t_1: Tstrata_types_TenantId;
t_1 = k_strata_verification_lean_segment_ids_b0273b24_k890d62fa();
r_8 = k_strata_verification_lean_numbered_segmen_dce74a26(t_1);
} else {
let mut t_2: u8;
let mut r_7: Arc<Vec<Tstrata_types_SegmentId>>;
t_2 = __nm_seq(&*{a0.f_0.clone()}, &*{"t2"});
if (t_2) != 0 {
let mut t_3: Tstrata_types_TenantId;
t_3 = k_strata_verification_lean_segment_ids_b0273b24_ke0c343a0();
r_7 = k_strata_verification_lean_numbered_segmen_dce74a26(t_3);
} else {
let mut t_4: u8;
let mut r_6: Arc<Vec<Tstrata_types_SegmentId>>;
t_4 = __nm_seq(&*{a0.f_0}, &*{"t3"});
if (t_4) != 0 {
let mut t_5: Tstrata_types_TenantId;
t_5 = k_strata_verification_lean_segment_ids_b0273b24_kf766416d();
r_6 = k_strata_verification_lean_numbered_segmen_dce74a26(t_5);
} else {
r_6 = k_strata_verification_lean_segment_ids_b0273b24_kb7549d6d();
}
r_7 = r_6;
}
r_8 = r_7;
}
return r_8;
}

fn k_strata_verification_lean_segment_ids_b0273b24_k890d62fa__nm_init() -> Tstrata_types_TenantId {
return Tstrata_types_TenantId { f_0: __nm_t82c8d69397509a6d() };
}

pub fn k_strata_verification_lean_segment_ids_b0273b24_k890d62fa() -> Tstrata_types_TenantId { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_segment_ids_b0273b24_k890d62fa, k_strata_verification_lean_segment_ids_b0273b24_k890d62fa__nm_init)) }

fn k_strata_verification_lean_segment_ids_b0273b24_kb7549d6d__nm_init() -> Arc<Vec<Tstrata_types_SegmentId>> {
return Arc::new(Vec::<Tstrata_types_SegmentId>::new());
}

pub fn k_strata_verification_lean_segment_ids_b0273b24_kb7549d6d() -> Arc<Vec<Tstrata_types_SegmentId>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_segment_ids_b0273b24_kb7549d6d, k_strata_verification_lean_segment_ids_b0273b24_kb7549d6d__nm_init)) }

fn k_strata_verification_lean_segment_ids_b0273b24_ke0c343a0__nm_init() -> Tstrata_types_TenantId {
return Tstrata_types_TenantId { f_0: __nm_t93e776597f9b7f50() };
}

pub fn k_strata_verification_lean_segment_ids_b0273b24_ke0c343a0() -> Tstrata_types_TenantId { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_segment_ids_b0273b24_ke0c343a0, k_strata_verification_lean_segment_ids_b0273b24_ke0c343a0__nm_init)) }

fn k_strata_verification_lean_segment_ids_b0273b24_kf766416d__nm_init() -> Tstrata_types_TenantId {
return Tstrata_types_TenantId { f_0: __nm_t92d9b4710aad37a0() };
}

pub fn k_strata_verification_lean_segment_ids_b0273b24_kf766416d() -> Tstrata_types_TenantId { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_segment_ids_b0273b24_kf766416d, k_strata_verification_lean_segment_ids_b0273b24_kf766416d__nm_init)) }

pub fn k_strata_verification_lean_segment_slot_13cefc47(mut a0: Tstrata_types_SegmentId) -> u64 {
let mut t_0: Arc<String>;
let mut t_1: Big;
let mut t_2: Big;
let mut t_3: Big;
let mut t_4: u64;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: Big;
let mut t_10: u64;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Big;
let mut t_15: Big;
let mut t_16: Big;
let mut t_17: u64;
let mut t_18: Arc<String>;
let mut x_19: Arc<String>;
let mut t_20: Arc<Vec<u8>>;
let mut t_21: Big;
let mut t_22: Big;
let mut t_24: u64;
let mut t_25: u64;
let mut x_39: Big;
let mut t_40: Big;
let mut t_41: Big;
let mut t_42: Big;
let mut t_43: Big;
t_0 = a0.f_0.f_0.clone();
t_1 = Big::S(0i64);
t_2 = Big::S(8i64);
t_3 = __nm_bofu(((__nm_sblen(&*{t_0.clone()})) as u128));
if (((__nm_blt(t_1.clone(), Big::S(0i64))) | (((__nm_blt(t_2.clone(), Big::S(0i64))) | (((__nm_blt(t_3.clone(), t_1.clone())) | (__nm_blt(__nm_bsub(t_3.clone(), t_1.clone()), t_2.clone())))))))) != 0 {
__nm_fail("strata.verification.lean.segment_slot", &*{"str.slice: range out of bounds"});
} else {
}
t_4 = (((__nm_btos(t_1.clone())) as u64)).wrapping_add(((__nm_btos(t_2.clone())) as u64));
if ((((((__nm_sbound(&*{t_0.clone()}, ((__nm_btos(t_1.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_0.clone()}, t_4)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean.segment_slot", &*{"str.slice: not on character boundaries"});
} else {
}
t_5 = __nm_sslice(&*{t_0}, ((__nm_btos(t_1)) as u64), ((__nm_btos(t_2)) as u64));
t_6 = a0.f_0.f_0.clone();
t_7 = Big::S(9i64);
t_8 = Big::S(4i64);
t_9 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_7.clone(), Big::S(0i64))) | (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), t_7.clone())) | (__nm_blt(__nm_bsub(t_9.clone(), t_7.clone()), t_8.clone())))))))) != 0 {
__nm_fail("strata.verification.lean.segment_slot", &*{"str.slice: range out of bounds"});
} else {
}
t_10 = (((__nm_btos(t_7.clone())) as u64)).wrapping_add(((__nm_btos(t_8.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_7.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_10)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean.segment_slot", &*{"str.slice: not on character boundaries"});
} else {
}
t_11 = __nm_sslice(&*{t_6}, ((__nm_btos(t_7)) as u64), ((__nm_btos(t_8)) as u64));
t_12 = __nm_cat(t_5, &*{t_11});
t_13 = a0.f_0.f_0;
t_14 = Big::S(14i64);
t_15 = Big::S(4i64);
t_16 = __nm_bofu(((__nm_sblen(&*{t_13.clone()})) as u128));
if (((__nm_blt(t_14.clone(), Big::S(0i64))) | (((__nm_blt(t_15.clone(), Big::S(0i64))) | (((__nm_blt(t_16.clone(), t_14.clone())) | (__nm_blt(__nm_bsub(t_16.clone(), t_14.clone()), t_15.clone())))))))) != 0 {
__nm_fail("strata.verification.lean.segment_slot", &*{"str.slice: range out of bounds"});
} else {
}
t_17 = (((__nm_btos(t_14.clone())) as u64)).wrapping_add(((__nm_btos(t_15.clone())) as u64));
if ((((((__nm_sbound(&*{t_13.clone()}, ((__nm_btos(t_14.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_13.clone()}, t_17)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean.segment_slot", &*{"str.slice: not on character boundaries"});
} else {
}
t_18 = __nm_sslice(&*{t_13}, ((__nm_btos(t_14)) as u64), ((__nm_btos(t_15)) as u64));
x_19 = __nm_cat(t_12, &*{t_18});
t_20 = k_std_str_bytes_33c0a508(x_19);
t_21 = Big::S(0i64);
t_22 = t_21;
t_24 = 0u64;
t_25 = (t_20.len() as u64);
'l_L_26: loop {
__nm_tick("strata.verification.lean.segment_slot");
let mut t_23: u8;
let mut x_27: Big;
let mut t_28: Big;
let mut t_29: Big;
let mut t_30: Big;
let mut t_31: u8;
let mut r_38: Big;
if ((((t_24) >= (t_25)) as u8)) != 0 {
break 'l_L_26;
} else {
}
t_23 = t_20[__nm_ix(t_24)].clone();
x_27 = __nm_bofu(((t_23) as u128));
t_28 = Big::S(16i64);
t_29 = __nm_bmul(t_22, t_28);
t_30 = Big::S(57i64);
t_31 = __nm_ble(x_27.clone(), t_30);
if (t_31) != 0 {
let mut t_32: Big;
t_32 = Big::S(48i64);
r_38 = __nm_bsub(x_27, t_32);
} else {
let mut t_33: Big;
let mut t_34: u8;
let mut r_37: Big;
t_33 = Big::S(70i64);
t_34 = __nm_ble(x_27.clone(), t_33);
if (t_34) != 0 {
let mut t_35: Big;
t_35 = Big::S(55i64);
r_37 = __nm_bsub(x_27, t_35);
} else {
let mut t_36: Big;
t_36 = Big::S(87i64);
r_37 = __nm_bsub(x_27, t_36);
}
r_38 = r_37;
}
t_22 = __nm_badd(t_29, r_38);
t_24 = (t_24).wrapping_add(1u64);
}
x_39 = t_22;
t_40 = Big::S(100i64);
t_41 = __nm_bmul(x_39, t_40);
t_42 = k_strata_verification_lean_segment_slot_13cefc47_k8ba32fa9();
if (__nm_beq(t_42.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.verification.lean.segment_slot", &*{"division by zero"});
} else {
}
t_43 = __nm_bediv(t_41, t_42);
if (((__nm_blt(t_43.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_43.clone())))) != 0 {
__nm_fail("strata.verification.lean.segment_slot", &*{"u64 out of range"});
} else {
}
return ((__nm_btos(t_43)) as u64);
}

fn k_strata_verification_lean_segment_slot_13cefc47_k8ba32fa9__nm_init() -> Big {
return __nm_blit("18446744073709551616");
}

pub fn k_strata_verification_lean_segment_slot_13cefc47_k8ba32fa9() -> Big { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_segment_slot_13cefc47_k8ba32fa9, k_strata_verification_lean_segment_slot_13cefc47_k8ba32fa9__nm_init)) }

pub fn k_strata_verification_lean_set_fixture_led_d538cb8d_u(mut a0: Tstrata_kernel_world_World, mut a1: Tstrata_types_TenantId) -> Tstrata_kernel_world_World {
let mut t_0: Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering>>;
let mut x_1: Tstd_Option_6085bea9;
let mut r_10: Tstrata_kernel_world_World;
t_0 = { (Arc::new(move |_a0: Tstrata_types_TenantId| -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering> { k_strata_types_TenantId_cmp_d2fee46c(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering>>) };
x_1 = k_std_map_get_ed2bccf9_u(t_0, a0.f_0.clone(), a1.clone());
{ let __nm_s = x_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6085bea9::C0 => {
let mut r_2: Tstrata_kernel_world_World;
__nm_fail("strata.verification.lean.set_fixture_ledger", &*{"the fixture tenant exists"});
r_10 = r_2;
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_3: Tstrata_types_TenantState;
let mut t_4: Tstrata_types_LedgerDeclarations;
let mut t_5: Tstd_Option_65b8b3a0;
let mut x_6: Tstrata_types_TenantSchema;
let mut x_7: Tstrata_types_TenantState;
let mut t_8: Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering>>;
let mut t_9: Tstd_Map_5d3037b4;
v_3 = __f0;
t_4 = k_strata_verification_lean_fixture_ledger__ad27ffa4(0u8);
t_5 = Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C1(t_4)) };
x_6 = Tstrata_types_TenantSchema { f_15: t_5, ..v_3.f_5 };
x_7 = Tstrata_types_TenantState { f_0: v_3.f_0, f_1: v_3.f_1, f_2: v_3.f_2, f_3: v_3.f_3, f_4: v_3.f_4, f_5: x_6, f_6: v_3.f_6, f_7: v_3.f_7, f_8: v_3.f_8, f_9: v_3.f_9, f_10: v_3.f_10 };
t_8 = { (Arc::new(move |_a0: Tstrata_types_TenantId| -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering> { k_strata_types_TenantId_cmp_d2fee46c(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering>>) };
t_9 = k_std_map_insert_e7fd6dff_u(t_8, a0.f_0, a1, x_7);
r_10 = Tstrata_kernel_world_World { f_0: t_9 };
}
_ => {
__nm_trap();
}
}
}
return r_10;
}

pub fn k_strata_verification_lean_ticket_7ef6042d(mut a0: u8) -> Tstrata_types_ObjectTypeId {
return k_strata_verification_lean_ticket_7ef6042d_k7cc8b8f5();
}

fn k_strata_verification_lean_ticket_7ef6042d_k7cc8b8f5__nm_init() -> Tstrata_types_ObjectTypeId {
return Tstrata_types_ObjectTypeId { f_0: __nm_tb9e8cc2f53a7ab86() };
}

pub fn k_strata_verification_lean_ticket_7ef6042d_k7cc8b8f5() -> Tstrata_types_ObjectTypeId { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_ticket_7ef6042d_k7cc8b8f5, k_strata_verification_lean_ticket_7ef6042d_k7cc8b8f5__nm_init)) }

pub fn k_strata_verification_lean_ticket_default_891b2a8f(mut a0: u64) -> Tstd_Option_28e54c83 {
let mut t_0: u8;
let mut r_1: Tstd_Option_28e54c83;
t_0 = (((a0) == (1u64)) as u8);
if (t_0) != 0 {
r_1 = k_strata_verification_lean_ticket_default_891b2a8f_kf1d0b601();
} else {
r_1 = __nm_c1cb97e7aea4839a7();
}
return r_1;
}

fn k_strata_verification_lean_ticket_default_891b2a8f_kf1d0b601__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_Value;
let mut t_1: Tstrata_types_Expr;
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(__nm_t9ae8178eff6624b1())) };
t_1 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_0)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_1)) };
}

pub fn k_strata_verification_lean_ticket_default_891b2a8f_kf1d0b601() -> Tstd_Option_28e54c83 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_ticket_default_891b2a8f_kf1d0b601, k_strata_verification_lean_ticket_default_891b2a8f_kf1d0b601__nm_init)) }

pub fn k_strata_verification_lean_ticket_field_de_07e92ab4(mut a0: u64) -> Tstrata_types_FieldDef {
let mut t_0: Tstrata_types_FieldId;
let mut t_1: Big;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Tstrata_types_FieldType;
let mut t_5: Tstd_Option_28e54c83;
let mut t_6: Tstd_Option_28e54c83;
let mut t_7: Tstd_Option_d492c3dc;
let mut t_8: Tstd_Option_256324a5;
let mut t_9: Tstd_Option_28e54c83;
t_0 = k_strata_verification_lean_field_id_86ce08b0(a0);
t_1 = __nm_bofu(((a0) as u128));
t_2 = __nm_bdec(t_1);
t_3 = __nm_cat(__nm_tce0661039c591c44(), &*{t_2});
t_4 = k_strata_verification_lean_ticket_field_ty_22b99f83(a0);
t_5 = k_strata_verification_lean_ticket_default_891b2a8f(a0);
t_6 = k_strata_verification_lean_ticket_read_f7fe26b5(a0);
t_7 = __nm_cc5c4fd67eee07975();
t_8 = __nm_c0c70941ebc9111a9();
t_9 = __nm_c1cb97e7aea4839a7();
return Tstrata_types_FieldDef { f_0: t_0, f_1: t_3, f_2: t_4, f_3: 0u8, f_4: 0u8, f_5: t_5, f_6: t_6, f_7: t_7, f_8: t_8, f_9: t_9 };
}

pub fn k_strata_verification_lean_ticket_field_ty_22b99f83(mut a0: u64) -> Tstrata_types_FieldType {
let mut t_0: u8;
let mut r_1: Tstrata_types_FieldType;
t_0 = (((a0) == (2u64)) as u8);
if (t_0) != 0 {
r_1 = __nm_c17caf4bfbb899dae();
} else {
r_1 = __nm_c96f629b3518b08f7();
}
return r_1;
}

pub fn k_strata_verification_lean_ticket_read_f7fe26b5(mut a0: u64) -> Tstd_Option_28e54c83 {
let mut t_0: u8;
let mut r_1: Tstd_Option_28e54c83;
t_0 = (((a0) == (3u64)) as u8);
if (t_0) != 0 {
r_1 = k_strata_verification_lean_ticket_read_f7fe26b5_k287499d0();
} else {
r_1 = __nm_c1cb97e7aea4839a7();
}
return r_1;
}

fn k_strata_verification_lean_ticket_read_f7fe26b5_k287499d0__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_CmpOp;
let mut t_1: Tstrata_types_Scope;
let mut t_2: Tstrata_types_Expr;
let mut t_3: Tstrata_types_Value;
let mut t_4: Tstrata_types_Expr;
let mut t_5: Tstrata_types_Expr;
t_0 = __nm_c4d585f84faff0289();
t_1 = __nm_c3009ab5c1d86c946();
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_1, __nm_tcb6424f4d3eec902())) };
t_3 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2((1u64 as i64))) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_3)) };
t_5 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_0, t_2, t_4)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_5)) };
}

pub fn k_strata_verification_lean_ticket_read_f7fe26b5_k287499d0() -> Tstd_Option_28e54c83 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_ticket_read_f7fe26b5_k287499d0, k_strata_verification_lean_ticket_read_f7fe26b5_k287499d0__nm_init)) }

pub fn k_strata_verification_lean_ticket_workflow_6507c30f(mut a0: u8) -> Tstrata_types_WorkflowDef {
let mut t_0: Tstrata_types_WorkflowId;
let mut t_1: Tstrata_types_ObjectTypeId;
let mut t_2: Tstrata_types_FieldId;
let mut t_3: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_4: Arc<Vec<Arc<String>>>;
let mut t_5: Tstd_Set_284063f7;
let mut t_6: Arc<Vec<Tstrata_types_WorkflowTransition>>;
let mut t_7: Tstd_Option_28e54c83;
let mut t_8: Tstrata_types_FieldId;
let mut t_9: Tstrata_types_Expr;
let mut t_10: Tstd_Map_43abfc77;
let mut t_11: Tstrata_types_WorkflowTransition;
let mut t_12: Arc<Vec<Tstrata_types_WorkflowTransition>>;
let mut t_13: Tstrata_types_WorkflowTransition;
let mut t_14: Arc<Vec<Tstrata_types_WorkflowTransition>>;
let mut t_15: Tstd_Option_28e54c83;
let mut t_16: Tstrata_types_FieldId;
let mut t_17: Tstrata_types_Expr;
let mut t_18: Tstd_Map_43abfc77;
let mut t_19: Tstrata_types_WorkflowTransition;
let mut t_20: Arc<Vec<Tstrata_types_WorkflowTransition>>;
let mut t_21: Tstd_Option_28e54c83;
let mut t_22: Tstrata_types_FieldId;
let mut t_23: Tstrata_types_Expr;
let mut t_24: Tstd_Map_43abfc77;
let mut t_25: Tstrata_types_WorkflowTransition;
let mut t_26: Arc<Vec<Tstrata_types_WorkflowTransition>>;
let mut t_27: Tstd_Option_28e54c83;
let mut t_28: Tstrata_types_FieldId;
let mut t_29: Tstrata_types_Expr;
let mut t_30: Tstd_Map_43abfc77;
let mut t_31: Tstrata_types_WorkflowTransition;
let mut t_32: Arc<Vec<Tstrata_types_WorkflowTransition>>;
t_0 = k_strata_verification_lean_ticket_workflow_6507c30f_kde1bcf06();
t_1 = k_strata_verification_lean_ticket_7ef6042d(0u8);
t_2 = k_strata_verification_lean_field_id_86ce08b0(1u64);
t_3 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_4 = k_strata_verification_lean_ticket_workflow_6507c30f_k2f510c4b();
t_5 = k_std_set_of_array_7ceb5b19_u(t_3, t_4);
t_6 = k_strata_verification_lean_ticket_workflow_6507c30f_kd6b55f44();
t_7 = k_strata_verification_lean_ticket_workflow_6507c30f_k787aeaf3();
t_8 = k_strata_verification_lean_field_id_86ce08b0(3u64);
t_9 = k_strata_verification_lean_ticket_workflow_6507c30f_k5a82a617();
t_10 = k_std_map_singleton_a2936b29_u(t_8, t_9);
t_11 = Tstrata_types_WorkflowTransition { f_0: __nm_t553781caa69fd303(), f_1: __nm_t9ae8178eff6624b1(), f_2: __nm_t61f4dc1201c5bf6a(), f_3: t_7, f_4: t_10 };
t_12 = { let mut __t = t_6; let __v = t_11; __nm_push("strata.verification.lean.ticket_workflow", &mut __t, __v); __t };
t_13 = k_strata_verification_lean_ticket_workflow_6507c30f_kc741de6a();
t_14 = { let mut __t = t_12; let __v = t_13; __nm_push("strata.verification.lean.ticket_workflow", &mut __t, __v); __t };
t_15 = k_strata_verification_lean_ticket_workflow_6507c30f_k1987aeb6();
t_16 = k_strata_verification_lean_field_id_86ce08b0(2u64);
t_17 = k_strata_verification_lean_ticket_workflow_6507c30f_k8cde6cba();
t_18 = k_std_map_singleton_a2936b29_u(t_16, t_17);
t_19 = Tstrata_types_WorkflowTransition { f_0: __nm_t13549109ccafa4b7(), f_1: __nm_t9ae8178eff6624b1(), f_2: __nm_tef6d21c95eb794ea(), f_3: t_15, f_4: t_18 };
t_20 = { let mut __t = t_14; let __v = t_19; __nm_push("strata.verification.lean.ticket_workflow", &mut __t, __v); __t };
t_21 = __nm_c1cb97e7aea4839a7();
t_22 = k_strata_verification_lean_field_id_86ce08b0(3u64);
t_23 = k_strata_verification_lean_ticket_workflow_6507c30f_k5d0c8308();
t_24 = k_std_map_singleton_a2936b29_u(t_22, t_23);
t_25 = Tstrata_types_WorkflowTransition { f_0: __nm_t5c243f4cb9605800(), f_1: __nm_t61f4dc1201c5bf6a(), f_2: __nm_tef6d21c95eb794ea(), f_3: t_21, f_4: t_24 };
t_26 = { let mut __t = t_20; let __v = t_25; __nm_push("strata.verification.lean.ticket_workflow", &mut __t, __v); __t };
t_27 = __nm_c1cb97e7aea4839a7();
t_28 = k_strata_verification_lean_field_id_86ce08b0(2u64);
t_29 = k_strata_verification_lean_ticket_workflow_6507c30f_k3dad259d();
t_30 = k_std_map_singleton_a2936b29_u(t_28, t_29);
t_31 = Tstrata_types_WorkflowTransition { f_0: __nm_tf296ace218467d95(), f_1: __nm_t9ae8178eff6624b1(), f_2: __nm_t03b141f9774b6954(), f_3: t_27, f_4: t_30 };
t_32 = { let mut __t = t_26; let __v = t_31; __nm_push("strata.verification.lean.ticket_workflow", &mut __t, __v); __t };
return Tstrata_types_WorkflowDef { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_5, f_4: t_32 };
}

fn k_strata_verification_lean_ticket_workflow_6507c30f_k1987aeb6__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_Scope;
let mut t_1: Tstrata_types_Expr;
let mut t_2: Tstrata_types_Expr;
t_0 = __nm_ce3e8b2ff318e336f();
t_1 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_0, __nm_tcb6424f4d3eec902())) };
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C12(t_1)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_2)) };
}

pub fn k_strata_verification_lean_ticket_workflow_6507c30f_k1987aeb6() -> Tstd_Option_28e54c83 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_ticket_workflow_6507c30f_k1987aeb6, k_strata_verification_lean_ticket_workflow_6507c30f_k1987aeb6__nm_init)) }

fn k_strata_verification_lean_ticket_workflow_6507c30f_k2f510c4b__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = __nm_t9ae8178eff6624b1(); __nm_push("strata.verification.lean.ticket_workflow", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_ticket_workflow_6507c30f_k2f510c4b() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_ticket_workflow_6507c30f_k2f510c4b, k_strata_verification_lean_ticket_workflow_6507c30f_k2f510c4b__nm_init)) }

fn k_strata_verification_lean_ticket_workflow_6507c30f_k3dad259d__nm_init() -> Tstrata_types_Expr {
let mut t_0: Tstrata_types_Value;
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2((9u64 as i64))) };
return Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_0)) };
}

pub fn k_strata_verification_lean_ticket_workflow_6507c30f_k3dad259d() -> Tstrata_types_Expr { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_ticket_workflow_6507c30f_k3dad259d, k_strata_verification_lean_ticket_workflow_6507c30f_k3dad259d__nm_init)) }

fn k_strata_verification_lean_ticket_workflow_6507c30f_k5a82a617__nm_init() -> Tstrata_types_Expr {
let mut t_0: Tstrata_types_Value;
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(__nm_tab7815f4d4c051fc())) };
return Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_0)) };
}

pub fn k_strata_verification_lean_ticket_workflow_6507c30f_k5a82a617() -> Tstrata_types_Expr { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_ticket_workflow_6507c30f_k5a82a617, k_strata_verification_lean_ticket_workflow_6507c30f_k5a82a617__nm_init)) }

fn k_strata_verification_lean_ticket_workflow_6507c30f_k5d0c8308__nm_init() -> Tstrata_types_Expr {
let mut t_0: Tstrata_types_Value;
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(__nm_tef6d21c95eb794ea())) };
return Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_0)) };
}

pub fn k_strata_verification_lean_ticket_workflow_6507c30f_k5d0c8308() -> Tstrata_types_Expr { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_ticket_workflow_6507c30f_k5d0c8308, k_strata_verification_lean_ticket_workflow_6507c30f_k5d0c8308__nm_init)) }

fn k_strata_verification_lean_ticket_workflow_6507c30f_k787aeaf3__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_CmpOp;
let mut t_1: Tstrata_types_Scope;
let mut t_2: Tstrata_types_Expr;
let mut t_3: Tstrata_types_Value;
let mut t_4: Tstrata_types_Expr;
let mut t_5: Tstrata_types_Expr;
t_0 = __nm_c4d585f84faff0289();
t_1 = __nm_c759e092d0fd62cce();
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_1, __nm_tcb6424f4d3eec902())) };
t_3 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2((1u64 as i64))) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_3)) };
t_5 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_0, t_2, t_4)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_5)) };
}

pub fn k_strata_verification_lean_ticket_workflow_6507c30f_k787aeaf3() -> Tstd_Option_28e54c83 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_ticket_workflow_6507c30f_k787aeaf3, k_strata_verification_lean_ticket_workflow_6507c30f_k787aeaf3__nm_init)) }

fn k_strata_verification_lean_ticket_workflow_6507c30f_k8cde6cba__nm_init() -> Tstrata_types_Expr {
let mut t_0: Tstrata_types_Value;
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2((0u64 as i64))) };
return Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_0)) };
}

pub fn k_strata_verification_lean_ticket_workflow_6507c30f_k8cde6cba() -> Tstrata_types_Expr { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_ticket_workflow_6507c30f_k8cde6cba, k_strata_verification_lean_ticket_workflow_6507c30f_k8cde6cba__nm_init)) }

fn k_strata_verification_lean_ticket_workflow_6507c30f_kc741de6a__nm_init() -> Tstrata_types_WorkflowTransition {
let mut t_0: Tstd_Option_28e54c83;
let mut t_1: Tstd_Map_43abfc77;
t_0 = __nm_c1cb97e7aea4839a7();
t_1 = k_std_map_empty_d25071cb();
return Tstrata_types_WorkflowTransition { f_0: __nm_t834fb7c4605e7c78(), f_1: __nm_t61f4dc1201c5bf6a(), f_2: __nm_t9ae8178eff6624b1(), f_3: t_0, f_4: t_1 };
}

pub fn k_strata_verification_lean_ticket_workflow_6507c30f_kc741de6a() -> Tstrata_types_WorkflowTransition { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_ticket_workflow_6507c30f_kc741de6a, k_strata_verification_lean_ticket_workflow_6507c30f_kc741de6a__nm_init)) }

fn k_strata_verification_lean_ticket_workflow_6507c30f_kd6b55f44__nm_init() -> Arc<Vec<Tstrata_types_WorkflowTransition>> {
return Arc::new(Vec::<Tstrata_types_WorkflowTransition>::new());
}

pub fn k_strata_verification_lean_ticket_workflow_6507c30f_kd6b55f44() -> Arc<Vec<Tstrata_types_WorkflowTransition>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_ticket_workflow_6507c30f_kd6b55f44, k_strata_verification_lean_ticket_workflow_6507c30f_kd6b55f44__nm_init)) }

fn k_strata_verification_lean_ticket_workflow_6507c30f_kde1bcf06__nm_init() -> Tstrata_types_WorkflowId {
return Tstrata_types_WorkflowId { f_0: __nm_tad282f0b4f2f7b03() };
}

pub fn k_strata_verification_lean_ticket_workflow_6507c30f_kde1bcf06() -> Tstrata_types_WorkflowId { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_ticket_workflow_6507c30f_kde1bcf06, k_strata_verification_lean_ticket_workflow_6507c30f_kde1bcf06__nm_init)) }

pub fn k_strata_verification_lean_value_token_911cc50d_u(mut a0: Tstrata_verification_lean_Lcg, mut a1: u64) -> Tstd_Tuple2_66af64d6 {
let mut t_0: Tstd_Tuple2_4d246892;
let mut t_1: u8;
let mut r_9: Tstd_Tuple2_4d246892;
let mut x_10: Tstd_Tuple2_4d246892;
let mut t_11: u8;
let mut r_30: Tstd_Tuple2_66af64d6;
t_0 = k_strata_verification_lean_Lcg_below_48a167a6_u(a0, 10u64);
t_1 = (((t_0.f_0.clone()) == (0u64)) as u8);
if (t_1) != 0 {
r_9 = Tstd_Tuple2_4d246892 { f_0: 3u64, f_1: t_0.f_1 };
} else {
let mut t_2: u8;
let mut r_8: Tstd_Tuple2_4d246892;
t_2 = (((t_0.f_0) == (1u64)) as u8);
if (t_2) != 0 {
let mut t_3: Tstd_Tuple2_4d246892;
t_3 = k_strata_verification_lean_Lcg_below_48a167a6_u(t_0.f_1, 3u64);
r_8 = Tstd_Tuple2_4d246892 { f_0: t_3.f_0, f_1: t_3.f_1 };
} else {
let mut t_4: u8;
let mut r_7: Tstd_Tuple2_4d246892;
t_4 = (((a1) == (1u64)) as u8);
if (t_4) != 0 {
r_7 = Tstd_Tuple2_4d246892 { f_0: 0u64, f_1: t_0.f_1 };
} else {
let mut t_5: u8;
let mut r_6: Tstd_Tuple2_4d246892;
t_5 = (((a1) == (2u64)) as u8);
if (t_5) != 0 {
r_6 = Tstd_Tuple2_4d246892 { f_0: 1u64, f_1: t_0.f_1 };
} else {
r_6 = Tstd_Tuple2_4d246892 { f_0: 2u64, f_1: t_0.f_1 };
}
r_7 = r_6;
}
r_8 = r_7;
}
r_9 = r_8;
}
x_10 = r_9;
t_11 = (((x_10.f_0.clone()) == (0u64)) as u8);
if (t_11) != 0 {
let mut t_12: Arc<Vec<Arc<String>>>;
let mut t_13: Tstd_Tuple2_66af64d6;
let mut t_14: Arc<String>;
t_12 = k_strata_verification_lean_value_token_911cc50d_u_ke3e9352d();
t_13 = k_strata_verification_lean_Lcg_pick_65d4f4b8_u(x_10.f_1, t_12);
t_14 = __nm_cat(__nm_t7758d07ebeaabd8f(), &*{t_13.f_0});
r_30 = Tstd_Tuple2_66af64d6 { f_0: t_14, f_1: t_13.f_1 };
} else {
let mut t_15: u8;
let mut r_29: Tstd_Tuple2_66af64d6;
t_15 = (((x_10.f_0.clone()) == (1u64)) as u8);
if (t_15) != 0 {
let mut t_16: Tstd_Tuple2_4d246892;
let mut t_17: Big;
let mut t_18: i64;
let mut t_19: i64;
let mut t_20: Big;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
t_16 = k_strata_verification_lean_Lcg_below_48a167a6_u(x_10.f_1, 40u64);
t_17 = __nm_bofu(((t_16.f_0) as u128));
if (((__nm_blt(t_17.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_17.clone())))) != 0 {
__nm_fail("strata.verification.lean.value_token", &*{"i64 out of range"});
} else {
}
t_18 = ((__nm_btos(t_17)) as i64);
t_19 = (t_18).wrapping_sub((5u64 as i64));
if ((((((((t_18) ^ ((5u64 as i64)))) & (((t_18) ^ (t_19))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.verification.lean.value_token", &*{"i64 overflow"});
} else {
}
t_20 = __nm_bofs(((t_19) as i128));
t_21 = __nm_bdec(t_20);
t_22 = __nm_cat(__nm_t9a42244ea1bed26b(), &*{t_21});
r_29 = Tstd_Tuple2_66af64d6 { f_0: t_22, f_1: t_16.f_1 };
} else {
let mut t_23: u8;
let mut r_28: Tstd_Tuple2_66af64d6;
t_23 = (((x_10.f_0) == (2u64)) as u8);
if (t_23) != 0 {
let mut t_24: Tstd_Tuple2_4d246892;
let mut t_25: Big;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
t_24 = k_strata_verification_lean_Lcg_below_48a167a6_u(x_10.f_1, 2u64);
t_25 = __nm_bofu(((t_24.f_0) as u128));
t_26 = __nm_bdec(t_25);
t_27 = __nm_cat(__nm_t1880b3ef7256e369(), &*{t_26});
r_28 = Tstd_Tuple2_66af64d6 { f_0: t_27, f_1: t_24.f_1 };
} else {
r_28 = Tstd_Tuple2_66af64d6 { f_0: __nm_t6ddbb70841566b0d(), f_1: x_10.f_1 };
}
r_29 = r_28;
}
r_30 = r_29;
}
return r_30;
}

fn k_strata_verification_lean_value_token_911cc50d_u_ke3e9352d__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_2: Arc<Vec<Arc<String>>>;
let mut t_3: Arc<Vec<Arc<String>>>;
let mut t_4: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = __nm_t6935ac8bfd3d1252(); __nm_push("strata.verification.lean.value_token", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = __nm_t90149bef31c0d345(); __nm_push("strata.verification.lean.value_token", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = __nm_tbecfc129b6371560(); __nm_push("strata.verification.lean.value_token", &mut __t, __v); __t };
t_4 = { let mut __t = t_3; let __v = __nm_tc0ed7d7d73755e10(); __nm_push("strata.verification.lean.value_token", &mut __t, __v); __t };
return { let mut __t = t_4; let __v = __nm_t4ab31efc01c87448(); __nm_push("strata.verification.lean.value_token", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_value_token_911cc50d_u_ke3e9352d() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_value_token_911cc50d_u_ke3e9352d, k_strata_verification_lean_value_token_911cc50d_u_ke3e9352d__nm_init)) }

pub fn k_strata_verification_lean_with_aggregates_65473b46(mut a0: Tstrata_types_SchemaChange) -> Tstrata_types_SchemaChange {
let mut r_346: Tstrata_types_SchemaChange;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
let mut v_23: Tstrata_types_QueryDef;
v_23 = __f0.clone();
r_346 = k_strata_verification_lean_with_aggregates_65473b46_o0(v_23);
}
_ => {
r_346 = a0;
}
}
}
return r_346;
}

fn k_strata_verification_lean_with_aggregates_65473b46_k3c70d0f4__nm_init() -> Tstd_Option_e029f5cd {
return Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C1(2u32)) };
}

pub fn k_strata_verification_lean_with_aggregates_65473b46_k3c70d0f4() -> Tstd_Option_e029f5cd { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_with_aggregates_65473b46_k3c70d0f4, k_strata_verification_lean_with_aggregates_65473b46_k3c70d0f4__nm_init)) }

fn k_strata_verification_lean_with_aggregates_65473b46_k506111ad__nm_init() -> Arc<Vec<u64>> {
let mut t_0: Arc<Vec<u64>>;
let mut t_1: Arc<Vec<u64>>;
t_0 = Arc::new(Vec::<u64>::new());
t_1 = { let mut __t = t_0; let __v = 2u64; __nm_push("strata.verification.lean.with_aggregates", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = 3u64; __nm_push("strata.verification.lean.with_aggregates", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_with_aggregates_65473b46_k506111ad() -> Arc<Vec<u64>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_with_aggregates_65473b46_k506111ad, k_strata_verification_lean_with_aggregates_65473b46_k506111ad__nm_init)) }

fn k_strata_verification_lean_with_aggregates_65473b46_k605a94be__nm_init() -> Tstd_Tuple2_f0217e02 {
let mut t_0: Arc<Vec<u64>>;
let mut t_1: Arc<Vec<Tstrata_types_AggregateDef>>;
t_0 = Arc::new(Vec::<u64>::new());
t_1 = Arc::new(Vec::<Tstrata_types_AggregateDef>::new());
return Tstd_Tuple2_f0217e02 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_verification_lean_with_aggregates_65473b46_k605a94be() -> Tstd_Tuple2_f0217e02 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_with_aggregates_65473b46_k605a94be, k_strata_verification_lean_with_aggregates_65473b46_k605a94be__nm_init)) }

fn k_strata_verification_lean_with_aggregates_65473b46_k8b3dabff__nm_init() -> Arc<Vec<u64>> {
let mut t_0: Arc<Vec<u64>>;
t_0 = Arc::new(Vec::<u64>::new());
return { let mut __t = t_0; let __v = 4u64; __nm_push("strata.verification.lean.with_aggregates", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_with_aggregates_65473b46_k8b3dabff() -> Arc<Vec<u64>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_with_aggregates_65473b46_k8b3dabff, k_strata_verification_lean_with_aggregates_65473b46_k8b3dabff__nm_init)) }

fn k_strata_verification_lean_with_aggregates_65473b46_ka7d0a070__nm_init() -> Arc<Vec<Tstrata_types_AggregateDef>> {
return Arc::new(Vec::<Tstrata_types_AggregateDef>::new());
}

pub fn k_strata_verification_lean_with_aggregates_65473b46_ka7d0a070() -> Arc<Vec<Tstrata_types_AggregateDef>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_with_aggregates_65473b46_ka7d0a070, k_strata_verification_lean_with_aggregates_65473b46_ka7d0a070__nm_init)) }

pub fn k_strata_verification_lean_with_aggregates_65473b46_l_270(mut a0: u64) -> Tstrata_types_FieldId {
return k_strata_verification_lean_field_id_86ce08b0(a0);
}

pub fn k_strata_verification_lean_with_aggregates_65473b46_o0(mut v_23: Tstrata_types_QueryDef) -> Tstrata_types_SchemaChange {
let mut x_24: Arc<String>;
let mut t_25: u8;
let mut t_26: u8;
let mut t_27: u8;
let mut r_262: Tstd_Tuple2_f0217e02;
let mut t_263: Big;
let mut t_264: Big;
let mut t_265: u8;
let mut r_266: Tstd_Option_b7a94a80;
let mut t_267: Big;
let mut t_268: Big;
let mut t_269: u8;
let mut r_276: Tstd_Option_a1c65d1b;
let mut t_277: Tstrata_types_QueryDef;
let mut r_346: Tstrata_types_SchemaChange;
x_24 = v_23.f_0.f_0.clone();
t_25 = __nm_seq(&*{x_24.clone()}, &*{"items_by_rank"});
t_26 = __nm_seq(&*{x_24.clone()}, &*{"q_mine_agg"});
t_27 = ((t_25) | (t_26));
if (t_27) != 0 {
let mut t_28: Arc<Vec<u64>>;
let mut t_29: Arc<Vec<Tstrata_types_AggregateDef>>;
let mut t_30: Tstrata_types_Result_3fb97f13;
let mut r_34: Tstrata_types_AggregateId;
let mut t_35: Tstrata_types_AggregateKind;
let mut t_36: Tstd_Option_e67dac91;
let mut t_37: Tstd_Option_e67dac91;
let mut t_38: Tstd_Option_e67dac91;
let mut t_39: Tstd_Option_e029f5cd;
let mut t_40: Tstd_Option_d2b846bf;
let mut t_41: Tstd_Option_2ff8609c;
let mut t_42: Tstrata_types_AggregateDef;
let mut t_43: Arc<Vec<Tstrata_types_AggregateDef>>;
let mut t_44: Tstrata_types_Result_3fb97f13;
let mut r_48: Tstrata_types_AggregateId;
let mut t_49: Tstrata_types_AggregateKind;
let mut t_50: Tstd_Option_e67dac91;
let mut t_51: Tstd_Option_e67dac91;
let mut t_52: Tstd_Option_e67dac91;
let mut t_53: Tstd_Option_e029f5cd;
let mut t_54: Tstd_Option_d2b846bf;
let mut t_55: Tstd_Option_2ff8609c;
let mut t_56: Tstrata_types_AggregateDef;
let mut t_57: Arc<Vec<Tstrata_types_AggregateDef>>;
let mut t_58: Tstrata_types_Result_3fb97f13;
let mut r_62: Tstrata_types_AggregateId;
let mut t_63: Tstrata_types_AggregateKind;
let mut t_64: Tstrata_types_FieldId;
let mut t_65: Tstd_Option_e67dac91;
let mut t_66: Tstd_Option_e67dac91;
let mut t_67: Tstd_Option_e67dac91;
let mut t_68: Tstd_Option_e029f5cd;
let mut t_69: Tstd_Option_d2b846bf;
let mut t_70: Tstd_Option_2ff8609c;
let mut t_71: Tstrata_types_AggregateDef;
let mut t_72: Arc<Vec<Tstrata_types_AggregateDef>>;
let mut t_73: Tstrata_types_Result_3fb97f13;
let mut r_77: Tstrata_types_AggregateId;
let mut t_78: Tstrata_types_AggregateKind;
let mut t_79: Tstrata_types_FieldId;
let mut t_80: Tstd_Option_e67dac91;
let mut t_81: Tstd_Option_e67dac91;
let mut t_82: Tstd_Option_e67dac91;
let mut t_83: Tstd_Option_e029f5cd;
let mut t_84: Tstd_Option_d2b846bf;
let mut t_85: Tstd_Option_2ff8609c;
let mut t_86: Tstrata_types_AggregateDef;
let mut t_87: Arc<Vec<Tstrata_types_AggregateDef>>;
let mut t_88: Tstrata_types_Result_3fb97f13;
let mut r_92: Tstrata_types_AggregateId;
let mut t_93: Tstrata_types_AggregateKind;
let mut t_94: Tstrata_types_FieldId;
let mut t_95: Tstd_Option_e67dac91;
let mut t_96: Tstd_Option_e67dac91;
let mut t_97: Tstd_Option_e67dac91;
let mut t_98: Tstd_Option_e029f5cd;
let mut t_99: Tstd_Option_d2b846bf;
let mut t_100: Tstd_Option_2ff8609c;
let mut t_101: Tstrata_types_AggregateDef;
let mut t_102: Arc<Vec<Tstrata_types_AggregateDef>>;
let mut t_103: Tstrata_types_Result_3fb97f13;
let mut r_107: Tstrata_types_AggregateId;
let mut t_108: Tstrata_types_AggregateKind;
let mut t_109: Tstrata_types_FieldId;
let mut t_110: Tstd_Option_e67dac91;
let mut t_111: Tstd_Option_e67dac91;
let mut t_112: Tstd_Option_e67dac91;
let mut t_113: Tstd_Option_e029f5cd;
let mut t_114: Tstd_Option_d2b846bf;
let mut t_115: Tstd_Option_2ff8609c;
let mut t_116: Tstrata_types_AggregateDef;
let mut t_117: Arc<Vec<Tstrata_types_AggregateDef>>;
let mut t_118: Tstrata_types_Result_3fb97f13;
let mut r_122: Tstrata_types_AggregateId;
let mut t_123: Tstrata_types_AggregateKind;
let mut t_124: Tstd_Option_e67dac91;
let mut t_125: Tstrata_types_FieldId;
let mut t_126: Tstd_Option_e67dac91;
let mut t_127: Tstd_Option_e67dac91;
let mut t_128: Tstd_Option_e029f5cd;
let mut t_129: Tstd_Option_d2b846bf;
let mut t_130: Tstd_Option_2ff8609c;
let mut t_131: Tstrata_types_AggregateDef;
let mut t_132: Arc<Vec<Tstrata_types_AggregateDef>>;
t_28 = k_strata_verification_lean_with_aggregates_65473b46_k506111ad();
t_29 = k_strata_verification_lean_with_aggregates_65473b46_ka7d0a070();
t_30 = k_strata_kernel_model_AggregateId_new_d11471d3(__nm_t991a18b1bd070677());
{ let __nm_s = t_30;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3fb97f13::C0(__f0) => {
let mut v_31: Tstrata_types_AggregateId;
v_31 = __f0;
r_34 = v_31;
}
__nm_Tstrata_types_Result_3fb97f13::C1(__f0) => {
let mut r_33: Tstrata_types_AggregateId;
__nm_fail("strata.verification.lean.with_aggregates", &*{"fixture identifiers are valid"});
r_34 = r_33;
}
_ => {
__nm_trap();
}
}
}
t_35 = __nm_ca6ced5531917543d();
t_36 = __nm_c7d08040f59e2978b();
t_37 = __nm_c7d08040f59e2978b();
t_38 = __nm_c7d08040f59e2978b();
t_39 = __nm_c7b2276ccfbf317bf();
t_40 = __nm_c5345d20e97004160();
t_41 = __nm_c25ed20748078e4a5();
t_42 = Tstrata_types_AggregateDef { f_0: r_34, f_1: t_35, f_2: t_36, f_3: t_37, f_4: t_38, f_5: t_39, f_6: 0u8, f_7: 10000u32, f_8: t_40, f_9: t_41 };
t_43 = { let mut __t = t_29; let __v = t_42; __nm_push("strata.verification.lean.with_aggregates", &mut __t, __v); __t };
t_44 = k_strata_kernel_model_AggregateId_new_d11471d3(__nm_t5bff6b9d40f5f211());
{ let __nm_s = t_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3fb97f13::C0(__f0) => {
let mut v_45: Tstrata_types_AggregateId;
v_45 = __f0;
r_48 = v_45;
}
__nm_Tstrata_types_Result_3fb97f13::C1(__f0) => {
let mut r_47: Tstrata_types_AggregateId;
__nm_fail("strata.verification.lean.with_aggregates", &*{"fixture identifiers are valid"});
r_48 = r_47;
}
_ => {
__nm_trap();
}
}
}
t_49 = __nm_ca6ced5531917543d();
t_50 = __nm_c7d08040f59e2978b();
t_51 = __nm_c7d08040f59e2978b();
t_52 = __nm_c7d08040f59e2978b();
t_53 = __nm_c7b2276ccfbf317bf();
t_54 = __nm_c5345d20e97004160();
t_55 = __nm_c25ed20748078e4a5();
t_56 = Tstrata_types_AggregateDef { f_0: r_48, f_1: t_49, f_2: t_50, f_3: t_51, f_4: t_52, f_5: t_53, f_6: 0u8, f_7: 2u32, f_8: t_54, f_9: t_55 };
t_57 = { let mut __t = t_43; let __v = t_56; __nm_push("strata.verification.lean.with_aggregates", &mut __t, __v); __t };
t_58 = k_strata_kernel_model_AggregateId_new_d11471d3(__nm_tab4203478c07fc5f());
{ let __nm_s = t_58;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3fb97f13::C0(__f0) => {
let mut v_59: Tstrata_types_AggregateId;
v_59 = __f0;
r_62 = v_59;
}
__nm_Tstrata_types_Result_3fb97f13::C1(__f0) => {
let mut r_61: Tstrata_types_AggregateId;
__nm_fail("strata.verification.lean.with_aggregates", &*{"fixture identifiers are valid"});
r_62 = r_61;
}
_ => {
__nm_trap();
}
}
}
t_63 = __nm_c68a0f66f1af65e40();
t_64 = k_strata_verification_lean_field_id_86ce08b0(2u64);
t_65 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(t_64)) };
t_66 = __nm_c7d08040f59e2978b();
t_67 = __nm_c7d08040f59e2978b();
t_68 = __nm_c7b2276ccfbf317bf();
t_69 = __nm_c5345d20e97004160();
t_70 = __nm_c25ed20748078e4a5();
t_71 = Tstrata_types_AggregateDef { f_0: r_62, f_1: t_63, f_2: t_65, f_3: t_66, f_4: t_67, f_5: t_68, f_6: 0u8, f_7: 10000u32, f_8: t_69, f_9: t_70 };
t_72 = { let mut __t = t_57; let __v = t_71; __nm_push("strata.verification.lean.with_aggregates", &mut __t, __v); __t };
t_73 = k_strata_kernel_model_AggregateId_new_d11471d3(__nm_tafde312da7477b95());
{ let __nm_s = t_73;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3fb97f13::C0(__f0) => {
let mut v_74: Tstrata_types_AggregateId;
v_74 = __f0;
r_77 = v_74;
}
__nm_Tstrata_types_Result_3fb97f13::C1(__f0) => {
let mut r_76: Tstrata_types_AggregateId;
__nm_fail("strata.verification.lean.with_aggregates", &*{"fixture identifiers are valid"});
r_77 = r_76;
}
_ => {
__nm_trap();
}
}
}
t_78 = __nm_c34e51c2a2ce15b84();
t_79 = k_strata_verification_lean_field_id_86ce08b0(2u64);
t_80 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(t_79)) };
t_81 = __nm_c7d08040f59e2978b();
t_82 = __nm_c7d08040f59e2978b();
t_83 = __nm_c7b2276ccfbf317bf();
t_84 = __nm_c5345d20e97004160();
t_85 = __nm_c25ed20748078e4a5();
t_86 = Tstrata_types_AggregateDef { f_0: r_77, f_1: t_78, f_2: t_80, f_3: t_81, f_4: t_82, f_5: t_83, f_6: 0u8, f_7: 10000u32, f_8: t_84, f_9: t_85 };
t_87 = { let mut __t = t_72; let __v = t_86; __nm_push("strata.verification.lean.with_aggregates", &mut __t, __v); __t };
t_88 = k_strata_kernel_model_AggregateId_new_d11471d3(__nm_t5b62b5eafcfff35c());
{ let __nm_s = t_88;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3fb97f13::C0(__f0) => {
let mut v_89: Tstrata_types_AggregateId;
v_89 = __f0;
r_92 = v_89;
}
__nm_Tstrata_types_Result_3fb97f13::C1(__f0) => {
let mut r_91: Tstrata_types_AggregateId;
__nm_fail("strata.verification.lean.with_aggregates", &*{"fixture identifiers are valid"});
r_92 = r_91;
}
_ => {
__nm_trap();
}
}
}
t_93 = __nm_c1b809acdb377caad();
t_94 = k_strata_verification_lean_field_id_86ce08b0(2u64);
t_95 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(t_94)) };
t_96 = __nm_c7d08040f59e2978b();
t_97 = __nm_c7d08040f59e2978b();
t_98 = __nm_c7b2276ccfbf317bf();
t_99 = __nm_c5345d20e97004160();
t_100 = __nm_c25ed20748078e4a5();
t_101 = Tstrata_types_AggregateDef { f_0: r_92, f_1: t_93, f_2: t_95, f_3: t_96, f_4: t_97, f_5: t_98, f_6: 0u8, f_7: 10000u32, f_8: t_99, f_9: t_100 };
t_102 = { let mut __t = t_87; let __v = t_101; __nm_push("strata.verification.lean.with_aggregates", &mut __t, __v); __t };
t_103 = k_strata_kernel_model_AggregateId_new_d11471d3(__nm_t71b9607de76b4c15());
{ let __nm_s = t_103;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3fb97f13::C0(__f0) => {
let mut v_104: Tstrata_types_AggregateId;
v_104 = __f0;
r_107 = v_104;
}
__nm_Tstrata_types_Result_3fb97f13::C1(__f0) => {
let mut r_106: Tstrata_types_AggregateId;
__nm_fail("strata.verification.lean.with_aggregates", &*{"fixture identifiers are valid"});
r_107 = r_106;
}
_ => {
__nm_trap();
}
}
}
t_108 = __nm_c48fc97941fbd1c29();
t_109 = k_strata_verification_lean_field_id_86ce08b0(2u64);
t_110 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(t_109)) };
t_111 = __nm_c7d08040f59e2978b();
t_112 = __nm_c7d08040f59e2978b();
t_113 = k_strata_verification_lean_with_aggregates_65473b46_k3c70d0f4();
t_114 = __nm_c5345d20e97004160();
t_115 = __nm_c25ed20748078e4a5();
t_116 = Tstrata_types_AggregateDef { f_0: r_107, f_1: t_108, f_2: t_110, f_3: t_111, f_4: t_112, f_5: t_113, f_6: 1u8, f_7: 10000u32, f_8: t_114, f_9: t_115 };
t_117 = { let mut __t = t_102; let __v = t_116; __nm_push("strata.verification.lean.with_aggregates", &mut __t, __v); __t };
t_118 = k_strata_kernel_model_AggregateId_new_d11471d3(__nm_tdcfef6298b7f225e());
{ let __nm_s = t_118;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3fb97f13::C0(__f0) => {
let mut v_119: Tstrata_types_AggregateId;
v_119 = __f0;
r_122 = v_119;
}
__nm_Tstrata_types_Result_3fb97f13::C1(__f0) => {
let mut r_121: Tstrata_types_AggregateId;
__nm_fail("strata.verification.lean.with_aggregates", &*{"fixture identifiers are valid"});
r_122 = r_121;
}
_ => {
__nm_trap();
}
}
}
t_123 = __nm_ca6ced5531917543d();
t_124 = __nm_c7d08040f59e2978b();
t_125 = k_strata_verification_lean_field_id_86ce08b0(3u64);
t_126 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(t_125)) };
t_127 = __nm_c7d08040f59e2978b();
t_128 = __nm_c7b2276ccfbf317bf();
t_129 = __nm_c5345d20e97004160();
t_130 = __nm_c25ed20748078e4a5();
t_131 = Tstrata_types_AggregateDef { f_0: r_122, f_1: t_123, f_2: t_124, f_3: t_126, f_4: t_127, f_5: t_128, f_6: 0u8, f_7: 10000u32, f_8: t_129, f_9: t_130 };
t_132 = { let mut __t = t_117; let __v = t_131; __nm_push("strata.verification.lean.with_aggregates", &mut __t, __v); __t };
r_262 = Tstd_Tuple2_f0217e02 { f_0: t_28, f_1: t_132 };
} else {
r_262 = k_strata_verification_lean_with_aggregates_65473b46_o1(x_24);
}
t_263 = Big::S(0i64);
t_264 = __nm_bofu((((r_262.f_1.len() as u64)) as u128));
t_265 = __nm_blt(t_263, t_264);
if (t_265) != 0 {
r_266 = Tstd_Option_b7a94a80 { v: Arc::new(__nm_Tstd_Option_b7a94a80::C1(r_262.f_1.clone())) };
} else {
r_266 = v_23.f_6;
}
t_267 = Big::S(0i64);
t_268 = __nm_bofu((((r_262.f_0.len() as u64)) as u128));
t_269 = __nm_blt(t_267, t_268);
if (t_269) != 0 {
r_276 = k_strata_verification_lean_with_aggregates_65473b46_o3(r_262);
} else {
r_276 = v_23.f_7;
}
t_277 = Tstrata_types_QueryDef { f_0: v_23.f_0, f_1: v_23.f_1, f_2: v_23.f_2, f_3: v_23.f_3, f_4: v_23.f_4, f_5: v_23.f_5, f_6: r_266, f_7: r_276, f_8: v_23.f_8 };
r_346 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_277)) };
return r_346;
}

pub fn k_strata_verification_lean_with_aggregates_65473b46_o1(mut x_24: Arc<String>) -> Tstd_Tuple2_f0217e02 {
let mut t_133: u8;
let mut r_261: Tstd_Tuple2_f0217e02;
let mut r_262: Tstd_Tuple2_f0217e02;
t_133 = __nm_seq(&*{x_24.clone()}, &*{"items_not_elm"});
if (t_133) != 0 {
let mut t_134: Arc<Vec<u64>>;
let mut t_135: Arc<Vec<Tstrata_types_AggregateDef>>;
let mut t_136: Tstrata_types_Result_3fb97f13;
let mut r_140: Tstrata_types_AggregateId;
let mut t_141: Tstrata_types_AggregateKind;
let mut t_142: Tstd_Option_e67dac91;
let mut t_143: Tstd_Option_e67dac91;
let mut t_144: Tstd_Option_e67dac91;
let mut t_145: Tstd_Option_e029f5cd;
let mut t_146: Tstd_Option_d2b846bf;
let mut t_147: Tstd_Option_2ff8609c;
let mut t_148: Tstrata_types_AggregateDef;
let mut t_149: Arc<Vec<Tstrata_types_AggregateDef>>;
let mut t_150: Tstrata_types_Result_3fb97f13;
let mut r_154: Tstrata_types_AggregateId;
let mut t_155: Tstrata_types_AggregateKind;
let mut t_156: Tstrata_types_FieldId;
let mut t_157: Tstd_Option_e67dac91;
let mut t_158: Tstd_Option_e67dac91;
let mut t_159: Tstd_Option_e67dac91;
let mut t_160: Tstd_Option_e029f5cd;
let mut t_161: Tstd_Option_d2b846bf;
let mut t_162: Tstd_Option_2ff8609c;
let mut t_163: Tstrata_types_AggregateDef;
let mut t_164: Arc<Vec<Tstrata_types_AggregateDef>>;
t_134 = k_strata_verification_lean_with_aggregates_65473b46_k506111ad();
t_135 = k_strata_verification_lean_with_aggregates_65473b46_ka7d0a070();
t_136 = k_strata_kernel_model_AggregateId_new_d11471d3(__nm_t991a18b1bd070677());
{ let __nm_s = t_136;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3fb97f13::C0(__f0) => {
let mut v_137: Tstrata_types_AggregateId;
v_137 = __f0;
r_140 = v_137;
}
__nm_Tstrata_types_Result_3fb97f13::C1(__f0) => {
let mut r_139: Tstrata_types_AggregateId;
__nm_fail("strata.verification.lean.with_aggregates", &*{"fixture identifiers are valid"});
r_140 = r_139;
}
_ => {
__nm_trap();
}
}
}
t_141 = __nm_ca6ced5531917543d();
t_142 = __nm_c7d08040f59e2978b();
t_143 = __nm_c7d08040f59e2978b();
t_144 = __nm_c7d08040f59e2978b();
t_145 = __nm_c7b2276ccfbf317bf();
t_146 = __nm_c5345d20e97004160();
t_147 = __nm_c25ed20748078e4a5();
t_148 = Tstrata_types_AggregateDef { f_0: r_140, f_1: t_141, f_2: t_142, f_3: t_143, f_4: t_144, f_5: t_145, f_6: 0u8, f_7: 10000u32, f_8: t_146, f_9: t_147 };
t_149 = { let mut __t = t_135; let __v = t_148; __nm_push("strata.verification.lean.with_aggregates", &mut __t, __v); __t };
t_150 = k_strata_kernel_model_AggregateId_new_d11471d3(__nm_tab4203478c07fc5f());
{ let __nm_s = t_150;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3fb97f13::C0(__f0) => {
let mut v_151: Tstrata_types_AggregateId;
v_151 = __f0;
r_154 = v_151;
}
__nm_Tstrata_types_Result_3fb97f13::C1(__f0) => {
let mut r_153: Tstrata_types_AggregateId;
__nm_fail("strata.verification.lean.with_aggregates", &*{"fixture identifiers are valid"});
r_154 = r_153;
}
_ => {
__nm_trap();
}
}
}
t_155 = __nm_c68a0f66f1af65e40();
t_156 = k_strata_verification_lean_field_id_86ce08b0(2u64);
t_157 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(t_156)) };
t_158 = __nm_c7d08040f59e2978b();
t_159 = __nm_c7d08040f59e2978b();
t_160 = __nm_c7b2276ccfbf317bf();
t_161 = __nm_c5345d20e97004160();
t_162 = __nm_c25ed20748078e4a5();
t_163 = Tstrata_types_AggregateDef { f_0: r_154, f_1: t_155, f_2: t_157, f_3: t_158, f_4: t_159, f_5: t_160, f_6: 0u8, f_7: 10000u32, f_8: t_161, f_9: t_162 };
t_164 = { let mut __t = t_149; let __v = t_163; __nm_push("strata.verification.lean.with_aggregates", &mut __t, __v); __t };
r_261 = Tstd_Tuple2_f0217e02 { f_0: t_134, f_1: t_164 };
} else {
r_261 = k_strata_verification_lean_with_aggregates_65473b46_o2(x_24);
}
r_262 = r_261;
return r_262;
}

pub fn k_strata_verification_lean_with_aggregates_65473b46_o2(mut x_24: Arc<String>) -> Tstd_Tuple2_f0217e02 {
let mut t_165: u8;
let mut r_260: Tstd_Tuple2_f0217e02;
let mut r_261: Tstd_Tuple2_f0217e02;
t_165 = __nm_seq(&*{x_24.clone()}, &*{"parts_ranked"});
if (t_165) != 0 {
let mut t_166: Arc<Vec<u64>>;
let mut t_167: Arc<Vec<Tstrata_types_AggregateDef>>;
let mut t_168: Tstrata_types_Result_3fb97f13;
let mut r_172: Tstrata_types_AggregateId;
let mut t_173: Tstrata_types_AggregateKind;
let mut t_174: Tstd_Option_e67dac91;
let mut t_175: Tstd_Option_e67dac91;
let mut t_176: Tstd_Option_e67dac91;
let mut t_177: Tstd_Option_e029f5cd;
let mut t_178: Tstd_Option_d2b846bf;
let mut t_179: Tstd_Option_2ff8609c;
let mut t_180: Tstrata_types_AggregateDef;
let mut t_181: Arc<Vec<Tstrata_types_AggregateDef>>;
let mut t_182: Tstrata_types_Result_3fb97f13;
let mut r_186: Tstrata_types_AggregateId;
let mut t_187: Tstrata_types_AggregateKind;
let mut t_188: Tstrata_types_FieldId;
let mut t_189: Tstd_Option_e67dac91;
let mut t_190: Tstd_Option_e67dac91;
let mut t_191: Tstd_Option_e67dac91;
let mut t_192: Tstd_Option_e029f5cd;
let mut t_193: Tstd_Option_d2b846bf;
let mut t_194: Tstd_Option_2ff8609c;
let mut t_195: Tstrata_types_AggregateDef;
let mut t_196: Arc<Vec<Tstrata_types_AggregateDef>>;
let mut t_197: Tstrata_types_Result_3fb97f13;
let mut r_201: Tstrata_types_AggregateId;
let mut t_202: Tstrata_types_AggregateKind;
let mut t_203: Tstrata_types_FieldId;
let mut t_204: Tstd_Option_e67dac91;
let mut t_205: Tstd_Option_e67dac91;
let mut t_206: Tstd_Option_e67dac91;
let mut t_207: Tstd_Option_e029f5cd;
let mut t_208: Tstd_Option_d2b846bf;
let mut t_209: Tstd_Option_2ff8609c;
let mut t_210: Tstrata_types_AggregateDef;
let mut t_211: Arc<Vec<Tstrata_types_AggregateDef>>;
t_166 = k_strata_verification_lean_with_aggregates_65473b46_k8b3dabff();
t_167 = k_strata_verification_lean_with_aggregates_65473b46_ka7d0a070();
t_168 = k_strata_kernel_model_AggregateId_new_d11471d3(__nm_t991a18b1bd070677());
{ let __nm_s = t_168;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3fb97f13::C0(__f0) => {
let mut v_169: Tstrata_types_AggregateId;
v_169 = __f0;
r_172 = v_169;
}
__nm_Tstrata_types_Result_3fb97f13::C1(__f0) => {
let mut r_171: Tstrata_types_AggregateId;
__nm_fail("strata.verification.lean.with_aggregates", &*{"fixture identifiers are valid"});
r_172 = r_171;
}
_ => {
__nm_trap();
}
}
}
t_173 = __nm_ca6ced5531917543d();
t_174 = __nm_c7d08040f59e2978b();
t_175 = __nm_c7d08040f59e2978b();
t_176 = __nm_c7d08040f59e2978b();
t_177 = __nm_c7b2276ccfbf317bf();
t_178 = __nm_c5345d20e97004160();
t_179 = __nm_c25ed20748078e4a5();
t_180 = Tstrata_types_AggregateDef { f_0: r_172, f_1: t_173, f_2: t_174, f_3: t_175, f_4: t_176, f_5: t_177, f_6: 0u8, f_7: 10000u32, f_8: t_178, f_9: t_179 };
t_181 = { let mut __t = t_167; let __v = t_180; __nm_push("strata.verification.lean.with_aggregates", &mut __t, __v); __t };
t_182 = k_strata_kernel_model_AggregateId_new_d11471d3(__nm_t5e8dab58c082b3c4());
{ let __nm_s = t_182;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3fb97f13::C0(__f0) => {
let mut v_183: Tstrata_types_AggregateId;
v_183 = __f0;
r_186 = v_183;
}
__nm_Tstrata_types_Result_3fb97f13::C1(__f0) => {
let mut r_185: Tstrata_types_AggregateId;
__nm_fail("strata.verification.lean.with_aggregates", &*{"fixture identifiers are valid"});
r_186 = r_185;
}
_ => {
__nm_trap();
}
}
}
t_187 = __nm_c68a0f66f1af65e40();
t_188 = k_strata_verification_lean_field_id_86ce08b0(4u64);
t_189 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(t_188)) };
t_190 = __nm_c7d08040f59e2978b();
t_191 = __nm_c7d08040f59e2978b();
t_192 = __nm_c7b2276ccfbf317bf();
t_193 = __nm_c5345d20e97004160();
t_194 = __nm_c25ed20748078e4a5();
t_195 = Tstrata_types_AggregateDef { f_0: r_186, f_1: t_187, f_2: t_189, f_3: t_190, f_4: t_191, f_5: t_192, f_6: 0u8, f_7: 10000u32, f_8: t_193, f_9: t_194 };
t_196 = { let mut __t = t_181; let __v = t_195; __nm_push("strata.verification.lean.with_aggregates", &mut __t, __v); __t };
t_197 = k_strata_kernel_model_AggregateId_new_d11471d3(__nm_tdfed8482d604353c());
{ let __nm_s = t_197;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3fb97f13::C0(__f0) => {
let mut v_198: Tstrata_types_AggregateId;
v_198 = __f0;
r_201 = v_198;
}
__nm_Tstrata_types_Result_3fb97f13::C1(__f0) => {
let mut r_200: Tstrata_types_AggregateId;
__nm_fail("strata.verification.lean.with_aggregates", &*{"fixture identifiers are valid"});
r_201 = r_200;
}
_ => {
__nm_trap();
}
}
}
t_202 = __nm_c1b809acdb377caad();
t_203 = k_strata_verification_lean_field_id_86ce08b0(4u64);
t_204 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(t_203)) };
t_205 = __nm_c7d08040f59e2978b();
t_206 = __nm_c7d08040f59e2978b();
t_207 = __nm_c7b2276ccfbf317bf();
t_208 = __nm_c5345d20e97004160();
t_209 = __nm_c25ed20748078e4a5();
t_210 = Tstrata_types_AggregateDef { f_0: r_201, f_1: t_202, f_2: t_204, f_3: t_205, f_4: t_206, f_5: t_207, f_6: 0u8, f_7: 10000u32, f_8: t_208, f_9: t_209 };
t_211 = { let mut __t = t_196; let __v = t_210; __nm_push("strata.verification.lean.with_aggregates", &mut __t, __v); __t };
r_260 = Tstd_Tuple2_f0217e02 { f_0: t_166, f_1: t_211 };
} else {
let mut t_212: u8;
let mut r_259: Tstd_Tuple2_f0217e02;
t_212 = __nm_seq(&*{x_24}, &*{"tickets_open"});
if (t_212) != 0 {
let mut t_213: Arc<Vec<u64>>;
let mut t_214: Arc<Vec<Tstrata_types_AggregateDef>>;
let mut t_215: Tstrata_types_Result_3fb97f13;
let mut r_219: Tstrata_types_AggregateId;
let mut t_220: Tstrata_types_AggregateKind;
let mut t_221: Tstd_Option_e67dac91;
let mut t_222: Tstd_Option_e67dac91;
let mut t_223: Tstd_Option_e67dac91;
let mut t_224: Tstd_Option_e029f5cd;
let mut t_225: Tstd_Option_d2b846bf;
let mut t_226: Tstd_Option_2ff8609c;
let mut t_227: Tstrata_types_AggregateDef;
let mut t_228: Arc<Vec<Tstrata_types_AggregateDef>>;
let mut t_229: Tstrata_types_Result_3fb97f13;
let mut r_233: Tstrata_types_AggregateId;
let mut t_234: Tstrata_types_AggregateKind;
let mut t_235: Tstrata_types_FieldId;
let mut t_236: Tstd_Option_e67dac91;
let mut t_237: Tstd_Option_e67dac91;
let mut t_238: Tstd_Option_e67dac91;
let mut t_239: Tstd_Option_e029f5cd;
let mut t_240: Tstd_Option_d2b846bf;
let mut t_241: Tstd_Option_2ff8609c;
let mut t_242: Tstrata_types_AggregateDef;
let mut t_243: Arc<Vec<Tstrata_types_AggregateDef>>;
let mut t_244: Tstrata_types_Result_3fb97f13;
let mut r_248: Tstrata_types_AggregateId;
let mut t_249: Tstrata_types_AggregateKind;
let mut t_250: Tstrata_types_FieldId;
let mut t_251: Tstd_Option_e67dac91;
let mut t_252: Tstd_Option_e67dac91;
let mut t_253: Tstd_Option_e67dac91;
let mut t_254: Tstd_Option_e029f5cd;
let mut t_255: Tstd_Option_d2b846bf;
let mut t_256: Tstd_Option_2ff8609c;
let mut t_257: Tstrata_types_AggregateDef;
let mut t_258: Arc<Vec<Tstrata_types_AggregateDef>>;
t_213 = k_strata_verification_lean_with_aggregates_65473b46_k506111ad();
t_214 = k_strata_verification_lean_with_aggregates_65473b46_ka7d0a070();
t_215 = k_strata_kernel_model_AggregateId_new_d11471d3(__nm_t991a18b1bd070677());
{ let __nm_s = t_215;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3fb97f13::C0(__f0) => {
let mut v_216: Tstrata_types_AggregateId;
v_216 = __f0;
r_219 = v_216;
}
__nm_Tstrata_types_Result_3fb97f13::C1(__f0) => {
let mut r_218: Tstrata_types_AggregateId;
__nm_fail("strata.verification.lean.with_aggregates", &*{"fixture identifiers are valid"});
r_219 = r_218;
}
_ => {
__nm_trap();
}
}
}
t_220 = __nm_ca6ced5531917543d();
t_221 = __nm_c7d08040f59e2978b();
t_222 = __nm_c7d08040f59e2978b();
t_223 = __nm_c7d08040f59e2978b();
t_224 = __nm_c7b2276ccfbf317bf();
t_225 = __nm_c5345d20e97004160();
t_226 = __nm_c25ed20748078e4a5();
t_227 = Tstrata_types_AggregateDef { f_0: r_219, f_1: t_220, f_2: t_221, f_3: t_222, f_4: t_223, f_5: t_224, f_6: 0u8, f_7: 10000u32, f_8: t_225, f_9: t_226 };
t_228 = { let mut __t = t_214; let __v = t_227; __nm_push("strata.verification.lean.with_aggregates", &mut __t, __v); __t };
t_229 = k_strata_kernel_model_AggregateId_new_d11471d3(__nm_t694da3eec9f47b08());
{ let __nm_s = t_229;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3fb97f13::C0(__f0) => {
let mut v_230: Tstrata_types_AggregateId;
v_230 = __f0;
r_233 = v_230;
}
__nm_Tstrata_types_Result_3fb97f13::C1(__f0) => {
let mut r_232: Tstrata_types_AggregateId;
__nm_fail("strata.verification.lean.with_aggregates", &*{"fixture identifiers are valid"});
r_233 = r_232;
}
_ => {
__nm_trap();
}
}
}
t_234 = __nm_c68a0f66f1af65e40();
t_235 = k_strata_verification_lean_field_id_86ce08b0(2u64);
t_236 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(t_235)) };
t_237 = __nm_c7d08040f59e2978b();
t_238 = __nm_c7d08040f59e2978b();
t_239 = __nm_c7b2276ccfbf317bf();
t_240 = __nm_c5345d20e97004160();
t_241 = __nm_c25ed20748078e4a5();
t_242 = Tstrata_types_AggregateDef { f_0: r_233, f_1: t_234, f_2: t_236, f_3: t_237, f_4: t_238, f_5: t_239, f_6: 0u8, f_7: 10000u32, f_8: t_240, f_9: t_241 };
t_243 = { let mut __t = t_228; let __v = t_242; __nm_push("strata.verification.lean.with_aggregates", &mut __t, __v); __t };
t_244 = k_strata_kernel_model_AggregateId_new_d11471d3(__nm_te2cf18021b64cf43());
{ let __nm_s = t_244;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3fb97f13::C0(__f0) => {
let mut v_245: Tstrata_types_AggregateId;
v_245 = __f0;
r_248 = v_245;
}
__nm_Tstrata_types_Result_3fb97f13::C1(__f0) => {
let mut r_247: Tstrata_types_AggregateId;
__nm_fail("strata.verification.lean.with_aggregates", &*{"fixture identifiers are valid"});
r_248 = r_247;
}
_ => {
__nm_trap();
}
}
}
t_249 = __nm_c1b809acdb377caad();
t_250 = k_strata_verification_lean_field_id_86ce08b0(3u64);
t_251 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(t_250)) };
t_252 = __nm_c7d08040f59e2978b();
t_253 = __nm_c7d08040f59e2978b();
t_254 = __nm_c7b2276ccfbf317bf();
t_255 = __nm_c5345d20e97004160();
t_256 = __nm_c25ed20748078e4a5();
t_257 = Tstrata_types_AggregateDef { f_0: r_248, f_1: t_249, f_2: t_251, f_3: t_252, f_4: t_253, f_5: t_254, f_6: 0u8, f_7: 10000u32, f_8: t_255, f_9: t_256 };
t_258 = { let mut __t = t_243; let __v = t_257; __nm_push("strata.verification.lean.with_aggregates", &mut __t, __v); __t };
r_259 = Tstd_Tuple2_f0217e02 { f_0: t_213, f_1: t_258 };
} else {
r_259 = k_strata_verification_lean_with_aggregates_65473b46_k605a94be();
}
r_260 = r_259;
}
r_261 = r_260;
return r_261;
}

pub fn k_strata_verification_lean_with_aggregates_65473b46_o3(mut r_262: Tstd_Tuple2_f0217e02) -> Tstd_Option_a1c65d1b {
let mut t_271: Arc<dyn Fn(u64) -> Tstrata_types_FieldId>;
let mut t_272: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_273: u64;
let mut t_274: u64;
let mut r_276: Tstd_Option_a1c65d1b;
t_271 = { (Arc::new(move |_a0: u64| -> Tstrata_types_FieldId { k_strata_verification_lean_with_aggregates_65473b46_l_270(_a0) }) as Arc<dyn Fn(u64) -> Tstrata_types_FieldId>) };
t_272 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
t_273 = 0u64;
t_274 = (r_262.f_0.len() as u64);
'l_L_275: loop {
__nm_tick("strata.verification.lean.with_aggregates");
if ((((t_273) >= (t_274)) as u8)) != 0 {
break 'l_L_275;
} else {
}
{ let __v = (&*(t_271.clone()))(r_262.f_0[__nm_ix(t_273)].clone()); __nm_push("strata.verification.lean.with_aggregates", &mut t_272, __v); }
t_273 = (t_273).wrapping_add(1u64);
}
r_276 = Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C1(t_272)) };
return r_276;
}

pub fn k_strata_verification_lean_write_full_scen_330aa8b4_u(mut a0: u64, mut a1: Big, mut a2: Arc<String>) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut x_3: Arc<String>;
let mut t_4: u64;
let mut t_5: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_6: Arc<String>;
let mut t_8: u64;
let mut t_9: u64;
t_0 = __nm_cat(a2, &*{"scenario f"});
t_1 = __nm_bdec(a1.clone());
t_2 = __nm_cat(t_0, &*{t_1});
x_3 = __nm_cat(t_2, &*{"\u{a}"});
t_4 = k_strata_verification_lean_diff_case_seed_50d1adf0_u(a0, a1);
t_5 = k_strata_verification_lean_diff_generate_r_2e4fd7f1(t_4);
t_6 = x_3;
t_8 = 0u64;
t_9 = (t_5.len() as u64);
'l_L_10: loop {
__nm_tick("strata.verification.lean.write_full_scenario");
let mut t_7: Tstrata_verification_lean_diff_Op;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = t_5[__nm_ix(t_8)].clone();
t_11 = k_strata_verification_lean_diff_Op_render_34bbe9e0(t_7);
t_12 = __nm_cat(t_6, &*{t_11});
t_6 = __nm_cat(t_12, &*{"\u{a}"});
t_8 = (t_8).wrapping_add(1u64);
}
return __nm_cat(t_6, &*{"end\u{a}"});
}

pub fn k_strata_verification_lean_write_scenario_08f568bd_u(mut a0: Tstrata_verification_lean_Lcg, mut a1: Big, mut a2: Arc<String>) -> Tstd_Tuple2_6d9f6a0b {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut x_3: Arc<String>;
let mut t_4: Tstd_Tuple2_4d246892;
let mut t_5: Big;
let mut t_6: Big;
let mut x_7: Big;
let mut t_8: Big;
let mut t_9: Arc<Vec<Big>>;
let mut t_10: Tstd_Tuple2_6d9f6a0b;
let mut t_11: Tstd_Tuple2_6d9f6a0b;
let mut t_13: u64;
let mut t_14: u64;
let mut t_110: Arc<String>;
t_0 = __nm_cat(a2, &*{"scenario s"});
t_1 = __nm_bdec(a1);
t_2 = __nm_cat(t_0, &*{t_1});
x_3 = __nm_cat(t_2, &*{"\u{a}"});
t_4 = k_strata_verification_lean_Lcg_below_48a167a6_u(a0, 16u64);
t_5 = Big::S(10i64);
t_6 = __nm_bofu(((t_4.f_0) as u128));
x_7 = __nm_badd(t_5, t_6);
t_8 = Big::S(0i64);
t_9 = k_std_array_range_b5e8a0dd_u(t_8, x_7);
t_10 = Tstd_Tuple2_6d9f6a0b { f_0: t_4.f_1, f_1: x_3 };
t_11 = t_10;
t_13 = 0u64;
t_14 = (t_9.len() as u64);
'l_L_15: loop {
__nm_tick("strata.verification.lean.write_scenario");
let mut t_12: Big;
let mut t_16: Tstd_Tuple2_4d246892;
let mut t_17: u8;
let mut r_22: Big;
let mut x_23: Big;
let mut t_24: Big;
let mut t_25: u8;
let mut r_26: Big;
let mut x_27: Big;
let mut t_28: Tstd_Tuple2_4d246892;
let mut t_29: u8;
let mut r_50: Big;
let mut x_51: Big;
let mut t_52: Tstd_Tuple2_4d246892;
let mut t_53: u8;
let mut t_54: u8;
let mut t_55: u8;
let mut r_93: Tstd_Tuple2_66af64d6;
let mut x_94: u8;
let mut r_99: Tstd_Tuple2_3c389b07;
let mut t_100: Arc<String>;
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: Arc<String>;
let mut t_104: Arc<String>;
let mut t_105: Arc<String>;
let mut t_106: Arc<String>;
let mut x_107: Arc<String>;
let mut t_108: Arc<String>;
let mut t_109: Arc<String>;
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
t_12 = t_9[__nm_ix(t_13)].clone();
t_16 = k_strata_verification_lean_Lcg_below_48a167a6_u(t_11.f_0, 12u64);
t_17 = (((t_16.f_0.clone()) == (0u64)) as u8);
if (t_17) != 0 {
r_22 = Big::S(3i64);
} else {
let mut t_18: u8;
let mut t_19: u8;
let mut t_20: u8;
let mut r_21: Big;
t_18 = (((1u64) <= (t_16.f_0.clone())) as u8);
t_19 = (((t_16.f_0) <= (2u64)) as u8);
t_20 = ((t_18) & (t_19));
if (t_20) != 0 {
r_21 = Big::S(2i64);
} else {
r_21 = Big::S(1i64);
}
r_22 = r_21;
}
x_23 = r_22;
t_24 = Big::S(2i64);
t_25 = __nm_beq(x_23.clone(), t_24);
if (t_25) != 0 {
r_26 = Big::S(200i64);
} else {
r_26 = Big::S(100i64);
}
x_27 = r_26;
t_28 = k_strata_verification_lean_Lcg_below_48a167a6_u(t_16.f_1, 14u64);
t_29 = (((t_28.f_0.clone()) == (0u64)) as u8);
if (t_29) != 0 {
r_50 = Big::S(999i64);
} else {
r_50 = k_strata_verification_lean_write_scenario_08f568bd_u_o0(t_28.clone(), x_27.clone());
}
x_51 = r_50;
t_52 = k_strata_verification_lean_Lcg_below_48a167a6_u(t_28.f_1, 20u64);
t_53 = { let _ = t_52.f_0.clone(); 1u8 };
t_54 = (((t_52.f_0.clone()) <= (7u64)) as u8);
t_55 = ((t_53) & (t_54));
if (t_55) != 0 {
let mut t_56: Tstd_Tuple2_66af64d6;
let mut t_57: Arc<String>;
t_56 = k_strata_verification_lean_field_tokens_0bd5f7df(t_52.f_1);
t_57 = __nm_cat(__nm_tc4eae0b6fff69c0e(), &*{t_56.f_0});
r_93 = Tstd_Tuple2_66af64d6 { f_0: t_57, f_1: t_56.f_1 };
} else {
r_93 = k_strata_verification_lean_write_scenario_08f568bd_u_o1(t_52);
}
x_94 = k_std_str_starts_with_27c40306_u(r_93.f_0.clone(), __nm_t37b48b5859c8b917());
if (x_94) != 0 {
let mut t_95: Tstd_Tuple2_4d246892;
let mut t_96: u8;
let mut t_97: u8;
let mut r_98: Big;
t_95 = k_strata_verification_lean_Lcg_below_48a167a6_u(r_93.f_1, 4u64);
t_96 = (((t_95.f_0) == (0u64)) as u8);
t_97 = ((t_96) ^ (1u8));
if (t_97) != 0 {
r_98 = x_27;
} else {
r_98 = x_51;
}
r_99 = Tstd_Tuple2_3c389b07 { f_0: r_98, f_1: t_95.f_1 };
} else {
r_99 = Tstd_Tuple2_3c389b07 { f_0: x_51, f_1: r_93.f_1 };
}
t_100 = __nm_bdec(x_23);
t_101 = __nm_cat(__nm_t4177df8073be3de0(), &*{t_100});
t_102 = __nm_cat(t_101, &*{" "});
t_103 = __nm_bdec(r_99.f_0);
t_104 = __nm_cat(t_102, &*{t_103});
t_105 = __nm_cat(t_104, &*{" "});
t_106 = __nm_cat(t_105, &*{r_93.f_0});
x_107 = k_std_str_trim_end_108f2c27(t_106);
t_108 = __nm_cat(t_11.f_1, &*{x_107});
t_109 = __nm_cat(t_108, &*{"\u{a}"});
t_11 = Tstd_Tuple2_6d9f6a0b { f_0: r_99.f_1, f_1: t_109 };
t_13 = (t_13).wrapping_add(1u64);
}
t_110 = __nm_cat(t_11.f_1, &*{"end\u{a}"});
return Tstd_Tuple2_6d9f6a0b { f_0: t_11.f_0, f_1: t_110 };
}

pub fn k_strata_verification_lean_write_scenario_08f568bd_u_o0(mut t_28: Tstd_Tuple2_4d246892, mut x_27: Big) -> Big {
let mut t_30: u8;
let mut r_49: Big;
let mut r_50: Big;
t_30 = (((t_28.f_0.clone()) == (1u64)) as u8);
if (t_30) != 0 {
let mut t_31: Big;
let mut t_32: u8;
let mut r_33: Big;
t_31 = Big::S(100i64);
t_32 = __nm_beq(x_27, t_31);
if (t_32) != 0 {
r_33 = Big::S(201i64);
} else {
r_33 = Big::S(101i64);
}
r_49 = r_33;
} else {
let mut t_34: u8;
let mut t_35: u8;
let mut t_36: u8;
let mut r_48: Big;
t_34 = (((2u64) <= (t_28.f_0.clone())) as u8);
t_35 = (((t_28.f_0.clone()) <= (3u64)) as u8);
t_36 = ((t_34) & (t_35));
if (t_36) != 0 {
r_48 = x_27;
} else {
let mut t_37: u8;
let mut t_38: u8;
let mut t_39: u8;
let mut r_47: Big;
t_37 = (((4u64) <= (t_28.f_0.clone())) as u8);
t_38 = (((t_28.f_0.clone()) <= (5u64)) as u8);
t_39 = ((t_37) & (t_38));
if (t_39) != 0 {
let mut t_40: Big;
t_40 = Big::S(1i64);
r_47 = __nm_badd(x_27, t_40);
} else {
let mut t_41: u8;
let mut t_42: u8;
let mut t_43: u8;
let mut r_46: Big;
t_41 = (((6u64) <= (t_28.f_0.clone())) as u8);
t_42 = (((t_28.f_0) <= (9u64)) as u8);
t_43 = ((t_41) & (t_42));
if (t_43) != 0 {
let mut t_44: Big;
t_44 = Big::S(2i64);
r_46 = __nm_badd(x_27, t_44);
} else {
let mut t_45: Big;
t_45 = Big::S(3i64);
r_46 = __nm_badd(x_27, t_45);
}
r_47 = r_46;
}
r_48 = r_47;
}
r_49 = r_48;
}
r_50 = r_49;
return r_50;
}

pub fn k_strata_verification_lean_write_scenario_08f568bd_u_o1(mut t_52: Tstd_Tuple2_4d246892) -> Tstd_Tuple2_66af64d6 {
let mut t_58: u8;
let mut t_59: u8;
let mut t_60: u8;
let mut r_92: Tstd_Tuple2_66af64d6;
let mut r_93: Tstd_Tuple2_66af64d6;
t_58 = (((8u64) <= (t_52.f_0.clone())) as u8);
t_59 = (((t_52.f_0.clone()) <= (13u64)) as u8);
t_60 = ((t_58) & (t_59));
if (t_60) != 0 {
let mut t_61: Tstd_Tuple2_4d246892;
let mut t_62: Tstd_Tuple2_66af64d6;
let mut t_63: u64;
let mut t_64: Big;
let mut t_65: Arc<String>;
let mut t_66: Arc<String>;
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
t_61 = k_strata_verification_lean_Lcg_below_48a167a6_u(t_52.f_1, 6u64);
t_62 = k_strata_verification_lean_field_tokens_0bd5f7df(t_61.f_1);
t_63 = (1u64).wrapping_add(t_61.f_0);
t_64 = __nm_bofu(((t_63) as u128));
t_65 = __nm_bdec(t_64);
t_66 = __nm_cat(__nm_t030286941b398366(), &*{t_65});
t_67 = __nm_cat(t_66, &*{" "});
t_68 = __nm_cat(t_67, &*{t_62.f_0});
r_92 = Tstd_Tuple2_66af64d6 { f_0: t_68, f_1: t_62.f_1 };
} else {
let mut t_69: u8;
let mut t_70: u8;
let mut t_71: u8;
let mut r_91: Tstd_Tuple2_66af64d6;
t_69 = (((14u64) <= (t_52.f_0.clone())) as u8);
t_70 = (((t_52.f_0.clone()) <= (16u64)) as u8);
t_71 = ((t_69) & (t_70));
if (t_71) != 0 {
let mut t_72: Tstd_Tuple2_4d246892;
let mut t_73: u64;
let mut t_74: Big;
let mut t_75: Arc<String>;
let mut t_76: Arc<String>;
t_72 = k_strata_verification_lean_Lcg_below_48a167a6_u(t_52.f_1, 6u64);
t_73 = (1u64).wrapping_add(t_72.f_0);
t_74 = __nm_bofu(((t_73) as u128));
t_75 = __nm_bdec(t_74);
t_76 = __nm_cat(__nm_ta2691beb742345f0(), &*{t_75});
r_91 = Tstd_Tuple2_66af64d6 { f_0: t_76, f_1: t_72.f_1 };
} else {
let mut t_77: u8;
let mut r_90: Tstd_Tuple2_66af64d6;
t_77 = (((t_52.f_0) == (17u64)) as u8);
if (t_77) != 0 {
let mut t_78: Tstd_Tuple2_4d246892;
let mut t_79: u64;
let mut t_80: Big;
let mut t_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
t_78 = k_strata_verification_lean_Lcg_below_48a167a6_u(t_52.f_1, 3u64);
t_79 = (1u64).wrapping_add(t_78.f_0);
t_80 = __nm_bofu(((t_79) as u128));
t_81 = __nm_bdec(t_80);
t_82 = __nm_cat(__nm_t002b62fcdafab45b(), &*{t_81});
t_83 = __nm_cat(t_82, &*{" strict"});
r_90 = Tstd_Tuple2_66af64d6 { f_0: t_83, f_1: t_78.f_1 };
} else {
let mut t_84: Tstd_Tuple2_4d246892;
let mut t_85: u64;
let mut t_86: Big;
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
t_84 = k_strata_verification_lean_Lcg_below_48a167a6_u(t_52.f_1, 3u64);
t_85 = (1u64).wrapping_add(t_84.f_0);
t_86 = __nm_bofu(((t_85) as u128));
t_87 = __nm_bdec(t_86);
t_88 = __nm_cat(__nm_t002b62fcdafab45b(), &*{t_87});
t_89 = __nm_cat(t_88, &*{" lax"});
r_90 = Tstd_Tuple2_66af64d6 { f_0: t_89, f_1: t_84.f_1 };
}
r_91 = r_90;
}
r_92 = r_91;
}
r_93 = r_92;
return r_93;
}

struct __nm_Ks {
__nm_c01f06a80c7df4636: std::cell::RefCell<Option<Tstrata_types_OnDelete>>,
__nm_c0310264e99d91913: std::cell::RefCell<Option<Tstrata_types_SettingLevel>>,
__nm_c034dd81fc0ce8f0a: std::cell::RefCell<Option<Tstd_Option_19a690c6>>,
__nm_c04b7aa6365dbd676: std::cell::RefCell<Option<Tstd_Option_7689685b>>,
__nm_c053eefea213274eb: std::cell::RefCell<Option<Tstrata_types_Value>>,
__nm_c079952335442a15b: std::cell::RefCell<Option<Tstrata_types_CmpOp>>,
__nm_c088cc12bc31cacb4: std::cell::RefCell<Option<Tstrata_types_AutomationState>>,
__nm_c0c70941ebc9111a9: std::cell::RefCell<Option<Tstd_Option_256324a5>>,
__nm_c17caf4bfbb899dae: std::cell::RefCell<Option<Tstrata_types_FieldType>>,
__nm_c18ad046b1c35570a: std::cell::RefCell<Option<Tstrata_types_LedgerPeriod>>,
__nm_c1b809acdb377caad: std::cell::RefCell<Option<Tstrata_types_AggregateKind>>,
__nm_c1cb97e7aea4839a7: std::cell::RefCell<Option<Tstd_Option_28e54c83>>,
__nm_c1fc3093bbf8bbf02: std::cell::RefCell<Option<Tstd_Option_b2614e51>>,
__nm_c2325485237902844: std::cell::RefCell<Option<Tstd_Option_04403683>>,
__nm_c239b28cdd2cf68a0: std::cell::RefCell<Option<Tstd_Option_fa0a2375>>,
__nm_c23da749e11f1c0d4: std::cell::RefCell<Option<Tstrata_types_SettingLevel>>,
__nm_c25ed20748078e4a5: std::cell::RefCell<Option<Tstd_Option_2ff8609c>>,
__nm_c27b418a23f25aac2: std::cell::RefCell<Option<Tstrata_types_Resource>>,
__nm_c2986d3af662507f1: std::cell::RefCell<Option<Tstrata_types_SettingLevel>>,
__nm_c3009ab5c1d86c946: std::cell::RefCell<Option<Tstrata_types_Scope>>,
__nm_c34e51c2a2ce15b84: std::cell::RefCell<Option<Tstrata_types_AggregateKind>>,
__nm_c37854f3762555568: std::cell::RefCell<Option<Tstrata_types_Action>>,
__nm_c39be7b67c33bbd00: std::cell::RefCell<Option<Tstrata_types_CmpOp>>,
__nm_c47aed6b0e14f986c: std::cell::RefCell<Option<Tstd_Option_a1c65d1b>>,
__nm_c48fc97941fbd1c29: std::cell::RefCell<Option<Tstrata_types_AggregateKind>>,
__nm_c4d585f84faff0289: std::cell::RefCell<Option<Tstrata_types_CmpOp>>,
__nm_c4dc67e8346867aff: std::cell::RefCell<Option<Tstrata_types_CmpOp>>,
__nm_c5345d20e97004160: std::cell::RefCell<Option<Tstd_Option_d2b846bf>>,
__nm_c538cb636b2cb926f: std::cell::RefCell<Option<Tstrata_types_FieldType>>,
__nm_c55222d24c48abbd7: std::cell::RefCell<Option<Tstd_Option_eb5e3c8e>>,
__nm_c5e63f3db2ecfa848: std::cell::RefCell<Option<Tstd_Option_0a901e80>>,
__nm_c68a0f66f1af65e40: std::cell::RefCell<Option<Tstrata_types_AggregateKind>>,
__nm_c6981a0a424094c46: std::cell::RefCell<Option<Tstd_Option_94b86190>>,
__nm_c70108f0f55c15855: std::cell::RefCell<Option<Tstrata_verification_lean_Generator>>,
__nm_c759e092d0fd62cce: std::cell::RefCell<Option<Tstrata_types_Scope>>,
__nm_c77900374458a0d90: std::cell::RefCell<Option<Tstrata_types_Principal>>,
__nm_c7b2276ccfbf317bf: std::cell::RefCell<Option<Tstd_Option_e029f5cd>>,
__nm_c7d08040f59e2978b: std::cell::RefCell<Option<Tstd_Option_e67dac91>>,
__nm_c7dfe9fc74b798697: std::cell::RefCell<Option<Tstrata_types_ExistingData>>,
__nm_c80391f55008301ea: std::cell::RefCell<Option<Tstd_Option_dc91a3d8>>,
__nm_c8980303cc5222626: std::cell::RefCell<Option<Tstrata_types_Expr>>,
__nm_c8d067e32915063b8: std::cell::RefCell<Option<Tstrata_types_Action>>,
__nm_c8d5ad45241275453: std::cell::RefCell<Option<Tstd_Option_1397fb54>>,
__nm_c901a544a98bfa5b2: std::cell::RefCell<Option<Tstd_Option_aee9d329>>,
__nm_c9366d91ae77ec9d3: std::cell::RefCell<Option<Tstrata_types_TenantOperationPostingOwner>>,
__nm_c948c4bcc47824dab: std::cell::RefCell<Option<Tstrata_types_CmpOp>>,
__nm_c96f629b3518b08f7: std::cell::RefCell<Option<Tstrata_types_FieldType>>,
__nm_c9d6c6506b0844b39: std::cell::RefCell<Option<Tstrata_types_OnDelete>>,
__nm_ca6ced5531917543d: std::cell::RefCell<Option<Tstrata_types_AggregateKind>>,
__nm_ca78685c94f98e359: std::cell::RefCell<Option<Tstd_Option_be921c6a>>,
__nm_caca67c6be4e49b2d: std::cell::RefCell<Option<Tstd_Option_5db7c0d0>>,
__nm_cb4ac2cb344b8d942: std::cell::RefCell<Option<Tstd_Option_8bec8ae4>>,
__nm_cb871fc21db11017d: std::cell::RefCell<Option<Tstrata_types_AutomationStep>>,
__nm_cc43cd3152c0146d5: std::cell::RefCell<Option<Tstd_Option_9106fc70>>,
__nm_cc5c4fd67eee07975: std::cell::RefCell<Option<Tstd_Option_d492c3dc>>,
__nm_cc6906b13912e76c0: std::cell::RefCell<Option<Tstd_Option_3e83249f>>,
__nm_cc819b355bafe4504: std::cell::RefCell<Option<Tstd_Option_a74aeb0f>>,
__nm_cd46d4b78f3292d7b: std::cell::RefCell<Option<Tstd_Option_36a743c9>>,
__nm_cd7e907b0be59c8de: std::cell::RefCell<Option<Tstrata_types_Action>>,
__nm_cd8553772cad69445: std::cell::RefCell<Option<Tstrata_types_Action>>,
__nm_cd97ee056c543aca5: std::cell::RefCell<Option<Tstrata_types_CmpOp>>,
__nm_cdc2766b90a6f8085: std::cell::RefCell<Option<Tstd_Option_a1cfebd0>>,
__nm_cdda5b5c22cf363ca: std::cell::RefCell<Option<Tstd_Option_28ed1865>>,
__nm_cde4340c1c9893ec4: std::cell::RefCell<Option<Tstd_Option_3c059af0>>,
__nm_cde6acbc2004504bd: std::cell::RefCell<Option<Tstd_Option_34f1e213>>,
__nm_ce3e8b2ff318e336f: std::cell::RefCell<Option<Tstrata_types_Scope>>,
__nm_ce976b50b3a22bcf2: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
__nm_ceac958980ffa14fb: std::cell::RefCell<Option<Tstd_Option_b1f4c429>>,
__nm_cf14bdeac570b5fc6: std::cell::RefCell<Option<Tstd_Option_eb0c804e>>,
__nm_cf4f789ea8d153cdf: std::cell::RefCell<Option<Tstrata_types_Action>>,
__nm_cf519d1af75d0290e: std::cell::RefCell<Option<Tstd_Option_f2a84d40>>,
__nm_cf63642b0f68bb548: std::cell::RefCell<Option<Tstd_Option_b7a94a80>>,
__nm_cffe6c06d97d8f81a: std::cell::RefCell<Option<Tstd_Option_5fb31810>>,
__nm_t002b62fcdafab45b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t02b13dc1e5881542: std::cell::RefCell<Option<Arc<String>>>,
__nm_t030286941b398366: std::cell::RefCell<Option<Arc<String>>>,
__nm_t03b141f9774b6954: std::cell::RefCell<Option<Arc<String>>>,
__nm_t05f55679ca0d6844: std::cell::RefCell<Option<Arc<String>>>,
__nm_t06605643d53f72cf: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0a73befa42032dc5: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0ab91f08f8902b43: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0ba453fb4f263619: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0bf5b9fd8828040f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1040e350f8141b2e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t113a840865d0e16b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t12bffdeca6f64f57: std::cell::RefCell<Option<Arc<String>>>,
__nm_t13549109ccafa4b7: std::cell::RefCell<Option<Arc<String>>>,
__nm_t13965333e82ae881: std::cell::RefCell<Option<Arc<String>>>,
__nm_t14287665da71f13a: std::cell::RefCell<Option<Arc<String>>>,
__nm_t14729022aa1eab5c: std::cell::RefCell<Option<Arc<String>>>,
__nm_t147bb94a94d87089: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1817b288f513ba98: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1880b3ef7256e369: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1954ef3113ea3b3d: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1a93fad4f08a1429: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1c24ecb73f8d80ed: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1e960975f78a3cde: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1f0b60699ac94da9: std::cell::RefCell<Option<Arc<String>>>,
__nm_t214fb570cff5d0e6: std::cell::RefCell<Option<Arc<String>>>,
__nm_t22bc2d38bdf423ef: std::cell::RefCell<Option<Arc<String>>>,
__nm_t23aeb759f9047d7d: std::cell::RefCell<Option<Arc<String>>>,
__nm_t24279557c195b03d: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2553fbc59d76041a: std::cell::RefCell<Option<Arc<String>>>,
__nm_t26da801caf9890cc: std::cell::RefCell<Option<Arc<String>>>,
__nm_t28cbb20dd2e1ff5e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t299993cdaea2e697: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2c0ef169feb2ebad: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2ee4c7869b5d31cf: std::cell::RefCell<Option<Arc<String>>>,
__nm_t31c0f884b2fdd60b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3382ce5e18f64bbd: std::cell::RefCell<Option<Arc<String>>>,
__nm_t35e0454eb8f3fdb2: std::cell::RefCell<Option<Arc<String>>>,
__nm_t36f37641e708b880: std::cell::RefCell<Option<Arc<String>>>,
__nm_t370f94ec1a1f27dc: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3776096e9733584b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t37b48b5859c8b917: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3a3ddc5d4dfa944e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3b338e7e44621101: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3c1f038914510f37: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3d97559e61ef2769: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3f7e4ecaad55dada: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4056fd94d7f6cf7c: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4177df8073be3de0: std::cell::RefCell<Option<Arc<String>>>,
__nm_t447b9ec05daec6c5: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4989da3d3249b909: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4ab31efc01c87448: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4ea4c19663680420: std::cell::RefCell<Option<Arc<String>>>,
__nm_t528cd2a4d86701de: std::cell::RefCell<Option<Arc<String>>>,
__nm_t553781caa69fd303: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5564a603d484244a: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5a3ce65663129e8c: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5b62b5eafcfff35c: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5bff6b9d40f5f211: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5c243f4cb9605800: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5c5fc2964d52143f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5e8dab58c082b3c4: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5f677fd09bd76c2e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t61f4dc1201c5bf6a: std::cell::RefCell<Option<Arc<String>>>,
__nm_t65660eec8677b1d1: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6696d874fb3457cc: std::cell::RefCell<Option<Arc<String>>>,
__nm_t67ae41c9411397db: std::cell::RefCell<Option<Arc<String>>>,
__nm_t682d170b24b281e3: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6935ac8bfd3d1252: std::cell::RefCell<Option<Arc<String>>>,
__nm_t694da3eec9f47b08: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6d367c912c68a0d0: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6d5b0bdb24e976cf: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6dbb1c1ff12e4e3d: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6ddbb70841566b0d: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6ec7fc5bdffb5550: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6ed25f9b7e2c6282: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6fca3fcfeb33651f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t704c36c4b400a733: std::cell::RefCell<Option<Arc<String>>>,
__nm_t70f226179c37c83c: std::cell::RefCell<Option<Arc<String>>>,
__nm_t71b9607de76b4c15: std::cell::RefCell<Option<Arc<String>>>,
__nm_t75d72c7ff3132846: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7758d07ebeaabd8f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7861ebcff2407aaa: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7e34b1e596838f39: std::cell::RefCell<Option<Arc<String>>>,
__nm_t811a255016f864d9: std::cell::RefCell<Option<Arc<String>>>,
__nm_t818ad3f79d055f46: std::cell::RefCell<Option<Arc<String>>>,
__nm_t81aab85281e0c45f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t82c8d69397509a6d: std::cell::RefCell<Option<Arc<String>>>,
__nm_t834fb7c4605e7c78: std::cell::RefCell<Option<Arc<String>>>,
__nm_t847d8df606298ad5: std::cell::RefCell<Option<Arc<String>>>,
__nm_t87a21f0e3615b067: std::cell::RefCell<Option<Arc<String>>>,
__nm_t87d23f078216bf12: std::cell::RefCell<Option<Arc<String>>>,
__nm_t883e8f9f23dfeff9: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8afff1a16e00ec3f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8d45d006ee338695: std::cell::RefCell<Option<Arc<String>>>,
__nm_t90149bef31c0d345: std::cell::RefCell<Option<Arc<String>>>,
__nm_t917ab95b78409eea: std::cell::RefCell<Option<Arc<String>>>,
__nm_t92d9b4710aad37a0: std::cell::RefCell<Option<Arc<String>>>,
__nm_t934c7abc2d574053: std::cell::RefCell<Option<Arc<String>>>,
__nm_t93e776597f9b7f50: std::cell::RefCell<Option<Arc<String>>>,
__nm_t95d6d56e355de648: std::cell::RefCell<Option<Arc<String>>>,
__nm_t96f984919dbd5782: std::cell::RefCell<Option<Arc<String>>>,
__nm_t991a18b1bd070677: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9a42244ea1bed26b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9ae8178eff6624b1: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta03ff0155a78756a: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta248963b624926d0: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta2691beb742345f0: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta35ad4e41e2b06c8: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta3f0a213ee2113d8: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta3f27f105bc81e10: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta59d23c59408040f: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta5db6b756309302f: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta63494ca5844766b: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta6c2a2deb8aaf161: std::cell::RefCell<Option<Arc<String>>>,
__nm_tab4203478c07fc5f: std::cell::RefCell<Option<Arc<String>>>,
__nm_tab4233c747be8fd0: std::cell::RefCell<Option<Arc<String>>>,
__nm_tab7815f4d4c051fc: std::cell::RefCell<Option<Arc<String>>>,
__nm_tac9c631e85ff6ca5: std::cell::RefCell<Option<Arc<String>>>,
__nm_tad282f0b4f2f7b03: std::cell::RefCell<Option<Arc<String>>>,
__nm_tafde312da7477b95: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb025a87b0bca04d7: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb040ec5b025841b8: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb3567205c278791d: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb5586069e069a165: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb77236606967a284: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb9e8cc2f53a7ab86: std::cell::RefCell<Option<Arc<String>>>,
__nm_tba94b1b359ccb6de: std::cell::RefCell<Option<Arc<String>>>,
__nm_tbc83e418e3a2355c: std::cell::RefCell<Option<Arc<String>>>,
__nm_tbe188b75699b66be: std::cell::RefCell<Option<Arc<String>>>,
__nm_tbecfc129b6371560: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc0ed7d7d73755e10: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc1987f6d18812c79: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc296532dc3cd032d: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc4eae0b6fff69c0e: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc63e88ae08a9c426: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc9c3ce31c562eea8: std::cell::RefCell<Option<Arc<String>>>,
__nm_tca97b8cb9d38587d: std::cell::RefCell<Option<Arc<String>>>,
__nm_tcb6424f4d3eec902: std::cell::RefCell<Option<Arc<String>>>,
__nm_tcdd49f2a67f16501: std::cell::RefCell<Option<Arc<String>>>,
__nm_tce0661039c591c44: std::cell::RefCell<Option<Arc<String>>>,
__nm_td10c8d79ba2fadfd: std::cell::RefCell<Option<Arc<String>>>,
__nm_td3b58224656e682c: std::cell::RefCell<Option<Arc<String>>>,
__nm_td7ebccbcedf99647: std::cell::RefCell<Option<Arc<String>>>,
__nm_tda7d143d58bdd290: std::cell::RefCell<Option<Arc<String>>>,
__nm_tdabaa8b00257174e: std::cell::RefCell<Option<Arc<String>>>,
__nm_tdb427a8ec74a6466: std::cell::RefCell<Option<Arc<String>>>,
__nm_tdcfef6298b7f225e: std::cell::RefCell<Option<Arc<String>>>,
__nm_tddf1143f1c018b26: std::cell::RefCell<Option<Arc<String>>>,
__nm_tdf069093ee63cc87: std::cell::RefCell<Option<Arc<String>>>,
__nm_tdfed8482d604353c: std::cell::RefCell<Option<Arc<String>>>,
__nm_te07fafc7630b181e: std::cell::RefCell<Option<Arc<String>>>,
__nm_te2cf18021b64cf43: std::cell::RefCell<Option<Arc<String>>>,
__nm_te72f3d6b062fbe63: std::cell::RefCell<Option<Arc<String>>>,
__nm_tef6d21c95eb794ea: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf03b0a0b86661b3f: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf0b702e4ec57b661: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf19d1e4e1309eba8: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf296ace218467d95: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf3dd6ab676761f62: std::cell::RefCell<Option<Arc<String>>>,
__nm_tfc1a5e9ba2aa552d: std::cell::RefCell<Option<Arc<String>>>,
__nm_tff36f26fe0d22cf1: std::cell::RefCell<Option<Arc<String>>>,
k_strata_verification_lean_field_tokens_0bd5f7df_k39fe4f6d: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_verification_lean_field_tokens_0bd5f7df_k9fc2e7dd: std::cell::RefCell<Option<Arc<Vec<u64>>>>,
k_strata_verification_lean_field_type_374e3816_kcbd47d13: std::cell::RefCell<Option<Tstrata_types_FieldType>>,
k_strata_verification_lean_fixture_automat_5fd7ab3b_k1f40de96: std::cell::RefCell<Option<Arc<Vec<u64>>>>,
k_strata_verification_lean_fixture_automat_5fd7ab3b_k2a86a5be: std::cell::RefCell<Option<Arc<Vec<u64>>>>,
k_strata_verification_lean_fixture_automat_5fd7ab3b_k42605a99: std::cell::RefCell<Option<Arc<Vec<u64>>>>,
k_strata_verification_lean_fixture_automat_5fd7ab3b_k42cb0b66: std::cell::RefCell<Option<Tstd_Option_28e54c83>>,
k_strata_verification_lean_fixture_automat_5fd7ab3b_ka6dd2130: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_SchemaChange>>>>,
k_strata_verification_lean_fixture_automat_5fd7ab3b_kdab0de64: std::cell::RefCell<Option<Tstd_Option_28e54c83>>,
k_strata_verification_lean_fixture_automat_5fd7ab3b_kf2594173: std::cell::RefCell<Option<Tstd_Option_7689685b>>,
k_strata_verification_lean_fixture_ledger__ad27ffa4_k07f2c0fd: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_LedgerLimit>>>>,
k_strata_verification_lean_fixture_ledger__ad27ffa4_k1b6b44bd: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_6b78a7a0>>>>,
k_strata_verification_lean_fixture_ledger__ad27ffa4_k2ee68f9e: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_44ac1e82>>>>,
k_strata_verification_lean_fixture_ledger__ad27ffa4_k787730d7: std::cell::RefCell<Option<Tstd_Option_04403683>>,
k_strata_verification_lean_fixture_ledger__ad27ffa4_k7cde6129: std::cell::RefCell<Option<Tstd_Option_28ed1865>>,
k_strata_verification_lean_fixture_ledger__ad27ffa4_kdb708292: std::cell::RefCell<Option<Tstd_Option_04403683>>,
k_strata_verification_lean_fixture_operati_eb08e6cf_k07fec290: std::cell::RefCell<Option<Tstrata_types_Expr>>,
k_strata_verification_lean_fixture_operati_eb08e6cf_k13de899d: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_TenantOperationInput>>>>,
k_strata_verification_lean_fixture_operati_eb08e6cf_k2e3d0c92: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_a2ca5eaf>>>>,
k_strata_verification_lean_fixture_operati_eb08e6cf_k39633a0b: std::cell::RefCell<Option<Tstrata_types_Expr>>,
k_strata_verification_lean_fixture_operati_eb08e6cf_k5607bfc3: std::cell::RefCell<Option<Tstrata_types_Expr>>,
k_strata_verification_lean_fixture_operati_eb08e6cf_k60018fe3: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_TenantOperationCondition>>>>,
k_strata_verification_lean_fixture_operati_eb08e6cf_k64f640a3: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_RoleId>>>>,
k_strata_verification_lean_fixture_operati_eb08e6cf_kb91db22b: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_TenantOperationStep>>>>,
k_strata_verification_lean_fixture_operati_eb08e6cf_ke26aa742: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_SchemaChange>>>>,
k_strata_verification_lean_fixture_operati_eb08e6cf_ke8217ba4: std::cell::RefCell<Option<Tstrata_types_Expr>>,
k_strata_verification_lean_fixture_operati_eb08e6cf_kedbd3f1c: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_TenantOperationCondition>>>>,
k_strata_verification_lean_fixture_queries_ad53c6bc_k013eb318: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_verification_lean_fixture_queries_ad53c6bc_k0bb557b7: std::cell::RefCell<Option<Tstd_Option_28e54c83>>,
k_strata_verification_lean_fixture_queries_ad53c6bc_k10f08744: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_verification_lean_fixture_queries_ad53c6bc_k13a3ea41: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_OrderKey>>>>,
k_strata_verification_lean_fixture_queries_ad53c6bc_k1f0551f7: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_OrderKey>>>>,
k_strata_verification_lean_fixture_queries_ad53c6bc_k2954dd5b: std::cell::RefCell<Option<Tstd_Option_28e54c83>>,
k_strata_verification_lean_fixture_queries_ad53c6bc_k31a55bb2: std::cell::RefCell<Option<Tstd_Option_28e54c83>>,
k_strata_verification_lean_fixture_queries_ad53c6bc_k34bab357: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_OrderKey>>>>,
k_strata_verification_lean_fixture_queries_ad53c6bc_k4ad8aaf5: std::cell::RefCell<Option<Tstd_Option_28e54c83>>,
k_strata_verification_lean_fixture_queries_ad53c6bc_k512d0cc2: std::cell::RefCell<Option<Tstd_Option_28e54c83>>,
k_strata_verification_lean_fixture_queries_ad53c6bc_k5e59c168: std::cell::RefCell<Option<Tstd_Option_28e54c83>>,
k_strata_verification_lean_fixture_queries_ad53c6bc_k61c9259c: std::cell::RefCell<Option<Tstd_Option_28e54c83>>,
k_strata_verification_lean_fixture_queries_ad53c6bc_k6e3c409a: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_OrderKey>>>>,
k_strata_verification_lean_fixture_queries_ad53c6bc_k75bd5980: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_verification_lean_fixture_queries_ad53c6bc_k7c5b8df0: std::cell::RefCell<Option<Tstd_Option_28e54c83>>,
k_strata_verification_lean_fixture_queries_ad53c6bc_k83cd4e45: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_OrderKey>>>>,
k_strata_verification_lean_fixture_queries_ad53c6bc_k85decfc8: std::cell::RefCell<Option<Tstd_Option_28e54c83>>,
k_strata_verification_lean_fixture_queries_ad53c6bc_k8ed931a4: std::cell::RefCell<Option<Tstd_Option_28e54c83>>,
k_strata_verification_lean_fixture_queries_ad53c6bc_k9017f73b: std::cell::RefCell<Option<Tstd_Option_28e54c83>>,
k_strata_verification_lean_fixture_queries_ad53c6bc_k92cb0d8c: std::cell::RefCell<Option<Tstd_Option_28e54c83>>,
k_strata_verification_lean_fixture_queries_ad53c6bc_k9771436a: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_verification_lean_fixture_queries_ad53c6bc_k9a73d680: std::cell::RefCell<Option<Tstd_Option_28e54c83>>,
k_strata_verification_lean_fixture_queries_ad53c6bc_ka1a3d521: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_verification_lean_fixture_queries_ad53c6bc_ka2c51432: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_SchemaChange>>>>,
k_strata_verification_lean_fixture_queries_ad53c6bc_ka2d6d3a9: std::cell::RefCell<Option<Tstd_Option_28e54c83>>,
k_strata_verification_lean_fixture_queries_ad53c6bc_ka35b780f: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_OrderKey>>>>,
k_strata_verification_lean_fixture_queries_ad53c6bc_ka3ae68f5: std::cell::RefCell<Option<Tstd_Option_28e54c83>>,
k_strata_verification_lean_fixture_queries_ad53c6bc_ka8309f87: std::cell::RefCell<Option<Tstd_Option_28e54c83>>,
k_strata_verification_lean_fixture_queries_ad53c6bc_kab09f597: std::cell::RefCell<Option<Tstd_Option_28e54c83>>,
k_strata_verification_lean_fixture_queries_ad53c6bc_kaeb68e26: std::cell::RefCell<Option<Tstd_Option_e029f5cd>>,
k_strata_verification_lean_fixture_queries_ad53c6bc_kbb51a74e: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_verification_lean_fixture_queries_ad53c6bc_kcd42ed32: std::cell::RefCell<Option<Tstd_Option_e029f5cd>>,
k_strata_verification_lean_fixture_queries_ad53c6bc_kcdcfbe84: std::cell::RefCell<Option<Tstd_Option_28e54c83>>,
k_strata_verification_lean_fixture_queries_ad53c6bc_kdaee912c: std::cell::RefCell<Option<Tstd_Option_e029f5cd>>,
k_strata_verification_lean_fixture_queries_ad53c6bc_kdbaca51c: std::cell::RefCell<Option<Tstd_Option_28e54c83>>,
k_strata_verification_lean_fixture_queries_ad53c6bc_ke5019d33: std::cell::RefCell<Option<Tstd_Option_28e54c83>>,
k_strata_verification_lean_fixture_queries_ad53c6bc_kedd5525a: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_OrderKey>>>>,
k_strata_verification_lean_fixture_queries_ad53c6bc_kef7ac27a: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_verification_lean_fixture_queries_ad53c6bc_kf2909660: std::cell::RefCell<Option<Tstd_Option_28e54c83>>,
k_strata_verification_lean_fixture_queries_ad53c6bc_kf47bb42d: std::cell::RefCell<Option<Tstd_Option_28e54c83>>,
k_strata_verification_lean_fixture_queries_ad53c6bc_kfb0ee748: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_verification_lean_fixture_queries_ad53c6bc_kfe3d1772: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_verification_lean_fixture_setting_867683ad_k0200b540: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_SettingLevel>>>>,
k_strata_verification_lean_fixture_setting_867683ad_k07c131c2: std::cell::RefCell<Option<Tstd_Option_94b86190>>,
k_strata_verification_lean_fixture_setting_867683ad_k15bb561f: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_SettingLevel>>>>,
k_strata_verification_lean_fixture_setting_867683ad_k22b7df9a: std::cell::RefCell<Option<Tstd_Option_94b86190>>,
k_strata_verification_lean_fixture_setting_867683ad_k2fc8e8cc: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_SchemaChange>>>>,
k_strata_verification_lean_fixture_setting_867683ad_k4e12ec86: std::cell::RefCell<Option<Tstrata_types_Value>>,
k_strata_verification_lean_fixture_setting_867683ad_k6c167194: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_SettingLevel>>>>,
k_strata_verification_lean_fixture_setting_867683ad_kb9353cb7: std::cell::RefCell<Option<Tstrata_types_Value>>,
k_strata_verification_lean_fixture_setting_867683ad_kc1d8aca6: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_SettingLevel>>>>,
k_strata_verification_lean_fixture_setting_867683ad_kd128a0ae: std::cell::RefCell<Option<Tstd_Option_0a901e80>>,
k_strata_verification_lean_fixture_setting_867683ad_kd77c2332: std::cell::RefCell<Option<Tstrata_types_Value>>,
k_strata_verification_lean_fixture_setting_867683ad_kfb5fe420: std::cell::RefCell<Option<Tstrata_types_Value>>,
k_strata_verification_lean_fixture_trigger_dc61d067_u_k29561aa8: std::cell::RefCell<Option<Tstd_Option_eb5e3c8e>>,
k_strata_verification_lean_fixture_trigger_dc61d067_u_k8282d3e8: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_SchemaChange>>>>,
k_strata_verification_lean_fixture_trigger_dc61d067_u_ka99d75b8: std::cell::RefCell<Option<Tstd_Option_28e54c83>>,
k_strata_verification_lean_fixture_world_f5480239_k0896abb2: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Action>>>>,
k_strata_verification_lean_fixture_world_f5480239_k0bfff4d2: std::cell::RefCell<Option<Arc<Vec<u64>>>>,
k_strata_verification_lean_fixture_world_f5480239_k0fb82d35: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_FieldId>>>>,
k_strata_verification_lean_fixture_world_f5480239_k1074f34c: std::cell::RefCell<Option<Tstrata_types_PolicyId>>,
k_strata_verification_lean_fixture_world_f5480239_k187ab627: std::cell::RefCell<Option<Arc<Vec<u64>>>>,
k_strata_verification_lean_fixture_world_f5480239_k1e50d2d5: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Action>>>>,
k_strata_verification_lean_fixture_world_f5480239_k1fb6c7ea: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_SchemaChange>>>>,
k_strata_verification_lean_fixture_world_f5480239_k239e9de8: std::cell::RefCell<Option<Tstd_Option_28e54c83>>,
k_strata_verification_lean_fixture_world_f5480239_k3732ec6a: std::cell::RefCell<Option<Arc<Vec<u64>>>>,
k_strata_verification_lean_fixture_world_f5480239_k5a46e542: std::cell::RefCell<Option<Tstrata_types_PolicyId>>,
k_strata_verification_lean_fixture_world_f5480239_k6ee12985: std::cell::RefCell<Option<Tstrata_types_PolicyId>>,
k_strata_verification_lean_fixture_world_f5480239_k6f24f0a4: std::cell::RefCell<Option<Tstrata_types_PolicyId>>,
k_strata_verification_lean_fixture_world_f5480239_k6fa025e9: std::cell::RefCell<Option<Tstrata_types_PolicyId>>,
k_strata_verification_lean_fixture_world_f5480239_k771ade45: std::cell::RefCell<Option<Tstd_Option_28e54c83>>,
k_strata_verification_lean_fixture_world_f5480239_k7d9d5922: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Action>>>>,
k_strata_verification_lean_fixture_world_f5480239_k7e0c3aed: std::cell::RefCell<Option<Tstd_Tuple2_6c8374cd>>,
k_strata_verification_lean_fixture_world_f5480239_k83912288: std::cell::RefCell<Option<Tstrata_types_PolicyId>>,
k_strata_verification_lean_fixture_world_f5480239_k8977e958: std::cell::RefCell<Option<Tstd_Option_28e54c83>>,
k_strata_verification_lean_fixture_world_f5480239_k8b4a57c0: std::cell::RefCell<Option<Tstrata_types_RoleId>>,
k_strata_verification_lean_fixture_world_f5480239_k999ec1d7: std::cell::RefCell<Option<Tstrata_types_PolicyId>>,
k_strata_verification_lean_fixture_world_f5480239_ka706499d: std::cell::RefCell<Option<Arc<Vec<u64>>>>,
k_strata_verification_lean_fixture_world_f5480239_kade9eff7: std::cell::RefCell<Option<Tstrata_types_PolicyId>>,
k_strata_verification_lean_fixture_world_f5480239_kafc2e9a0: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_SchemaChange>>>>,
k_strata_verification_lean_fixture_world_f5480239_kb3933c78: std::cell::RefCell<Option<Tstrata_types_PolicyId>>,
k_strata_verification_lean_fixture_world_f5480239_kc1e94e05: std::cell::RefCell<Option<Tstrata_types_PolicyId>>,
k_strata_verification_lean_fixture_world_f5480239_kc7d06a58: std::cell::RefCell<Option<Arc<Vec<u64>>>>,
k_strata_verification_lean_fixture_world_f5480239_kd853ba7b: std::cell::RefCell<Option<Tstrata_types_RoleId>>,
k_strata_verification_lean_fixture_world_f5480239_kd9471f78: std::cell::RefCell<Option<Tstrata_types_RoleId>>,
k_strata_verification_lean_fixture_world_f5480239_kdb4d1c97: std::cell::RefCell<Option<Tstrata_types_PolicyId>>,
k_strata_verification_lean_fixture_world_f5480239_ke6efbd6b: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Action>>>>,
k_strata_verification_lean_fixture_world_f5480239_kf390ff83: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Action>>>>,
k_strata_verification_lean_fixture_world_f5480239_kf6ccf2df: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Permission>>>>,
k_strata_verification_lean_hand_written_ddfe6153_kb40e8c5d: std::cell::RefCell<Option<Arc<Vec<Big>>>>,
k_strata_verification_lean_item_constraint_644a3ded_k367d9868: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_SchemaChange>>>>,
k_strata_verification_lean_item_constraint_644a3ded_k394fa750: std::cell::RefCell<Option<Tstrata_types_Expr>>,
k_strata_verification_lean_item_constraint_644a3ded_k4fea1f03: std::cell::RefCell<Option<Tstrata_types_Expr>>,
k_strata_verification_lean_item_default_38cdd556_kcf105c67: std::cell::RefCell<Option<Tstd_Option_28e54c83>>,
k_strata_verification_lean_item_default_38cdd556_kf1ace13c: std::cell::RefCell<Option<Tstd_Option_28e54c83>>,
k_strata_verification_lean_item_read_d576ef0b_k2b1df333: std::cell::RefCell<Option<Tstd_Option_28e54c83>>,
k_strata_verification_lean_outcome_lines_1b0bc1d1_k746b7977: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_verification_lean_outcome_lines_1b0bc1d1_kcf281f6e: std::cell::RefCell<Option<Tstd_Tuple2_809a89e4>>,
k_strata_verification_lean_part_constraint_3cf9ee85_k11ff4a31: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_SchemaChange>>>>,
k_strata_verification_lean_part_constraint_3cf9ee85_kf8bac39b: std::cell::RefCell<Option<Tstrata_types_Expr>>,
k_strata_verification_lean_part_default_9b53acc9_k5d40b6bb: std::cell::RefCell<Option<Tstd_Option_28e54c83>>,
k_strata_verification_lean_part_read_cb5ed218_kfa70124a: std::cell::RefCell<Option<Tstd_Option_28e54c83>>,
k_strata_verification_lean_segment_ids_b0273b24_k890d62fa: std::cell::RefCell<Option<Tstrata_types_TenantId>>,
k_strata_verification_lean_segment_ids_b0273b24_kb7549d6d: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_SegmentId>>>>,
k_strata_verification_lean_segment_ids_b0273b24_ke0c343a0: std::cell::RefCell<Option<Tstrata_types_TenantId>>,
k_strata_verification_lean_segment_ids_b0273b24_kf766416d: std::cell::RefCell<Option<Tstrata_types_TenantId>>,
k_strata_verification_lean_segment_slot_13cefc47_k8ba32fa9: std::cell::RefCell<Option<Big>>,
k_strata_verification_lean_ticket_7ef6042d_k7cc8b8f5: std::cell::RefCell<Option<Tstrata_types_ObjectTypeId>>,
k_strata_verification_lean_ticket_default_891b2a8f_kf1d0b601: std::cell::RefCell<Option<Tstd_Option_28e54c83>>,
k_strata_verification_lean_ticket_read_f7fe26b5_k287499d0: std::cell::RefCell<Option<Tstd_Option_28e54c83>>,
k_strata_verification_lean_ticket_workflow_6507c30f_k1987aeb6: std::cell::RefCell<Option<Tstd_Option_28e54c83>>,
k_strata_verification_lean_ticket_workflow_6507c30f_k2f510c4b: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_verification_lean_ticket_workflow_6507c30f_k3dad259d: std::cell::RefCell<Option<Tstrata_types_Expr>>,
k_strata_verification_lean_ticket_workflow_6507c30f_k5a82a617: std::cell::RefCell<Option<Tstrata_types_Expr>>,
k_strata_verification_lean_ticket_workflow_6507c30f_k5d0c8308: std::cell::RefCell<Option<Tstrata_types_Expr>>,
k_strata_verification_lean_ticket_workflow_6507c30f_k787aeaf3: std::cell::RefCell<Option<Tstd_Option_28e54c83>>,
k_strata_verification_lean_ticket_workflow_6507c30f_k8cde6cba: std::cell::RefCell<Option<Tstrata_types_Expr>>,
k_strata_verification_lean_ticket_workflow_6507c30f_kc741de6a: std::cell::RefCell<Option<Tstrata_types_WorkflowTransition>>,
k_strata_verification_lean_ticket_workflow_6507c30f_kd6b55f44: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_WorkflowTransition>>>>,
k_strata_verification_lean_ticket_workflow_6507c30f_kde1bcf06: std::cell::RefCell<Option<Tstrata_types_WorkflowId>>,
k_strata_verification_lean_value_token_911cc50d_u_ke3e9352d: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_verification_lean_with_aggregates_65473b46_k3c70d0f4: std::cell::RefCell<Option<Tstd_Option_e029f5cd>>,
k_strata_verification_lean_with_aggregates_65473b46_k506111ad: std::cell::RefCell<Option<Arc<Vec<u64>>>>,
k_strata_verification_lean_with_aggregates_65473b46_k605a94be: std::cell::RefCell<Option<Tstd_Tuple2_f0217e02>>,
k_strata_verification_lean_with_aggregates_65473b46_k8b3dabff: std::cell::RefCell<Option<Arc<Vec<u64>>>>,
k_strata_verification_lean_with_aggregates_65473b46_ka7d0a070: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_AggregateDef>>>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_c01f06a80c7df4636: std::cell::RefCell::new(None), __nm_c0310264e99d91913: std::cell::RefCell::new(None), __nm_c034dd81fc0ce8f0a: std::cell::RefCell::new(None), __nm_c04b7aa6365dbd676: std::cell::RefCell::new(None), __nm_c053eefea213274eb: std::cell::RefCell::new(None), __nm_c079952335442a15b: std::cell::RefCell::new(None), __nm_c088cc12bc31cacb4: std::cell::RefCell::new(None), __nm_c0c70941ebc9111a9: std::cell::RefCell::new(None), __nm_c17caf4bfbb899dae: std::cell::RefCell::new(None), __nm_c18ad046b1c35570a: std::cell::RefCell::new(None), __nm_c1b809acdb377caad: std::cell::RefCell::new(None), __nm_c1cb97e7aea4839a7: std::cell::RefCell::new(None), __nm_c1fc3093bbf8bbf02: std::cell::RefCell::new(None), __nm_c2325485237902844: std::cell::RefCell::new(None), __nm_c239b28cdd2cf68a0: std::cell::RefCell::new(None), __nm_c23da749e11f1c0d4: std::cell::RefCell::new(None), __nm_c25ed20748078e4a5: std::cell::RefCell::new(None), __nm_c27b418a23f25aac2: std::cell::RefCell::new(None), __nm_c2986d3af662507f1: std::cell::RefCell::new(None), __nm_c3009ab5c1d86c946: std::cell::RefCell::new(None), __nm_c34e51c2a2ce15b84: std::cell::RefCell::new(None), __nm_c37854f3762555568: std::cell::RefCell::new(None), __nm_c39be7b67c33bbd00: std::cell::RefCell::new(None), __nm_c47aed6b0e14f986c: std::cell::RefCell::new(None), __nm_c48fc97941fbd1c29: std::cell::RefCell::new(None), __nm_c4d585f84faff0289: std::cell::RefCell::new(None), __nm_c4dc67e8346867aff: std::cell::RefCell::new(None), __nm_c5345d20e97004160: std::cell::RefCell::new(None), __nm_c538cb636b2cb926f: std::cell::RefCell::new(None), __nm_c55222d24c48abbd7: std::cell::RefCell::new(None), __nm_c5e63f3db2ecfa848: std::cell::RefCell::new(None), __nm_c68a0f66f1af65e40: std::cell::RefCell::new(None), __nm_c6981a0a424094c46: std::cell::RefCell::new(None), __nm_c70108f0f55c15855: std::cell::RefCell::new(None), __nm_c759e092d0fd62cce: std::cell::RefCell::new(None), __nm_c77900374458a0d90: std::cell::RefCell::new(None), __nm_c7b2276ccfbf317bf: std::cell::RefCell::new(None), __nm_c7d08040f59e2978b: std::cell::RefCell::new(None), __nm_c7dfe9fc74b798697: std::cell::RefCell::new(None), __nm_c80391f55008301ea: std::cell::RefCell::new(None), __nm_c8980303cc5222626: std::cell::RefCell::new(None), __nm_c8d067e32915063b8: std::cell::RefCell::new(None), __nm_c8d5ad45241275453: std::cell::RefCell::new(None), __nm_c901a544a98bfa5b2: std::cell::RefCell::new(None), __nm_c9366d91ae77ec9d3: std::cell::RefCell::new(None), __nm_c948c4bcc47824dab: std::cell::RefCell::new(None), __nm_c96f629b3518b08f7: std::cell::RefCell::new(None), __nm_c9d6c6506b0844b39: std::cell::RefCell::new(None), __nm_ca6ced5531917543d: std::cell::RefCell::new(None), __nm_ca78685c94f98e359: std::cell::RefCell::new(None), __nm_caca67c6be4e49b2d: std::cell::RefCell::new(None), __nm_cb4ac2cb344b8d942: std::cell::RefCell::new(None), __nm_cb871fc21db11017d: std::cell::RefCell::new(None), __nm_cc43cd3152c0146d5: std::cell::RefCell::new(None), __nm_cc5c4fd67eee07975: std::cell::RefCell::new(None), __nm_cc6906b13912e76c0: std::cell::RefCell::new(None), __nm_cc819b355bafe4504: std::cell::RefCell::new(None), __nm_cd46d4b78f3292d7b: std::cell::RefCell::new(None), __nm_cd7e907b0be59c8de: std::cell::RefCell::new(None), __nm_cd8553772cad69445: std::cell::RefCell::new(None), __nm_cd97ee056c543aca5: std::cell::RefCell::new(None), __nm_cdc2766b90a6f8085: std::cell::RefCell::new(None), __nm_cdda5b5c22cf363ca: std::cell::RefCell::new(None), __nm_cde4340c1c9893ec4: std::cell::RefCell::new(None), __nm_cde6acbc2004504bd: std::cell::RefCell::new(None), __nm_ce3e8b2ff318e336f: std::cell::RefCell::new(None), __nm_ce976b50b3a22bcf2: std::cell::RefCell::new(None), __nm_ceac958980ffa14fb: std::cell::RefCell::new(None), __nm_cf14bdeac570b5fc6: std::cell::RefCell::new(None), __nm_cf4f789ea8d153cdf: std::cell::RefCell::new(None), __nm_cf519d1af75d0290e: std::cell::RefCell::new(None), __nm_cf63642b0f68bb548: std::cell::RefCell::new(None), __nm_cffe6c06d97d8f81a: std::cell::RefCell::new(None), __nm_t002b62fcdafab45b: std::cell::RefCell::new(None), __nm_t02b13dc1e5881542: std::cell::RefCell::new(None), __nm_t030286941b398366: std::cell::RefCell::new(None), __nm_t03b141f9774b6954: std::cell::RefCell::new(None), __nm_t05f55679ca0d6844: std::cell::RefCell::new(None), __nm_t06605643d53f72cf: std::cell::RefCell::new(None), __nm_t0a73befa42032dc5: std::cell::RefCell::new(None), __nm_t0ab91f08f8902b43: std::cell::RefCell::new(None), __nm_t0ba453fb4f263619: std::cell::RefCell::new(None), __nm_t0bf5b9fd8828040f: std::cell::RefCell::new(None), __nm_t1040e350f8141b2e: std::cell::RefCell::new(None), __nm_t113a840865d0e16b: std::cell::RefCell::new(None), __nm_t12bffdeca6f64f57: std::cell::RefCell::new(None), __nm_t13549109ccafa4b7: std::cell::RefCell::new(None), __nm_t13965333e82ae881: std::cell::RefCell::new(None), __nm_t14287665da71f13a: std::cell::RefCell::new(None), __nm_t14729022aa1eab5c: std::cell::RefCell::new(None), __nm_t147bb94a94d87089: std::cell::RefCell::new(None), __nm_t1817b288f513ba98: std::cell::RefCell::new(None), __nm_t1880b3ef7256e369: std::cell::RefCell::new(None), __nm_t1954ef3113ea3b3d: std::cell::RefCell::new(None), __nm_t1a93fad4f08a1429: std::cell::RefCell::new(None), __nm_t1c24ecb73f8d80ed: std::cell::RefCell::new(None), __nm_t1e960975f78a3cde: std::cell::RefCell::new(None), __nm_t1f0b60699ac94da9: std::cell::RefCell::new(None), __nm_t214fb570cff5d0e6: std::cell::RefCell::new(None), __nm_t22bc2d38bdf423ef: std::cell::RefCell::new(None), __nm_t23aeb759f9047d7d: std::cell::RefCell::new(None), __nm_t24279557c195b03d: std::cell::RefCell::new(None), __nm_t2553fbc59d76041a: std::cell::RefCell::new(None), __nm_t26da801caf9890cc: std::cell::RefCell::new(None), __nm_t28cbb20dd2e1ff5e: std::cell::RefCell::new(None), __nm_t299993cdaea2e697: std::cell::RefCell::new(None), __nm_t2c0ef169feb2ebad: std::cell::RefCell::new(None), __nm_t2ee4c7869b5d31cf: std::cell::RefCell::new(None), __nm_t31c0f884b2fdd60b: std::cell::RefCell::new(None), __nm_t3382ce5e18f64bbd: std::cell::RefCell::new(None), __nm_t35e0454eb8f3fdb2: std::cell::RefCell::new(None), __nm_t36f37641e708b880: std::cell::RefCell::new(None), __nm_t370f94ec1a1f27dc: std::cell::RefCell::new(None), __nm_t3776096e9733584b: std::cell::RefCell::new(None), __nm_t37b48b5859c8b917: std::cell::RefCell::new(None), __nm_t3a3ddc5d4dfa944e: std::cell::RefCell::new(None), __nm_t3b338e7e44621101: std::cell::RefCell::new(None), __nm_t3c1f038914510f37: std::cell::RefCell::new(None), __nm_t3d97559e61ef2769: std::cell::RefCell::new(None), __nm_t3f7e4ecaad55dada: std::cell::RefCell::new(None), __nm_t4056fd94d7f6cf7c: std::cell::RefCell::new(None), __nm_t4177df8073be3de0: std::cell::RefCell::new(None), __nm_t447b9ec05daec6c5: std::cell::RefCell::new(None), __nm_t4989da3d3249b909: std::cell::RefCell::new(None), __nm_t4ab31efc01c87448: std::cell::RefCell::new(None), __nm_t4ea4c19663680420: std::cell::RefCell::new(None), __nm_t528cd2a4d86701de: std::cell::RefCell::new(None), __nm_t553781caa69fd303: std::cell::RefCell::new(None), __nm_t5564a603d484244a: std::cell::RefCell::new(None), __nm_t5a3ce65663129e8c: std::cell::RefCell::new(None), __nm_t5b62b5eafcfff35c: std::cell::RefCell::new(None), __nm_t5bff6b9d40f5f211: std::cell::RefCell::new(None), __nm_t5c243f4cb9605800: std::cell::RefCell::new(None), __nm_t5c5fc2964d52143f: std::cell::RefCell::new(None), __nm_t5e8dab58c082b3c4: std::cell::RefCell::new(None), __nm_t5f677fd09bd76c2e: std::cell::RefCell::new(None), __nm_t61f4dc1201c5bf6a: std::cell::RefCell::new(None), __nm_t65660eec8677b1d1: std::cell::RefCell::new(None), __nm_t6696d874fb3457cc: std::cell::RefCell::new(None), __nm_t67ae41c9411397db: std::cell::RefCell::new(None), __nm_t682d170b24b281e3: std::cell::RefCell::new(None), __nm_t6935ac8bfd3d1252: std::cell::RefCell::new(None), __nm_t694da3eec9f47b08: std::cell::RefCell::new(None), __nm_t6d367c912c68a0d0: std::cell::RefCell::new(None), __nm_t6d5b0bdb24e976cf: std::cell::RefCell::new(None), __nm_t6dbb1c1ff12e4e3d: std::cell::RefCell::new(None), __nm_t6ddbb70841566b0d: std::cell::RefCell::new(None), __nm_t6ec7fc5bdffb5550: std::cell::RefCell::new(None), __nm_t6ed25f9b7e2c6282: std::cell::RefCell::new(None), __nm_t6fca3fcfeb33651f: std::cell::RefCell::new(None), __nm_t704c36c4b400a733: std::cell::RefCell::new(None), __nm_t70f226179c37c83c: std::cell::RefCell::new(None), __nm_t71b9607de76b4c15: std::cell::RefCell::new(None), __nm_t75d72c7ff3132846: std::cell::RefCell::new(None), __nm_t7758d07ebeaabd8f: std::cell::RefCell::new(None), __nm_t7861ebcff2407aaa: std::cell::RefCell::new(None), __nm_t7e34b1e596838f39: std::cell::RefCell::new(None), __nm_t811a255016f864d9: std::cell::RefCell::new(None), __nm_t818ad3f79d055f46: std::cell::RefCell::new(None), __nm_t81aab85281e0c45f: std::cell::RefCell::new(None), __nm_t82c8d69397509a6d: std::cell::RefCell::new(None), __nm_t834fb7c4605e7c78: std::cell::RefCell::new(None), __nm_t847d8df606298ad5: std::cell::RefCell::new(None), __nm_t87a21f0e3615b067: std::cell::RefCell::new(None), __nm_t87d23f078216bf12: std::cell::RefCell::new(None), __nm_t883e8f9f23dfeff9: std::cell::RefCell::new(None), __nm_t8afff1a16e00ec3f: std::cell::RefCell::new(None), __nm_t8d45d006ee338695: std::cell::RefCell::new(None), __nm_t90149bef31c0d345: std::cell::RefCell::new(None), __nm_t917ab95b78409eea: std::cell::RefCell::new(None), __nm_t92d9b4710aad37a0: std::cell::RefCell::new(None), __nm_t934c7abc2d574053: std::cell::RefCell::new(None), __nm_t93e776597f9b7f50: std::cell::RefCell::new(None), __nm_t95d6d56e355de648: std::cell::RefCell::new(None), __nm_t96f984919dbd5782: std::cell::RefCell::new(None), __nm_t991a18b1bd070677: std::cell::RefCell::new(None), __nm_t9a42244ea1bed26b: std::cell::RefCell::new(None), __nm_t9ae8178eff6624b1: std::cell::RefCell::new(None), __nm_ta03ff0155a78756a: std::cell::RefCell::new(None), __nm_ta248963b624926d0: std::cell::RefCell::new(None), __nm_ta2691beb742345f0: std::cell::RefCell::new(None), __nm_ta35ad4e41e2b06c8: std::cell::RefCell::new(None), __nm_ta3f0a213ee2113d8: std::cell::RefCell::new(None), __nm_ta3f27f105bc81e10: std::cell::RefCell::new(None), __nm_ta59d23c59408040f: std::cell::RefCell::new(None), __nm_ta5db6b756309302f: std::cell::RefCell::new(None), __nm_ta63494ca5844766b: std::cell::RefCell::new(None), __nm_ta6c2a2deb8aaf161: std::cell::RefCell::new(None), __nm_tab4203478c07fc5f: std::cell::RefCell::new(None), __nm_tab4233c747be8fd0: std::cell::RefCell::new(None), __nm_tab7815f4d4c051fc: std::cell::RefCell::new(None), __nm_tac9c631e85ff6ca5: std::cell::RefCell::new(None), __nm_tad282f0b4f2f7b03: std::cell::RefCell::new(None), __nm_tafde312da7477b95: std::cell::RefCell::new(None), __nm_tb025a87b0bca04d7: std::cell::RefCell::new(None), __nm_tb040ec5b025841b8: std::cell::RefCell::new(None), __nm_tb3567205c278791d: std::cell::RefCell::new(None), __nm_tb5586069e069a165: std::cell::RefCell::new(None), __nm_tb77236606967a284: std::cell::RefCell::new(None), __nm_tb9e8cc2f53a7ab86: std::cell::RefCell::new(None), __nm_tba94b1b359ccb6de: std::cell::RefCell::new(None), __nm_tbc83e418e3a2355c: std::cell::RefCell::new(None), __nm_tbe188b75699b66be: std::cell::RefCell::new(None), __nm_tbecfc129b6371560: std::cell::RefCell::new(None), __nm_tc0ed7d7d73755e10: std::cell::RefCell::new(None), __nm_tc1987f6d18812c79: std::cell::RefCell::new(None), __nm_tc296532dc3cd032d: std::cell::RefCell::new(None), __nm_tc4eae0b6fff69c0e: std::cell::RefCell::new(None), __nm_tc63e88ae08a9c426: std::cell::RefCell::new(None), __nm_tc9c3ce31c562eea8: std::cell::RefCell::new(None), __nm_tca97b8cb9d38587d: std::cell::RefCell::new(None), __nm_tcb6424f4d3eec902: std::cell::RefCell::new(None), __nm_tcdd49f2a67f16501: std::cell::RefCell::new(None), __nm_tce0661039c591c44: std::cell::RefCell::new(None), __nm_td10c8d79ba2fadfd: std::cell::RefCell::new(None), __nm_td3b58224656e682c: std::cell::RefCell::new(None), __nm_td7ebccbcedf99647: std::cell::RefCell::new(None), __nm_tda7d143d58bdd290: std::cell::RefCell::new(None), __nm_tdabaa8b00257174e: std::cell::RefCell::new(None), __nm_tdb427a8ec74a6466: std::cell::RefCell::new(None), __nm_tdcfef6298b7f225e: std::cell::RefCell::new(None), __nm_tddf1143f1c018b26: std::cell::RefCell::new(None), __nm_tdf069093ee63cc87: std::cell::RefCell::new(None), __nm_tdfed8482d604353c: std::cell::RefCell::new(None), __nm_te07fafc7630b181e: std::cell::RefCell::new(None), __nm_te2cf18021b64cf43: std::cell::RefCell::new(None), __nm_te72f3d6b062fbe63: std::cell::RefCell::new(None), __nm_tef6d21c95eb794ea: std::cell::RefCell::new(None), __nm_tf03b0a0b86661b3f: std::cell::RefCell::new(None), __nm_tf0b702e4ec57b661: std::cell::RefCell::new(None), __nm_tf19d1e4e1309eba8: std::cell::RefCell::new(None), __nm_tf296ace218467d95: std::cell::RefCell::new(None), __nm_tf3dd6ab676761f62: std::cell::RefCell::new(None), __nm_tfc1a5e9ba2aa552d: std::cell::RefCell::new(None), __nm_tff36f26fe0d22cf1: std::cell::RefCell::new(None), k_strata_verification_lean_field_tokens_0bd5f7df_k39fe4f6d: std::cell::RefCell::new(None), k_strata_verification_lean_field_tokens_0bd5f7df_k9fc2e7dd: std::cell::RefCell::new(None), k_strata_verification_lean_field_type_374e3816_kcbd47d13: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_automat_5fd7ab3b_k1f40de96: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_automat_5fd7ab3b_k2a86a5be: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_automat_5fd7ab3b_k42605a99: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_automat_5fd7ab3b_k42cb0b66: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_automat_5fd7ab3b_ka6dd2130: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_automat_5fd7ab3b_kdab0de64: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_automat_5fd7ab3b_kf2594173: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_ledger__ad27ffa4_k07f2c0fd: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_ledger__ad27ffa4_k1b6b44bd: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_ledger__ad27ffa4_k2ee68f9e: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_ledger__ad27ffa4_k787730d7: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_ledger__ad27ffa4_k7cde6129: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_ledger__ad27ffa4_kdb708292: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_operati_eb08e6cf_k07fec290: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_operati_eb08e6cf_k13de899d: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_operati_eb08e6cf_k2e3d0c92: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_operati_eb08e6cf_k39633a0b: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_operati_eb08e6cf_k5607bfc3: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_operati_eb08e6cf_k60018fe3: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_operati_eb08e6cf_k64f640a3: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_operati_eb08e6cf_kb91db22b: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_operati_eb08e6cf_ke26aa742: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_operati_eb08e6cf_ke8217ba4: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_operati_eb08e6cf_kedbd3f1c: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_queries_ad53c6bc_k013eb318: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_queries_ad53c6bc_k0bb557b7: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_queries_ad53c6bc_k10f08744: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_queries_ad53c6bc_k13a3ea41: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_queries_ad53c6bc_k1f0551f7: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_queries_ad53c6bc_k2954dd5b: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_queries_ad53c6bc_k31a55bb2: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_queries_ad53c6bc_k34bab357: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_queries_ad53c6bc_k4ad8aaf5: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_queries_ad53c6bc_k512d0cc2: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_queries_ad53c6bc_k5e59c168: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_queries_ad53c6bc_k61c9259c: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_queries_ad53c6bc_k6e3c409a: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_queries_ad53c6bc_k75bd5980: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_queries_ad53c6bc_k7c5b8df0: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_queries_ad53c6bc_k83cd4e45: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_queries_ad53c6bc_k85decfc8: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_queries_ad53c6bc_k8ed931a4: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_queries_ad53c6bc_k9017f73b: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_queries_ad53c6bc_k92cb0d8c: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_queries_ad53c6bc_k9771436a: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_queries_ad53c6bc_k9a73d680: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_queries_ad53c6bc_ka1a3d521: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_queries_ad53c6bc_ka2c51432: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_queries_ad53c6bc_ka2d6d3a9: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_queries_ad53c6bc_ka35b780f: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_queries_ad53c6bc_ka3ae68f5: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_queries_ad53c6bc_ka8309f87: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_queries_ad53c6bc_kab09f597: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_queries_ad53c6bc_kaeb68e26: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_queries_ad53c6bc_kbb51a74e: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_queries_ad53c6bc_kcd42ed32: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_queries_ad53c6bc_kcdcfbe84: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_queries_ad53c6bc_kdaee912c: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_queries_ad53c6bc_kdbaca51c: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_queries_ad53c6bc_ke5019d33: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_queries_ad53c6bc_kedd5525a: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_queries_ad53c6bc_kef7ac27a: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_queries_ad53c6bc_kf2909660: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_queries_ad53c6bc_kf47bb42d: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_queries_ad53c6bc_kfb0ee748: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_queries_ad53c6bc_kfe3d1772: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_setting_867683ad_k0200b540: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_setting_867683ad_k07c131c2: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_setting_867683ad_k15bb561f: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_setting_867683ad_k22b7df9a: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_setting_867683ad_k2fc8e8cc: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_setting_867683ad_k4e12ec86: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_setting_867683ad_k6c167194: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_setting_867683ad_kb9353cb7: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_setting_867683ad_kc1d8aca6: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_setting_867683ad_kd128a0ae: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_setting_867683ad_kd77c2332: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_setting_867683ad_kfb5fe420: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_trigger_dc61d067_u_k29561aa8: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_trigger_dc61d067_u_k8282d3e8: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_trigger_dc61d067_u_ka99d75b8: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_world_f5480239_k0896abb2: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_world_f5480239_k0bfff4d2: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_world_f5480239_k0fb82d35: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_world_f5480239_k1074f34c: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_world_f5480239_k187ab627: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_world_f5480239_k1e50d2d5: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_world_f5480239_k1fb6c7ea: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_world_f5480239_k239e9de8: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_world_f5480239_k3732ec6a: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_world_f5480239_k5a46e542: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_world_f5480239_k6ee12985: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_world_f5480239_k6f24f0a4: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_world_f5480239_k6fa025e9: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_world_f5480239_k771ade45: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_world_f5480239_k7d9d5922: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_world_f5480239_k7e0c3aed: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_world_f5480239_k83912288: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_world_f5480239_k8977e958: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_world_f5480239_k8b4a57c0: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_world_f5480239_k999ec1d7: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_world_f5480239_ka706499d: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_world_f5480239_kade9eff7: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_world_f5480239_kafc2e9a0: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_world_f5480239_kb3933c78: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_world_f5480239_kc1e94e05: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_world_f5480239_kc7d06a58: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_world_f5480239_kd853ba7b: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_world_f5480239_kd9471f78: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_world_f5480239_kdb4d1c97: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_world_f5480239_ke6efbd6b: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_world_f5480239_kf390ff83: std::cell::RefCell::new(None), k_strata_verification_lean_fixture_world_f5480239_kf6ccf2df: std::cell::RefCell::new(None), k_strata_verification_lean_hand_written_ddfe6153_kb40e8c5d: std::cell::RefCell::new(None), k_strata_verification_lean_item_constraint_644a3ded_k367d9868: std::cell::RefCell::new(None), k_strata_verification_lean_item_constraint_644a3ded_k394fa750: std::cell::RefCell::new(None), k_strata_verification_lean_item_constraint_644a3ded_k4fea1f03: std::cell::RefCell::new(None), k_strata_verification_lean_item_default_38cdd556_kcf105c67: std::cell::RefCell::new(None), k_strata_verification_lean_item_default_38cdd556_kf1ace13c: std::cell::RefCell::new(None), k_strata_verification_lean_item_read_d576ef0b_k2b1df333: std::cell::RefCell::new(None), k_strata_verification_lean_outcome_lines_1b0bc1d1_k746b7977: std::cell::RefCell::new(None), k_strata_verification_lean_outcome_lines_1b0bc1d1_kcf281f6e: std::cell::RefCell::new(None), k_strata_verification_lean_part_constraint_3cf9ee85_k11ff4a31: std::cell::RefCell::new(None), k_strata_verification_lean_part_constraint_3cf9ee85_kf8bac39b: std::cell::RefCell::new(None), k_strata_verification_lean_part_default_9b53acc9_k5d40b6bb: std::cell::RefCell::new(None), k_strata_verification_lean_part_read_cb5ed218_kfa70124a: std::cell::RefCell::new(None), k_strata_verification_lean_segment_ids_b0273b24_k890d62fa: std::cell::RefCell::new(None), k_strata_verification_lean_segment_ids_b0273b24_kb7549d6d: std::cell::RefCell::new(None), k_strata_verification_lean_segment_ids_b0273b24_ke0c343a0: std::cell::RefCell::new(None), k_strata_verification_lean_segment_ids_b0273b24_kf766416d: std::cell::RefCell::new(None), k_strata_verification_lean_segment_slot_13cefc47_k8ba32fa9: std::cell::RefCell::new(None), k_strata_verification_lean_ticket_7ef6042d_k7cc8b8f5: std::cell::RefCell::new(None), k_strata_verification_lean_ticket_default_891b2a8f_kf1d0b601: std::cell::RefCell::new(None), k_strata_verification_lean_ticket_read_f7fe26b5_k287499d0: std::cell::RefCell::new(None), k_strata_verification_lean_ticket_workflow_6507c30f_k1987aeb6: std::cell::RefCell::new(None), k_strata_verification_lean_ticket_workflow_6507c30f_k2f510c4b: std::cell::RefCell::new(None), k_strata_verification_lean_ticket_workflow_6507c30f_k3dad259d: std::cell::RefCell::new(None), k_strata_verification_lean_ticket_workflow_6507c30f_k5a82a617: std::cell::RefCell::new(None), k_strata_verification_lean_ticket_workflow_6507c30f_k5d0c8308: std::cell::RefCell::new(None), k_strata_verification_lean_ticket_workflow_6507c30f_k787aeaf3: std::cell::RefCell::new(None), k_strata_verification_lean_ticket_workflow_6507c30f_k8cde6cba: std::cell::RefCell::new(None), k_strata_verification_lean_ticket_workflow_6507c30f_kc741de6a: std::cell::RefCell::new(None), k_strata_verification_lean_ticket_workflow_6507c30f_kd6b55f44: std::cell::RefCell::new(None), k_strata_verification_lean_ticket_workflow_6507c30f_kde1bcf06: std::cell::RefCell::new(None), k_strata_verification_lean_value_token_911cc50d_u_ke3e9352d: std::cell::RefCell::new(None), k_strata_verification_lean_with_aggregates_65473b46_k3c70d0f4: std::cell::RefCell::new(None), k_strata_verification_lean_with_aggregates_65473b46_k506111ad: std::cell::RefCell::new(None), k_strata_verification_lean_with_aggregates_65473b46_k605a94be: std::cell::RefCell::new(None), k_strata_verification_lean_with_aggregates_65473b46_k8b3dabff: std::cell::RefCell::new(None), k_strata_verification_lean_with_aggregates_65473b46_ka7d0a070: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_c01f06a80c7df4636() -> Tstrata_types_OnDelete { __NM_KS.with(|k| __nm_kget(&k.__nm_c01f06a80c7df4636, || Tstrata_types_OnDelete { v: Arc::new(__nm_Tstrata_types_OnDelete::C0) })) }
#[inline]
fn __nm_c0310264e99d91913() -> Tstrata_types_SettingLevel { __NM_KS.with(|k| __nm_kget(&k.__nm_c0310264e99d91913, || Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C2) })) }
#[inline]
fn __nm_c034dd81fc0ce8f0a() -> Tstd_Option_19a690c6 { __NM_KS.with(|k| __nm_kget(&k.__nm_c034dd81fc0ce8f0a, || Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C0) })) }
#[inline]
fn __nm_c04b7aa6365dbd676() -> Tstd_Option_7689685b { __NM_KS.with(|k| __nm_kget(&k.__nm_c04b7aa6365dbd676, || Tstd_Option_7689685b { v: Arc::new(__nm_Tstd_Option_7689685b::C0) })) }
#[inline]
fn __nm_c053eefea213274eb() -> Tstrata_types_Value { __NM_KS.with(|k| __nm_kget(&k.__nm_c053eefea213274eb, || Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) }
#[inline]
fn __nm_c079952335442a15b() -> Tstrata_types_CmpOp { __NM_KS.with(|k| __nm_kget(&k.__nm_c079952335442a15b, || Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C3) })) }
#[inline]
fn __nm_c088cc12bc31cacb4() -> Tstrata_types_AutomationState { __NM_KS.with(|k| __nm_kget(&k.__nm_c088cc12bc31cacb4, || Tstrata_types_AutomationState { v: Arc::new(__nm_Tstrata_types_AutomationState::C0) })) }
#[inline]
fn __nm_c0c70941ebc9111a9() -> Tstd_Option_256324a5 { __NM_KS.with(|k| __nm_kget(&k.__nm_c0c70941ebc9111a9, || Tstd_Option_256324a5 { v: Arc::new(__nm_Tstd_Option_256324a5::C0) })) }
#[inline]
fn __nm_c17caf4bfbb899dae() -> Tstrata_types_FieldType { __NM_KS.with(|k| __nm_kget(&k.__nm_c17caf4bfbb899dae, || Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C1) })) }
#[inline]
fn __nm_c18ad046b1c35570a() -> Tstrata_types_LedgerPeriod { __NM_KS.with(|k| __nm_kget(&k.__nm_c18ad046b1c35570a, || Tstrata_types_LedgerPeriod { v: Arc::new(__nm_Tstrata_types_LedgerPeriod::C3) })) }
#[inline]
fn __nm_c1b809acdb377caad() -> Tstrata_types_AggregateKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c1b809acdb377caad, || Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C4) })) }
#[inline]
fn __nm_c1cb97e7aea4839a7() -> Tstd_Option_28e54c83 { __NM_KS.with(|k| __nm_kget(&k.__nm_c1cb97e7aea4839a7, || Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) })) }
#[inline]
fn __nm_c1fc3093bbf8bbf02() -> Tstd_Option_b2614e51 { __NM_KS.with(|k| __nm_kget(&k.__nm_c1fc3093bbf8bbf02, || Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) })) }
#[inline]
fn __nm_c2325485237902844() -> Tstd_Option_04403683 { __NM_KS.with(|k| __nm_kget(&k.__nm_c2325485237902844, || Tstd_Option_04403683 { v: Arc::new(__nm_Tstd_Option_04403683::C0) })) }
#[inline]
fn __nm_c239b28cdd2cf68a0() -> Tstd_Option_fa0a2375 { __NM_KS.with(|k| __nm_kget(&k.__nm_c239b28cdd2cf68a0, || Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C0) })) }
#[inline]
fn __nm_c23da749e11f1c0d4() -> Tstrata_types_SettingLevel { __NM_KS.with(|k| __nm_kget(&k.__nm_c23da749e11f1c0d4, || Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C3) })) }
#[inline]
fn __nm_c25ed20748078e4a5() -> Tstd_Option_2ff8609c { __NM_KS.with(|k| __nm_kget(&k.__nm_c25ed20748078e4a5, || Tstd_Option_2ff8609c { v: Arc::new(__nm_Tstd_Option_2ff8609c::C0) })) }
#[inline]
fn __nm_c27b418a23f25aac2() -> Tstrata_types_Resource { __NM_KS.with(|k| __nm_kget(&k.__nm_c27b418a23f25aac2, || Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C3) })) }
#[inline]
fn __nm_c2986d3af662507f1() -> Tstrata_types_SettingLevel { __NM_KS.with(|k| __nm_kget(&k.__nm_c2986d3af662507f1, || Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C1) })) }
#[inline]
fn __nm_c3009ab5c1d86c946() -> Tstrata_types_Scope { __NM_KS.with(|k| __nm_kget(&k.__nm_c3009ab5c1d86c946, || Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) })) }
#[inline]
fn __nm_c34e51c2a2ce15b84() -> Tstrata_types_AggregateKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c34e51c2a2ce15b84, || Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C3) })) }
#[inline]
fn __nm_c37854f3762555568() -> Tstrata_types_Action { __NM_KS.with(|k| __nm_kget(&k.__nm_c37854f3762555568, || Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C3) })) }
#[inline]
fn __nm_c39be7b67c33bbd00() -> Tstrata_types_CmpOp { __NM_KS.with(|k| __nm_kget(&k.__nm_c39be7b67c33bbd00, || Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C0) })) }
#[inline]
fn __nm_c47aed6b0e14f986c() -> Tstd_Option_a1c65d1b { __NM_KS.with(|k| __nm_kget(&k.__nm_c47aed6b0e14f986c, || Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C0) })) }
#[inline]
fn __nm_c48fc97941fbd1c29() -> Tstrata_types_AggregateKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c48fc97941fbd1c29, || Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C5) })) }
#[inline]
fn __nm_c4d585f84faff0289() -> Tstrata_types_CmpOp { __NM_KS.with(|k| __nm_kget(&k.__nm_c4d585f84faff0289, || Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C5) })) }
#[inline]
fn __nm_c4dc67e8346867aff() -> Tstrata_types_CmpOp { __NM_KS.with(|k| __nm_kget(&k.__nm_c4dc67e8346867aff, || Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C2) })) }
#[inline]
fn __nm_c5345d20e97004160() -> Tstd_Option_d2b846bf { __NM_KS.with(|k| __nm_kget(&k.__nm_c5345d20e97004160, || Tstd_Option_d2b846bf { v: Arc::new(__nm_Tstd_Option_d2b846bf::C0) })) }
#[inline]
fn __nm_c538cb636b2cb926f() -> Tstrata_types_FieldType { __NM_KS.with(|k| __nm_kget(&k.__nm_c538cb636b2cb926f, || Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C2) })) }
#[inline]
fn __nm_c55222d24c48abbd7() -> Tstd_Option_eb5e3c8e { __NM_KS.with(|k| __nm_kget(&k.__nm_c55222d24c48abbd7, || Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C0) })) }
#[inline]
fn __nm_c5e63f3db2ecfa848() -> Tstd_Option_0a901e80 { __NM_KS.with(|k| __nm_kget(&k.__nm_c5e63f3db2ecfa848, || Tstd_Option_0a901e80 { v: Arc::new(__nm_Tstd_Option_0a901e80::C0) })) }
#[inline]
fn __nm_c68a0f66f1af65e40() -> Tstrata_types_AggregateKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c68a0f66f1af65e40, || Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C1) })) }
#[inline]
fn __nm_c6981a0a424094c46() -> Tstd_Option_94b86190 { __NM_KS.with(|k| __nm_kget(&k.__nm_c6981a0a424094c46, || Tstd_Option_94b86190 { v: Arc::new(__nm_Tstd_Option_94b86190::C0) })) }
#[inline]
fn __nm_c70108f0f55c15855() -> Tstrata_verification_lean_Generator { __NM_KS.with(|k| __nm_kget(&k.__nm_c70108f0f55c15855, || Tstrata_verification_lean_Generator { v: Arc::new(__nm_Tstrata_verification_lean_Generator::C0) })) }
#[inline]
fn __nm_c759e092d0fd62cce() -> Tstrata_types_Scope { __NM_KS.with(|k| __nm_kget(&k.__nm_c759e092d0fd62cce, || Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C2) })) }
#[inline]
fn __nm_c77900374458a0d90() -> Tstrata_types_Principal { __NM_KS.with(|k| __nm_kget(&k.__nm_c77900374458a0d90, || Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) })) }
#[inline]
fn __nm_c7b2276ccfbf317bf() -> Tstd_Option_e029f5cd { __NM_KS.with(|k| __nm_kget(&k.__nm_c7b2276ccfbf317bf, || Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) })) }
#[inline]
fn __nm_c7d08040f59e2978b() -> Tstd_Option_e67dac91 { __NM_KS.with(|k| __nm_kget(&k.__nm_c7d08040f59e2978b, || Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) })) }
#[inline]
fn __nm_c7dfe9fc74b798697() -> Tstrata_types_ExistingData { __NM_KS.with(|k| __nm_kget(&k.__nm_c7dfe9fc74b798697, || Tstrata_types_ExistingData { v: Arc::new(__nm_Tstrata_types_ExistingData::C0) })) }
#[inline]
fn __nm_c80391f55008301ea() -> Tstd_Option_dc91a3d8 { __NM_KS.with(|k| __nm_kget(&k.__nm_c80391f55008301ea, || Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) })) }
#[inline]
fn __nm_c8980303cc5222626() -> Tstrata_types_Expr { __NM_KS.with(|k| __nm_kget(&k.__nm_c8980303cc5222626, || Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C5) })) }
#[inline]
fn __nm_c8d067e32915063b8() -> Tstrata_types_Action { __NM_KS.with(|k| __nm_kget(&k.__nm_c8d067e32915063b8, || Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C4) })) }
#[inline]
fn __nm_c8d5ad45241275453() -> Tstd_Option_1397fb54 { __NM_KS.with(|k| __nm_kget(&k.__nm_c8d5ad45241275453, || Tstd_Option_1397fb54 { v: Arc::new(__nm_Tstd_Option_1397fb54::C0) })) }
#[inline]
fn __nm_c901a544a98bfa5b2() -> Tstd_Option_aee9d329 { __NM_KS.with(|k| __nm_kget(&k.__nm_c901a544a98bfa5b2, || Tstd_Option_aee9d329 { v: Arc::new(__nm_Tstd_Option_aee9d329::C0) })) }
#[inline]
fn __nm_c9366d91ae77ec9d3() -> Tstrata_types_TenantOperationPostingOwner { __NM_KS.with(|k| __nm_kget(&k.__nm_c9366d91ae77ec9d3, || Tstrata_types_TenantOperationPostingOwner { v: Arc::new(__nm_Tstrata_types_TenantOperationPostingOwner::C0) })) }
#[inline]
fn __nm_c948c4bcc47824dab() -> Tstrata_types_CmpOp { __NM_KS.with(|k| __nm_kget(&k.__nm_c948c4bcc47824dab, || Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C1) })) }
#[inline]
fn __nm_c96f629b3518b08f7() -> Tstrata_types_FieldType { __NM_KS.with(|k| __nm_kget(&k.__nm_c96f629b3518b08f7, || Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C0) })) }
#[inline]
fn __nm_c9d6c6506b0844b39() -> Tstrata_types_OnDelete { __NM_KS.with(|k| __nm_kget(&k.__nm_c9d6c6506b0844b39, || Tstrata_types_OnDelete { v: Arc::new(__nm_Tstrata_types_OnDelete::C1) })) }
#[inline]
fn __nm_ca6ced5531917543d() -> Tstrata_types_AggregateKind { __NM_KS.with(|k| __nm_kget(&k.__nm_ca6ced5531917543d, || Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C0) })) }
#[inline]
fn __nm_ca78685c94f98e359() -> Tstd_Option_be921c6a { __NM_KS.with(|k| __nm_kget(&k.__nm_ca78685c94f98e359, || Tstd_Option_be921c6a { v: Arc::new(__nm_Tstd_Option_be921c6a::C0) })) }
#[inline]
fn __nm_caca67c6be4e49b2d() -> Tstd_Option_5db7c0d0 { __NM_KS.with(|k| __nm_kget(&k.__nm_caca67c6be4e49b2d, || Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) })) }
#[inline]
fn __nm_cb4ac2cb344b8d942() -> Tstd_Option_8bec8ae4 { __NM_KS.with(|k| __nm_kget(&k.__nm_cb4ac2cb344b8d942, || Tstd_Option_8bec8ae4 { v: Arc::new(__nm_Tstd_Option_8bec8ae4::C0) })) }
#[inline]
fn __nm_cb871fc21db11017d() -> Tstrata_types_AutomationStep { __NM_KS.with(|k| __nm_kget(&k.__nm_cb871fc21db11017d, || Tstrata_types_AutomationStep { v: Arc::new(__nm_Tstrata_types_AutomationStep::C13) })) }
#[inline]
fn __nm_cc43cd3152c0146d5() -> Tstd_Option_9106fc70 { __NM_KS.with(|k| __nm_kget(&k.__nm_cc43cd3152c0146d5, || Tstd_Option_9106fc70 { v: Arc::new(__nm_Tstd_Option_9106fc70::C0) })) }
#[inline]
fn __nm_cc5c4fd67eee07975() -> Tstd_Option_d492c3dc { __NM_KS.with(|k| __nm_kget(&k.__nm_cc5c4fd67eee07975, || Tstd_Option_d492c3dc { v: Arc::new(__nm_Tstd_Option_d492c3dc::C0) })) }
#[inline]
fn __nm_cc6906b13912e76c0() -> Tstd_Option_3e83249f { __NM_KS.with(|k| __nm_kget(&k.__nm_cc6906b13912e76c0, || Tstd_Option_3e83249f { v: Arc::new(__nm_Tstd_Option_3e83249f::C0) })) }
#[inline]
fn __nm_cc819b355bafe4504() -> Tstd_Option_a74aeb0f { __NM_KS.with(|k| __nm_kget(&k.__nm_cc819b355bafe4504, || Tstd_Option_a74aeb0f { v: Arc::new(__nm_Tstd_Option_a74aeb0f::C0) })) }
#[inline]
fn __nm_cd46d4b78f3292d7b() -> Tstd_Option_36a743c9 { __NM_KS.with(|k| __nm_kget(&k.__nm_cd46d4b78f3292d7b, || Tstd_Option_36a743c9 { v: Arc::new(__nm_Tstd_Option_36a743c9::C0) })) }
#[inline]
fn __nm_cd7e907b0be59c8de() -> Tstrata_types_Action { __NM_KS.with(|k| __nm_kget(&k.__nm_cd7e907b0be59c8de, || Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C1) })) }
#[inline]
fn __nm_cd8553772cad69445() -> Tstrata_types_Action { __NM_KS.with(|k| __nm_kget(&k.__nm_cd8553772cad69445, || Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) })) }
#[inline]
fn __nm_cd97ee056c543aca5() -> Tstrata_types_CmpOp { __NM_KS.with(|k| __nm_kget(&k.__nm_cd97ee056c543aca5, || Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C4) })) }
#[inline]
fn __nm_cdc2766b90a6f8085() -> Tstd_Option_a1cfebd0 { __NM_KS.with(|k| __nm_kget(&k.__nm_cdc2766b90a6f8085, || Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) })) }
#[inline]
fn __nm_cdda5b5c22cf363ca() -> Tstd_Option_28ed1865 { __NM_KS.with(|k| __nm_kget(&k.__nm_cdda5b5c22cf363ca, || Tstd_Option_28ed1865 { v: Arc::new(__nm_Tstd_Option_28ed1865::C0) })) }
#[inline]
fn __nm_cde4340c1c9893ec4() -> Tstd_Option_3c059af0 { __NM_KS.with(|k| __nm_kget(&k.__nm_cde4340c1c9893ec4, || Tstd_Option_3c059af0 { v: Arc::new(__nm_Tstd_Option_3c059af0::C0) })) }
#[inline]
fn __nm_cde6acbc2004504bd() -> Tstd_Option_34f1e213 { __NM_KS.with(|k| __nm_kget(&k.__nm_cde6acbc2004504bd, || Tstd_Option_34f1e213 { v: Arc::new(__nm_Tstd_Option_34f1e213::C0) })) }
#[inline]
fn __nm_ce3e8b2ff318e336f() -> Tstrata_types_Scope { __NM_KS.with(|k| __nm_kget(&k.__nm_ce3e8b2ff318e336f, || Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C1) })) }
#[inline]
fn __nm_ce976b50b3a22bcf2() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.__nm_ce976b50b3a22bcf2, || Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) })) }
#[inline]
fn __nm_ceac958980ffa14fb() -> Tstd_Option_b1f4c429 { __NM_KS.with(|k| __nm_kget(&k.__nm_ceac958980ffa14fb, || Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) })) }
#[inline]
fn __nm_cf14bdeac570b5fc6() -> Tstd_Option_eb0c804e { __NM_KS.with(|k| __nm_kget(&k.__nm_cf14bdeac570b5fc6, || Tstd_Option_eb0c804e { v: Arc::new(__nm_Tstd_Option_eb0c804e::C0) })) }
#[inline]
fn __nm_cf4f789ea8d153cdf() -> Tstrata_types_Action { __NM_KS.with(|k| __nm_kget(&k.__nm_cf4f789ea8d153cdf, || Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C2) })) }
#[inline]
fn __nm_cf519d1af75d0290e() -> Tstd_Option_f2a84d40 { __NM_KS.with(|k| __nm_kget(&k.__nm_cf519d1af75d0290e, || Tstd_Option_f2a84d40 { v: Arc::new(__nm_Tstd_Option_f2a84d40::C0) })) }
#[inline]
fn __nm_cf63642b0f68bb548() -> Tstd_Option_b7a94a80 { __NM_KS.with(|k| __nm_kget(&k.__nm_cf63642b0f68bb548, || Tstd_Option_b7a94a80 { v: Arc::new(__nm_Tstd_Option_b7a94a80::C0) })) }
#[inline]
fn __nm_cffe6c06d97d8f81a() -> Tstd_Option_5fb31810 { __NM_KS.with(|k| __nm_kget(&k.__nm_cffe6c06d97d8f81a, || Tstd_Option_5fb31810 { v: Arc::new(__nm_Tstd_Option_5fb31810::C0) })) }
#[inline]
fn __nm_t002b62fcdafab45b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t002b62fcdafab45b, || Arc::new(String::from("require ")))) }
#[inline]
fn __nm_t02b13dc1e5881542() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t02b13dc1e5881542, || Arc::new(String::from("i64")))) }
#[inline]
fn __nm_t030286941b398366() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t030286941b398366, || Arc::new(String::from("update ")))) }
#[inline]
fn __nm_t03b141f9774b6954() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t03b141f9774b6954, || Arc::new(String::from("escalated")))) }
#[inline]
fn __nm_t05f55679ca0d6844() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t05f55679ca0d6844, || Arc::new(String::from("q_in_rank_on")))) }
#[inline]
fn __nm_t06605643d53f72cf() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t06605643d53f72cf, || Arc::new(String::from("public_creates_parts_anonymously")))) }
#[inline]
fn __nm_t0a73befa42032dc5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0a73befa42032dc5, || Arc::new(String::from("forbidden")))) }
#[inline]
fn __nm_t0ab91f08f8902b43() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0ab91f08f8902b43, || Arc::new(String::from("tickets_open")))) }
#[inline]
fn __nm_t0ba453fb4f263619() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0ba453fb4f263619, || Arc::new(String::from("tickets_editors_all")))) }
#[inline]
fn __nm_t0bf5b9fd8828040f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0bf5b9fd8828040f, || Arc::new(String::from("d")))) }
#[inline]
fn __nm_t1040e350f8141b2e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1040e350f8141b2e, || Arc::new(String::from("owner")))) }
#[inline]
fn __nm_t113a840865d0e16b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t113a840865d0e16b, || Arc::new(String::from("tickets_writers_own")))) }
#[inline]
fn __nm_t12bffdeca6f64f57() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t12bffdeca6f64f57, || Arc::new(String::from("f0")))) }
#[inline]
fn __nm_t13549109ccafa4b7() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t13549109ccafa4b7, || Arc::new(String::from("archive")))) }
#[inline]
fn __nm_t13965333e82ae881() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t13965333e82ae881, || Arc::new(String::from("segment-event ")))) }
#[inline]
fn __nm_t14287665da71f13a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t14287665da71f13a, || Arc::new(String::from("Profile")))) }
#[inline]
fn __nm_t14729022aa1eab5c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t14729022aa1eab5c, || Arc::new(String::from("q_in_hidden")))) }
#[inline]
fn __nm_t147bb94a94d87089() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t147bb94a94d87089, || Arc::new(String::from("text")))) }
#[inline]
fn __nm_t1817b288f513ba98() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1817b288f513ba98, || Arc::new(String::from("t")))) }
#[inline]
fn __nm_t1880b3ef7256e369() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1880b3ef7256e369, || Arc::new(String::from("b:")))) }
#[inline]
fn __nm_t1954ef3113ea3b3d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1954ef3113ea3b3d, || Arc::new(String::from("banner")))) }
#[inline]
fn __nm_t1a93fad4f08a1429() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1a93fad4f08a1429, || Arc::new(String::from("Automation ")))) }
#[inline]
fn __nm_t1c24ecb73f8d80ed() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1c24ecb73f8d80ed, || Arc::new(String::from("revision ")))) }
#[inline]
fn __nm_t1e960975f78a3cde() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1e960975f78a3cde, || Arc::new(String::from("retag")))) }
#[inline]
fn __nm_t1f0b60699ac94da9() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1f0b60699ac94da9, || Arc::new(String::from("f10")))) }
#[inline]
fn __nm_t214fb570cff5d0e6() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t214fb570cff5d0e6, || Arc::new(String::from("pool")))) }
#[inline]
fn __nm_t22bc2d38bdf423ef() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t22bc2d38bdf423ef, || Arc::new(String::from("density")))) }
#[inline]
fn __nm_t23aeb759f9047d7d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t23aeb759f9047d7d, || Arc::new(String::from("done")))) }
#[inline]
fn __nm_t24279557c195b03d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t24279557c195b03d, || Arc::new(String::from("c2")))) }
#[inline]
fn __nm_t2553fbc59d76041a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2553fbc59d76041a, || Arc::new(String::from("role")))) }
#[inline]
fn __nm_t26da801caf9890cc() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t26da801caf9890cc, || Arc::new(String::from("ranks")))) }
#[inline]
fn __nm_t28cbb20dd2e1ff5e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t28cbb20dd2e1ff5e, || Arc::new(String::from("drop")))) }
#[inline]
fn __nm_t299993cdaea2e697() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t299993cdaea2e697, || Arc::new(String::from("c1")))) }
#[inline]
fn __nm_t2c0ef169feb2ebad() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2c0ef169feb2ebad, || Arc::new(String::from("part_writers_own")))) }
#[inline]
fn __nm_t2ee4c7869b5d31cf() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2ee4c7869b5d31cf, || Arc::new(String::from("q_tagged")))) }
#[inline]
fn __nm_t31c0f884b2fdd60b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t31c0f884b2fdd60b, || Arc::new(String::from("hop")))) }
#[inline]
fn __nm_t3382ce5e18f64bbd() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3382ce5e18f64bbd, || Arc::new(String::from("grant")))) }
#[inline]
fn __nm_t35e0454eb8f3fdb2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t35e0454eb8f3fdb2, || Arc::new(String::from("q_mine")))) }
#[inline]
fn __nm_t36f37641e708b880() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t36f37641e708b880, || Arc::new(String::from("q_in_pair")))) }
#[inline]
fn __nm_t370f94ec1a1f27dc() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t370f94ec1a1f27dc, || Arc::new(String::from("bool")))) }
#[inline]
fn __nm_t3776096e9733584b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3776096e9733584b, || Arc::new(String::from("")))) }
#[inline]
fn __nm_t37b48b5859c8b917() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t37b48b5859c8b917, || Arc::new(String::from("require")))) }
#[inline]
fn __nm_t3a3ddc5d4dfa944e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3a3ddc5d4dfa944e, || Arc::new(String::from("f03")))) }
#[inline]
fn __nm_t3b338e7e44621101() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3b338e7e44621101, || Arc::new(String::from("q_flip")))) }
#[inline]
fn __nm_t3c1f038914510f37() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3c1f038914510f37, || Arc::new(String::from("q_high")))) }
#[inline]
fn __nm_t3d97559e61ef2769() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3d97559e61ef2769, || Arc::new(String::from("tickets_writers_create")))) }
#[inline]
fn __nm_t3f7e4ecaad55dada() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3f7e4ecaad55dada, || Arc::new(String::from("label")))) }
#[inline]
fn __nm_t4056fd94d7f6cf7c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4056fd94d7f6cf7c, || Arc::new(String::from("bold")))) }
#[inline]
fn __nm_t4177df8073be3de0() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4177df8073be3de0, || Arc::new(String::from("op ")))) }
#[inline]
fn __nm_t447b9ec05daec6c5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t447b9ec05daec6c5, || Arc::new(String::from("fixture")))) }
#[inline]
fn __nm_t4989da3d3249b909() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4989da3d3249b909, || Arc::new(String::from("p")))) }
#[inline]
fn __nm_t4ab31efc01c87448() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4ab31efc01c87448, || Arc::new(String::from("yew")))) }
#[inline]
fn __nm_t4ea4c19663680420() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4ea4c19663680420, || Arc::new(String::from("profile")))) }
#[inline]
fn __nm_t528cd2a4d86701de() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t528cd2a4d86701de, || Arc::new(String::from("q_in_none")))) }
#[inline]
fn __nm_t553781caa69fd303() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t553781caa69fd303, || Arc::new(String::from("ship")))) }
#[inline]
fn __nm_t5564a603d484244a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5564a603d484244a, || Arc::new(String::from("q_in")))) }
#[inline]
fn __nm_t5a3ce65663129e8c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5a3ce65663129e8c, || Arc::new(String::from("scenario h-")))) }
#[inline]
fn __nm_t5b62b5eafcfff35c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5b62b5eafcfff35c, || Arc::new(String::from("max_rank")))) }
#[inline]
fn __nm_t5bff6b9d40f5f211() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5bff6b9d40f5f211, || Arc::new(String::from("bounded_count")))) }
#[inline]
fn __nm_t5c243f4cb9605800() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5c243f4cb9605800, || Arc::new(String::from("archive_closed")))) }
#[inline]
fn __nm_t5c5fc2964d52143f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5c5fc2964d52143f, || Arc::new(String::from("q_inp")))) }
#[inline]
fn __nm_t5e8dab58c082b3c4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5e8dab58c082b3c4, || Arc::new(String::from("sum")))) }
#[inline]
fn __nm_t5f677fd09bd76c2e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5f677fd09bd76c2e, || Arc::new(String::from("count_ok")))) }
#[inline]
fn __nm_t61f4dc1201c5bf6a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t61f4dc1201c5bf6a, || Arc::new(String::from("closed")))) }
#[inline]
fn __nm_t65660eec8677b1d1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t65660eec8677b1d1, || Arc::new(String::from("u")))) }
#[inline]
fn __nm_t6696d874fb3457cc() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6696d874fb3457cc, || Arc::new(String::from("q_in_rank")))) }
#[inline]
fn __nm_t67ae41c9411397db() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t67ae41c9411397db, || Arc::new(String::from("f09")))) }
#[inline]
fn __nm_t682d170b24b281e3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t682d170b24b281e3, || Arc::new(String::from("event ")))) }
#[inline]
fn __nm_t6935ac8bfd3d1252() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6935ac8bfd3d1252, || Arc::new(String::from("oak")))) }
#[inline]
fn __nm_t694da3eec9f47b08() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t694da3eec9f47b08, || Arc::new(String::from("sum_votes")))) }
#[inline]
fn __nm_t6d367c912c68a0d0() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6d367c912c68a0d0, || Arc::new(String::from("hi")))) }
#[inline]
fn __nm_t6d5b0bdb24e976cf() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6d5b0bdb24e976cf, || Arc::new(String::from("none")))) }
#[inline]
fn __nm_t6dbb1c1ff12e4e3d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6dbb1c1ff12e4e3d, || Arc::new(String::from("Ticket")))) }
#[inline]
fn __nm_t6ddbb70841566b0d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6ddbb70841566b0d, || Arc::new(String::from("n")))) }
#[inline]
fn __nm_t6ec7fc5bdffb5550() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6ec7fc5bdffb5550, || Arc::new(String::from("parts_ranked")))) }
#[inline]
fn __nm_t6ed25f9b7e2c6282() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6ed25f9b7e2c6282, || Arc::new(String::from("Part")))) }
#[inline]
fn __nm_t6fca3fcfeb33651f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6fca3fcfeb33651f, || Arc::new(String::from("x")))) }
#[inline]
fn __nm_t704c36c4b400a733() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t704c36c4b400a733, || Arc::new(String::from("mode")))) }
#[inline]
fn __nm_t70f226179c37c83c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t70f226179c37c83c, || Arc::new(String::from("a value is negative")))) }
#[inline]
fn __nm_t71b9607de76b4c15() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t71b9607de76b4c15, || Arc::new(String::from("top_rank")))) }
#[inline]
fn __nm_t75d72c7ff3132846() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t75d72c7ff3132846, || Arc::new(String::from("note")))) }
#[inline]
fn __nm_t7758d07ebeaabd8f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7758d07ebeaabd8f, || Arc::new(String::from("s:")))) }
#[inline]
fn __nm_t7861ebcff2407aaa() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7861ebcff2407aaa, || Arc::new(String::from("writer")))) }
#[inline]
fn __nm_t7e34b1e596838f39() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7e34b1e596838f39, || Arc::new(String::from("\u{a}")))) }
#[inline]
fn __nm_t811a255016f864d9() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t811a255016f864d9, || Arc::new(String::from("notify")))) }
#[inline]
fn __nm_t818ad3f79d055f46() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t818ad3f79d055f46, || Arc::new(String::from("9=s:oak")))) }
#[inline]
fn __nm_t81aab85281e0c45f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t81aab85281e0c45f, || Arc::new(String::from("public")))) }
#[inline]
fn __nm_t82c8d69397509a6d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t82c8d69397509a6d, || Arc::new(String::from("t1")))) }
#[inline]
fn __nm_t834fb7c4605e7c78() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t834fb7c4605e7c78, || Arc::new(String::from("reopen")))) }
#[inline]
fn __nm_t847d8df606298ad5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t847d8df606298ad5, || Arc::new(String::from("f07")))) }
#[inline]
fn __nm_t87a21f0e3615b067() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t87a21f0e3615b067, || Arc::new(String::from("part")))) }
#[inline]
fn __nm_t87d23f078216bf12() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t87d23f078216bf12, || Arc::new(String::from("editors_manage_members")))) }
#[inline]
fn __nm_t883e8f9f23dfeff9() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t883e8f9f23dfeff9, || Arc::new(String::from("note_count")))) }
#[inline]
fn __nm_t8afff1a16e00ec3f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8afff1a16e00ec3f, || Arc::new(String::from("q_flag")))) }
#[inline]
fn __nm_t8d45d006ee338695() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8d45d006ee338695, || Arc::new(String::from("the count is negative")))) }
#[inline]
fn __nm_t90149bef31c0d345() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t90149bef31c0d345, || Arc::new(String::from("ash")))) }
#[inline]
fn __nm_t917ab95b78409eea() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t917ab95b78409eea, || Arc::new(String::from("editor")))) }
#[inline]
fn __nm_t92d9b4710aad37a0() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t92d9b4710aad37a0, || Arc::new(String::from("t3")))) }
#[inline]
fn __nm_t934c7abc2d574053() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t934c7abc2d574053, || Arc::new(String::from("q_name")))) }
#[inline]
fn __nm_t93e776597f9b7f50() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t93e776597f9b7f50, || Arc::new(String::from("t2")))) }
#[inline]
fn __nm_t95d6d56e355de648() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t95d6d56e355de648, || Arc::new(String::from("f04")))) }
#[inline]
fn __nm_t96f984919dbd5782() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t96f984919dbd5782, || Arc::new(String::from("seq")))) }
#[inline]
fn __nm_t991a18b1bd070677() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t991a18b1bd070677, || Arc::new(String::from("count")))) }
#[inline]
fn __nm_t9a42244ea1bed26b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9a42244ea1bed26b, || Arc::new(String::from("i:")))) }
#[inline]
fn __nm_t9ae8178eff6624b1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9ae8178eff6624b1, || Arc::new(String::from("open")))) }
#[inline]
fn __nm_ta03ff0155a78756a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta03ff0155a78756a, || Arc::new(String::from("items_by_rank")))) }
#[inline]
fn __nm_ta248963b624926d0() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta248963b624926d0, || Arc::new(String::from("q_hidden")))) }
#[inline]
fn __nm_ta2691beb742345f0() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta2691beb742345f0, || Arc::new(String::from("delete ")))) }
#[inline]
fn __nm_ta35ad4e41e2b06c8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta35ad4e41e2b06c8, || Arc::new(String::from("Item")))) }
#[inline]
fn __nm_ta3f0a213ee2113d8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta3f0a213ee2113d8, || Arc::new(String::from("q_in_eq")))) }
#[inline]
fn __nm_ta3f27f105bc81e10() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta3f27f105bc81e10, || Arc::new(String::from("\u{d}")))) }
#[inline]
fn __nm_ta59d23c59408040f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta59d23c59408040f, || Arc::new(String::from("string")))) }
#[inline]
fn __nm_ta5db6b756309302f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta5db6b756309302f, || Arc::new(String::from("w")))) }
#[inline]
fn __nm_ta63494ca5844766b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta63494ca5844766b, || Arc::new(String::from("f05")))) }
#[inline]
fn __nm_ta6c2a2deb8aaf161() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta6c2a2deb8aaf161, || Arc::new(String::from("count_negative")))) }
#[inline]
fn __nm_tab4203478c07fc5f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tab4203478c07fc5f, || Arc::new(String::from("sum_rank")))) }
#[inline]
fn __nm_tab4233c747be8fd0() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tab4233c747be8fd0, || Arc::new(String::from("q_two")))) }
#[inline]
fn __nm_tab7815f4d4c051fc() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tab7815f4d4c051fc, || Arc::new(String::from("shipped")))) }
#[inline]
fn __nm_tac9c631e85ff6ca5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tac9c631e85ff6ca5, || Arc::new(String::from("amt")))) }
#[inline]
fn __nm_tad282f0b4f2f7b03() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tad282f0b4f2f7b03, || Arc::new(String::from("ticket_flow")))) }
#[inline]
fn __nm_tafde312da7477b95() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tafde312da7477b95, || Arc::new(String::from("min_rank")))) }
#[inline]
fn __nm_tb025a87b0bca04d7() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb025a87b0bca04d7, || Arc::new(String::from("writers_create")))) }
#[inline]
fn __nm_tb040ec5b025841b8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb040ec5b025841b8, || Arc::new(String::from("the name is forbidden")))) }
#[inline]
fn __nm_tb3567205c278791d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb3567205c278791d, || Arc::new(String::from("name")))) }
#[inline]
fn __nm_tb5586069e069a165() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb5586069e069a165, || Arc::new(String::from("q_in_pair_desc")))) }
#[inline]
fn __nm_tb77236606967a284() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb77236606967a284, || Arc::new(String::from("items_not_elm")))) }
#[inline]
fn __nm_tb9e8cc2f53a7ab86() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb9e8cc2f53a7ab86, || Arc::new(String::from("ticket")))) }
#[inline]
fn __nm_tba94b1b359ccb6de() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tba94b1b359ccb6de, || Arc::new(String::from("part_writers_create")))) }
#[inline]
fn __nm_tbc83e418e3a2355c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tbc83e418e3a2355c, || Arc::new(String::from("team:p")))) }
#[inline]
fn __nm_tbe188b75699b66be() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tbe188b75699b66be, || Arc::new(String::from("f01")))) }
#[inline]
fn __nm_tbecfc129b6371560() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tbecfc129b6371560, || Arc::new(String::from("elm")))) }
#[inline]
fn __nm_tc0ed7d7d73755e10() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc0ed7d7d73755e10, || Arc::new(String::from("fir")))) }
#[inline]
fn __nm_tc1987f6d18812c79() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc1987f6d18812c79, || Arc::new(String::from("p100")))) }
#[inline]
fn __nm_tc296532dc3cd032d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc296532dc3cd032d, || Arc::new(String::from("effect ")))) }
#[inline]
fn __nm_tc4eae0b6fff69c0e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc4eae0b6fff69c0e, || Arc::new(String::from("create ")))) }
#[inline]
fn __nm_tc63e88ae08a9c426() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc63e88ae08a9c426, || Arc::new(String::from("q_pair")))) }
#[inline]
fn __nm_tc9c3ce31c562eea8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc9c3ce31c562eea8, || Arc::new(String::from("writers_own")))) }
#[inline]
fn __nm_tca97b8cb9d38587d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tca97b8cb9d38587d, || Arc::new(String::from("q_all")))) }
#[inline]
fn __nm_tcb6424f4d3eec902() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tcb6424f4d3eec902, || Arc::new(String::from("f02")))) }
#[inline]
fn __nm_tcdd49f2a67f16501() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tcdd49f2a67f16501, || Arc::new(String::from("a part names no item, has no number and was not made by p100")))) }
#[inline]
fn __nm_tce0661039c591c44() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tce0661039c591c44, || Arc::new(String::from("f")))) }
#[inline]
fn __nm_td10c8d79ba2fadfd() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td10c8d79ba2fadfd, || Arc::new(String::from("names")))) }
#[inline]
fn __nm_td3b58224656e682c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td3b58224656e682c, || Arc::new(String::from("q_all3")))) }
#[inline]
fn __nm_td7ebccbcedf99647() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td7ebccbcedf99647, || Arc::new(String::from("item")))) }
#[inline]
fn __nm_tda7d143d58bdd290() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tda7d143d58bdd290, || Arc::new(String::from("q_range")))) }
#[inline]
fn __nm_tdabaa8b00257174e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tdabaa8b00257174e, || Arc::new(String::from("editors_all")))) }
#[inline]
fn __nm_tdb427a8ec74a6466() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tdb427a8ec74a6466, || Arc::new(String::from("q_text")))) }
#[inline]
fn __nm_tdcfef6298b7f225e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tdcfef6298b7f225e, || Arc::new(String::from("count_by_flag")))) }
#[inline]
fn __nm_tddf1143f1c018b26() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tddf1143f1c018b26, || Arc::new(String::from("$created_by")))) }
#[inline]
fn __nm_tdf069093ee63cc87() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tdf069093ee63cc87, || Arc::new(String::from("part_editors_all")))) }
#[inline]
fn __nm_tdfed8482d604353c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tdfed8482d604353c, || Arc::new(String::from("max")))) }
#[inline]
fn __nm_te07fafc7630b181e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te07fafc7630b181e, || Arc::new(String::from("plain")))) }
#[inline]
fn __nm_te2cf18021b64cf43() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te2cf18021b64cf43, || Arc::new(String::from("max_note")))) }
#[inline]
fn __nm_te72f3d6b062fbe63() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te72f3d6b062fbe63, || Arc::new(String::from("lo")))) }
#[inline]
fn __nm_tef6d21c95eb794ea() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tef6d21c95eb794ea, || Arc::new(String::from("archived")))) }
#[inline]
fn __nm_tf03b0a0b86661b3f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf03b0a0b86661b3f, || Arc::new(String::from("q_elm")))) }
#[inline]
fn __nm_tf0b702e4ec57b661() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf0b702e4ec57b661, || Arc::new(String::from("note_grant")))) }
#[inline]
fn __nm_tf19d1e4e1309eba8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf19d1e4e1309eba8, || Arc::new(String::from("harness-seg-")))) }
#[inline]
fn __nm_tf296ace218467d95() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf296ace218467d95, || Arc::new(String::from("escalate")))) }
#[inline]
fn __nm_tf3dd6ab676761f62() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf3dd6ab676761f62, || Arc::new(String::from("tag")))) }
#[inline]
fn __nm_tfc1a5e9ba2aa552d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tfc1a5e9ba2aa552d, || Arc::new(String::from("q_not")))) }
#[inline]
fn __nm_tff36f26fe0d22cf1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tff36f26fe0d22cf1, || Arc::new(String::from("transition")))) }

