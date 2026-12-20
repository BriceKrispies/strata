#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmv_rt::*;
use nmv_std::*;
use nmv_std_array::*;
use nmv_std_char_cyc::*;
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
use nmv_strata_kernel_agents_cyc_5::*;
use nmv_strata_kernel_agents_cyc_6::*;
use nmv_strata_kernel_agents_cyc_7::*;
use nmv_strata_kernel_agents_cyc_8::*;
use nmv_strata_kernel_aggregates::*;
use nmv_strata_kernel_append_only::*;
use nmv_strata_kernel_approvals::*;
use nmv_strata_kernel_automation::*;
use nmv_strata_kernel_blocks::*;
use nmv_strata_kernel_canon::*;
use nmv_strata_kernel_capabilities::*;
use nmv_strata_kernel_debug_cyc_1::*;
use nmv_strata_kernel_debug_cyc_2::*;
use nmv_strata_kernel_debug_cyc_3::*;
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
use nmv_strata_types_3::*;
use nmv_strata_verification_lean_diff_Op::*;
use nmv_strata_verification_lean_diff_cyc_1::*;
use nmv_strata_verification_lean_diff_cyc_2::*;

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
pub fn __nm_zero() -> Self { Tstrata_verification_lean_Generator { v: Arc::new(__nm_Tstrata_verification_lean_Generator::C0) } }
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
let mut t_0: u64 = 0u64;
let mut x_1: u64 = 0u64;
let mut x_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
let mut t_4: Tstrata_verification_lean_Lcg = Tstrata_verification_lean_Lcg::__nm_zero();
t_0 = (a0.f_0).wrapping_mul(6364136223846793005u64);
x_1 = (t_0).wrapping_add(1442695040888963407u64);
if ((((33u64) >= (64u64)) as u8)) != 0 {
__nm_fail("strata.verification.lean.Lcg.below", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
x_2 = (x_1).wrapping_shr((33u64) as u32);
if ((((a1) == (0u64)) as u8)) != 0 {
__nm_fail("strata.verification.lean.Lcg.below", &*{Arc::new(String::from("division by zero"))});
} else {
}
t_3 = ((x_2) % (a1));
t_4 = Tstrata_verification_lean_Lcg { f_0: x_1 };
return Tstd_Tuple2_4d246892 { f_0: t_3, f_1: t_4 };
}

pub fn k_strata_verification_lean_Lcg_pick_65d4f4b8_u(mut a0: Tstrata_verification_lean_Lcg, mut a1: Arc<Vec<Arc<String>>>) -> Tstd_Tuple2_66af64d6 {
let mut t_0: Big = Big::default();
let mut t_1: u64 = 0u64;
let mut t_2: Tstd_Tuple2_4d246892 = Tstd_Tuple2_4d246892::__nm_zero();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Arc<String> = Arc::new(String::new());
t_0 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_0.clone())))) != 0 {
__nm_fail("strata.verification.lean.Lcg.pick", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_1 = ((__nm_btos(t_0)) as u64);
t_2 = k_strata_verification_lean_Lcg_below_48a167a6_u(a0, t_1);
t_3 = __nm_bofu(((t_2.f_0) as u128));
t_4 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_3.clone(), Big::S(0i64))) | (__nm_ble(t_4, t_3.clone())))) != 0 {
__nm_fail("strata.verification.lean.Lcg.pick", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_5 = {a1}[__nm_ix(((__nm_btos(t_3)) as u64))].clone();
return Tstd_Tuple2_66af64d6 { f_0: t_5, f_1: t_2.f_1 };
}

pub fn k_strata_verification_lean_RESERVED_FROM_4eef60dc(mut a0: u8) -> u64 {
return 1000000u64;
}

pub fn k_strata_verification_lean_ScenarioStream__1c8a4591(mut a0: u64) -> Tstrata_verification_lean_ScenarioStream {
let mut t_0: Tstrata_verification_lean_Generator = Tstrata_verification_lean_Generator::__nm_zero();
t_0 = k_strata_verification_lean_ScenarioStream__1c8a4591_k45804705();
return k_strata_verification_lean_ScenarioStream__9dd966ad_u(a0, t_0);
}

fn k_strata_verification_lean_ScenarioStream__1c8a4591_k45804705__nm_init() -> Tstrata_verification_lean_Generator {
return Tstrata_verification_lean_Generator { v: Arc::new(__nm_Tstrata_verification_lean_Generator::C0) };
}

pub fn k_strata_verification_lean_ScenarioStream__1c8a4591_k45804705() -> Tstrata_verification_lean_Generator { __nm_konst(431717569278775341u64, "k_strata_verification_lean_ScenarioStream__1c8a4591_k45804705", k_strata_verification_lean_ScenarioStream__1c8a4591_k45804705__nm_init) }

pub fn k_strata_verification_lean_ScenarioStream__33050b82_u(mut a0: Tstrata_verification_lean_ScenarioStream, mut a1: Big) -> Tstd_Tuple2_66602d5b {
let mut x_0: Big = Big::default();
let mut t_1: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstd_Tuple2_6d9f6a0b = Tstd_Tuple2_6d9f6a0b::__nm_zero();
let mut t_4: Tstd_Tuple2_6d9f6a0b = Tstd_Tuple2_6d9f6a0b::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_9: Arc<String> = Arc::new(String::new());
let mut r_10: Tstd_Tuple2_6d9f6a0b = Tstd_Tuple2_6d9f6a0b::__nm_zero();
let mut t_11: Tstrata_verification_lean_ScenarioStream = Tstrata_verification_lean_ScenarioStream::__nm_zero();
x_0 = __nm_badd(a0.f_1.clone(), a1);
t_1 = k_std_array_range_b5e8a0dd_u(a0.f_1, x_0.clone());
t_2 = k_strata_verification_lean_ScenarioStream__33050b82_u_k2f70c09c();
t_3 = Tstd_Tuple2_6d9f6a0b { f_0: a0.f_0, f_1: t_2 };
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_1.len() as u64);
'l_L_8: loop {
__nm_tick("strata.verification.lean.ScenarioStream.batch");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_1[__nm_ix(t_6)].clone();
{ let __nm_s = a0.f_3.clone();
match &*__nm_s.v {
__nm_Tstrata_verification_lean_Generator::C0 => {
r_10 = k_strata_verification_lean_write_scenario_08f568bd_u(t_4.f_0, t_5, t_4.f_1);
}
__nm_Tstrata_verification_lean_Generator::C1 => {
t_9 = k_strata_verification_lean_write_full_scen_330aa8b4_u(a0.f_2.clone(), t_5, t_4.f_1);
r_10 = Tstd_Tuple2_6d9f6a0b { f_0: t_4.f_0, f_1: t_9 };
}
_ => {
__nm_trap();
}
}
}
t_4 = r_10;
t_6 = (t_6).wrapping_add(1u64);
}
t_11 = Tstrata_verification_lean_ScenarioStream { f_0: t_4.f_0, f_1: x_0, f_2: a0.f_2, f_3: a0.f_3 };
return Tstd_Tuple2_66602d5b { f_0: t_4.f_1, f_1: t_11 };
}

fn k_strata_verification_lean_ScenarioStream__33050b82_u_k2f70c09c__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_verification_lean_ScenarioStream__33050b82_u_k2f70c09c() -> Arc<String> { __nm_konst(18258675947965699776u64, "k_strata_verification_lean_ScenarioStream__33050b82_u_k2f70c09c", k_strata_verification_lean_ScenarioStream__33050b82_u_k2f70c09c__nm_init) }

pub fn k_strata_verification_lean_ScenarioStream__9dd966ad_u(mut a0: u64, mut a1: Tstrata_verification_lean_Generator) -> Tstrata_verification_lean_ScenarioStream {
let mut t_0: Tstrata_verification_lean_Lcg = Tstrata_verification_lean_Lcg::__nm_zero();
let mut t_1: Big = Big::default();
t_0 = Tstrata_verification_lean_Lcg { f_0: a0 };
t_1 = Big::S(0i64);
return Tstrata_verification_lean_ScenarioStream { f_0: t_0, f_1: t_1, f_2: a0, f_3: a1 };
}

pub fn k_strata_verification_lean_field_def_0dfa2c22_u(mut a0: u64, mut a1: u8) -> Tstrata_types_FieldDef {
let mut t_0: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Big = Big::default();
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_6: u8 = 0u8;
let mut t_7: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_8: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_9: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut t_10: Tstd_Option_256324a5 = Tstd_Option_256324a5::__nm_zero();
let mut t_11: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
t_0 = k_strata_verification_lean_field_id_86ce08b0(a0);
t_1 = k_strata_verification_lean_field_def_0dfa2c22_u_k785d118a();
t_2 = __nm_bofu(((a0) as u128));
t_3 = __nm_bdec(t_2);
t_4 = __nm_cat(t_1, &*{t_3});
t_5 = k_strata_verification_lean_field_type_374e3816(a0);
t_6 = (((a0) == (10u64)) as u8);
t_7 = k_strata_verification_lean_item_default_38cdd556(a0);
t_8 = k_strata_verification_lean_item_read_d576ef0b(a0);
t_9 = k_strata_verification_lean_field_def_0dfa2c22_u_kc4474090();
t_10 = k_strata_verification_lean_field_def_0dfa2c22_u_kdf6e0eb7();
t_11 = k_strata_verification_lean_field_def_0dfa2c22_u_k1960bdd6();
return Tstrata_types_FieldDef { f_0: t_0, f_1: t_4, f_2: t_5, f_3: a1, f_4: t_6, f_5: t_7, f_6: t_8, f_7: t_9, f_8: t_10, f_9: t_11 };
}

fn k_strata_verification_lean_field_def_0dfa2c22_u_k1960bdd6__nm_init() -> Tstd_Option_28e54c83 {
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
}

pub fn k_strata_verification_lean_field_def_0dfa2c22_u_k1960bdd6() -> Tstd_Option_28e54c83 { __nm_konst(12042331363187021677u64, "k_strata_verification_lean_field_def_0dfa2c22_u_k1960bdd6", k_strata_verification_lean_field_def_0dfa2c22_u_k1960bdd6__nm_init) }

fn k_strata_verification_lean_field_def_0dfa2c22_u_k785d118a__nm_init() -> Arc<String> {
return Arc::new(String::from("f"));
}

pub fn k_strata_verification_lean_field_def_0dfa2c22_u_k785d118a() -> Arc<String> { __nm_konst(13102451896482119208u64, "k_strata_verification_lean_field_def_0dfa2c22_u_k785d118a", k_strata_verification_lean_field_def_0dfa2c22_u_k785d118a__nm_init) }

fn k_strata_verification_lean_field_def_0dfa2c22_u_kc4474090__nm_init() -> Tstd_Option_d492c3dc {
return Tstd_Option_d492c3dc { v: Arc::new(__nm_Tstd_Option_d492c3dc::C0) };
}

pub fn k_strata_verification_lean_field_def_0dfa2c22_u_kc4474090() -> Tstd_Option_d492c3dc { __nm_konst(3714630993741756374u64, "k_strata_verification_lean_field_def_0dfa2c22_u_kc4474090", k_strata_verification_lean_field_def_0dfa2c22_u_kc4474090__nm_init) }

fn k_strata_verification_lean_field_def_0dfa2c22_u_kdf6e0eb7__nm_init() -> Tstd_Option_256324a5 {
return Tstd_Option_256324a5 { v: Arc::new(__nm_Tstd_Option_256324a5::C0) };
}

pub fn k_strata_verification_lean_field_def_0dfa2c22_u_kdf6e0eb7() -> Tstd_Option_256324a5 { __nm_konst(13977119119869087370u64, "k_strata_verification_lean_field_def_0dfa2c22_u_kdf6e0eb7", k_strata_verification_lean_field_def_0dfa2c22_u_kdf6e0eb7__nm_init) }

pub fn k_strata_verification_lean_field_id_86ce08b0(mut a0: u64) -> Tstrata_types_FieldId {
let mut t_0: u8 = 0u8;
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Big = Big::default();
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Big = Big::default();
let mut t_6: Arc<String> = Arc::new(String::new());
let mut r_7: Arc<String> = Arc::new(String::new());
let mut t_8: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_9: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_10: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_11: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_12: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
t_0 = (((a0) < (10u64)) as u8);
if (t_0) != 0 {
t_1 = k_strata_verification_lean_field_id_86ce08b0_k35b77c72();
t_2 = __nm_bofu(((a0) as u128));
t_3 = __nm_bdec(t_2);
r_7 = __nm_cat(t_1, &*{t_3});
} else {
t_4 = k_strata_verification_lean_field_id_86ce08b0_k357f2938();
t_5 = __nm_bofu(((a0) as u128));
t_6 = __nm_bdec(t_5);
r_7 = __nm_cat(t_4, &*{t_6});
}
t_8 = k_strata_kernel_model_FieldId_new_e8fb91f0(r_7);
{ let __nm_s = t_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_9 = __f0;
r_12 = v_9;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_10 = __f0;
__nm_fail("strata.verification.lean.field_id", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_12 = r_11;
}
_ => {
__nm_trap();
}
}
}
return r_12;
}

fn k_strata_verification_lean_field_id_86ce08b0_k357f2938__nm_init() -> Arc<String> {
return Arc::new(String::from("f"));
}

pub fn k_strata_verification_lean_field_id_86ce08b0_k357f2938() -> Arc<String> { __nm_konst(9623014275797456090u64, "k_strata_verification_lean_field_id_86ce08b0_k357f2938", k_strata_verification_lean_field_id_86ce08b0_k357f2938__nm_init) }

fn k_strata_verification_lean_field_id_86ce08b0_k35b77c72__nm_init() -> Arc<String> {
return Arc::new(String::from("f0"));
}

pub fn k_strata_verification_lean_field_id_86ce08b0_k35b77c72() -> Arc<String> { __nm_konst(15682540638859457988u64, "k_strata_verification_lean_field_id_86ce08b0_k35b77c72", k_strata_verification_lean_field_id_86ce08b0_k35b77c72__nm_init) }

pub fn k_strata_verification_lean_field_tokens_0bd5f7df(mut a0: Tstrata_verification_lean_Lcg) -> Tstd_Tuple2_66af64d6 {
let mut t_0: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_2: Tstd_Tuple2_2679c202 = Tstd_Tuple2_2679c202::__nm_zero();
let mut t_3: Tstd_Tuple2_2679c202 = Tstd_Tuple2_2679c202::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: u8 = 0u8;
let mut t_9: Tstd_Tuple2_4d246892 = Tstd_Tuple2_4d246892::__nm_zero();
let mut t_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
let mut t_12: Tstd_Tuple2_4d246892 = Tstd_Tuple2_4d246892::__nm_zero();
let mut t_13: u8 = 0u8;
let mut r_14: Tstd_Tuple2_f6d9fba0 = Tstd_Tuple2_f6d9fba0::__nm_zero();
let mut t_15: Tstd_Tuple2_66af64d6 = Tstd_Tuple2_66af64d6::__nm_zero();
let mut t_16: Big = Big::default();
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_22: Tstd_Tuple2_2679c202 = Tstd_Tuple2_2679c202::__nm_zero();
let mut t_23: Tstd_Tuple2_4d246892 = Tstd_Tuple2_4d246892::__nm_zero();
let mut t_24: u8 = 0u8;
let mut t_25: Arc<String> = Arc::new(String::new());
let mut r_26: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_27: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_28: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_29: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: u64 = 0u64;
let mut t_32: u64 = 0u64;
let mut v_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut r_38: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_39: Arc<String> = Arc::new(String::new());
let mut r_40: Arc<String> = Arc::new(String::new());
t_0 = k_strata_verification_lean_field_tokens_0bd5f7df_k9fc2e7dd();
t_1 = k_strata_verification_lean_field_tokens_0bd5f7df_k39fe4f6d();
t_2 = Tstd_Tuple2_2679c202 { f_0: t_1, f_1: a0 };
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_0.len() as u64);
'l_L_7: loop {
__nm_tick("strata.verification.lean.field_tokens");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_0[__nm_ix(t_5)].clone();
t_8 = (((t_4) == (1u64)) as u8);
if (t_8) != 0 {
t_9 = k_strata_verification_lean_Lcg_below_48a167a6_u(t_3.f_1, 8u64);
t_10 = (((t_9.f_0) == (0u64)) as u8);
t_11 = ((t_10) ^ (1u8));
r_14 = Tstd_Tuple2_f6d9fba0 { f_0: t_11, f_1: t_9.f_1 };
} else {
t_12 = k_strata_verification_lean_Lcg_below_48a167a6_u(t_3.f_1, 2u64);
t_13 = (((t_12.f_0) == (0u64)) as u8);
r_14 = Tstd_Tuple2_f6d9fba0 { f_0: t_13, f_1: t_12.f_1 };
}
if (r_14.f_0) != 0 {
t_15 = k_strata_verification_lean_value_token_911cc50d_u(r_14.f_1, t_4);
t_16 = __nm_bofu(((t_4) as u128));
t_17 = __nm_bdec(t_16);
t_18 = k_strata_verification_lean_field_tokens_0bd5f7df_ke29bcba6();
t_19 = __nm_cat(t_17, &*{t_18});
t_20 = __nm_cat(t_19, &*{t_15.f_0});
t_21 = { let mut __t = t_3.f_0; let __v = t_20; __nm_push("strata.verification.lean.field_tokens", &mut __t, __v); __t };
r_22 = Tstd_Tuple2_2679c202 { f_0: t_21, f_1: t_15.f_1 };
} else {
r_22 = Tstd_Tuple2_2679c202 { f_0: t_3.f_0, f_1: r_14.f_1 };
}
t_3 = r_22;
t_5 = (t_5).wrapping_add(1u64);
}
t_23 = k_strata_verification_lean_Lcg_below_48a167a6_u(t_3.f_1, 25u64);
t_24 = (((t_23.f_0) == (0u64)) as u8);
if (t_24) != 0 {
t_25 = k_strata_verification_lean_field_tokens_0bd5f7df_k714a5698();
r_26 = { let mut __t = t_3.f_0; let __v = t_25; __nm_push("strata.verification.lean.field_tokens", &mut __t, __v); __t };
} else {
r_26 = t_3.f_0;
}
x_27 = r_26;
t_28 = k_strata_verification_lean_field_tokens_0bd5f7df_k1332f943();
t_29 = t_28;
t_31 = 0u64;
t_32 = (x_27.len() as u64);
'l_L_33: loop {
__nm_tick("strata.verification.lean.field_tokens");
if ((((t_31) >= (t_32)) as u8)) != 0 {
break 'l_L_33;
} else {
}
t_30 = x_27[__nm_ix(t_31)].clone();
{ let __nm_s = t_29;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_38 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_30)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_34 = __f0;
t_35 = k_strata_verification_lean_field_tokens_0bd5f7df_kde396ab0();
t_36 = __nm_cat(v_34, &*{t_35});
t_37 = __nm_cat(t_36, &*{t_30});
r_38 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_37)) };
}
_ => {
__nm_trap();
}
}
}
t_29 = r_38;
t_31 = (t_31).wrapping_add(1u64);
}
{ let __nm_s = t_29;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_40 = k_strata_verification_lean_field_tokens_0bd5f7df_kc71a5964();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_39 = __f0;
r_40 = v_39;
}
_ => {
__nm_trap();
}
}
}
return Tstd_Tuple2_66af64d6 { f_0: r_40, f_1: t_23.f_1 };
}

fn k_strata_verification_lean_field_tokens_0bd5f7df_k1332f943__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_verification_lean_field_tokens_0bd5f7df_k1332f943() -> Tstd_Option_ac72a09a { __nm_konst(17968167005677008887u64, "k_strata_verification_lean_field_tokens_0bd5f7df_k1332f943", k_strata_verification_lean_field_tokens_0bd5f7df_k1332f943__nm_init) }

fn k_strata_verification_lean_field_tokens_0bd5f7df_k39fe4f6d__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_verification_lean_field_tokens_0bd5f7df_k39fe4f6d() -> Arc<Vec<Arc<String>>> { __nm_konst(17039907225020785713u64, "k_strata_verification_lean_field_tokens_0bd5f7df_k39fe4f6d", k_strata_verification_lean_field_tokens_0bd5f7df_k39fe4f6d__nm_init) }

fn k_strata_verification_lean_field_tokens_0bd5f7df_k714a5698__nm_init() -> Arc<String> {
return Arc::new(String::from("9=s:oak"));
}

pub fn k_strata_verification_lean_field_tokens_0bd5f7df_k714a5698() -> Arc<String> { __nm_konst(15822867140992430637u64, "k_strata_verification_lean_field_tokens_0bd5f7df_k714a5698", k_strata_verification_lean_field_tokens_0bd5f7df_k714a5698__nm_init) }

fn k_strata_verification_lean_field_tokens_0bd5f7df_k9fc2e7dd__nm_init() -> Arc<Vec<u64>> {
let mut t_0: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<u64>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<u64>::new());
t_1 = { let mut __t = t_0; let __v = 1u64; __nm_push("strata.verification.lean.field_tokens", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = 2u64; __nm_push("strata.verification.lean.field_tokens", &mut __t, __v); __t };
return { let mut __t = t_2; let __v = 3u64; __nm_push("strata.verification.lean.field_tokens", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_field_tokens_0bd5f7df_k9fc2e7dd() -> Arc<Vec<u64>> { __nm_konst(27280778436199484u64, "k_strata_verification_lean_field_tokens_0bd5f7df_k9fc2e7dd", k_strata_verification_lean_field_tokens_0bd5f7df_k9fc2e7dd__nm_init) }

fn k_strata_verification_lean_field_tokens_0bd5f7df_kc71a5964__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_verification_lean_field_tokens_0bd5f7df_kc71a5964() -> Arc<String> { __nm_konst(2948354716425862995u64, "k_strata_verification_lean_field_tokens_0bd5f7df_kc71a5964", k_strata_verification_lean_field_tokens_0bd5f7df_kc71a5964__nm_init) }

fn k_strata_verification_lean_field_tokens_0bd5f7df_kde396ab0__nm_init() -> Arc<String> {
return Arc::new(String::from(" "));
}

pub fn k_strata_verification_lean_field_tokens_0bd5f7df_kde396ab0() -> Arc<String> { __nm_konst(6942297759505192757u64, "k_strata_verification_lean_field_tokens_0bd5f7df_kde396ab0", k_strata_verification_lean_field_tokens_0bd5f7df_kde396ab0__nm_init) }

fn k_strata_verification_lean_field_tokens_0bd5f7df_ke29bcba6__nm_init() -> Arc<String> {
return Arc::new(String::from("="));
}

pub fn k_strata_verification_lean_field_tokens_0bd5f7df_ke29bcba6() -> Arc<String> { __nm_konst(1531671442026172440u64, "k_strata_verification_lean_field_tokens_0bd5f7df_ke29bcba6", k_strata_verification_lean_field_tokens_0bd5f7df_ke29bcba6__nm_init) }

pub fn k_strata_verification_lean_field_type_374e3816(mut a0: u64) -> Tstrata_types_FieldType {
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_2: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut t_3: u8 = 0u8;
let mut t_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_5: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut t_6: u8 = 0u8;
let mut t_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_8: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut t_9: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut t_13: u8 = 0u8;
let mut t_14: u8 = 0u8;
let mut t_15: u8 = 0u8;
let mut t_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_17: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut t_18: u8 = 0u8;
let mut t_19: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_20: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut t_21: u8 = 0u8;
let mut t_22: u8 = 0u8;
let mut t_23: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_24: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut t_25: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_26: u8 = 0u8;
let mut t_27: u8 = 0u8;
let mut r_28: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut r_29: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut r_30: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut r_31: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut r_32: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut r_33: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut r_34: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut r_35: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut r_36: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut r_37: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut r_38: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut r_39: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
t_0 = (((a0) == (11u64)) as u8);
if (t_0) != 0 {
t_1 = k_strata_verification_lean_part_4e1f474d(0u8);
t_2 = k_strata_verification_lean_field_type_374e3816_kc840f4a9();
r_39 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C4(t_1, t_2)) };
} else {
t_3 = (((a0) == (12u64)) as u8);
if (t_3) != 0 {
t_4 = k_strata_verification_lean_part_4e1f474d(0u8);
t_5 = k_strata_verification_lean_field_type_374e3816_k2c875752();
r_38 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C4(t_4, t_5)) };
} else {
t_6 = (((a0) == (0u64)) as u8);
if (t_6) != 0 {
t_7 = k_strata_verification_lean_item_b13d8266(0u8);
t_8 = k_strata_verification_lean_field_type_374e3816_kc840f4a9();
t_9 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C4(t_7, t_8)) };
r_37 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C5(t_9)) };
} else {
t_10 = (((a0) == (1u64)) as u8);
if (t_10) != 0 {
r_36 = k_strata_verification_lean_field_type_374e3816_k9ac3939a();
} else {
t_11 = (((a0) == (2u64)) as u8);
t_12 = (((a0) == (6u64)) as u8);
t_13 = ((t_11) | (t_12));
if (t_13) != 0 {
r_35 = k_strata_verification_lean_field_type_374e3816_k4174ac10();
} else {
t_14 = (((a0) == (3u64)) as u8);
if (t_14) != 0 {
r_34 = k_strata_verification_lean_field_type_374e3816_k9bbf2731();
} else {
t_15 = (((a0) == (4u64)) as u8);
if (t_15) != 0 {
t_16 = k_strata_verification_lean_item_b13d8266(0u8);
t_17 = k_strata_verification_lean_field_type_374e3816_k2c875752();
r_33 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C4(t_16, t_17)) };
} else {
t_18 = (((a0) == (5u64)) as u8);
if (t_18) != 0 {
t_19 = k_strata_verification_lean_item_b13d8266(0u8);
t_20 = k_strata_verification_lean_field_type_374e3816_kc840f4a9();
r_32 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C4(t_19, t_20)) };
} else {
t_21 = (((a0) == (7u64)) as u8);
if (t_21) != 0 {
r_31 = k_strata_verification_lean_field_type_374e3816_kcbd47d13();
} else {
t_22 = (((a0) == (8u64)) as u8);
if (t_22) != 0 {
t_23 = k_strata_verification_lean_item_b13d8266(0u8);
t_24 = k_strata_verification_lean_field_type_374e3816_k2c875752();
t_25 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C4(t_23, t_24)) };
r_30 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C5(t_25)) };
} else {
t_26 = (((a0) == (9u64)) as u8);
if (t_26) != 0 {
r_29 = k_strata_verification_lean_field_type_374e3816_k9ac3939a();
} else {
t_27 = (((a0) == (10u64)) as u8);
if (t_27) != 0 {
r_28 = k_strata_verification_lean_field_type_374e3816_k9ac3939a();
} else {
r_28 = k_strata_verification_lean_field_type_374e3816_k9bbf2731();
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

fn k_strata_verification_lean_field_type_374e3816_k2c875752__nm_init() -> Tstrata_types_OnDelete {
return Tstrata_types_OnDelete { v: Arc::new(__nm_Tstrata_types_OnDelete::C1) };
}

pub fn k_strata_verification_lean_field_type_374e3816_k2c875752() -> Tstrata_types_OnDelete { __nm_konst(16925952726544161090u64, "k_strata_verification_lean_field_type_374e3816_k2c875752", k_strata_verification_lean_field_type_374e3816_k2c875752__nm_init) }

fn k_strata_verification_lean_field_type_374e3816_k4174ac10__nm_init() -> Tstrata_types_FieldType {
return Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C1) };
}

pub fn k_strata_verification_lean_field_type_374e3816_k4174ac10() -> Tstrata_types_FieldType { __nm_konst(1028012265311088833u64, "k_strata_verification_lean_field_type_374e3816_k4174ac10", k_strata_verification_lean_field_type_374e3816_k4174ac10__nm_init) }

fn k_strata_verification_lean_field_type_374e3816_k9ac3939a__nm_init() -> Tstrata_types_FieldType {
return Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C0) };
}

pub fn k_strata_verification_lean_field_type_374e3816_k9ac3939a() -> Tstrata_types_FieldType { __nm_konst(4952741145791583947u64, "k_strata_verification_lean_field_type_374e3816_k9ac3939a", k_strata_verification_lean_field_type_374e3816_k9ac3939a__nm_init) }

fn k_strata_verification_lean_field_type_374e3816_k9bbf2731__nm_init() -> Tstrata_types_FieldType {
return Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C2) };
}

pub fn k_strata_verification_lean_field_type_374e3816_k9bbf2731() -> Tstrata_types_FieldType { __nm_konst(18033365465700453174u64, "k_strata_verification_lean_field_type_374e3816_k9bbf2731", k_strata_verification_lean_field_type_374e3816_k9bbf2731__nm_init) }

fn k_strata_verification_lean_field_type_374e3816_kc840f4a9__nm_init() -> Tstrata_types_OnDelete {
return Tstrata_types_OnDelete { v: Arc::new(__nm_Tstrata_types_OnDelete::C0) };
}

pub fn k_strata_verification_lean_field_type_374e3816_kc840f4a9() -> Tstrata_types_OnDelete { __nm_konst(1039286166214979447u64, "k_strata_verification_lean_field_type_374e3816_kc840f4a9", k_strata_verification_lean_field_type_374e3816_kc840f4a9__nm_init) }

fn k_strata_verification_lean_field_type_374e3816_kcbd47d13__nm_init() -> Tstrata_types_FieldType {
let mut t_0: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
t_0 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C0) };
return Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C5(t_0)) };
}

pub fn k_strata_verification_lean_field_type_374e3816_kcbd47d13() -> Tstrata_types_FieldType { __nm_konst(252263870474477716u64, "k_strata_verification_lean_field_type_374e3816_kcbd47d13", k_strata_verification_lean_field_type_374e3816_kcbd47d13__nm_init) }

pub fn k_strata_verification_lean_fixture_automat_22d1aad7_u(mut a0: u64, mut a1: u64, mut a2: Arc<Vec<u64>>, mut a3: Tstd_Option_28e54c83, mut a4: Tstd_Option_7689685b) -> Tstrata_types_AutomationDef {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Big = Big::default();
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Tstrata_types_Result_0b321b9f = Tstrata_types_Result_0b321b9f::__nm_zero();
let mut v_5: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_6: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_7: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut r_8: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut x_9: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Tstrata_types_Result_d19aec26 = Tstrata_types_Result_d19aec26::__nm_zero();
let mut v_12: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_13: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_14: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut r_15: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut x_16: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Big = Big::default();
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_23: Arc<dyn Fn(u64) -> Tstrata_types_RoleId> = (Arc::new(|_p0: u64| -> Tstrata_types_RoleId { __nm_trap() }) as Arc<dyn Fn(u64) -> Tstrata_types_RoleId>);
let mut t_24: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_25: u64 = 0u64;
let mut t_26: u64 = 0u64;
let mut t_28: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_29: Tstrata_types_RunAs = Tstrata_types_RunAs::__nm_zero();
let mut t_30: Tstrata_types_AutomationStepDef = Tstrata_types_AutomationStepDef::__nm_zero();
let mut t_31: Tstd_Map_24ea284f = Tstd_Map_24ea284f::__nm_zero();
let mut t_32: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_33: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_34: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_35: Tstd_Option_9106fc70 = Tstd_Option_9106fc70::__nm_zero();
t_0 = k_strata_verification_lean_fixture_automat_22d1aad7_u_k8f473e75();
t_1 = __nm_bofu(((a0) as u128));
t_2 = __nm_bdec(t_1);
t_3 = __nm_cat(t_0, &*{t_2});
t_4 = k_strata_kernel_model_WorkflowId_new_3c628c64(t_3);
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0b321b9f::C0(__f0) => {
v_5 = __f0;
r_8 = v_5;
}
__nm_Tstrata_types_Result_0b321b9f::C1(__f0) => {
v_6 = __f0;
__nm_fail("strata.verification.lean.fixture_automation", &*{Arc::new(String::from("the automation id is valid"))});
r_8 = r_7;
}
_ => {
__nm_trap();
}
}
}
x_9 = r_8;
t_10 = k_strata_verification_lean_fixture_automat_22d1aad7_u_kf76f1d51();
t_11 = k_strata_kernel_model_StepName_new_c7430468(t_10);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d19aec26::C0(__f0) => {
v_12 = __f0;
r_15 = v_12;
}
__nm_Tstrata_types_Result_d19aec26::C1(__f0) => {
v_13 = __f0;
__nm_fail("strata.verification.lean.fixture_automation", &*{Arc::new(String::from("the step name is valid"))});
r_15 = r_14;
}
_ => {
__nm_trap();
}
}
}
x_16 = r_15;
t_17 = k_strata_verification_lean_fixture_automat_22d1aad7_u_k61bd1174();
t_18 = __nm_bofu(((a0) as u128));
t_19 = __nm_bdec(t_18);
t_20 = __nm_cat(t_17, &*{t_19});
t_21 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_23 = { (Arc::new(move |_a0: u64| -> Tstrata_types_RoleId { k_strata_verification_lean_fixture_automat_22d1aad7_u_l_22(_a0) }) as Arc<dyn Fn(u64) -> Tstrata_types_RoleId>) };
t_24 = Arc::new(Vec::<Tstrata_types_RoleId>::new());
t_25 = 0u64;
t_26 = (a2.len() as u64);
'l_L_27: loop {
__nm_tick("strata.verification.lean.fixture_automation");
if ((((t_25) >= (t_26)) as u8)) != 0 {
break 'l_L_27;
} else {
}
{ let __v = (&*(t_23.clone()))(a2[__nm_ix(t_25)].clone()); __nm_push("strata.verification.lean.fixture_automation", &mut t_24, __v); }
t_25 = (t_25).wrapping_add(1u64);
}
t_28 = k_std_set_of_array_d69bd383_u(t_21, t_24);
t_29 = Tstrata_types_RunAs { f_0: t_28 };
t_30 = k_strata_verification_lean_fixture_automat_22d1aad7_u_k3de97185();
t_31 = k_std_map_singleton_cafe3af6_u(x_16.clone(), t_30);
t_32 = k_strata_verification_lean_principal_id_757ee9eb(a1);
t_33 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(t_32)) };
t_34 = k_strata_verification_lean_fixture_automat_22d1aad7_u_kc61e8b74();
t_35 = k_strata_verification_lean_fixture_automat_22d1aad7_u_kc217558c();
return Tstrata_types_AutomationDef { f_0: x_9, f_1: t_20, f_2: t_29, f_3: a3, f_4: x_16, f_5: t_31, f_6: t_33, f_7: t_34, f_8: t_35, f_9: a4 };
}

fn k_strata_verification_lean_fixture_automat_22d1aad7_u_k3de97185__nm_init() -> Tstrata_types_AutomationStepDef {
let mut t_0: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut t_1: Tstd_Option_aee9d329 = Tstd_Option_aee9d329::__nm_zero();
let mut t_2: Tstd_Option_8bec8ae4 = Tstd_Option_8bec8ae4::__nm_zero();
let mut t_3: Tstd_Option_a74aeb0f = Tstd_Option_a74aeb0f::__nm_zero();
let mut t_4: Tstd_Option_aee9d329 = Tstd_Option_aee9d329::__nm_zero();
t_0 = Tstrata_types_AutomationStep { v: Arc::new(__nm_Tstrata_types_AutomationStep::C13) };
t_1 = Tstd_Option_aee9d329 { v: Arc::new(__nm_Tstd_Option_aee9d329::C0) };
t_2 = Tstd_Option_8bec8ae4 { v: Arc::new(__nm_Tstd_Option_8bec8ae4::C0) };
t_3 = Tstd_Option_a74aeb0f { v: Arc::new(__nm_Tstd_Option_a74aeb0f::C0) };
t_4 = Tstd_Option_aee9d329 { v: Arc::new(__nm_Tstd_Option_aee9d329::C0) };
return Tstrata_types_AutomationStepDef { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3, f_4: t_4 };
}

pub fn k_strata_verification_lean_fixture_automat_22d1aad7_u_k3de97185() -> Tstrata_types_AutomationStepDef { __nm_konst(13460967296895943456u64, "k_strata_verification_lean_fixture_automat_22d1aad7_u_k3de97185", k_strata_verification_lean_fixture_automat_22d1aad7_u_k3de97185__nm_init) }

fn k_strata_verification_lean_fixture_automat_22d1aad7_u_k61bd1174__nm_init() -> Arc<String> {
return Arc::new(String::from("Automation "));
}

pub fn k_strata_verification_lean_fixture_automat_22d1aad7_u_k61bd1174() -> Arc<String> { __nm_konst(5147365163662611044u64, "k_strata_verification_lean_fixture_automat_22d1aad7_u_k61bd1174", k_strata_verification_lean_fixture_automat_22d1aad7_u_k61bd1174__nm_init) }

fn k_strata_verification_lean_fixture_automat_22d1aad7_u_k8f473e75__nm_init() -> Arc<String> {
return Arc::new(String::from("w"));
}

pub fn k_strata_verification_lean_fixture_automat_22d1aad7_u_k8f473e75() -> Arc<String> { __nm_konst(3419357561777121818u64, "k_strata_verification_lean_fixture_automat_22d1aad7_u_k8f473e75", k_strata_verification_lean_fixture_automat_22d1aad7_u_k8f473e75__nm_init) }

fn k_strata_verification_lean_fixture_automat_22d1aad7_u_kc217558c__nm_init() -> Tstd_Option_9106fc70 {
return Tstd_Option_9106fc70 { v: Arc::new(__nm_Tstd_Option_9106fc70::C0) };
}

pub fn k_strata_verification_lean_fixture_automat_22d1aad7_u_kc217558c() -> Tstd_Option_9106fc70 { __nm_konst(12881561250946585631u64, "k_strata_verification_lean_fixture_automat_22d1aad7_u_kc217558c", k_strata_verification_lean_fixture_automat_22d1aad7_u_kc217558c__nm_init) }

fn k_strata_verification_lean_fixture_automat_22d1aad7_u_kc61e8b74__nm_init() -> Tstd_Option_b2614e51 {
return Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) };
}

pub fn k_strata_verification_lean_fixture_automat_22d1aad7_u_kc61e8b74() -> Tstd_Option_b2614e51 { __nm_konst(16942564958892699774u64, "k_strata_verification_lean_fixture_automat_22d1aad7_u_kc61e8b74", k_strata_verification_lean_fixture_automat_22d1aad7_u_kc61e8b74__nm_init) }

fn k_strata_verification_lean_fixture_automat_22d1aad7_u_kf76f1d51__nm_init() -> Arc<String> {
return Arc::new(String::from("done"));
}

pub fn k_strata_verification_lean_fixture_automat_22d1aad7_u_kf76f1d51() -> Arc<String> { __nm_konst(12755742731125428728u64, "k_strata_verification_lean_fixture_automat_22d1aad7_u_kf76f1d51", k_strata_verification_lean_fixture_automat_22d1aad7_u_kf76f1d51__nm_init) }

pub fn k_strata_verification_lean_fixture_automat_22d1aad7_u_l_22(mut a0: u64) -> Tstrata_types_RoleId {
return k_strata_verification_lean_role_id_4f85ac18(a0);
}

pub fn k_strata_verification_lean_fixture_automat_5fd7ab3b(mut a0: u64) -> Arc<Vec<Tstrata_types_SchemaChange>> {
let mut t_0: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_2: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_3: Tstd_Option_7689685b = Tstd_Option_7689685b::__nm_zero();
let mut t_4: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_5: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_8: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_9: Tstd_Option_7689685b = Tstd_Option_7689685b::__nm_zero();
let mut t_10: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_11: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_12: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_13: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_14: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_15: Tstd_Option_7689685b = Tstd_Option_7689685b::__nm_zero();
let mut t_16: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_17: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_18: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_19: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_20: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_21: Tstd_Option_7689685b = Tstd_Option_7689685b::__nm_zero();
let mut t_22: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_23: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_24: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_25: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_26: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_27: Tstd_Option_7689685b = Tstd_Option_7689685b::__nm_zero();
let mut t_28: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_29: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
t_0 = k_strata_verification_lean_fixture_automat_5fd7ab3b_ka6dd2130();
t_1 = k_strata_verification_lean_fixture_automat_5fd7ab3b_k2a86a5be();
t_2 = k_strata_verification_lean_fixture_automat_5fd7ab3b_k62dd50d1();
t_3 = k_strata_verification_lean_fixture_automat_5fd7ab3b_k3ad94216();
t_4 = k_strata_verification_lean_fixture_automat_22d1aad7_u(1u64, a0, t_1, t_2, t_3);
t_5 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C18(t_4)) };
t_6 = { let mut __t = t_0; let __v = t_5; __nm_push("strata.verification.lean.fixture_automation_changes", &mut __t, __v); __t };
t_7 = k_strata_verification_lean_fixture_automat_5fd7ab3b_k1f40de96();
t_8 = k_strata_verification_lean_fixture_automat_5fd7ab3b_kdab0de64();
t_9 = k_strata_verification_lean_fixture_automat_5fd7ab3b_k3ad94216();
t_10 = k_strata_verification_lean_fixture_automat_22d1aad7_u(2u64, a0, t_7, t_8, t_9);
t_11 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C18(t_10)) };
t_12 = { let mut __t = t_6; let __v = t_11; __nm_push("strata.verification.lean.fixture_automation_changes", &mut __t, __v); __t };
t_13 = k_strata_verification_lean_fixture_automat_5fd7ab3b_k1f40de96();
t_14 = k_strata_verification_lean_fixture_automat_5fd7ab3b_k42cb0b66();
t_15 = k_strata_verification_lean_fixture_automat_5fd7ab3b_k3ad94216();
t_16 = k_strata_verification_lean_fixture_automat_22d1aad7_u(3u64, a0, t_13, t_14, t_15);
t_17 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C18(t_16)) };
t_18 = { let mut __t = t_12; let __v = t_17; __nm_push("strata.verification.lean.fixture_automation_changes", &mut __t, __v); __t };
t_19 = k_strata_verification_lean_fixture_automat_5fd7ab3b_k2a86a5be();
t_20 = k_strata_verification_lean_fixture_automat_5fd7ab3b_k62dd50d1();
t_21 = k_strata_verification_lean_fixture_automat_5fd7ab3b_kf2594173();
t_22 = k_strata_verification_lean_fixture_automat_22d1aad7_u(4u64, a0, t_19, t_20, t_21);
t_23 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C18(t_22)) };
t_24 = { let mut __t = t_18; let __v = t_23; __nm_push("strata.verification.lean.fixture_automation_changes", &mut __t, __v); __t };
t_25 = k_strata_verification_lean_fixture_automat_5fd7ab3b_k42605a99();
t_26 = k_strata_verification_lean_fixture_automat_5fd7ab3b_k62dd50d1();
t_27 = k_strata_verification_lean_fixture_automat_5fd7ab3b_k3ad94216();
t_28 = k_strata_verification_lean_fixture_automat_22d1aad7_u(5u64, a0, t_25, t_26, t_27);
t_29 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C18(t_28)) };
return { let mut __t = t_24; let __v = t_29; __nm_push("strata.verification.lean.fixture_automation_changes", &mut __t, __v); __t };
}

fn k_strata_verification_lean_fixture_automat_5fd7ab3b_k1f40de96__nm_init() -> Arc<Vec<u64>> {
let mut t_0: Arc<Vec<u64>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<u64>::new());
return { let mut __t = t_0; let __v = 2u64; __nm_push("strata.verification.lean.fixture_automation_changes", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_automat_5fd7ab3b_k1f40de96() -> Arc<Vec<u64>> { __nm_konst(17744355115168311107u64, "k_strata_verification_lean_fixture_automat_5fd7ab3b_k1f40de96", k_strata_verification_lean_fixture_automat_5fd7ab3b_k1f40de96__nm_init) }

fn k_strata_verification_lean_fixture_automat_5fd7ab3b_k2a86a5be__nm_init() -> Arc<Vec<u64>> {
let mut t_0: Arc<Vec<u64>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<u64>::new());
return { let mut __t = t_0; let __v = 3u64; __nm_push("strata.verification.lean.fixture_automation_changes", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_automat_5fd7ab3b_k2a86a5be() -> Arc<Vec<u64>> { __nm_konst(4607108409298863483u64, "k_strata_verification_lean_fixture_automat_5fd7ab3b_k2a86a5be", k_strata_verification_lean_fixture_automat_5fd7ab3b_k2a86a5be__nm_init) }

fn k_strata_verification_lean_fixture_automat_5fd7ab3b_k3ad94216__nm_init() -> Tstd_Option_7689685b {
return Tstd_Option_7689685b { v: Arc::new(__nm_Tstd_Option_7689685b::C0) };
}

pub fn k_strata_verification_lean_fixture_automat_5fd7ab3b_k3ad94216() -> Tstd_Option_7689685b { __nm_konst(11930075620987779262u64, "k_strata_verification_lean_fixture_automat_5fd7ab3b_k3ad94216", k_strata_verification_lean_fixture_automat_5fd7ab3b_k3ad94216__nm_init) }

fn k_strata_verification_lean_fixture_automat_5fd7ab3b_k42605a99__nm_init() -> Arc<Vec<u64>> {
let mut t_0: Arc<Vec<u64>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<u64>::new());
return { let mut __t = t_0; let __v = 0u64; __nm_push("strata.verification.lean.fixture_automation_changes", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_automat_5fd7ab3b_k42605a99() -> Arc<Vec<u64>> { __nm_konst(3869051968587032112u64, "k_strata_verification_lean_fixture_automat_5fd7ab3b_k42605a99", k_strata_verification_lean_fixture_automat_5fd7ab3b_k42605a99__nm_init) }

fn k_strata_verification_lean_fixture_automat_5fd7ab3b_k42cb0b66__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
t_0 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(Arc::new(String::from("transition")))) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_0)) };
}

pub fn k_strata_verification_lean_fixture_automat_5fd7ab3b_k42cb0b66() -> Tstd_Option_28e54c83 { __nm_konst(13389944344122515838u64, "k_strata_verification_lean_fixture_automat_5fd7ab3b_k42cb0b66", k_strata_verification_lean_fixture_automat_5fd7ab3b_k42cb0b66__nm_init) }

fn k_strata_verification_lean_fixture_automat_5fd7ab3b_k62dd50d1__nm_init() -> Tstd_Option_28e54c83 {
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
}

pub fn k_strata_verification_lean_fixture_automat_5fd7ab3b_k62dd50d1() -> Tstd_Option_28e54c83 { __nm_konst(6127833946590184307u64, "k_strata_verification_lean_fixture_automat_5fd7ab3b_k62dd50d1", k_strata_verification_lean_fixture_automat_5fd7ab3b_k62dd50d1__nm_init) }

fn k_strata_verification_lean_fixture_automat_5fd7ab3b_ka6dd2130__nm_init() -> Arc<Vec<Tstrata_types_SchemaChange>> {
return Arc::new(Vec::<Tstrata_types_SchemaChange>::new());
}

pub fn k_strata_verification_lean_fixture_automat_5fd7ab3b_ka6dd2130() -> Arc<Vec<Tstrata_types_SchemaChange>> { __nm_konst(3367477998072319024u64, "k_strata_verification_lean_fixture_automat_5fd7ab3b_ka6dd2130", k_strata_verification_lean_fixture_automat_5fd7ab3b_ka6dd2130__nm_init) }

fn k_strata_verification_lean_fixture_automat_5fd7ab3b_kdab0de64__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
t_0 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(Arc::new(String::from("seq")))) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_0)) };
}

pub fn k_strata_verification_lean_fixture_automat_5fd7ab3b_kdab0de64() -> Tstd_Option_28e54c83 { __nm_konst(9501222217027041647u64, "k_strata_verification_lean_fixture_automat_5fd7ab3b_kdab0de64", k_strata_verification_lean_fixture_automat_5fd7ab3b_kdab0de64__nm_init) }

fn k_strata_verification_lean_fixture_automat_5fd7ab3b_kf2594173__nm_init() -> Tstd_Option_7689685b {
let mut t_0: Tstrata_types_AutomationState = Tstrata_types_AutomationState::__nm_zero();
t_0 = Tstrata_types_AutomationState { v: Arc::new(__nm_Tstrata_types_AutomationState::C0) };
return Tstd_Option_7689685b { v: Arc::new(__nm_Tstd_Option_7689685b::C1(t_0)) };
}

pub fn k_strata_verification_lean_fixture_automat_5fd7ab3b_kf2594173() -> Tstd_Option_7689685b { __nm_konst(6839677256915234813u64, "k_strata_verification_lean_fixture_automat_5fd7ab3b_kf2594173", k_strata_verification_lean_fixture_automat_5fd7ab3b_kf2594173__nm_init) }

pub fn k_strata_verification_lean_fixture_ledger__ad27ffa4(mut a0: u8) -> Tstrata_types_LedgerDeclarations {
let mut t_0: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>);
let mut t_1: Arc<Vec<Tstd_Tuple2_6b78a7a0>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_3: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Tstd_Option_28ed1865 = Tstd_Option_28ed1865::__nm_zero();
let mut t_6: Tstd_Option_eb0c804e = Tstd_Option_eb0c804e::__nm_zero();
let mut t_7: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_8: Tstd_Tuple2_6b78a7a0 = Tstd_Tuple2_6b78a7a0::__nm_zero();
let mut t_9: Arc<Vec<Tstd_Tuple2_6b78a7a0>> = Arc::new(Vec::new());
let mut t_10: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_11: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Tstd_Option_28ed1865 = Tstd_Option_28ed1865::__nm_zero();
let mut t_14: Tstd_Option_eb0c804e = Tstd_Option_eb0c804e::__nm_zero();
let mut t_15: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_16: Tstd_Tuple2_6b78a7a0 = Tstd_Tuple2_6b78a7a0::__nm_zero();
let mut t_17: Arc<Vec<Tstd_Tuple2_6b78a7a0>> = Arc::new(Vec::new());
let mut t_18: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_19: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Tstd_Option_28ed1865 = Tstd_Option_28ed1865::__nm_zero();
let mut t_22: Tstd_Option_eb0c804e = Tstd_Option_eb0c804e::__nm_zero();
let mut t_23: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_24: Tstd_Tuple2_6b78a7a0 = Tstd_Tuple2_6b78a7a0::__nm_zero();
let mut t_25: Arc<Vec<Tstd_Tuple2_6b78a7a0>> = Arc::new(Vec::new());
let mut t_26: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
let mut t_27: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>);
let mut t_28: Arc<Vec<Tstd_Tuple2_44ac1e82>> = Arc::new(Vec::new());
let mut t_29: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_30: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Tstd_Option_be921c6a = Tstd_Option_be921c6a::__nm_zero();
let mut t_33: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_34: Tstd_Tuple2_44ac1e82 = Tstd_Tuple2_44ac1e82::__nm_zero();
let mut t_35: Arc<Vec<Tstd_Tuple2_44ac1e82>> = Arc::new(Vec::new());
let mut t_36: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut t_37: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_38: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_39: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_40: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut t_41: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut t_42: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_43: Tstd_Option_3e83249f = Tstd_Option_3e83249f::__nm_zero();
let mut t_44: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_45: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_46: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_47: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_48: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_49: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_50: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut t_51: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut t_52: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_53: Tstd_Option_3e83249f = Tstd_Option_3e83249f::__nm_zero();
let mut t_54: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_55: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_56: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_57: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
t_1 = k_strata_verification_lean_fixture_ledger__ad27ffa4_k1b6b44bd();
t_2 = k_strata_verification_lean_ledger_unit_952fc23c(1u64);
t_3 = k_strata_verification_lean_ledger_unit_952fc23c(1u64);
t_4 = k_strata_verification_lean_fixture_ledger__ad27ffa4_k139a2d4b();
t_5 = k_strata_verification_lean_fixture_ledger__ad27ffa4_k928ba794();
t_6 = k_strata_verification_lean_fixture_ledger__ad27ffa4_k7630ee58();
t_7 = Tstrata_types_LedgerUnitDecl { f_0: t_3, f_1: t_4, f_2: t_5, f_3: t_6 };
t_8 = Tstd_Tuple2_6b78a7a0 { f_0: t_2, f_1: t_7 };
t_9 = { let mut __t = t_1; let __v = t_8; __nm_push("strata.verification.lean.fixture_ledger_decls", &mut __t, __v); __t };
t_10 = k_strata_verification_lean_ledger_unit_952fc23c(2u64);
t_11 = k_strata_verification_lean_ledger_unit_952fc23c(2u64);
t_12 = k_strata_verification_lean_fixture_ledger__ad27ffa4_k139a2d4b();
t_13 = k_strata_verification_lean_fixture_ledger__ad27ffa4_k928ba794();
t_14 = k_strata_verification_lean_fixture_ledger__ad27ffa4_k7630ee58();
t_15 = Tstrata_types_LedgerUnitDecl { f_0: t_11, f_1: t_12, f_2: t_13, f_3: t_14 };
t_16 = Tstd_Tuple2_6b78a7a0 { f_0: t_10, f_1: t_15 };
t_17 = { let mut __t = t_9; let __v = t_16; __nm_push("strata.verification.lean.fixture_ledger_decls", &mut __t, __v); __t };
t_18 = k_strata_verification_lean_ledger_unit_952fc23c(3u64);
t_19 = k_strata_verification_lean_ledger_unit_952fc23c(3u64);
t_20 = k_strata_verification_lean_fixture_ledger__ad27ffa4_k139a2d4b();
t_21 = k_strata_verification_lean_fixture_ledger__ad27ffa4_k7cde6129();
t_22 = k_strata_verification_lean_fixture_ledger__ad27ffa4_k7630ee58();
t_23 = Tstrata_types_LedgerUnitDecl { f_0: t_19, f_1: t_20, f_2: t_21, f_3: t_22 };
t_24 = Tstd_Tuple2_6b78a7a0 { f_0: t_18, f_1: t_23 };
t_25 = { let mut __t = t_17; let __v = t_24; __nm_push("strata.verification.lean.fixture_ledger_decls", &mut __t, __v); __t };
t_26 = k_std_map_of_entries_bd2db699_u(t_0, t_25);
t_27 = { (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { k_strata_types_LedgerPoolName_cmp_98c5684b(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>) };
t_28 = k_strata_verification_lean_fixture_ledger__ad27ffa4_k2ee68f9e();
t_29 = k_strata_verification_lean_ledger_pool_2edab92a(1u64);
t_30 = k_strata_verification_lean_ledger_pool_2edab92a(1u64);
t_31 = k_strata_verification_lean_fixture_ledger__ad27ffa4_k139a2d4b();
t_32 = k_strata_verification_lean_fixture_ledger__ad27ffa4_kbbcff7d1();
t_33 = Tstrata_types_LedgerPoolDecl { f_0: t_30, f_1: t_31, f_2: t_32 };
t_34 = Tstd_Tuple2_44ac1e82 { f_0: t_29, f_1: t_33 };
t_35 = { let mut __t = t_28; let __v = t_34; __nm_push("strata.verification.lean.fixture_ledger_decls", &mut __t, __v); __t };
t_36 = k_std_map_of_entries_c2c0ff20_u(t_27, t_35);
t_37 = k_strata_verification_lean_fixture_ledger__ad27ffa4_k07f2c0fd();
t_38 = k_strata_verification_lean_ledger_unit_952fc23c(1u64);
t_39 = k_strata_verification_lean_fixture_ledger__ad27ffa4_kf7bb2781();
t_40 = k_strata_verification_lean_fixture_ledger__ad27ffa4_ka24aa241();
t_41 = k_strata_verification_lean_fixture_ledger__ad27ffa4_k787730d7();
t_42 = k_strata_verification_lean_fixture_ledger__ad27ffa4_kac50ddbb();
t_43 = k_strata_verification_lean_fixture_ledger__ad27ffa4_k6f85b5e4();
t_44 = k_strata_verification_lean_fixture_ledger__ad27ffa4_k29392eba();
t_45 = k_strata_verification_lean_fixture_ledger__ad27ffa4_kdedf5592();
t_46 = Tstrata_types_LedgerLimit { f_0: t_38, f_1: t_39, f_2: t_40, f_3: t_41, f_4: t_42, f_5: t_43, f_6: t_44, f_7: t_45 };
t_47 = { let mut __t = t_37; let __v = t_46; __nm_push("strata.verification.lean.fixture_ledger_decls", &mut __t, __v); __t };
t_48 = k_strata_verification_lean_ledger_unit_952fc23c(2u64);
t_49 = k_strata_verification_lean_fixture_ledger__ad27ffa4_kf7bb2781();
t_50 = k_strata_verification_lean_fixture_ledger__ad27ffa4_kdb708292();
t_51 = k_strata_verification_lean_fixture_ledger__ad27ffa4_ka24aa241();
t_52 = k_strata_verification_lean_fixture_ledger__ad27ffa4_kac50ddbb();
t_53 = k_strata_verification_lean_fixture_ledger__ad27ffa4_k6f85b5e4();
t_54 = k_strata_verification_lean_fixture_ledger__ad27ffa4_k29392eba();
t_55 = k_strata_verification_lean_fixture_ledger__ad27ffa4_kdedf5592();
t_56 = Tstrata_types_LedgerLimit { f_0: t_48, f_1: t_49, f_2: t_50, f_3: t_51, f_4: t_52, f_5: t_53, f_6: t_54, f_7: t_55 };
t_57 = { let mut __t = t_47; let __v = t_56; __nm_push("strata.verification.lean.fixture_ledger_decls", &mut __t, __v); __t };
return Tstrata_types_LedgerDeclarations { f_0: t_26, f_1: t_36, f_2: t_57 };
}

fn k_strata_verification_lean_fixture_ledger__ad27ffa4_k07f2c0fd__nm_init() -> Arc<Vec<Tstrata_types_LedgerLimit>> {
return Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
}

pub fn k_strata_verification_lean_fixture_ledger__ad27ffa4_k07f2c0fd() -> Arc<Vec<Tstrata_types_LedgerLimit>> { __nm_konst(8895370632504353683u64, "k_strata_verification_lean_fixture_ledger__ad27ffa4_k07f2c0fd", k_strata_verification_lean_fixture_ledger__ad27ffa4_k07f2c0fd__nm_init) }

fn k_strata_verification_lean_fixture_ledger__ad27ffa4_k139a2d4b__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_verification_lean_fixture_ledger__ad27ffa4_k139a2d4b() -> Arc<String> { __nm_konst(13832409518185961558u64, "k_strata_verification_lean_fixture_ledger__ad27ffa4_k139a2d4b", k_strata_verification_lean_fixture_ledger__ad27ffa4_k139a2d4b__nm_init) }

fn k_strata_verification_lean_fixture_ledger__ad27ffa4_k1b6b44bd__nm_init() -> Arc<Vec<Tstd_Tuple2_6b78a7a0>> {
return Arc::new(Vec::<Tstd_Tuple2_6b78a7a0>::new());
}

pub fn k_strata_verification_lean_fixture_ledger__ad27ffa4_k1b6b44bd() -> Arc<Vec<Tstd_Tuple2_6b78a7a0>> { __nm_konst(10905106050023233115u64, "k_strata_verification_lean_fixture_ledger__ad27ffa4_k1b6b44bd", k_strata_verification_lean_fixture_ledger__ad27ffa4_k1b6b44bd__nm_init) }

fn k_strata_verification_lean_fixture_ledger__ad27ffa4_k29392eba__nm_init() -> Tstd_Option_19a690c6 {
return Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C0) };
}

pub fn k_strata_verification_lean_fixture_ledger__ad27ffa4_k29392eba() -> Tstd_Option_19a690c6 { __nm_konst(1660404998808694017u64, "k_strata_verification_lean_fixture_ledger__ad27ffa4_k29392eba", k_strata_verification_lean_fixture_ledger__ad27ffa4_k29392eba__nm_init) }

fn k_strata_verification_lean_fixture_ledger__ad27ffa4_k2ee68f9e__nm_init() -> Arc<Vec<Tstd_Tuple2_44ac1e82>> {
return Arc::new(Vec::<Tstd_Tuple2_44ac1e82>::new());
}

pub fn k_strata_verification_lean_fixture_ledger__ad27ffa4_k2ee68f9e() -> Arc<Vec<Tstd_Tuple2_44ac1e82>> { __nm_konst(15996325928724705611u64, "k_strata_verification_lean_fixture_ledger__ad27ffa4_k2ee68f9e", k_strata_verification_lean_fixture_ledger__ad27ffa4_k2ee68f9e__nm_init) }

fn k_strata_verification_lean_fixture_ledger__ad27ffa4_k6f85b5e4__nm_init() -> Tstd_Option_3e83249f {
return Tstd_Option_3e83249f { v: Arc::new(__nm_Tstd_Option_3e83249f::C0) };
}

pub fn k_strata_verification_lean_fixture_ledger__ad27ffa4_k6f85b5e4() -> Tstd_Option_3e83249f { __nm_konst(8805093177948785157u64, "k_strata_verification_lean_fixture_ledger__ad27ffa4_k6f85b5e4", k_strata_verification_lean_fixture_ledger__ad27ffa4_k6f85b5e4__nm_init) }

fn k_strata_verification_lean_fixture_ledger__ad27ffa4_k7630ee58__nm_init() -> Tstd_Option_eb0c804e {
return Tstd_Option_eb0c804e { v: Arc::new(__nm_Tstd_Option_eb0c804e::C0) };
}

pub fn k_strata_verification_lean_fixture_ledger__ad27ffa4_k7630ee58() -> Tstd_Option_eb0c804e { __nm_konst(15612708619234014600u64, "k_strata_verification_lean_fixture_ledger__ad27ffa4_k7630ee58", k_strata_verification_lean_fixture_ledger__ad27ffa4_k7630ee58__nm_init) }

fn k_strata_verification_lean_fixture_ledger__ad27ffa4_k787730d7__nm_init() -> Tstd_Option_04403683 {
let mut t_0: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
t_0 = Tstrata_types_LedgerAmount { f_0: (1000u64 as i64) };
return Tstd_Option_04403683 { v: Arc::new(__nm_Tstd_Option_04403683::C1(t_0)) };
}

pub fn k_strata_verification_lean_fixture_ledger__ad27ffa4_k787730d7() -> Tstd_Option_04403683 { __nm_konst(11145766836991819849u64, "k_strata_verification_lean_fixture_ledger__ad27ffa4_k787730d7", k_strata_verification_lean_fixture_ledger__ad27ffa4_k787730d7__nm_init) }

fn k_strata_verification_lean_fixture_ledger__ad27ffa4_k7cde6129__nm_init() -> Tstd_Option_28ed1865 {
let mut t_0: Tstrata_types_LedgerPeriod = Tstrata_types_LedgerPeriod::__nm_zero();
let mut t_1: Tstrata_types_LedgerExpiry = Tstrata_types_LedgerExpiry::__nm_zero();
t_0 = Tstrata_types_LedgerPeriod { v: Arc::new(__nm_Tstrata_types_LedgerPeriod::C3) };
t_1 = Tstrata_types_LedgerExpiry { f_0: t_0, f_1: 2u32 };
return Tstd_Option_28ed1865 { v: Arc::new(__nm_Tstd_Option_28ed1865::C1(t_1)) };
}

pub fn k_strata_verification_lean_fixture_ledger__ad27ffa4_k7cde6129() -> Tstd_Option_28ed1865 { __nm_konst(11163979935419648801u64, "k_strata_verification_lean_fixture_ledger__ad27ffa4_k7cde6129", k_strata_verification_lean_fixture_ledger__ad27ffa4_k7cde6129__nm_init) }

fn k_strata_verification_lean_fixture_ledger__ad27ffa4_k928ba794__nm_init() -> Tstd_Option_28ed1865 {
return Tstd_Option_28ed1865 { v: Arc::new(__nm_Tstd_Option_28ed1865::C0) };
}

pub fn k_strata_verification_lean_fixture_ledger__ad27ffa4_k928ba794() -> Tstd_Option_28ed1865 { __nm_konst(3554866275697516053u64, "k_strata_verification_lean_fixture_ledger__ad27ffa4_k928ba794", k_strata_verification_lean_fixture_ledger__ad27ffa4_k928ba794__nm_init) }

fn k_strata_verification_lean_fixture_ledger__ad27ffa4_ka24aa241__nm_init() -> Tstd_Option_04403683 {
return Tstd_Option_04403683 { v: Arc::new(__nm_Tstd_Option_04403683::C0) };
}

pub fn k_strata_verification_lean_fixture_ledger__ad27ffa4_ka24aa241() -> Tstd_Option_04403683 { __nm_konst(17616880993444566620u64, "k_strata_verification_lean_fixture_ledger__ad27ffa4_ka24aa241", k_strata_verification_lean_fixture_ledger__ad27ffa4_ka24aa241__nm_init) }

fn k_strata_verification_lean_fixture_ledger__ad27ffa4_kac50ddbb__nm_init() -> Tstd_Option_dc91a3d8 {
return Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
}

pub fn k_strata_verification_lean_fixture_ledger__ad27ffa4_kac50ddbb() -> Tstd_Option_dc91a3d8 { __nm_konst(11914903433330118740u64, "k_strata_verification_lean_fixture_ledger__ad27ffa4_kac50ddbb", k_strata_verification_lean_fixture_ledger__ad27ffa4_kac50ddbb__nm_init) }

fn k_strata_verification_lean_fixture_ledger__ad27ffa4_kbbcff7d1__nm_init() -> Tstd_Option_be921c6a {
return Tstd_Option_be921c6a { v: Arc::new(__nm_Tstd_Option_be921c6a::C0) };
}

pub fn k_strata_verification_lean_fixture_ledger__ad27ffa4_kbbcff7d1() -> Tstd_Option_be921c6a { __nm_konst(650408988297874897u64, "k_strata_verification_lean_fixture_ledger__ad27ffa4_kbbcff7d1", k_strata_verification_lean_fixture_ledger__ad27ffa4_kbbcff7d1__nm_init) }

fn k_strata_verification_lean_fixture_ledger__ad27ffa4_kdb708292__nm_init() -> Tstd_Option_04403683 {
let mut t_0: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
t_0 = Tstrata_types_LedgerAmount { f_0: (0u64 as i64) };
return Tstd_Option_04403683 { v: Arc::new(__nm_Tstd_Option_04403683::C1(t_0)) };
}

pub fn k_strata_verification_lean_fixture_ledger__ad27ffa4_kdb708292() -> Tstd_Option_04403683 { __nm_konst(78844642656599130u64, "k_strata_verification_lean_fixture_ledger__ad27ffa4_kdb708292", k_strata_verification_lean_fixture_ledger__ad27ffa4_kdb708292__nm_init) }

fn k_strata_verification_lean_fixture_ledger__ad27ffa4_kdedf5592__nm_init() -> Tstd_Option_eb5e3c8e {
return Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C0) };
}

pub fn k_strata_verification_lean_fixture_ledger__ad27ffa4_kdedf5592() -> Tstd_Option_eb5e3c8e { __nm_konst(14262909990763802284u64, "k_strata_verification_lean_fixture_ledger__ad27ffa4_kdedf5592", k_strata_verification_lean_fixture_ledger__ad27ffa4_kdedf5592__nm_init) }

fn k_strata_verification_lean_fixture_ledger__ad27ffa4_kf7bb2781__nm_init() -> Tstd_Option_fa0a2375 {
return Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C0) };
}

pub fn k_strata_verification_lean_fixture_ledger__ad27ffa4_kf7bb2781() -> Tstd_Option_fa0a2375 { __nm_konst(10908836617924600043u64, "k_strata_verification_lean_fixture_ledger__ad27ffa4_kf7bb2781", k_strata_verification_lean_fixture_ledger__ad27ffa4_kf7bb2781__nm_init) }

pub fn k_strata_verification_lean_fixture_operati_eb08e6cf(mut a0: u8) -> Arc<Vec<Tstrata_types_SchemaChange>> {
let mut t_0: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<Vec<Tstrata_types_TenantOperationInput>> = Arc::new(Vec::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_5: Tstrata_types_TenantOperationInput = Tstrata_types_TenantOperationInput::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_types_TenantOperationInput>> = Arc::new(Vec::new());
let mut t_7: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_8: Tstrata_types_TenantOperationInvokers = Tstrata_types_TenantOperationInvokers::__nm_zero();
let mut t_9: Tstd_Option_36a743c9 = Tstd_Option_36a743c9::__nm_zero();
let mut t_10: Arc<Vec<Tstrata_types_TenantOperationCondition>> = Arc::new(Vec::new());
let mut t_11: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_14: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_15: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_16: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_17: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_18: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut t_19: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_20: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_21: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut t_22: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_23: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_24: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<Vec<Tstrata_types_TenantOperationInput>> = Arc::new(Vec::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_29: Tstrata_types_TenantOperationInput = Tstrata_types_TenantOperationInput::__nm_zero();
let mut t_30: Arc<Vec<Tstrata_types_TenantOperationInput>> = Arc::new(Vec::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_33: Tstrata_types_TenantOperationInput = Tstrata_types_TenantOperationInput::__nm_zero();
let mut t_34: Arc<Vec<Tstrata_types_TenantOperationInput>> = Arc::new(Vec::new());
let mut t_35: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_36: Tstrata_types_TenantOperationInvokers = Tstrata_types_TenantOperationInvokers::__nm_zero();
let mut t_37: Tstd_Option_36a743c9 = Tstd_Option_36a743c9::__nm_zero();
let mut t_38: Arc<Vec<Tstrata_types_TenantOperationCondition>> = Arc::new(Vec::new());
let mut t_39: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_42: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_43: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_44: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_45: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_46: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut t_47: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_48: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_49: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_50: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut t_51: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_52: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_53: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut t_54: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_55: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_56: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<Vec<Tstrata_types_TenantOperationInput>> = Arc::new(Vec::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_61: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut t_62: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_63: Tstrata_types_TenantOperationInput = Tstrata_types_TenantOperationInput::__nm_zero();
let mut t_64: Arc<Vec<Tstrata_types_TenantOperationInput>> = Arc::new(Vec::new());
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_67: Tstrata_types_TenantOperationInput = Tstrata_types_TenantOperationInput::__nm_zero();
let mut t_68: Arc<Vec<Tstrata_types_TenantOperationInput>> = Arc::new(Vec::new());
let mut t_69: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_70: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_71: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_72: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_73: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_74: Tstrata_types_TenantOperationInvokers = Tstrata_types_TenantOperationInvokers::__nm_zero();
let mut t_75: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_78: Tstrata_types_TenantOperationSubject = Tstrata_types_TenantOperationSubject::__nm_zero();
let mut t_79: Tstd_Option_36a743c9 = Tstd_Option_36a743c9::__nm_zero();
let mut t_80: Arc<Vec<Tstrata_types_TenantOperationCondition>> = Arc::new(Vec::new());
let mut t_81: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_84: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_85: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_86: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_87: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_88: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_89: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut t_90: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_91: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_92: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut t_93: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_94: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_95: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Arc<Vec<Tstrata_types_TenantOperationInput>> = Arc::new(Vec::new());
let mut t_98: Arc<String> = Arc::new(String::new());
let mut t_99: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_100: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut t_101: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_102: Tstrata_types_TenantOperationInput = Tstrata_types_TenantOperationInput::__nm_zero();
let mut t_103: Arc<Vec<Tstrata_types_TenantOperationInput>> = Arc::new(Vec::new());
let mut t_104: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_105: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_106: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_107: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_108: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_109: Tstrata_types_TenantOperationInvokers = Tstrata_types_TenantOperationInvokers::__nm_zero();
let mut t_110: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_111: Arc<String> = Arc::new(String::new());
let mut t_112: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_113: Tstrata_types_TenantOperationSubject = Tstrata_types_TenantOperationSubject::__nm_zero();
let mut t_114: Tstd_Option_36a743c9 = Tstd_Option_36a743c9::__nm_zero();
let mut t_115: Arc<Vec<Tstrata_types_TenantOperationCondition>> = Arc::new(Vec::new());
let mut t_116: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_117: Arc<String> = Arc::new(String::new());
let mut t_118: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_119: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_120: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut t_121: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_122: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_123: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_124: Arc<String> = Arc::new(String::new());
let mut t_125: Arc<Vec<Tstrata_types_TenantOperationInput>> = Arc::new(Vec::new());
let mut t_126: Arc<String> = Arc::new(String::new());
let mut t_127: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_128: Tstrata_types_TenantOperationInput = Tstrata_types_TenantOperationInput::__nm_zero();
let mut t_129: Arc<Vec<Tstrata_types_TenantOperationInput>> = Arc::new(Vec::new());
let mut t_130: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_131: Tstrata_types_TenantOperationInvokers = Tstrata_types_TenantOperationInvokers::__nm_zero();
let mut t_132: Tstd_Option_36a743c9 = Tstd_Option_36a743c9::__nm_zero();
let mut t_133: Arc<Vec<Tstrata_types_TenantOperationCondition>> = Arc::new(Vec::new());
let mut t_134: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_135: Arc<String> = Arc::new(String::new());
let mut t_136: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut t_137: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_138: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_139: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_140: Arc<String> = Arc::new(String::new());
let mut t_141: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_142: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut t_143: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_144: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_145: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_146: Arc<String> = Arc::new(String::new());
let mut t_147: Arc<Vec<Tstrata_types_TenantOperationInput>> = Arc::new(Vec::new());
let mut t_148: Arc<String> = Arc::new(String::new());
let mut t_149: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_150: Tstrata_types_TenantOperationInput = Tstrata_types_TenantOperationInput::__nm_zero();
let mut t_151: Arc<Vec<Tstrata_types_TenantOperationInput>> = Arc::new(Vec::new());
let mut t_152: Arc<String> = Arc::new(String::new());
let mut t_153: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_154: Tstrata_types_TenantOperationInput = Tstrata_types_TenantOperationInput::__nm_zero();
let mut t_155: Arc<Vec<Tstrata_types_TenantOperationInput>> = Arc::new(Vec::new());
let mut t_156: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_157: Tstrata_types_TenantOperationInvokers = Tstrata_types_TenantOperationInvokers::__nm_zero();
let mut t_158: Tstd_Option_36a743c9 = Tstd_Option_36a743c9::__nm_zero();
let mut t_159: Arc<Vec<Tstrata_types_TenantOperationCondition>> = Arc::new(Vec::new());
let mut t_160: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_161: Arc<String> = Arc::new(String::new());
let mut t_162: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_163: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_164: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_165: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_166: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_167: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut t_168: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_169: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_170: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut t_171: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_172: Arc<String> = Arc::new(String::new());
let mut t_173: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut t_174: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_175: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_176: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_177: Arc<String> = Arc::new(String::new());
let mut t_178: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_179: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut t_180: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_181: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
t_0 = k_strata_verification_lean_fixture_operati_eb08e6cf_ke26aa742();
t_1 = k_strata_verification_lean_fixture_operati_eb08e6cf_k29222bd7();
t_2 = k_strata_verification_lean_fixture_operati_eb08e6cf_k13de899d();
t_3 = k_strata_verification_lean_fixture_operati_eb08e6cf_kce130119();
t_4 = k_strata_verification_lean_fixture_operati_eb08e6cf_kf78b8312();
t_5 = k_strata_verification_lean_operation_input_9e9e9466_u(t_3, t_4, 1u8);
t_6 = { let mut __t = t_2; let __v = t_5; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_7 = k_std_set_empty_1c7e9b02();
t_8 = Tstrata_types_TenantOperationInvokers { f_0: 1u8, f_1: t_7 };
t_9 = k_strata_verification_lean_fixture_operati_eb08e6cf_k90386feb();
t_10 = k_strata_verification_lean_fixture_operati_eb08e6cf_k60018fe3();
t_11 = k_strata_verification_lean_fixture_operati_eb08e6cf_kb91db22b();
t_12 = k_strata_verification_lean_fixture_operati_eb08e6cf_k9a944fd2();
t_13 = k_strata_verification_lean_item_b13d8266(0u8);
t_14 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_15 = k_strata_verification_lean_fixture_operati_eb08e6cf_k2e3d0c92();
t_16 = k_strata_verification_lean_field_id_86ce08b0(1u64);
t_17 = k_strata_verification_lean_fixture_operati_eb08e6cf_k5607bfc3();
t_18 = Tstd_Tuple2_a2ca5eaf { f_0: t_16, f_1: t_17 };
t_19 = { let mut __t = t_15; let __v = t_18; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_20 = k_std_map_of_entries_cb2aeb41_u(t_14, t_19);
t_21 = Tstrata_types_TenantOperationStep { v: Arc::new(__nm_Tstrata_types_TenantOperationStep::C0(t_12, t_13, t_20)) };
t_22 = { let mut __t = t_11; let __v = t_21; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_23 = k_strata_verification_lean_operation_def_e2e659b2_u(t_1, t_6, t_8, t_9, t_10, t_22);
t_24 = { let mut __t = t_0; let __v = t_23; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_25 = k_strata_verification_lean_fixture_operati_eb08e6cf_k7f7c1368();
t_26 = k_strata_verification_lean_fixture_operati_eb08e6cf_k13de899d();
t_27 = k_strata_verification_lean_fixture_operati_eb08e6cf_kce130119();
t_28 = k_strata_verification_lean_fixture_operati_eb08e6cf_kf78b8312();
t_29 = k_strata_verification_lean_operation_input_9e9e9466_u(t_27, t_28, 1u8);
t_30 = { let mut __t = t_26; let __v = t_29; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_31 = k_strata_verification_lean_fixture_operati_eb08e6cf_kd18634a0();
t_32 = k_strata_verification_lean_fixture_operati_eb08e6cf_k451f2e84();
t_33 = k_strata_verification_lean_operation_input_9e9e9466_u(t_31, t_32, 0u8);
t_34 = { let mut __t = t_30; let __v = t_33; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_35 = k_std_set_empty_1c7e9b02();
t_36 = Tstrata_types_TenantOperationInvokers { f_0: 1u8, f_1: t_35 };
t_37 = k_strata_verification_lean_fixture_operati_eb08e6cf_k90386feb();
t_38 = k_strata_verification_lean_fixture_operati_eb08e6cf_kedbd3f1c();
t_39 = k_strata_verification_lean_fixture_operati_eb08e6cf_kb91db22b();
t_40 = k_strata_verification_lean_fixture_operati_eb08e6cf_k9a944fd2();
t_41 = k_strata_verification_lean_item_b13d8266(0u8);
t_42 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_43 = k_strata_verification_lean_fixture_operati_eb08e6cf_k2e3d0c92();
t_44 = k_strata_verification_lean_field_id_86ce08b0(1u64);
t_45 = k_strata_verification_lean_fixture_operati_eb08e6cf_k5607bfc3();
t_46 = Tstd_Tuple2_a2ca5eaf { f_0: t_44, f_1: t_45 };
t_47 = { let mut __t = t_43; let __v = t_46; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_48 = k_strata_verification_lean_field_id_86ce08b0(2u64);
t_49 = k_strata_verification_lean_fixture_operati_eb08e6cf_ke8217ba4();
t_50 = Tstd_Tuple2_a2ca5eaf { f_0: t_48, f_1: t_49 };
t_51 = { let mut __t = t_47; let __v = t_50; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_52 = k_std_map_of_entries_cb2aeb41_u(t_42, t_51);
t_53 = Tstrata_types_TenantOperationStep { v: Arc::new(__nm_Tstrata_types_TenantOperationStep::C0(t_40, t_41, t_52)) };
t_54 = { let mut __t = t_39; let __v = t_53; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_55 = k_strata_verification_lean_operation_def_e2e659b2_u(t_25, t_34, t_36, t_37, t_38, t_54);
t_56 = { let mut __t = t_24; let __v = t_55; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_57 = k_strata_verification_lean_fixture_operati_eb08e6cf_k84669b3c();
t_58 = k_strata_verification_lean_fixture_operati_eb08e6cf_k13de899d();
t_59 = k_strata_verification_lean_fixture_operati_eb08e6cf_kd7868aba();
t_60 = k_strata_verification_lean_item_b13d8266(0u8);
t_61 = k_strata_verification_lean_fixture_operati_eb08e6cf_k1d58a2ba();
t_62 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C4(t_60, t_61)) };
t_63 = k_strata_verification_lean_operation_input_9e9e9466_u(t_59, t_62, 1u8);
t_64 = { let mut __t = t_58; let __v = t_63; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_65 = k_strata_verification_lean_fixture_operati_eb08e6cf_kce130119();
t_66 = k_strata_verification_lean_fixture_operati_eb08e6cf_kf78b8312();
t_67 = k_strata_verification_lean_operation_input_9e9e9466_u(t_65, t_66, 1u8);
t_68 = { let mut __t = t_64; let __v = t_67; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_69 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_70 = k_strata_verification_lean_fixture_operati_eb08e6cf_k64f640a3();
t_71 = k_strata_verification_lean_role_id_4f85ac18(2u64);
t_72 = { let mut __t = t_70; let __v = t_71; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_73 = k_std_set_of_array_d69bd383_u(t_69, t_72);
t_74 = Tstrata_types_TenantOperationInvokers { f_0: 0u8, f_1: t_73 };
t_75 = k_strata_verification_lean_item_b13d8266(0u8);
t_76 = k_strata_verification_lean_fixture_operati_eb08e6cf_kd7868aba();
t_77 = k_strata_verification_lean_fixture_operati_eb08e6cf_k95bd1fa9();
t_78 = Tstrata_types_TenantOperationSubject { f_0: t_75, f_1: t_76, f_2: t_77 };
t_79 = Tstd_Option_36a743c9 { v: Arc::new(__nm_Tstd_Option_36a743c9::C1(t_78)) };
t_80 = k_strata_verification_lean_fixture_operati_eb08e6cf_k60018fe3();
t_81 = k_strata_verification_lean_fixture_operati_eb08e6cf_kb91db22b();
t_82 = k_strata_verification_lean_fixture_operati_eb08e6cf_k2185a13c();
t_83 = k_strata_verification_lean_item_b13d8266(0u8);
t_84 = k_strata_verification_lean_fixture_operati_eb08e6cf_k39633a0b();
t_85 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_86 = k_strata_verification_lean_fixture_operati_eb08e6cf_k2e3d0c92();
t_87 = k_strata_verification_lean_field_id_86ce08b0(1u64);
t_88 = k_strata_verification_lean_fixture_operati_eb08e6cf_k5607bfc3();
t_89 = Tstd_Tuple2_a2ca5eaf { f_0: t_87, f_1: t_88 };
t_90 = { let mut __t = t_86; let __v = t_89; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_91 = k_std_map_of_entries_cb2aeb41_u(t_85, t_90);
t_92 = Tstrata_types_TenantOperationStep { v: Arc::new(__nm_Tstrata_types_TenantOperationStep::C1(t_82, t_83, t_84, t_91)) };
t_93 = { let mut __t = t_81; let __v = t_92; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_94 = k_strata_verification_lean_operation_def_e2e659b2_u(t_57, t_68, t_74, t_79, t_80, t_93);
t_95 = { let mut __t = t_56; let __v = t_94; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_96 = k_strata_verification_lean_fixture_operati_eb08e6cf_ka918bacd();
t_97 = k_strata_verification_lean_fixture_operati_eb08e6cf_k13de899d();
t_98 = k_strata_verification_lean_fixture_operati_eb08e6cf_kd7868aba();
t_99 = k_strata_verification_lean_item_b13d8266(0u8);
t_100 = k_strata_verification_lean_fixture_operati_eb08e6cf_k1d58a2ba();
t_101 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C4(t_99, t_100)) };
t_102 = k_strata_verification_lean_operation_input_9e9e9466_u(t_98, t_101, 1u8);
t_103 = { let mut __t = t_97; let __v = t_102; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_104 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_105 = k_strata_verification_lean_fixture_operati_eb08e6cf_k64f640a3();
t_106 = k_strata_verification_lean_role_id_4f85ac18(2u64);
t_107 = { let mut __t = t_105; let __v = t_106; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_108 = k_std_set_of_array_d69bd383_u(t_104, t_107);
t_109 = Tstrata_types_TenantOperationInvokers { f_0: 0u8, f_1: t_108 };
t_110 = k_strata_verification_lean_item_b13d8266(0u8);
t_111 = k_strata_verification_lean_fixture_operati_eb08e6cf_kd7868aba();
t_112 = k_strata_verification_lean_fixture_operati_eb08e6cf_k95bd1fa9();
t_113 = Tstrata_types_TenantOperationSubject { f_0: t_110, f_1: t_111, f_2: t_112 };
t_114 = Tstd_Option_36a743c9 { v: Arc::new(__nm_Tstd_Option_36a743c9::C1(t_113)) };
t_115 = k_strata_verification_lean_fixture_operati_eb08e6cf_k60018fe3();
t_116 = k_strata_verification_lean_fixture_operati_eb08e6cf_kb91db22b();
t_117 = k_strata_verification_lean_fixture_operati_eb08e6cf_kd04e8b96();
t_118 = k_strata_verification_lean_item_b13d8266(0u8);
t_119 = k_strata_verification_lean_fixture_operati_eb08e6cf_k39633a0b();
t_120 = Tstrata_types_TenantOperationStep { v: Arc::new(__nm_Tstrata_types_TenantOperationStep::C2(t_117, t_118, t_119)) };
t_121 = { let mut __t = t_116; let __v = t_120; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_122 = k_strata_verification_lean_operation_def_e2e659b2_u(t_96, t_103, t_109, t_114, t_115, t_121);
t_123 = { let mut __t = t_95; let __v = t_122; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_124 = k_strata_verification_lean_fixture_operati_eb08e6cf_k1e00438e();
t_125 = k_strata_verification_lean_fixture_operati_eb08e6cf_k13de899d();
t_126 = k_strata_verification_lean_fixture_operati_eb08e6cf_kf5d56402();
t_127 = k_strata_verification_lean_fixture_operati_eb08e6cf_k451f2e84();
t_128 = k_strata_verification_lean_operation_input_9e9e9466_u(t_126, t_127, 1u8);
t_129 = { let mut __t = t_125; let __v = t_128; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_130 = k_std_set_empty_1c7e9b02();
t_131 = Tstrata_types_TenantOperationInvokers { f_0: 1u8, f_1: t_130 };
t_132 = k_strata_verification_lean_fixture_operati_eb08e6cf_k90386feb();
t_133 = k_strata_verification_lean_fixture_operati_eb08e6cf_k60018fe3();
t_134 = k_strata_verification_lean_fixture_operati_eb08e6cf_kb91db22b();
t_135 = k_strata_verification_lean_fixture_operati_eb08e6cf_ke5e764ec();
t_136 = k_strata_verification_lean_fixture_operati_eb08e6cf_ka0ca7556();
t_137 = k_strata_verification_lean_ledger_unit_952fc23c(1u64);
t_138 = k_strata_verification_lean_fixture_operati_eb08e6cf_k66b3aee2();
t_139 = k_strata_verification_lean_fixture_operati_eb08e6cf_k07fec290();
t_140 = k_strata_verification_lean_fixture_operati_eb08e6cf_k1e00438e();
t_141 = k_strata_verification_lean_fixture_operati_eb08e6cf_k66b3aee2();
t_142 = Tstrata_types_TenantOperationStep { v: Arc::new(__nm_Tstrata_types_TenantOperationStep::C3(t_135, t_136, t_137, t_138, t_139, t_140, t_141)) };
t_143 = { let mut __t = t_134; let __v = t_142; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_144 = k_strata_verification_lean_operation_def_e2e659b2_u(t_124, t_129, t_131, t_132, t_133, t_143);
t_145 = { let mut __t = t_123; let __v = t_144; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_146 = k_strata_verification_lean_fixture_operati_eb08e6cf_k43cf9565();
t_147 = k_strata_verification_lean_fixture_operati_eb08e6cf_k13de899d();
t_148 = k_strata_verification_lean_fixture_operati_eb08e6cf_kce130119();
t_149 = k_strata_verification_lean_fixture_operati_eb08e6cf_kf78b8312();
t_150 = k_strata_verification_lean_operation_input_9e9e9466_u(t_148, t_149, 1u8);
t_151 = { let mut __t = t_147; let __v = t_150; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_152 = k_strata_verification_lean_fixture_operati_eb08e6cf_kf5d56402();
t_153 = k_strata_verification_lean_fixture_operati_eb08e6cf_k451f2e84();
t_154 = k_strata_verification_lean_operation_input_9e9e9466_u(t_152, t_153, 1u8);
t_155 = { let mut __t = t_151; let __v = t_154; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_156 = k_std_set_empty_1c7e9b02();
t_157 = Tstrata_types_TenantOperationInvokers { f_0: 1u8, f_1: t_156 };
t_158 = k_strata_verification_lean_fixture_operati_eb08e6cf_k90386feb();
t_159 = k_strata_verification_lean_fixture_operati_eb08e6cf_k60018fe3();
t_160 = k_strata_verification_lean_fixture_operati_eb08e6cf_kb91db22b();
t_161 = k_strata_verification_lean_fixture_operati_eb08e6cf_k9a944fd2();
t_162 = k_strata_verification_lean_item_b13d8266(0u8);
t_163 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_164 = k_strata_verification_lean_fixture_operati_eb08e6cf_k2e3d0c92();
t_165 = k_strata_verification_lean_field_id_86ce08b0(1u64);
t_166 = k_strata_verification_lean_fixture_operati_eb08e6cf_k5607bfc3();
t_167 = Tstd_Tuple2_a2ca5eaf { f_0: t_165, f_1: t_166 };
t_168 = { let mut __t = t_164; let __v = t_167; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_169 = k_std_map_of_entries_cb2aeb41_u(t_163, t_168);
t_170 = Tstrata_types_TenantOperationStep { v: Arc::new(__nm_Tstrata_types_TenantOperationStep::C0(t_161, t_162, t_169)) };
t_171 = { let mut __t = t_160; let __v = t_170; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_172 = k_strata_verification_lean_fixture_operati_eb08e6cf_ke5e764ec();
t_173 = k_strata_verification_lean_fixture_operati_eb08e6cf_ka0ca7556();
t_174 = k_strata_verification_lean_ledger_unit_952fc23c(1u64);
t_175 = k_strata_verification_lean_fixture_operati_eb08e6cf_k66b3aee2();
t_176 = k_strata_verification_lean_fixture_operati_eb08e6cf_k07fec290();
t_177 = k_strata_verification_lean_fixture_operati_eb08e6cf_k1e00438e();
t_178 = k_strata_verification_lean_fixture_operati_eb08e6cf_k66b3aee2();
t_179 = Tstrata_types_TenantOperationStep { v: Arc::new(__nm_Tstrata_types_TenantOperationStep::C3(t_172, t_173, t_174, t_175, t_176, t_177, t_178)) };
t_180 = { let mut __t = t_171; let __v = t_179; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
t_181 = k_strata_verification_lean_operation_def_e2e659b2_u(t_146, t_155, t_157, t_158, t_159, t_180);
return { let mut __t = t_145; let __v = t_181; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
}

fn k_strata_verification_lean_fixture_operati_eb08e6cf_k07fec290__nm_init() -> Tstrata_types_Expr {
return Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(Arc::new(String::from("amt")))) };
}

pub fn k_strata_verification_lean_fixture_operati_eb08e6cf_k07fec290() -> Tstrata_types_Expr { __nm_konst(12571905796984824796u64, "k_strata_verification_lean_fixture_operati_eb08e6cf_k07fec290", k_strata_verification_lean_fixture_operati_eb08e6cf_k07fec290__nm_init) }

fn k_strata_verification_lean_fixture_operati_eb08e6cf_k13de899d__nm_init() -> Arc<Vec<Tstrata_types_TenantOperationInput>> {
return Arc::new(Vec::<Tstrata_types_TenantOperationInput>::new());
}

pub fn k_strata_verification_lean_fixture_operati_eb08e6cf_k13de899d() -> Arc<Vec<Tstrata_types_TenantOperationInput>> { __nm_konst(18019047989623955720u64, "k_strata_verification_lean_fixture_operati_eb08e6cf_k13de899d", k_strata_verification_lean_fixture_operati_eb08e6cf_k13de899d__nm_init) }

fn k_strata_verification_lean_fixture_operati_eb08e6cf_k1d58a2ba__nm_init() -> Tstrata_types_OnDelete {
return Tstrata_types_OnDelete { v: Arc::new(__nm_Tstrata_types_OnDelete::C0) };
}

pub fn k_strata_verification_lean_fixture_operati_eb08e6cf_k1d58a2ba() -> Tstrata_types_OnDelete { __nm_konst(7678747680738271398u64, "k_strata_verification_lean_fixture_operati_eb08e6cf_k1d58a2ba", k_strata_verification_lean_fixture_operati_eb08e6cf_k1d58a2ba__nm_init) }

fn k_strata_verification_lean_fixture_operati_eb08e6cf_k1e00438e__nm_init() -> Arc<String> {
return Arc::new(String::from("grant"));
}

pub fn k_strata_verification_lean_fixture_operati_eb08e6cf_k1e00438e() -> Arc<String> { __nm_konst(3104364881544732419u64, "k_strata_verification_lean_fixture_operati_eb08e6cf_k1e00438e", k_strata_verification_lean_fixture_operati_eb08e6cf_k1e00438e__nm_init) }

fn k_strata_verification_lean_fixture_operati_eb08e6cf_k2185a13c__nm_init() -> Arc<String> {
return Arc::new(String::from("u"));
}

pub fn k_strata_verification_lean_fixture_operati_eb08e6cf_k2185a13c() -> Arc<String> { __nm_konst(9406047450959049069u64, "k_strata_verification_lean_fixture_operati_eb08e6cf_k2185a13c", k_strata_verification_lean_fixture_operati_eb08e6cf_k2185a13c__nm_init) }

fn k_strata_verification_lean_fixture_operati_eb08e6cf_k29222bd7__nm_init() -> Arc<String> {
return Arc::new(String::from("note"));
}

pub fn k_strata_verification_lean_fixture_operati_eb08e6cf_k29222bd7() -> Arc<String> { __nm_konst(14579368760630335647u64, "k_strata_verification_lean_fixture_operati_eb08e6cf_k29222bd7", k_strata_verification_lean_fixture_operati_eb08e6cf_k29222bd7__nm_init) }

fn k_strata_verification_lean_fixture_operati_eb08e6cf_k2e3d0c92__nm_init() -> Arc<Vec<Tstd_Tuple2_a2ca5eaf>> {
return Arc::new(Vec::<Tstd_Tuple2_a2ca5eaf>::new());
}

pub fn k_strata_verification_lean_fixture_operati_eb08e6cf_k2e3d0c92() -> Arc<Vec<Tstd_Tuple2_a2ca5eaf>> { __nm_konst(282697942389810112u64, "k_strata_verification_lean_fixture_operati_eb08e6cf_k2e3d0c92", k_strata_verification_lean_fixture_operati_eb08e6cf_k2e3d0c92__nm_init) }

fn k_strata_verification_lean_fixture_operati_eb08e6cf_k39633a0b__nm_init() -> Tstrata_types_Expr {
return Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(Arc::new(String::from("item")))) };
}

pub fn k_strata_verification_lean_fixture_operati_eb08e6cf_k39633a0b() -> Tstrata_types_Expr { __nm_konst(15793067892821317192u64, "k_strata_verification_lean_fixture_operati_eb08e6cf_k39633a0b", k_strata_verification_lean_fixture_operati_eb08e6cf_k39633a0b__nm_init) }

fn k_strata_verification_lean_fixture_operati_eb08e6cf_k43cf9565__nm_init() -> Arc<String> {
return Arc::new(String::from("note_grant"));
}

pub fn k_strata_verification_lean_fixture_operati_eb08e6cf_k43cf9565() -> Arc<String> { __nm_konst(4019561689378364419u64, "k_strata_verification_lean_fixture_operati_eb08e6cf_k43cf9565", k_strata_verification_lean_fixture_operati_eb08e6cf_k43cf9565__nm_init) }

fn k_strata_verification_lean_fixture_operati_eb08e6cf_k451f2e84__nm_init() -> Tstrata_types_FieldType {
return Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C1) };
}

pub fn k_strata_verification_lean_fixture_operati_eb08e6cf_k451f2e84() -> Tstrata_types_FieldType { __nm_konst(15159340827336945190u64, "k_strata_verification_lean_fixture_operati_eb08e6cf_k451f2e84", k_strata_verification_lean_fixture_operati_eb08e6cf_k451f2e84__nm_init) }

fn k_strata_verification_lean_fixture_operati_eb08e6cf_k5607bfc3__nm_init() -> Tstrata_types_Expr {
return Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(Arc::new(String::from("text")))) };
}

pub fn k_strata_verification_lean_fixture_operati_eb08e6cf_k5607bfc3() -> Tstrata_types_Expr { __nm_konst(12804373885106480458u64, "k_strata_verification_lean_fixture_operati_eb08e6cf_k5607bfc3", k_strata_verification_lean_fixture_operati_eb08e6cf_k5607bfc3__nm_init) }

fn k_strata_verification_lean_fixture_operati_eb08e6cf_k60018fe3__nm_init() -> Arc<Vec<Tstrata_types_TenantOperationCondition>> {
return Arc::new(Vec::<Tstrata_types_TenantOperationCondition>::new());
}

pub fn k_strata_verification_lean_fixture_operati_eb08e6cf_k60018fe3() -> Arc<Vec<Tstrata_types_TenantOperationCondition>> { __nm_konst(5132922089023576718u64, "k_strata_verification_lean_fixture_operati_eb08e6cf_k60018fe3", k_strata_verification_lean_fixture_operati_eb08e6cf_k60018fe3__nm_init) }

fn k_strata_verification_lean_fixture_operati_eb08e6cf_k64f640a3__nm_init() -> Arc<Vec<Tstrata_types_RoleId>> {
return Arc::new(Vec::<Tstrata_types_RoleId>::new());
}

pub fn k_strata_verification_lean_fixture_operati_eb08e6cf_k64f640a3() -> Arc<Vec<Tstrata_types_RoleId>> { __nm_konst(2173907162592897861u64, "k_strata_verification_lean_fixture_operati_eb08e6cf_k64f640a3", k_strata_verification_lean_fixture_operati_eb08e6cf_k64f640a3__nm_init) }

fn k_strata_verification_lean_fixture_operati_eb08e6cf_k66b3aee2__nm_init() -> Tstd_Option_28e54c83 {
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
}

pub fn k_strata_verification_lean_fixture_operati_eb08e6cf_k66b3aee2() -> Tstd_Option_28e54c83 { __nm_konst(14495723106531026948u64, "k_strata_verification_lean_fixture_operati_eb08e6cf_k66b3aee2", k_strata_verification_lean_fixture_operati_eb08e6cf_k66b3aee2__nm_init) }

fn k_strata_verification_lean_fixture_operati_eb08e6cf_k7f7c1368__nm_init() -> Arc<String> {
return Arc::new(String::from("note_count"));
}

pub fn k_strata_verification_lean_fixture_operati_eb08e6cf_k7f7c1368() -> Arc<String> { __nm_konst(15693301483377534949u64, "k_strata_verification_lean_fixture_operati_eb08e6cf_k7f7c1368", k_strata_verification_lean_fixture_operati_eb08e6cf_k7f7c1368__nm_init) }

fn k_strata_verification_lean_fixture_operati_eb08e6cf_k84669b3c__nm_init() -> Arc<String> {
return Arc::new(String::from("retag"));
}

pub fn k_strata_verification_lean_fixture_operati_eb08e6cf_k84669b3c() -> Arc<String> { __nm_konst(17533876122085690552u64, "k_strata_verification_lean_fixture_operati_eb08e6cf_k84669b3c", k_strata_verification_lean_fixture_operati_eb08e6cf_k84669b3c__nm_init) }

fn k_strata_verification_lean_fixture_operati_eb08e6cf_k90386feb__nm_init() -> Tstd_Option_36a743c9 {
return Tstd_Option_36a743c9 { v: Arc::new(__nm_Tstd_Option_36a743c9::C0) };
}

pub fn k_strata_verification_lean_fixture_operati_eb08e6cf_k90386feb() -> Tstd_Option_36a743c9 { __nm_konst(7027828574510893029u64, "k_strata_verification_lean_fixture_operati_eb08e6cf_k90386feb", k_strata_verification_lean_fixture_operati_eb08e6cf_k90386feb__nm_init) }

fn k_strata_verification_lean_fixture_operati_eb08e6cf_k95bd1fa9__nm_init() -> Tstd_Option_e67dac91 {
return Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
}

pub fn k_strata_verification_lean_fixture_operati_eb08e6cf_k95bd1fa9() -> Tstd_Option_e67dac91 { __nm_konst(14579530327459019469u64, "k_strata_verification_lean_fixture_operati_eb08e6cf_k95bd1fa9", k_strata_verification_lean_fixture_operati_eb08e6cf_k95bd1fa9__nm_init) }

fn k_strata_verification_lean_fixture_operati_eb08e6cf_k9a944fd2__nm_init() -> Arc<String> {
return Arc::new(String::from("n"));
}

pub fn k_strata_verification_lean_fixture_operati_eb08e6cf_k9a944fd2() -> Arc<String> { __nm_konst(1430635814119529240u64, "k_strata_verification_lean_fixture_operati_eb08e6cf_k9a944fd2", k_strata_verification_lean_fixture_operati_eb08e6cf_k9a944fd2__nm_init) }

fn k_strata_verification_lean_fixture_operati_eb08e6cf_ka0ca7556__nm_init() -> Tstrata_types_TenantOperationPostingOwner {
return Tstrata_types_TenantOperationPostingOwner { v: Arc::new(__nm_Tstrata_types_TenantOperationPostingOwner::C0) };
}

pub fn k_strata_verification_lean_fixture_operati_eb08e6cf_ka0ca7556() -> Tstrata_types_TenantOperationPostingOwner { __nm_konst(13224926525383810369u64, "k_strata_verification_lean_fixture_operati_eb08e6cf_ka0ca7556", k_strata_verification_lean_fixture_operati_eb08e6cf_ka0ca7556__nm_init) }

fn k_strata_verification_lean_fixture_operati_eb08e6cf_ka918bacd__nm_init() -> Arc<String> {
return Arc::new(String::from("drop"));
}

pub fn k_strata_verification_lean_fixture_operati_eb08e6cf_ka918bacd() -> Arc<String> { __nm_konst(7375917424394160019u64, "k_strata_verification_lean_fixture_operati_eb08e6cf_ka918bacd", k_strata_verification_lean_fixture_operati_eb08e6cf_ka918bacd__nm_init) }

fn k_strata_verification_lean_fixture_operati_eb08e6cf_kb91db22b__nm_init() -> Arc<Vec<Tstrata_types_TenantOperationStep>> {
return Arc::new(Vec::<Tstrata_types_TenantOperationStep>::new());
}

pub fn k_strata_verification_lean_fixture_operati_eb08e6cf_kb91db22b() -> Arc<Vec<Tstrata_types_TenantOperationStep>> { __nm_konst(16355878827760080903u64, "k_strata_verification_lean_fixture_operati_eb08e6cf_kb91db22b", k_strata_verification_lean_fixture_operati_eb08e6cf_kb91db22b__nm_init) }

fn k_strata_verification_lean_fixture_operati_eb08e6cf_kce130119__nm_init() -> Arc<String> {
return Arc::new(String::from("text"));
}

pub fn k_strata_verification_lean_fixture_operati_eb08e6cf_kce130119() -> Arc<String> { __nm_konst(12286528655017799604u64, "k_strata_verification_lean_fixture_operati_eb08e6cf_kce130119", k_strata_verification_lean_fixture_operati_eb08e6cf_kce130119__nm_init) }

fn k_strata_verification_lean_fixture_operati_eb08e6cf_kd04e8b96__nm_init() -> Arc<String> {
return Arc::new(String::from("d"));
}

pub fn k_strata_verification_lean_fixture_operati_eb08e6cf_kd04e8b96() -> Arc<String> { __nm_konst(2267325826150370487u64, "k_strata_verification_lean_fixture_operati_eb08e6cf_kd04e8b96", k_strata_verification_lean_fixture_operati_eb08e6cf_kd04e8b96__nm_init) }

fn k_strata_verification_lean_fixture_operati_eb08e6cf_kd18634a0__nm_init() -> Arc<String> {
return Arc::new(String::from("count"));
}

pub fn k_strata_verification_lean_fixture_operati_eb08e6cf_kd18634a0() -> Arc<String> { __nm_konst(14846599895854956507u64, "k_strata_verification_lean_fixture_operati_eb08e6cf_kd18634a0", k_strata_verification_lean_fixture_operati_eb08e6cf_kd18634a0__nm_init) }

fn k_strata_verification_lean_fixture_operati_eb08e6cf_kd7868aba__nm_init() -> Arc<String> {
return Arc::new(String::from("item"));
}

pub fn k_strata_verification_lean_fixture_operati_eb08e6cf_kd7868aba() -> Arc<String> { __nm_konst(16947589439215602905u64, "k_strata_verification_lean_fixture_operati_eb08e6cf_kd7868aba", k_strata_verification_lean_fixture_operati_eb08e6cf_kd7868aba__nm_init) }

fn k_strata_verification_lean_fixture_operati_eb08e6cf_ke26aa742__nm_init() -> Arc<Vec<Tstrata_types_SchemaChange>> {
return Arc::new(Vec::<Tstrata_types_SchemaChange>::new());
}

pub fn k_strata_verification_lean_fixture_operati_eb08e6cf_ke26aa742() -> Arc<Vec<Tstrata_types_SchemaChange>> { __nm_konst(7847695434169625221u64, "k_strata_verification_lean_fixture_operati_eb08e6cf_ke26aa742", k_strata_verification_lean_fixture_operati_eb08e6cf_ke26aa742__nm_init) }

fn k_strata_verification_lean_fixture_operati_eb08e6cf_ke5e764ec__nm_init() -> Arc<String> {
return Arc::new(String::from("p"));
}

pub fn k_strata_verification_lean_fixture_operati_eb08e6cf_ke5e764ec() -> Arc<String> { __nm_konst(17045979547293744626u64, "k_strata_verification_lean_fixture_operati_eb08e6cf_ke5e764ec", k_strata_verification_lean_fixture_operati_eb08e6cf_ke5e764ec__nm_init) }

fn k_strata_verification_lean_fixture_operati_eb08e6cf_ke8217ba4__nm_init() -> Tstrata_types_Expr {
return Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(Arc::new(String::from("count")))) };
}

pub fn k_strata_verification_lean_fixture_operati_eb08e6cf_ke8217ba4() -> Tstrata_types_Expr { __nm_konst(7946677448480784549u64, "k_strata_verification_lean_fixture_operati_eb08e6cf_ke8217ba4", k_strata_verification_lean_fixture_operati_eb08e6cf_ke8217ba4__nm_init) }

fn k_strata_verification_lean_fixture_operati_eb08e6cf_kedbd3f1c__nm_init() -> Arc<Vec<Tstrata_types_TenantOperationCondition>> {
let mut t_0: Arc<Vec<Tstrata_types_TenantOperationCondition>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_2: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_3: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_5: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_6: Tstrata_types_TenantOperationCondition = Tstrata_types_TenantOperationCondition::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_TenantOperationCondition>::new());
t_1 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C5) };
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(Arc::new(String::from("count")))) };
t_3 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2((0u64 as i64))) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_3)) };
t_5 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_1, t_2, t_4)) };
t_6 = Tstrata_types_TenantOperationCondition { f_0: Arc::new(String::from("count_ok")), f_1: t_5, f_2: Arc::new(String::from("count_negative")), f_3: Arc::new(String::from("the count is negative")) };
return { let mut __t = t_0; let __v = t_6; __nm_push("strata.verification.lean.fixture_operations", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_operati_eb08e6cf_kedbd3f1c() -> Arc<Vec<Tstrata_types_TenantOperationCondition>> { __nm_konst(18086841521382198286u64, "k_strata_verification_lean_fixture_operati_eb08e6cf_kedbd3f1c", k_strata_verification_lean_fixture_operati_eb08e6cf_kedbd3f1c__nm_init) }

fn k_strata_verification_lean_fixture_operati_eb08e6cf_kf5d56402__nm_init() -> Arc<String> {
return Arc::new(String::from("amt"));
}

pub fn k_strata_verification_lean_fixture_operati_eb08e6cf_kf5d56402() -> Arc<String> { __nm_konst(569615789105722744u64, "k_strata_verification_lean_fixture_operati_eb08e6cf_kf5d56402", k_strata_verification_lean_fixture_operati_eb08e6cf_kf5d56402__nm_init) }

fn k_strata_verification_lean_fixture_operati_eb08e6cf_kf78b8312__nm_init() -> Tstrata_types_FieldType {
return Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C0) };
}

pub fn k_strata_verification_lean_fixture_operati_eb08e6cf_kf78b8312() -> Tstrata_types_FieldType { __nm_konst(4823290549619836263u64, "k_strata_verification_lean_fixture_operati_eb08e6cf_kf78b8312", k_strata_verification_lean_fixture_operati_eb08e6cf_kf78b8312__nm_init) }

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc(mut a0: u8) -> Arc<Vec<Tstrata_types_SchemaChange>> {
let mut t_0: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Tstrata_types_Result_1c3ddf09 = Tstrata_types_Result_1c3ddf09::__nm_zero();
let mut v_3: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_4: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_5: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut r_6: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_8: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_10: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_11: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_12: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_13: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_14: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut t_15: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_16: Tstd_Option_1397fb54 = Tstd_Option_1397fb54::__nm_zero();
let mut t_17: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_18: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_19: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Tstrata_types_Result_1c3ddf09 = Tstrata_types_Result_1c3ddf09::__nm_zero();
let mut v_22: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_23: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_24: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut r_25: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_26: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_27: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_28: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_29: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_30: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_31: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_32: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_33: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut t_34: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_35: Tstd_Option_1397fb54 = Tstd_Option_1397fb54::__nm_zero();
let mut t_36: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_37: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_38: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Tstrata_types_Result_1c3ddf09 = Tstrata_types_Result_1c3ddf09::__nm_zero();
let mut v_41: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_42: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_43: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut r_44: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_45: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_46: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_47: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_48: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_49: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_50: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_51: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_52: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut t_53: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_54: Tstd_Option_1397fb54 = Tstd_Option_1397fb54::__nm_zero();
let mut t_55: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_56: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_57: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Tstrata_types_Result_1c3ddf09 = Tstrata_types_Result_1c3ddf09::__nm_zero();
let mut v_60: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_61: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_62: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut r_63: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_64: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_65: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_66: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_67: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_68: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_69: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_70: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_71: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut t_72: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_73: Tstd_Option_1397fb54 = Tstd_Option_1397fb54::__nm_zero();
let mut t_74: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_75: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_76: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Tstrata_types_Result_1c3ddf09 = Tstrata_types_Result_1c3ddf09::__nm_zero();
let mut v_79: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_80: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_81: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut r_82: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_83: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_84: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_85: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_86: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_87: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_88: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_89: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_90: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut t_91: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_92: Tstd_Option_1397fb54 = Tstd_Option_1397fb54::__nm_zero();
let mut t_93: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_94: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_95: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Tstrata_types_Result_1c3ddf09 = Tstrata_types_Result_1c3ddf09::__nm_zero();
let mut v_98: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_99: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_100: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut r_101: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_102: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_103: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_104: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_105: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_106: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_107: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_108: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_109: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut t_110: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_111: Tstd_Option_1397fb54 = Tstd_Option_1397fb54::__nm_zero();
let mut t_112: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_113: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_114: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_115: Arc<String> = Arc::new(String::new());
let mut t_116: Tstrata_types_Result_1c3ddf09 = Tstrata_types_Result_1c3ddf09::__nm_zero();
let mut v_117: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_118: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_119: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut r_120: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_121: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_122: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_123: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_124: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_125: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_126: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_127: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_128: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut t_129: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_130: Tstd_Option_1397fb54 = Tstd_Option_1397fb54::__nm_zero();
let mut t_131: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_132: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_133: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_134: Arc<String> = Arc::new(String::new());
let mut t_135: Tstrata_types_Result_1c3ddf09 = Tstrata_types_Result_1c3ddf09::__nm_zero();
let mut v_136: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_137: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_138: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut r_139: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_140: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_141: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_142: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_143: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_144: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_145: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_146: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_147: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut t_148: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_149: Tstd_Option_1397fb54 = Tstd_Option_1397fb54::__nm_zero();
let mut t_150: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_151: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_152: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_153: Arc<String> = Arc::new(String::new());
let mut t_154: Tstrata_types_Result_1c3ddf09 = Tstrata_types_Result_1c3ddf09::__nm_zero();
let mut v_155: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_156: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_157: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut r_158: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_159: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_160: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_161: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_162: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_163: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_164: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_165: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_166: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut t_167: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_168: Tstd_Option_1397fb54 = Tstd_Option_1397fb54::__nm_zero();
let mut t_169: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_170: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_171: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_172: Arc<String> = Arc::new(String::new());
let mut t_173: Tstrata_types_Result_1c3ddf09 = Tstrata_types_Result_1c3ddf09::__nm_zero();
let mut v_174: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_175: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_176: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut r_177: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_178: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_179: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_180: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_181: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_182: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_183: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_184: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_185: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut t_186: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_187: Tstd_Option_1397fb54 = Tstd_Option_1397fb54::__nm_zero();
let mut t_188: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_189: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_190: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_191: Arc<String> = Arc::new(String::new());
let mut t_192: Tstrata_types_Result_1c3ddf09 = Tstrata_types_Result_1c3ddf09::__nm_zero();
let mut v_193: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_194: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_195: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut r_196: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_197: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_198: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_199: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_200: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_201: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_202: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_203: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_204: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut t_205: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_206: Tstd_Option_1397fb54 = Tstd_Option_1397fb54::__nm_zero();
let mut t_207: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_208: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_209: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_210: Arc<String> = Arc::new(String::new());
let mut t_211: Tstrata_types_Result_1c3ddf09 = Tstrata_types_Result_1c3ddf09::__nm_zero();
let mut v_212: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_213: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_214: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut r_215: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_216: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_217: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_218: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_219: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_220: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_221: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_222: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_223: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut t_224: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_225: Tstd_Option_1397fb54 = Tstd_Option_1397fb54::__nm_zero();
let mut t_226: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_227: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_228: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_229: Arc<String> = Arc::new(String::new());
let mut t_230: Tstrata_types_Result_1c3ddf09 = Tstrata_types_Result_1c3ddf09::__nm_zero();
let mut v_231: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_232: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_233: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut r_234: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_235: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_236: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_237: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_238: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_239: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_240: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_241: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_242: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut t_243: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_244: Tstd_Option_1397fb54 = Tstd_Option_1397fb54::__nm_zero();
let mut t_245: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_246: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_247: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_248: Arc<String> = Arc::new(String::new());
let mut t_249: Tstrata_types_Result_1c3ddf09 = Tstrata_types_Result_1c3ddf09::__nm_zero();
let mut v_250: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_251: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_252: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut r_253: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_254: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_255: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_256: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_257: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_258: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_259: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_260: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_261: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut t_262: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_263: Tstd_Option_1397fb54 = Tstd_Option_1397fb54::__nm_zero();
let mut t_264: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_265: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_266: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_267: Arc<String> = Arc::new(String::new());
let mut t_268: Tstrata_types_Result_1c3ddf09 = Tstrata_types_Result_1c3ddf09::__nm_zero();
let mut v_269: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_270: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_271: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut r_272: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_273: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_274: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_275: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_276: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_277: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_278: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_279: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_280: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut t_281: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_282: Tstd_Option_1397fb54 = Tstd_Option_1397fb54::__nm_zero();
let mut t_283: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_284: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_285: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_286: Arc<String> = Arc::new(String::new());
let mut t_287: Tstrata_types_Result_1c3ddf09 = Tstrata_types_Result_1c3ddf09::__nm_zero();
let mut v_288: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_289: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_290: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut r_291: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_292: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_293: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_294: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_295: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_296: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_297: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_298: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_299: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut t_300: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_301: Tstd_Option_1397fb54 = Tstd_Option_1397fb54::__nm_zero();
let mut t_302: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_303: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_304: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_305: Arc<String> = Arc::new(String::new());
let mut t_306: Tstrata_types_Result_1c3ddf09 = Tstrata_types_Result_1c3ddf09::__nm_zero();
let mut v_307: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_308: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_309: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut r_310: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_311: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_312: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_313: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_314: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_315: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_316: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_317: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_318: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut t_319: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_320: Tstd_Option_1397fb54 = Tstd_Option_1397fb54::__nm_zero();
let mut t_321: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_322: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_323: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_324: Arc<String> = Arc::new(String::new());
let mut t_325: Tstrata_types_Result_1c3ddf09 = Tstrata_types_Result_1c3ddf09::__nm_zero();
let mut v_326: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_327: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_328: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut r_329: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_330: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_331: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_332: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_333: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_334: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_335: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_336: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_337: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut t_338: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_339: Tstd_Option_1397fb54 = Tstd_Option_1397fb54::__nm_zero();
let mut t_340: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_341: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_342: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_343: Arc<String> = Arc::new(String::new());
let mut t_344: Tstrata_types_Result_1c3ddf09 = Tstrata_types_Result_1c3ddf09::__nm_zero();
let mut v_345: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_346: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_347: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut r_348: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_349: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_350: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_351: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_352: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_353: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_354: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_355: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_356: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut t_357: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_358: Tstd_Option_1397fb54 = Tstd_Option_1397fb54::__nm_zero();
let mut t_359: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_360: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_361: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_362: Arc<String> = Arc::new(String::new());
let mut t_363: Tstrata_types_Result_1c3ddf09 = Tstrata_types_Result_1c3ddf09::__nm_zero();
let mut v_364: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_365: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_366: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut r_367: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_368: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_369: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_370: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_371: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_372: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_373: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_374: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_375: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut t_376: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_377: Tstd_Option_1397fb54 = Tstd_Option_1397fb54::__nm_zero();
let mut t_378: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_379: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_380: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_381: Arc<String> = Arc::new(String::new());
let mut t_382: Tstrata_types_Result_1c3ddf09 = Tstrata_types_Result_1c3ddf09::__nm_zero();
let mut v_383: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_384: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_385: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut r_386: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_387: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_388: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_389: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_390: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_391: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_392: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_393: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_394: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut t_395: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_396: Tstd_Option_1397fb54 = Tstd_Option_1397fb54::__nm_zero();
let mut t_397: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_398: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_399: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_400: Arc<String> = Arc::new(String::new());
let mut t_401: Tstrata_types_Result_1c3ddf09 = Tstrata_types_Result_1c3ddf09::__nm_zero();
let mut v_402: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_403: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_404: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut r_405: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_406: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_407: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_408: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_409: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_410: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_411: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_412: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_413: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut t_414: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_415: Tstd_Option_1397fb54 = Tstd_Option_1397fb54::__nm_zero();
let mut t_416: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_417: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_418: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_419: Arc<String> = Arc::new(String::new());
let mut t_420: Tstrata_types_Result_1c3ddf09 = Tstrata_types_Result_1c3ddf09::__nm_zero();
let mut v_421: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_422: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_423: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut r_424: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_425: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_426: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_427: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_428: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_429: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_430: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_431: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_432: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut t_433: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_434: Tstd_Option_1397fb54 = Tstd_Option_1397fb54::__nm_zero();
let mut t_435: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_436: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_437: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_438: Arc<String> = Arc::new(String::new());
let mut t_439: Tstrata_types_Result_1c3ddf09 = Tstrata_types_Result_1c3ddf09::__nm_zero();
let mut v_440: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_441: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_442: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut r_443: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_444: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_445: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_446: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_447: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_448: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_449: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_450: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_451: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut t_452: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_453: Tstd_Option_1397fb54 = Tstd_Option_1397fb54::__nm_zero();
let mut t_454: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_455: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_456: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_457: Arc<String> = Arc::new(String::new());
let mut t_458: Tstrata_types_Result_1c3ddf09 = Tstrata_types_Result_1c3ddf09::__nm_zero();
let mut v_459: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_460: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_461: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut r_462: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_463: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_464: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_465: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_466: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_467: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_468: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_469: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_470: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut t_471: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_472: Tstd_Option_1397fb54 = Tstd_Option_1397fb54::__nm_zero();
let mut t_473: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_474: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_475: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_476: Arc<String> = Arc::new(String::new());
let mut t_477: Tstrata_types_Result_1c3ddf09 = Tstrata_types_Result_1c3ddf09::__nm_zero();
let mut v_478: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_479: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_480: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut r_481: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_482: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_483: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_484: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_485: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_486: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_487: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_488: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_489: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut t_490: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_491: Tstd_Option_1397fb54 = Tstd_Option_1397fb54::__nm_zero();
let mut t_492: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_493: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_494: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_495: Arc<String> = Arc::new(String::new());
let mut t_496: Tstrata_types_Result_1c3ddf09 = Tstrata_types_Result_1c3ddf09::__nm_zero();
let mut v_497: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_498: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_499: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut r_500: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_501: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_502: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_503: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_504: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_505: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_506: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_507: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_508: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut t_509: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_510: Tstd_Option_1397fb54 = Tstd_Option_1397fb54::__nm_zero();
let mut t_511: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_512: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_513: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_514: Arc<String> = Arc::new(String::new());
let mut t_515: Tstrata_types_Result_1c3ddf09 = Tstrata_types_Result_1c3ddf09::__nm_zero();
let mut v_516: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_517: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_518: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut r_519: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_520: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_521: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_522: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_523: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_524: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_525: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_526: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_527: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut t_528: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_529: Tstd_Option_1397fb54 = Tstd_Option_1397fb54::__nm_zero();
let mut t_530: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_531: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_532: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_534: Arc<dyn Fn(Tstrata_types_SchemaChange) -> Tstrata_types_SchemaChange> = (Arc::new(|_p0: Tstrata_types_SchemaChange| -> Tstrata_types_SchemaChange { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SchemaChange) -> Tstrata_types_SchemaChange>);
let mut t_535: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_536: u64 = 0u64;
let mut t_537: u64 = 0u64;
t_0 = k_strata_verification_lean_fixture_queries_ad53c6bc_ka2c51432();
t_1 = k_strata_verification_lean_fixture_queries_ad53c6bc_k6067a227();
t_2 = k_strata_kernel_model_QueryId_new_c545d61a(t_1);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
v_3 = __f0;
r_6 = v_3;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
v_4 = __f0;
__nm_fail("strata.verification.lean.fixture_queries", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_6 = r_5;
}
_ => {
__nm_trap();
}
}
}
t_7 = k_strata_verification_lean_item_b13d8266(0u8);
t_8 = k_strata_verification_lean_fixture_queries_ad53c6bc_kd0cbbcd4();
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_10 = k_strata_verification_lean_fixture_queries_ad53c6bc_kbb51a74e();
t_11 = k_std_set_of_array_7ceb5b19_u(t_9, t_10);
t_12 = k_strata_verification_lean_fixture_queries_ad53c6bc_k34bab357();
t_13 = k_strata_verification_lean_fixture_queries_ad53c6bc_ke3589db6();
t_14 = k_strata_verification_lean_fixture_queries_ad53c6bc_k23e0b545();
t_15 = k_strata_verification_lean_fixture_queries_ad53c6bc_k165364e0();
t_16 = k_strata_verification_lean_fixture_queries_ad53c6bc_k4a3439c1();
t_17 = Tstrata_types_QueryDef { f_0: r_6, f_1: t_7, f_2: t_8, f_3: t_11, f_4: t_12, f_5: t_13, f_6: t_14, f_7: t_15, f_8: t_16 };
t_18 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_17)) };
t_19 = { let mut __t = t_0; let __v = t_18; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_20 = k_strata_verification_lean_fixture_queries_ad53c6bc_k911e898d();
t_21 = k_strata_kernel_model_QueryId_new_c545d61a(t_20);
{ let __nm_s = t_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
v_22 = __f0;
r_25 = v_22;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
v_23 = __f0;
__nm_fail("strata.verification.lean.fixture_queries", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_25 = r_24;
}
_ => {
__nm_trap();
}
}
}
t_26 = k_strata_verification_lean_item_b13d8266(0u8);
t_27 = k_strata_verification_lean_fixture_queries_ad53c6bc_k512d0cc2();
t_28 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_29 = k_strata_verification_lean_fixture_queries_ad53c6bc_k75bd5980();
t_30 = k_std_set_of_array_7ceb5b19_u(t_28, t_29);
t_31 = k_strata_verification_lean_fixture_queries_ad53c6bc_k13a3ea41();
t_32 = k_strata_verification_lean_fixture_queries_ad53c6bc_kaeb68e26();
t_33 = k_strata_verification_lean_fixture_queries_ad53c6bc_k23e0b545();
t_34 = k_strata_verification_lean_fixture_queries_ad53c6bc_k165364e0();
t_35 = k_strata_verification_lean_fixture_queries_ad53c6bc_k4a3439c1();
t_36 = Tstrata_types_QueryDef { f_0: r_25, f_1: t_26, f_2: t_27, f_3: t_30, f_4: t_31, f_5: t_32, f_6: t_33, f_7: t_34, f_8: t_35 };
t_37 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_36)) };
t_38 = { let mut __t = t_19; let __v = t_37; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_39 = k_strata_verification_lean_fixture_queries_ad53c6bc_k0191bee8();
t_40 = k_strata_kernel_model_QueryId_new_c545d61a(t_39);
{ let __nm_s = t_40;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
v_41 = __f0;
r_44 = v_41;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
v_42 = __f0;
__nm_fail("strata.verification.lean.fixture_queries", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_44 = r_43;
}
_ => {
__nm_trap();
}
}
}
t_45 = k_strata_verification_lean_part_4e1f474d(0u8);
t_46 = k_strata_verification_lean_fixture_queries_ad53c6bc_kd0cbbcd4();
t_47 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_48 = k_strata_verification_lean_fixture_queries_ad53c6bc_kbb51a74e();
t_49 = k_std_set_of_array_7ceb5b19_u(t_47, t_48);
t_50 = k_strata_verification_lean_fixture_queries_ad53c6bc_k1f0551f7();
t_51 = k_strata_verification_lean_fixture_queries_ad53c6bc_ke3589db6();
t_52 = k_strata_verification_lean_fixture_queries_ad53c6bc_k23e0b545();
t_53 = k_strata_verification_lean_fixture_queries_ad53c6bc_k165364e0();
t_54 = k_strata_verification_lean_fixture_queries_ad53c6bc_k4a3439c1();
t_55 = Tstrata_types_QueryDef { f_0: r_44, f_1: t_45, f_2: t_46, f_3: t_49, f_4: t_50, f_5: t_51, f_6: t_52, f_7: t_53, f_8: t_54 };
t_56 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_55)) };
t_57 = { let mut __t = t_38; let __v = t_56; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_58 = k_strata_verification_lean_fixture_queries_ad53c6bc_kd36eff8c();
t_59 = k_strata_kernel_model_QueryId_new_c545d61a(t_58);
{ let __nm_s = t_59;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
v_60 = __f0;
r_63 = v_60;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
v_61 = __f0;
__nm_fail("strata.verification.lean.fixture_queries", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_63 = r_62;
}
_ => {
__nm_trap();
}
}
}
t_64 = k_strata_verification_lean_ticket_7ef6042d(0u8);
t_65 = k_strata_verification_lean_fixture_queries_ad53c6bc_ka8309f87();
t_66 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_67 = k_strata_verification_lean_fixture_queries_ad53c6bc_kbb51a74e();
t_68 = k_std_set_of_array_7ceb5b19_u(t_66, t_67);
t_69 = k_strata_verification_lean_fixture_queries_ad53c6bc_ka35b780f();
t_70 = k_strata_verification_lean_fixture_queries_ad53c6bc_kdaee912c();
t_71 = k_strata_verification_lean_fixture_queries_ad53c6bc_k23e0b545();
t_72 = k_strata_verification_lean_fixture_queries_ad53c6bc_k165364e0();
t_73 = k_strata_verification_lean_fixture_queries_ad53c6bc_k4a3439c1();
t_74 = Tstrata_types_QueryDef { f_0: r_63, f_1: t_64, f_2: t_65, f_3: t_68, f_4: t_69, f_5: t_70, f_6: t_71, f_7: t_72, f_8: t_73 };
t_75 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_74)) };
t_76 = { let mut __t = t_57; let __v = t_75; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_77 = k_strata_verification_lean_fixture_queries_ad53c6bc_ka2c8094c();
t_78 = k_strata_kernel_model_QueryId_new_c545d61a(t_77);
{ let __nm_s = t_78;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
v_79 = __f0;
r_82 = v_79;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
v_80 = __f0;
__nm_fail("strata.verification.lean.fixture_queries", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_82 = r_81;
}
_ => {
__nm_trap();
}
}
}
t_83 = k_strata_verification_lean_item_b13d8266(0u8);
t_84 = k_strata_verification_lean_fixture_queries_ad53c6bc_kd0cbbcd4();
t_85 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_86 = k_strata_verification_lean_fixture_queries_ad53c6bc_kbb51a74e();
t_87 = k_std_set_of_array_7ceb5b19_u(t_85, t_86);
t_88 = k_strata_verification_lean_fixture_queries_ad53c6bc_kedd5525a();
t_89 = k_strata_verification_lean_fixture_queries_ad53c6bc_ke3589db6();
t_90 = k_strata_verification_lean_fixture_queries_ad53c6bc_k23e0b545();
t_91 = k_strata_verification_lean_fixture_queries_ad53c6bc_k165364e0();
t_92 = k_strata_verification_lean_fixture_queries_ad53c6bc_k4a3439c1();
t_93 = Tstrata_types_QueryDef { f_0: r_82, f_1: t_83, f_2: t_84, f_3: t_87, f_4: t_88, f_5: t_89, f_6: t_90, f_7: t_91, f_8: t_92 };
t_94 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_93)) };
t_95 = { let mut __t = t_76; let __v = t_94; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_96 = k_strata_verification_lean_fixture_queries_ad53c6bc_k4dc50bf3();
t_97 = k_strata_kernel_model_QueryId_new_c545d61a(t_96);
{ let __nm_s = t_97;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
v_98 = __f0;
r_101 = v_98;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
v_99 = __f0;
__nm_fail("strata.verification.lean.fixture_queries", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_101 = r_100;
}
_ => {
__nm_trap();
}
}
}
t_102 = k_strata_verification_lean_item_b13d8266(0u8);
t_103 = k_strata_verification_lean_fixture_queries_ad53c6bc_kd0cbbcd4();
t_104 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_105 = k_strata_verification_lean_fixture_queries_ad53c6bc_kbb51a74e();
t_106 = k_std_set_of_array_7ceb5b19_u(t_104, t_105);
t_107 = k_strata_verification_lean_fixture_queries_ad53c6bc_kedd5525a();
t_108 = k_strata_verification_lean_fixture_queries_ad53c6bc_kaeb68e26();
t_109 = k_strata_verification_lean_fixture_queries_ad53c6bc_k23e0b545();
t_110 = k_strata_verification_lean_fixture_queries_ad53c6bc_k165364e0();
t_111 = k_strata_verification_lean_fixture_queries_ad53c6bc_k4a3439c1();
t_112 = Tstrata_types_QueryDef { f_0: r_101, f_1: t_102, f_2: t_103, f_3: t_106, f_4: t_107, f_5: t_108, f_6: t_109, f_7: t_110, f_8: t_111 };
t_113 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_112)) };
t_114 = { let mut __t = t_95; let __v = t_113; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_115 = k_strata_verification_lean_fixture_queries_ad53c6bc_k67e3083d();
t_116 = k_strata_kernel_model_QueryId_new_c545d61a(t_115);
{ let __nm_s = t_116;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
v_117 = __f0;
r_120 = v_117;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
v_118 = __f0;
__nm_fail("strata.verification.lean.fixture_queries", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_120 = r_119;
}
_ => {
__nm_trap();
}
}
}
t_121 = k_strata_verification_lean_item_b13d8266(0u8);
t_122 = k_strata_verification_lean_fixture_queries_ad53c6bc_k7c5b8df0();
t_123 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_124 = k_strata_verification_lean_fixture_queries_ad53c6bc_k013eb318();
t_125 = k_std_set_of_array_7ceb5b19_u(t_123, t_124);
t_126 = k_strata_verification_lean_fixture_queries_ad53c6bc_k6e3c409a();
t_127 = k_strata_verification_lean_fixture_queries_ad53c6bc_ke3589db6();
t_128 = k_strata_verification_lean_fixture_queries_ad53c6bc_k23e0b545();
t_129 = k_strata_verification_lean_fixture_queries_ad53c6bc_k165364e0();
t_130 = k_strata_verification_lean_fixture_queries_ad53c6bc_k4a3439c1();
t_131 = Tstrata_types_QueryDef { f_0: r_120, f_1: t_121, f_2: t_122, f_3: t_125, f_4: t_126, f_5: t_127, f_6: t_128, f_7: t_129, f_8: t_130 };
t_132 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_131)) };
t_133 = { let mut __t = t_114; let __v = t_132; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_134 = k_strata_verification_lean_fixture_queries_ad53c6bc_k6a378240();
t_135 = k_strata_kernel_model_QueryId_new_c545d61a(t_134);
{ let __nm_s = t_135;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
v_136 = __f0;
r_139 = v_136;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
v_137 = __f0;
__nm_fail("strata.verification.lean.fixture_queries", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_139 = r_138;
}
_ => {
__nm_trap();
}
}
}
t_140 = k_strata_verification_lean_item_b13d8266(0u8);
t_141 = k_strata_verification_lean_fixture_queries_ad53c6bc_ke5019d33();
t_142 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_143 = k_strata_verification_lean_fixture_queries_ad53c6bc_kfb0ee748();
t_144 = k_std_set_of_array_7ceb5b19_u(t_142, t_143);
t_145 = k_strata_verification_lean_fixture_queries_ad53c6bc_kedd5525a();
t_146 = k_strata_verification_lean_fixture_queries_ad53c6bc_ke3589db6();
t_147 = k_strata_verification_lean_fixture_queries_ad53c6bc_k23e0b545();
t_148 = k_strata_verification_lean_fixture_queries_ad53c6bc_k165364e0();
t_149 = k_strata_verification_lean_fixture_queries_ad53c6bc_k4a3439c1();
t_150 = Tstrata_types_QueryDef { f_0: r_139, f_1: t_140, f_2: t_141, f_3: t_144, f_4: t_145, f_5: t_146, f_6: t_147, f_7: t_148, f_8: t_149 };
t_151 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_150)) };
t_152 = { let mut __t = t_133; let __v = t_151; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_153 = k_strata_verification_lean_fixture_queries_ad53c6bc_k9c64a197();
t_154 = k_strata_kernel_model_QueryId_new_c545d61a(t_153);
{ let __nm_s = t_154;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
v_155 = __f0;
r_158 = v_155;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
v_156 = __f0;
__nm_fail("strata.verification.lean.fixture_queries", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_158 = r_157;
}
_ => {
__nm_trap();
}
}
}
t_159 = k_strata_verification_lean_item_b13d8266(0u8);
t_160 = k_strata_verification_lean_fixture_queries_ad53c6bc_kdbaca51c();
t_161 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_162 = k_strata_verification_lean_fixture_queries_ad53c6bc_kbb51a74e();
t_163 = k_std_set_of_array_7ceb5b19_u(t_161, t_162);
t_164 = k_strata_verification_lean_fixture_queries_ad53c6bc_kedd5525a();
t_165 = k_strata_verification_lean_fixture_queries_ad53c6bc_kdaee912c();
t_166 = k_strata_verification_lean_fixture_queries_ad53c6bc_k23e0b545();
t_167 = k_strata_verification_lean_fixture_queries_ad53c6bc_k165364e0();
t_168 = k_strata_verification_lean_fixture_queries_ad53c6bc_k4a3439c1();
t_169 = Tstrata_types_QueryDef { f_0: r_158, f_1: t_159, f_2: t_160, f_3: t_163, f_4: t_164, f_5: t_165, f_6: t_166, f_7: t_167, f_8: t_168 };
t_170 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_169)) };
t_171 = { let mut __t = t_152; let __v = t_170; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_172 = k_strata_verification_lean_fixture_queries_ad53c6bc_k07268899();
t_173 = k_strata_kernel_model_QueryId_new_c545d61a(t_172);
{ let __nm_s = t_173;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
v_174 = __f0;
r_177 = v_174;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
v_175 = __f0;
__nm_fail("strata.verification.lean.fixture_queries", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_177 = r_176;
}
_ => {
__nm_trap();
}
}
}
t_178 = k_strata_verification_lean_item_b13d8266(0u8);
t_179 = k_strata_verification_lean_fixture_queries_ad53c6bc_ke5019d33();
t_180 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_181 = k_strata_verification_lean_fixture_queries_ad53c6bc_kfb0ee748();
t_182 = k_std_set_of_array_7ceb5b19_u(t_180, t_181);
t_183 = k_strata_verification_lean_fixture_queries_ad53c6bc_k34bab357();
t_184 = k_strata_verification_lean_fixture_queries_ad53c6bc_kaeb68e26();
t_185 = k_strata_verification_lean_fixture_queries_ad53c6bc_k23e0b545();
t_186 = k_strata_verification_lean_fixture_queries_ad53c6bc_k165364e0();
t_187 = k_strata_verification_lean_fixture_queries_ad53c6bc_k4a3439c1();
t_188 = Tstrata_types_QueryDef { f_0: r_177, f_1: t_178, f_2: t_179, f_3: t_182, f_4: t_183, f_5: t_184, f_6: t_185, f_7: t_186, f_8: t_187 };
t_189 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_188)) };
t_190 = { let mut __t = t_171; let __v = t_189; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_191 = k_strata_verification_lean_fixture_queries_ad53c6bc_k29255189();
t_192 = k_strata_kernel_model_QueryId_new_c545d61a(t_191);
{ let __nm_s = t_192;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
v_193 = __f0;
r_196 = v_193;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
v_194 = __f0;
__nm_fail("strata.verification.lean.fixture_queries", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_196 = r_195;
}
_ => {
__nm_trap();
}
}
}
t_197 = k_strata_verification_lean_item_b13d8266(0u8);
t_198 = k_strata_verification_lean_fixture_queries_ad53c6bc_k92cb0d8c();
t_199 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_200 = k_strata_verification_lean_fixture_queries_ad53c6bc_kbb51a74e();
t_201 = k_std_set_of_array_7ceb5b19_u(t_199, t_200);
t_202 = k_strata_verification_lean_fixture_queries_ad53c6bc_k34bab357();
t_203 = k_strata_verification_lean_fixture_queries_ad53c6bc_ke3589db6();
t_204 = k_strata_verification_lean_fixture_queries_ad53c6bc_k23e0b545();
t_205 = k_strata_verification_lean_fixture_queries_ad53c6bc_k165364e0();
t_206 = k_strata_verification_lean_fixture_queries_ad53c6bc_k4a3439c1();
t_207 = Tstrata_types_QueryDef { f_0: r_196, f_1: t_197, f_2: t_198, f_3: t_201, f_4: t_202, f_5: t_203, f_6: t_204, f_7: t_205, f_8: t_206 };
t_208 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_207)) };
t_209 = { let mut __t = t_190; let __v = t_208; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_210 = k_strata_verification_lean_fixture_queries_ad53c6bc_kb5f97bc8();
t_211 = k_strata_kernel_model_QueryId_new_c545d61a(t_210);
{ let __nm_s = t_211;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
v_212 = __f0;
r_215 = v_212;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
v_213 = __f0;
__nm_fail("strata.verification.lean.fixture_queries", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_215 = r_214;
}
_ => {
__nm_trap();
}
}
}
t_216 = k_strata_verification_lean_item_b13d8266(0u8);
t_217 = k_strata_verification_lean_fixture_queries_ad53c6bc_k5e59c168();
t_218 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_219 = k_strata_verification_lean_fixture_queries_ad53c6bc_kbb51a74e();
t_220 = k_std_set_of_array_7ceb5b19_u(t_218, t_219);
t_221 = k_strata_verification_lean_fixture_queries_ad53c6bc_kedd5525a();
t_222 = k_strata_verification_lean_fixture_queries_ad53c6bc_ke3589db6();
t_223 = k_strata_verification_lean_fixture_queries_ad53c6bc_k23e0b545();
t_224 = k_strata_verification_lean_fixture_queries_ad53c6bc_k165364e0();
t_225 = k_strata_verification_lean_fixture_queries_ad53c6bc_k4a3439c1();
t_226 = Tstrata_types_QueryDef { f_0: r_215, f_1: t_216, f_2: t_217, f_3: t_220, f_4: t_221, f_5: t_222, f_6: t_223, f_7: t_224, f_8: t_225 };
t_227 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_226)) };
t_228 = { let mut __t = t_209; let __v = t_227; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_229 = k_strata_verification_lean_fixture_queries_ad53c6bc_kfa0d3490();
t_230 = k_strata_kernel_model_QueryId_new_c545d61a(t_229);
{ let __nm_s = t_230;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
v_231 = __f0;
r_234 = v_231;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
v_232 = __f0;
__nm_fail("strata.verification.lean.fixture_queries", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_234 = r_233;
}
_ => {
__nm_trap();
}
}
}
t_235 = k_strata_verification_lean_item_b13d8266(0u8);
t_236 = k_strata_verification_lean_fixture_queries_ad53c6bc_k61c9259c();
t_237 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_238 = k_strata_verification_lean_fixture_queries_ad53c6bc_kfb0ee748();
t_239 = k_std_set_of_array_7ceb5b19_u(t_237, t_238);
t_240 = k_strata_verification_lean_fixture_queries_ad53c6bc_kedd5525a();
t_241 = k_strata_verification_lean_fixture_queries_ad53c6bc_ke3589db6();
t_242 = k_strata_verification_lean_fixture_queries_ad53c6bc_k23e0b545();
t_243 = k_strata_verification_lean_fixture_queries_ad53c6bc_k165364e0();
t_244 = k_strata_verification_lean_fixture_queries_ad53c6bc_k4a3439c1();
t_245 = Tstrata_types_QueryDef { f_0: r_234, f_1: t_235, f_2: t_236, f_3: t_239, f_4: t_240, f_5: t_241, f_6: t_242, f_7: t_243, f_8: t_244 };
t_246 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_245)) };
t_247 = { let mut __t = t_228; let __v = t_246; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_248 = k_strata_verification_lean_fixture_queries_ad53c6bc_kad5b3da1();
t_249 = k_strata_kernel_model_QueryId_new_c545d61a(t_248);
{ let __nm_s = t_249;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
v_250 = __f0;
r_253 = v_250;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
v_251 = __f0;
__nm_fail("strata.verification.lean.fixture_queries", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_253 = r_252;
}
_ => {
__nm_trap();
}
}
}
t_254 = k_strata_verification_lean_item_b13d8266(0u8);
t_255 = k_strata_verification_lean_fixture_queries_ad53c6bc_kf2909660();
t_256 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_257 = k_strata_verification_lean_fixture_queries_ad53c6bc_k10f08744();
t_258 = k_std_set_of_array_7ceb5b19_u(t_256, t_257);
t_259 = k_strata_verification_lean_fixture_queries_ad53c6bc_kedd5525a();
t_260 = k_strata_verification_lean_fixture_queries_ad53c6bc_kcd42ed32();
t_261 = k_strata_verification_lean_fixture_queries_ad53c6bc_k23e0b545();
t_262 = k_strata_verification_lean_fixture_queries_ad53c6bc_k165364e0();
t_263 = k_strata_verification_lean_fixture_queries_ad53c6bc_k4a3439c1();
t_264 = Tstrata_types_QueryDef { f_0: r_253, f_1: t_254, f_2: t_255, f_3: t_258, f_4: t_259, f_5: t_260, f_6: t_261, f_7: t_262, f_8: t_263 };
t_265 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_264)) };
t_266 = { let mut __t = t_247; let __v = t_265; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_267 = k_strata_verification_lean_fixture_queries_ad53c6bc_kf10e9ff8();
t_268 = k_strata_kernel_model_QueryId_new_c545d61a(t_267);
{ let __nm_s = t_268;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
v_269 = __f0;
r_272 = v_269;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
v_270 = __f0;
__nm_fail("strata.verification.lean.fixture_queries", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_272 = r_271;
}
_ => {
__nm_trap();
}
}
}
t_273 = k_strata_verification_lean_item_b13d8266(0u8);
t_274 = k_strata_verification_lean_fixture_queries_ad53c6bc_k0bb557b7();
t_275 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_276 = k_strata_verification_lean_fixture_queries_ad53c6bc_kef7ac27a();
t_277 = k_std_set_of_array_7ceb5b19_u(t_275, t_276);
t_278 = k_strata_verification_lean_fixture_queries_ad53c6bc_k34bab357();
t_279 = k_strata_verification_lean_fixture_queries_ad53c6bc_ke3589db6();
t_280 = k_strata_verification_lean_fixture_queries_ad53c6bc_k23e0b545();
t_281 = k_strata_verification_lean_fixture_queries_ad53c6bc_k165364e0();
t_282 = k_strata_verification_lean_fixture_queries_ad53c6bc_k4a3439c1();
t_283 = Tstrata_types_QueryDef { f_0: r_272, f_1: t_273, f_2: t_274, f_3: t_277, f_4: t_278, f_5: t_279, f_6: t_280, f_7: t_281, f_8: t_282 };
t_284 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_283)) };
t_285 = { let mut __t = t_266; let __v = t_284; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_286 = k_strata_verification_lean_fixture_queries_ad53c6bc_k630e0d70();
t_287 = k_strata_kernel_model_QueryId_new_c545d61a(t_286);
{ let __nm_s = t_287;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
v_288 = __f0;
r_291 = v_288;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
v_289 = __f0;
__nm_fail("strata.verification.lean.fixture_queries", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_291 = r_290;
}
_ => {
__nm_trap();
}
}
}
t_292 = k_strata_verification_lean_item_b13d8266(0u8);
t_293 = k_strata_verification_lean_fixture_queries_ad53c6bc_kab09f597();
t_294 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_295 = k_strata_verification_lean_fixture_queries_ad53c6bc_kbb51a74e();
t_296 = k_std_set_of_array_7ceb5b19_u(t_294, t_295);
t_297 = k_strata_verification_lean_fixture_queries_ad53c6bc_kedd5525a();
t_298 = k_strata_verification_lean_fixture_queries_ad53c6bc_ke3589db6();
t_299 = k_strata_verification_lean_fixture_queries_ad53c6bc_k23e0b545();
t_300 = k_strata_verification_lean_fixture_queries_ad53c6bc_k165364e0();
t_301 = k_strata_verification_lean_fixture_queries_ad53c6bc_k4a3439c1();
t_302 = Tstrata_types_QueryDef { f_0: r_291, f_1: t_292, f_2: t_293, f_3: t_296, f_4: t_297, f_5: t_298, f_6: t_299, f_7: t_300, f_8: t_301 };
t_303 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_302)) };
t_304 = { let mut __t = t_285; let __v = t_303; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_305 = k_strata_verification_lean_fixture_queries_ad53c6bc_k1abc1258();
t_306 = k_strata_kernel_model_QueryId_new_c545d61a(t_305);
{ let __nm_s = t_306;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
v_307 = __f0;
r_310 = v_307;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
v_308 = __f0;
__nm_fail("strata.verification.lean.fixture_queries", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_310 = r_309;
}
_ => {
__nm_trap();
}
}
}
t_311 = k_strata_verification_lean_item_b13d8266(0u8);
t_312 = k_strata_verification_lean_fixture_queries_ad53c6bc_ka3ae68f5();
t_313 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_314 = k_strata_verification_lean_fixture_queries_ad53c6bc_kfb0ee748();
t_315 = k_std_set_of_array_7ceb5b19_u(t_313, t_314);
t_316 = k_strata_verification_lean_fixture_queries_ad53c6bc_k83cd4e45();
t_317 = k_strata_verification_lean_fixture_queries_ad53c6bc_ke3589db6();
t_318 = k_strata_verification_lean_fixture_queries_ad53c6bc_k23e0b545();
t_319 = k_strata_verification_lean_fixture_queries_ad53c6bc_k165364e0();
t_320 = k_strata_verification_lean_fixture_queries_ad53c6bc_k4a3439c1();
t_321 = Tstrata_types_QueryDef { f_0: r_310, f_1: t_311, f_2: t_312, f_3: t_315, f_4: t_316, f_5: t_317, f_6: t_318, f_7: t_319, f_8: t_320 };
t_322 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_321)) };
t_323 = { let mut __t = t_304; let __v = t_322; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_324 = k_strata_verification_lean_fixture_queries_ad53c6bc_k2ca6946b();
t_325 = k_strata_kernel_model_QueryId_new_c545d61a(t_324);
{ let __nm_s = t_325;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
v_326 = __f0;
r_329 = v_326;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
v_327 = __f0;
__nm_fail("strata.verification.lean.fixture_queries", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_329 = r_328;
}
_ => {
__nm_trap();
}
}
}
t_330 = k_strata_verification_lean_item_b13d8266(0u8);
t_331 = k_strata_verification_lean_fixture_queries_ad53c6bc_k9a73d680();
t_332 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_333 = k_strata_verification_lean_fixture_queries_ad53c6bc_k013eb318();
t_334 = k_std_set_of_array_7ceb5b19_u(t_332, t_333);
t_335 = k_strata_verification_lean_fixture_queries_ad53c6bc_k6e3c409a();
t_336 = k_strata_verification_lean_fixture_queries_ad53c6bc_kdaee912c();
t_337 = k_strata_verification_lean_fixture_queries_ad53c6bc_k23e0b545();
t_338 = k_strata_verification_lean_fixture_queries_ad53c6bc_k165364e0();
t_339 = k_strata_verification_lean_fixture_queries_ad53c6bc_k4a3439c1();
t_340 = Tstrata_types_QueryDef { f_0: r_329, f_1: t_330, f_2: t_331, f_3: t_334, f_4: t_335, f_5: t_336, f_6: t_337, f_7: t_338, f_8: t_339 };
t_341 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_340)) };
t_342 = { let mut __t = t_323; let __v = t_341; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_343 = k_strata_verification_lean_fixture_queries_ad53c6bc_kbb535b31();
t_344 = k_strata_kernel_model_QueryId_new_c545d61a(t_343);
{ let __nm_s = t_344;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
v_345 = __f0;
r_348 = v_345;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
v_346 = __f0;
__nm_fail("strata.verification.lean.fixture_queries", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_348 = r_347;
}
_ => {
__nm_trap();
}
}
}
t_349 = k_strata_verification_lean_item_b13d8266(0u8);
t_350 = k_strata_verification_lean_fixture_queries_ad53c6bc_k85decfc8();
t_351 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_352 = k_strata_verification_lean_fixture_queries_ad53c6bc_kbb51a74e();
t_353 = k_std_set_of_array_7ceb5b19_u(t_351, t_352);
t_354 = k_strata_verification_lean_fixture_queries_ad53c6bc_kedd5525a();
t_355 = k_strata_verification_lean_fixture_queries_ad53c6bc_kaeb68e26();
t_356 = k_strata_verification_lean_fixture_queries_ad53c6bc_k23e0b545();
t_357 = k_strata_verification_lean_fixture_queries_ad53c6bc_k165364e0();
t_358 = k_strata_verification_lean_fixture_queries_ad53c6bc_k4a3439c1();
t_359 = Tstrata_types_QueryDef { f_0: r_348, f_1: t_349, f_2: t_350, f_3: t_353, f_4: t_354, f_5: t_355, f_6: t_356, f_7: t_357, f_8: t_358 };
t_360 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_359)) };
t_361 = { let mut __t = t_342; let __v = t_360; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_362 = k_strata_verification_lean_fixture_queries_ad53c6bc_k0fbd6928();
t_363 = k_strata_kernel_model_QueryId_new_c545d61a(t_362);
{ let __nm_s = t_363;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
v_364 = __f0;
r_367 = v_364;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
v_365 = __f0;
__nm_fail("strata.verification.lean.fixture_queries", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_367 = r_366;
}
_ => {
__nm_trap();
}
}
}
t_368 = k_strata_verification_lean_item_b13d8266(0u8);
t_369 = k_strata_verification_lean_fixture_queries_ad53c6bc_kf47bb42d();
t_370 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_371 = k_strata_verification_lean_fixture_queries_ad53c6bc_kfe3d1772();
t_372 = k_std_set_of_array_7ceb5b19_u(t_370, t_371);
t_373 = k_strata_verification_lean_fixture_queries_ad53c6bc_kedd5525a();
t_374 = k_strata_verification_lean_fixture_queries_ad53c6bc_ke3589db6();
t_375 = k_strata_verification_lean_fixture_queries_ad53c6bc_k23e0b545();
t_376 = k_strata_verification_lean_fixture_queries_ad53c6bc_k165364e0();
t_377 = k_strata_verification_lean_fixture_queries_ad53c6bc_k4a3439c1();
t_378 = Tstrata_types_QueryDef { f_0: r_367, f_1: t_368, f_2: t_369, f_3: t_372, f_4: t_373, f_5: t_374, f_6: t_375, f_7: t_376, f_8: t_377 };
t_379 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_378)) };
t_380 = { let mut __t = t_361; let __v = t_379; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_381 = k_strata_verification_lean_fixture_queries_ad53c6bc_ke3b2b8f0();
t_382 = k_strata_kernel_model_QueryId_new_c545d61a(t_381);
{ let __nm_s = t_382;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
v_383 = __f0;
r_386 = v_383;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
v_384 = __f0;
__nm_fail("strata.verification.lean.fixture_queries", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_386 = r_385;
}
_ => {
__nm_trap();
}
}
}
t_387 = k_strata_verification_lean_item_b13d8266(0u8);
t_388 = k_strata_verification_lean_fixture_queries_ad53c6bc_ka2d6d3a9();
t_389 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_390 = k_strata_verification_lean_fixture_queries_ad53c6bc_k9771436a();
t_391 = k_std_set_of_array_7ceb5b19_u(t_389, t_390);
t_392 = k_strata_verification_lean_fixture_queries_ad53c6bc_k34bab357();
t_393 = k_strata_verification_lean_fixture_queries_ad53c6bc_ke3589db6();
t_394 = k_strata_verification_lean_fixture_queries_ad53c6bc_k23e0b545();
t_395 = k_strata_verification_lean_fixture_queries_ad53c6bc_k165364e0();
t_396 = k_strata_verification_lean_fixture_queries_ad53c6bc_k4a3439c1();
t_397 = Tstrata_types_QueryDef { f_0: r_386, f_1: t_387, f_2: t_388, f_3: t_391, f_4: t_392, f_5: t_393, f_6: t_394, f_7: t_395, f_8: t_396 };
t_398 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_397)) };
t_399 = { let mut __t = t_380; let __v = t_398; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_400 = k_strata_verification_lean_fixture_queries_ad53c6bc_k3620fa13();
t_401 = k_strata_kernel_model_QueryId_new_c545d61a(t_400);
{ let __nm_s = t_401;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
v_402 = __f0;
r_405 = v_402;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
v_403 = __f0;
__nm_fail("strata.verification.lean.fixture_queries", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_405 = r_404;
}
_ => {
__nm_trap();
}
}
}
t_406 = k_strata_verification_lean_item_b13d8266(0u8);
t_407 = k_strata_verification_lean_fixture_queries_ad53c6bc_kf47bb42d();
t_408 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_409 = k_strata_verification_lean_fixture_queries_ad53c6bc_kfe3d1772();
t_410 = k_std_set_of_array_7ceb5b19_u(t_408, t_409);
t_411 = k_strata_verification_lean_fixture_queries_ad53c6bc_k6e3c409a();
t_412 = k_strata_verification_lean_fixture_queries_ad53c6bc_kaeb68e26();
t_413 = k_strata_verification_lean_fixture_queries_ad53c6bc_k23e0b545();
t_414 = k_strata_verification_lean_fixture_queries_ad53c6bc_k165364e0();
t_415 = k_strata_verification_lean_fixture_queries_ad53c6bc_k4a3439c1();
t_416 = Tstrata_types_QueryDef { f_0: r_405, f_1: t_406, f_2: t_407, f_3: t_410, f_4: t_411, f_5: t_412, f_6: t_413, f_7: t_414, f_8: t_415 };
t_417 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_416)) };
t_418 = { let mut __t = t_399; let __v = t_417; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_419 = k_strata_verification_lean_fixture_queries_ad53c6bc_k5447074c();
t_420 = k_strata_kernel_model_QueryId_new_c545d61a(t_419);
{ let __nm_s = t_420;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
v_421 = __f0;
r_424 = v_421;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
v_422 = __f0;
__nm_fail("strata.verification.lean.fixture_queries", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_424 = r_423;
}
_ => {
__nm_trap();
}
}
}
t_425 = k_strata_verification_lean_item_b13d8266(0u8);
t_426 = k_strata_verification_lean_fixture_queries_ad53c6bc_k8ed931a4();
t_427 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_428 = k_strata_verification_lean_fixture_queries_ad53c6bc_kbb51a74e();
t_429 = k_std_set_of_array_7ceb5b19_u(t_427, t_428);
t_430 = k_strata_verification_lean_fixture_queries_ad53c6bc_kedd5525a();
t_431 = k_strata_verification_lean_fixture_queries_ad53c6bc_ke3589db6();
t_432 = k_strata_verification_lean_fixture_queries_ad53c6bc_k23e0b545();
t_433 = k_strata_verification_lean_fixture_queries_ad53c6bc_k165364e0();
t_434 = k_strata_verification_lean_fixture_queries_ad53c6bc_k4a3439c1();
t_435 = Tstrata_types_QueryDef { f_0: r_424, f_1: t_425, f_2: t_426, f_3: t_429, f_4: t_430, f_5: t_431, f_6: t_432, f_7: t_433, f_8: t_434 };
t_436 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_435)) };
t_437 = { let mut __t = t_418; let __v = t_436; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_438 = k_strata_verification_lean_fixture_queries_ad53c6bc_kda7fd782();
t_439 = k_strata_kernel_model_QueryId_new_c545d61a(t_438);
{ let __nm_s = t_439;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
v_440 = __f0;
r_443 = v_440;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
v_441 = __f0;
__nm_fail("strata.verification.lean.fixture_queries", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_443 = r_442;
}
_ => {
__nm_trap();
}
}
}
t_444 = k_strata_verification_lean_item_b13d8266(0u8);
t_445 = k_strata_verification_lean_fixture_queries_ad53c6bc_kcdcfbe84();
t_446 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_447 = k_strata_verification_lean_fixture_queries_ad53c6bc_ka1a3d521();
t_448 = k_std_set_of_array_7ceb5b19_u(t_446, t_447);
t_449 = k_strata_verification_lean_fixture_queries_ad53c6bc_kedd5525a();
t_450 = k_strata_verification_lean_fixture_queries_ad53c6bc_ke3589db6();
t_451 = k_strata_verification_lean_fixture_queries_ad53c6bc_k23e0b545();
t_452 = k_strata_verification_lean_fixture_queries_ad53c6bc_k165364e0();
t_453 = k_strata_verification_lean_fixture_queries_ad53c6bc_k4a3439c1();
t_454 = Tstrata_types_QueryDef { f_0: r_443, f_1: t_444, f_2: t_445, f_3: t_448, f_4: t_449, f_5: t_450, f_6: t_451, f_7: t_452, f_8: t_453 };
t_455 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_454)) };
t_456 = { let mut __t = t_437; let __v = t_455; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_457 = k_strata_verification_lean_fixture_queries_ad53c6bc_k2d113d20();
t_458 = k_strata_kernel_model_QueryId_new_c545d61a(t_457);
{ let __nm_s = t_458;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
v_459 = __f0;
r_462 = v_459;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
v_460 = __f0;
__nm_fail("strata.verification.lean.fixture_queries", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_462 = r_461;
}
_ => {
__nm_trap();
}
}
}
t_463 = k_strata_verification_lean_item_b13d8266(0u8);
t_464 = k_strata_verification_lean_fixture_queries_ad53c6bc_k2954dd5b();
t_465 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_466 = k_strata_verification_lean_fixture_queries_ad53c6bc_kfb0ee748();
t_467 = k_std_set_of_array_7ceb5b19_u(t_465, t_466);
t_468 = k_strata_verification_lean_fixture_queries_ad53c6bc_kedd5525a();
t_469 = k_strata_verification_lean_fixture_queries_ad53c6bc_ke3589db6();
t_470 = k_strata_verification_lean_fixture_queries_ad53c6bc_k23e0b545();
t_471 = k_strata_verification_lean_fixture_queries_ad53c6bc_k165364e0();
t_472 = k_strata_verification_lean_fixture_queries_ad53c6bc_k4a3439c1();
t_473 = Tstrata_types_QueryDef { f_0: r_462, f_1: t_463, f_2: t_464, f_3: t_467, f_4: t_468, f_5: t_469, f_6: t_470, f_7: t_471, f_8: t_472 };
t_474 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_473)) };
t_475 = { let mut __t = t_456; let __v = t_474; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_476 = k_strata_verification_lean_fixture_queries_ad53c6bc_kd53124f4();
t_477 = k_strata_kernel_model_QueryId_new_c545d61a(t_476);
{ let __nm_s = t_477;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
v_478 = __f0;
r_481 = v_478;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
v_479 = __f0;
__nm_fail("strata.verification.lean.fixture_queries", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_481 = r_480;
}
_ => {
__nm_trap();
}
}
}
t_482 = k_strata_verification_lean_item_b13d8266(0u8);
t_483 = k_strata_verification_lean_fixture_queries_ad53c6bc_k9017f73b();
t_484 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_485 = k_strata_verification_lean_fixture_queries_ad53c6bc_kfe3d1772();
t_486 = k_std_set_of_array_7ceb5b19_u(t_484, t_485);
t_487 = k_strata_verification_lean_fixture_queries_ad53c6bc_kedd5525a();
t_488 = k_strata_verification_lean_fixture_queries_ad53c6bc_ke3589db6();
t_489 = k_strata_verification_lean_fixture_queries_ad53c6bc_k23e0b545();
t_490 = k_strata_verification_lean_fixture_queries_ad53c6bc_k165364e0();
t_491 = k_strata_verification_lean_fixture_queries_ad53c6bc_k4a3439c1();
t_492 = Tstrata_types_QueryDef { f_0: r_481, f_1: t_482, f_2: t_483, f_3: t_486, f_4: t_487, f_5: t_488, f_6: t_489, f_7: t_490, f_8: t_491 };
t_493 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_492)) };
t_494 = { let mut __t = t_475; let __v = t_493; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_495 = k_strata_verification_lean_fixture_queries_ad53c6bc_k5180ea1c();
t_496 = k_strata_kernel_model_QueryId_new_c545d61a(t_495);
{ let __nm_s = t_496;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
v_497 = __f0;
r_500 = v_497;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
v_498 = __f0;
__nm_fail("strata.verification.lean.fixture_queries", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_500 = r_499;
}
_ => {
__nm_trap();
}
}
}
t_501 = k_strata_verification_lean_item_b13d8266(0u8);
t_502 = k_strata_verification_lean_fixture_queries_ad53c6bc_k31a55bb2();
t_503 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_504 = k_strata_verification_lean_fixture_queries_ad53c6bc_kfe3d1772();
t_505 = k_std_set_of_array_7ceb5b19_u(t_503, t_504);
t_506 = k_strata_verification_lean_fixture_queries_ad53c6bc_k34bab357();
t_507 = k_strata_verification_lean_fixture_queries_ad53c6bc_kaeb68e26();
t_508 = k_strata_verification_lean_fixture_queries_ad53c6bc_k23e0b545();
t_509 = k_strata_verification_lean_fixture_queries_ad53c6bc_k165364e0();
t_510 = k_strata_verification_lean_fixture_queries_ad53c6bc_k4a3439c1();
t_511 = Tstrata_types_QueryDef { f_0: r_500, f_1: t_501, f_2: t_502, f_3: t_505, f_4: t_506, f_5: t_507, f_6: t_508, f_7: t_509, f_8: t_510 };
t_512 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_511)) };
t_513 = { let mut __t = t_494; let __v = t_512; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_514 = k_strata_verification_lean_fixture_queries_ad53c6bc_k8560e440();
t_515 = k_strata_kernel_model_QueryId_new_c545d61a(t_514);
{ let __nm_s = t_515;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
v_516 = __f0;
r_519 = v_516;
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
v_517 = __f0;
__nm_fail("strata.verification.lean.fixture_queries", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_519 = r_518;
}
_ => {
__nm_trap();
}
}
}
t_520 = k_strata_verification_lean_item_b13d8266(0u8);
t_521 = k_strata_verification_lean_fixture_queries_ad53c6bc_k4ad8aaf5();
t_522 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_523 = k_strata_verification_lean_fixture_queries_ad53c6bc_k9771436a();
t_524 = k_std_set_of_array_7ceb5b19_u(t_522, t_523);
t_525 = k_strata_verification_lean_fixture_queries_ad53c6bc_k6e3c409a();
t_526 = k_strata_verification_lean_fixture_queries_ad53c6bc_ke3589db6();
t_527 = k_strata_verification_lean_fixture_queries_ad53c6bc_k23e0b545();
t_528 = k_strata_verification_lean_fixture_queries_ad53c6bc_k165364e0();
t_529 = k_strata_verification_lean_fixture_queries_ad53c6bc_k4a3439c1();
t_530 = Tstrata_types_QueryDef { f_0: r_519, f_1: t_520, f_2: t_521, f_3: t_524, f_4: t_525, f_5: t_526, f_6: t_527, f_7: t_528, f_8: t_529 };
t_531 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_530)) };
t_532 = { let mut __t = t_513; let __v = t_531; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_534 = { (Arc::new(move |_a0: Tstrata_types_SchemaChange| -> Tstrata_types_SchemaChange { k_strata_verification_lean_fixture_queries_ad53c6bc_l_533(_a0) }) as Arc<dyn Fn(Tstrata_types_SchemaChange) -> Tstrata_types_SchemaChange>) };
t_535 = Arc::new(Vec::<Tstrata_types_SchemaChange>::new());
t_536 = 0u64;
t_537 = (t_532.len() as u64);
'l_L_538: loop {
__nm_tick("strata.verification.lean.fixture_queries");
if ((((t_536) >= (t_537)) as u8)) != 0 {
break 'l_L_538;
} else {
}
{ let __v = (&*(t_534.clone()))(t_532[__nm_ix(t_536)].clone()); __nm_push("strata.verification.lean.fixture_queries", &mut t_535, __v); }
t_536 = (t_536).wrapping_add(1u64);
}
return t_535;
}

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k013eb318__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("lo")); __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = Arc::new(String::from("hi")); __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k013eb318() -> Arc<Vec<Arc<String>>> { __nm_konst(8036387791703419917u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_k013eb318", k_strata_verification_lean_fixture_queries_ad53c6bc_k013eb318__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k0191bee8__nm_init() -> Arc<String> {
return Arc::new(String::from("parts_ranked"));
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k0191bee8() -> Arc<String> { __nm_konst(17898492962296334608u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_k0191bee8", k_strata_verification_lean_fixture_queries_ad53c6bc_k0191bee8__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k07268899__nm_init() -> Arc<String> {
return Arc::new(String::from("q_pair"));
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k07268899() -> Arc<String> { __nm_konst(1675979431011617629u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_k07268899", k_strata_verification_lean_fixture_queries_ad53c6bc_k07268899__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k0bb557b7__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_1: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_2: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
t_0 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C2) };
t_1 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(Arc::new(String::from("lo")))) };
t_2 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
t_3 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_2, Arc::new(String::from("f02")))) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_0, t_1, t_3)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_4)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k0bb557b7() -> Tstd_Option_28e54c83 { __nm_konst(6637997275575261236u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_k0bb557b7", k_strata_verification_lean_fixture_queries_ad53c6bc_k0bb557b7__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k0fbd6928__nm_init() -> Arc<String> {
return Arc::new(String::from("q_inp"));
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k0fbd6928() -> Arc<String> { __nm_konst(17770774360357046232u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_k0fbd6928", k_strata_verification_lean_fixture_queries_ad53c6bc_k0fbd6928__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k10f08744__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("lo")); __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = Arc::new(String::from("name")); __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k10f08744() -> Arc<Vec<Arc<String>>> { __nm_konst(16053345032586097791u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_k10f08744", k_strata_verification_lean_fixture_queries_ad53c6bc_k10f08744__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k13a3ea41__nm_init() -> Arc<Vec<Tstrata_types_OrderKey>> {
let mut t_0: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_OrderKey>::new());
t_1 = Tstrata_types_OrderKey { f_0: Arc::new(String::from("f03")), f_1: 0u8 };
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_3 = Tstrata_types_OrderKey { f_0: Arc::new(String::from("f02")), f_1: 1u8 };
return { let mut __t = t_2; let __v = t_3; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k13a3ea41() -> Arc<Vec<Tstrata_types_OrderKey>> { __nm_konst(6827582872066303745u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_k13a3ea41", k_strata_verification_lean_fixture_queries_ad53c6bc_k13a3ea41__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k165364e0__nm_init() -> Tstd_Option_a1c65d1b {
return Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C0) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k165364e0() -> Tstd_Option_a1c65d1b { __nm_konst(16306344360407960499u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_k165364e0", k_strata_verification_lean_fixture_queries_ad53c6bc_k165364e0__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k1abc1258__nm_init() -> Arc<String> {
return Arc::new(String::from("q_text"));
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k1abc1258() -> Arc<String> { __nm_konst(17654332505471564346u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_k1abc1258", k_strata_verification_lean_fixture_queries_ad53c6bc_k1abc1258__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k1f0551f7__nm_init() -> Arc<Vec<Tstrata_types_OrderKey>> {
let mut t_0: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_OrderKey>::new());
t_1 = Tstrata_types_OrderKey { f_0: Arc::new(String::from("f04")), f_1: 0u8 };
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k1f0551f7() -> Arc<Vec<Tstrata_types_OrderKey>> { __nm_konst(9517315043744544198u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_k1f0551f7", k_strata_verification_lean_fixture_queries_ad53c6bc_k1f0551f7__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k23e0b545__nm_init() -> Tstd_Option_b7a94a80 {
return Tstd_Option_b7a94a80 { v: Arc::new(__nm_Tstd_Option_b7a94a80::C0) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k23e0b545() -> Tstd_Option_b7a94a80 { __nm_konst(14865933604461667983u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_k23e0b545", k_strata_verification_lean_fixture_queries_ad53c6bc_k23e0b545__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k29255189__nm_init() -> Arc<String> {
return Arc::new(String::from("q_high"));
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k29255189() -> Arc<String> { __nm_konst(15732511318027024101u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_k29255189", k_strata_verification_lean_fixture_queries_ad53c6bc_k29255189__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k2954dd5b__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_2: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
t_0 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(Arc::new(String::from("name")))) };
t_1 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_1, Arc::new(String::from("f07")))) };
t_3 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C11(t_0, t_2)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_3)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k2954dd5b() -> Tstd_Option_28e54c83 { __nm_konst(10301693202334132843u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_k2954dd5b", k_strata_verification_lean_fixture_queries_ad53c6bc_k2954dd5b__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k2ca6946b__nm_init() -> Arc<String> {
return Arc::new(String::from("q_two"));
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k2ca6946b() -> Arc<String> { __nm_konst(108725365037666173u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_k2ca6946b", k_strata_verification_lean_fixture_queries_ad53c6bc_k2ca6946b__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k2d113d20__nm_init() -> Arc<String> {
return Arc::new(String::from("q_tagged"));
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k2d113d20() -> Arc<String> { __nm_konst(17852516975838078489u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_k2d113d20", k_strata_verification_lean_fixture_queries_ad53c6bc_k2d113d20__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k31a55bb2__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_2: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_5: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_6: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_7: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_8: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_9: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_10: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_11: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_12: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_13: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_Expr>::new());
t_1 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_1, Arc::new(String::from("f01")))) };
t_3 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(Arc::new(String::from("names")))) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C11(t_2, t_3)) };
t_5 = { let mut __t = t_0; let __v = t_4; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_6 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C1) };
t_7 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
t_8 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_7, Arc::new(String::from("f03")))) };
t_9 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(0u8)) };
t_10 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_9)) };
t_11 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_6, t_8, t_10)) };
t_12 = { let mut __t = t_5; let __v = t_11; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_13 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C8(t_12)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_13)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k31a55bb2() -> Tstd_Option_28e54c83 { __nm_konst(2665517001139739089u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_k31a55bb2", k_strata_verification_lean_fixture_queries_ad53c6bc_k31a55bb2__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k34bab357__nm_init() -> Arc<Vec<Tstrata_types_OrderKey>> {
let mut t_0: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_OrderKey>::new());
t_1 = Tstrata_types_OrderKey { f_0: Arc::new(String::from("f02")), f_1: 1u8 };
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k34bab357() -> Arc<Vec<Tstrata_types_OrderKey>> { __nm_konst(4615955735595118342u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_k34bab357", k_strata_verification_lean_fixture_queries_ad53c6bc_k34bab357__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k3620fa13__nm_init() -> Arc<String> {
return Arc::new(String::from("q_in_pair"));
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k3620fa13() -> Arc<String> { __nm_konst(2546583823955427976u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_k3620fa13", k_strata_verification_lean_fixture_queries_ad53c6bc_k3620fa13__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k4a3439c1__nm_init() -> Tstd_Option_1397fb54 {
return Tstd_Option_1397fb54 { v: Arc::new(__nm_Tstd_Option_1397fb54::C0) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k4a3439c1() -> Tstd_Option_1397fb54 { __nm_konst(3290477461391923333u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_k4a3439c1", k_strata_verification_lean_fixture_queries_ad53c6bc_k4a3439c1__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k4ad8aaf5__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_2: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_5: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_6: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_7: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_8: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_9: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_10: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_11: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_12: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_13: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_Expr>::new());
t_1 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_1, Arc::new(String::from("f02")))) };
t_3 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(Arc::new(String::from("ranks")))) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C11(t_2, t_3)) };
t_5 = { let mut __t = t_0; let __v = t_4; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_6 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C1) };
t_7 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
t_8 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_7, Arc::new(String::from("f03")))) };
t_9 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(0u8)) };
t_10 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_9)) };
t_11 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_6, t_8, t_10)) };
t_12 = { let mut __t = t_5; let __v = t_11; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_13 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C8(t_12)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_13)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k4ad8aaf5() -> Tstd_Option_28e54c83 { __nm_konst(746127286453433513u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_k4ad8aaf5", k_strata_verification_lean_fixture_queries_ad53c6bc_k4ad8aaf5__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k4dc50bf3__nm_init() -> Arc<String> {
return Arc::new(String::from("q_all3"));
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k4dc50bf3() -> Arc<String> { __nm_konst(10615775492250564751u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_k4dc50bf3", k_strata_verification_lean_fixture_queries_ad53c6bc_k4dc50bf3__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k512d0cc2__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_2: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_3: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_5: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
t_0 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C1) };
t_1 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_1, Arc::new(String::from("f01")))) };
t_3 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::new(String::from("elm")))) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_3)) };
t_5 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_0, t_2, t_4)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_5)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k512d0cc2() -> Tstd_Option_28e54c83 { __nm_konst(12686762582811948338u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_k512d0cc2", k_strata_verification_lean_fixture_queries_ad53c6bc_k512d0cc2__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k5180ea1c__nm_init() -> Arc<String> {
return Arc::new(String::from("q_in_pair_desc"));
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k5180ea1c() -> Arc<String> { __nm_konst(12107463040451158243u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_k5180ea1c", k_strata_verification_lean_fixture_queries_ad53c6bc_k5180ea1c__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k5447074c__nm_init() -> Arc<String> {
return Arc::new(String::from("q_in_none"));
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k5447074c() -> Arc<String> { __nm_konst(12843986370488629516u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_k5447074c", k_strata_verification_lean_fixture_queries_ad53c6bc_k5447074c__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k5e59c168__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_2: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
t_0 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C0) };
t_1 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_1, Arc::new(String::from("f09")))) };
t_3 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C5) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_0, t_2, t_3)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_4)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k5e59c168() -> Tstd_Option_28e54c83 { __nm_konst(14282143692538928571u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_k5e59c168", k_strata_verification_lean_fixture_queries_ad53c6bc_k5e59c168__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k6067a227__nm_init() -> Arc<String> {
return Arc::new(String::from("items_by_rank"));
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k6067a227() -> Arc<String> { __nm_konst(4587360261602111129u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_k6067a227", k_strata_verification_lean_fixture_queries_ad53c6bc_k6067a227__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k61c9259c__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_2: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
t_0 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C0) };
t_1 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_1, Arc::new(String::from("f10")))) };
t_3 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(Arc::new(String::from("name")))) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_0, t_2, t_3)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_4)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k61c9259c() -> Tstd_Option_28e54c83 { __nm_konst(725758133162333155u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_k61c9259c", k_strata_verification_lean_fixture_queries_ad53c6bc_k61c9259c__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k630e0d70__nm_init() -> Arc<String> {
return Arc::new(String::from("q_not"));
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k630e0d70() -> Arc<String> { __nm_konst(6022442755329897508u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_k630e0d70", k_strata_verification_lean_fixture_queries_ad53c6bc_k630e0d70__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k67e3083d__nm_init() -> Arc<String> {
return Arc::new(String::from("q_range"));
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k67e3083d() -> Arc<String> { __nm_konst(10748333383069879076u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_k67e3083d", k_strata_verification_lean_fixture_queries_ad53c6bc_k67e3083d__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k6a378240__nm_init() -> Arc<String> {
return Arc::new(String::from("q_name"));
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k6a378240() -> Arc<String> { __nm_konst(15520275838298389386u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_k6a378240", k_strata_verification_lean_fixture_queries_ad53c6bc_k6a378240__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k6e3c409a__nm_init() -> Arc<Vec<Tstrata_types_OrderKey>> {
let mut t_0: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_OrderKey>::new());
t_1 = Tstrata_types_OrderKey { f_0: Arc::new(String::from("f02")), f_1: 0u8 };
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k6e3c409a() -> Arc<Vec<Tstrata_types_OrderKey>> { __nm_konst(624242070498758854u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_k6e3c409a", k_strata_verification_lean_fixture_queries_ad53c6bc_k6e3c409a__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k75bd5980__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = Arc::new(String::from("tag")); __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k75bd5980() -> Arc<Vec<Arc<String>>> { __nm_konst(9462413273609720582u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_k75bd5980", k_strata_verification_lean_fixture_queries_ad53c6bc_k75bd5980__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k7c5b8df0__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_2: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_5: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_7: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_8: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_9: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_10: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_11: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_12: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_13: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_Expr>::new());
t_1 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C5) };
t_2 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
t_3 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_2, Arc::new(String::from("f02")))) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(Arc::new(String::from("lo")))) };
t_5 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_1, t_3, t_4)) };
t_6 = { let mut __t = t_0; let __v = t_5; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_7 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C3) };
t_8 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
t_9 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_8, Arc::new(String::from("f02")))) };
t_10 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(Arc::new(String::from("hi")))) };
t_11 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_7, t_9, t_10)) };
t_12 = { let mut __t = t_6; let __v = t_11; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_13 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C8(t_12)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_13)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k7c5b8df0() -> Tstd_Option_28e54c83 { __nm_konst(17009871528158554785u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_k7c5b8df0", k_strata_verification_lean_fixture_queries_ad53c6bc_k7c5b8df0__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k83cd4e45__nm_init() -> Arc<Vec<Tstrata_types_OrderKey>> {
let mut t_0: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_OrderKey>::new());
t_1 = Tstrata_types_OrderKey { f_0: Arc::new(String::from("f01")), f_1: 0u8 };
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k83cd4e45() -> Arc<Vec<Tstrata_types_OrderKey>> { __nm_konst(2499417843309123799u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_k83cd4e45", k_strata_verification_lean_fixture_queries_ad53c6bc_k83cd4e45__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k8560e440__nm_init() -> Arc<String> {
return Arc::new(String::from("q_in_rank_on"));
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k8560e440() -> Arc<String> { __nm_konst(18036426644160092426u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_k8560e440", k_strata_verification_lean_fixture_queries_ad53c6bc_k8560e440__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k85decfc8__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_1: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_5: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_7: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_8: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_9: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_10: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_11: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_12: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_13: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
t_0 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
t_1 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_0, Arc::new(String::from("f01")))) };
t_2 = Arc::new(Vec::<Tstrata_types_Value>::new());
t_3 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::new(String::from("elm")))) };
t_4 = { let mut __t = t_2; let __v = t_3; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_5 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::new(String::from("oak")))) };
t_6 = { let mut __t = t_4; let __v = t_5; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_7 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::new(String::from("elm")))) };
t_8 = { let mut __t = t_6; let __v = t_7; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_9 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
t_10 = { let mut __t = t_8; let __v = t_9; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_11 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C6(t_10)) };
t_12 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_11)) };
t_13 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C11(t_1, t_12)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_13)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k85decfc8() -> Tstd_Option_28e54c83 { __nm_konst(16420392397907993184u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_k85decfc8", k_strata_verification_lean_fixture_queries_ad53c6bc_k85decfc8__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k8ed931a4__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_1: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_5: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
t_0 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
t_1 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_0, Arc::new(String::from("f01")))) };
t_2 = Arc::new(Vec::<Tstrata_types_Value>::new());
t_3 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C6(t_2)) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_3)) };
t_5 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C11(t_1, t_4)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_5)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k8ed931a4() -> Tstd_Option_28e54c83 { __nm_konst(4995006401965395451u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_k8ed931a4", k_strata_verification_lean_fixture_queries_ad53c6bc_k8ed931a4__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k9017f73b__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_1: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_2: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
t_0 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
t_1 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_0, Arc::new(String::from("f10")))) };
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(Arc::new(String::from("names")))) };
t_3 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C11(t_1, t_2)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_3)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k9017f73b() -> Tstd_Option_28e54c83 { __nm_konst(17001595919502455455u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_k9017f73b", k_strata_verification_lean_fixture_queries_ad53c6bc_k9017f73b__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k911e898d__nm_init() -> Arc<String> {
return Arc::new(String::from("items_not_elm"));
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k911e898d() -> Arc<String> { __nm_konst(1400658243411124900u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_k911e898d", k_strata_verification_lean_fixture_queries_ad53c6bc_k911e898d__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k92cb0d8c__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_2: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_3: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_5: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
t_0 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C4) };
t_1 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_1, Arc::new(String::from("f02")))) };
t_3 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2((5u64 as i64))) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_3)) };
t_5 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_0, t_2, t_4)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_5)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k92cb0d8c() -> Tstd_Option_28e54c83 { __nm_konst(12916167663917949477u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_k92cb0d8c", k_strata_verification_lean_fixture_queries_ad53c6bc_k92cb0d8c__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k9771436a__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = Arc::new(String::from("ranks")); __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k9771436a() -> Arc<Vec<Arc<String>>> { __nm_konst(10012521365985028082u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_k9771436a", k_strata_verification_lean_fixture_queries_ad53c6bc_k9771436a__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k9a73d680__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_2: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_5: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_7: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_8: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_9: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_10: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_11: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_12: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_13: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_Expr>::new());
t_1 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C0) };
t_2 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
t_3 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_2, Arc::new(String::from("f02")))) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(Arc::new(String::from("lo")))) };
t_5 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_1, t_3, t_4)) };
t_6 = { let mut __t = t_0; let __v = t_5; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_7 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C5) };
t_8 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
t_9 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_8, Arc::new(String::from("f02")))) };
t_10 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(Arc::new(String::from("hi")))) };
t_11 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_7, t_9, t_10)) };
t_12 = { let mut __t = t_6; let __v = t_11; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_13 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C8(t_12)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_13)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k9a73d680() -> Tstd_Option_28e54c83 { __nm_konst(7959805608703495907u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_k9a73d680", k_strata_verification_lean_fixture_queries_ad53c6bc_k9a73d680__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_k9c64a197__nm_init() -> Arc<String> {
return Arc::new(String::from("q_elm"));
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_k9c64a197() -> Arc<String> { __nm_konst(13671960307646185776u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_k9c64a197", k_strata_verification_lean_fixture_queries_ad53c6bc_k9c64a197__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_ka1a3d521__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("ranks")); __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = Arc::new(String::from("name")); __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_ka1a3d521() -> Arc<Vec<Arc<String>>> { __nm_konst(2767339733494224613u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_ka1a3d521", k_strata_verification_lean_fixture_queries_ad53c6bc_ka1a3d521__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_ka2c51432__nm_init() -> Arc<Vec<Tstrata_types_SchemaChange>> {
return Arc::new(Vec::<Tstrata_types_SchemaChange>::new());
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_ka2c51432() -> Arc<Vec<Tstrata_types_SchemaChange>> { __nm_konst(6933523621729736325u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_ka2c51432", k_strata_verification_lean_fixture_queries_ad53c6bc_ka2c51432__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_ka2c8094c__nm_init() -> Arc<String> {
return Arc::new(String::from("q_all"));
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_ka2c8094c() -> Arc<String> { __nm_konst(17560480379817695141u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_ka2c8094c", k_strata_verification_lean_fixture_queries_ad53c6bc_ka2c8094c__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_ka2d6d3a9__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_1: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_2: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
t_0 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
t_1 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_0, Arc::new(String::from("f02")))) };
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(Arc::new(String::from("ranks")))) };
t_3 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C11(t_1, t_2)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_3)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_ka2d6d3a9() -> Tstd_Option_28e54c83 { __nm_konst(1456613415290989022u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_ka2d6d3a9", k_strata_verification_lean_fixture_queries_ad53c6bc_ka2d6d3a9__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_ka35b780f__nm_init() -> Arc<Vec<Tstrata_types_OrderKey>> {
let mut t_0: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_OrderKey>::new());
t_1 = Tstrata_types_OrderKey { f_0: Arc::new(String::from("f02")), f_1: 0u8 };
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_3 = Tstrata_types_OrderKey { f_0: Arc::new(String::from("f03")), f_1: 0u8 };
return { let mut __t = t_2; let __v = t_3; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_ka35b780f() -> Arc<Vec<Tstrata_types_OrderKey>> { __nm_konst(12725780422177976911u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_ka35b780f", k_strata_verification_lean_fixture_queries_ad53c6bc_ka35b780f__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_ka3ae68f5__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_2: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
t_0 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C4) };
t_1 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_1, Arc::new(String::from("f01")))) };
t_3 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(Arc::new(String::from("name")))) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_0, t_2, t_3)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_4)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_ka3ae68f5() -> Tstd_Option_28e54c83 { __nm_konst(2972055108169586137u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_ka3ae68f5", k_strata_verification_lean_fixture_queries_ad53c6bc_ka3ae68f5__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_ka8309f87__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_2: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_3: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_5: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
t_0 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C0) };
t_1 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_1, Arc::new(String::from("f01")))) };
t_3 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::new(String::from("open")))) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_3)) };
t_5 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_0, t_2, t_4)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_5)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_ka8309f87() -> Tstd_Option_28e54c83 { __nm_konst(8522660706365399481u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_ka8309f87", k_strata_verification_lean_fixture_queries_ad53c6bc_ka8309f87__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_kab09f597__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_2: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_3: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_5: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
t_0 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C1) };
t_1 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_1, Arc::new(String::from("f01")))) };
t_3 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::new(String::from("x")))) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_3)) };
t_5 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_0, t_2, t_4)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_5)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_kab09f597() -> Tstd_Option_28e54c83 { __nm_konst(17189628953129260708u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_kab09f597", k_strata_verification_lean_fixture_queries_ad53c6bc_kab09f597__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_kad5b3da1__nm_init() -> Arc<String> {
return Arc::new(String::from("q_flag"));
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_kad5b3da1() -> Arc<String> { __nm_konst(8999146272759886981u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_kad5b3da1", k_strata_verification_lean_fixture_queries_ad53c6bc_kad5b3da1__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_kaeb68e26__nm_init() -> Tstd_Option_e029f5cd {
return Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C1(3u32)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_kaeb68e26() -> Tstd_Option_e029f5cd { __nm_konst(15901588533480261902u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_kaeb68e26", k_strata_verification_lean_fixture_queries_ad53c6bc_kaeb68e26__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_kb5f97bc8__nm_init() -> Arc<String> {
return Arc::new(String::from("q_mine"));
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_kb5f97bc8() -> Arc<String> { __nm_konst(1842750330422068475u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_kb5f97bc8", k_strata_verification_lean_fixture_queries_ad53c6bc_kb5f97bc8__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_kbb51a74e__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_kbb51a74e() -> Arc<Vec<Arc<String>>> { __nm_konst(12205719181089492714u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_kbb51a74e", k_strata_verification_lean_fixture_queries_ad53c6bc_kbb51a74e__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_kbb535b31__nm_init() -> Arc<String> {
return Arc::new(String::from("q_in"));
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_kbb535b31() -> Arc<String> { __nm_konst(7558446960391330332u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_kbb535b31", k_strata_verification_lean_fixture_queries_ad53c6bc_kbb535b31__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_kcd42ed32__nm_init() -> Tstd_Option_e029f5cd {
return Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C1(4u32)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_kcd42ed32() -> Tstd_Option_e029f5cd { __nm_konst(6115689266539749498u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_kcd42ed32", k_strata_verification_lean_fixture_queries_ad53c6bc_kcd42ed32__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_kcdcfbe84__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_2: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_5: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_6: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_7: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_8: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_9: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_10: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_11: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_12: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_Expr>::new());
t_1 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_1, Arc::new(String::from("f02")))) };
t_3 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(Arc::new(String::from("ranks")))) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C11(t_2, t_3)) };
t_5 = { let mut __t = t_0; let __v = t_4; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_6 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C0) };
t_7 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
t_8 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_7, Arc::new(String::from("f01")))) };
t_9 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(Arc::new(String::from("name")))) };
t_10 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_6, t_8, t_9)) };
t_11 = { let mut __t = t_5; let __v = t_10; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_12 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C8(t_11)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_12)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_kcdcfbe84() -> Tstd_Option_28e54c83 { __nm_konst(5838001979219304213u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_kcdcfbe84", k_strata_verification_lean_fixture_queries_ad53c6bc_kcdcfbe84__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_kd0cbbcd4__nm_init() -> Tstd_Option_28e54c83 {
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_kd0cbbcd4() -> Tstd_Option_28e54c83 { __nm_konst(11541468980094561175u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_kd0cbbcd4", k_strata_verification_lean_fixture_queries_ad53c6bc_kd0cbbcd4__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_kd36eff8c__nm_init() -> Arc<String> {
return Arc::new(String::from("tickets_open"));
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_kd36eff8c() -> Arc<String> { __nm_konst(13053898209448673335u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_kd36eff8c", k_strata_verification_lean_fixture_queries_ad53c6bc_kd36eff8c__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_kd53124f4__nm_init() -> Arc<String> {
return Arc::new(String::from("q_in_hidden"));
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_kd53124f4() -> Arc<String> { __nm_konst(4187750118602764192u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_kd53124f4", k_strata_verification_lean_fixture_queries_ad53c6bc_kd53124f4__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_kda7fd782__nm_init() -> Arc<String> {
return Arc::new(String::from("q_in_eq"));
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_kda7fd782() -> Arc<String> { __nm_konst(17117681848796752968u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_kda7fd782", k_strata_verification_lean_fixture_queries_ad53c6bc_kda7fd782__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_kdaee912c__nm_init() -> Tstd_Option_e029f5cd {
return Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C1(2u32)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_kdaee912c() -> Tstd_Option_e029f5cd { __nm_konst(17193856953787011657u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_kdaee912c", k_strata_verification_lean_fixture_queries_ad53c6bc_kdaee912c__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_kdbaca51c__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_2: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_3: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_5: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
t_0 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C0) };
t_1 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_1, Arc::new(String::from("f01")))) };
t_3 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::new(String::from("elm")))) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_3)) };
t_5 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_0, t_2, t_4)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_5)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_kdbaca51c() -> Tstd_Option_28e54c83 { __nm_konst(3313023489515706184u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_kdbaca51c", k_strata_verification_lean_fixture_queries_ad53c6bc_kdbaca51c__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_ke3589db6__nm_init() -> Tstd_Option_e029f5cd {
return Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_ke3589db6() -> Tstd_Option_e029f5cd { __nm_konst(6953219755287333483u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_ke3589db6", k_strata_verification_lean_fixture_queries_ad53c6bc_ke3589db6__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_ke3b2b8f0__nm_init() -> Arc<String> {
return Arc::new(String::from("q_in_rank"));
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_ke3b2b8f0() -> Arc<String> { __nm_konst(7784521654661862820u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_ke3b2b8f0", k_strata_verification_lean_fixture_queries_ad53c6bc_ke3b2b8f0__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_ke5019d33__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_2: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
t_0 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C0) };
t_1 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_1, Arc::new(String::from("f01")))) };
t_3 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(Arc::new(String::from("name")))) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_0, t_2, t_3)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_4)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_ke5019d33() -> Tstd_Option_28e54c83 { __nm_konst(13592726396735395278u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_ke5019d33", k_strata_verification_lean_fixture_queries_ad53c6bc_ke5019d33__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_kedd5525a__nm_init() -> Arc<Vec<Tstrata_types_OrderKey>> {
return Arc::new(Vec::<Tstrata_types_OrderKey>::new());
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_kedd5525a() -> Arc<Vec<Tstrata_types_OrderKey>> { __nm_konst(86266345928188688u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_kedd5525a", k_strata_verification_lean_fixture_queries_ad53c6bc_kedd5525a__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_kef7ac27a__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = Arc::new(String::from("lo")); __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_kef7ac27a() -> Arc<Vec<Arc<String>>> { __nm_konst(12181229934661744383u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_kef7ac27a", k_strata_verification_lean_fixture_queries_ad53c6bc_kef7ac27a__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_kf10e9ff8__nm_init() -> Arc<String> {
return Arc::new(String::from("q_flip"));
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_kf10e9ff8() -> Arc<String> { __nm_konst(2416351153987837225u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_kf10e9ff8", k_strata_verification_lean_fixture_queries_ad53c6bc_kf10e9ff8__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_kf2909660__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_3: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_5: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_6: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_7: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_8: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_9: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_10: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_11: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_12: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_13: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_14: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_15: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_16: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_17: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_18: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_19: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_20: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_21: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_22: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_23: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_Expr>::new());
t_1 = Arc::new(Vec::<Tstrata_types_Expr>::new());
t_2 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C0) };
t_3 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_3, Arc::new(String::from("f03")))) };
t_5 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(1u8)) };
t_6 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_5)) };
t_7 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_2, t_4, t_6)) };
t_8 = { let mut __t = t_1; let __v = t_7; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_9 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C5) };
t_10 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
t_11 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_10, Arc::new(String::from("f02")))) };
t_12 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(Arc::new(String::from("lo")))) };
t_13 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_9, t_11, t_12)) };
t_14 = { let mut __t = t_8; let __v = t_13; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_15 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C8(t_14)) };
t_16 = { let mut __t = t_0; let __v = t_15; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_17 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C0) };
t_18 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
t_19 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_18, Arc::new(String::from("f01")))) };
t_20 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(Arc::new(String::from("name")))) };
t_21 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_17, t_19, t_20)) };
t_22 = { let mut __t = t_16; let __v = t_21; __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
t_23 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C8(t_22)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_23)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_kf2909660() -> Tstd_Option_28e54c83 { __nm_konst(2854849473449300320u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_kf2909660", k_strata_verification_lean_fixture_queries_ad53c6bc_kf2909660__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_kf47bb42d__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_1: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_2: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
t_0 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
t_1 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_0, Arc::new(String::from("f01")))) };
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(Arc::new(String::from("names")))) };
t_3 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C11(t_1, t_2)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_3)) };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_kf47bb42d() -> Tstd_Option_28e54c83 { __nm_konst(17056036280503136127u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_kf47bb42d", k_strata_verification_lean_fixture_queries_ad53c6bc_kf47bb42d__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_kfa0d3490__nm_init() -> Arc<String> {
return Arc::new(String::from("q_hidden"));
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_kfa0d3490() -> Arc<String> { __nm_konst(712896364431591807u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_kfa0d3490", k_strata_verification_lean_fixture_queries_ad53c6bc_kfa0d3490__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_kfb0ee748__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = Arc::new(String::from("name")); __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_kfb0ee748() -> Arc<Vec<Arc<String>>> { __nm_konst(14489419275489999798u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_kfb0ee748", k_strata_verification_lean_fixture_queries_ad53c6bc_kfb0ee748__nm_init) }

fn k_strata_verification_lean_fixture_queries_ad53c6bc_kfe3d1772__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = Arc::new(String::from("names")); __nm_push("strata.verification.lean.fixture_queries", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_kfe3d1772() -> Arc<Vec<Arc<String>>> { __nm_konst(6306925176795066085u64, "k_strata_verification_lean_fixture_queries_ad53c6bc_kfe3d1772", k_strata_verification_lean_fixture_queries_ad53c6bc_kfe3d1772__nm_init) }

pub fn k_strata_verification_lean_fixture_queries_ad53c6bc_l_533(mut a0: Tstrata_types_SchemaChange) -> Tstrata_types_SchemaChange {
return k_strata_verification_lean_with_aggregates_65473b46(a0);
}

pub fn k_strata_verification_lean_fixture_setting_867683ad(mut a0: u8) -> Arc<Vec<Tstrata_types_SchemaChange>> {
let mut t_0: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Tstrata_types_Result_05a957b3 = Tstrata_types_Result_05a957b3::__nm_zero();
let mut v_3: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_4: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_5: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut r_6: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Tstrata_types_Result_df43888f = Tstrata_types_Result_df43888f::__nm_zero();
let mut v_10: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut v_11: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_12: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut r_13: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_14: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_15: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>);
let mut t_16: Arc<Vec<Tstrata_types_SettingLevel>> = Arc::new(Vec::new());
let mut t_17: Tstd_Set_be3942e6 = Tstd_Set_be3942e6::__nm_zero();
let mut t_18: Tstd_Option_0a901e80 = Tstd_Option_0a901e80::__nm_zero();
let mut t_19: Tstd_Option_3c059af0 = Tstd_Option_3c059af0::__nm_zero();
let mut t_20: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_21: Tstd_Option_94b86190 = Tstd_Option_94b86190::__nm_zero();
let mut t_22: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_23: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_24: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Tstrata_types_Result_05a957b3 = Tstrata_types_Result_05a957b3::__nm_zero();
let mut v_27: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_28: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_29: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut r_30: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Tstrata_types_Result_df43888f = Tstrata_types_Result_df43888f::__nm_zero();
let mut v_34: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut v_35: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_36: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut r_37: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_38: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_39: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>);
let mut t_40: Arc<Vec<Tstrata_types_SettingLevel>> = Arc::new(Vec::new());
let mut t_41: Tstd_Set_be3942e6 = Tstd_Set_be3942e6::__nm_zero();
let mut t_42: Tstd_Option_0a901e80 = Tstd_Option_0a901e80::__nm_zero();
let mut t_43: Tstd_Option_3c059af0 = Tstd_Option_3c059af0::__nm_zero();
let mut t_44: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_45: Tstd_Option_94b86190 = Tstd_Option_94b86190::__nm_zero();
let mut t_46: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_47: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_48: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Tstrata_types_Result_05a957b3 = Tstrata_types_Result_05a957b3::__nm_zero();
let mut v_51: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_52: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_53: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut r_54: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Tstrata_types_Result_df43888f = Tstrata_types_Result_df43888f::__nm_zero();
let mut v_58: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut v_59: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_60: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut r_61: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_62: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_63: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>);
let mut t_64: Arc<Vec<Tstrata_types_SettingLevel>> = Arc::new(Vec::new());
let mut t_65: Tstd_Set_be3942e6 = Tstd_Set_be3942e6::__nm_zero();
let mut t_66: Tstd_Option_0a901e80 = Tstd_Option_0a901e80::__nm_zero();
let mut t_67: Tstd_Option_3c059af0 = Tstd_Option_3c059af0::__nm_zero();
let mut t_68: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_69: Tstd_Option_94b86190 = Tstd_Option_94b86190::__nm_zero();
let mut t_70: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_71: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_72: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: Tstrata_types_Result_05a957b3 = Tstrata_types_Result_05a957b3::__nm_zero();
let mut v_75: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_76: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_77: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut r_78: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut t_81: Tstrata_types_Result_df43888f = Tstrata_types_Result_df43888f::__nm_zero();
let mut v_82: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut v_83: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_84: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut r_85: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_86: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_87: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>);
let mut t_88: Arc<Vec<Tstrata_types_SettingLevel>> = Arc::new(Vec::new());
let mut t_89: Tstd_Set_be3942e6 = Tstd_Set_be3942e6::__nm_zero();
let mut t_90: Tstd_Option_0a901e80 = Tstd_Option_0a901e80::__nm_zero();
let mut t_91: Tstd_Option_3c059af0 = Tstd_Option_3c059af0::__nm_zero();
let mut t_92: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_93: Tstd_Option_94b86190 = Tstd_Option_94b86190::__nm_zero();
let mut t_94: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_95: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_96: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: Tstrata_types_Result_05a957b3 = Tstrata_types_Result_05a957b3::__nm_zero();
let mut v_99: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_100: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_101: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut r_102: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Tstrata_types_Result_df43888f = Tstrata_types_Result_df43888f::__nm_zero();
let mut v_106: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut v_107: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_108: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut r_109: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_110: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_111: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>);
let mut t_112: Arc<Vec<Tstrata_types_SettingLevel>> = Arc::new(Vec::new());
let mut t_113: Tstd_Set_be3942e6 = Tstd_Set_be3942e6::__nm_zero();
let mut t_114: Tstd_Option_0a901e80 = Tstd_Option_0a901e80::__nm_zero();
let mut t_115: Tstd_Option_3c059af0 = Tstd_Option_3c059af0::__nm_zero();
let mut t_116: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_117: Tstd_Option_94b86190 = Tstd_Option_94b86190::__nm_zero();
let mut t_118: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_119: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
t_0 = k_strata_verification_lean_fixture_setting_867683ad_k2fc8e8cc();
t_1 = k_strata_verification_lean_fixture_setting_867683ad_kd09437ce();
t_2 = k_strata_kernel_model_SettingId_new_27e44e8a(t_1);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_05a957b3::C0(__f0) => {
v_3 = __f0;
r_6 = v_3;
}
__nm_Tstrata_types_Result_05a957b3::C1(__f0) => {
v_4 = __f0;
__nm_fail("strata.verification.lean.fixture_settings", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_6 = r_5;
}
_ => {
__nm_trap();
}
}
}
t_7 = k_strata_verification_lean_fixture_setting_867683ad_kd09437ce();
t_8 = k_strata_verification_lean_fixture_setting_867683ad_kb2922fe2();
t_9 = k_strata_kernel_model_SettingType_new_38fbcfb4(t_8);
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_df43888f::C0(__f0) => {
v_10 = __f0;
r_13 = v_10;
}
__nm_Tstrata_types_Result_df43888f::C1(__f0) => {
v_11 = __f0;
__nm_fail("strata.verification.lean.fixture_settings", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_13 = r_12;
}
_ => {
__nm_trap();
}
}
}
t_14 = k_strata_verification_lean_fixture_setting_867683ad_k4e12ec86();
t_15 = { (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { k_strata_types_SettingLevel_cmp_2e4e54d7(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>) };
t_16 = k_strata_verification_lean_fixture_setting_867683ad_k15bb561f();
t_17 = k_std_set_of_array_98c26e36_u(t_15, t_16);
t_18 = k_strata_verification_lean_fixture_setting_867683ad_ka8f472cc();
t_19 = k_strata_verification_lean_fixture_setting_867683ad_k6930add7();
t_20 = k_strata_verification_lean_fixture_setting_867683ad_k54d094b2();
t_21 = k_strata_verification_lean_fixture_setting_867683ad_k5849f939();
t_22 = Tstrata_types_SettingDef { f_0: r_6, f_1: t_7, f_2: r_13, f_3: t_14, f_4: t_17, f_5: t_18, f_6: t_19, f_7: t_20, f_8: t_21 };
t_23 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C24(t_22)) };
t_24 = { let mut __t = t_0; let __v = t_23; __nm_push("strata.verification.lean.fixture_settings", &mut __t, __v); __t };
t_25 = k_strata_verification_lean_fixture_setting_867683ad_kaef5a432();
t_26 = k_strata_kernel_model_SettingId_new_27e44e8a(t_25);
{ let __nm_s = t_26;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_05a957b3::C0(__f0) => {
v_27 = __f0;
r_30 = v_27;
}
__nm_Tstrata_types_Result_05a957b3::C1(__f0) => {
v_28 = __f0;
__nm_fail("strata.verification.lean.fixture_settings", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_30 = r_29;
}
_ => {
__nm_trap();
}
}
}
t_31 = k_strata_verification_lean_fixture_setting_867683ad_kaef5a432();
t_32 = k_strata_verification_lean_fixture_setting_867683ad_k7c232f98();
t_33 = k_strata_kernel_model_SettingType_new_38fbcfb4(t_32);
{ let __nm_s = t_33;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_df43888f::C0(__f0) => {
v_34 = __f0;
r_37 = v_34;
}
__nm_Tstrata_types_Result_df43888f::C1(__f0) => {
v_35 = __f0;
__nm_fail("strata.verification.lean.fixture_settings", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_37 = r_36;
}
_ => {
__nm_trap();
}
}
}
t_38 = k_strata_verification_lean_fixture_setting_867683ad_kfb5fe420();
t_39 = { (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { k_strata_types_SettingLevel_cmp_2e4e54d7(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>) };
t_40 = k_strata_verification_lean_fixture_setting_867683ad_k0200b540();
t_41 = k_std_set_of_array_98c26e36_u(t_39, t_40);
t_42 = k_strata_verification_lean_fixture_setting_867683ad_ka8f472cc();
t_43 = k_strata_verification_lean_fixture_setting_867683ad_k6930add7();
t_44 = k_strata_verification_lean_fixture_setting_867683ad_k54d094b2();
t_45 = k_strata_verification_lean_fixture_setting_867683ad_k07c131c2();
t_46 = Tstrata_types_SettingDef { f_0: r_30, f_1: t_31, f_2: r_37, f_3: t_38, f_4: t_41, f_5: t_42, f_6: t_43, f_7: t_44, f_8: t_45 };
t_47 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C24(t_46)) };
t_48 = { let mut __t = t_24; let __v = t_47; __nm_push("strata.verification.lean.fixture_settings", &mut __t, __v); __t };
t_49 = k_strata_verification_lean_fixture_setting_867683ad_k7623ef3c();
t_50 = k_strata_kernel_model_SettingId_new_27e44e8a(t_49);
{ let __nm_s = t_50;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_05a957b3::C0(__f0) => {
v_51 = __f0;
r_54 = v_51;
}
__nm_Tstrata_types_Result_05a957b3::C1(__f0) => {
v_52 = __f0;
__nm_fail("strata.verification.lean.fixture_settings", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_54 = r_53;
}
_ => {
__nm_trap();
}
}
}
t_55 = k_strata_verification_lean_fixture_setting_867683ad_k7623ef3c();
t_56 = k_strata_verification_lean_fixture_setting_867683ad_k6feafcb4();
t_57 = k_strata_kernel_model_SettingType_new_38fbcfb4(t_56);
{ let __nm_s = t_57;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_df43888f::C0(__f0) => {
v_58 = __f0;
r_61 = v_58;
}
__nm_Tstrata_types_Result_df43888f::C1(__f0) => {
v_59 = __f0;
__nm_fail("strata.verification.lean.fixture_settings", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_61 = r_60;
}
_ => {
__nm_trap();
}
}
}
t_62 = k_strata_verification_lean_fixture_setting_867683ad_kd77c2332();
t_63 = { (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { k_strata_types_SettingLevel_cmp_2e4e54d7(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>) };
t_64 = k_strata_verification_lean_fixture_setting_867683ad_kc1d8aca6();
t_65 = k_std_set_of_array_98c26e36_u(t_63, t_64);
t_66 = k_strata_verification_lean_fixture_setting_867683ad_ka8f472cc();
t_67 = k_strata_verification_lean_fixture_setting_867683ad_k6930add7();
t_68 = k_strata_verification_lean_fixture_setting_867683ad_k54d094b2();
t_69 = k_strata_verification_lean_fixture_setting_867683ad_k5849f939();
t_70 = Tstrata_types_SettingDef { f_0: r_54, f_1: t_55, f_2: r_61, f_3: t_62, f_4: t_65, f_5: t_66, f_6: t_67, f_7: t_68, f_8: t_69 };
t_71 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C24(t_70)) };
t_72 = { let mut __t = t_48; let __v = t_71; __nm_push("strata.verification.lean.fixture_settings", &mut __t, __v); __t };
t_73 = k_strata_verification_lean_fixture_setting_867683ad_k62815f2c();
t_74 = k_strata_kernel_model_SettingId_new_27e44e8a(t_73);
{ let __nm_s = t_74;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_05a957b3::C0(__f0) => {
v_75 = __f0;
r_78 = v_75;
}
__nm_Tstrata_types_Result_05a957b3::C1(__f0) => {
v_76 = __f0;
__nm_fail("strata.verification.lean.fixture_settings", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_78 = r_77;
}
_ => {
__nm_trap();
}
}
}
t_79 = k_strata_verification_lean_fixture_setting_867683ad_k62815f2c();
t_80 = k_strata_verification_lean_fixture_setting_867683ad_k6feafcb4();
t_81 = k_strata_kernel_model_SettingType_new_38fbcfb4(t_80);
{ let __nm_s = t_81;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_df43888f::C0(__f0) => {
v_82 = __f0;
r_85 = v_82;
}
__nm_Tstrata_types_Result_df43888f::C1(__f0) => {
v_83 = __f0;
__nm_fail("strata.verification.lean.fixture_settings", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_85 = r_84;
}
_ => {
__nm_trap();
}
}
}
t_86 = k_strata_verification_lean_fixture_setting_867683ad_kb9353cb7();
t_87 = { (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { k_strata_types_SettingLevel_cmp_2e4e54d7(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>) };
t_88 = k_strata_verification_lean_fixture_setting_867683ad_k15bb561f();
t_89 = k_std_set_of_array_98c26e36_u(t_87, t_88);
t_90 = k_strata_verification_lean_fixture_setting_867683ad_kd128a0ae();
t_91 = k_strata_verification_lean_fixture_setting_867683ad_k6930add7();
t_92 = k_strata_verification_lean_fixture_setting_867683ad_k54d094b2();
t_93 = k_strata_verification_lean_fixture_setting_867683ad_k5849f939();
t_94 = Tstrata_types_SettingDef { f_0: r_78, f_1: t_79, f_2: r_85, f_3: t_86, f_4: t_89, f_5: t_90, f_6: t_91, f_7: t_92, f_8: t_93 };
t_95 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C24(t_94)) };
t_96 = { let mut __t = t_72; let __v = t_95; __nm_push("strata.verification.lean.fixture_settings", &mut __t, __v); __t };
t_97 = k_strata_verification_lean_fixture_setting_867683ad_kf636f0cb();
t_98 = k_strata_kernel_model_SettingId_new_27e44e8a(t_97);
{ let __nm_s = t_98;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_05a957b3::C0(__f0) => {
v_99 = __f0;
r_102 = v_99;
}
__nm_Tstrata_types_Result_05a957b3::C1(__f0) => {
v_100 = __f0;
__nm_fail("strata.verification.lean.fixture_settings", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_102 = r_101;
}
_ => {
__nm_trap();
}
}
}
t_103 = k_strata_verification_lean_fixture_setting_867683ad_kf636f0cb();
t_104 = k_strata_verification_lean_fixture_setting_867683ad_k6feafcb4();
t_105 = k_strata_kernel_model_SettingType_new_38fbcfb4(t_104);
{ let __nm_s = t_105;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_df43888f::C0(__f0) => {
v_106 = __f0;
r_109 = v_106;
}
__nm_Tstrata_types_Result_df43888f::C1(__f0) => {
v_107 = __f0;
__nm_fail("strata.verification.lean.fixture_settings", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_109 = r_108;
}
_ => {
__nm_trap();
}
}
}
t_110 = k_strata_verification_lean_fixture_setting_867683ad_kd77c2332();
t_111 = { (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { k_strata_types_SettingLevel_cmp_2e4e54d7(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>) };
t_112 = k_strata_verification_lean_fixture_setting_867683ad_k6c167194();
t_113 = k_std_set_of_array_98c26e36_u(t_111, t_112);
t_114 = k_strata_verification_lean_fixture_setting_867683ad_ka8f472cc();
t_115 = k_strata_verification_lean_fixture_setting_867683ad_k6930add7();
t_116 = k_strata_verification_lean_fixture_setting_867683ad_k54d094b2();
t_117 = k_strata_verification_lean_fixture_setting_867683ad_k22b7df9a();
t_118 = Tstrata_types_SettingDef { f_0: r_102, f_1: t_103, f_2: r_109, f_3: t_110, f_4: t_113, f_5: t_114, f_6: t_115, f_7: t_116, f_8: t_117 };
t_119 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C24(t_118)) };
return { let mut __t = t_96; let __v = t_119; __nm_push("strata.verification.lean.fixture_settings", &mut __t, __v); __t };
}

fn k_strata_verification_lean_fixture_setting_867683ad_k0200b540__nm_init() -> Arc<Vec<Tstrata_types_SettingLevel>> {
let mut t_0: Arc<Vec<Tstrata_types_SettingLevel>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_SettingLevel>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_SettingLevel>> = Arc::new(Vec::new());
let mut t_5: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_SettingLevel>::new());
t_1 = Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C1) };
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.verification.lean.fixture_settings", &mut __t, __v); __t };
t_3 = Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C2) };
t_4 = { let mut __t = t_2; let __v = t_3; __nm_push("strata.verification.lean.fixture_settings", &mut __t, __v); __t };
t_5 = Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C3) };
return { let mut __t = t_4; let __v = t_5; __nm_push("strata.verification.lean.fixture_settings", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_setting_867683ad_k0200b540() -> Arc<Vec<Tstrata_types_SettingLevel>> { __nm_konst(13860260955914568719u64, "k_strata_verification_lean_fixture_setting_867683ad_k0200b540", k_strata_verification_lean_fixture_setting_867683ad_k0200b540__nm_init) }

fn k_strata_verification_lean_fixture_setting_867683ad_k07c131c2__nm_init() -> Tstd_Option_94b86190 {
let mut t_0: Tstrata_types_SettingAllowed = Tstrata_types_SettingAllowed::__nm_zero();
t_0 = Tstrata_types_SettingAllowed { v: Arc::new(__nm_Tstrata_types_SettingAllowed::C1((0u64 as i64), (9u64 as i64))) };
return Tstd_Option_94b86190 { v: Arc::new(__nm_Tstd_Option_94b86190::C1(t_0)) };
}

pub fn k_strata_verification_lean_fixture_setting_867683ad_k07c131c2() -> Tstd_Option_94b86190 { __nm_konst(3917271614713670001u64, "k_strata_verification_lean_fixture_setting_867683ad_k07c131c2", k_strata_verification_lean_fixture_setting_867683ad_k07c131c2__nm_init) }

fn k_strata_verification_lean_fixture_setting_867683ad_k15bb561f__nm_init() -> Arc<Vec<Tstrata_types_SettingLevel>> {
let mut t_0: Arc<Vec<Tstrata_types_SettingLevel>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_SettingLevel>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_SettingLevel>::new());
t_1 = Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C1) };
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.verification.lean.fixture_settings", &mut __t, __v); __t };
t_3 = Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C3) };
return { let mut __t = t_2; let __v = t_3; __nm_push("strata.verification.lean.fixture_settings", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_setting_867683ad_k15bb561f() -> Arc<Vec<Tstrata_types_SettingLevel>> { __nm_konst(12542668507020545006u64, "k_strata_verification_lean_fixture_setting_867683ad_k15bb561f", k_strata_verification_lean_fixture_setting_867683ad_k15bb561f__nm_init) }

fn k_strata_verification_lean_fixture_setting_867683ad_k22b7df9a__nm_init() -> Tstd_Option_94b86190 {
let mut t_0: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_5: Tstrata_types_SettingAllowed = Tstrata_types_SettingAllowed::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_Value>::new());
t_1 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::new(String::from("plain")))) };
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.verification.lean.fixture_settings", &mut __t, __v); __t };
t_3 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::new(String::from("bold")))) };
t_4 = { let mut __t = t_2; let __v = t_3; __nm_push("strata.verification.lean.fixture_settings", &mut __t, __v); __t };
t_5 = Tstrata_types_SettingAllowed { v: Arc::new(__nm_Tstrata_types_SettingAllowed::C0(t_4)) };
return Tstd_Option_94b86190 { v: Arc::new(__nm_Tstd_Option_94b86190::C1(t_5)) };
}

pub fn k_strata_verification_lean_fixture_setting_867683ad_k22b7df9a() -> Tstd_Option_94b86190 { __nm_konst(6925106567574641579u64, "k_strata_verification_lean_fixture_setting_867683ad_k22b7df9a", k_strata_verification_lean_fixture_setting_867683ad_k22b7df9a__nm_init) }

fn k_strata_verification_lean_fixture_setting_867683ad_k2fc8e8cc__nm_init() -> Arc<Vec<Tstrata_types_SchemaChange>> {
return Arc::new(Vec::<Tstrata_types_SchemaChange>::new());
}

pub fn k_strata_verification_lean_fixture_setting_867683ad_k2fc8e8cc() -> Arc<Vec<Tstrata_types_SchemaChange>> { __nm_konst(13705437282397283210u64, "k_strata_verification_lean_fixture_setting_867683ad_k2fc8e8cc", k_strata_verification_lean_fixture_setting_867683ad_k2fc8e8cc__nm_init) }

fn k_strata_verification_lean_fixture_setting_867683ad_k4e12ec86__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(0u8)) };
}

pub fn k_strata_verification_lean_fixture_setting_867683ad_k4e12ec86() -> Tstrata_types_Value { __nm_konst(5559268973590395644u64, "k_strata_verification_lean_fixture_setting_867683ad_k4e12ec86", k_strata_verification_lean_fixture_setting_867683ad_k4e12ec86__nm_init) }

fn k_strata_verification_lean_fixture_setting_867683ad_k54d094b2__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_verification_lean_fixture_setting_867683ad_k54d094b2() -> Tstd_Option_ac72a09a { __nm_konst(9160375391878593440u64, "k_strata_verification_lean_fixture_setting_867683ad_k54d094b2", k_strata_verification_lean_fixture_setting_867683ad_k54d094b2__nm_init) }

fn k_strata_verification_lean_fixture_setting_867683ad_k5849f939__nm_init() -> Tstd_Option_94b86190 {
return Tstd_Option_94b86190 { v: Arc::new(__nm_Tstd_Option_94b86190::C0) };
}

pub fn k_strata_verification_lean_fixture_setting_867683ad_k5849f939() -> Tstd_Option_94b86190 { __nm_konst(2897199435770552212u64, "k_strata_verification_lean_fixture_setting_867683ad_k5849f939", k_strata_verification_lean_fixture_setting_867683ad_k5849f939__nm_init) }

fn k_strata_verification_lean_fixture_setting_867683ad_k62815f2c__nm_init() -> Arc<String> {
return Arc::new(String::from("banner"));
}

pub fn k_strata_verification_lean_fixture_setting_867683ad_k62815f2c() -> Arc<String> { __nm_konst(13300574293533750854u64, "k_strata_verification_lean_fixture_setting_867683ad_k62815f2c", k_strata_verification_lean_fixture_setting_867683ad_k62815f2c__nm_init) }

fn k_strata_verification_lean_fixture_setting_867683ad_k6930add7__nm_init() -> Tstd_Option_3c059af0 {
return Tstd_Option_3c059af0 { v: Arc::new(__nm_Tstd_Option_3c059af0::C0) };
}

pub fn k_strata_verification_lean_fixture_setting_867683ad_k6930add7() -> Tstd_Option_3c059af0 { __nm_konst(9722025225377682357u64, "k_strata_verification_lean_fixture_setting_867683ad_k6930add7", k_strata_verification_lean_fixture_setting_867683ad_k6930add7__nm_init) }

fn k_strata_verification_lean_fixture_setting_867683ad_k6c167194__nm_init() -> Arc<Vec<Tstrata_types_SettingLevel>> {
let mut t_0: Arc<Vec<Tstrata_types_SettingLevel>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_SettingLevel>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_SettingLevel>::new());
t_1 = Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C1) };
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.verification.lean.fixture_settings", &mut __t, __v); __t };
t_3 = Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C2) };
return { let mut __t = t_2; let __v = t_3; __nm_push("strata.verification.lean.fixture_settings", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_setting_867683ad_k6c167194() -> Arc<Vec<Tstrata_types_SettingLevel>> { __nm_konst(9775794520986686428u64, "k_strata_verification_lean_fixture_setting_867683ad_k6c167194", k_strata_verification_lean_fixture_setting_867683ad_k6c167194__nm_init) }

fn k_strata_verification_lean_fixture_setting_867683ad_k6feafcb4__nm_init() -> Arc<String> {
return Arc::new(String::from("string"));
}

pub fn k_strata_verification_lean_fixture_setting_867683ad_k6feafcb4() -> Arc<String> { __nm_konst(669585028763235129u64, "k_strata_verification_lean_fixture_setting_867683ad_k6feafcb4", k_strata_verification_lean_fixture_setting_867683ad_k6feafcb4__nm_init) }

fn k_strata_verification_lean_fixture_setting_867683ad_k7623ef3c__nm_init() -> Arc<String> {
return Arc::new(String::from("label"));
}

pub fn k_strata_verification_lean_fixture_setting_867683ad_k7623ef3c() -> Arc<String> { __nm_konst(14810006462020092136u64, "k_strata_verification_lean_fixture_setting_867683ad_k7623ef3c", k_strata_verification_lean_fixture_setting_867683ad_k7623ef3c__nm_init) }

fn k_strata_verification_lean_fixture_setting_867683ad_k7c232f98__nm_init() -> Arc<String> {
return Arc::new(String::from("i64"));
}

pub fn k_strata_verification_lean_fixture_setting_867683ad_k7c232f98() -> Arc<String> { __nm_konst(15054380187357299990u64, "k_strata_verification_lean_fixture_setting_867683ad_k7c232f98", k_strata_verification_lean_fixture_setting_867683ad_k7c232f98__nm_init) }

fn k_strata_verification_lean_fixture_setting_867683ad_ka8f472cc__nm_init() -> Tstd_Option_0a901e80 {
return Tstd_Option_0a901e80 { v: Arc::new(__nm_Tstd_Option_0a901e80::C0) };
}

pub fn k_strata_verification_lean_fixture_setting_867683ad_ka8f472cc() -> Tstd_Option_0a901e80 { __nm_konst(4712890451222892006u64, "k_strata_verification_lean_fixture_setting_867683ad_ka8f472cc", k_strata_verification_lean_fixture_setting_867683ad_ka8f472cc__nm_init) }

fn k_strata_verification_lean_fixture_setting_867683ad_kaef5a432__nm_init() -> Arc<String> {
return Arc::new(String::from("density"));
}

pub fn k_strata_verification_lean_fixture_setting_867683ad_kaef5a432() -> Arc<String> { __nm_konst(704668761815115018u64, "k_strata_verification_lean_fixture_setting_867683ad_kaef5a432", k_strata_verification_lean_fixture_setting_867683ad_kaef5a432__nm_init) }

fn k_strata_verification_lean_fixture_setting_867683ad_kb2922fe2__nm_init() -> Arc<String> {
return Arc::new(String::from("bool"));
}

pub fn k_strata_verification_lean_fixture_setting_867683ad_kb2922fe2() -> Arc<String> { __nm_konst(1557447405102353479u64, "k_strata_verification_lean_fixture_setting_867683ad_kb2922fe2", k_strata_verification_lean_fixture_setting_867683ad_kb2922fe2__nm_init) }

fn k_strata_verification_lean_fixture_setting_867683ad_kb9353cb7__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::new(String::from("none")))) };
}

pub fn k_strata_verification_lean_fixture_setting_867683ad_kb9353cb7() -> Tstrata_types_Value { __nm_konst(18030346619299479528u64, "k_strata_verification_lean_fixture_setting_867683ad_kb9353cb7", k_strata_verification_lean_fixture_setting_867683ad_kb9353cb7__nm_init) }

fn k_strata_verification_lean_fixture_setting_867683ad_kc1d8aca6__nm_init() -> Arc<Vec<Tstrata_types_SettingLevel>> {
let mut t_0: Arc<Vec<Tstrata_types_SettingLevel>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_SettingLevel>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_SettingLevel>::new());
t_1 = Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C2) };
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.verification.lean.fixture_settings", &mut __t, __v); __t };
t_3 = Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C3) };
return { let mut __t = t_2; let __v = t_3; __nm_push("strata.verification.lean.fixture_settings", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_setting_867683ad_kc1d8aca6() -> Arc<Vec<Tstrata_types_SettingLevel>> { __nm_konst(9149879462934666114u64, "k_strata_verification_lean_fixture_setting_867683ad_kc1d8aca6", k_strata_verification_lean_fixture_setting_867683ad_kc1d8aca6__nm_init) }

fn k_strata_verification_lean_fixture_setting_867683ad_kd09437ce__nm_init() -> Arc<String> {
return Arc::new(String::from("notify"));
}

pub fn k_strata_verification_lean_fixture_setting_867683ad_kd09437ce() -> Arc<String> { __nm_konst(6937875982265147653u64, "k_strata_verification_lean_fixture_setting_867683ad_kd09437ce", k_strata_verification_lean_fixture_setting_867683ad_kd09437ce__nm_init) }

fn k_strata_verification_lean_fixture_setting_867683ad_kd128a0ae__nm_init() -> Tstd_Option_0a901e80 {
let mut t_0: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
t_0 = Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C1) };
return Tstd_Option_0a901e80 { v: Arc::new(__nm_Tstd_Option_0a901e80::C1(t_0)) };
}

pub fn k_strata_verification_lean_fixture_setting_867683ad_kd128a0ae() -> Tstd_Option_0a901e80 { __nm_konst(12375383227321387184u64, "k_strata_verification_lean_fixture_setting_867683ad_kd128a0ae", k_strata_verification_lean_fixture_setting_867683ad_kd128a0ae__nm_init) }

fn k_strata_verification_lean_fixture_setting_867683ad_kd77c2332__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::new(String::from("plain")))) };
}

pub fn k_strata_verification_lean_fixture_setting_867683ad_kd77c2332() -> Tstrata_types_Value { __nm_konst(17147084121693509459u64, "k_strata_verification_lean_fixture_setting_867683ad_kd77c2332", k_strata_verification_lean_fixture_setting_867683ad_kd77c2332__nm_init) }

fn k_strata_verification_lean_fixture_setting_867683ad_kf636f0cb__nm_init() -> Arc<String> {
return Arc::new(String::from("mode"));
}

pub fn k_strata_verification_lean_fixture_setting_867683ad_kf636f0cb() -> Arc<String> { __nm_konst(16714496223208166360u64, "k_strata_verification_lean_fixture_setting_867683ad_kf636f0cb", k_strata_verification_lean_fixture_setting_867683ad_kf636f0cb__nm_init) }

fn k_strata_verification_lean_fixture_setting_867683ad_kfb5fe420__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2((3u64 as i64))) };
}

pub fn k_strata_verification_lean_fixture_setting_867683ad_kfb5fe420() -> Tstrata_types_Value { __nm_konst(14613176199301439073u64, "k_strata_verification_lean_fixture_setting_867683ad_kfb5fe420", k_strata_verification_lean_fixture_setting_867683ad_kfb5fe420__nm_init) }

pub fn k_strata_verification_lean_fixture_trigger_bc6e48f5_u(mut a0: u64, mut a1: Tstrata_types_TriggerEvent, mut a2: Tstd_Option_28e54c83, mut a3: u64, mut a4: Tstd_Option_eb5e3c8e, mut a5: u64) -> Tstrata_types_TriggerDef {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Big = Big::default();
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Tstrata_types_Result_8e327eea = Tstrata_types_Result_8e327eea::__nm_zero();
let mut v_5: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_6: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_7: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut r_8: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut x_9: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Big = Big::default();
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Tstrata_types_Result_0b321b9f = Tstrata_types_Result_0b321b9f::__nm_zero();
let mut v_15: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_16: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_17: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut r_18: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut x_19: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_20: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_21: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_22: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
t_0 = k_strata_verification_lean_fixture_trigger_bc6e48f5_u_k1b5f07b8();
t_1 = __nm_bofu(((a0) as u128));
t_2 = __nm_bdec(t_1);
t_3 = __nm_cat(t_0, &*{t_2});
t_4 = k_strata_kernel_model_TriggerId_new_8e24ae73(t_3);
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8e327eea::C0(__f0) => {
v_5 = __f0;
r_8 = v_5;
}
__nm_Tstrata_types_Result_8e327eea::C1(__f0) => {
v_6 = __f0;
__nm_fail("strata.verification.lean.fixture_trigger", &*{Arc::new(String::from("the trigger id is valid"))});
r_8 = r_7;
}
_ => {
__nm_trap();
}
}
}
x_9 = r_8;
t_10 = k_strata_verification_lean_fixture_trigger_bc6e48f5_u_k3c3294d9();
t_11 = __nm_bofu(((a3) as u128));
t_12 = __nm_bdec(t_11);
t_13 = __nm_cat(t_10, &*{t_12});
t_14 = k_strata_kernel_model_WorkflowId_new_3c628c64(t_13);
{ let __nm_s = t_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0b321b9f::C0(__f0) => {
v_15 = __f0;
r_18 = v_15;
}
__nm_Tstrata_types_Result_0b321b9f::C1(__f0) => {
v_16 = __f0;
__nm_fail("strata.verification.lean.fixture_trigger", &*{Arc::new(String::from("the automation id is valid"))});
r_18 = r_17;
}
_ => {
__nm_trap();
}
}
}
x_19 = r_18;
t_20 = k_strata_verification_lean_principal_id_757ee9eb(a5);
t_21 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(t_20)) };
t_22 = k_strata_verification_lean_fixture_trigger_bc6e48f5_u_kf957f271();
return Tstrata_types_TriggerDef { f_0: x_9, f_1: a1, f_2: a2, f_3: x_19, f_4: a4, f_5: t_21, f_6: t_22 };
}

fn k_strata_verification_lean_fixture_trigger_bc6e48f5_u_k1b5f07b8__nm_init() -> Arc<String> {
return Arc::new(String::from("t"));
}

pub fn k_strata_verification_lean_fixture_trigger_bc6e48f5_u_k1b5f07b8() -> Arc<String> { __nm_konst(17625416127476744626u64, "k_strata_verification_lean_fixture_trigger_bc6e48f5_u_k1b5f07b8", k_strata_verification_lean_fixture_trigger_bc6e48f5_u_k1b5f07b8__nm_init) }

fn k_strata_verification_lean_fixture_trigger_bc6e48f5_u_k3c3294d9__nm_init() -> Arc<String> {
return Arc::new(String::from("w"));
}

pub fn k_strata_verification_lean_fixture_trigger_bc6e48f5_u_k3c3294d9() -> Arc<String> { __nm_konst(10635437997704680171u64, "k_strata_verification_lean_fixture_trigger_bc6e48f5_u_k3c3294d9", k_strata_verification_lean_fixture_trigger_bc6e48f5_u_k3c3294d9__nm_init) }

fn k_strata_verification_lean_fixture_trigger_bc6e48f5_u_kf957f271__nm_init() -> Tstd_Option_b2614e51 {
return Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) };
}

pub fn k_strata_verification_lean_fixture_trigger_bc6e48f5_u_kf957f271() -> Tstd_Option_b2614e51 { __nm_konst(11998718040037506129u64, "k_strata_verification_lean_fixture_trigger_bc6e48f5_u_kf957f271", k_strata_verification_lean_fixture_trigger_bc6e48f5_u_kf957f271__nm_init) }

pub fn k_strata_verification_lean_fixture_trigger_dc61d067_u(mut a0: u64, mut a1: Tstrata_types_TenantId) -> Arc<Vec<Tstrata_types_SchemaChange>> {
let mut t_0: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut r_1: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_2: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut r_3: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut x_4: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_5: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_7: Tstrata_types_TriggerEvent = Tstrata_types_TriggerEvent::__nm_zero();
let mut t_8: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_9: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_10: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_11: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_12: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_14: Tstrata_types_TriggerEvent = Tstrata_types_TriggerEvent::__nm_zero();
let mut t_15: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_16: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_17: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_18: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_19: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_20: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_21: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_22: Tstrata_types_TriggerEvent = Tstrata_types_TriggerEvent::__nm_zero();
let mut t_23: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_24: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_25: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_26: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_27: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_29: Tstrata_types_TriggerEvent = Tstrata_types_TriggerEvent::__nm_zero();
let mut t_30: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_31: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_32: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_33: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_34: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_35: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_36: Tstrata_types_TriggerEvent = Tstrata_types_TriggerEvent::__nm_zero();
let mut t_37: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_38: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_39: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_40: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_41: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_42: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_43: Tstrata_types_TriggerEvent = Tstrata_types_TriggerEvent::__nm_zero();
let mut t_44: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_45: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_46: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_47: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_48: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_49: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_50: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_51: Tstrata_types_TriggerEvent = Tstrata_types_TriggerEvent::__nm_zero();
let mut t_52: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_53: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_54: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_55: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_56: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_57: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_58: Tstrata_types_TriggerEvent = Tstrata_types_TriggerEvent::__nm_zero();
let mut t_59: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_60: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_61: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_62: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_63: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_64: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_65: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_66: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_67: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_68: Tstrata_types_TriggerEvent = Tstrata_types_TriggerEvent::__nm_zero();
let mut t_69: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_70: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_71: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_72: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_73: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_74: Tstrata_types_TriggerEvent = Tstrata_types_TriggerEvent::__nm_zero();
let mut t_75: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_76: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut t_77: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_78: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
t_0 = k_strata_verification_lean_segment_id_df22c6ec_u(a1, 1u64);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_34f1e213::C0 => {
__nm_fail("strata.verification.lean.fixture_trigger_changes", &*{Arc::new(String::from("segment 1 has an id"))});
r_3 = r_1;
}
__nm_Tstd_Option_34f1e213::C1(__f0) => {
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
t_8 = k_strata_verification_lean_fixture_trigger_dc61d067_u_k62a61a2d();
t_9 = k_strata_verification_lean_fixture_trigger_dc61d067_u_k38e2c922();
t_10 = k_strata_verification_lean_fixture_trigger_bc6e48f5_u(1u64, t_7, t_8, 1u64, t_9, a0);
t_11 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C16(t_10)) };
t_12 = { let mut __t = t_5; let __v = t_11; __nm_push("strata.verification.lean.fixture_trigger_changes", &mut __t, __v); __t };
t_13 = k_strata_verification_lean_part_4e1f474d(0u8);
t_14 = Tstrata_types_TriggerEvent { v: Arc::new(__nm_Tstrata_types_TriggerEvent::C0(t_13)) };
t_15 = k_strata_verification_lean_fixture_trigger_dc61d067_u_ka99d75b8();
t_16 = k_strata_verification_lean_fixture_trigger_dc61d067_u_k38e2c922();
t_17 = k_strata_verification_lean_fixture_trigger_bc6e48f5_u(2u64, t_14, t_15, 1u64, t_16, a0);
t_18 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C16(t_17)) };
t_19 = { let mut __t = t_12; let __v = t_18; __nm_push("strata.verification.lean.fixture_trigger_changes", &mut __t, __v); __t };
t_20 = k_strata_verification_lean_item_b13d8266(0u8);
t_21 = k_strata_verification_lean_fixture_trigger_dc61d067_u_k71834175();
t_22 = Tstrata_types_TriggerEvent { v: Arc::new(__nm_Tstrata_types_TriggerEvent::C1(t_20, t_21)) };
t_23 = k_strata_verification_lean_fixture_trigger_dc61d067_u_k62a61a2d();
t_24 = k_strata_verification_lean_fixture_trigger_dc61d067_u_k38e2c922();
t_25 = k_strata_verification_lean_fixture_trigger_bc6e48f5_u(3u64, t_22, t_23, 1u64, t_24, a0);
t_26 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C16(t_25)) };
t_27 = { let mut __t = t_19; let __v = t_26; __nm_push("strata.verification.lean.fixture_trigger_changes", &mut __t, __v); __t };
t_28 = k_strata_verification_lean_item_b13d8266(0u8);
t_29 = Tstrata_types_TriggerEvent { v: Arc::new(__nm_Tstrata_types_TriggerEvent::C2(t_28)) };
t_30 = k_strata_verification_lean_fixture_trigger_dc61d067_u_k62a61a2d();
t_31 = k_strata_verification_lean_fixture_trigger_dc61d067_u_k38e2c922();
t_32 = k_strata_verification_lean_fixture_trigger_bc6e48f5_u(4u64, t_29, t_30, 2u64, t_31, a0);
t_33 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C16(t_32)) };
t_34 = { let mut __t = t_27; let __v = t_33; __nm_push("strata.verification.lean.fixture_trigger_changes", &mut __t, __v); __t };
t_35 = k_strata_verification_lean_ledger_unit_952fc23c(1u64);
t_36 = Tstrata_types_TriggerEvent { v: Arc::new(__nm_Tstrata_types_TriggerEvent::C5(t_35)) };
t_37 = k_strata_verification_lean_fixture_trigger_dc61d067_u_k62a61a2d();
t_38 = k_strata_verification_lean_fixture_trigger_dc61d067_u_k38e2c922();
t_39 = k_strata_verification_lean_fixture_trigger_bc6e48f5_u(5u64, t_36, t_37, 3u64, t_38, a0);
t_40 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C16(t_39)) };
t_41 = { let mut __t = t_34; let __v = t_40; __nm_push("strata.verification.lean.fixture_trigger_changes", &mut __t, __v); __t };
t_42 = k_strata_verification_lean_ticket_7ef6042d(0u8);
t_43 = Tstrata_types_TriggerEvent { v: Arc::new(__nm_Tstrata_types_TriggerEvent::C0(t_42)) };
t_44 = k_strata_verification_lean_fixture_trigger_dc61d067_u_k62a61a2d();
t_45 = k_strata_verification_lean_fixture_trigger_dc61d067_u_k38e2c922();
t_46 = k_strata_verification_lean_fixture_trigger_bc6e48f5_u(6u64, t_43, t_44, 4u64, t_45, a0);
t_47 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C16(t_46)) };
t_48 = { let mut __t = t_41; let __v = t_47; __nm_push("strata.verification.lean.fixture_trigger_changes", &mut __t, __v); __t };
t_49 = k_strata_verification_lean_part_4e1f474d(0u8);
t_50 = k_strata_verification_lean_fixture_trigger_dc61d067_u_k71834175();
t_51 = Tstrata_types_TriggerEvent { v: Arc::new(__nm_Tstrata_types_TriggerEvent::C1(t_49, t_50)) };
t_52 = k_strata_verification_lean_fixture_trigger_dc61d067_u_k62a61a2d();
t_53 = k_strata_verification_lean_fixture_trigger_dc61d067_u_k29561aa8();
t_54 = k_strata_verification_lean_fixture_trigger_bc6e48f5_u(7u64, t_51, t_52, 2u64, t_53, a0);
t_55 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C16(t_54)) };
t_56 = { let mut __t = t_48; let __v = t_55; __nm_push("strata.verification.lean.fixture_trigger_changes", &mut __t, __v); __t };
t_57 = k_strata_verification_lean_item_b13d8266(0u8);
t_58 = Tstrata_types_TriggerEvent { v: Arc::new(__nm_Tstrata_types_TriggerEvent::C0(t_57)) };
t_59 = k_strata_verification_lean_fixture_trigger_dc61d067_u_k9b6908bf();
t_60 = k_strata_verification_lean_field_id_86ce08b0(3u64);
t_61 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_59, t_60.f_0)) };
t_62 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C12(t_61)) };
t_63 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_62)) };
t_64 = k_strata_verification_lean_fixture_trigger_dc61d067_u_k38e2c922();
t_65 = k_strata_verification_lean_fixture_trigger_bc6e48f5_u(8u64, t_58, t_63, 2u64, t_64, a0);
t_66 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C16(t_65)) };
t_67 = { let mut __t = t_56; let __v = t_66; __nm_push("strata.verification.lean.fixture_trigger_changes", &mut __t, __v); __t };
t_68 = Tstrata_types_TriggerEvent { v: Arc::new(__nm_Tstrata_types_TriggerEvent::C3(x_4.clone())) };
t_69 = k_strata_verification_lean_fixture_trigger_dc61d067_u_k62a61a2d();
t_70 = k_strata_verification_lean_fixture_trigger_dc61d067_u_k38e2c922();
t_71 = k_strata_verification_lean_fixture_trigger_bc6e48f5_u(9u64, t_68, t_69, 5u64, t_70, a0);
t_72 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C16(t_71)) };
t_73 = { let mut __t = t_67; let __v = t_72; __nm_push("strata.verification.lean.fixture_trigger_changes", &mut __t, __v); __t };
t_74 = Tstrata_types_TriggerEvent { v: Arc::new(__nm_Tstrata_types_TriggerEvent::C4(x_4)) };
t_75 = k_strata_verification_lean_fixture_trigger_dc61d067_u_k62a61a2d();
t_76 = k_strata_verification_lean_fixture_trigger_dc61d067_u_k38e2c922();
t_77 = k_strata_verification_lean_fixture_trigger_bc6e48f5_u(10u64, t_74, t_75, 5u64, t_76, a0);
t_78 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C16(t_77)) };
return { let mut __t = t_73; let __v = t_78; __nm_push("strata.verification.lean.fixture_trigger_changes", &mut __t, __v); __t };
}

fn k_strata_verification_lean_fixture_trigger_dc61d067_u_k29561aa8__nm_init() -> Tstd_Option_eb5e3c8e {
return Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(1u8)) };
}

pub fn k_strata_verification_lean_fixture_trigger_dc61d067_u_k29561aa8() -> Tstd_Option_eb5e3c8e { __nm_konst(15481470667598323233u64, "k_strata_verification_lean_fixture_trigger_dc61d067_u_k29561aa8", k_strata_verification_lean_fixture_trigger_dc61d067_u_k29561aa8__nm_init) }

fn k_strata_verification_lean_fixture_trigger_dc61d067_u_k38e2c922__nm_init() -> Tstd_Option_eb5e3c8e {
return Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C0) };
}

pub fn k_strata_verification_lean_fixture_trigger_dc61d067_u_k38e2c922() -> Tstd_Option_eb5e3c8e { __nm_konst(53511708634484167u64, "k_strata_verification_lean_fixture_trigger_dc61d067_u_k38e2c922", k_strata_verification_lean_fixture_trigger_dc61d067_u_k38e2c922__nm_init) }

fn k_strata_verification_lean_fixture_trigger_dc61d067_u_k62a61a2d__nm_init() -> Tstd_Option_28e54c83 {
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
}

pub fn k_strata_verification_lean_fixture_trigger_dc61d067_u_k62a61a2d() -> Tstd_Option_28e54c83 { __nm_konst(11805448651886353154u64, "k_strata_verification_lean_fixture_trigger_dc61d067_u_k62a61a2d", k_strata_verification_lean_fixture_trigger_dc61d067_u_k62a61a2d__nm_init) }

fn k_strata_verification_lean_fixture_trigger_dc61d067_u_k71834175__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_verification_lean_fixture_trigger_dc61d067_u_k71834175() -> Tstd_Option_ac72a09a { __nm_konst(10867177822937147885u64, "k_strata_verification_lean_fixture_trigger_dc61d067_u_k71834175", k_strata_verification_lean_fixture_trigger_dc61d067_u_k71834175__nm_init) }

fn k_strata_verification_lean_fixture_trigger_dc61d067_u_k8282d3e8__nm_init() -> Arc<Vec<Tstrata_types_SchemaChange>> {
return Arc::new(Vec::<Tstrata_types_SchemaChange>::new());
}

pub fn k_strata_verification_lean_fixture_trigger_dc61d067_u_k8282d3e8() -> Arc<Vec<Tstrata_types_SchemaChange>> { __nm_konst(11450944841265427991u64, "k_strata_verification_lean_fixture_trigger_dc61d067_u_k8282d3e8", k_strata_verification_lean_fixture_trigger_dc61d067_u_k8282d3e8__nm_init) }

fn k_strata_verification_lean_fixture_trigger_dc61d067_u_k9b6908bf__nm_init() -> Tstrata_types_Scope {
return Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C2) };
}

pub fn k_strata_verification_lean_fixture_trigger_dc61d067_u_k9b6908bf() -> Tstrata_types_Scope { __nm_konst(7886082159196487855u64, "k_strata_verification_lean_fixture_trigger_dc61d067_u_k9b6908bf", k_strata_verification_lean_fixture_trigger_dc61d067_u_k9b6908bf__nm_init) }

fn k_strata_verification_lean_fixture_trigger_dc61d067_u_ka99d75b8__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_1: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_2: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
t_0 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C4) };
t_1 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(Arc::new(String::from("hop")))) };
t_2 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2((0u64 as i64))) };
t_3 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_2)) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_0, t_1, t_3)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_4)) };
}

pub fn k_strata_verification_lean_fixture_trigger_dc61d067_u_ka99d75b8() -> Tstd_Option_28e54c83 { __nm_konst(1377259661792784494u64, "k_strata_verification_lean_fixture_trigger_dc61d067_u_ka99d75b8", k_strata_verification_lean_fixture_trigger_dc61d067_u_ka99d75b8__nm_init) }

pub fn k_strata_verification_lean_fixture_world_f5480239(mut a0: u8) -> Tstd_Tuple2_6c8374cd {
let mut t_0: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_6c8374cd = Tstd_Tuple2_6c8374cd::__nm_zero();
let mut t_2: Tstd_Tuple2_6c8374cd = Tstd_Tuple2_6c8374cd::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Big = Big::default();
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut x_11: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut x_12: u64 = 0u64;
let mut x_43: Arc<dyn Fn(Tstd_Tuple2_6c8374cd) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd>>> = (Arc::new(|_p0: Tstd_Tuple2_6c8374cd| -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd>> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_6c8374cd) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd>>>);
let mut t_44: Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd>> = (Arc::new(|_p0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd>>);
let mut t_45: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_46: Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd> = (Arc::new(|_p0: Tstrata_types_Intent| -> Tstd_Tuple2_6c8374cd { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd>);
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Big = Big::default();
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_52: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut x_53: Tstd_Tuple2_6c8374cd = Tstd_Tuple2_6c8374cd::__nm_zero();
let mut t_54: Tstrata_kernel_world_World = Tstrata_kernel_world_World::__nm_zero();
let mut r_55: Tstd_Tuple2_6c8374cd = Tstd_Tuple2_6c8374cd::__nm_zero();
let mut x_56: Tstd_Tuple2_6c8374cd = Tstd_Tuple2_6c8374cd::__nm_zero();
let mut t_57: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_58: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_59: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_60: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_61: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_62: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_63: u64 = 0u64;
let mut t_64: u64 = 0u64;
let mut t_66: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_67: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_68: u64 = 0u64;
let mut t_69: u64 = 0u64;
let mut t_71: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_72: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_73: u64 = 0u64;
let mut t_74: u64 = 0u64;
let mut r_76: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_77: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_78: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_79: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_80: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_81: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_82: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_83: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_84: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_85: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_86: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_87: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_88: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_89: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_90: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_91: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_92: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_93: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_94: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_95: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_96: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_97: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_98: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_99: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_100: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_101: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_102: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_103: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_104: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_105: Arc<Vec<Tstrata_types_Action>> = Arc::new(Vec::new());
let mut t_106: Tstd_Set_52c34521 = Tstd_Set_52c34521::__nm_zero();
let mut t_107: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_108: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_109: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_110: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_111: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_112: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_113: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_114: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_115: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_116: Arc<Vec<Tstrata_types_Action>> = Arc::new(Vec::new());
let mut t_117: Tstd_Set_52c34521 = Tstd_Set_52c34521::__nm_zero();
let mut t_118: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_119: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_120: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_121: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_122: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_123: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_124: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_125: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_126: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_127: Arc<Vec<Tstrata_types_Action>> = Arc::new(Vec::new());
let mut t_128: Tstd_Set_52c34521 = Tstd_Set_52c34521::__nm_zero();
let mut t_129: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_130: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_131: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_132: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_133: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_134: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_135: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_136: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_137: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_138: Arc<Vec<Tstrata_types_Action>> = Arc::new(Vec::new());
let mut t_139: Tstd_Set_52c34521 = Tstd_Set_52c34521::__nm_zero();
let mut t_140: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_141: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_142: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_143: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_144: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_145: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_146: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_147: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_148: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_149: Arc<Vec<Tstrata_types_Action>> = Arc::new(Vec::new());
let mut t_150: Tstd_Set_52c34521 = Tstd_Set_52c34521::__nm_zero();
let mut t_151: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_152: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_153: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_154: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_155: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_156: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_157: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_158: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_159: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_160: Arc<Vec<Tstrata_types_Action>> = Arc::new(Vec::new());
let mut t_161: Tstd_Set_52c34521 = Tstd_Set_52c34521::__nm_zero();
let mut t_162: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_163: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_164: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_165: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_166: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_167: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_168: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_169: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_170: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_171: Arc<Vec<Tstrata_types_Action>> = Arc::new(Vec::new());
let mut t_172: Tstd_Set_52c34521 = Tstd_Set_52c34521::__nm_zero();
let mut t_173: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_174: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_175: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_176: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_177: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_178: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_179: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_180: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_181: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_182: Arc<Vec<Tstrata_types_Action>> = Arc::new(Vec::new());
let mut t_183: Tstd_Set_52c34521 = Tstd_Set_52c34521::__nm_zero();
let mut t_184: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_185: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_186: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_187: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_188: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_189: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_190: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_191: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_192: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_193: Arc<Vec<Tstrata_types_Action>> = Arc::new(Vec::new());
let mut t_194: Tstd_Set_52c34521 = Tstd_Set_52c34521::__nm_zero();
let mut t_195: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_196: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_197: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_198: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_199: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_200: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_201: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_202: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_203: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_204: Arc<Vec<Tstrata_types_Action>> = Arc::new(Vec::new());
let mut t_205: Tstd_Set_52c34521 = Tstd_Set_52c34521::__nm_zero();
let mut t_206: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_207: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_208: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_209: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_210: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_211: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_212: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_213: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>);
let mut t_214: Arc<Vec<Tstrata_types_Action>> = Arc::new(Vec::new());
let mut t_215: Tstd_Set_52c34521 = Tstd_Set_52c34521::__nm_zero();
let mut t_216: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_217: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_218: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_219: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_220: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_224: Arc<dyn Fn(u64) -> Tstrata_types_SchemaChange> = (Arc::new(|_p0: u64| -> Tstrata_types_SchemaChange { __nm_trap() }) as Arc<dyn Fn(u64) -> Tstrata_types_SchemaChange>);
let mut t_225: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_226: u64 = 0u64;
let mut t_227: u64 = 0u64;
let mut t_229: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_230: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_231: Arc<String> = Arc::new(String::new());
let mut t_232: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_233: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_234: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_235: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_236: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_237: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_238: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_242: Arc<dyn Fn(u64) -> Tstrata_types_SchemaChange> = (Arc::new(|_p0: u64| -> Tstrata_types_SchemaChange { __nm_trap() }) as Arc<dyn Fn(u64) -> Tstrata_types_SchemaChange>);
let mut t_243: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_244: u64 = 0u64;
let mut t_245: u64 = 0u64;
let mut t_247: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_248: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_249: Arc<String> = Arc::new(String::new());
let mut t_250: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_251: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_252: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_253: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_254: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_255: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_256: u64 = 0u64;
let mut t_257: u64 = 0u64;
let mut t_259: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_263: Arc<dyn Fn(u64) -> Tstrata_types_SchemaChange> = (Arc::new(|_p0: u64| -> Tstrata_types_SchemaChange { __nm_trap() }) as Arc<dyn Fn(u64) -> Tstrata_types_SchemaChange>);
let mut t_264: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_265: u64 = 0u64;
let mut t_266: u64 = 0u64;
let mut t_268: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_269: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_270: Arc<String> = Arc::new(String::new());
let mut t_271: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_272: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_273: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_277: Arc<dyn Fn(u64) -> Tstrata_types_SchemaChange> = (Arc::new(|_p0: u64| -> Tstrata_types_SchemaChange { __nm_trap() }) as Arc<dyn Fn(u64) -> Tstrata_types_SchemaChange>);
let mut t_278: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_279: u64 = 0u64;
let mut t_280: u64 = 0u64;
let mut t_282: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_283: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_284: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_285: Arc<String> = Arc::new(String::new());
let mut t_286: Tstrata_types_Permission = Tstrata_types_Permission::__nm_zero();
let mut t_287: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_288: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_289: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_290: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_291: Arc<String> = Arc::new(String::new());
let mut t_292: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_293: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_294: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_295: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_296: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_297: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_298: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_299: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_300: u64 = 0u64;
let mut t_301: u64 = 0u64;
let mut t_303: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_304: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_305: u64 = 0u64;
let mut t_306: u64 = 0u64;
let mut t_308: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_309: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_310: u64 = 0u64;
let mut t_311: u64 = 0u64;
let mut t_313: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_314: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_315: u64 = 0u64;
let mut t_316: u64 = 0u64;
let mut t_318: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_319: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_320: u64 = 0u64;
let mut t_321: u64 = 0u64;
let mut t_323: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_324: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_325: u64 = 0u64;
let mut t_326: u64 = 0u64;
let mut t_328: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_329: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_330: u64 = 0u64;
let mut t_331: u64 = 0u64;
let mut t_333: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_334: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_335: u64 = 0u64;
let mut t_336: u64 = 0u64;
let mut t_338: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_339: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_340: u64 = 0u64;
let mut t_341: u64 = 0u64;
let mut t_343: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_344: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_345: u64 = 0u64;
let mut t_346: u64 = 0u64;
let mut t_348: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_349: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_350: u64 = 0u64;
let mut t_351: u64 = 0u64;
let mut t_353: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_354: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_355: u64 = 0u64;
let mut t_356: u64 = 0u64;
let mut t_358: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_359: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_360: u64 = 0u64;
let mut t_361: u64 = 0u64;
let mut x_363: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_364: Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd>> = (Arc::new(|_p0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd>>);
let mut t_365: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_366: Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd> = (Arc::new(|_p0: Tstrata_types_Intent| -> Tstd_Tuple2_6c8374cd { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd>);
let mut t_367: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut t_368: Tstrata_types_ExistingData = Tstrata_types_ExistingData::__nm_zero();
let mut t_369: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut x_370: Tstd_Tuple2_6c8374cd = Tstd_Tuple2_6c8374cd::__nm_zero();
let mut t_371: Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd>> = (Arc::new(|_p0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd>>);
let mut t_372: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_373: Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd> = (Arc::new(|_p0: Tstrata_types_Intent| -> Tstd_Tuple2_6c8374cd { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd>);
let mut t_374: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_378: Arc<dyn Fn(u64) -> Tstrata_types_SchemaChange> = (Arc::new(|_p0: u64| -> Tstrata_types_SchemaChange { __nm_trap() }) as Arc<dyn Fn(u64) -> Tstrata_types_SchemaChange>);
let mut t_379: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_380: u64 = 0u64;
let mut t_381: u64 = 0u64;
let mut t_383: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut t_384: Tstrata_types_ExistingData = Tstrata_types_ExistingData::__nm_zero();
let mut t_385: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut x_386: Tstd_Tuple2_6c8374cd = Tstd_Tuple2_6c8374cd::__nm_zero();
let mut t_387: Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd>> = (Arc::new(|_p0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd>>);
let mut t_388: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_389: Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd> = (Arc::new(|_p0: Tstrata_types_Intent| -> Tstd_Tuple2_6c8374cd { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd>);
let mut t_390: u64 = 0u64;
let mut t_391: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_392: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_393: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut x_394: Tstd_Tuple2_6c8374cd = Tstd_Tuple2_6c8374cd::__nm_zero();
let mut t_395: Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd>> = (Arc::new(|_p0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd>>);
let mut t_396: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_397: Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd> = (Arc::new(|_p0: Tstrata_types_Intent| -> Tstd_Tuple2_6c8374cd { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd>);
let mut t_398: u64 = 0u64;
let mut t_399: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_400: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_401: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut x_402: Tstd_Tuple2_6c8374cd = Tstd_Tuple2_6c8374cd::__nm_zero();
let mut t_403: Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd>> = (Arc::new(|_p0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd>>);
let mut t_404: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_405: Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd> = (Arc::new(|_p0: Tstrata_types_Intent| -> Tstd_Tuple2_6c8374cd { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd>);
let mut t_406: u64 = 0u64;
let mut t_407: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_408: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_409: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut x_410: Tstd_Tuple2_6c8374cd = Tstd_Tuple2_6c8374cd::__nm_zero();
let mut t_411: Tstrata_kernel_world_World = Tstrata_kernel_world_World::__nm_zero();
let mut r_412: Tstd_Tuple2_6c8374cd = Tstd_Tuple2_6c8374cd::__nm_zero();
let mut x_413: Tstd_Tuple2_6c8374cd = Tstd_Tuple2_6c8374cd::__nm_zero();
t_0 = k_strata_verification_lean_fixture_world_f5480239_k3732ec6a();
t_1 = k_strata_verification_lean_fixture_world_f5480239_k7e0c3aed();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.verification.lean.fixture_world");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = k_strata_verification_lean_fixture_world_f5480239_k26d38648();
t_8 = __nm_bofu(((t_3) as u128));
t_9 = __nm_bdec(t_8);
t_10 = __nm_cat(t_7, &*{t_9});
x_11 = Tstrata_types_TenantId { f_0: t_10 };
x_12 = (t_3).wrapping_mul(100u64);
x_43 = { let __c0 = x_11.clone(); (Arc::new(move |_a0: Tstd_Tuple2_6c8374cd| -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd>> { k_strata_verification_lean_fixture_world_f5480239_l_13(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_6c8374cd) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd>>>) };
t_44 = (&*(x_43.clone()))(t_2);
t_45 = k_strata_verification_lean_fixture_world_f5480239_k243fc631();
t_46 = (&*(t_44))(t_45);
t_47 = k_strata_verification_lean_fixture_world_f5480239_k26d38648();
t_48 = __nm_bofu(((t_3) as u128));
t_49 = __nm_bdec(t_48);
t_50 = __nm_cat(t_47, &*{t_49});
t_51 = k_strata_verification_lean_principal_id_757ee9eb(x_12);
t_52 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C0(t_50, t_51)) };
x_53 = (&*(t_46))(t_52);
if (a0) != 0 {
t_54 = k_strata_verification_lean_set_fixture_led_d538cb8d_u(x_53.f_0, x_11.clone());
r_55 = Tstd_Tuple2_6c8374cd { f_0: t_54, f_1: x_53.f_1 };
} else {
r_55 = x_53;
}
x_56 = r_55;
if (a0) != 0 {
t_57 = k_strata_verification_lean_fixture_trigger_dc61d067_u(x_12, x_11.clone());
t_58 = k_strata_verification_lean_fixture_automat_5fd7ab3b(x_12);
t_59 = k_strata_verification_lean_fixture_operati_eb08e6cf(0u8);
t_60 = k_strata_verification_lean_fixture_setting_867683ad(0u8);
t_61 = t_60;
t_63 = 0u64;
t_64 = (t_59.len() as u64);
'l_L_65: loop {
__nm_tick("strata.verification.lean.fixture_world");
if ((((t_63) >= (t_64)) as u8)) != 0 {
break 'l_L_65;
} else {
}
t_62 = t_59[__nm_ix(t_63)].clone();
{ let __v = t_62; __nm_push("strata.verification.lean.fixture_world", &mut t_61, __v); }
t_63 = (t_63).wrapping_add(1u64);
}
t_66 = t_61;
t_68 = 0u64;
t_69 = (t_58.len() as u64);
'l_L_70: loop {
__nm_tick("strata.verification.lean.fixture_world");
if ((((t_68) >= (t_69)) as u8)) != 0 {
break 'l_L_70;
} else {
}
t_67 = t_58[__nm_ix(t_68)].clone();
{ let __v = t_67; __nm_push("strata.verification.lean.fixture_world", &mut t_66, __v); }
t_68 = (t_68).wrapping_add(1u64);
}
t_71 = t_66;
t_73 = 0u64;
t_74 = (t_57.len() as u64);
'l_L_75: loop {
__nm_tick("strata.verification.lean.fixture_world");
if ((((t_73) >= (t_74)) as u8)) != 0 {
break 'l_L_75;
} else {
}
t_72 = t_57[__nm_ix(t_73)].clone();
{ let __v = t_72; __nm_push("strata.verification.lean.fixture_world", &mut t_71, __v); }
t_73 = (t_73).wrapping_add(1u64);
}
r_76 = t_71;
} else {
r_76 = k_strata_verification_lean_fixture_world_f5480239_kafc2e9a0();
}
t_77 = k_strata_verification_lean_fixture_world_f5480239_kafc2e9a0();
t_78 = k_strata_verification_lean_item_b13d8266(0u8);
t_79 = k_strata_verification_lean_fixture_world_f5480239_k0fb82d35();
t_80 = k_strata_verification_lean_field_id_86ce08b0(1u64);
t_81 = { let mut __t = t_79; let __v = t_80; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_82 = k_strata_verification_lean_field_id_86ce08b0(7u64);
t_83 = { let mut __t = t_81; let __v = t_82; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_84 = k_strata_verification_lean_field_id_86ce08b0(9u64);
t_85 = { let mut __t = t_83; let __v = t_84; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_86 = k_strata_verification_lean_field_id_86ce08b0(10u64);
t_87 = { let mut __t = t_85; let __v = t_86; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_88 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C50(t_78, t_87)) };
t_89 = { let mut __t = t_77; let __v = t_88; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_90 = k_strata_verification_lean_ticket_7ef6042d(0u8);
t_91 = k_strata_verification_lean_fixture_world_f5480239_k0fb82d35();
t_92 = k_strata_verification_lean_field_id_86ce08b0(1u64);
t_93 = { let mut __t = t_91; let __v = t_92; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_94 = k_strata_verification_lean_field_id_86ce08b0(3u64);
t_95 = { let mut __t = t_93; let __v = t_94; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_96 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C50(t_90, t_95)) };
t_97 = { let mut __t = t_89; let __v = t_96; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_98 = k_strata_verification_lean_fixture_queries_ad53c6bc(0u8);
t_99 = k_strata_verification_lean_fixture_world_f5480239_kafc2e9a0();
t_100 = k_strata_verification_lean_fixture_world_f5480239_kade9eff7();
t_101 = k_strata_verification_lean_fixture_world_f5480239_k8b4a57c0();
t_102 = k_strata_verification_lean_item_b13d8266(0u8);
t_103 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(t_102)) };
t_104 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_105 = k_strata_verification_lean_fixture_world_f5480239_k7d9d5922();
t_106 = k_std_set_of_array_2785f41e_u(t_104, t_105);
t_107 = k_strata_verification_lean_fixture_world_f5480239_k54be5d66();
t_108 = Tstrata_types_PolicyDef { f_0: t_100, f_1: t_101, f_2: t_103, f_3: t_106, f_4: t_107 };
t_109 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C8(t_108)) };
t_110 = { let mut __t = t_99; let __v = t_109; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_111 = k_strata_verification_lean_fixture_world_f5480239_k6f24f0a4();
t_112 = k_strata_verification_lean_fixture_world_f5480239_kd853ba7b();
t_113 = k_strata_verification_lean_item_b13d8266(0u8);
t_114 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(t_113)) };
t_115 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_116 = k_strata_verification_lean_fixture_world_f5480239_k1e50d2d5();
t_117 = k_std_set_of_array_2785f41e_u(t_115, t_116);
t_118 = k_strata_verification_lean_fixture_world_f5480239_k54be5d66();
t_119 = Tstrata_types_PolicyDef { f_0: t_111, f_1: t_112, f_2: t_114, f_3: t_117, f_4: t_118 };
t_120 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C8(t_119)) };
t_121 = { let mut __t = t_110; let __v = t_120; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_122 = k_strata_verification_lean_fixture_world_f5480239_kdb4d1c97();
t_123 = k_strata_verification_lean_fixture_world_f5480239_kd853ba7b();
t_124 = k_strata_verification_lean_item_b13d8266(0u8);
t_125 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(t_124)) };
t_126 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_127 = k_strata_verification_lean_fixture_world_f5480239_kf390ff83();
t_128 = k_std_set_of_array_2785f41e_u(t_126, t_127);
t_129 = k_strata_verification_lean_fixture_world_f5480239_k239e9de8();
t_130 = Tstrata_types_PolicyDef { f_0: t_122, f_1: t_123, f_2: t_125, f_3: t_128, f_4: t_129 };
t_131 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C8(t_130)) };
t_132 = { let mut __t = t_121; let __v = t_131; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_133 = k_strata_verification_lean_fixture_world_f5480239_kc1e94e05();
t_134 = k_strata_verification_lean_fixture_world_f5480239_k8b4a57c0();
t_135 = k_strata_verification_lean_ticket_7ef6042d(0u8);
t_136 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(t_135)) };
t_137 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_138 = k_strata_verification_lean_fixture_world_f5480239_k7d9d5922();
t_139 = k_std_set_of_array_2785f41e_u(t_137, t_138);
t_140 = k_strata_verification_lean_fixture_world_f5480239_k54be5d66();
t_141 = Tstrata_types_PolicyDef { f_0: t_133, f_1: t_134, f_2: t_136, f_3: t_139, f_4: t_140 };
t_142 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C8(t_141)) };
t_143 = { let mut __t = t_132; let __v = t_142; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_144 = k_strata_verification_lean_fixture_world_f5480239_k83912288();
t_145 = k_strata_verification_lean_fixture_world_f5480239_kd853ba7b();
t_146 = k_strata_verification_lean_ticket_7ef6042d(0u8);
t_147 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(t_146)) };
t_148 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_149 = k_strata_verification_lean_fixture_world_f5480239_k1e50d2d5();
t_150 = k_std_set_of_array_2785f41e_u(t_148, t_149);
t_151 = k_strata_verification_lean_fixture_world_f5480239_k54be5d66();
t_152 = Tstrata_types_PolicyDef { f_0: t_144, f_1: t_145, f_2: t_147, f_3: t_150, f_4: t_151 };
t_153 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C8(t_152)) };
t_154 = { let mut __t = t_143; let __v = t_153; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_155 = k_strata_verification_lean_fixture_world_f5480239_k999ec1d7();
t_156 = k_strata_verification_lean_fixture_world_f5480239_kd853ba7b();
t_157 = k_strata_verification_lean_ticket_7ef6042d(0u8);
t_158 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(t_157)) };
t_159 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_160 = k_strata_verification_lean_fixture_world_f5480239_kf390ff83();
t_161 = k_std_set_of_array_2785f41e_u(t_159, t_160);
t_162 = k_strata_verification_lean_fixture_world_f5480239_k771ade45();
t_163 = Tstrata_types_PolicyDef { f_0: t_155, f_1: t_156, f_2: t_158, f_3: t_161, f_4: t_162 };
t_164 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C8(t_163)) };
t_165 = { let mut __t = t_154; let __v = t_164; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_166 = k_strata_verification_lean_fixture_world_f5480239_k5a46e542();
t_167 = k_strata_verification_lean_fixture_world_f5480239_k8b4a57c0();
t_168 = k_strata_verification_lean_part_4e1f474d(0u8);
t_169 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(t_168)) };
t_170 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_171 = k_strata_verification_lean_fixture_world_f5480239_k7d9d5922();
t_172 = k_std_set_of_array_2785f41e_u(t_170, t_171);
t_173 = k_strata_verification_lean_fixture_world_f5480239_k54be5d66();
t_174 = Tstrata_types_PolicyDef { f_0: t_166, f_1: t_167, f_2: t_169, f_3: t_172, f_4: t_173 };
t_175 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C8(t_174)) };
t_176 = { let mut __t = t_165; let __v = t_175; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_177 = k_strata_verification_lean_fixture_world_f5480239_kb3933c78();
t_178 = k_strata_verification_lean_fixture_world_f5480239_kd853ba7b();
t_179 = k_strata_verification_lean_part_4e1f474d(0u8);
t_180 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(t_179)) };
t_181 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_182 = k_strata_verification_lean_fixture_world_f5480239_k1e50d2d5();
t_183 = k_std_set_of_array_2785f41e_u(t_181, t_182);
t_184 = k_strata_verification_lean_fixture_world_f5480239_k54be5d66();
t_185 = Tstrata_types_PolicyDef { f_0: t_177, f_1: t_178, f_2: t_180, f_3: t_183, f_4: t_184 };
t_186 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C8(t_185)) };
t_187 = { let mut __t = t_176; let __v = t_186; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_188 = k_strata_verification_lean_fixture_world_f5480239_k1074f34c();
t_189 = k_strata_verification_lean_fixture_world_f5480239_kd853ba7b();
t_190 = k_strata_verification_lean_part_4e1f474d(0u8);
t_191 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(t_190)) };
t_192 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_193 = k_strata_verification_lean_fixture_world_f5480239_kf390ff83();
t_194 = k_std_set_of_array_2785f41e_u(t_192, t_193);
t_195 = k_strata_verification_lean_fixture_world_f5480239_k239e9de8();
t_196 = Tstrata_types_PolicyDef { f_0: t_188, f_1: t_189, f_2: t_191, f_3: t_194, f_4: t_195 };
t_197 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C8(t_196)) };
t_198 = { let mut __t = t_187; let __v = t_197; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_199 = k_strata_verification_lean_fixture_world_f5480239_k6fa025e9();
t_200 = k_strata_verification_lean_fixture_world_f5480239_kd9471f78();
t_201 = k_strata_verification_lean_part_4e1f474d(0u8);
t_202 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(t_201)) };
t_203 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_204 = k_strata_verification_lean_fixture_world_f5480239_ke6efbd6b();
t_205 = k_std_set_of_array_2785f41e_u(t_203, t_204);
t_206 = k_strata_verification_lean_fixture_world_f5480239_k8977e958();
t_207 = Tstrata_types_PolicyDef { f_0: t_199, f_1: t_200, f_2: t_202, f_3: t_205, f_4: t_206 };
t_208 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C8(t_207)) };
t_209 = { let mut __t = t_198; let __v = t_208; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_210 = k_strata_verification_lean_fixture_world_f5480239_k6ee12985();
t_211 = k_strata_verification_lean_fixture_world_f5480239_k8b4a57c0();
t_212 = k_strata_verification_lean_fixture_world_f5480239_k1351128c();
t_213 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_214 = k_strata_verification_lean_fixture_world_f5480239_k0896abb2();
t_215 = k_std_set_of_array_2785f41e_u(t_213, t_214);
t_216 = k_strata_verification_lean_fixture_world_f5480239_k54be5d66();
t_217 = Tstrata_types_PolicyDef { f_0: t_210, f_1: t_211, f_2: t_212, f_3: t_215, f_4: t_216 };
t_218 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C8(t_217)) };
t_219 = { let mut __t = t_209; let __v = t_218; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_220 = k_strata_verification_lean_fixture_world_f5480239_k3732ec6a();
t_224 = { (Arc::new(move |_a0: u64| -> Tstrata_types_SchemaChange { k_strata_verification_lean_fixture_world_f5480239_l_221(_a0) }) as Arc<dyn Fn(u64) -> Tstrata_types_SchemaChange>) };
t_225 = Arc::new(Vec::<Tstrata_types_SchemaChange>::new());
t_226 = 0u64;
t_227 = (t_220.len() as u64);
'l_L_228: loop {
__nm_tick("strata.verification.lean.fixture_world");
if ((((t_226) >= (t_227)) as u8)) != 0 {
break 'l_L_228;
} else {
}
{ let __v = (&*(t_224.clone()))(t_220[__nm_ix(t_226)].clone()); __nm_push("strata.verification.lean.fixture_world", &mut t_225, __v); }
t_226 = (t_226).wrapping_add(1u64);
}
t_229 = k_strata_verification_lean_fixture_world_f5480239_kafc2e9a0();
t_230 = k_strata_verification_lean_profile_a6b643de(0u8);
t_231 = k_strata_verification_lean_fixture_world_f5480239_keec7dab0();
t_232 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C0(t_230, t_231)) };
t_233 = { let mut __t = t_229; let __v = t_232; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_234 = k_strata_verification_lean_fixture_world_f5480239_kafc2e9a0();
t_235 = k_strata_verification_lean_ticket_workflow_6507c30f(0u8);
t_236 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C10(t_235)) };
t_237 = { let mut __t = t_234; let __v = t_236; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_238 = k_strata_verification_lean_fixture_world_f5480239_k0bfff4d2();
t_242 = { (Arc::new(move |_a0: u64| -> Tstrata_types_SchemaChange { k_strata_verification_lean_fixture_world_f5480239_l_239(_a0) }) as Arc<dyn Fn(u64) -> Tstrata_types_SchemaChange>) };
t_243 = Arc::new(Vec::<Tstrata_types_SchemaChange>::new());
t_244 = 0u64;
t_245 = (t_238.len() as u64);
'l_L_246: loop {
__nm_tick("strata.verification.lean.fixture_world");
if ((((t_244) >= (t_245)) as u8)) != 0 {
break 'l_L_246;
} else {
}
{ let __v = (&*(t_242.clone()))(t_238[__nm_ix(t_244)].clone()); __nm_push("strata.verification.lean.fixture_world", &mut t_243, __v); }
t_244 = (t_244).wrapping_add(1u64);
}
t_247 = k_strata_verification_lean_fixture_world_f5480239_kafc2e9a0();
t_248 = k_strata_verification_lean_ticket_7ef6042d(0u8);
t_249 = k_strata_verification_lean_fixture_world_f5480239_k20fe720c();
t_250 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C0(t_248, t_249)) };
t_251 = { let mut __t = t_247; let __v = t_250; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_252 = k_strata_verification_lean_part_constraint_3cf9ee85(0u8);
t_253 = k_strata_verification_lean_item_constraint_644a3ded(0u8);
t_254 = t_253;
t_256 = 0u64;
t_257 = (t_252.len() as u64);
'l_L_258: loop {
__nm_tick("strata.verification.lean.fixture_world");
if ((((t_256) >= (t_257)) as u8)) != 0 {
break 'l_L_258;
} else {
}
t_255 = t_252[__nm_ix(t_256)].clone();
{ let __v = t_255; __nm_push("strata.verification.lean.fixture_world", &mut t_254, __v); }
t_256 = (t_256).wrapping_add(1u64);
}
t_259 = k_strata_verification_lean_fixture_world_f5480239_k187ab627();
t_263 = { (Arc::new(move |_a0: u64| -> Tstrata_types_SchemaChange { k_strata_verification_lean_fixture_world_f5480239_l_260(_a0) }) as Arc<dyn Fn(u64) -> Tstrata_types_SchemaChange>) };
t_264 = Arc::new(Vec::<Tstrata_types_SchemaChange>::new());
t_265 = 0u64;
t_266 = (t_259.len() as u64);
'l_L_267: loop {
__nm_tick("strata.verification.lean.fixture_world");
if ((((t_265) >= (t_266)) as u8)) != 0 {
break 'l_L_267;
} else {
}
{ let __v = (&*(t_263.clone()))(t_259[__nm_ix(t_265)].clone()); __nm_push("strata.verification.lean.fixture_world", &mut t_264, __v); }
t_265 = (t_265).wrapping_add(1u64);
}
t_268 = k_strata_verification_lean_fixture_world_f5480239_kafc2e9a0();
t_269 = k_strata_verification_lean_part_4e1f474d(0u8);
t_270 = k_strata_verification_lean_fixture_world_f5480239_k317b37a3();
t_271 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C0(t_269, t_270)) };
t_272 = { let mut __t = t_268; let __v = t_271; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_273 = k_strata_verification_lean_fixture_world_f5480239_kc7d06a58();
t_277 = { (Arc::new(move |_a0: u64| -> Tstrata_types_SchemaChange { k_strata_verification_lean_fixture_world_f5480239_l_274(_a0) }) as Arc<dyn Fn(u64) -> Tstrata_types_SchemaChange>) };
t_278 = Arc::new(Vec::<Tstrata_types_SchemaChange>::new());
t_279 = 0u64;
t_280 = (t_273.len() as u64);
'l_L_281: loop {
__nm_tick("strata.verification.lean.fixture_world");
if ((((t_279) >= (t_280)) as u8)) != 0 {
break 'l_L_281;
} else {
}
{ let __v = (&*(t_277.clone()))(t_273[__nm_ix(t_279)].clone()); __nm_push("strata.verification.lean.fixture_world", &mut t_278, __v); }
t_279 = (t_279).wrapping_add(1u64);
}
t_282 = k_strata_verification_lean_fixture_world_f5480239_k1fb6c7ea();
t_283 = k_strata_verification_lean_fixture_world_f5480239_k8b4a57c0();
t_284 = k_strata_verification_lean_fixture_world_f5480239_kf6ccf2df();
t_285 = k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8(0u8);
t_286 = Tstrata_types_Permission { v: Arc::new(__nm_Tstrata_types_Permission::C0(t_285)) };
t_287 = { let mut __t = t_284; let __v = t_286; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_288 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C7(t_283, t_287)) };
t_289 = { let mut __t = t_282; let __v = t_288; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_290 = k_strata_verification_lean_item_b13d8266(0u8);
t_291 = k_strata_verification_lean_fixture_world_f5480239_kf98af08e();
t_292 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C0(t_290, t_291)) };
t_293 = { let mut __t = t_289; let __v = t_292; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_294 = k_strata_verification_lean_item_b13d8266(0u8);
t_295 = k_strata_verification_lean_field_def_0dfa2c22_u(1u64, 1u8);
t_296 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C1(t_294, t_295)) };
t_297 = { let mut __t = t_293; let __v = t_296; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_298 = t_297;
t_300 = 0u64;
t_301 = (t_278.len() as u64);
'l_L_302: loop {
__nm_tick("strata.verification.lean.fixture_world");
if ((((t_300) >= (t_301)) as u8)) != 0 {
break 'l_L_302;
} else {
}
t_299 = t_278[__nm_ix(t_300)].clone();
{ let __v = t_299; __nm_push("strata.verification.lean.fixture_world", &mut t_298, __v); }
t_300 = (t_300).wrapping_add(1u64);
}
t_303 = t_298;
t_305 = 0u64;
t_306 = (t_272.len() as u64);
'l_L_307: loop {
__nm_tick("strata.verification.lean.fixture_world");
if ((((t_305) >= (t_306)) as u8)) != 0 {
break 'l_L_307;
} else {
}
t_304 = t_272[__nm_ix(t_305)].clone();
{ let __v = t_304; __nm_push("strata.verification.lean.fixture_world", &mut t_303, __v); }
t_305 = (t_305).wrapping_add(1u64);
}
t_308 = t_303;
t_310 = 0u64;
t_311 = (t_264.len() as u64);
'l_L_312: loop {
__nm_tick("strata.verification.lean.fixture_world");
if ((((t_310) >= (t_311)) as u8)) != 0 {
break 'l_L_312;
} else {
}
t_309 = t_264[__nm_ix(t_310)].clone();
{ let __v = t_309; __nm_push("strata.verification.lean.fixture_world", &mut t_308, __v); }
t_310 = (t_310).wrapping_add(1u64);
}
t_313 = t_308;
t_315 = 0u64;
t_316 = (t_254.len() as u64);
'l_L_317: loop {
__nm_tick("strata.verification.lean.fixture_world");
if ((((t_315) >= (t_316)) as u8)) != 0 {
break 'l_L_317;
} else {
}
t_314 = t_254[__nm_ix(t_315)].clone();
{ let __v = t_314; __nm_push("strata.verification.lean.fixture_world", &mut t_313, __v); }
t_315 = (t_315).wrapping_add(1u64);
}
t_318 = t_313;
t_320 = 0u64;
t_321 = (t_251.len() as u64);
'l_L_322: loop {
__nm_tick("strata.verification.lean.fixture_world");
if ((((t_320) >= (t_321)) as u8)) != 0 {
break 'l_L_322;
} else {
}
t_319 = t_251[__nm_ix(t_320)].clone();
{ let __v = t_319; __nm_push("strata.verification.lean.fixture_world", &mut t_318, __v); }
t_320 = (t_320).wrapping_add(1u64);
}
t_323 = t_318;
t_325 = 0u64;
t_326 = (t_243.len() as u64);
'l_L_327: loop {
__nm_tick("strata.verification.lean.fixture_world");
if ((((t_325) >= (t_326)) as u8)) != 0 {
break 'l_L_327;
} else {
}
t_324 = t_243[__nm_ix(t_325)].clone();
{ let __v = t_324; __nm_push("strata.verification.lean.fixture_world", &mut t_323, __v); }
t_325 = (t_325).wrapping_add(1u64);
}
t_328 = t_323;
t_330 = 0u64;
t_331 = (t_237.len() as u64);
'l_L_332: loop {
__nm_tick("strata.verification.lean.fixture_world");
if ((((t_330) >= (t_331)) as u8)) != 0 {
break 'l_L_332;
} else {
}
t_329 = t_237[__nm_ix(t_330)].clone();
{ let __v = t_329; __nm_push("strata.verification.lean.fixture_world", &mut t_328, __v); }
t_330 = (t_330).wrapping_add(1u64);
}
t_333 = t_328;
t_335 = 0u64;
t_336 = (t_233.len() as u64);
'l_L_337: loop {
__nm_tick("strata.verification.lean.fixture_world");
if ((((t_335) >= (t_336)) as u8)) != 0 {
break 'l_L_337;
} else {
}
t_334 = t_233[__nm_ix(t_335)].clone();
{ let __v = t_334; __nm_push("strata.verification.lean.fixture_world", &mut t_333, __v); }
t_335 = (t_335).wrapping_add(1u64);
}
t_338 = t_333;
t_340 = 0u64;
t_341 = (t_225.len() as u64);
'l_L_342: loop {
__nm_tick("strata.verification.lean.fixture_world");
if ((((t_340) >= (t_341)) as u8)) != 0 {
break 'l_L_342;
} else {
}
t_339 = t_225[__nm_ix(t_340)].clone();
{ let __v = t_339; __nm_push("strata.verification.lean.fixture_world", &mut t_338, __v); }
t_340 = (t_340).wrapping_add(1u64);
}
t_343 = t_338;
t_345 = 0u64;
t_346 = (t_219.len() as u64);
'l_L_347: loop {
__nm_tick("strata.verification.lean.fixture_world");
if ((((t_345) >= (t_346)) as u8)) != 0 {
break 'l_L_347;
} else {
}
t_344 = t_219[__nm_ix(t_345)].clone();
{ let __v = t_344; __nm_push("strata.verification.lean.fixture_world", &mut t_343, __v); }
t_345 = (t_345).wrapping_add(1u64);
}
t_348 = t_343;
t_350 = 0u64;
t_351 = (t_98.len() as u64);
'l_L_352: loop {
__nm_tick("strata.verification.lean.fixture_world");
if ((((t_350) >= (t_351)) as u8)) != 0 {
break 'l_L_352;
} else {
}
t_349 = t_98[__nm_ix(t_350)].clone();
{ let __v = t_349; __nm_push("strata.verification.lean.fixture_world", &mut t_348, __v); }
t_350 = (t_350).wrapping_add(1u64);
}
t_353 = t_348;
t_355 = 0u64;
t_356 = (t_97.len() as u64);
'l_L_357: loop {
__nm_tick("strata.verification.lean.fixture_world");
if ((((t_355) >= (t_356)) as u8)) != 0 {
break 'l_L_357;
} else {
}
t_354 = t_97[__nm_ix(t_355)].clone();
{ let __v = t_354; __nm_push("strata.verification.lean.fixture_world", &mut t_353, __v); }
t_355 = (t_355).wrapping_add(1u64);
}
t_358 = t_353;
t_360 = 0u64;
t_361 = (r_76.len() as u64);
'l_L_362: loop {
__nm_tick("strata.verification.lean.fixture_world");
if ((((t_360) >= (t_361)) as u8)) != 0 {
break 'l_L_362;
} else {
}
t_359 = r_76[__nm_ix(t_360)].clone();
{ let __v = t_359; __nm_push("strata.verification.lean.fixture_world", &mut t_358, __v); }
t_360 = (t_360).wrapping_add(1u64);
}
x_363 = t_358;
t_364 = (&*(x_43.clone()))(x_56);
t_365 = k_strata_verification_lean_principal_76a2b6da(x_12);
t_366 = (&*(t_364))(t_365);
t_367 = k_strata_verification_lean_fixture_world_f5480239_k8542acc0();
t_368 = k_strata_verification_lean_fixture_world_f5480239_k93b85b36();
t_369 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C1(x_363, t_367, t_368)) };
x_370 = (&*(t_366))(t_369);
t_371 = (&*(x_43.clone()))(x_370);
t_372 = k_strata_verification_lean_principal_76a2b6da(x_12);
t_373 = (&*(t_371))(t_372);
t_374 = k_strata_verification_lean_fixture_world_f5480239_ka706499d();
t_378 = { (Arc::new(move |_a0: u64| -> Tstrata_types_SchemaChange { k_strata_verification_lean_fixture_world_f5480239_l_375(_a0) }) as Arc<dyn Fn(u64) -> Tstrata_types_SchemaChange>) };
t_379 = Arc::new(Vec::<Tstrata_types_SchemaChange>::new());
t_380 = 0u64;
t_381 = (t_374.len() as u64);
'l_L_382: loop {
__nm_tick("strata.verification.lean.fixture_world");
if ((((t_380) >= (t_381)) as u8)) != 0 {
break 'l_L_382;
} else {
}
{ let __v = (&*(t_378.clone()))(t_374[__nm_ix(t_380)].clone()); __nm_push("strata.verification.lean.fixture_world", &mut t_379, __v); }
t_380 = (t_380).wrapping_add(1u64);
}
t_383 = k_strata_verification_lean_fixture_world_f5480239_k8542acc0();
t_384 = k_strata_verification_lean_fixture_world_f5480239_k93b85b36();
t_385 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C1(t_379, t_383, t_384)) };
x_386 = (&*(t_373))(t_385);
t_387 = (&*(x_43.clone()))(x_386);
t_388 = k_strata_verification_lean_principal_76a2b6da(x_12);
t_389 = (&*(t_387))(t_388);
t_390 = (x_12).wrapping_add(1u64);
t_391 = k_strata_verification_lean_principal_id_757ee9eb(t_390);
t_392 = k_strata_verification_lean_fixture_world_f5480239_k8b4a57c0();
t_393 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C2(t_391, t_392)) };
x_394 = (&*(t_389))(t_393);
t_395 = (&*(x_43.clone()))(x_394);
t_396 = k_strata_verification_lean_principal_76a2b6da(x_12);
t_397 = (&*(t_395))(t_396);
t_398 = (x_12).wrapping_add(2u64);
t_399 = k_strata_verification_lean_principal_id_757ee9eb(t_398);
t_400 = k_strata_verification_lean_fixture_world_f5480239_kd853ba7b();
t_401 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C2(t_399, t_400)) };
x_402 = (&*(t_397))(t_401);
t_403 = (&*(x_43))(x_402);
t_404 = k_strata_verification_lean_principal_76a2b6da(x_12);
t_405 = (&*(t_403))(t_404);
t_406 = (x_12).wrapping_add(3u64);
t_407 = k_strata_verification_lean_principal_id_757ee9eb(t_406);
t_408 = k_strata_verification_lean_fixture_world_f5480239_kd853ba7b();
t_409 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C2(t_407, t_408)) };
x_410 = (&*(t_405))(t_409);
if (a0) != 0 {
t_411 = k_strata_verification_lean_set_fixture_led_d538cb8d_u(x_410.f_0, x_11);
r_412 = Tstd_Tuple2_6c8374cd { f_0: t_411, f_1: x_410.f_1 };
} else {
r_412 = x_410;
}
x_413 = r_412;
t_2 = x_413;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

fn k_strata_verification_lean_fixture_world_f5480239_k0896abb2__nm_init() -> Arc<Vec<Tstrata_types_Action>> {
let mut t_0: Arc<Vec<Tstrata_types_Action>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_Action>::new());
t_1 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C4) };
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k0896abb2() -> Arc<Vec<Tstrata_types_Action>> { __nm_konst(16063782469120848677u64, "k_strata_verification_lean_fixture_world_f5480239_k0896abb2", k_strata_verification_lean_fixture_world_f5480239_k0896abb2__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_k0bfff4d2__nm_init() -> Arc<Vec<u64>> {
let mut t_0: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<u64>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<u64>::new());
t_1 = { let mut __t = t_0; let __v = 1u64; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = 2u64; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
return { let mut __t = t_2; let __v = 3u64; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k0bfff4d2() -> Arc<Vec<u64>> { __nm_konst(14240724360119055752u64, "k_strata_verification_lean_fixture_world_f5480239_k0bfff4d2", k_strata_verification_lean_fixture_world_f5480239_k0bfff4d2__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_k0fb82d35__nm_init() -> Arc<Vec<Tstrata_types_FieldId>> {
return Arc::new(Vec::<Tstrata_types_FieldId>::new());
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k0fb82d35() -> Arc<Vec<Tstrata_types_FieldId>> { __nm_konst(1268175267659118659u64, "k_strata_verification_lean_fixture_world_f5480239_k0fb82d35", k_strata_verification_lean_fixture_world_f5480239_k0fb82d35__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_k1074f34c__nm_init() -> Tstrata_types_PolicyId {
return Tstrata_types_PolicyId { f_0: Arc::new(String::from("part_writers_own")) };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k1074f34c() -> Tstrata_types_PolicyId { __nm_konst(1683987905817983978u64, "k_strata_verification_lean_fixture_world_f5480239_k1074f34c", k_strata_verification_lean_fixture_world_f5480239_k1074f34c__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_k1351128c__nm_init() -> Tstrata_types_Resource {
return Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C3) };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k1351128c() -> Tstrata_types_Resource { __nm_konst(18383779698325941702u64, "k_strata_verification_lean_fixture_world_f5480239_k1351128c", k_strata_verification_lean_fixture_world_f5480239_k1351128c__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_k187ab627__nm_init() -> Arc<Vec<u64>> {
let mut t_0: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<u64>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<u64>::new());
t_1 = { let mut __t = t_0; let __v = 1u64; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = 2u64; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = 3u64; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_4 = { let mut __t = t_3; let __v = 4u64; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
return { let mut __t = t_4; let __v = 5u64; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k187ab627() -> Arc<Vec<u64>> { __nm_konst(17339933087124615842u64, "k_strata_verification_lean_fixture_world_f5480239_k187ab627", k_strata_verification_lean_fixture_world_f5480239_k187ab627__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_k1e50d2d5__nm_init() -> Arc<Vec<Tstrata_types_Action>> {
let mut t_0: Arc<Vec<Tstrata_types_Action>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_Action>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_Action>::new());
t_1 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_3 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C1) };
return { let mut __t = t_2; let __v = t_3; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k1e50d2d5() -> Arc<Vec<Tstrata_types_Action>> { __nm_konst(7543584144657089484u64, "k_strata_verification_lean_fixture_world_f5480239_k1e50d2d5", k_strata_verification_lean_fixture_world_f5480239_k1e50d2d5__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_k1fb6c7ea__nm_init() -> Arc<Vec<Tstrata_types_SchemaChange>> {
let mut t_0: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_2: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_3: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_5: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_6: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_7: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_SchemaChange>::new());
t_1 = Tstrata_types_RoleId { f_0: Arc::new(String::from("editor")) };
t_2 = Tstrata_types_RoleDef { f_0: t_1, f_1: Arc::new(String::from("editor")) };
t_3 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C6(t_2)) };
t_4 = { let mut __t = t_0; let __v = t_3; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_5 = Tstrata_types_RoleId { f_0: Arc::new(String::from("writer")) };
t_6 = Tstrata_types_RoleDef { f_0: t_5, f_1: Arc::new(String::from("writer")) };
t_7 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C6(t_6)) };
return { let mut __t = t_4; let __v = t_7; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k1fb6c7ea() -> Arc<Vec<Tstrata_types_SchemaChange>> { __nm_konst(15404655645801511297u64, "k_strata_verification_lean_fixture_world_f5480239_k1fb6c7ea", k_strata_verification_lean_fixture_world_f5480239_k1fb6c7ea__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_k20fe720c__nm_init() -> Arc<String> {
return Arc::new(String::from("Ticket"));
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k20fe720c() -> Arc<String> { __nm_konst(3293523104890095408u64, "k_strata_verification_lean_fixture_world_f5480239_k20fe720c", k_strata_verification_lean_fixture_world_f5480239_k20fe720c__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_k239e9de8__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_2: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
t_0 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C0) };
t_1 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_1, Arc::new(String::from("$created_by")))) };
t_3 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C5) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_0, t_2, t_3)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_4)) };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k239e9de8() -> Tstd_Option_28e54c83 { __nm_konst(9971911607207094643u64, "k_strata_verification_lean_fixture_world_f5480239_k239e9de8", k_strata_verification_lean_fixture_world_f5480239_k239e9de8__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_k243fc631__nm_init() -> Tstrata_types_Principal {
return Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k243fc631() -> Tstrata_types_Principal { __nm_konst(12414175520159108425u64, "k_strata_verification_lean_fixture_world_f5480239_k243fc631", k_strata_verification_lean_fixture_world_f5480239_k243fc631__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_k26d38648__nm_init() -> Arc<String> {
return Arc::new(String::from("t"));
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k26d38648() -> Arc<String> { __nm_konst(16107936294398711742u64, "k_strata_verification_lean_fixture_world_f5480239_k26d38648", k_strata_verification_lean_fixture_world_f5480239_k26d38648__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_k2a49f751__nm_init() -> Tstd_Option_5db7c0d0 {
return Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k2a49f751() -> Tstd_Option_5db7c0d0 { __nm_konst(10419507576106204396u64, "k_strata_verification_lean_fixture_world_f5480239_k2a49f751", k_strata_verification_lean_fixture_world_f5480239_k2a49f751__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_k317b37a3__nm_init() -> Arc<String> {
return Arc::new(String::from("Part"));
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k317b37a3() -> Arc<String> { __nm_konst(1706002742261161931u64, "k_strata_verification_lean_fixture_world_f5480239_k317b37a3", k_strata_verification_lean_fixture_world_f5480239_k317b37a3__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_k3732ec6a__nm_init() -> Arc<Vec<u64>> {
let mut t_0: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<u64>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<u64>::new());
t_1 = { let mut __t = t_0; let __v = 1u64; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = 2u64; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k3732ec6a() -> Arc<Vec<u64>> { __nm_konst(10826241803039288192u64, "k_strata_verification_lean_fixture_world_f5480239_k3732ec6a", k_strata_verification_lean_fixture_world_f5480239_k3732ec6a__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_k37c43049__nm_init() -> Tstd_Option_e029f5cd {
return Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k37c43049() -> Tstd_Option_e029f5cd { __nm_konst(5618320875703985957u64, "k_strata_verification_lean_fixture_world_f5480239_k37c43049", k_strata_verification_lean_fixture_world_f5480239_k37c43049__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_k3f8d1f0d__nm_init() -> Tstd_Option_b1f4c429 {
return Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k3f8d1f0d() -> Tstd_Option_b1f4c429 { __nm_konst(11310607482649771249u64, "k_strata_verification_lean_fixture_world_f5480239_k3f8d1f0d", k_strata_verification_lean_fixture_world_f5480239_k3f8d1f0d__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_k54be5d66__nm_init() -> Tstd_Option_28e54c83 {
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k54be5d66() -> Tstd_Option_28e54c83 { __nm_konst(15663530843843635295u64, "k_strata_verification_lean_fixture_world_f5480239_k54be5d66", k_strata_verification_lean_fixture_world_f5480239_k54be5d66__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_k5a46e542__nm_init() -> Tstrata_types_PolicyId {
return Tstrata_types_PolicyId { f_0: Arc::new(String::from("part_editors_all")) };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k5a46e542() -> Tstrata_types_PolicyId { __nm_konst(14157866423340149655u64, "k_strata_verification_lean_fixture_world_f5480239_k5a46e542", k_strata_verification_lean_fixture_world_f5480239_k5a46e542__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_k5befbd81__nm_init() -> Tstd_Option_a1cfebd0 {
return Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k5befbd81() -> Tstd_Option_a1cfebd0 { __nm_konst(15261679610886724818u64, "k_strata_verification_lean_fixture_world_f5480239_k5befbd81", k_strata_verification_lean_fixture_world_f5480239_k5befbd81__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_k62f93382__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k62f93382() -> Tstd_Option_ac72a09a { __nm_konst(14494718136206834734u64, "k_strata_verification_lean_fixture_world_f5480239_k62f93382", k_strata_verification_lean_fixture_world_f5480239_k62f93382__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_k6ee12985__nm_init() -> Tstrata_types_PolicyId {
return Tstrata_types_PolicyId { f_0: Arc::new(String::from("editors_manage_members")) };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k6ee12985() -> Tstrata_types_PolicyId { __nm_konst(642836311559512181u64, "k_strata_verification_lean_fixture_world_f5480239_k6ee12985", k_strata_verification_lean_fixture_world_f5480239_k6ee12985__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_k6f24f0a4__nm_init() -> Tstrata_types_PolicyId {
return Tstrata_types_PolicyId { f_0: Arc::new(String::from("writers_create")) };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k6f24f0a4() -> Tstrata_types_PolicyId { __nm_konst(9948361769425158562u64, "k_strata_verification_lean_fixture_world_f5480239_k6f24f0a4", k_strata_verification_lean_fixture_world_f5480239_k6f24f0a4__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_k6fa025e9__nm_init() -> Tstrata_types_PolicyId {
return Tstrata_types_PolicyId { f_0: Arc::new(String::from("public_creates_parts_anonymously")) };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k6fa025e9() -> Tstrata_types_PolicyId { __nm_konst(10323760815482554203u64, "k_strata_verification_lean_fixture_world_f5480239_k6fa025e9", k_strata_verification_lean_fixture_world_f5480239_k6fa025e9__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_k771ade45__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_2: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_5: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_7: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_8: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_9: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_10: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_11: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_12: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_13: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_14: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_Expr>::new());
t_1 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C0) };
t_2 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
t_3 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_2, Arc::new(String::from("$created_by")))) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C5) };
t_5 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_1, t_3, t_4)) };
t_6 = { let mut __t = t_0; let __v = t_5; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_7 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C3) };
t_8 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C2) };
t_9 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_8, Arc::new(String::from("f02")))) };
t_10 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2((5u64 as i64))) };
t_11 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_10)) };
t_12 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_7, t_9, t_11)) };
t_13 = { let mut __t = t_6; let __v = t_12; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_14 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C8(t_13)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_14)) };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k771ade45() -> Tstd_Option_28e54c83 { __nm_konst(17076663238608753719u64, "k_strata_verification_lean_fixture_world_f5480239_k771ade45", k_strata_verification_lean_fixture_world_f5480239_k771ade45__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_k7d9d5922__nm_init() -> Arc<Vec<Tstrata_types_Action>> {
let mut t_0: Arc<Vec<Tstrata_types_Action>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_Action>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_Action>> = Arc::new(Vec::new());
let mut t_5: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_types_Action>> = Arc::new(Vec::new());
let mut t_7: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_Action>::new());
t_1 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_3 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C1) };
t_4 = { let mut __t = t_2; let __v = t_3; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_5 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C2) };
t_6 = { let mut __t = t_4; let __v = t_5; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_7 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C3) };
return { let mut __t = t_6; let __v = t_7; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k7d9d5922() -> Arc<Vec<Tstrata_types_Action>> { __nm_konst(10309747665117441120u64, "k_strata_verification_lean_fixture_world_f5480239_k7d9d5922", k_strata_verification_lean_fixture_world_f5480239_k7d9d5922__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_k7e0c3aed__nm_init() -> Tstd_Tuple2_6c8374cd {
let mut t_0: Tstd_Map_5d3037b4 = Tstd_Map_5d3037b4::__nm_zero();
let mut t_1: Tstrata_kernel_world_World = Tstrata_kernel_world_World::__nm_zero();
let mut t_2: Arc<Vec<Tstd_Tuple2_8ea368e9>> = Arc::new(Vec::new());
t_0 = k_std_map_empty_3084ab9c();
t_1 = Tstrata_kernel_world_World { f_0: t_0 };
t_2 = Arc::new(Vec::<Tstd_Tuple2_8ea368e9>::new());
return Tstd_Tuple2_6c8374cd { f_0: t_1, f_1: t_2 };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k7e0c3aed() -> Tstd_Tuple2_6c8374cd { __nm_konst(15487950966315921290u64, "k_strata_verification_lean_fixture_world_f5480239_k7e0c3aed", k_strata_verification_lean_fixture_world_f5480239_k7e0c3aed__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_k83912288__nm_init() -> Tstrata_types_PolicyId {
return Tstrata_types_PolicyId { f_0: Arc::new(String::from("tickets_writers_create")) };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k83912288() -> Tstrata_types_PolicyId { __nm_konst(13794949429825262595u64, "k_strata_verification_lean_fixture_world_f5480239_k83912288", k_strata_verification_lean_fixture_world_f5480239_k83912288__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_k8542acc0__nm_init() -> Tstd_Option_5fb31810 {
return Tstd_Option_5fb31810 { v: Arc::new(__nm_Tstd_Option_5fb31810::C0) };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k8542acc0() -> Tstd_Option_5fb31810 { __nm_konst(18206334327618880908u64, "k_strata_verification_lean_fixture_world_f5480239_k8542acc0", k_strata_verification_lean_fixture_world_f5480239_k8542acc0__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_k86e940ba__nm_init() -> Arc<String> {
return Arc::new(String::from("fixture"));
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k86e940ba() -> Arc<String> { __nm_konst(2401181040150737389u64, "k_strata_verification_lean_fixture_world_f5480239_k86e940ba", k_strata_verification_lean_fixture_world_f5480239_k86e940ba__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_k8977e958__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_1: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
t_0 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C5) };
t_1 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C12(t_0)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_1)) };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k8977e958() -> Tstd_Option_28e54c83 { __nm_konst(11154131176130733139u64, "k_strata_verification_lean_fixture_world_f5480239_k8977e958", k_strata_verification_lean_fixture_world_f5480239_k8977e958__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_k8b4a57c0__nm_init() -> Tstrata_types_RoleId {
return Tstrata_types_RoleId { f_0: Arc::new(String::from("editor")) };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k8b4a57c0() -> Tstrata_types_RoleId { __nm_konst(6764690781387800952u64, "k_strata_verification_lean_fixture_world_f5480239_k8b4a57c0", k_strata_verification_lean_fixture_world_f5480239_k8b4a57c0__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_k93b85b36__nm_init() -> Tstrata_types_ExistingData {
return Tstrata_types_ExistingData { v: Arc::new(__nm_Tstrata_types_ExistingData::C0) };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k93b85b36() -> Tstrata_types_ExistingData { __nm_konst(6506094863839350377u64, "k_strata_verification_lean_fixture_world_f5480239_k93b85b36", k_strata_verification_lean_fixture_world_f5480239_k93b85b36__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_k999ec1d7__nm_init() -> Tstrata_types_PolicyId {
return Tstrata_types_PolicyId { f_0: Arc::new(String::from("tickets_writers_own")) };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_k999ec1d7() -> Tstrata_types_PolicyId { __nm_konst(9280503748954290208u64, "k_strata_verification_lean_fixture_world_f5480239_k999ec1d7", k_strata_verification_lean_fixture_world_f5480239_k999ec1d7__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_ka706499d__nm_init() -> Arc<Vec<u64>> {
let mut t_0: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<u64>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<u64>::new());
t_1 = { let mut __t = t_0; let __v = 11u64; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = 12u64; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_ka706499d() -> Arc<Vec<u64>> { __nm_konst(14332438121493571994u64, "k_strata_verification_lean_fixture_world_f5480239_ka706499d", k_strata_verification_lean_fixture_world_f5480239_ka706499d__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_kade9eff7__nm_init() -> Tstrata_types_PolicyId {
return Tstrata_types_PolicyId { f_0: Arc::new(String::from("editors_all")) };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_kade9eff7() -> Tstrata_types_PolicyId { __nm_konst(12894511085051463021u64, "k_strata_verification_lean_fixture_world_f5480239_kade9eff7", k_strata_verification_lean_fixture_world_f5480239_kade9eff7__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_kafc2e9a0__nm_init() -> Arc<Vec<Tstrata_types_SchemaChange>> {
return Arc::new(Vec::<Tstrata_types_SchemaChange>::new());
}

pub fn k_strata_verification_lean_fixture_world_f5480239_kafc2e9a0() -> Arc<Vec<Tstrata_types_SchemaChange>> { __nm_konst(9377182377455466995u64, "k_strata_verification_lean_fixture_world_f5480239_kafc2e9a0", k_strata_verification_lean_fixture_world_f5480239_kafc2e9a0__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_kb3933c78__nm_init() -> Tstrata_types_PolicyId {
return Tstrata_types_PolicyId { f_0: Arc::new(String::from("part_writers_create")) };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_kb3933c78() -> Tstrata_types_PolicyId { __nm_konst(15648799920795682282u64, "k_strata_verification_lean_fixture_world_f5480239_kb3933c78", k_strata_verification_lean_fixture_world_f5480239_kb3933c78__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_kc1e94e05__nm_init() -> Tstrata_types_PolicyId {
return Tstrata_types_PolicyId { f_0: Arc::new(String::from("tickets_editors_all")) };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_kc1e94e05() -> Tstrata_types_PolicyId { __nm_konst(5205914234847584947u64, "k_strata_verification_lean_fixture_world_f5480239_kc1e94e05", k_strata_verification_lean_fixture_world_f5480239_kc1e94e05__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_kc7d06a58__nm_init() -> Arc<Vec<u64>> {
let mut t_0: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<u64>> = Arc::new(Vec::new());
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

pub fn k_strata_verification_lean_fixture_world_f5480239_kc7d06a58() -> Arc<Vec<u64>> { __nm_konst(11757296673340679412u64, "k_strata_verification_lean_fixture_world_f5480239_kc7d06a58", k_strata_verification_lean_fixture_world_f5480239_kc7d06a58__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_kd853ba7b__nm_init() -> Tstrata_types_RoleId {
return Tstrata_types_RoleId { f_0: Arc::new(String::from("writer")) };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_kd853ba7b() -> Tstrata_types_RoleId { __nm_konst(17236091989000213161u64, "k_strata_verification_lean_fixture_world_f5480239_kd853ba7b", k_strata_verification_lean_fixture_world_f5480239_kd853ba7b__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_kd9471f78__nm_init() -> Tstrata_types_RoleId {
return Tstrata_types_RoleId { f_0: Arc::new(String::from("public")) };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_kd9471f78() -> Tstrata_types_RoleId { __nm_konst(7298521458784696274u64, "k_strata_verification_lean_fixture_world_f5480239_kd9471f78", k_strata_verification_lean_fixture_world_f5480239_kd9471f78__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_kdb4d1c97__nm_init() -> Tstrata_types_PolicyId {
return Tstrata_types_PolicyId { f_0: Arc::new(String::from("writers_own")) };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_kdb4d1c97() -> Tstrata_types_PolicyId { __nm_konst(14835690097302269935u64, "k_strata_verification_lean_fixture_world_f5480239_kdb4d1c97", k_strata_verification_lean_fixture_world_f5480239_kdb4d1c97__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_ke6efbd6b__nm_init() -> Arc<Vec<Tstrata_types_Action>> {
let mut t_0: Arc<Vec<Tstrata_types_Action>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_Action>::new());
t_1 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C1) };
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_ke6efbd6b() -> Arc<Vec<Tstrata_types_Action>> { __nm_konst(14279893051851786244u64, "k_strata_verification_lean_fixture_world_f5480239_ke6efbd6b", k_strata_verification_lean_fixture_world_f5480239_ke6efbd6b__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_keec7dab0__nm_init() -> Arc<String> {
return Arc::new(String::from("Profile"));
}

pub fn k_strata_verification_lean_fixture_world_f5480239_keec7dab0() -> Arc<String> { __nm_konst(14452578901150018324u64, "k_strata_verification_lean_fixture_world_f5480239_keec7dab0", k_strata_verification_lean_fixture_world_f5480239_keec7dab0__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_kf390ff83__nm_init() -> Arc<Vec<Tstrata_types_Action>> {
let mut t_0: Arc<Vec<Tstrata_types_Action>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_Action>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_Action>::new());
t_1 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C2) };
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
t_3 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C3) };
return { let mut __t = t_2; let __v = t_3; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_kf390ff83() -> Arc<Vec<Tstrata_types_Action>> { __nm_konst(17688362386552032403u64, "k_strata_verification_lean_fixture_world_f5480239_kf390ff83", k_strata_verification_lean_fixture_world_f5480239_kf390ff83__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_kf6ccf2df__nm_init() -> Arc<Vec<Tstrata_types_Permission>> {
return Arc::new(Vec::<Tstrata_types_Permission>::new());
}

pub fn k_strata_verification_lean_fixture_world_f5480239_kf6ccf2df() -> Arc<Vec<Tstrata_types_Permission>> { __nm_konst(15348685054783839861u64, "k_strata_verification_lean_fixture_world_f5480239_kf6ccf2df", k_strata_verification_lean_fixture_world_f5480239_kf6ccf2df__nm_init) }

fn k_strata_verification_lean_fixture_world_f5480239_kf98af08e__nm_init() -> Arc<String> {
return Arc::new(String::from("Item"));
}

pub fn k_strata_verification_lean_fixture_world_f5480239_kf98af08e() -> Arc<String> { __nm_konst(3143265939658115503u64, "k_strata_verification_lean_fixture_world_f5480239_kf98af08e", k_strata_verification_lean_fixture_world_f5480239_kf98af08e__nm_init) }

pub fn k_strata_verification_lean_fixture_world_f5480239_l_13(mut cp_42: Tstrata_types_TenantId, mut a0: Tstd_Tuple2_6c8374cd) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd>> {
return { let __c0 = a0; let __c1 = cp_42; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd> { k_strata_verification_lean_fixture_world_f5480239_l_14(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd>>) };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_l_14(mut cp_40: Tstd_Tuple2_6c8374cd, mut cp_41: Tstrata_types_TenantId, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd> {
return { let __c0 = cp_40; let __c1 = cp_41; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_Intent| -> Tstd_Tuple2_6c8374cd { k_strata_verification_lean_fixture_world_f5480239_l_15(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd>) };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_l_15(mut cp_16: Tstd_Tuple2_6c8374cd, mut cp_20: Tstrata_types_TenantId, mut cp_21: Tstrata_types_Principal, mut a0: Tstrata_types_Intent) -> Tstd_Tuple2_6c8374cd {
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut x_19: Big = Big::default();
let mut t_22: Tstd_Option_a1cfebd0 = Tstd_Option_a1cfebd0::__nm_zero();
let mut t_23: i64 = 0i64;
let mut t_24: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_27: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_28: Tstd_Option_5db7c0d0 = Tstd_Option_5db7c0d0::__nm_zero();
let mut t_29: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_30: Tstd_Option_b1f4c429 = Tstd_Option_b1f4c429::__nm_zero();
let mut x_31: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut x_32: Tstrata_types_Result_d1e0ddb8 = Tstrata_types_Result_d1e0ddb8::__nm_zero();
let mut v_33: Tstd_Tuple2_f320c89e = Tstd_Tuple2_f320c89e::__nm_zero();
let mut v_34: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_35: Tstrata_kernel_world_World = Tstrata_kernel_world_World::__nm_zero();
let mut r_36: Tstrata_kernel_world_World = Tstrata_kernel_world_World::__nm_zero();
let mut x_37: Tstrata_kernel_world_World = Tstrata_kernel_world_World::__nm_zero();
let mut t_38: Tstd_Tuple2_8ea368e9 = Tstd_Tuple2_8ea368e9::__nm_zero();
let mut t_39: Arc<Vec<Tstd_Tuple2_8ea368e9>> = Arc::new(Vec::new());
t_17 = __nm_bofu((((cp_16.f_1.len() as u64)) as u128));
t_18 = Big::S(1i64);
x_19 = __nm_badd(t_17, t_18);
t_22 = k_strata_verification_lean_fixture_world_f5480239_k5befbd81();
if (((__nm_blt(x_19.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_19.clone())))) != 0 {
__nm_fail("strata.verification.lean.fixture_world", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_23 = ((__nm_btos(x_19)) as i64);
t_24 = Tstrata_types_Timestamp { f_0: t_23 };
t_25 = k_strata_verification_lean_fixture_world_f5480239_k86e940ba();
t_26 = k_strata_verification_lean_fixture_world_f5480239_k62f93382();
t_27 = k_strata_verification_lean_fixture_world_f5480239_k62f93382();
t_28 = k_strata_verification_lean_fixture_world_f5480239_k2a49f751();
t_29 = k_strata_verification_lean_fixture_world_f5480239_k37c43049();
t_30 = k_strata_verification_lean_fixture_world_f5480239_k3f8d1f0d();
x_31 = Tstrata_types_Context { f_0: cp_20, f_1: cp_21, f_2: t_22, f_3: t_24, f_4: t_25, f_5: t_26, f_6: t_27, f_7: t_28, f_8: t_29, f_9: t_30 };
x_32 = k_strata_kernel_world_World_step_40a55319_u(cp_16.f_0, a0.clone(), x_31.clone());
{ let __nm_s = x_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d1e0ddb8::C0(__f0) => {
v_33 = __f0;
r_36 = v_33.f_0;
}
__nm_Tstrata_types_Result_d1e0ddb8::C1(__f0) => {
v_34 = __f0;
__nm_fail("strata.verification.lean.fixture_world", &*{Arc::new(String::from("the fixture world installs"))});
r_36 = r_35;
}
_ => {
__nm_trap();
}
}
}
x_37 = r_36;
t_38 = Tstd_Tuple2_8ea368e9 { f_0: x_31, f_1: a0 };
t_39 = { let mut __t = cp_16.f_1; let __v = t_38; __nm_push("strata.verification.lean.fixture_world", &mut __t, __v); __t };
return Tstd_Tuple2_6c8374cd { f_0: x_37, f_1: t_39 };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_l_221(mut a0: u64) -> Tstrata_types_SchemaChange {
let mut t_222: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_223: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
t_222 = k_strata_verification_lean_profile_a6b643de(0u8);
t_223 = k_strata_verification_lean_profile_field_d_1a9184fb(a0);
return Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C1(t_222, t_223)) };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_l_239(mut a0: u64) -> Tstrata_types_SchemaChange {
let mut t_240: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_241: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
t_240 = k_strata_verification_lean_ticket_7ef6042d(0u8);
t_241 = k_strata_verification_lean_ticket_field_de_07e92ab4(a0);
return Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C1(t_240, t_241)) };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_l_260(mut a0: u64) -> Tstrata_types_SchemaChange {
let mut t_261: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_262: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
t_261 = k_strata_verification_lean_part_4e1f474d(0u8);
t_262 = k_strata_verification_lean_part_field_def_ac945529(a0);
return Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C1(t_261, t_262)) };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_l_274(mut a0: u64) -> Tstrata_types_SchemaChange {
let mut t_275: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_276: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
t_275 = k_strata_verification_lean_item_b13d8266(0u8);
t_276 = k_strata_verification_lean_field_def_0dfa2c22_u(a0, 0u8);
return Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C1(t_275, t_276)) };
}

pub fn k_strata_verification_lean_fixture_world_f5480239_l_375(mut a0: u64) -> Tstrata_types_SchemaChange {
let mut t_376: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_377: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
t_376 = k_strata_verification_lean_item_b13d8266(0u8);
t_377 = k_strata_verification_lean_field_def_0dfa2c22_u(a0, 0u8);
return Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C1(t_376, t_377)) };
}

pub fn k_strata_verification_lean_hand_written_ddfe6153(mut a0: Arc<String>) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: u8 = 0u8;
let mut t_2: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut x_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: u8 = 0u8;
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: u64 = 0u64;
let mut r_17: Arc<String> = Arc::new(String::new());
let mut r_18: Arc<String> = Arc::new(String::new());
t_0 = k_strata_verification_lean_hand_written_ddfe6153_k403f9181();
t_1 = k_std_str_starts_with_27c40306_u(a0.clone(), t_0);
if (t_1) != 0 {
r_18 = a0;
} else {
t_2 = k_strata_verification_lean_hand_written_ddfe6153_kb40e8c5d();
t_3 = k_std_unicode_encode_7dd1ca56(t_2);
t_4 = k_strata_verification_lean_hand_written_ddfe6153_k403f9181();
t_5 = __nm_cat(t_3, &*{t_4});
x_6 = k_std_str_find_f01bda8b_u(a0.clone(), t_5);
t_7 = Big::S(0i64);
t_8 = __nm_blt(x_6.clone(), t_7);
if (t_8) != 0 {
r_17 = k_strata_verification_lean_hand_written_ddfe6153_k03d27a61();
} else {
t_9 = Big::S(1i64);
t_10 = __nm_badd(x_6.clone(), t_9);
t_11 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_12 = Big::S(1i64);
t_13 = __nm_badd(x_6, t_12);
t_14 = __nm_bsub(t_11, t_13);
t_15 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_10.clone(), Big::S(0i64))) | (((__nm_blt(t_14.clone(), Big::S(0i64))) | (((__nm_blt(t_15.clone(), t_10.clone())) | (__nm_blt(__nm_bsub(t_15.clone(), t_10.clone()), t_14.clone())))))))) != 0 {
__nm_fail("strata.verification.lean.hand_written", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_16 = (((__nm_btos(t_10.clone())) as u64)).wrapping_add(((__nm_btos(t_14.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_10.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_16)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean.hand_written", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
r_17 = __nm_sslice(&*{a0}, ((__nm_btos(t_10)) as u64), ((__nm_btos(t_14)) as u64));
}
r_18 = r_17;
}
return r_18;
}

fn k_strata_verification_lean_hand_written_ddfe6153_k03d27a61__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_verification_lean_hand_written_ddfe6153_k03d27a61() -> Arc<String> { __nm_konst(15943899202388780862u64, "k_strata_verification_lean_hand_written_ddfe6153_k03d27a61", k_strata_verification_lean_hand_written_ddfe6153_k03d27a61__nm_init) }

fn k_strata_verification_lean_hand_written_ddfe6153_k403f9181__nm_init() -> Arc<String> {
return Arc::new(String::from("scenario h-"));
}

pub fn k_strata_verification_lean_hand_written_ddfe6153_k403f9181() -> Arc<String> { __nm_konst(5045571070488599490u64, "k_strata_verification_lean_hand_written_ddfe6153_k403f9181", k_strata_verification_lean_hand_written_ddfe6153_k403f9181__nm_init) }

fn k_strata_verification_lean_hand_written_ddfe6153_kb40e8c5d__nm_init() -> Arc<Vec<Big>> {
let mut t_0: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_1: Big = Big::default();
t_0 = Arc::new(Vec::<Big>::new());
t_1 = Big::S(10i64);
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.verification.lean.hand_written", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_hand_written_ddfe6153_kb40e8c5d() -> Arc<Vec<Big>> { __nm_konst(13676089097811468851u64, "k_strata_verification_lean_hand_written_ddfe6153_kb40e8c5d", k_strata_verification_lean_hand_written_ddfe6153_kb40e8c5d__nm_init) }

pub fn k_strata_verification_lean_item_b13d8266(mut a0: u8) -> Tstrata_types_ObjectTypeId {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Tstrata_types_Result_7a93bc8b = Tstrata_types_Result_7a93bc8b::__nm_zero();
let mut v_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_3: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
t_0 = k_strata_verification_lean_item_b13d8266_k3b8462a6();
t_1 = k_strata_kernel_model_ObjectTypeId_new_a0bd6147(t_0);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_7a93bc8b::C0(__f0) => {
v_2 = __f0;
r_5 = v_2;
}
__nm_Tstrata_types_Result_7a93bc8b::C1(__f0) => {
v_3 = __f0;
__nm_fail("strata.verification.lean.item", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_5 = r_4;
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_verification_lean_item_b13d8266_k3b8462a6__nm_init() -> Arc<String> {
return Arc::new(String::from("item"));
}

pub fn k_strata_verification_lean_item_b13d8266_k3b8462a6() -> Arc<String> { __nm_konst(11282799906711808085u64, "k_strata_verification_lean_item_b13d8266_k3b8462a6", k_strata_verification_lean_item_b13d8266_k3b8462a6__nm_init) }

pub fn k_strata_verification_lean_item_constraint_644a3ded(mut a0: u8) -> Arc<Vec<Tstrata_types_SchemaChange>> {
let mut t_0: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_types_Result_5163a08d = Tstrata_types_Result_5163a08d::__nm_zero();
let mut v_4: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_5: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_6: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut r_7: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_8: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_11: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_12: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Tstrata_types_Result_5163a08d = Tstrata_types_Result_5163a08d::__nm_zero();
let mut v_16: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_17: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_18: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut r_19: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_20: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_23: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
t_0 = k_strata_verification_lean_item_constraint_644a3ded_k367d9868();
t_1 = k_strata_verification_lean_item_b13d8266(0u8);
t_2 = k_strata_verification_lean_item_constraint_644a3ded_k3edad190();
t_3 = k_strata_kernel_model_ConstraintId_new_f3b1e0fa(t_2);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5163a08d::C0(__f0) => {
v_4 = __f0;
r_7 = v_4;
}
__nm_Tstrata_types_Result_5163a08d::C1(__f0) => {
v_5 = __f0;
__nm_fail("strata.verification.lean.item_constraints", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_7 = r_6;
}
_ => {
__nm_trap();
}
}
}
t_8 = k_strata_verification_lean_item_constraint_644a3ded_k394fa750();
t_9 = k_strata_verification_lean_item_constraint_644a3ded_k9bd87da9();
t_10 = Tstrata_types_ConstraintDef { f_0: r_7, f_1: t_8, f_2: t_9 };
t_11 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C4(t_1, t_10)) };
t_12 = { let mut __t = t_0; let __v = t_11; __nm_push("strata.verification.lean.item_constraints", &mut __t, __v); __t };
t_13 = k_strata_verification_lean_item_b13d8266(0u8);
t_14 = k_strata_verification_lean_item_constraint_644a3ded_k963723ea();
t_15 = k_strata_kernel_model_ConstraintId_new_f3b1e0fa(t_14);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5163a08d::C0(__f0) => {
v_16 = __f0;
r_19 = v_16;
}
__nm_Tstrata_types_Result_5163a08d::C1(__f0) => {
v_17 = __f0;
__nm_fail("strata.verification.lean.item_constraints", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_19 = r_18;
}
_ => {
__nm_trap();
}
}
}
t_20 = k_strata_verification_lean_item_constraint_644a3ded_k4fea1f03();
t_21 = k_strata_verification_lean_item_constraint_644a3ded_k12b005de();
t_22 = Tstrata_types_ConstraintDef { f_0: r_19, f_1: t_20, f_2: t_21 };
t_23 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C4(t_13, t_22)) };
return { let mut __t = t_12; let __v = t_23; __nm_push("strata.verification.lean.item_constraints", &mut __t, __v); __t };
}

fn k_strata_verification_lean_item_constraint_644a3ded_k12b005de__nm_init() -> Arc<String> {
return Arc::new(String::from("the name is forbidden"));
}

pub fn k_strata_verification_lean_item_constraint_644a3ded_k12b005de() -> Arc<String> { __nm_konst(9015562975984042986u64, "k_strata_verification_lean_item_constraint_644a3ded_k12b005de", k_strata_verification_lean_item_constraint_644a3ded_k12b005de__nm_init) }

fn k_strata_verification_lean_item_constraint_644a3ded_k367d9868__nm_init() -> Arc<Vec<Tstrata_types_SchemaChange>> {
return Arc::new(Vec::<Tstrata_types_SchemaChange>::new());
}

pub fn k_strata_verification_lean_item_constraint_644a3ded_k367d9868() -> Arc<Vec<Tstrata_types_SchemaChange>> { __nm_konst(8953884472030530949u64, "k_strata_verification_lean_item_constraint_644a3ded_k367d9868", k_strata_verification_lean_item_constraint_644a3ded_k367d9868__nm_init) }

fn k_strata_verification_lean_item_constraint_644a3ded_k394fa750__nm_init() -> Tstrata_types_Expr {
let mut t_0: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_2: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_5: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_6: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_7: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_8: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_9: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_10: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_11: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_types_Expr>::new());
t_1 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_1, Arc::new(String::from("f02")))) };
t_3 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C12(t_2)) };
t_4 = { let mut __t = t_0; let __v = t_3; __nm_push("strata.verification.lean.item_constraints", &mut __t, __v); __t };
t_5 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C5) };
t_6 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
t_7 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_6, Arc::new(String::from("f02")))) };
t_8 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2((0u64 as i64))) };
t_9 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_8)) };
t_10 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_5, t_7, t_9)) };
t_11 = { let mut __t = t_4; let __v = t_10; __nm_push("strata.verification.lean.item_constraints", &mut __t, __v); __t };
return Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C9(t_11)) };
}

pub fn k_strata_verification_lean_item_constraint_644a3ded_k394fa750() -> Tstrata_types_Expr { __nm_konst(12716899405826340312u64, "k_strata_verification_lean_item_constraint_644a3ded_k394fa750", k_strata_verification_lean_item_constraint_644a3ded_k394fa750__nm_init) }

fn k_strata_verification_lean_item_constraint_644a3ded_k3edad190__nm_init() -> Arc<String> {
return Arc::new(String::from("c1"));
}

pub fn k_strata_verification_lean_item_constraint_644a3ded_k3edad190() -> Arc<String> { __nm_konst(3804155477185170933u64, "k_strata_verification_lean_item_constraint_644a3ded_k3edad190", k_strata_verification_lean_item_constraint_644a3ded_k3edad190__nm_init) }

fn k_strata_verification_lean_item_constraint_644a3ded_k4fea1f03__nm_init() -> Tstrata_types_Expr {
let mut t_0: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_2: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_3: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
t_0 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C1) };
t_1 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_1, Arc::new(String::from("f01")))) };
t_3 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::new(String::from("forbidden")))) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_3)) };
return Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_0, t_2, t_4)) };
}

pub fn k_strata_verification_lean_item_constraint_644a3ded_k4fea1f03() -> Tstrata_types_Expr { __nm_konst(5407680114410263015u64, "k_strata_verification_lean_item_constraint_644a3ded_k4fea1f03", k_strata_verification_lean_item_constraint_644a3ded_k4fea1f03__nm_init) }

fn k_strata_verification_lean_item_constraint_644a3ded_k963723ea__nm_init() -> Arc<String> {
return Arc::new(String::from("c2"));
}

pub fn k_strata_verification_lean_item_constraint_644a3ded_k963723ea() -> Arc<String> { __nm_konst(3572753241803322401u64, "k_strata_verification_lean_item_constraint_644a3ded_k963723ea", k_strata_verification_lean_item_constraint_644a3ded_k963723ea__nm_init) }

fn k_strata_verification_lean_item_constraint_644a3ded_k9bd87da9__nm_init() -> Arc<String> {
return Arc::new(String::from("a value is negative"));
}

pub fn k_strata_verification_lean_item_constraint_644a3ded_k9bd87da9() -> Arc<String> { __nm_konst(2959145055847759607u64, "k_strata_verification_lean_item_constraint_644a3ded_k9bd87da9", k_strata_verification_lean_item_constraint_644a3ded_k9bd87da9__nm_init) }

pub fn k_strata_verification_lean_item_default_38cdd556(mut a0: u64) -> Tstd_Option_28e54c83 {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut r_2: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut r_3: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
t_0 = (((a0) == (6u64)) as u8);
if (t_0) != 0 {
r_3 = k_strata_verification_lean_item_default_38cdd556_kf1ace13c();
} else {
t_1 = (((a0) == (9u64)) as u8);
if (t_1) != 0 {
r_2 = k_strata_verification_lean_item_default_38cdd556_kcf105c67();
} else {
r_2 = k_strata_verification_lean_item_default_38cdd556_k5f930a49();
}
r_3 = r_2;
}
return r_3;
}

fn k_strata_verification_lean_item_default_38cdd556_k5f930a49__nm_init() -> Tstd_Option_28e54c83 {
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
}

pub fn k_strata_verification_lean_item_default_38cdd556_k5f930a49() -> Tstd_Option_28e54c83 { __nm_konst(14821541993956240568u64, "k_strata_verification_lean_item_default_38cdd556_k5f930a49", k_strata_verification_lean_item_default_38cdd556_k5f930a49__nm_init) }

fn k_strata_verification_lean_item_default_38cdd556_kcf105c67__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
t_0 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C5) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_0)) };
}

pub fn k_strata_verification_lean_item_default_38cdd556_kcf105c67() -> Tstd_Option_28e54c83 { __nm_konst(18029575910140114278u64, "k_strata_verification_lean_item_default_38cdd556_kcf105c67", k_strata_verification_lean_item_default_38cdd556_kcf105c67__nm_init) }

fn k_strata_verification_lean_item_default_38cdd556_kf1ace13c__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_1: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2((7u64 as i64))) };
t_1 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_0)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_1)) };
}

pub fn k_strata_verification_lean_item_default_38cdd556_kf1ace13c() -> Tstd_Option_28e54c83 { __nm_konst(1311113210716543736u64, "k_strata_verification_lean_item_default_38cdd556_kf1ace13c", k_strata_verification_lean_item_default_38cdd556_kf1ace13c__nm_init) }

pub fn k_strata_verification_lean_item_read_d576ef0b(mut a0: u64) -> Tstd_Option_28e54c83 {
let mut t_0: u8 = 0u8;
let mut r_1: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
t_0 = (((a0) == (10u64)) as u8);
if (t_0) != 0 {
r_1 = k_strata_verification_lean_item_read_d576ef0b_k2b1df333();
} else {
r_1 = k_strata_verification_lean_item_read_d576ef0b_k3032ad88();
}
return r_1;
}

fn k_strata_verification_lean_item_read_d576ef0b_k2b1df333__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_2: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_3: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_5: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
t_0 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C0) };
t_1 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_1, Arc::new(String::from("f03")))) };
t_3 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(1u8)) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_3)) };
t_5 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_0, t_2, t_4)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_5)) };
}

pub fn k_strata_verification_lean_item_read_d576ef0b_k2b1df333() -> Tstd_Option_28e54c83 { __nm_konst(12103755656981354046u64, "k_strata_verification_lean_item_read_d576ef0b_k2b1df333", k_strata_verification_lean_item_read_d576ef0b_k2b1df333__nm_init) }

fn k_strata_verification_lean_item_read_d576ef0b_k3032ad88__nm_init() -> Tstd_Option_28e54c83 {
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
}

pub fn k_strata_verification_lean_item_read_d576ef0b_k3032ad88() -> Tstd_Option_28e54c83 { __nm_konst(5266797675539321865u64, "k_strata_verification_lean_item_read_d576ef0b_k3032ad88", k_strata_verification_lean_item_read_d576ef0b_k3032ad88__nm_init) }

pub fn k_strata_verification_lean_ledger_pool_2edab92a(mut a0: u64) -> Tstrata_types_LedgerPoolName {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Big = Big::default();
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
t_0 = k_strata_verification_lean_ledger_pool_2edab92a_k9c1e177d();
t_1 = __nm_bofu(((a0) as u128));
t_2 = __nm_bdec(t_1);
t_3 = __nm_cat(t_0, &*{t_2});
return Tstrata_types_LedgerPoolName { f_0: t_3 };
}

fn k_strata_verification_lean_ledger_pool_2edab92a_k9c1e177d__nm_init() -> Arc<String> {
return Arc::new(String::from("pool"));
}

pub fn k_strata_verification_lean_ledger_pool_2edab92a_k9c1e177d() -> Arc<String> { __nm_konst(13082392348749001917u64, "k_strata_verification_lean_ledger_pool_2edab92a_k9c1e177d", k_strata_verification_lean_ledger_pool_2edab92a_k9c1e177d__nm_init) }

pub fn k_strata_verification_lean_ledger_unit_952fc23c(mut a0: u64) -> Tstrata_types_LedgerUnit {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Big = Big::default();
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
t_0 = k_strata_verification_lean_ledger_unit_952fc23c_kb181e74b();
t_1 = __nm_bofu(((a0) as u128));
t_2 = __nm_bdec(t_1);
t_3 = __nm_cat(t_0, &*{t_2});
return Tstrata_types_LedgerUnit { f_0: t_3 };
}

fn k_strata_verification_lean_ledger_unit_952fc23c_kb181e74b__nm_init() -> Arc<String> {
return Arc::new(String::from("u"));
}

pub fn k_strata_verification_lean_ledger_unit_952fc23c_kb181e74b() -> Arc<String> { __nm_konst(8744999721378182501u64, "k_strata_verification_lean_ledger_unit_952fc23c_kb181e74b", k_strata_verification_lean_ledger_unit_952fc23c_kb181e74b__nm_init) }

pub fn k_strata_verification_lean_numbered_segmen_7b377766_u(mut a0: Big, mut a1: Tstrata_types_TenantId, mut a2: Big) -> Tstrata_types_SegmentId {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Tstrata_types_SegmentKey = Tstrata_types_SegmentKey::__nm_zero();
let mut x_8: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_9: u64 = 0u64;
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: u64 = 0u64;
let mut t_13: u8 = 0u8;
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut r_16: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut tcp_a0: Big = Big::default();
let mut tcp_a1: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut tcp_a2: Big = Big::default();
'l_tail: loop {
__nm_tick("strata.verification.lean.numbered_segment_ids/loop0");
t_0 = k_strata_verification_lean_numbered_segmen_7b377766_u_k8759d0a8();
t_1 = __nm_bdec(a0.clone());
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_verification_lean_numbered_segmen_7b377766_u_kc90fe8ac();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_bdec(a2.clone());
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = Tstrata_types_SegmentKey { f_0: t_6 };
x_8 = k_strata_kernel_segments_derive_segment_id_5a47b808_u(a1.clone(), t_7);
t_9 = k_strata_verification_lean_segment_slot_13cefc47(x_8.clone());
t_10 = Big::S(1i64);
t_11 = __nm_bsub(a0.clone(), t_10);
if (((__nm_blt(t_11.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_11.clone())))) != 0 {
__nm_fail("strata.verification.lean.numbered_segment_ids/loop0", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_12 = ((__nm_btos(t_11)) as u64);
t_13 = (((t_9) == (t_12)) as u8);
if (t_13) != 0 {
r_16 = x_8;
} else {
t_14 = Big::S(1i64);
t_15 = __nm_badd(a2, t_14);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_15;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
return r_16;
}
}

fn k_strata_verification_lean_numbered_segmen_7b377766_u_k8759d0a8__nm_init() -> Arc<String> {
return Arc::new(String::from("harness-seg-"));
}

pub fn k_strata_verification_lean_numbered_segmen_7b377766_u_k8759d0a8() -> Arc<String> { __nm_konst(16753205712013249719u64, "k_strata_verification_lean_numbered_segmen_7b377766_u_k8759d0a8", k_strata_verification_lean_numbered_segmen_7b377766_u_k8759d0a8__nm_init) }

fn k_strata_verification_lean_numbered_segmen_7b377766_u_kc90fe8ac__nm_init() -> Arc<String> {
return Arc::new(String::from("-"));
}

pub fn k_strata_verification_lean_numbered_segmen_7b377766_u_kc90fe8ac() -> Arc<String> { __nm_konst(4478467435201463070u64, "k_strata_verification_lean_numbered_segmen_7b377766_u_kc90fe8ac", k_strata_verification_lean_numbered_segmen_7b377766_u_kc90fe8ac__nm_init) }

pub fn k_strata_verification_lean_numbered_segmen_dce74a26(mut a0: Tstrata_types_TenantId) -> Arc<Vec<Tstrata_types_SegmentId>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_6: Arc<dyn Fn(Big) -> Tstrata_types_SegmentId> = (Arc::new(|_p0: Big| -> Tstrata_types_SegmentId { __nm_trap() }) as Arc<dyn Fn(Big) -> Tstrata_types_SegmentId>);
let mut t_7: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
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
let mut t_5: Big = Big::default();
t_5 = Big::S(0i64);
return k_strata_verification_lean_numbered_segmen_7b377766_u(a0, cp_4, t_5);
}

pub fn k_strata_verification_lean_operation_def_e2e659b2_u(mut a0: Arc<String>, mut a1: Arc<Vec<Tstrata_types_TenantOperationInput>>, mut a2: Tstrata_types_TenantOperationInvokers, mut a3: Tstd_Option_36a743c9, mut a4: Arc<Vec<Tstrata_types_TenantOperationCondition>>, mut a5: Arc<Vec<Tstrata_types_TenantOperationStep>>) -> Tstrata_types_SchemaChange {
let mut t_0: Tstrata_types_Result_865db7f6 = Tstrata_types_Result_865db7f6::__nm_zero();
let mut v_1: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_2: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_3: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut r_4: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_5: Tstd_Option_f2a84d40 = Tstd_Option_f2a84d40::__nm_zero();
let mut t_6: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
t_0 = k_strata_kernel_model_TenantOperationId_ne_9495c60e(a0.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_865db7f6::C0(__f0) => {
v_1 = __f0;
r_4 = v_1;
}
__nm_Tstrata_types_Result_865db7f6::C1(__f0) => {
v_2 = __f0;
__nm_fail("strata.verification.lean.operation_def", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_4 = r_3;
}
_ => {
__nm_trap();
}
}
}
t_5 = k_strata_verification_lean_operation_def_e2e659b2_u_kfd11fe2b();
t_6 = Tstrata_types_TenantOperationDef { f_0: r_4, f_1: a0, f_2: a1, f_3: a2, f_4: a3, f_5: a4, f_6: a5, f_7: t_5 };
return Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C20(t_6)) };
}

fn k_strata_verification_lean_operation_def_e2e659b2_u_kfd11fe2b__nm_init() -> Tstd_Option_f2a84d40 {
return Tstd_Option_f2a84d40 { v: Arc::new(__nm_Tstd_Option_f2a84d40::C0) };
}

pub fn k_strata_verification_lean_operation_def_e2e659b2_u_kfd11fe2b() -> Tstd_Option_f2a84d40 { __nm_konst(1338139510440474541u64, "k_strata_verification_lean_operation_def_e2e659b2_u_kfd11fe2b", k_strata_verification_lean_operation_def_e2e659b2_u_kfd11fe2b__nm_init) }

pub fn k_strata_verification_lean_operation_input_9e9e9466_u(mut a0: Arc<String>, mut a1: Tstrata_types_FieldType, mut a2: u8) -> Tstrata_types_TenantOperationInput {
let mut t_0: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = k_strata_verification_lean_operation_input_9e9e9466_u_kdc9d661e();
return Tstrata_types_TenantOperationInput { f_0: a0, f_1: a1, f_2: a2, f_3: t_0 };
}

fn k_strata_verification_lean_operation_input_9e9e9466_u_kdc9d661e__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_verification_lean_operation_input_9e9e9466_u_kdc9d661e() -> Tstd_Option_ac72a09a { __nm_konst(3093152811799675638u64, "k_strata_verification_lean_operation_input_9e9e9466_u_kdc9d661e", k_strata_verification_lean_operation_input_9e9e9466_u_kdc9d661e__nm_init) }

pub fn k_strata_verification_lean_outcome_lines_1b0bc1d1(mut a0: Arc<String>) -> Arc<String> {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut x_2: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_3: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut t_4: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_9: Big = Big::default();
let mut t_10: u8 = 0u8;
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: u64 = 0u64;
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut r_21: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut x_22: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut t_23: Big = Big::default();
let mut t_24: Big = Big::default();
let mut t_25: u64 = 0u64;
let mut t_26: Arc<String> = Arc::new(String::new());
let mut x_27: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_28: Big = Big::default();
let mut t_29: Big = Big::default();
let mut t_30: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_31: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_32: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_33: Big = Big::default();
let mut t_34: u64 = 0u64;
let mut t_35: u64 = 0u64;
let mut t_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut t_39: u8 = 0u8;
let mut t_40: Big = Big::default();
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: u8 = 0u8;
let mut t_44: Big = Big::default();
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Big = Big::default();
let mut t_47: Big = Big::default();
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Big = Big::default();
let mut t_50: Big = Big::default();
let mut t_51: Big = Big::default();
let mut t_52: Big = Big::default();
let mut t_53: u64 = 0u64;
let mut t_54: Big = Big::default();
let mut r_55: Arc<String> = Arc::new(String::new());
let mut t_56: Big = Big::default();
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: u8 = 0u8;
let mut t_60: Big = Big::default();
let mut t_61: Arc<String> = Arc::new(String::new());
let mut r_62: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_63: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_64: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_65: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_66: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: u64 = 0u64;
let mut t_69: u64 = 0u64;
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: u8 = 0u8;
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: u8 = 0u8;
let mut t_75: u8 = 0u8;
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: u8 = 0u8;
let mut t_78: u8 = 0u8;
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: u8 = 0u8;
let mut t_81: u8 = 0u8;
let mut r_82: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: u64 = 0u64;
let mut t_87: u64 = 0u64;
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Arc<String> = Arc::new(String::new());
let mut x_91: Arc<String> = Arc::new(String::new());
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: u8 = 0u8;
let mut t_94: Big = Big::default();
let mut t_95: Big = Big::default();
let mut t_96: Big = Big::default();
let mut t_97: Big = Big::default();
let mut t_98: Big = Big::default();
let mut t_99: u64 = 0u64;
let mut r_100: Arc<String> = Arc::new(String::new());
let mut t_101: Arc<String> = Arc::new(String::new());
x_0 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_1 = Big::S(0i64);
x_2 = k_std_array_range_b5e8a0dd_u(t_1, x_0.clone());
t_3 = k_strata_verification_lean_outcome_lines_1b0bc1d1_kcf281f6e();
t_4 = t_3;
t_6 = 0u64;
t_7 = (x_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.verification.lean.outcome_lines");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = x_2[__nm_ix(t_6)].clone();
t_9 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_5.clone(), Big::S(0i64))) | (__nm_ble(t_9, t_5.clone())))) != 0 {
__nm_fail("strata.verification.lean.outcome_lines", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_10 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_5.clone())) as u64));
t_11 = __nm_bofu(((t_10) as u128));
t_12 = Big::S(10i64);
t_13 = __nm_beq(t_11, t_12);
if (t_13) != 0 {
t_14 = __nm_bsub(t_5.clone(), t_4.f_1.clone());
t_15 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_4.f_1.clone(), Big::S(0i64))) | (((__nm_blt(t_14.clone(), Big::S(0i64))) | (((__nm_blt(t_15.clone(), t_4.f_1.clone())) | (__nm_blt(__nm_bsub(t_15.clone(), t_4.f_1.clone()), t_14.clone())))))))) != 0 {
__nm_fail("strata.verification.lean.outcome_lines", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_16 = (((__nm_btos(t_4.f_1.clone())) as u64)).wrapping_add(((__nm_btos(t_14.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_4.f_1.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_16)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean.outcome_lines", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_17 = __nm_sslice(&*{a0.clone()}, ((__nm_btos(t_4.f_1)) as u64), ((__nm_btos(t_14)) as u64));
t_18 = { let mut __t = t_4.f_0; let __v = t_17; __nm_push("strata.verification.lean.outcome_lines", &mut __t, __v); __t };
t_19 = Big::S(1i64);
t_20 = __nm_badd(t_5, t_19);
r_21 = Tstd_Tuple2_809a89e4 { f_0: t_18, f_1: t_20 };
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
__nm_fail("strata.verification.lean.outcome_lines", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_25 = (((__nm_btos(x_22.f_1.clone())) as u64)).wrapping_add(((__nm_btos(t_23.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(x_22.f_1.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_25)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean.outcome_lines", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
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
if ((((t_34) >= (t_35)) as u8)) != 0 {
break 'l_L_36;
} else {
}
t_33 = t_30[__nm_ix(t_34)].clone();
t_37 = Big::S(1i64);
t_38 = __nm_bsub(x_28.clone(), t_37);
t_39 = __nm_blt(t_33.clone(), t_38);
if (t_39) != 0 {
t_40 = __nm_bofu((((x_27.len() as u64)) as u128));
if (((__nm_blt(t_33.clone(), Big::S(0i64))) | (__nm_ble(t_40, t_33.clone())))) != 0 {
__nm_fail("strata.verification.lean.outcome_lines", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_41 = x_27[__nm_ix(((__nm_btos(t_33.clone())) as u64))].clone();
t_42 = k_strata_verification_lean_outcome_lines_1b0bc1d1_k2a972623();
t_43 = k_std_str_ends_with_8b272ed6_u(t_41, t_42);
if (t_43) != 0 {
t_44 = __nm_bofu((((x_27.len() as u64)) as u128));
if (((__nm_blt(t_33.clone(), Big::S(0i64))) | (__nm_ble(t_44, t_33.clone())))) != 0 {
__nm_fail("strata.verification.lean.outcome_lines", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_45 = x_27[__nm_ix(((__nm_btos(t_33.clone())) as u64))].clone();
t_46 = Big::S(0i64);
t_47 = __nm_bofu((((x_27.len() as u64)) as u128));
if (((__nm_blt(t_33.clone(), Big::S(0i64))) | (__nm_ble(t_47, t_33.clone())))) != 0 {
__nm_fail("strata.verification.lean.outcome_lines", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_48 = x_27[__nm_ix(((__nm_btos(t_33)) as u64))].clone();
t_49 = __nm_bofu(((__nm_sblen(&*{t_48})) as u128));
t_50 = Big::S(1i64);
t_51 = __nm_bsub(t_49, t_50);
t_52 = __nm_bofu(((__nm_sblen(&*{t_45.clone()})) as u128));
if (((__nm_blt(t_46.clone(), Big::S(0i64))) | (((__nm_blt(t_51.clone(), Big::S(0i64))) | (((__nm_blt(t_52.clone(), t_46.clone())) | (__nm_blt(__nm_bsub(t_52.clone(), t_46.clone()), t_51.clone())))))))) != 0 {
__nm_fail("strata.verification.lean.outcome_lines", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_53 = (((__nm_btos(t_46.clone())) as u64)).wrapping_add(((__nm_btos(t_51.clone())) as u64));
if ((((((__nm_sbound(&*{t_45.clone()}, ((__nm_btos(t_46.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_45.clone()}, t_53)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean.outcome_lines", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
r_55 = __nm_sslice(&*{t_45}, ((__nm_btos(t_46)) as u64), ((__nm_btos(t_51)) as u64));
} else {
t_54 = __nm_bofu((((x_27.len() as u64)) as u128));
if (((__nm_blt(t_33.clone(), Big::S(0i64))) | (__nm_ble(t_54, t_33.clone())))) != 0 {
__nm_fail("strata.verification.lean.outcome_lines", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_55 = x_27[__nm_ix(((__nm_btos(t_33)) as u64))].clone();
}
r_63 = { let mut __t = t_32; let __v = r_55; __nm_push("strata.verification.lean.outcome_lines", &mut __t, __v); __t };
} else {
t_56 = __nm_bofu((((x_27.len() as u64)) as u128));
if (((__nm_blt(t_33.clone(), Big::S(0i64))) | (__nm_ble(t_56, t_33.clone())))) != 0 {
__nm_fail("strata.verification.lean.outcome_lines", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_57 = x_27[__nm_ix(((__nm_btos(t_33.clone())) as u64))].clone();
t_58 = k_strata_verification_lean_outcome_lines_1b0bc1d1_k2ed78d00();
t_59 = __nm_seq(&*{t_57}, &*{t_58});
if (t_59) != 0 {
r_62 = t_32;
} else {
t_60 = __nm_bofu((((x_27.len() as u64)) as u128));
if (((__nm_blt(t_33.clone(), Big::S(0i64))) | (__nm_ble(t_60, t_33.clone())))) != 0 {
__nm_fail("strata.verification.lean.outcome_lines", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_61 = x_27[__nm_ix(((__nm_btos(t_33)) as u64))].clone();
r_62 = { let mut __t = t_32; let __v = t_61; __nm_push("strata.verification.lean.outcome_lines", &mut __t, __v); __t };
}
r_63 = r_62;
}
t_32 = r_63;
t_34 = (t_34).wrapping_add(1u64);
}
x_64 = t_32;
t_65 = k_strata_verification_lean_outcome_lines_1b0bc1d1_k746b7977();
t_66 = t_65;
t_68 = 0u64;
t_69 = (x_64.len() as u64);
'l_L_70: loop {
__nm_tick("strata.verification.lean.outcome_lines");
if ((((t_68) >= (t_69)) as u8)) != 0 {
break 'l_L_70;
} else {
}
t_67 = x_64[__nm_ix(t_68)].clone();
t_71 = k_strata_verification_lean_outcome_lines_1b0bc1d1_k5ec184d8();
t_72 = k_std_str_starts_with_27c40306_u(t_67.clone(), t_71);
t_73 = k_strata_verification_lean_outcome_lines_1b0bc1d1_ke0b406d7();
t_74 = k_std_str_starts_with_27c40306_u(t_67.clone(), t_73);
t_75 = ((t_72) | (t_74));
t_76 = k_strata_verification_lean_outcome_lines_1b0bc1d1_k926159fd();
t_77 = k_std_str_starts_with_27c40306_u(t_67.clone(), t_76);
t_78 = ((t_75) | (t_77));
t_79 = k_strata_verification_lean_outcome_lines_1b0bc1d1_kd027fc4e();
t_80 = k_std_str_starts_with_27c40306_u(t_67.clone(), t_79);
t_81 = ((t_78) | (t_80));
if (t_81) != 0 {
r_82 = t_66;
} else {
r_82 = { let mut __t = t_66; let __v = t_67; __nm_push("strata.verification.lean.outcome_lines", &mut __t, __v); __t };
}
t_66 = r_82;
t_68 = (t_68).wrapping_add(1u64);
}
t_83 = k_strata_verification_lean_outcome_lines_1b0bc1d1_k2ed78d00();
t_84 = t_83;
t_86 = 0u64;
t_87 = (t_66.len() as u64);
'l_L_88: loop {
__nm_tick("strata.verification.lean.outcome_lines");
if ((((t_86) >= (t_87)) as u8)) != 0 {
break 'l_L_88;
} else {
}
t_85 = t_66[__nm_ix(t_86)].clone();
t_89 = k_strata_verification_lean_outcome_lines_1b0bc1d1_k4d9ca766();
t_90 = __nm_cat(t_89, &*{t_85});
t_84 = __nm_cat(t_84, &*{t_90});
t_86 = (t_86).wrapping_add(1u64);
}
x_91 = t_84;
t_92 = k_strata_verification_lean_outcome_lines_1b0bc1d1_k2ed78d00();
t_93 = __nm_seq(&*{x_91.clone()}, &*{t_92});
if (t_93) != 0 {
r_100 = k_strata_verification_lean_outcome_lines_1b0bc1d1_k2ed78d00();
} else {
t_94 = Big::S(1i64);
t_95 = __nm_bofu(((__nm_sblen(&*{x_91.clone()})) as u128));
t_96 = Big::S(1i64);
t_97 = __nm_bsub(t_95, t_96);
t_98 = __nm_bofu(((__nm_sblen(&*{x_91.clone()})) as u128));
if (((__nm_blt(t_94.clone(), Big::S(0i64))) | (((__nm_blt(t_97.clone(), Big::S(0i64))) | (((__nm_blt(t_98.clone(), t_94.clone())) | (__nm_blt(__nm_bsub(t_98.clone(), t_94.clone()), t_97.clone())))))))) != 0 {
__nm_fail("strata.verification.lean.outcome_lines", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_99 = (((__nm_btos(t_94.clone())) as u64)).wrapping_add(((__nm_btos(t_97.clone())) as u64));
if ((((((__nm_sbound(&*{x_91.clone()}, ((__nm_btos(t_94.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_91.clone()}, t_99)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean.outcome_lines", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
r_100 = __nm_sslice(&*{x_91}, ((__nm_btos(t_94)) as u64), ((__nm_btos(t_97)) as u64));
}
t_101 = k_strata_verification_lean_outcome_lines_1b0bc1d1_k4d9ca766();
return __nm_cat(r_100, &*{t_101});
}

fn k_strata_verification_lean_outcome_lines_1b0bc1d1_k2a972623__nm_init() -> Arc<String> {
return Arc::new(String::from("\u{d}"));
}

pub fn k_strata_verification_lean_outcome_lines_1b0bc1d1_k2a972623() -> Arc<String> { __nm_konst(2831434130039181025u64, "k_strata_verification_lean_outcome_lines_1b0bc1d1_k2a972623", k_strata_verification_lean_outcome_lines_1b0bc1d1_k2a972623__nm_init) }

fn k_strata_verification_lean_outcome_lines_1b0bc1d1_k2ed78d00__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_verification_lean_outcome_lines_1b0bc1d1_k2ed78d00() -> Arc<String> { __nm_konst(4974381483527827564u64, "k_strata_verification_lean_outcome_lines_1b0bc1d1_k2ed78d00", k_strata_verification_lean_outcome_lines_1b0bc1d1_k2ed78d00__nm_init) }

fn k_strata_verification_lean_outcome_lines_1b0bc1d1_k4d9ca766__nm_init() -> Arc<String> {
return Arc::new(String::from("\u{a}"));
}

pub fn k_strata_verification_lean_outcome_lines_1b0bc1d1_k4d9ca766() -> Arc<String> { __nm_konst(3663673371583480178u64, "k_strata_verification_lean_outcome_lines_1b0bc1d1_k4d9ca766", k_strata_verification_lean_outcome_lines_1b0bc1d1_k4d9ca766__nm_init) }

fn k_strata_verification_lean_outcome_lines_1b0bc1d1_k5ec184d8__nm_init() -> Arc<String> {
return Arc::new(String::from("revision "));
}

pub fn k_strata_verification_lean_outcome_lines_1b0bc1d1_k5ec184d8() -> Arc<String> { __nm_konst(17874848808489380243u64, "k_strata_verification_lean_outcome_lines_1b0bc1d1_k5ec184d8", k_strata_verification_lean_outcome_lines_1b0bc1d1_k5ec184d8__nm_init) }

fn k_strata_verification_lean_outcome_lines_1b0bc1d1_k746b7977__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_verification_lean_outcome_lines_1b0bc1d1_k746b7977() -> Arc<Vec<Arc<String>>> { __nm_konst(2885363060107098514u64, "k_strata_verification_lean_outcome_lines_1b0bc1d1_k746b7977", k_strata_verification_lean_outcome_lines_1b0bc1d1_k746b7977__nm_init) }

fn k_strata_verification_lean_outcome_lines_1b0bc1d1_k926159fd__nm_init() -> Arc<String> {
return Arc::new(String::from("segment-event "));
}

pub fn k_strata_verification_lean_outcome_lines_1b0bc1d1_k926159fd() -> Arc<String> { __nm_konst(11292545964676025958u64, "k_strata_verification_lean_outcome_lines_1b0bc1d1_k926159fd", k_strata_verification_lean_outcome_lines_1b0bc1d1_k926159fd__nm_init) }

fn k_strata_verification_lean_outcome_lines_1b0bc1d1_kcf281f6e__nm_init() -> Tstd_Tuple2_809a89e4 {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Big = Big::default();
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = Big::S(0i64);
return Tstd_Tuple2_809a89e4 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_verification_lean_outcome_lines_1b0bc1d1_kcf281f6e() -> Tstd_Tuple2_809a89e4 { __nm_konst(10929735201102434129u64, "k_strata_verification_lean_outcome_lines_1b0bc1d1_kcf281f6e", k_strata_verification_lean_outcome_lines_1b0bc1d1_kcf281f6e__nm_init) }

fn k_strata_verification_lean_outcome_lines_1b0bc1d1_kd027fc4e__nm_init() -> Arc<String> {
return Arc::new(String::from("effect "));
}

pub fn k_strata_verification_lean_outcome_lines_1b0bc1d1_kd027fc4e() -> Arc<String> { __nm_konst(4706831635326326218u64, "k_strata_verification_lean_outcome_lines_1b0bc1d1_kd027fc4e", k_strata_verification_lean_outcome_lines_1b0bc1d1_kd027fc4e__nm_init) }

fn k_strata_verification_lean_outcome_lines_1b0bc1d1_ke0b406d7__nm_init() -> Arc<String> {
return Arc::new(String::from("event "));
}

pub fn k_strata_verification_lean_outcome_lines_1b0bc1d1_ke0b406d7() -> Arc<String> { __nm_konst(2548679040918827559u64, "k_strata_verification_lean_outcome_lines_1b0bc1d1_ke0b406d7", k_strata_verification_lean_outcome_lines_1b0bc1d1_ke0b406d7__nm_init) }

pub fn k_strata_verification_lean_part_4e1f474d(mut a0: u8) -> Tstrata_types_ObjectTypeId {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Tstrata_types_Result_7a93bc8b = Tstrata_types_Result_7a93bc8b::__nm_zero();
let mut v_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_3: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
t_0 = k_strata_verification_lean_part_4e1f474d_ke6464e38();
t_1 = k_strata_kernel_model_ObjectTypeId_new_a0bd6147(t_0);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_7a93bc8b::C0(__f0) => {
v_2 = __f0;
r_5 = v_2;
}
__nm_Tstrata_types_Result_7a93bc8b::C1(__f0) => {
v_3 = __f0;
__nm_fail("strata.verification.lean.part", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_5 = r_4;
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_verification_lean_part_4e1f474d_ke6464e38__nm_init() -> Arc<String> {
return Arc::new(String::from("part"));
}

pub fn k_strata_verification_lean_part_4e1f474d_ke6464e38() -> Arc<String> { __nm_konst(1909739651811024185u64, "k_strata_verification_lean_part_4e1f474d_ke6464e38", k_strata_verification_lean_part_4e1f474d_ke6464e38__nm_init) }

pub fn k_strata_verification_lean_part_constraint_3cf9ee85(mut a0: u8) -> Arc<Vec<Tstrata_types_SchemaChange>> {
let mut t_0: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_types_Result_5163a08d = Tstrata_types_Result_5163a08d::__nm_zero();
let mut v_4: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_5: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_6: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut r_7: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_8: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_11: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
t_0 = k_strata_verification_lean_part_constraint_3cf9ee85_k11ff4a31();
t_1 = k_strata_verification_lean_part_4e1f474d(0u8);
t_2 = k_strata_verification_lean_part_constraint_3cf9ee85_k30021288();
t_3 = k_strata_kernel_model_ConstraintId_new_f3b1e0fa(t_2);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5163a08d::C0(__f0) => {
v_4 = __f0;
r_7 = v_4;
}
__nm_Tstrata_types_Result_5163a08d::C1(__f0) => {
v_5 = __f0;
__nm_fail("strata.verification.lean.part_constraints", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_7 = r_6;
}
_ => {
__nm_trap();
}
}
}
t_8 = k_strata_verification_lean_part_constraint_3cf9ee85_kf8bac39b();
t_9 = k_strata_verification_lean_part_constraint_3cf9ee85_kd57c7ab7();
t_10 = Tstrata_types_ConstraintDef { f_0: r_7, f_1: t_8, f_2: t_9 };
t_11 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C4(t_1, t_10)) };
return { let mut __t = t_0; let __v = t_11; __nm_push("strata.verification.lean.part_constraints", &mut __t, __v); __t };
}

fn k_strata_verification_lean_part_constraint_3cf9ee85_k11ff4a31__nm_init() -> Arc<Vec<Tstrata_types_SchemaChange>> {
return Arc::new(Vec::<Tstrata_types_SchemaChange>::new());
}

pub fn k_strata_verification_lean_part_constraint_3cf9ee85_k11ff4a31() -> Arc<Vec<Tstrata_types_SchemaChange>> { __nm_konst(17433521168772222529u64, "k_strata_verification_lean_part_constraint_3cf9ee85_k11ff4a31", k_strata_verification_lean_part_constraint_3cf9ee85_k11ff4a31__nm_init) }

fn k_strata_verification_lean_part_constraint_3cf9ee85_k30021288__nm_init() -> Arc<String> {
return Arc::new(String::from("c1"));
}

pub fn k_strata_verification_lean_part_constraint_3cf9ee85_k30021288() -> Arc<String> { __nm_konst(16875424331888238465u64, "k_strata_verification_lean_part_constraint_3cf9ee85_k30021288", k_strata_verification_lean_part_constraint_3cf9ee85_k30021288__nm_init) }

fn k_strata_verification_lean_part_constraint_3cf9ee85_kd57c7ab7__nm_init() -> Arc<String> {
return Arc::new(String::from("a part names no item, has no number and was not made by p100"));
}

pub fn k_strata_verification_lean_part_constraint_3cf9ee85_kd57c7ab7() -> Arc<String> { __nm_konst(18213105331268486945u64, "k_strata_verification_lean_part_constraint_3cf9ee85_kd57c7ab7", k_strata_verification_lean_part_constraint_3cf9ee85_kd57c7ab7__nm_init) }

fn k_strata_verification_lean_part_constraint_3cf9ee85_kf8bac39b__nm_init() -> Tstrata_types_Expr {
let mut t_0: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_2: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_5: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_6: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_7: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_8: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_9: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_10: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_11: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_12: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_13: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_14: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_15: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_16: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_17: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_18: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_19: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_20: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_21: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_22: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_types_Expr>::new());
t_1 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_1, Arc::new(String::from("f01")))) };
t_3 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C12(t_2)) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C7(t_3)) };
t_5 = { let mut __t = t_0; let __v = t_4; __nm_push("strata.verification.lean.part_constraints", &mut __t, __v); __t };
t_6 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
t_7 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_6, Arc::new(String::from("f02")))) };
t_8 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C12(t_7)) };
t_9 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C7(t_8)) };
t_10 = { let mut __t = t_5; let __v = t_9; __nm_push("strata.verification.lean.part_constraints", &mut __t, __v); __t };
t_11 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
t_12 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_11, Arc::new(String::from("f04")))) };
t_13 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C12(t_12)) };
t_14 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C7(t_13)) };
t_15 = { let mut __t = t_10; let __v = t_14; __nm_push("strata.verification.lean.part_constraints", &mut __t, __v); __t };
t_16 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C0) };
t_17 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
t_18 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_17, Arc::new(String::from("f05")))) };
t_19 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C1(1u8)) };
t_20 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_19)) };
t_21 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_16, t_18, t_20)) };
t_22 = { let mut __t = t_15; let __v = t_21; __nm_push("strata.verification.lean.part_constraints", &mut __t, __v); __t };
return Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C9(t_22)) };
}

pub fn k_strata_verification_lean_part_constraint_3cf9ee85_kf8bac39b() -> Tstrata_types_Expr { __nm_konst(1756147970862810534u64, "k_strata_verification_lean_part_constraint_3cf9ee85_kf8bac39b", k_strata_verification_lean_part_constraint_3cf9ee85_kf8bac39b__nm_init) }

pub fn k_strata_verification_lean_part_default_9b53acc9(mut a0: u64) -> Tstd_Option_28e54c83 {
let mut t_0: u8 = 0u8;
let mut r_1: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
t_0 = (((a0) == (5u64)) as u8);
if (t_0) != 0 {
r_1 = k_strata_verification_lean_part_default_9b53acc9_k5d40b6bb();
} else {
r_1 = k_strata_verification_lean_part_default_9b53acc9_ke1d06b24();
}
return r_1;
}

fn k_strata_verification_lean_part_default_9b53acc9_k5d40b6bb__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_1: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_2: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
t_0 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C0) };
t_1 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C5) };
t_2 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::new(String::from("p100")))) };
t_3 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_2)) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_0, t_1, t_3)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_4)) };
}

pub fn k_strata_verification_lean_part_default_9b53acc9_k5d40b6bb() -> Tstd_Option_28e54c83 { __nm_konst(3348612988289501745u64, "k_strata_verification_lean_part_default_9b53acc9_k5d40b6bb", k_strata_verification_lean_part_default_9b53acc9_k5d40b6bb__nm_init) }

fn k_strata_verification_lean_part_default_9b53acc9_ke1d06b24__nm_init() -> Tstd_Option_28e54c83 {
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
}

pub fn k_strata_verification_lean_part_default_9b53acc9_ke1d06b24() -> Tstd_Option_28e54c83 { __nm_konst(7966595085490945114u64, "k_strata_verification_lean_part_default_9b53acc9_ke1d06b24", k_strata_verification_lean_part_default_9b53acc9_ke1d06b24__nm_init) }

pub fn k_strata_verification_lean_part_field_def_ac945529(mut a0: u64) -> Tstrata_types_FieldDef {
let mut t_0: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Big = Big::default();
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_6: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_7: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_8: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut t_9: Tstd_Option_256324a5 = Tstd_Option_256324a5::__nm_zero();
let mut t_10: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
t_0 = k_strata_verification_lean_field_id_86ce08b0(a0);
t_1 = k_strata_verification_lean_part_field_def_ac945529_k7d862473();
t_2 = __nm_bofu(((a0) as u128));
t_3 = __nm_bdec(t_2);
t_4 = __nm_cat(t_1, &*{t_3});
t_5 = k_strata_verification_lean_part_field_type_06a6804f(a0);
t_6 = k_strata_verification_lean_part_default_9b53acc9(a0);
t_7 = k_strata_verification_lean_part_read_cb5ed218(a0);
t_8 = k_strata_verification_lean_part_field_def_ac945529_k16c154e4();
t_9 = k_strata_verification_lean_part_field_def_ac945529_k05b7e855();
t_10 = k_strata_verification_lean_part_field_def_ac945529_kfff685e1();
return Tstrata_types_FieldDef { f_0: t_0, f_1: t_4, f_2: t_5, f_3: 0u8, f_4: 0u8, f_5: t_6, f_6: t_7, f_7: t_8, f_8: t_9, f_9: t_10 };
}

fn k_strata_verification_lean_part_field_def_ac945529_k05b7e855__nm_init() -> Tstd_Option_256324a5 {
return Tstd_Option_256324a5 { v: Arc::new(__nm_Tstd_Option_256324a5::C0) };
}

pub fn k_strata_verification_lean_part_field_def_ac945529_k05b7e855() -> Tstd_Option_256324a5 { __nm_konst(12345037637411297221u64, "k_strata_verification_lean_part_field_def_ac945529_k05b7e855", k_strata_verification_lean_part_field_def_ac945529_k05b7e855__nm_init) }

fn k_strata_verification_lean_part_field_def_ac945529_k16c154e4__nm_init() -> Tstd_Option_d492c3dc {
return Tstd_Option_d492c3dc { v: Arc::new(__nm_Tstd_Option_d492c3dc::C0) };
}

pub fn k_strata_verification_lean_part_field_def_ac945529_k16c154e4() -> Tstd_Option_d492c3dc { __nm_konst(8186211320382660255u64, "k_strata_verification_lean_part_field_def_ac945529_k16c154e4", k_strata_verification_lean_part_field_def_ac945529_k16c154e4__nm_init) }

fn k_strata_verification_lean_part_field_def_ac945529_k7d862473__nm_init() -> Arc<String> {
return Arc::new(String::from("f"));
}

pub fn k_strata_verification_lean_part_field_def_ac945529_k7d862473() -> Arc<String> { __nm_konst(11192819114557039036u64, "k_strata_verification_lean_part_field_def_ac945529_k7d862473", k_strata_verification_lean_part_field_def_ac945529_k7d862473__nm_init) }

fn k_strata_verification_lean_part_field_def_ac945529_kfff685e1__nm_init() -> Tstd_Option_28e54c83 {
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
}

pub fn k_strata_verification_lean_part_field_def_ac945529_kfff685e1() -> Tstd_Option_28e54c83 { __nm_konst(533241288642058547u64, "k_strata_verification_lean_part_field_def_ac945529_kfff685e1", k_strata_verification_lean_part_field_def_ac945529_kfff685e1__nm_init) }

pub fn k_strata_verification_lean_part_field_type_06a6804f(mut a0: u64) -> Tstrata_types_FieldType {
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_2: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut t_3: u8 = 0u8;
let mut t_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_5: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut t_6: u8 = 0u8;
let mut t_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_8: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut t_9: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_10: u8 = 0u8;
let mut r_11: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut r_12: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut r_13: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut r_14: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
t_0 = (((a0) == (1u64)) as u8);
if (t_0) != 0 {
t_1 = k_strata_verification_lean_item_b13d8266(0u8);
t_2 = k_strata_verification_lean_part_field_type_06a6804f_k5919b536();
r_14 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C4(t_1, t_2)) };
} else {
t_3 = (((a0) == (2u64)) as u8);
if (t_3) != 0 {
t_4 = k_strata_verification_lean_item_b13d8266(0u8);
t_5 = k_strata_verification_lean_part_field_type_06a6804f_kccb976bb();
r_13 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C4(t_4, t_5)) };
} else {
t_6 = (((a0) == (3u64)) as u8);
if (t_6) != 0 {
t_7 = k_strata_verification_lean_item_b13d8266(0u8);
t_8 = k_strata_verification_lean_part_field_type_06a6804f_kccb976bb();
t_9 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C4(t_7, t_8)) };
r_12 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C5(t_9)) };
} else {
t_10 = (((a0) == (5u64)) as u8);
if (t_10) != 0 {
r_11 = k_strata_verification_lean_part_field_type_06a6804f_kb9c99fd1();
} else {
r_11 = k_strata_verification_lean_part_field_type_06a6804f_k6fc7b930();
}
r_12 = r_11;
}
r_13 = r_12;
}
r_14 = r_13;
}
return r_14;
}

fn k_strata_verification_lean_part_field_type_06a6804f_k5919b536__nm_init() -> Tstrata_types_OnDelete {
return Tstrata_types_OnDelete { v: Arc::new(__nm_Tstrata_types_OnDelete::C0) };
}

pub fn k_strata_verification_lean_part_field_type_06a6804f_k5919b536() -> Tstrata_types_OnDelete { __nm_konst(13713468610855184720u64, "k_strata_verification_lean_part_field_type_06a6804f_k5919b536", k_strata_verification_lean_part_field_type_06a6804f_k5919b536__nm_init) }

fn k_strata_verification_lean_part_field_type_06a6804f_k6fc7b930__nm_init() -> Tstrata_types_FieldType {
return Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C1) };
}

pub fn k_strata_verification_lean_part_field_type_06a6804f_k6fc7b930() -> Tstrata_types_FieldType { __nm_konst(1083332820176578648u64, "k_strata_verification_lean_part_field_type_06a6804f_k6fc7b930", k_strata_verification_lean_part_field_type_06a6804f_k6fc7b930__nm_init) }

fn k_strata_verification_lean_part_field_type_06a6804f_kb9c99fd1__nm_init() -> Tstrata_types_FieldType {
return Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C2) };
}

pub fn k_strata_verification_lean_part_field_type_06a6804f_kb9c99fd1() -> Tstrata_types_FieldType { __nm_konst(2180490816501926131u64, "k_strata_verification_lean_part_field_type_06a6804f_kb9c99fd1", k_strata_verification_lean_part_field_type_06a6804f_kb9c99fd1__nm_init) }

fn k_strata_verification_lean_part_field_type_06a6804f_kccb976bb__nm_init() -> Tstrata_types_OnDelete {
return Tstrata_types_OnDelete { v: Arc::new(__nm_Tstrata_types_OnDelete::C1) };
}

pub fn k_strata_verification_lean_part_field_type_06a6804f_kccb976bb() -> Tstrata_types_OnDelete { __nm_konst(5902053785631744616u64, "k_strata_verification_lean_part_field_type_06a6804f_kccb976bb", k_strata_verification_lean_part_field_type_06a6804f_kccb976bb__nm_init) }

pub fn k_strata_verification_lean_part_read_cb5ed218(mut a0: u64) -> Tstd_Option_28e54c83 {
let mut t_0: u8 = 0u8;
let mut r_1: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
t_0 = (((a0) == (4u64)) as u8);
if (t_0) != 0 {
r_1 = k_strata_verification_lean_part_read_cb5ed218_kfa70124a();
} else {
r_1 = k_strata_verification_lean_part_read_cb5ed218_k16f7fa81();
}
return r_1;
}

fn k_strata_verification_lean_part_read_cb5ed218_k16f7fa81__nm_init() -> Tstd_Option_28e54c83 {
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
}

pub fn k_strata_verification_lean_part_read_cb5ed218_k16f7fa81() -> Tstd_Option_28e54c83 { __nm_konst(10038257049268127411u64, "k_strata_verification_lean_part_read_cb5ed218_k16f7fa81", k_strata_verification_lean_part_read_cb5ed218_k16f7fa81__nm_init) }

fn k_strata_verification_lean_part_read_cb5ed218_kfa70124a__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_1: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_2: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
t_0 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C0) };
t_1 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C5) };
t_2 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::new(String::from("p100")))) };
t_3 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_2)) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_0, t_1, t_3)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_4)) };
}

pub fn k_strata_verification_lean_part_read_cb5ed218_kfa70124a() -> Tstd_Option_28e54c83 { __nm_konst(8093396245558781011u64, "k_strata_verification_lean_part_read_cb5ed218_kfa70124a", k_strata_verification_lean_part_read_cb5ed218_kfa70124a__nm_init) }

pub fn k_strata_verification_lean_principal_76a2b6da(mut a0: u64) -> Tstrata_types_Principal {
let mut t_0: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
t_0 = k_strata_verification_lean_principal_id_757ee9eb(a0);
return Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(t_0)) };
}

pub fn k_strata_verification_lean_principal_id_757ee9eb(mut a0: u64) -> Tstrata_types_PrincipalId {
let mut t_0: u64 = 0u64;
let mut t_1: u8 = 0u8;
let mut t_2: u8 = 0u8;
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Big = Big::default();
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Tstrata_types_Result_a974e693 = Tstrata_types_Result_a974e693::__nm_zero();
let mut v_8: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_9: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_10: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_11: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Big = Big::default();
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Tstrata_types_Result_a974e693 = Tstrata_types_Result_a974e693::__nm_zero();
let mut v_17: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_18: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_19: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_20: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_21: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
t_0 = k_strata_verification_lean_RESERVED_FROM_4eef60dc(0u8);
t_1 = (((a0) < (t_0)) as u8);
t_2 = ((t_1) ^ (1u8));
if (t_2) != 0 {
t_3 = k_strata_verification_lean_principal_id_757ee9eb_k7db0502b();
t_4 = __nm_bofu(((a0) as u128));
t_5 = __nm_bdec(t_4);
t_6 = __nm_cat(t_3, &*{t_5});
t_7 = k_strata_kernel_model_PrincipalId_new_005520f9(t_6);
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a974e693::C0(__f0) => {
v_8 = __f0;
r_11 = v_8;
}
__nm_Tstrata_types_Result_a974e693::C1(__f0) => {
v_9 = __f0;
__nm_fail("strata.verification.lean.principal_id", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_11 = r_10;
}
_ => {
__nm_trap();
}
}
}
r_21 = r_11;
} else {
t_12 = k_strata_verification_lean_principal_id_757ee9eb_k15230269();
t_13 = __nm_bofu(((a0) as u128));
t_14 = __nm_bdec(t_13);
t_15 = __nm_cat(t_12, &*{t_14});
t_16 = k_strata_kernel_model_PrincipalId_new_005520f9(t_15);
{ let __nm_s = t_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a974e693::C0(__f0) => {
v_17 = __f0;
r_20 = v_17;
}
__nm_Tstrata_types_Result_a974e693::C1(__f0) => {
v_18 = __f0;
__nm_fail("strata.verification.lean.principal_id", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_20 = r_19;
}
_ => {
__nm_trap();
}
}
}
r_21 = r_20;
}
return r_21;
}

fn k_strata_verification_lean_principal_id_757ee9eb_k15230269__nm_init() -> Arc<String> {
return Arc::new(String::from("p"));
}

pub fn k_strata_verification_lean_principal_id_757ee9eb_k15230269() -> Arc<String> { __nm_konst(787054959698767204u64, "k_strata_verification_lean_principal_id_757ee9eb_k15230269", k_strata_verification_lean_principal_id_757ee9eb_k15230269__nm_init) }

fn k_strata_verification_lean_principal_id_757ee9eb_k7db0502b__nm_init() -> Arc<String> {
return Arc::new(String::from("team:p"));
}

pub fn k_strata_verification_lean_principal_id_757ee9eb_k7db0502b() -> Arc<String> { __nm_konst(4887934976977984131u64, "k_strata_verification_lean_principal_id_757ee9eb_k7db0502b", k_strata_verification_lean_principal_id_757ee9eb_k7db0502b__nm_init) }

pub fn k_strata_verification_lean_profile_a6b643de(mut a0: u8) -> Tstrata_types_ObjectTypeId {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Tstrata_types_Result_7a93bc8b = Tstrata_types_Result_7a93bc8b::__nm_zero();
let mut v_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_3: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
t_0 = k_strata_verification_lean_profile_a6b643de_kbb9a1a6c();
t_1 = k_strata_kernel_model_ObjectTypeId_new_a0bd6147(t_0);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_7a93bc8b::C0(__f0) => {
v_2 = __f0;
r_5 = v_2;
}
__nm_Tstrata_types_Result_7a93bc8b::C1(__f0) => {
v_3 = __f0;
__nm_fail("strata.verification.lean.profile", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_5 = r_4;
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_verification_lean_profile_a6b643de_kbb9a1a6c__nm_init() -> Arc<String> {
return Arc::new(String::from("profile"));
}

pub fn k_strata_verification_lean_profile_a6b643de_kbb9a1a6c() -> Arc<String> { __nm_konst(12411917675601969u64, "k_strata_verification_lean_profile_a6b643de_kbb9a1a6c", k_strata_verification_lean_profile_a6b643de_kbb9a1a6c__nm_init) }

pub fn k_strata_verification_lean_profile_field_d_1a9184fb(mut a0: u64) -> Tstrata_types_FieldDef {
let mut t_0: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Big = Big::default();
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: u8 = 0u8;
let mut r_6: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_10: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_11: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut t_12: Tstd_Option_256324a5 = Tstd_Option_256324a5::__nm_zero();
let mut t_13: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
t_0 = k_strata_verification_lean_field_id_86ce08b0(a0);
t_1 = k_strata_verification_lean_profile_field_d_1a9184fb_k76b66af5();
t_2 = __nm_bofu(((a0) as u128));
t_3 = __nm_bdec(t_2);
t_4 = __nm_cat(t_1, &*{t_3});
t_5 = (((a0) == (1u64)) as u8);
if (t_5) != 0 {
r_6 = k_strata_verification_lean_profile_field_d_1a9184fb_kf9f771c0();
} else {
r_6 = k_strata_verification_lean_profile_field_d_1a9184fb_kd1f58cb5();
}
t_7 = (((a0) == (1u64)) as u8);
t_8 = (((a0) == (1u64)) as u8);
t_9 = k_strata_verification_lean_profile_field_d_1a9184fb_ka3a43060();
t_10 = k_strata_verification_lean_profile_field_d_1a9184fb_ka3a43060();
t_11 = k_strata_verification_lean_profile_field_d_1a9184fb_k4cf386ce();
t_12 = k_strata_verification_lean_profile_field_d_1a9184fb_k644f1d41();
t_13 = k_strata_verification_lean_profile_field_d_1a9184fb_ka3a43060();
return Tstrata_types_FieldDef { f_0: t_0, f_1: t_4, f_2: r_6, f_3: t_7, f_4: t_8, f_5: t_9, f_6: t_10, f_7: t_11, f_8: t_12, f_9: t_13 };
}

fn k_strata_verification_lean_profile_field_d_1a9184fb_k4cf386ce__nm_init() -> Tstd_Option_d492c3dc {
return Tstd_Option_d492c3dc { v: Arc::new(__nm_Tstd_Option_d492c3dc::C0) };
}

pub fn k_strata_verification_lean_profile_field_d_1a9184fb_k4cf386ce() -> Tstd_Option_d492c3dc { __nm_konst(14074798817998007119u64, "k_strata_verification_lean_profile_field_d_1a9184fb_k4cf386ce", k_strata_verification_lean_profile_field_d_1a9184fb_k4cf386ce__nm_init) }

fn k_strata_verification_lean_profile_field_d_1a9184fb_k644f1d41__nm_init() -> Tstd_Option_256324a5 {
return Tstd_Option_256324a5 { v: Arc::new(__nm_Tstd_Option_256324a5::C0) };
}

pub fn k_strata_verification_lean_profile_field_d_1a9184fb_k644f1d41() -> Tstd_Option_256324a5 { __nm_konst(16578852138712069799u64, "k_strata_verification_lean_profile_field_d_1a9184fb_k644f1d41", k_strata_verification_lean_profile_field_d_1a9184fb_k644f1d41__nm_init) }

fn k_strata_verification_lean_profile_field_d_1a9184fb_k76b66af5__nm_init() -> Arc<String> {
return Arc::new(String::from("f"));
}

pub fn k_strata_verification_lean_profile_field_d_1a9184fb_k76b66af5() -> Arc<String> { __nm_konst(6441406931002422720u64, "k_strata_verification_lean_profile_field_d_1a9184fb_k76b66af5", k_strata_verification_lean_profile_field_d_1a9184fb_k76b66af5__nm_init) }

fn k_strata_verification_lean_profile_field_d_1a9184fb_ka3a43060__nm_init() -> Tstd_Option_28e54c83 {
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
}

pub fn k_strata_verification_lean_profile_field_d_1a9184fb_ka3a43060() -> Tstd_Option_28e54c83 { __nm_konst(2102505181839632545u64, "k_strata_verification_lean_profile_field_d_1a9184fb_ka3a43060", k_strata_verification_lean_profile_field_d_1a9184fb_ka3a43060__nm_init) }

fn k_strata_verification_lean_profile_field_d_1a9184fb_kd1f58cb5__nm_init() -> Tstrata_types_FieldType {
return Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C1) };
}

pub fn k_strata_verification_lean_profile_field_d_1a9184fb_kd1f58cb5() -> Tstrata_types_FieldType { __nm_konst(4531923585402913986u64, "k_strata_verification_lean_profile_field_d_1a9184fb_kd1f58cb5", k_strata_verification_lean_profile_field_d_1a9184fb_kd1f58cb5__nm_init) }

fn k_strata_verification_lean_profile_field_d_1a9184fb_kf9f771c0__nm_init() -> Tstrata_types_FieldType {
return Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C0) };
}

pub fn k_strata_verification_lean_profile_field_d_1a9184fb_kf9f771c0() -> Tstrata_types_FieldType { __nm_konst(11255700220190111u64, "k_strata_verification_lean_profile_field_d_1a9184fb_kf9f771c0", k_strata_verification_lean_profile_field_d_1a9184fb_kf9f771c0__nm_init) }

pub fn k_strata_verification_lean_record_fixture_05bda5bb(mut a0: u8) -> Arc<Vec<Tstd_Tuple2_8ea368e9>> {
let mut t_0: Tstd_Tuple2_6c8374cd = Tstd_Tuple2_6c8374cd::__nm_zero();
t_0 = k_strata_verification_lean_fixture_world_f5480239(0u8);
return t_0.f_1;
}

pub fn k_strata_verification_lean_role_id_4f85ac18(mut a0: u64) -> Tstrata_types_RoleId {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Big = Big::default();
let mut t_6: Arc<String> = Arc::new(String::new());
let mut r_7: Arc<String> = Arc::new(String::new());
let mut r_8: Arc<String> = Arc::new(String::new());
let mut r_9: Arc<String> = Arc::new(String::new());
let mut r_10: Arc<String> = Arc::new(String::new());
let mut t_11: Tstrata_types_Result_6609bc17 = Tstrata_types_Result_6609bc17::__nm_zero();
let mut v_12: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_13: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_14: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut r_15: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
t_0 = (((a0) == (0u64)) as u8);
if (t_0) != 0 {
r_10 = k_strata_verification_lean_role_id_4f85ac18_kb270cf8f();
} else {
t_1 = (((a0) == (1u64)) as u8);
if (t_1) != 0 {
r_9 = k_strata_verification_lean_role_id_4f85ac18_ka470c3ce();
} else {
t_2 = (((a0) == (2u64)) as u8);
if (t_2) != 0 {
r_8 = k_strata_verification_lean_role_id_4f85ac18_k15021ef3();
} else {
t_3 = (((a0) == (3u64)) as u8);
if (t_3) != 0 {
r_7 = k_strata_verification_lean_role_id_4f85ac18_k56a09c28();
} else {
t_4 = k_strata_verification_lean_role_id_4f85ac18_k08b1bb76();
t_5 = __nm_bofu(((a0) as u128));
t_6 = __nm_bdec(t_5);
r_7 = __nm_cat(t_4, &*{t_6});
}
r_8 = r_7;
}
r_9 = r_8;
}
r_10 = r_9;
}
t_11 = k_strata_kernel_model_RoleId_new_e9c8ab63(r_10);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6609bc17::C0(__f0) => {
v_12 = __f0;
r_15 = v_12;
}
__nm_Tstrata_types_Result_6609bc17::C1(__f0) => {
v_13 = __f0;
__nm_fail("strata.verification.lean.role_id", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_15 = r_14;
}
_ => {
__nm_trap();
}
}
}
return r_15;
}

fn k_strata_verification_lean_role_id_4f85ac18_k08b1bb76__nm_init() -> Arc<String> {
return Arc::new(String::from("role"));
}

pub fn k_strata_verification_lean_role_id_4f85ac18_k08b1bb76() -> Arc<String> { __nm_konst(9013837773891670069u64, "k_strata_verification_lean_role_id_4f85ac18_k08b1bb76", k_strata_verification_lean_role_id_4f85ac18_k08b1bb76__nm_init) }

fn k_strata_verification_lean_role_id_4f85ac18_k15021ef3__nm_init() -> Arc<String> {
return Arc::new(String::from("editor"));
}

pub fn k_strata_verification_lean_role_id_4f85ac18_k15021ef3() -> Arc<String> { __nm_konst(4997460517233760957u64, "k_strata_verification_lean_role_id_4f85ac18_k15021ef3", k_strata_verification_lean_role_id_4f85ac18_k15021ef3__nm_init) }

fn k_strata_verification_lean_role_id_4f85ac18_k56a09c28__nm_init() -> Arc<String> {
return Arc::new(String::from("writer"));
}

pub fn k_strata_verification_lean_role_id_4f85ac18_k56a09c28() -> Arc<String> { __nm_konst(10775540439604496010u64, "k_strata_verification_lean_role_id_4f85ac18_k56a09c28", k_strata_verification_lean_role_id_4f85ac18_k56a09c28__nm_init) }

fn k_strata_verification_lean_role_id_4f85ac18_ka470c3ce__nm_init() -> Arc<String> {
return Arc::new(String::from("public"));
}

pub fn k_strata_verification_lean_role_id_4f85ac18_ka470c3ce() -> Arc<String> { __nm_konst(2352936560444110436u64, "k_strata_verification_lean_role_id_4f85ac18_ka470c3ce", k_strata_verification_lean_role_id_4f85ac18_ka470c3ce__nm_init) }

fn k_strata_verification_lean_role_id_4f85ac18_kb270cf8f__nm_init() -> Arc<String> {
return Arc::new(String::from("owner"));
}

pub fn k_strata_verification_lean_role_id_4f85ac18_kb270cf8f() -> Arc<String> { __nm_konst(5873255175190535159u64, "k_strata_verification_lean_role_id_4f85ac18_kb270cf8f", k_strata_verification_lean_role_id_4f85ac18_kb270cf8f__nm_init) }

pub fn k_strata_verification_lean_scenarios_64e98561(mut a0: u64) -> Arc<dyn Fn(Big) -> Arc<String>> {
return { let __c0 = a0; (Arc::new(move |_a0: Big| -> Arc<String> { k_strata_verification_lean_scenarios_64e98561_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Big) -> Arc<String>>) };
}

pub fn k_strata_verification_lean_scenarios_64e98561_l_0(mut cp_1: u64, mut a0: Big) -> Arc<String> {
let mut t_2: Tstrata_verification_lean_ScenarioStream = Tstrata_verification_lean_ScenarioStream::__nm_zero();
let mut t_3: Tstd_Tuple2_66602d5b = Tstd_Tuple2_66602d5b::__nm_zero();
t_2 = k_strata_verification_lean_ScenarioStream__1c8a4591(cp_1);
t_3 = k_strata_verification_lean_ScenarioStream__33050b82_u(t_2, a0);
return t_3.f_0;
}

pub fn k_strata_verification_lean_scenarios_64e98561_u(mut a0: u64, mut a1: Big) -> Arc<String> {
let mut t_0: Tstrata_verification_lean_ScenarioStream = Tstrata_verification_lean_ScenarioStream::__nm_zero();
let mut t_1: Tstd_Tuple2_66602d5b = Tstd_Tuple2_66602d5b::__nm_zero();
t_0 = k_strata_verification_lean_ScenarioStream__1c8a4591(a0);
t_1 = k_strata_verification_lean_ScenarioStream__33050b82_u(t_0, a1);
return t_1.f_0;
}

pub fn k_strata_verification_lean_segment_id_df22c6ec_u(mut a0: Tstrata_types_TenantId, mut a1: u64) -> Tstd_Option_34f1e213 {
let mut x_0: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut x_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Big = Big::default();
let mut t_7: u8 = 0u8;
let mut t_8: Big = Big::default();
let mut t_9: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut r_10: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut r_11: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
x_0 = k_strata_verification_lean_segment_ids_b0273b24(a0);
t_1 = __nm_bofu(((a1) as u128));
t_2 = Big::S(1i64);
x_3 = __nm_bsub(t_1, t_2);
t_4 = Big::S(0i64);
t_5 = __nm_blt(x_3.clone(), t_4);
if (t_5) != 0 {
r_11 = k_strata_verification_lean_segment_id_df22c6ec_u_ka93c5594();
} else {
t_6 = __nm_bofu((((x_0.len() as u64)) as u128));
t_7 = __nm_ble(t_6, x_3.clone());
if (t_7) != 0 {
r_10 = k_strata_verification_lean_segment_id_df22c6ec_u_ka93c5594();
} else {
t_8 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_3.clone(), Big::S(0i64))) | (__nm_ble(t_8, x_3.clone())))) != 0 {
__nm_fail("strata.verification.lean.segment_id", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_9 = {x_0}[__nm_ix(((__nm_btos(x_3)) as u64))].clone();
r_10 = Tstd_Option_34f1e213 { v: Arc::new(__nm_Tstd_Option_34f1e213::C1(t_9)) };
}
r_11 = r_10;
}
return r_11;
}

fn k_strata_verification_lean_segment_id_df22c6ec_u_ka93c5594__nm_init() -> Tstd_Option_34f1e213 {
return Tstd_Option_34f1e213 { v: Arc::new(__nm_Tstd_Option_34f1e213::C0) };
}

pub fn k_strata_verification_lean_segment_id_df22c6ec_u_ka93c5594() -> Tstd_Option_34f1e213 { __nm_konst(14428803950775299562u64, "k_strata_verification_lean_segment_id_df22c6ec_u_ka93c5594", k_strata_verification_lean_segment_id_df22c6ec_u_ka93c5594__nm_init) }

pub fn k_strata_verification_lean_segment_ids_b0273b24(mut a0: Tstrata_types_TenantId) -> Arc<Vec<Tstrata_types_SegmentId>> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: u8 = 0u8;
let mut t_2: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: u8 = 0u8;
let mut t_5: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: u8 = 0u8;
let mut t_8: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut r_9: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut r_10: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut r_11: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
t_0 = k_strata_verification_lean_segment_ids_b0273b24_k7342c65c();
t_1 = __nm_seq(&*{a0.f_0.clone()}, &*{t_0});
if (t_1) != 0 {
t_2 = k_strata_verification_lean_segment_ids_b0273b24_k890d62fa();
r_11 = k_strata_verification_lean_numbered_segmen_dce74a26(t_2);
} else {
t_3 = k_strata_verification_lean_segment_ids_b0273b24_k7c107c7f();
t_4 = __nm_seq(&*{a0.f_0.clone()}, &*{t_3});
if (t_4) != 0 {
t_5 = k_strata_verification_lean_segment_ids_b0273b24_ke0c343a0();
r_10 = k_strata_verification_lean_numbered_segmen_dce74a26(t_5);
} else {
t_6 = k_strata_verification_lean_segment_ids_b0273b24_k273bb04c();
t_7 = __nm_seq(&*{a0.f_0}, &*{t_6});
if (t_7) != 0 {
t_8 = k_strata_verification_lean_segment_ids_b0273b24_kf766416d();
r_9 = k_strata_verification_lean_numbered_segmen_dce74a26(t_8);
} else {
r_9 = k_strata_verification_lean_segment_ids_b0273b24_kb7549d6d();
}
r_10 = r_9;
}
r_11 = r_10;
}
return r_11;
}

fn k_strata_verification_lean_segment_ids_b0273b24_k273bb04c__nm_init() -> Arc<String> {
return Arc::new(String::from("t3"));
}

pub fn k_strata_verification_lean_segment_ids_b0273b24_k273bb04c() -> Arc<String> { __nm_konst(1529671112583535775u64, "k_strata_verification_lean_segment_ids_b0273b24_k273bb04c", k_strata_verification_lean_segment_ids_b0273b24_k273bb04c__nm_init) }

fn k_strata_verification_lean_segment_ids_b0273b24_k7342c65c__nm_init() -> Arc<String> {
return Arc::new(String::from("t1"));
}

pub fn k_strata_verification_lean_segment_ids_b0273b24_k7342c65c() -> Arc<String> { __nm_konst(6596720224602450328u64, "k_strata_verification_lean_segment_ids_b0273b24_k7342c65c", k_strata_verification_lean_segment_ids_b0273b24_k7342c65c__nm_init) }

fn k_strata_verification_lean_segment_ids_b0273b24_k7c107c7f__nm_init() -> Arc<String> {
return Arc::new(String::from("t2"));
}

pub fn k_strata_verification_lean_segment_ids_b0273b24_k7c107c7f() -> Arc<String> { __nm_konst(7863272652084730436u64, "k_strata_verification_lean_segment_ids_b0273b24_k7c107c7f", k_strata_verification_lean_segment_ids_b0273b24_k7c107c7f__nm_init) }

fn k_strata_verification_lean_segment_ids_b0273b24_k890d62fa__nm_init() -> Tstrata_types_TenantId {
return Tstrata_types_TenantId { f_0: Arc::new(String::from("t1")) };
}

pub fn k_strata_verification_lean_segment_ids_b0273b24_k890d62fa() -> Tstrata_types_TenantId { __nm_konst(5297469714720909302u64, "k_strata_verification_lean_segment_ids_b0273b24_k890d62fa", k_strata_verification_lean_segment_ids_b0273b24_k890d62fa__nm_init) }

fn k_strata_verification_lean_segment_ids_b0273b24_kb7549d6d__nm_init() -> Arc<Vec<Tstrata_types_SegmentId>> {
return Arc::new(Vec::<Tstrata_types_SegmentId>::new());
}

pub fn k_strata_verification_lean_segment_ids_b0273b24_kb7549d6d() -> Arc<Vec<Tstrata_types_SegmentId>> { __nm_konst(11895163295270416036u64, "k_strata_verification_lean_segment_ids_b0273b24_kb7549d6d", k_strata_verification_lean_segment_ids_b0273b24_kb7549d6d__nm_init) }

fn k_strata_verification_lean_segment_ids_b0273b24_ke0c343a0__nm_init() -> Tstrata_types_TenantId {
return Tstrata_types_TenantId { f_0: Arc::new(String::from("t2")) };
}

pub fn k_strata_verification_lean_segment_ids_b0273b24_ke0c343a0() -> Tstrata_types_TenantId { __nm_konst(5059731625273423566u64, "k_strata_verification_lean_segment_ids_b0273b24_ke0c343a0", k_strata_verification_lean_segment_ids_b0273b24_ke0c343a0__nm_init) }

fn k_strata_verification_lean_segment_ids_b0273b24_kf766416d__nm_init() -> Tstrata_types_TenantId {
return Tstrata_types_TenantId { f_0: Arc::new(String::from("t3")) };
}

pub fn k_strata_verification_lean_segment_ids_b0273b24_kf766416d() -> Tstrata_types_TenantId { __nm_konst(11242843327326963448u64, "k_strata_verification_lean_segment_ids_b0273b24_kf766416d", k_strata_verification_lean_segment_ids_b0273b24_kf766416d__nm_init) }

pub fn k_strata_verification_lean_segment_slot_13cefc47(mut a0: Tstrata_types_SegmentId) -> u64 {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: u64 = 0u64;
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: u64 = 0u64;
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: u64 = 0u64;
let mut t_18: Arc<String> = Arc::new(String::new());
let mut x_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut t_23: u8 = 0u8;
let mut t_24: u64 = 0u64;
let mut t_25: u64 = 0u64;
let mut x_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut t_29: Big = Big::default();
let mut t_30: Big = Big::default();
let mut t_31: u8 = 0u8;
let mut t_32: Big = Big::default();
let mut t_33: Big = Big::default();
let mut t_34: u8 = 0u8;
let mut t_35: Big = Big::default();
let mut t_36: Big = Big::default();
let mut r_37: Big = Big::default();
let mut r_38: Big = Big::default();
let mut x_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: Big = Big::default();
t_0 = a0.f_0.f_0.clone();
t_1 = Big::S(0i64);
t_2 = Big::S(8i64);
t_3 = __nm_bofu(((__nm_sblen(&*{t_0.clone()})) as u128));
if (((__nm_blt(t_1.clone(), Big::S(0i64))) | (((__nm_blt(t_2.clone(), Big::S(0i64))) | (((__nm_blt(t_3.clone(), t_1.clone())) | (__nm_blt(__nm_bsub(t_3.clone(), t_1.clone()), t_2.clone())))))))) != 0 {
__nm_fail("strata.verification.lean.segment_slot", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_4 = (((__nm_btos(t_1.clone())) as u64)).wrapping_add(((__nm_btos(t_2.clone())) as u64));
if ((((((__nm_sbound(&*{t_0.clone()}, ((__nm_btos(t_1.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_0.clone()}, t_4)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean.segment_slot", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_5 = __nm_sslice(&*{t_0}, ((__nm_btos(t_1)) as u64), ((__nm_btos(t_2)) as u64));
t_6 = a0.f_0.f_0.clone();
t_7 = Big::S(9i64);
t_8 = Big::S(4i64);
t_9 = __nm_bofu(((__nm_sblen(&*{t_6.clone()})) as u128));
if (((__nm_blt(t_7.clone(), Big::S(0i64))) | (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), t_7.clone())) | (__nm_blt(__nm_bsub(t_9.clone(), t_7.clone()), t_8.clone())))))))) != 0 {
__nm_fail("strata.verification.lean.segment_slot", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_10 = (((__nm_btos(t_7.clone())) as u64)).wrapping_add(((__nm_btos(t_8.clone())) as u64));
if ((((((__nm_sbound(&*{t_6.clone()}, ((__nm_btos(t_7.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_6.clone()}, t_10)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean.segment_slot", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_11 = __nm_sslice(&*{t_6}, ((__nm_btos(t_7)) as u64), ((__nm_btos(t_8)) as u64));
t_12 = __nm_cat(t_5, &*{t_11});
t_13 = a0.f_0.f_0;
t_14 = Big::S(14i64);
t_15 = Big::S(4i64);
t_16 = __nm_bofu(((__nm_sblen(&*{t_13.clone()})) as u128));
if (((__nm_blt(t_14.clone(), Big::S(0i64))) | (((__nm_blt(t_15.clone(), Big::S(0i64))) | (((__nm_blt(t_16.clone(), t_14.clone())) | (__nm_blt(__nm_bsub(t_16.clone(), t_14.clone()), t_15.clone())))))))) != 0 {
__nm_fail("strata.verification.lean.segment_slot", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_17 = (((__nm_btos(t_14.clone())) as u64)).wrapping_add(((__nm_btos(t_15.clone())) as u64));
if ((((((__nm_sbound(&*{t_13.clone()}, ((__nm_btos(t_14.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_13.clone()}, t_17)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean.segment_slot", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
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
t_32 = Big::S(48i64);
r_38 = __nm_bsub(x_27, t_32);
} else {
t_33 = Big::S(70i64);
t_34 = __nm_ble(x_27.clone(), t_33);
if (t_34) != 0 {
t_35 = Big::S(55i64);
r_37 = __nm_bsub(x_27, t_35);
} else {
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
__nm_fail("strata.verification.lean.segment_slot", &*{Arc::new(String::from("division by zero"))});
} else {
}
t_43 = __nm_bediv(t_41, t_42);
if (((__nm_blt(t_43.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_43.clone())))) != 0 {
__nm_fail("strata.verification.lean.segment_slot", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
return ((__nm_btos(t_43)) as u64);
}

fn k_strata_verification_lean_segment_slot_13cefc47_k8ba32fa9__nm_init() -> Big {
return __nm_blit("18446744073709551616");
}

pub fn k_strata_verification_lean_segment_slot_13cefc47_k8ba32fa9() -> Big { __nm_konst(16172567044704193022u64, "k_strata_verification_lean_segment_slot_13cefc47_k8ba32fa9", k_strata_verification_lean_segment_slot_13cefc47_k8ba32fa9__nm_init) }

pub fn k_strata_verification_lean_set_fixture_led_d538cb8d_u(mut a0: Tstrata_kernel_world_World, mut a1: Tstrata_types_TenantId) -> Tstrata_kernel_world_World {
let mut t_0: Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantId| -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering>>);
let mut x_1: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut r_2: Tstrata_kernel_world_World = Tstrata_kernel_world_World::__nm_zero();
let mut v_3: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_4: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut t_5: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut x_6: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_7: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_8: Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantId| -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering>>);
let mut t_9: Tstd_Map_5d3037b4 = Tstd_Map_5d3037b4::__nm_zero();
let mut r_10: Tstrata_kernel_world_World = Tstrata_kernel_world_World::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_TenantId| -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering> { k_strata_types_TenantId_cmp_d2fee46c(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering>>) };
x_1 = k_std_map_get_ed2bccf9_u(t_0, a0.f_0.clone(), a1.clone());
{ let __nm_s = x_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6085bea9::C0 => {
__nm_fail("strata.verification.lean.set_fixture_ledger", &*{Arc::new(String::from("the fixture tenant exists"))});
r_10 = r_2;
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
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
return Tstrata_types_ObjectTypeId { f_0: Arc::new(String::from("ticket")) };
}

pub fn k_strata_verification_lean_ticket_7ef6042d_k7cc8b8f5() -> Tstrata_types_ObjectTypeId { __nm_konst(10040182210413921585u64, "k_strata_verification_lean_ticket_7ef6042d_k7cc8b8f5", k_strata_verification_lean_ticket_7ef6042d_k7cc8b8f5__nm_init) }

pub fn k_strata_verification_lean_ticket_default_891b2a8f(mut a0: u64) -> Tstd_Option_28e54c83 {
let mut t_0: u8 = 0u8;
let mut r_1: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
t_0 = (((a0) == (1u64)) as u8);
if (t_0) != 0 {
r_1 = k_strata_verification_lean_ticket_default_891b2a8f_kf1d0b601();
} else {
r_1 = k_strata_verification_lean_ticket_default_891b2a8f_k6f5dd005();
}
return r_1;
}

fn k_strata_verification_lean_ticket_default_891b2a8f_k6f5dd005__nm_init() -> Tstd_Option_28e54c83 {
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
}

pub fn k_strata_verification_lean_ticket_default_891b2a8f_k6f5dd005() -> Tstd_Option_28e54c83 { __nm_konst(9952628473215525127u64, "k_strata_verification_lean_ticket_default_891b2a8f_k6f5dd005", k_strata_verification_lean_ticket_default_891b2a8f_k6f5dd005__nm_init) }

fn k_strata_verification_lean_ticket_default_891b2a8f_kf1d0b601__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_1: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::new(String::from("open")))) };
t_1 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_0)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_1)) };
}

pub fn k_strata_verification_lean_ticket_default_891b2a8f_kf1d0b601() -> Tstd_Option_28e54c83 { __nm_konst(3939806631762252009u64, "k_strata_verification_lean_ticket_default_891b2a8f_kf1d0b601", k_strata_verification_lean_ticket_default_891b2a8f_kf1d0b601__nm_init) }

pub fn k_strata_verification_lean_ticket_field_de_07e92ab4(mut a0: u64) -> Tstrata_types_FieldDef {
let mut t_0: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Big = Big::default();
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_6: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_7: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_8: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut t_9: Tstd_Option_256324a5 = Tstd_Option_256324a5::__nm_zero();
let mut t_10: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
t_0 = k_strata_verification_lean_field_id_86ce08b0(a0);
t_1 = k_strata_verification_lean_ticket_field_de_07e92ab4_k6fa166ac();
t_2 = __nm_bofu(((a0) as u128));
t_3 = __nm_bdec(t_2);
t_4 = __nm_cat(t_1, &*{t_3});
t_5 = k_strata_verification_lean_ticket_field_ty_22b99f83(a0);
t_6 = k_strata_verification_lean_ticket_default_891b2a8f(a0);
t_7 = k_strata_verification_lean_ticket_read_f7fe26b5(a0);
t_8 = k_strata_verification_lean_ticket_field_de_07e92ab4_k03a73f0e();
t_9 = k_strata_verification_lean_ticket_field_de_07e92ab4_k4758b91a();
t_10 = k_strata_verification_lean_ticket_field_de_07e92ab4_kfa33e0cd();
return Tstrata_types_FieldDef { f_0: t_0, f_1: t_4, f_2: t_5, f_3: 0u8, f_4: 0u8, f_5: t_6, f_6: t_7, f_7: t_8, f_8: t_9, f_9: t_10 };
}

fn k_strata_verification_lean_ticket_field_de_07e92ab4_k03a73f0e__nm_init() -> Tstd_Option_d492c3dc {
return Tstd_Option_d492c3dc { v: Arc::new(__nm_Tstd_Option_d492c3dc::C0) };
}

pub fn k_strata_verification_lean_ticket_field_de_07e92ab4_k03a73f0e() -> Tstd_Option_d492c3dc { __nm_konst(12973537108994618192u64, "k_strata_verification_lean_ticket_field_de_07e92ab4_k03a73f0e", k_strata_verification_lean_ticket_field_de_07e92ab4_k03a73f0e__nm_init) }

fn k_strata_verification_lean_ticket_field_de_07e92ab4_k4758b91a__nm_init() -> Tstd_Option_256324a5 {
return Tstd_Option_256324a5 { v: Arc::new(__nm_Tstd_Option_256324a5::C0) };
}

pub fn k_strata_verification_lean_ticket_field_de_07e92ab4_k4758b91a() -> Tstd_Option_256324a5 { __nm_konst(5907998084383912833u64, "k_strata_verification_lean_ticket_field_de_07e92ab4_k4758b91a", k_strata_verification_lean_ticket_field_de_07e92ab4_k4758b91a__nm_init) }

fn k_strata_verification_lean_ticket_field_de_07e92ab4_k6fa166ac__nm_init() -> Arc<String> {
return Arc::new(String::from("f"));
}

pub fn k_strata_verification_lean_ticket_field_de_07e92ab4_k6fa166ac() -> Arc<String> { __nm_konst(12155049650916949334u64, "k_strata_verification_lean_ticket_field_de_07e92ab4_k6fa166ac", k_strata_verification_lean_ticket_field_de_07e92ab4_k6fa166ac__nm_init) }

fn k_strata_verification_lean_ticket_field_de_07e92ab4_kfa33e0cd__nm_init() -> Tstd_Option_28e54c83 {
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
}

pub fn k_strata_verification_lean_ticket_field_de_07e92ab4_kfa33e0cd() -> Tstd_Option_28e54c83 { __nm_konst(18278939131316056890u64, "k_strata_verification_lean_ticket_field_de_07e92ab4_kfa33e0cd", k_strata_verification_lean_ticket_field_de_07e92ab4_kfa33e0cd__nm_init) }

pub fn k_strata_verification_lean_ticket_field_ty_22b99f83(mut a0: u64) -> Tstrata_types_FieldType {
let mut t_0: u8 = 0u8;
let mut r_1: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
t_0 = (((a0) == (2u64)) as u8);
if (t_0) != 0 {
r_1 = k_strata_verification_lean_ticket_field_ty_22b99f83_kf7327bbf();
} else {
r_1 = k_strata_verification_lean_ticket_field_ty_22b99f83_k4bb18281();
}
return r_1;
}

fn k_strata_verification_lean_ticket_field_ty_22b99f83_k4bb18281__nm_init() -> Tstrata_types_FieldType {
return Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C0) };
}

pub fn k_strata_verification_lean_ticket_field_ty_22b99f83_k4bb18281() -> Tstrata_types_FieldType { __nm_konst(5531461128881932689u64, "k_strata_verification_lean_ticket_field_ty_22b99f83_k4bb18281", k_strata_verification_lean_ticket_field_ty_22b99f83_k4bb18281__nm_init) }

fn k_strata_verification_lean_ticket_field_ty_22b99f83_kf7327bbf__nm_init() -> Tstrata_types_FieldType {
return Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C1) };
}

pub fn k_strata_verification_lean_ticket_field_ty_22b99f83_kf7327bbf() -> Tstrata_types_FieldType { __nm_konst(7456658388103512335u64, "k_strata_verification_lean_ticket_field_ty_22b99f83_kf7327bbf", k_strata_verification_lean_ticket_field_ty_22b99f83_kf7327bbf__nm_init) }

pub fn k_strata_verification_lean_ticket_read_f7fe26b5(mut a0: u64) -> Tstd_Option_28e54c83 {
let mut t_0: u8 = 0u8;
let mut r_1: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
t_0 = (((a0) == (3u64)) as u8);
if (t_0) != 0 {
r_1 = k_strata_verification_lean_ticket_read_f7fe26b5_k287499d0();
} else {
r_1 = k_strata_verification_lean_ticket_read_f7fe26b5_k4fd73879();
}
return r_1;
}

fn k_strata_verification_lean_ticket_read_f7fe26b5_k287499d0__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_2: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_3: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_5: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
t_0 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C5) };
t_1 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_1, Arc::new(String::from("f02")))) };
t_3 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2((1u64 as i64))) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_3)) };
t_5 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_0, t_2, t_4)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_5)) };
}

pub fn k_strata_verification_lean_ticket_read_f7fe26b5_k287499d0() -> Tstd_Option_28e54c83 { __nm_konst(2805875195475152556u64, "k_strata_verification_lean_ticket_read_f7fe26b5_k287499d0", k_strata_verification_lean_ticket_read_f7fe26b5_k287499d0__nm_init) }

fn k_strata_verification_lean_ticket_read_f7fe26b5_k4fd73879__nm_init() -> Tstd_Option_28e54c83 {
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
}

pub fn k_strata_verification_lean_ticket_read_f7fe26b5_k4fd73879() -> Tstd_Option_28e54c83 { __nm_konst(7302577685562729253u64, "k_strata_verification_lean_ticket_read_f7fe26b5_k4fd73879", k_strata_verification_lean_ticket_read_f7fe26b5_k4fd73879__nm_init) }

pub fn k_strata_verification_lean_ticket_workflow_6507c30f(mut a0: u8) -> Tstrata_types_WorkflowDef {
let mut t_0: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_2: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_3: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_4: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_5: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_types_WorkflowTransition>> = Arc::new(Vec::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_11: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_12: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_13: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_14: Tstrata_types_WorkflowTransition = Tstrata_types_WorkflowTransition::__nm_zero();
let mut t_15: Arc<Vec<Tstrata_types_WorkflowTransition>> = Arc::new(Vec::new());
let mut t_16: Tstrata_types_WorkflowTransition = Tstrata_types_WorkflowTransition::__nm_zero();
let mut t_17: Arc<Vec<Tstrata_types_WorkflowTransition>> = Arc::new(Vec::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_22: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_23: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_24: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_25: Tstrata_types_WorkflowTransition = Tstrata_types_WorkflowTransition::__nm_zero();
let mut t_26: Arc<Vec<Tstrata_types_WorkflowTransition>> = Arc::new(Vec::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_31: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_32: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_33: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_34: Tstrata_types_WorkflowTransition = Tstrata_types_WorkflowTransition::__nm_zero();
let mut t_35: Arc<Vec<Tstrata_types_WorkflowTransition>> = Arc::new(Vec::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_40: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_41: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_42: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_43: Tstrata_types_WorkflowTransition = Tstrata_types_WorkflowTransition::__nm_zero();
let mut t_44: Arc<Vec<Tstrata_types_WorkflowTransition>> = Arc::new(Vec::new());
t_0 = k_strata_verification_lean_ticket_workflow_6507c30f_kde1bcf06();
t_1 = k_strata_verification_lean_ticket_7ef6042d(0u8);
t_2 = k_strata_verification_lean_field_id_86ce08b0(1u64);
t_3 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_4 = k_strata_verification_lean_ticket_workflow_6507c30f_k2f510c4b();
t_5 = k_std_set_of_array_7ceb5b19_u(t_3, t_4);
t_6 = k_strata_verification_lean_ticket_workflow_6507c30f_kd6b55f44();
t_7 = k_strata_verification_lean_ticket_workflow_6507c30f_kc9483b7d();
t_8 = k_strata_verification_lean_ticket_workflow_6507c30f_k14f7ded6();
t_9 = k_strata_verification_lean_ticket_workflow_6507c30f_k871ae3ce();
t_10 = k_strata_verification_lean_ticket_workflow_6507c30f_k787aeaf3();
t_11 = k_strata_verification_lean_field_id_86ce08b0(3u64);
t_12 = k_strata_verification_lean_ticket_workflow_6507c30f_k5a82a617();
t_13 = k_std_map_singleton_a2936b29_u(t_11, t_12);
t_14 = Tstrata_types_WorkflowTransition { f_0: t_7, f_1: t_8, f_2: t_9, f_3: t_10, f_4: t_13 };
t_15 = { let mut __t = t_6; let __v = t_14; __nm_push("strata.verification.lean.ticket_workflow", &mut __t, __v); __t };
t_16 = k_strata_verification_lean_ticket_workflow_6507c30f_kc741de6a();
t_17 = { let mut __t = t_15; let __v = t_16; __nm_push("strata.verification.lean.ticket_workflow", &mut __t, __v); __t };
t_18 = k_strata_verification_lean_ticket_workflow_6507c30f_k434bee4d();
t_19 = k_strata_verification_lean_ticket_workflow_6507c30f_k14f7ded6();
t_20 = k_strata_verification_lean_ticket_workflow_6507c30f_k8fd55d94();
t_21 = k_strata_verification_lean_ticket_workflow_6507c30f_k1987aeb6();
t_22 = k_strata_verification_lean_field_id_86ce08b0(2u64);
t_23 = k_strata_verification_lean_ticket_workflow_6507c30f_k8cde6cba();
t_24 = k_std_map_singleton_a2936b29_u(t_22, t_23);
t_25 = Tstrata_types_WorkflowTransition { f_0: t_18, f_1: t_19, f_2: t_20, f_3: t_21, f_4: t_24 };
t_26 = { let mut __t = t_17; let __v = t_25; __nm_push("strata.verification.lean.ticket_workflow", &mut __t, __v); __t };
t_27 = k_strata_verification_lean_ticket_workflow_6507c30f_k9a3e08d9();
t_28 = k_strata_verification_lean_ticket_workflow_6507c30f_k871ae3ce();
t_29 = k_strata_verification_lean_ticket_workflow_6507c30f_k8fd55d94();
t_30 = k_strata_verification_lean_ticket_workflow_6507c30f_ka9da684e();
t_31 = k_strata_verification_lean_field_id_86ce08b0(3u64);
t_32 = k_strata_verification_lean_ticket_workflow_6507c30f_k5d0c8308();
t_33 = k_std_map_singleton_a2936b29_u(t_31, t_32);
t_34 = Tstrata_types_WorkflowTransition { f_0: t_27, f_1: t_28, f_2: t_29, f_3: t_30, f_4: t_33 };
t_35 = { let mut __t = t_26; let __v = t_34; __nm_push("strata.verification.lean.ticket_workflow", &mut __t, __v); __t };
t_36 = k_strata_verification_lean_ticket_workflow_6507c30f_k0b1b333e();
t_37 = k_strata_verification_lean_ticket_workflow_6507c30f_k14f7ded6();
t_38 = k_strata_verification_lean_ticket_workflow_6507c30f_kff8105cf();
t_39 = k_strata_verification_lean_ticket_workflow_6507c30f_ka9da684e();
t_40 = k_strata_verification_lean_field_id_86ce08b0(2u64);
t_41 = k_strata_verification_lean_ticket_workflow_6507c30f_k3dad259d();
t_42 = k_std_map_singleton_a2936b29_u(t_40, t_41);
t_43 = Tstrata_types_WorkflowTransition { f_0: t_36, f_1: t_37, f_2: t_38, f_3: t_39, f_4: t_42 };
t_44 = { let mut __t = t_35; let __v = t_43; __nm_push("strata.verification.lean.ticket_workflow", &mut __t, __v); __t };
return Tstrata_types_WorkflowDef { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_5, f_4: t_44 };
}

fn k_strata_verification_lean_ticket_workflow_6507c30f_k0b1b333e__nm_init() -> Arc<String> {
return Arc::new(String::from("escalate"));
}

pub fn k_strata_verification_lean_ticket_workflow_6507c30f_k0b1b333e() -> Arc<String> { __nm_konst(11698675168389421683u64, "k_strata_verification_lean_ticket_workflow_6507c30f_k0b1b333e", k_strata_verification_lean_ticket_workflow_6507c30f_k0b1b333e__nm_init) }

fn k_strata_verification_lean_ticket_workflow_6507c30f_k14f7ded6__nm_init() -> Arc<String> {
return Arc::new(String::from("open"));
}

pub fn k_strata_verification_lean_ticket_workflow_6507c30f_k14f7ded6() -> Arc<String> { __nm_konst(11906036802207844966u64, "k_strata_verification_lean_ticket_workflow_6507c30f_k14f7ded6", k_strata_verification_lean_ticket_workflow_6507c30f_k14f7ded6__nm_init) }

fn k_strata_verification_lean_ticket_workflow_6507c30f_k1987aeb6__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_1: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_2: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
t_0 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C1) };
t_1 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_0, Arc::new(String::from("f02")))) };
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C12(t_1)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_2)) };
}

pub fn k_strata_verification_lean_ticket_workflow_6507c30f_k1987aeb6() -> Tstd_Option_28e54c83 { __nm_konst(12981717910338756714u64, "k_strata_verification_lean_ticket_workflow_6507c30f_k1987aeb6", k_strata_verification_lean_ticket_workflow_6507c30f_k1987aeb6__nm_init) }

fn k_strata_verification_lean_ticket_workflow_6507c30f_k2f510c4b__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = Arc::new(String::from("open")); __nm_push("strata.verification.lean.ticket_workflow", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_ticket_workflow_6507c30f_k2f510c4b() -> Arc<Vec<Arc<String>>> { __nm_konst(5225658106776917946u64, "k_strata_verification_lean_ticket_workflow_6507c30f_k2f510c4b", k_strata_verification_lean_ticket_workflow_6507c30f_k2f510c4b__nm_init) }

fn k_strata_verification_lean_ticket_workflow_6507c30f_k3dad259d__nm_init() -> Tstrata_types_Expr {
let mut t_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2((9u64 as i64))) };
return Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_0)) };
}

pub fn k_strata_verification_lean_ticket_workflow_6507c30f_k3dad259d() -> Tstrata_types_Expr { __nm_konst(17683726144698000804u64, "k_strata_verification_lean_ticket_workflow_6507c30f_k3dad259d", k_strata_verification_lean_ticket_workflow_6507c30f_k3dad259d__nm_init) }

fn k_strata_verification_lean_ticket_workflow_6507c30f_k434bee4d__nm_init() -> Arc<String> {
return Arc::new(String::from("archive"));
}

pub fn k_strata_verification_lean_ticket_workflow_6507c30f_k434bee4d() -> Arc<String> { __nm_konst(18258520397493947945u64, "k_strata_verification_lean_ticket_workflow_6507c30f_k434bee4d", k_strata_verification_lean_ticket_workflow_6507c30f_k434bee4d__nm_init) }

fn k_strata_verification_lean_ticket_workflow_6507c30f_k5a82a617__nm_init() -> Tstrata_types_Expr {
let mut t_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::new(String::from("shipped")))) };
return Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_0)) };
}

pub fn k_strata_verification_lean_ticket_workflow_6507c30f_k5a82a617() -> Tstrata_types_Expr { __nm_konst(9130503074570046262u64, "k_strata_verification_lean_ticket_workflow_6507c30f_k5a82a617", k_strata_verification_lean_ticket_workflow_6507c30f_k5a82a617__nm_init) }

fn k_strata_verification_lean_ticket_workflow_6507c30f_k5d0c8308__nm_init() -> Tstrata_types_Expr {
let mut t_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::new(String::from("archived")))) };
return Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_0)) };
}

pub fn k_strata_verification_lean_ticket_workflow_6507c30f_k5d0c8308() -> Tstrata_types_Expr { __nm_konst(15771179118034021212u64, "k_strata_verification_lean_ticket_workflow_6507c30f_k5d0c8308", k_strata_verification_lean_ticket_workflow_6507c30f_k5d0c8308__nm_init) }

fn k_strata_verification_lean_ticket_workflow_6507c30f_k787aeaf3__nm_init() -> Tstd_Option_28e54c83 {
let mut t_0: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_2: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_3: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_5: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
t_0 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C5) };
t_1 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C2) };
t_2 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_1, Arc::new(String::from("f02")))) };
t_3 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2((1u64 as i64))) };
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_3)) };
t_5 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(t_0, t_2, t_4)) };
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C1(t_5)) };
}

pub fn k_strata_verification_lean_ticket_workflow_6507c30f_k787aeaf3() -> Tstd_Option_28e54c83 { __nm_konst(12607274169802409686u64, "k_strata_verification_lean_ticket_workflow_6507c30f_k787aeaf3", k_strata_verification_lean_ticket_workflow_6507c30f_k787aeaf3__nm_init) }

fn k_strata_verification_lean_ticket_workflow_6507c30f_k871ae3ce__nm_init() -> Arc<String> {
return Arc::new(String::from("closed"));
}

pub fn k_strata_verification_lean_ticket_workflow_6507c30f_k871ae3ce() -> Arc<String> { __nm_konst(11644968994924603504u64, "k_strata_verification_lean_ticket_workflow_6507c30f_k871ae3ce", k_strata_verification_lean_ticket_workflow_6507c30f_k871ae3ce__nm_init) }

fn k_strata_verification_lean_ticket_workflow_6507c30f_k8cde6cba__nm_init() -> Tstrata_types_Expr {
let mut t_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2((0u64 as i64))) };
return Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(t_0)) };
}

pub fn k_strata_verification_lean_ticket_workflow_6507c30f_k8cde6cba() -> Tstrata_types_Expr { __nm_konst(6087916452797459408u64, "k_strata_verification_lean_ticket_workflow_6507c30f_k8cde6cba", k_strata_verification_lean_ticket_workflow_6507c30f_k8cde6cba__nm_init) }

fn k_strata_verification_lean_ticket_workflow_6507c30f_k8fd55d94__nm_init() -> Arc<String> {
return Arc::new(String::from("archived"));
}

pub fn k_strata_verification_lean_ticket_workflow_6507c30f_k8fd55d94() -> Arc<String> { __nm_konst(6788105715271096235u64, "k_strata_verification_lean_ticket_workflow_6507c30f_k8fd55d94", k_strata_verification_lean_ticket_workflow_6507c30f_k8fd55d94__nm_init) }

fn k_strata_verification_lean_ticket_workflow_6507c30f_k9a3e08d9__nm_init() -> Arc<String> {
return Arc::new(String::from("archive_closed"));
}

pub fn k_strata_verification_lean_ticket_workflow_6507c30f_k9a3e08d9() -> Arc<String> { __nm_konst(3795906919277032984u64, "k_strata_verification_lean_ticket_workflow_6507c30f_k9a3e08d9", k_strata_verification_lean_ticket_workflow_6507c30f_k9a3e08d9__nm_init) }

fn k_strata_verification_lean_ticket_workflow_6507c30f_ka9da684e__nm_init() -> Tstd_Option_28e54c83 {
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
}

pub fn k_strata_verification_lean_ticket_workflow_6507c30f_ka9da684e() -> Tstd_Option_28e54c83 { __nm_konst(15779210901450951757u64, "k_strata_verification_lean_ticket_workflow_6507c30f_ka9da684e", k_strata_verification_lean_ticket_workflow_6507c30f_ka9da684e__nm_init) }

fn k_strata_verification_lean_ticket_workflow_6507c30f_kc741de6a__nm_init() -> Tstrata_types_WorkflowTransition {
let mut t_0: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_1: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
t_0 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_1 = k_std_map_empty_d25071cb();
return Tstrata_types_WorkflowTransition { f_0: Arc::new(String::from("reopen")), f_1: Arc::new(String::from("closed")), f_2: Arc::new(String::from("open")), f_3: t_0, f_4: t_1 };
}

pub fn k_strata_verification_lean_ticket_workflow_6507c30f_kc741de6a() -> Tstrata_types_WorkflowTransition { __nm_konst(18217569365743423219u64, "k_strata_verification_lean_ticket_workflow_6507c30f_kc741de6a", k_strata_verification_lean_ticket_workflow_6507c30f_kc741de6a__nm_init) }

fn k_strata_verification_lean_ticket_workflow_6507c30f_kc9483b7d__nm_init() -> Arc<String> {
return Arc::new(String::from("ship"));
}

pub fn k_strata_verification_lean_ticket_workflow_6507c30f_kc9483b7d() -> Arc<String> { __nm_konst(9822890338317773303u64, "k_strata_verification_lean_ticket_workflow_6507c30f_kc9483b7d", k_strata_verification_lean_ticket_workflow_6507c30f_kc9483b7d__nm_init) }

fn k_strata_verification_lean_ticket_workflow_6507c30f_kd6b55f44__nm_init() -> Arc<Vec<Tstrata_types_WorkflowTransition>> {
return Arc::new(Vec::<Tstrata_types_WorkflowTransition>::new());
}

pub fn k_strata_verification_lean_ticket_workflow_6507c30f_kd6b55f44() -> Arc<Vec<Tstrata_types_WorkflowTransition>> { __nm_konst(9892714258103239366u64, "k_strata_verification_lean_ticket_workflow_6507c30f_kd6b55f44", k_strata_verification_lean_ticket_workflow_6507c30f_kd6b55f44__nm_init) }

fn k_strata_verification_lean_ticket_workflow_6507c30f_kde1bcf06__nm_init() -> Tstrata_types_WorkflowId {
return Tstrata_types_WorkflowId { f_0: Arc::new(String::from("ticket_flow")) };
}

pub fn k_strata_verification_lean_ticket_workflow_6507c30f_kde1bcf06() -> Tstrata_types_WorkflowId { __nm_konst(18228252133032910408u64, "k_strata_verification_lean_ticket_workflow_6507c30f_kde1bcf06", k_strata_verification_lean_ticket_workflow_6507c30f_kde1bcf06__nm_init) }

fn k_strata_verification_lean_ticket_workflow_6507c30f_kff8105cf__nm_init() -> Arc<String> {
return Arc::new(String::from("escalated"));
}

pub fn k_strata_verification_lean_ticket_workflow_6507c30f_kff8105cf() -> Arc<String> { __nm_konst(13259993359307211893u64, "k_strata_verification_lean_ticket_workflow_6507c30f_kff8105cf", k_strata_verification_lean_ticket_workflow_6507c30f_kff8105cf__nm_init) }

pub fn k_strata_verification_lean_value_token_911cc50d_u(mut a0: Tstrata_verification_lean_Lcg, mut a1: u64) -> Tstd_Tuple2_66af64d6 {
let mut t_0: Tstd_Tuple2_4d246892 = Tstd_Tuple2_4d246892::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: u8 = 0u8;
let mut t_3: Tstd_Tuple2_4d246892 = Tstd_Tuple2_4d246892::__nm_zero();
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut r_6: Tstd_Tuple2_4d246892 = Tstd_Tuple2_4d246892::__nm_zero();
let mut r_7: Tstd_Tuple2_4d246892 = Tstd_Tuple2_4d246892::__nm_zero();
let mut r_8: Tstd_Tuple2_4d246892 = Tstd_Tuple2_4d246892::__nm_zero();
let mut r_9: Tstd_Tuple2_4d246892 = Tstd_Tuple2_4d246892::__nm_zero();
let mut x_10: Tstd_Tuple2_4d246892 = Tstd_Tuple2_4d246892::__nm_zero();
let mut t_11: u8 = 0u8;
let mut t_12: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_13: Tstd_Tuple2_66af64d6 = Tstd_Tuple2_66af64d6::__nm_zero();
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: u8 = 0u8;
let mut t_17: Tstd_Tuple2_4d246892 = Tstd_Tuple2_4d246892::__nm_zero();
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Big = Big::default();
let mut t_20: i64 = 0i64;
let mut t_21: i64 = 0i64;
let mut t_22: Big = Big::default();
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: u8 = 0u8;
let mut t_26: Tstd_Tuple2_4d246892 = Tstd_Tuple2_4d246892::__nm_zero();
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Big = Big::default();
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut r_32: Tstd_Tuple2_66af64d6 = Tstd_Tuple2_66af64d6::__nm_zero();
let mut r_33: Tstd_Tuple2_66af64d6 = Tstd_Tuple2_66af64d6::__nm_zero();
let mut r_34: Tstd_Tuple2_66af64d6 = Tstd_Tuple2_66af64d6::__nm_zero();
t_0 = k_strata_verification_lean_Lcg_below_48a167a6_u(a0, 10u64);
t_1 = (((t_0.f_0.clone()) == (0u64)) as u8);
if (t_1) != 0 {
r_9 = Tstd_Tuple2_4d246892 { f_0: 3u64, f_1: t_0.f_1 };
} else {
t_2 = (((t_0.f_0) == (1u64)) as u8);
if (t_2) != 0 {
t_3 = k_strata_verification_lean_Lcg_below_48a167a6_u(t_0.f_1, 3u64);
r_8 = Tstd_Tuple2_4d246892 { f_0: t_3.f_0, f_1: t_3.f_1 };
} else {
t_4 = (((a1) == (1u64)) as u8);
if (t_4) != 0 {
r_7 = Tstd_Tuple2_4d246892 { f_0: 0u64, f_1: t_0.f_1 };
} else {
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
t_12 = k_strata_verification_lean_value_token_911cc50d_u_ke3e9352d();
t_13 = k_strata_verification_lean_Lcg_pick_65d4f4b8_u(x_10.f_1, t_12);
t_14 = k_strata_verification_lean_value_token_911cc50d_u_k02cf1934();
t_15 = __nm_cat(t_14, &*{t_13.f_0});
r_34 = Tstd_Tuple2_66af64d6 { f_0: t_15, f_1: t_13.f_1 };
} else {
t_16 = (((x_10.f_0.clone()) == (1u64)) as u8);
if (t_16) != 0 {
t_17 = k_strata_verification_lean_Lcg_below_48a167a6_u(x_10.f_1, 40u64);
t_18 = k_strata_verification_lean_value_token_911cc50d_u_k47a60506();
t_19 = __nm_bofu(((t_17.f_0) as u128));
if (((__nm_blt(t_19.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_19.clone())))) != 0 {
__nm_fail("strata.verification.lean.value_token", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_20 = ((__nm_btos(t_19)) as i64);
t_21 = (t_20).wrapping_sub((5u64 as i64));
if ((((((((t_20) ^ ((5u64 as i64)))) & (((t_20) ^ (t_21))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.verification.lean.value_token", &*{Arc::new(String::from("i64 overflow"))});
} else {
}
t_22 = __nm_bofs(((t_21) as i128));
t_23 = __nm_bdec(t_22);
t_24 = __nm_cat(t_18, &*{t_23});
r_33 = Tstd_Tuple2_66af64d6 { f_0: t_24, f_1: t_17.f_1 };
} else {
t_25 = (((x_10.f_0) == (2u64)) as u8);
if (t_25) != 0 {
t_26 = k_strata_verification_lean_Lcg_below_48a167a6_u(x_10.f_1, 2u64);
t_27 = k_strata_verification_lean_value_token_911cc50d_u_kc097a69b();
t_28 = __nm_bofu(((t_26.f_0) as u128));
t_29 = __nm_bdec(t_28);
t_30 = __nm_cat(t_27, &*{t_29});
r_32 = Tstd_Tuple2_66af64d6 { f_0: t_30, f_1: t_26.f_1 };
} else {
t_31 = k_strata_verification_lean_value_token_911cc50d_u_k0da4be70();
r_32 = Tstd_Tuple2_66af64d6 { f_0: t_31, f_1: x_10.f_1 };
}
r_33 = r_32;
}
r_34 = r_33;
}
return r_34;
}

fn k_strata_verification_lean_value_token_911cc50d_u_k02cf1934__nm_init() -> Arc<String> {
return Arc::new(String::from("s:"));
}

pub fn k_strata_verification_lean_value_token_911cc50d_u_k02cf1934() -> Arc<String> { __nm_konst(6973628669657525238u64, "k_strata_verification_lean_value_token_911cc50d_u_k02cf1934", k_strata_verification_lean_value_token_911cc50d_u_k02cf1934__nm_init) }

fn k_strata_verification_lean_value_token_911cc50d_u_k0da4be70__nm_init() -> Arc<String> {
return Arc::new(String::from("n"));
}

pub fn k_strata_verification_lean_value_token_911cc50d_u_k0da4be70() -> Arc<String> { __nm_konst(10814823183845817699u64, "k_strata_verification_lean_value_token_911cc50d_u_k0da4be70", k_strata_verification_lean_value_token_911cc50d_u_k0da4be70__nm_init) }

fn k_strata_verification_lean_value_token_911cc50d_u_k47a60506__nm_init() -> Arc<String> {
return Arc::new(String::from("i:"));
}

pub fn k_strata_verification_lean_value_token_911cc50d_u_k47a60506() -> Arc<String> { __nm_konst(4553910368671191761u64, "k_strata_verification_lean_value_token_911cc50d_u_k47a60506", k_strata_verification_lean_value_token_911cc50d_u_k47a60506__nm_init) }

fn k_strata_verification_lean_value_token_911cc50d_u_kc097a69b__nm_init() -> Arc<String> {
return Arc::new(String::from("b:"));
}

pub fn k_strata_verification_lean_value_token_911cc50d_u_kc097a69b() -> Arc<String> { __nm_konst(12188972179514149333u64, "k_strata_verification_lean_value_token_911cc50d_u_kc097a69b", k_strata_verification_lean_value_token_911cc50d_u_kc097a69b__nm_init) }

fn k_strata_verification_lean_value_token_911cc50d_u_ke3e9352d__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("oak")); __nm_push("strata.verification.lean.value_token", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("ash")); __nm_push("strata.verification.lean.value_token", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = Arc::new(String::from("elm")); __nm_push("strata.verification.lean.value_token", &mut __t, __v); __t };
t_4 = { let mut __t = t_3; let __v = Arc::new(String::from("fir")); __nm_push("strata.verification.lean.value_token", &mut __t, __v); __t };
return { let mut __t = t_4; let __v = Arc::new(String::from("yew")); __nm_push("strata.verification.lean.value_token", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_value_token_911cc50d_u_ke3e9352d() -> Arc<Vec<Arc<String>>> { __nm_konst(2921220750987712711u64, "k_strata_verification_lean_value_token_911cc50d_u_ke3e9352d", k_strata_verification_lean_value_token_911cc50d_u_ke3e9352d__nm_init) }

pub fn k_strata_verification_lean_with_aggregates_65473b46(mut a0: Tstrata_types_SchemaChange) -> Tstrata_types_SchemaChange {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Arc<String> = Arc::new(String::new());
let mut v_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_3: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_5: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_6: Arc<String> = Arc::new(String::new());
let mut v_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_8: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_9: u8 = 0u8;
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_12: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_13: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut v_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_15: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_16: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_17: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_18: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_19: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_20: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_21: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_22: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_23: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut x_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: u8 = 0u8;
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: u8 = 0u8;
let mut t_29: u8 = 0u8;
let mut t_30: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_31: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Tstrata_types_Result_3fb97f13 = Tstrata_types_Result_3fb97f13::__nm_zero();
let mut v_34: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut v_35: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_36: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut r_37: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_38: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_39: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_40: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_41: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_42: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_43: Tstd_Option_d2b846bf = Tstd_Option_d2b846bf::__nm_zero();
let mut t_44: Tstd_Option_2ff8609c = Tstd_Option_2ff8609c::__nm_zero();
let mut t_45: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_46: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Tstrata_types_Result_3fb97f13 = Tstrata_types_Result_3fb97f13::__nm_zero();
let mut v_49: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut v_50: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_51: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut r_52: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_53: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_54: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_55: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_56: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_57: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_58: Tstd_Option_d2b846bf = Tstd_Option_d2b846bf::__nm_zero();
let mut t_59: Tstd_Option_2ff8609c = Tstd_Option_2ff8609c::__nm_zero();
let mut t_60: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_61: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Tstrata_types_Result_3fb97f13 = Tstrata_types_Result_3fb97f13::__nm_zero();
let mut v_64: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut v_65: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_66: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut r_67: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_68: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_69: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_70: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_71: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_72: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_73: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_74: Tstd_Option_d2b846bf = Tstd_Option_d2b846bf::__nm_zero();
let mut t_75: Tstd_Option_2ff8609c = Tstd_Option_2ff8609c::__nm_zero();
let mut t_76: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_77: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Tstrata_types_Result_3fb97f13 = Tstrata_types_Result_3fb97f13::__nm_zero();
let mut v_80: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut v_81: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_82: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut r_83: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_84: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_85: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_86: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_87: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_88: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_89: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_90: Tstd_Option_d2b846bf = Tstd_Option_d2b846bf::__nm_zero();
let mut t_91: Tstd_Option_2ff8609c = Tstd_Option_2ff8609c::__nm_zero();
let mut t_92: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_93: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: Tstrata_types_Result_3fb97f13 = Tstrata_types_Result_3fb97f13::__nm_zero();
let mut v_96: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut v_97: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_98: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut r_99: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_100: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_101: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_102: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_103: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_104: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_105: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_106: Tstd_Option_d2b846bf = Tstd_Option_d2b846bf::__nm_zero();
let mut t_107: Tstd_Option_2ff8609c = Tstd_Option_2ff8609c::__nm_zero();
let mut t_108: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_109: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_110: Arc<String> = Arc::new(String::new());
let mut t_111: Tstrata_types_Result_3fb97f13 = Tstrata_types_Result_3fb97f13::__nm_zero();
let mut v_112: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut v_113: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_114: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut r_115: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_116: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_117: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_118: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_119: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_120: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_121: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_122: Tstd_Option_d2b846bf = Tstd_Option_d2b846bf::__nm_zero();
let mut t_123: Tstd_Option_2ff8609c = Tstd_Option_2ff8609c::__nm_zero();
let mut t_124: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_125: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_126: Arc<String> = Arc::new(String::new());
let mut t_127: Tstrata_types_Result_3fb97f13 = Tstrata_types_Result_3fb97f13::__nm_zero();
let mut v_128: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut v_129: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_130: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut r_131: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_132: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_133: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_134: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_135: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_136: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_137: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_138: Tstd_Option_d2b846bf = Tstd_Option_d2b846bf::__nm_zero();
let mut t_139: Tstd_Option_2ff8609c = Tstd_Option_2ff8609c::__nm_zero();
let mut t_140: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_141: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_142: Arc<String> = Arc::new(String::new());
let mut t_143: u8 = 0u8;
let mut t_144: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_145: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_146: Arc<String> = Arc::new(String::new());
let mut t_147: Tstrata_types_Result_3fb97f13 = Tstrata_types_Result_3fb97f13::__nm_zero();
let mut v_148: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut v_149: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_150: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut r_151: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_152: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_153: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_154: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_155: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_156: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_157: Tstd_Option_d2b846bf = Tstd_Option_d2b846bf::__nm_zero();
let mut t_158: Tstd_Option_2ff8609c = Tstd_Option_2ff8609c::__nm_zero();
let mut t_159: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_160: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_161: Arc<String> = Arc::new(String::new());
let mut t_162: Tstrata_types_Result_3fb97f13 = Tstrata_types_Result_3fb97f13::__nm_zero();
let mut v_163: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut v_164: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_165: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut r_166: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_167: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_168: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_169: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_170: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_171: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_172: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_173: Tstd_Option_d2b846bf = Tstd_Option_d2b846bf::__nm_zero();
let mut t_174: Tstd_Option_2ff8609c = Tstd_Option_2ff8609c::__nm_zero();
let mut t_175: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_176: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_177: Arc<String> = Arc::new(String::new());
let mut t_178: u8 = 0u8;
let mut t_179: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_180: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_181: Arc<String> = Arc::new(String::new());
let mut t_182: Tstrata_types_Result_3fb97f13 = Tstrata_types_Result_3fb97f13::__nm_zero();
let mut v_183: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut v_184: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_185: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut r_186: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_187: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_188: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_189: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_190: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_191: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_192: Tstd_Option_d2b846bf = Tstd_Option_d2b846bf::__nm_zero();
let mut t_193: Tstd_Option_2ff8609c = Tstd_Option_2ff8609c::__nm_zero();
let mut t_194: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_195: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_196: Arc<String> = Arc::new(String::new());
let mut t_197: Tstrata_types_Result_3fb97f13 = Tstrata_types_Result_3fb97f13::__nm_zero();
let mut v_198: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut v_199: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_200: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut r_201: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_202: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_203: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_204: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_205: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_206: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_207: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_208: Tstd_Option_d2b846bf = Tstd_Option_d2b846bf::__nm_zero();
let mut t_209: Tstd_Option_2ff8609c = Tstd_Option_2ff8609c::__nm_zero();
let mut t_210: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_211: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_212: Arc<String> = Arc::new(String::new());
let mut t_213: Tstrata_types_Result_3fb97f13 = Tstrata_types_Result_3fb97f13::__nm_zero();
let mut v_214: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut v_215: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_216: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut r_217: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_218: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_219: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_220: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_221: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_222: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_223: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_224: Tstd_Option_d2b846bf = Tstd_Option_d2b846bf::__nm_zero();
let mut t_225: Tstd_Option_2ff8609c = Tstd_Option_2ff8609c::__nm_zero();
let mut t_226: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_227: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_228: Arc<String> = Arc::new(String::new());
let mut t_229: u8 = 0u8;
let mut t_230: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_231: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_232: Arc<String> = Arc::new(String::new());
let mut t_233: Tstrata_types_Result_3fb97f13 = Tstrata_types_Result_3fb97f13::__nm_zero();
let mut v_234: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut v_235: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_236: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut r_237: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_238: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_239: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_240: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_241: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_242: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_243: Tstd_Option_d2b846bf = Tstd_Option_d2b846bf::__nm_zero();
let mut t_244: Tstd_Option_2ff8609c = Tstd_Option_2ff8609c::__nm_zero();
let mut t_245: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_246: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_247: Arc<String> = Arc::new(String::new());
let mut t_248: Tstrata_types_Result_3fb97f13 = Tstrata_types_Result_3fb97f13::__nm_zero();
let mut v_249: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut v_250: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_251: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut r_252: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_253: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_254: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_255: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_256: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_257: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_258: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_259: Tstd_Option_d2b846bf = Tstd_Option_d2b846bf::__nm_zero();
let mut t_260: Tstd_Option_2ff8609c = Tstd_Option_2ff8609c::__nm_zero();
let mut t_261: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_262: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_263: Arc<String> = Arc::new(String::new());
let mut t_264: Tstrata_types_Result_3fb97f13 = Tstrata_types_Result_3fb97f13::__nm_zero();
let mut v_265: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut v_266: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_267: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut r_268: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_269: Tstrata_types_AggregateKind = Tstrata_types_AggregateKind::__nm_zero();
let mut t_270: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_271: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_272: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_273: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_274: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_275: Tstd_Option_d2b846bf = Tstd_Option_d2b846bf::__nm_zero();
let mut t_276: Tstd_Option_2ff8609c = Tstd_Option_2ff8609c::__nm_zero();
let mut t_277: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_278: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut r_279: Tstd_Tuple2_f0217e02 = Tstd_Tuple2_f0217e02::__nm_zero();
let mut r_280: Tstd_Tuple2_f0217e02 = Tstd_Tuple2_f0217e02::__nm_zero();
let mut r_281: Tstd_Tuple2_f0217e02 = Tstd_Tuple2_f0217e02::__nm_zero();
let mut r_282: Tstd_Tuple2_f0217e02 = Tstd_Tuple2_f0217e02::__nm_zero();
let mut t_283: Big = Big::default();
let mut t_284: Big = Big::default();
let mut t_285: u8 = 0u8;
let mut r_286: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut t_287: Big = Big::default();
let mut t_288: Big = Big::default();
let mut t_289: u8 = 0u8;
let mut t_291: Arc<dyn Fn(u64) -> Tstrata_types_FieldId> = (Arc::new(|_p0: u64| -> Tstrata_types_FieldId { __nm_trap() }) as Arc<dyn Fn(u64) -> Tstrata_types_FieldId>);
let mut t_292: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_293: u64 = 0u64;
let mut t_294: u64 = 0u64;
let mut r_296: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_297: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_298: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_299: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_300: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_301: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_302: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_303: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_304: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_305: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_306: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_307: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_308: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_309: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_310: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_311: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_312: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_313: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_314: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_315: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_316: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_317: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_318: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_319: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_320: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_321: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_322: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_323: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_324: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_325: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_326: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_327: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_328: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_329: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_330: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_331: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_332: u8 = 0u8;
let mut v_333: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_334: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_335: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_336: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_337: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_338: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_339: Arc<String> = Arc::new(String::new());
let mut v_340: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_341: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_342: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_343: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_344: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_345: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_346: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_347: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_348: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_349: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_350: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_351: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_352: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_353: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_354: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_355: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_356: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_357: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_358: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_359: Arc<String> = Arc::new(String::new());
let mut v_360: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_361: Arc<String> = Arc::new(String::new());
let mut v_362: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_363: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_364: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_365: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_366: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_2 = __f0.clone();
v_3 = __f1.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
v_6 = __f2.clone();
v_7 = __f3.clone();
v_8 = __f4.clone();
v_9 = __f5.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_16 = __f0.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_19 = __f0.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_20 = __f0.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_21 = __f0.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_22 = __f0.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_23 = __f0.clone();
x_24 = v_23.f_0.f_0.clone();
t_25 = k_strata_verification_lean_with_aggregates_65473b46_k89e58abf();
t_26 = __nm_seq(&*{x_24.clone()}, &*{t_25});
t_27 = k_strata_verification_lean_with_aggregates_65473b46_kd18ee7df();
t_28 = __nm_seq(&*{x_24.clone()}, &*{t_27});
t_29 = ((t_26) | (t_28));
if (t_29) != 0 {
t_30 = k_strata_verification_lean_with_aggregates_65473b46_k506111ad();
t_31 = k_strata_verification_lean_with_aggregates_65473b46_ka7d0a070();
t_32 = k_strata_verification_lean_with_aggregates_65473b46_kab0d6675();
t_33 = k_strata_kernel_model_AggregateId_new_d11471d3(t_32);
{ let __nm_s = t_33;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3fb97f13::C0(__f0) => {
v_34 = __f0;
r_37 = v_34;
}
__nm_Tstrata_types_Result_3fb97f13::C1(__f0) => {
v_35 = __f0;
__nm_fail("strata.verification.lean.with_aggregates", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_37 = r_36;
}
_ => {
__nm_trap();
}
}
}
t_38 = k_strata_verification_lean_with_aggregates_65473b46_k302bb851();
t_39 = k_strata_verification_lean_with_aggregates_65473b46_kf0e58b71();
t_40 = k_strata_verification_lean_with_aggregates_65473b46_kf0e58b71();
t_41 = k_strata_verification_lean_with_aggregates_65473b46_kf0e58b71();
t_42 = k_strata_verification_lean_with_aggregates_65473b46_kf74f829c();
t_43 = k_strata_verification_lean_with_aggregates_65473b46_kd604611a();
t_44 = k_strata_verification_lean_with_aggregates_65473b46_k60de29f1();
t_45 = Tstrata_types_AggregateDef { f_0: r_37, f_1: t_38, f_2: t_39, f_3: t_40, f_4: t_41, f_5: t_42, f_6: 0u8, f_7: 10000u32, f_8: t_43, f_9: t_44 };
t_46 = { let mut __t = t_31; let __v = t_45; __nm_push("strata.verification.lean.with_aggregates", &mut __t, __v); __t };
t_47 = k_strata_verification_lean_with_aggregates_65473b46_kf39dca7a();
t_48 = k_strata_kernel_model_AggregateId_new_d11471d3(t_47);
{ let __nm_s = t_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3fb97f13::C0(__f0) => {
v_49 = __f0;
r_52 = v_49;
}
__nm_Tstrata_types_Result_3fb97f13::C1(__f0) => {
v_50 = __f0;
__nm_fail("strata.verification.lean.with_aggregates", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_52 = r_51;
}
_ => {
__nm_trap();
}
}
}
t_53 = k_strata_verification_lean_with_aggregates_65473b46_k302bb851();
t_54 = k_strata_verification_lean_with_aggregates_65473b46_kf0e58b71();
t_55 = k_strata_verification_lean_with_aggregates_65473b46_kf0e58b71();
t_56 = k_strata_verification_lean_with_aggregates_65473b46_kf0e58b71();
t_57 = k_strata_verification_lean_with_aggregates_65473b46_kf74f829c();
t_58 = k_strata_verification_lean_with_aggregates_65473b46_kd604611a();
t_59 = k_strata_verification_lean_with_aggregates_65473b46_k60de29f1();
t_60 = Tstrata_types_AggregateDef { f_0: r_52, f_1: t_53, f_2: t_54, f_3: t_55, f_4: t_56, f_5: t_57, f_6: 0u8, f_7: 2u32, f_8: t_58, f_9: t_59 };
t_61 = { let mut __t = t_46; let __v = t_60; __nm_push("strata.verification.lean.with_aggregates", &mut __t, __v); __t };
t_62 = k_strata_verification_lean_with_aggregates_65473b46_k5a7e4329();
t_63 = k_strata_kernel_model_AggregateId_new_d11471d3(t_62);
{ let __nm_s = t_63;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3fb97f13::C0(__f0) => {
v_64 = __f0;
r_67 = v_64;
}
__nm_Tstrata_types_Result_3fb97f13::C1(__f0) => {
v_65 = __f0;
__nm_fail("strata.verification.lean.with_aggregates", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_67 = r_66;
}
_ => {
__nm_trap();
}
}
}
t_68 = k_strata_verification_lean_with_aggregates_65473b46_k19ca0377();
t_69 = k_strata_verification_lean_field_id_86ce08b0(2u64);
t_70 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(t_69)) };
t_71 = k_strata_verification_lean_with_aggregates_65473b46_kf0e58b71();
t_72 = k_strata_verification_lean_with_aggregates_65473b46_kf0e58b71();
t_73 = k_strata_verification_lean_with_aggregates_65473b46_kf74f829c();
t_74 = k_strata_verification_lean_with_aggregates_65473b46_kd604611a();
t_75 = k_strata_verification_lean_with_aggregates_65473b46_k60de29f1();
t_76 = Tstrata_types_AggregateDef { f_0: r_67, f_1: t_68, f_2: t_70, f_3: t_71, f_4: t_72, f_5: t_73, f_6: 0u8, f_7: 10000u32, f_8: t_74, f_9: t_75 };
t_77 = { let mut __t = t_61; let __v = t_76; __nm_push("strata.verification.lean.with_aggregates", &mut __t, __v); __t };
t_78 = k_strata_verification_lean_with_aggregates_65473b46_ke1c73f26();
t_79 = k_strata_kernel_model_AggregateId_new_d11471d3(t_78);
{ let __nm_s = t_79;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3fb97f13::C0(__f0) => {
v_80 = __f0;
r_83 = v_80;
}
__nm_Tstrata_types_Result_3fb97f13::C1(__f0) => {
v_81 = __f0;
__nm_fail("strata.verification.lean.with_aggregates", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_83 = r_82;
}
_ => {
__nm_trap();
}
}
}
t_84 = k_strata_verification_lean_with_aggregates_65473b46_k8975e19f();
t_85 = k_strata_verification_lean_field_id_86ce08b0(2u64);
t_86 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(t_85)) };
t_87 = k_strata_verification_lean_with_aggregates_65473b46_kf0e58b71();
t_88 = k_strata_verification_lean_with_aggregates_65473b46_kf0e58b71();
t_89 = k_strata_verification_lean_with_aggregates_65473b46_kf74f829c();
t_90 = k_strata_verification_lean_with_aggregates_65473b46_kd604611a();
t_91 = k_strata_verification_lean_with_aggregates_65473b46_k60de29f1();
t_92 = Tstrata_types_AggregateDef { f_0: r_83, f_1: t_84, f_2: t_86, f_3: t_87, f_4: t_88, f_5: t_89, f_6: 0u8, f_7: 10000u32, f_8: t_90, f_9: t_91 };
t_93 = { let mut __t = t_77; let __v = t_92; __nm_push("strata.verification.lean.with_aggregates", &mut __t, __v); __t };
t_94 = k_strata_verification_lean_with_aggregates_65473b46_k2f1ac1e3();
t_95 = k_strata_kernel_model_AggregateId_new_d11471d3(t_94);
{ let __nm_s = t_95;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3fb97f13::C0(__f0) => {
v_96 = __f0;
r_99 = v_96;
}
__nm_Tstrata_types_Result_3fb97f13::C1(__f0) => {
v_97 = __f0;
__nm_fail("strata.verification.lean.with_aggregates", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_99 = r_98;
}
_ => {
__nm_trap();
}
}
}
t_100 = k_strata_verification_lean_with_aggregates_65473b46_k7775c41d();
t_101 = k_strata_verification_lean_field_id_86ce08b0(2u64);
t_102 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(t_101)) };
t_103 = k_strata_verification_lean_with_aggregates_65473b46_kf0e58b71();
t_104 = k_strata_verification_lean_with_aggregates_65473b46_kf0e58b71();
t_105 = k_strata_verification_lean_with_aggregates_65473b46_kf74f829c();
t_106 = k_strata_verification_lean_with_aggregates_65473b46_kd604611a();
t_107 = k_strata_verification_lean_with_aggregates_65473b46_k60de29f1();
t_108 = Tstrata_types_AggregateDef { f_0: r_99, f_1: t_100, f_2: t_102, f_3: t_103, f_4: t_104, f_5: t_105, f_6: 0u8, f_7: 10000u32, f_8: t_106, f_9: t_107 };
t_109 = { let mut __t = t_93; let __v = t_108; __nm_push("strata.verification.lean.with_aggregates", &mut __t, __v); __t };
t_110 = k_strata_verification_lean_with_aggregates_65473b46_k06e6f6d6();
t_111 = k_strata_kernel_model_AggregateId_new_d11471d3(t_110);
{ let __nm_s = t_111;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3fb97f13::C0(__f0) => {
v_112 = __f0;
r_115 = v_112;
}
__nm_Tstrata_types_Result_3fb97f13::C1(__f0) => {
v_113 = __f0;
__nm_fail("strata.verification.lean.with_aggregates", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_115 = r_114;
}
_ => {
__nm_trap();
}
}
}
t_116 = k_strata_verification_lean_with_aggregates_65473b46_kf77c012e();
t_117 = k_strata_verification_lean_field_id_86ce08b0(2u64);
t_118 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(t_117)) };
t_119 = k_strata_verification_lean_with_aggregates_65473b46_kf0e58b71();
t_120 = k_strata_verification_lean_with_aggregates_65473b46_kf0e58b71();
t_121 = k_strata_verification_lean_with_aggregates_65473b46_k3c70d0f4();
t_122 = k_strata_verification_lean_with_aggregates_65473b46_kd604611a();
t_123 = k_strata_verification_lean_with_aggregates_65473b46_k60de29f1();
t_124 = Tstrata_types_AggregateDef { f_0: r_115, f_1: t_116, f_2: t_118, f_3: t_119, f_4: t_120, f_5: t_121, f_6: 1u8, f_7: 10000u32, f_8: t_122, f_9: t_123 };
t_125 = { let mut __t = t_109; let __v = t_124; __nm_push("strata.verification.lean.with_aggregates", &mut __t, __v); __t };
t_126 = k_strata_verification_lean_with_aggregates_65473b46_k57db854e();
t_127 = k_strata_kernel_model_AggregateId_new_d11471d3(t_126);
{ let __nm_s = t_127;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3fb97f13::C0(__f0) => {
v_128 = __f0;
r_131 = v_128;
}
__nm_Tstrata_types_Result_3fb97f13::C1(__f0) => {
v_129 = __f0;
__nm_fail("strata.verification.lean.with_aggregates", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_131 = r_130;
}
_ => {
__nm_trap();
}
}
}
t_132 = k_strata_verification_lean_with_aggregates_65473b46_k302bb851();
t_133 = k_strata_verification_lean_with_aggregates_65473b46_kf0e58b71();
t_134 = k_strata_verification_lean_field_id_86ce08b0(3u64);
t_135 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(t_134)) };
t_136 = k_strata_verification_lean_with_aggregates_65473b46_kf0e58b71();
t_137 = k_strata_verification_lean_with_aggregates_65473b46_kf74f829c();
t_138 = k_strata_verification_lean_with_aggregates_65473b46_kd604611a();
t_139 = k_strata_verification_lean_with_aggregates_65473b46_k60de29f1();
t_140 = Tstrata_types_AggregateDef { f_0: r_131, f_1: t_132, f_2: t_133, f_3: t_135, f_4: t_136, f_5: t_137, f_6: 0u8, f_7: 10000u32, f_8: t_138, f_9: t_139 };
t_141 = { let mut __t = t_125; let __v = t_140; __nm_push("strata.verification.lean.with_aggregates", &mut __t, __v); __t };
r_282 = Tstd_Tuple2_f0217e02 { f_0: t_30, f_1: t_141 };
} else {
t_142 = k_strata_verification_lean_with_aggregates_65473b46_kcafb7507();
t_143 = __nm_seq(&*{x_24.clone()}, &*{t_142});
if (t_143) != 0 {
t_144 = k_strata_verification_lean_with_aggregates_65473b46_k506111ad();
t_145 = k_strata_verification_lean_with_aggregates_65473b46_ka7d0a070();
t_146 = k_strata_verification_lean_with_aggregates_65473b46_kab0d6675();
t_147 = k_strata_kernel_model_AggregateId_new_d11471d3(t_146);
{ let __nm_s = t_147;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3fb97f13::C0(__f0) => {
v_148 = __f0;
r_151 = v_148;
}
__nm_Tstrata_types_Result_3fb97f13::C1(__f0) => {
v_149 = __f0;
__nm_fail("strata.verification.lean.with_aggregates", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_151 = r_150;
}
_ => {
__nm_trap();
}
}
}
t_152 = k_strata_verification_lean_with_aggregates_65473b46_k302bb851();
t_153 = k_strata_verification_lean_with_aggregates_65473b46_kf0e58b71();
t_154 = k_strata_verification_lean_with_aggregates_65473b46_kf0e58b71();
t_155 = k_strata_verification_lean_with_aggregates_65473b46_kf0e58b71();
t_156 = k_strata_verification_lean_with_aggregates_65473b46_kf74f829c();
t_157 = k_strata_verification_lean_with_aggregates_65473b46_kd604611a();
t_158 = k_strata_verification_lean_with_aggregates_65473b46_k60de29f1();
t_159 = Tstrata_types_AggregateDef { f_0: r_151, f_1: t_152, f_2: t_153, f_3: t_154, f_4: t_155, f_5: t_156, f_6: 0u8, f_7: 10000u32, f_8: t_157, f_9: t_158 };
t_160 = { let mut __t = t_145; let __v = t_159; __nm_push("strata.verification.lean.with_aggregates", &mut __t, __v); __t };
t_161 = k_strata_verification_lean_with_aggregates_65473b46_k5a7e4329();
t_162 = k_strata_kernel_model_AggregateId_new_d11471d3(t_161);
{ let __nm_s = t_162;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3fb97f13::C0(__f0) => {
v_163 = __f0;
r_166 = v_163;
}
__nm_Tstrata_types_Result_3fb97f13::C1(__f0) => {
v_164 = __f0;
__nm_fail("strata.verification.lean.with_aggregates", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_166 = r_165;
}
_ => {
__nm_trap();
}
}
}
t_167 = k_strata_verification_lean_with_aggregates_65473b46_k19ca0377();
t_168 = k_strata_verification_lean_field_id_86ce08b0(2u64);
t_169 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(t_168)) };
t_170 = k_strata_verification_lean_with_aggregates_65473b46_kf0e58b71();
t_171 = k_strata_verification_lean_with_aggregates_65473b46_kf0e58b71();
t_172 = k_strata_verification_lean_with_aggregates_65473b46_kf74f829c();
t_173 = k_strata_verification_lean_with_aggregates_65473b46_kd604611a();
t_174 = k_strata_verification_lean_with_aggregates_65473b46_k60de29f1();
t_175 = Tstrata_types_AggregateDef { f_0: r_166, f_1: t_167, f_2: t_169, f_3: t_170, f_4: t_171, f_5: t_172, f_6: 0u8, f_7: 10000u32, f_8: t_173, f_9: t_174 };
t_176 = { let mut __t = t_160; let __v = t_175; __nm_push("strata.verification.lean.with_aggregates", &mut __t, __v); __t };
r_281 = Tstd_Tuple2_f0217e02 { f_0: t_144, f_1: t_176 };
} else {
t_177 = k_strata_verification_lean_with_aggregates_65473b46_k55642621();
t_178 = __nm_seq(&*{x_24.clone()}, &*{t_177});
if (t_178) != 0 {
t_179 = k_strata_verification_lean_with_aggregates_65473b46_k8b3dabff();
t_180 = k_strata_verification_lean_with_aggregates_65473b46_ka7d0a070();
t_181 = k_strata_verification_lean_with_aggregates_65473b46_kab0d6675();
t_182 = k_strata_kernel_model_AggregateId_new_d11471d3(t_181);
{ let __nm_s = t_182;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3fb97f13::C0(__f0) => {
v_183 = __f0;
r_186 = v_183;
}
__nm_Tstrata_types_Result_3fb97f13::C1(__f0) => {
v_184 = __f0;
__nm_fail("strata.verification.lean.with_aggregates", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_186 = r_185;
}
_ => {
__nm_trap();
}
}
}
t_187 = k_strata_verification_lean_with_aggregates_65473b46_k302bb851();
t_188 = k_strata_verification_lean_with_aggregates_65473b46_kf0e58b71();
t_189 = k_strata_verification_lean_with_aggregates_65473b46_kf0e58b71();
t_190 = k_strata_verification_lean_with_aggregates_65473b46_kf0e58b71();
t_191 = k_strata_verification_lean_with_aggregates_65473b46_kf74f829c();
t_192 = k_strata_verification_lean_with_aggregates_65473b46_kd604611a();
t_193 = k_strata_verification_lean_with_aggregates_65473b46_k60de29f1();
t_194 = Tstrata_types_AggregateDef { f_0: r_186, f_1: t_187, f_2: t_188, f_3: t_189, f_4: t_190, f_5: t_191, f_6: 0u8, f_7: 10000u32, f_8: t_192, f_9: t_193 };
t_195 = { let mut __t = t_180; let __v = t_194; __nm_push("strata.verification.lean.with_aggregates", &mut __t, __v); __t };
t_196 = k_strata_verification_lean_with_aggregates_65473b46_k4359d410();
t_197 = k_strata_kernel_model_AggregateId_new_d11471d3(t_196);
{ let __nm_s = t_197;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3fb97f13::C0(__f0) => {
v_198 = __f0;
r_201 = v_198;
}
__nm_Tstrata_types_Result_3fb97f13::C1(__f0) => {
v_199 = __f0;
__nm_fail("strata.verification.lean.with_aggregates", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_201 = r_200;
}
_ => {
__nm_trap();
}
}
}
t_202 = k_strata_verification_lean_with_aggregates_65473b46_k19ca0377();
t_203 = k_strata_verification_lean_field_id_86ce08b0(4u64);
t_204 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(t_203)) };
t_205 = k_strata_verification_lean_with_aggregates_65473b46_kf0e58b71();
t_206 = k_strata_verification_lean_with_aggregates_65473b46_kf0e58b71();
t_207 = k_strata_verification_lean_with_aggregates_65473b46_kf74f829c();
t_208 = k_strata_verification_lean_with_aggregates_65473b46_kd604611a();
t_209 = k_strata_verification_lean_with_aggregates_65473b46_k60de29f1();
t_210 = Tstrata_types_AggregateDef { f_0: r_201, f_1: t_202, f_2: t_204, f_3: t_205, f_4: t_206, f_5: t_207, f_6: 0u8, f_7: 10000u32, f_8: t_208, f_9: t_209 };
t_211 = { let mut __t = t_195; let __v = t_210; __nm_push("strata.verification.lean.with_aggregates", &mut __t, __v); __t };
t_212 = k_strata_verification_lean_with_aggregates_65473b46_k54d8cae2();
t_213 = k_strata_kernel_model_AggregateId_new_d11471d3(t_212);
{ let __nm_s = t_213;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3fb97f13::C0(__f0) => {
v_214 = __f0;
r_217 = v_214;
}
__nm_Tstrata_types_Result_3fb97f13::C1(__f0) => {
v_215 = __f0;
__nm_fail("strata.verification.lean.with_aggregates", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_217 = r_216;
}
_ => {
__nm_trap();
}
}
}
t_218 = k_strata_verification_lean_with_aggregates_65473b46_k7775c41d();
t_219 = k_strata_verification_lean_field_id_86ce08b0(4u64);
t_220 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(t_219)) };
t_221 = k_strata_verification_lean_with_aggregates_65473b46_kf0e58b71();
t_222 = k_strata_verification_lean_with_aggregates_65473b46_kf0e58b71();
t_223 = k_strata_verification_lean_with_aggregates_65473b46_kf74f829c();
t_224 = k_strata_verification_lean_with_aggregates_65473b46_kd604611a();
t_225 = k_strata_verification_lean_with_aggregates_65473b46_k60de29f1();
t_226 = Tstrata_types_AggregateDef { f_0: r_217, f_1: t_218, f_2: t_220, f_3: t_221, f_4: t_222, f_5: t_223, f_6: 0u8, f_7: 10000u32, f_8: t_224, f_9: t_225 };
t_227 = { let mut __t = t_211; let __v = t_226; __nm_push("strata.verification.lean.with_aggregates", &mut __t, __v); __t };
r_280 = Tstd_Tuple2_f0217e02 { f_0: t_179, f_1: t_227 };
} else {
t_228 = k_strata_verification_lean_with_aggregates_65473b46_k14a62c4f();
t_229 = __nm_seq(&*{x_24}, &*{t_228});
if (t_229) != 0 {
t_230 = k_strata_verification_lean_with_aggregates_65473b46_k506111ad();
t_231 = k_strata_verification_lean_with_aggregates_65473b46_ka7d0a070();
t_232 = k_strata_verification_lean_with_aggregates_65473b46_kab0d6675();
t_233 = k_strata_kernel_model_AggregateId_new_d11471d3(t_232);
{ let __nm_s = t_233;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3fb97f13::C0(__f0) => {
v_234 = __f0;
r_237 = v_234;
}
__nm_Tstrata_types_Result_3fb97f13::C1(__f0) => {
v_235 = __f0;
__nm_fail("strata.verification.lean.with_aggregates", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_237 = r_236;
}
_ => {
__nm_trap();
}
}
}
t_238 = k_strata_verification_lean_with_aggregates_65473b46_k302bb851();
t_239 = k_strata_verification_lean_with_aggregates_65473b46_kf0e58b71();
t_240 = k_strata_verification_lean_with_aggregates_65473b46_kf0e58b71();
t_241 = k_strata_verification_lean_with_aggregates_65473b46_kf0e58b71();
t_242 = k_strata_verification_lean_with_aggregates_65473b46_kf74f829c();
t_243 = k_strata_verification_lean_with_aggregates_65473b46_kd604611a();
t_244 = k_strata_verification_lean_with_aggregates_65473b46_k60de29f1();
t_245 = Tstrata_types_AggregateDef { f_0: r_237, f_1: t_238, f_2: t_239, f_3: t_240, f_4: t_241, f_5: t_242, f_6: 0u8, f_7: 10000u32, f_8: t_243, f_9: t_244 };
t_246 = { let mut __t = t_231; let __v = t_245; __nm_push("strata.verification.lean.with_aggregates", &mut __t, __v); __t };
t_247 = k_strata_verification_lean_with_aggregates_65473b46_k831f8008();
t_248 = k_strata_kernel_model_AggregateId_new_d11471d3(t_247);
{ let __nm_s = t_248;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3fb97f13::C0(__f0) => {
v_249 = __f0;
r_252 = v_249;
}
__nm_Tstrata_types_Result_3fb97f13::C1(__f0) => {
v_250 = __f0;
__nm_fail("strata.verification.lean.with_aggregates", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_252 = r_251;
}
_ => {
__nm_trap();
}
}
}
t_253 = k_strata_verification_lean_with_aggregates_65473b46_k19ca0377();
t_254 = k_strata_verification_lean_field_id_86ce08b0(2u64);
t_255 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(t_254)) };
t_256 = k_strata_verification_lean_with_aggregates_65473b46_kf0e58b71();
t_257 = k_strata_verification_lean_with_aggregates_65473b46_kf0e58b71();
t_258 = k_strata_verification_lean_with_aggregates_65473b46_kf74f829c();
t_259 = k_strata_verification_lean_with_aggregates_65473b46_kd604611a();
t_260 = k_strata_verification_lean_with_aggregates_65473b46_k60de29f1();
t_261 = Tstrata_types_AggregateDef { f_0: r_252, f_1: t_253, f_2: t_255, f_3: t_256, f_4: t_257, f_5: t_258, f_6: 0u8, f_7: 10000u32, f_8: t_259, f_9: t_260 };
t_262 = { let mut __t = t_246; let __v = t_261; __nm_push("strata.verification.lean.with_aggregates", &mut __t, __v); __t };
t_263 = k_strata_verification_lean_with_aggregates_65473b46_k8a6dae4d();
t_264 = k_strata_kernel_model_AggregateId_new_d11471d3(t_263);
{ let __nm_s = t_264;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3fb97f13::C0(__f0) => {
v_265 = __f0;
r_268 = v_265;
}
__nm_Tstrata_types_Result_3fb97f13::C1(__f0) => {
v_266 = __f0;
__nm_fail("strata.verification.lean.with_aggregates", &*{Arc::new(String::from("fixture identifiers are valid"))});
r_268 = r_267;
}
_ => {
__nm_trap();
}
}
}
t_269 = k_strata_verification_lean_with_aggregates_65473b46_k7775c41d();
t_270 = k_strata_verification_lean_field_id_86ce08b0(3u64);
t_271 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(t_270)) };
t_272 = k_strata_verification_lean_with_aggregates_65473b46_kf0e58b71();
t_273 = k_strata_verification_lean_with_aggregates_65473b46_kf0e58b71();
t_274 = k_strata_verification_lean_with_aggregates_65473b46_kf74f829c();
t_275 = k_strata_verification_lean_with_aggregates_65473b46_kd604611a();
t_276 = k_strata_verification_lean_with_aggregates_65473b46_k60de29f1();
t_277 = Tstrata_types_AggregateDef { f_0: r_268, f_1: t_269, f_2: t_271, f_3: t_272, f_4: t_273, f_5: t_274, f_6: 0u8, f_7: 10000u32, f_8: t_275, f_9: t_276 };
t_278 = { let mut __t = t_262; let __v = t_277; __nm_push("strata.verification.lean.with_aggregates", &mut __t, __v); __t };
r_279 = Tstd_Tuple2_f0217e02 { f_0: t_230, f_1: t_278 };
} else {
r_279 = k_strata_verification_lean_with_aggregates_65473b46_k605a94be();
}
r_280 = r_279;
}
r_281 = r_280;
}
r_282 = r_281;
}
t_283 = Big::S(0i64);
t_284 = __nm_bofu((((r_282.f_1.len() as u64)) as u128));
t_285 = __nm_blt(t_283, t_284);
if (t_285) != 0 {
r_286 = Tstd_Option_b7a94a80 { v: Arc::new(__nm_Tstd_Option_b7a94a80::C1(r_282.f_1)) };
} else {
r_286 = v_23.f_6;
}
t_287 = Big::S(0i64);
t_288 = __nm_bofu((((r_282.f_0.len() as u64)) as u128));
t_289 = __nm_blt(t_287, t_288);
if (t_289) != 0 {
t_291 = { (Arc::new(move |_a0: u64| -> Tstrata_types_FieldId { k_strata_verification_lean_with_aggregates_65473b46_l_290(_a0) }) as Arc<dyn Fn(u64) -> Tstrata_types_FieldId>) };
t_292 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
t_293 = 0u64;
t_294 = (r_282.f_0.len() as u64);
'l_L_295: loop {
__nm_tick("strata.verification.lean.with_aggregates");
if ((((t_293) >= (t_294)) as u8)) != 0 {
break 'l_L_295;
} else {
}
{ let __v = (&*(t_291.clone()))(r_282.f_0[__nm_ix(t_293)].clone()); __nm_push("strata.verification.lean.with_aggregates", &mut t_292, __v); }
t_293 = (t_293).wrapping_add(1u64);
}
r_296 = Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C1(t_292)) };
} else {
r_296 = v_23.f_7;
}
t_297 = Tstrata_types_QueryDef { f_0: v_23.f_0, f_1: v_23.f_1, f_2: v_23.f_2, f_3: v_23.f_3, f_4: v_23.f_4, f_5: v_23.f_5, f_6: r_286, f_7: r_296, f_8: v_23.f_8 };
r_366 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C12(t_297)) };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_298 = __f0.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_299 = __f0.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_300 = __f0.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_301 = __f0.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_302 = __f0.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_303 = __f0.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_304 = __f0.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_305 = __f0.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_306 = __f0.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_307 = __f0.clone();
v_308 = __f1.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_309 = __f0.clone();
v_310 = __f1.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_311 = __f0.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_312 = __f0.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_313 = __f0.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_314 = __f0.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_315 = __f0.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_316 = __f0.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_317 = __f0.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_318 = __f0.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_319 = __f0.clone();
v_320 = __f1.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_321 = __f0.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_322 = __f0.clone();
v_323 = __f1.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_324 = __f0.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_325 = __f0.clone();
v_326 = __f1.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_327 = __f0.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_328 = __f0.clone();
v_329 = __f1.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_330 = __f0.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_331 = __f0.clone();
v_332 = __f1.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_333 = __f0.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_334 = __f0.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_335 = __f0.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_336 = __f0.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_337 = __f0.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_338 = __f0.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_339 = __f0.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_340 = __f0.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_341 = __f0.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_342 = __f0.clone();
v_343 = __f1.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_344 = __f0.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_345 = __f0.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_346 = __f0.clone();
v_347 = __f1.clone();
v_348 = __f2.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_349 = __f0.clone();
v_350 = __f1.clone();
v_351 = __f2.clone();
v_352 = __f3.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_353 = __f0.clone();
v_354 = __f1.clone();
v_355 = __f2.clone();
v_356 = __f3.clone();
v_357 = __f4.clone();
v_358 = __f5.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_359 = __f0.clone();
v_360 = __f1.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_361 = __f0.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_362 = __f0.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_363 = __f0.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_364 = __f0.clone();
r_366 = a0;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_365 = __f0.clone();
r_366 = a0;
}
_ => {
__nm_trap();
}
}
}
return r_366;
}

fn k_strata_verification_lean_with_aggregates_65473b46_k06e6f6d6__nm_init() -> Arc<String> {
return Arc::new(String::from("top_rank"));
}

pub fn k_strata_verification_lean_with_aggregates_65473b46_k06e6f6d6() -> Arc<String> { __nm_konst(6087900298870239262u64, "k_strata_verification_lean_with_aggregates_65473b46_k06e6f6d6", k_strata_verification_lean_with_aggregates_65473b46_k06e6f6d6__nm_init) }

fn k_strata_verification_lean_with_aggregates_65473b46_k14a62c4f__nm_init() -> Arc<String> {
return Arc::new(String::from("tickets_open"));
}

pub fn k_strata_verification_lean_with_aggregates_65473b46_k14a62c4f() -> Arc<String> { __nm_konst(6531554418746115113u64, "k_strata_verification_lean_with_aggregates_65473b46_k14a62c4f", k_strata_verification_lean_with_aggregates_65473b46_k14a62c4f__nm_init) }

fn k_strata_verification_lean_with_aggregates_65473b46_k19ca0377__nm_init() -> Tstrata_types_AggregateKind {
return Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C1) };
}

pub fn k_strata_verification_lean_with_aggregates_65473b46_k19ca0377() -> Tstrata_types_AggregateKind { __nm_konst(15677185501827985926u64, "k_strata_verification_lean_with_aggregates_65473b46_k19ca0377", k_strata_verification_lean_with_aggregates_65473b46_k19ca0377__nm_init) }

fn k_strata_verification_lean_with_aggregates_65473b46_k2f1ac1e3__nm_init() -> Arc<String> {
return Arc::new(String::from("max_rank"));
}

pub fn k_strata_verification_lean_with_aggregates_65473b46_k2f1ac1e3() -> Arc<String> { __nm_konst(449526605906507865u64, "k_strata_verification_lean_with_aggregates_65473b46_k2f1ac1e3", k_strata_verification_lean_with_aggregates_65473b46_k2f1ac1e3__nm_init) }

fn k_strata_verification_lean_with_aggregates_65473b46_k302bb851__nm_init() -> Tstrata_types_AggregateKind {
return Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C0) };
}

pub fn k_strata_verification_lean_with_aggregates_65473b46_k302bb851() -> Tstrata_types_AggregateKind { __nm_konst(7109774205795985623u64, "k_strata_verification_lean_with_aggregates_65473b46_k302bb851", k_strata_verification_lean_with_aggregates_65473b46_k302bb851__nm_init) }

fn k_strata_verification_lean_with_aggregates_65473b46_k3c70d0f4__nm_init() -> Tstd_Option_e029f5cd {
return Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C1(2u32)) };
}

pub fn k_strata_verification_lean_with_aggregates_65473b46_k3c70d0f4() -> Tstd_Option_e029f5cd { __nm_konst(16241274790612144346u64, "k_strata_verification_lean_with_aggregates_65473b46_k3c70d0f4", k_strata_verification_lean_with_aggregates_65473b46_k3c70d0f4__nm_init) }

fn k_strata_verification_lean_with_aggregates_65473b46_k4359d410__nm_init() -> Arc<String> {
return Arc::new(String::from("sum"));
}

pub fn k_strata_verification_lean_with_aggregates_65473b46_k4359d410() -> Arc<String> { __nm_konst(5448815878087739451u64, "k_strata_verification_lean_with_aggregates_65473b46_k4359d410", k_strata_verification_lean_with_aggregates_65473b46_k4359d410__nm_init) }

fn k_strata_verification_lean_with_aggregates_65473b46_k506111ad__nm_init() -> Arc<Vec<u64>> {
let mut t_0: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<u64>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<u64>::new());
t_1 = { let mut __t = t_0; let __v = 2u64; __nm_push("strata.verification.lean.with_aggregates", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = 3u64; __nm_push("strata.verification.lean.with_aggregates", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_with_aggregates_65473b46_k506111ad() -> Arc<Vec<u64>> { __nm_konst(5337703879825122781u64, "k_strata_verification_lean_with_aggregates_65473b46_k506111ad", k_strata_verification_lean_with_aggregates_65473b46_k506111ad__nm_init) }

fn k_strata_verification_lean_with_aggregates_65473b46_k54d8cae2__nm_init() -> Arc<String> {
return Arc::new(String::from("max"));
}

pub fn k_strata_verification_lean_with_aggregates_65473b46_k54d8cae2() -> Arc<String> { __nm_konst(4448314840843344580u64, "k_strata_verification_lean_with_aggregates_65473b46_k54d8cae2", k_strata_verification_lean_with_aggregates_65473b46_k54d8cae2__nm_init) }

fn k_strata_verification_lean_with_aggregates_65473b46_k55642621__nm_init() -> Arc<String> {
return Arc::new(String::from("parts_ranked"));
}

pub fn k_strata_verification_lean_with_aggregates_65473b46_k55642621() -> Arc<String> { __nm_konst(1612901657604187293u64, "k_strata_verification_lean_with_aggregates_65473b46_k55642621", k_strata_verification_lean_with_aggregates_65473b46_k55642621__nm_init) }

fn k_strata_verification_lean_with_aggregates_65473b46_k57db854e__nm_init() -> Arc<String> {
return Arc::new(String::from("count_by_flag"));
}

pub fn k_strata_verification_lean_with_aggregates_65473b46_k57db854e() -> Arc<String> { __nm_konst(6103740855289908523u64, "k_strata_verification_lean_with_aggregates_65473b46_k57db854e", k_strata_verification_lean_with_aggregates_65473b46_k57db854e__nm_init) }

fn k_strata_verification_lean_with_aggregates_65473b46_k5a7e4329__nm_init() -> Arc<String> {
return Arc::new(String::from("sum_rank"));
}

pub fn k_strata_verification_lean_with_aggregates_65473b46_k5a7e4329() -> Arc<String> { __nm_konst(1092203923258276476u64, "k_strata_verification_lean_with_aggregates_65473b46_k5a7e4329", k_strata_verification_lean_with_aggregates_65473b46_k5a7e4329__nm_init) }

fn k_strata_verification_lean_with_aggregates_65473b46_k605a94be__nm_init() -> Tstd_Tuple2_f0217e02 {
let mut t_0: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<u64>::new());
t_1 = Arc::new(Vec::<Tstrata_types_AggregateDef>::new());
return Tstd_Tuple2_f0217e02 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_verification_lean_with_aggregates_65473b46_k605a94be() -> Tstd_Tuple2_f0217e02 { __nm_konst(1943969232009979939u64, "k_strata_verification_lean_with_aggregates_65473b46_k605a94be", k_strata_verification_lean_with_aggregates_65473b46_k605a94be__nm_init) }

fn k_strata_verification_lean_with_aggregates_65473b46_k60de29f1__nm_init() -> Tstd_Option_2ff8609c {
return Tstd_Option_2ff8609c { v: Arc::new(__nm_Tstd_Option_2ff8609c::C0) };
}

pub fn k_strata_verification_lean_with_aggregates_65473b46_k60de29f1() -> Tstd_Option_2ff8609c { __nm_konst(1427898267730445155u64, "k_strata_verification_lean_with_aggregates_65473b46_k60de29f1", k_strata_verification_lean_with_aggregates_65473b46_k60de29f1__nm_init) }

fn k_strata_verification_lean_with_aggregates_65473b46_k7775c41d__nm_init() -> Tstrata_types_AggregateKind {
return Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C4) };
}

pub fn k_strata_verification_lean_with_aggregates_65473b46_k7775c41d() -> Tstrata_types_AggregateKind { __nm_konst(5070909015924088007u64, "k_strata_verification_lean_with_aggregates_65473b46_k7775c41d", k_strata_verification_lean_with_aggregates_65473b46_k7775c41d__nm_init) }

fn k_strata_verification_lean_with_aggregates_65473b46_k831f8008__nm_init() -> Arc<String> {
return Arc::new(String::from("sum_votes"));
}

pub fn k_strata_verification_lean_with_aggregates_65473b46_k831f8008() -> Arc<String> { __nm_konst(4348858047102642198u64, "k_strata_verification_lean_with_aggregates_65473b46_k831f8008", k_strata_verification_lean_with_aggregates_65473b46_k831f8008__nm_init) }

fn k_strata_verification_lean_with_aggregates_65473b46_k8975e19f__nm_init() -> Tstrata_types_AggregateKind {
return Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C3) };
}

pub fn k_strata_verification_lean_with_aggregates_65473b46_k8975e19f() -> Tstrata_types_AggregateKind { __nm_konst(17444683195459214000u64, "k_strata_verification_lean_with_aggregates_65473b46_k8975e19f", k_strata_verification_lean_with_aggregates_65473b46_k8975e19f__nm_init) }

fn k_strata_verification_lean_with_aggregates_65473b46_k89e58abf__nm_init() -> Arc<String> {
return Arc::new(String::from("items_by_rank"));
}

pub fn k_strata_verification_lean_with_aggregates_65473b46_k89e58abf() -> Arc<String> { __nm_konst(17299994030146275091u64, "k_strata_verification_lean_with_aggregates_65473b46_k89e58abf", k_strata_verification_lean_with_aggregates_65473b46_k89e58abf__nm_init) }

fn k_strata_verification_lean_with_aggregates_65473b46_k8a6dae4d__nm_init() -> Arc<String> {
return Arc::new(String::from("max_note"));
}

pub fn k_strata_verification_lean_with_aggregates_65473b46_k8a6dae4d() -> Arc<String> { __nm_konst(146680832597893351u64, "k_strata_verification_lean_with_aggregates_65473b46_k8a6dae4d", k_strata_verification_lean_with_aggregates_65473b46_k8a6dae4d__nm_init) }

fn k_strata_verification_lean_with_aggregates_65473b46_k8b3dabff__nm_init() -> Arc<Vec<u64>> {
let mut t_0: Arc<Vec<u64>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<u64>::new());
return { let mut __t = t_0; let __v = 4u64; __nm_push("strata.verification.lean.with_aggregates", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_with_aggregates_65473b46_k8b3dabff() -> Arc<Vec<u64>> { __nm_konst(4206309090924012742u64, "k_strata_verification_lean_with_aggregates_65473b46_k8b3dabff", k_strata_verification_lean_with_aggregates_65473b46_k8b3dabff__nm_init) }

fn k_strata_verification_lean_with_aggregates_65473b46_ka7d0a070__nm_init() -> Arc<Vec<Tstrata_types_AggregateDef>> {
return Arc::new(Vec::<Tstrata_types_AggregateDef>::new());
}

pub fn k_strata_verification_lean_with_aggregates_65473b46_ka7d0a070() -> Arc<Vec<Tstrata_types_AggregateDef>> { __nm_konst(1425771965287636765u64, "k_strata_verification_lean_with_aggregates_65473b46_ka7d0a070", k_strata_verification_lean_with_aggregates_65473b46_ka7d0a070__nm_init) }

fn k_strata_verification_lean_with_aggregates_65473b46_kab0d6675__nm_init() -> Arc<String> {
return Arc::new(String::from("count"));
}

pub fn k_strata_verification_lean_with_aggregates_65473b46_kab0d6675() -> Arc<String> { __nm_konst(13644437944915840343u64, "k_strata_verification_lean_with_aggregates_65473b46_kab0d6675", k_strata_verification_lean_with_aggregates_65473b46_kab0d6675__nm_init) }

fn k_strata_verification_lean_with_aggregates_65473b46_kcafb7507__nm_init() -> Arc<String> {
return Arc::new(String::from("items_not_elm"));
}

pub fn k_strata_verification_lean_with_aggregates_65473b46_kcafb7507() -> Arc<String> { __nm_konst(6452351637066255910u64, "k_strata_verification_lean_with_aggregates_65473b46_kcafb7507", k_strata_verification_lean_with_aggregates_65473b46_kcafb7507__nm_init) }

fn k_strata_verification_lean_with_aggregates_65473b46_kd18ee7df__nm_init() -> Arc<String> {
return Arc::new(String::from("q_mine_agg"));
}

pub fn k_strata_verification_lean_with_aggregates_65473b46_kd18ee7df() -> Arc<String> { __nm_konst(814800600954390358u64, "k_strata_verification_lean_with_aggregates_65473b46_kd18ee7df", k_strata_verification_lean_with_aggregates_65473b46_kd18ee7df__nm_init) }

fn k_strata_verification_lean_with_aggregates_65473b46_kd604611a__nm_init() -> Tstd_Option_d2b846bf {
return Tstd_Option_d2b846bf { v: Arc::new(__nm_Tstd_Option_d2b846bf::C0) };
}

pub fn k_strata_verification_lean_with_aggregates_65473b46_kd604611a() -> Tstd_Option_d2b846bf { __nm_konst(4249039194901365267u64, "k_strata_verification_lean_with_aggregates_65473b46_kd604611a", k_strata_verification_lean_with_aggregates_65473b46_kd604611a__nm_init) }

fn k_strata_verification_lean_with_aggregates_65473b46_ke1c73f26__nm_init() -> Arc<String> {
return Arc::new(String::from("min_rank"));
}

pub fn k_strata_verification_lean_with_aggregates_65473b46_ke1c73f26() -> Arc<String> { __nm_konst(13175558613774480660u64, "k_strata_verification_lean_with_aggregates_65473b46_ke1c73f26", k_strata_verification_lean_with_aggregates_65473b46_ke1c73f26__nm_init) }

fn k_strata_verification_lean_with_aggregates_65473b46_kf0e58b71__nm_init() -> Tstd_Option_e67dac91 {
return Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
}

pub fn k_strata_verification_lean_with_aggregates_65473b46_kf0e58b71() -> Tstd_Option_e67dac91 { __nm_konst(11861691790745377796u64, "k_strata_verification_lean_with_aggregates_65473b46_kf0e58b71", k_strata_verification_lean_with_aggregates_65473b46_kf0e58b71__nm_init) }

fn k_strata_verification_lean_with_aggregates_65473b46_kf39dca7a__nm_init() -> Arc<String> {
return Arc::new(String::from("bounded_count"));
}

pub fn k_strata_verification_lean_with_aggregates_65473b46_kf39dca7a() -> Arc<String> { __nm_konst(9279602019819256937u64, "k_strata_verification_lean_with_aggregates_65473b46_kf39dca7a", k_strata_verification_lean_with_aggregates_65473b46_kf39dca7a__nm_init) }

fn k_strata_verification_lean_with_aggregates_65473b46_kf74f829c__nm_init() -> Tstd_Option_e029f5cd {
return Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) };
}

pub fn k_strata_verification_lean_with_aggregates_65473b46_kf74f829c() -> Tstd_Option_e029f5cd { __nm_konst(15102031919092195949u64, "k_strata_verification_lean_with_aggregates_65473b46_kf74f829c", k_strata_verification_lean_with_aggregates_65473b46_kf74f829c__nm_init) }

fn k_strata_verification_lean_with_aggregates_65473b46_kf77c012e__nm_init() -> Tstrata_types_AggregateKind {
return Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C5) };
}

pub fn k_strata_verification_lean_with_aggregates_65473b46_kf77c012e() -> Tstrata_types_AggregateKind { __nm_konst(1900079708782060134u64, "k_strata_verification_lean_with_aggregates_65473b46_kf77c012e", k_strata_verification_lean_with_aggregates_65473b46_kf77c012e__nm_init) }

pub fn k_strata_verification_lean_with_aggregates_65473b46_l_290(mut a0: u64) -> Tstrata_types_FieldId {
return k_strata_verification_lean_field_id_86ce08b0(a0);
}

pub fn k_strata_verification_lean_write_full_scen_330aa8b4_u(mut a0: u64, mut a1: Big, mut a2: Arc<String>) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut x_5: Arc<String> = Arc::new(String::new());
let mut t_6: u64 = 0u64;
let mut t_7: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
t_0 = k_strata_verification_lean_write_full_scen_330aa8b4_u_k57fe1a37();
t_1 = __nm_cat(a2, &*{t_0});
t_2 = __nm_bdec(a1.clone());
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_verification_lean_write_full_scen_330aa8b4_u_k477e5085();
x_5 = __nm_cat(t_3, &*{t_4});
t_6 = k_strata_verification_lean_diff_case_seed_50d1adf0_u(a0, a1);
t_7 = k_strata_verification_lean_diff_generate_r_2e4fd7f1(t_6);
t_8 = x_5;
t_10 = 0u64;
t_11 = (t_7.len() as u64);
'l_L_12: loop {
__nm_tick("strata.verification.lean.write_full_scenario");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = t_7[__nm_ix(t_10)].clone();
t_13 = k_strata_verification_lean_diff_Op_render_34bbe9e0(t_9);
t_14 = __nm_cat(t_8, &*{t_13});
t_15 = k_strata_verification_lean_write_full_scen_330aa8b4_u_k477e5085();
t_8 = __nm_cat(t_14, &*{t_15});
t_10 = (t_10).wrapping_add(1u64);
}
t_16 = k_strata_verification_lean_write_full_scen_330aa8b4_u_k15c235bd();
return __nm_cat(t_8, &*{t_16});
}

fn k_strata_verification_lean_write_full_scen_330aa8b4_u_k15c235bd__nm_init() -> Arc<String> {
return Arc::new(String::from("end\u{a}"));
}

pub fn k_strata_verification_lean_write_full_scen_330aa8b4_u_k15c235bd() -> Arc<String> { __nm_konst(3692476930732446840u64, "k_strata_verification_lean_write_full_scen_330aa8b4_u_k15c235bd", k_strata_verification_lean_write_full_scen_330aa8b4_u_k15c235bd__nm_init) }

fn k_strata_verification_lean_write_full_scen_330aa8b4_u_k477e5085__nm_init() -> Arc<String> {
return Arc::new(String::from("\u{a}"));
}

pub fn k_strata_verification_lean_write_full_scen_330aa8b4_u_k477e5085() -> Arc<String> { __nm_konst(17906130860664094195u64, "k_strata_verification_lean_write_full_scen_330aa8b4_u_k477e5085", k_strata_verification_lean_write_full_scen_330aa8b4_u_k477e5085__nm_init) }

fn k_strata_verification_lean_write_full_scen_330aa8b4_u_k57fe1a37__nm_init() -> Arc<String> {
return Arc::new(String::from("scenario f"));
}

pub fn k_strata_verification_lean_write_full_scen_330aa8b4_u_k57fe1a37() -> Arc<String> { __nm_konst(10610586381848835765u64, "k_strata_verification_lean_write_full_scen_330aa8b4_u_k57fe1a37", k_strata_verification_lean_write_full_scen_330aa8b4_u_k57fe1a37__nm_init) }

pub fn k_strata_verification_lean_write_scenario_08f568bd_u(mut a0: Tstrata_verification_lean_Lcg, mut a1: Big, mut a2: Arc<String>) -> Tstd_Tuple2_6d9f6a0b {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut x_5: Arc<String> = Arc::new(String::new());
let mut t_6: Tstd_Tuple2_4d246892 = Tstd_Tuple2_4d246892::__nm_zero();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut x_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_12: Tstd_Tuple2_6d9f6a0b = Tstd_Tuple2_6d9f6a0b::__nm_zero();
let mut t_13: Tstd_Tuple2_6d9f6a0b = Tstd_Tuple2_6d9f6a0b::__nm_zero();
let mut t_14: Big = Big::default();
let mut t_15: u64 = 0u64;
let mut t_16: u64 = 0u64;
let mut t_18: Tstd_Tuple2_4d246892 = Tstd_Tuple2_4d246892::__nm_zero();
let mut t_19: u8 = 0u8;
let mut t_20: u8 = 0u8;
let mut t_21: u8 = 0u8;
let mut t_22: u8 = 0u8;
let mut r_23: Big = Big::default();
let mut r_24: Big = Big::default();
let mut x_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut t_27: u8 = 0u8;
let mut r_28: Big = Big::default();
let mut x_29: Big = Big::default();
let mut t_30: Tstd_Tuple2_4d246892 = Tstd_Tuple2_4d246892::__nm_zero();
let mut t_31: u8 = 0u8;
let mut t_32: u8 = 0u8;
let mut t_33: Big = Big::default();
let mut t_34: u8 = 0u8;
let mut r_35: Big = Big::default();
let mut t_36: u8 = 0u8;
let mut t_37: u8 = 0u8;
let mut t_38: u8 = 0u8;
let mut t_39: u8 = 0u8;
let mut t_40: u8 = 0u8;
let mut t_41: u8 = 0u8;
let mut t_42: Big = Big::default();
let mut t_43: u8 = 0u8;
let mut t_44: u8 = 0u8;
let mut t_45: u8 = 0u8;
let mut t_46: Big = Big::default();
let mut t_47: Big = Big::default();
let mut r_48: Big = Big::default();
let mut r_49: Big = Big::default();
let mut r_50: Big = Big::default();
let mut r_51: Big = Big::default();
let mut r_52: Big = Big::default();
let mut x_53: Big = Big::default();
let mut t_54: Tstd_Tuple2_4d246892 = Tstd_Tuple2_4d246892::__nm_zero();
let mut t_55: u8 = 0u8;
let mut t_56: u8 = 0u8;
let mut t_57: u8 = 0u8;
let mut t_58: Tstd_Tuple2_66af64d6 = Tstd_Tuple2_66af64d6::__nm_zero();
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: u8 = 0u8;
let mut t_62: u8 = 0u8;
let mut t_63: u8 = 0u8;
let mut t_64: Tstd_Tuple2_4d246892 = Tstd_Tuple2_4d246892::__nm_zero();
let mut t_65: Tstd_Tuple2_66af64d6 = Tstd_Tuple2_66af64d6::__nm_zero();
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: u64 = 0u64;
let mut t_68: Big = Big::default();
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: u8 = 0u8;
let mut t_75: u8 = 0u8;
let mut t_76: u8 = 0u8;
let mut t_77: Tstd_Tuple2_4d246892 = Tstd_Tuple2_4d246892::__nm_zero();
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: u64 = 0u64;
let mut t_80: Big = Big::default();
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: u8 = 0u8;
let mut t_84: Tstd_Tuple2_4d246892 = Tstd_Tuple2_4d246892::__nm_zero();
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: u64 = 0u64;
let mut t_87: Big = Big::default();
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: Arc<String> = Arc::new(String::new());
let mut t_92: Tstd_Tuple2_4d246892 = Tstd_Tuple2_4d246892::__nm_zero();
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: u64 = 0u64;
let mut t_95: Big = Big::default();
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: Arc<String> = Arc::new(String::new());
let mut t_99: Arc<String> = Arc::new(String::new());
let mut r_100: Tstd_Tuple2_66af64d6 = Tstd_Tuple2_66af64d6::__nm_zero();
let mut r_101: Tstd_Tuple2_66af64d6 = Tstd_Tuple2_66af64d6::__nm_zero();
let mut r_102: Tstd_Tuple2_66af64d6 = Tstd_Tuple2_66af64d6::__nm_zero();
let mut r_103: Tstd_Tuple2_66af64d6 = Tstd_Tuple2_66af64d6::__nm_zero();
let mut t_104: Arc<String> = Arc::new(String::new());
let mut x_105: u8 = 0u8;
let mut t_106: Tstd_Tuple2_4d246892 = Tstd_Tuple2_4d246892::__nm_zero();
let mut t_107: u8 = 0u8;
let mut t_108: u8 = 0u8;
let mut r_109: Big = Big::default();
let mut r_110: Tstd_Tuple2_3c389b07 = Tstd_Tuple2_3c389b07::__nm_zero();
let mut t_111: Arc<String> = Arc::new(String::new());
let mut t_112: Arc<String> = Arc::new(String::new());
let mut t_113: Arc<String> = Arc::new(String::new());
let mut t_114: Arc<String> = Arc::new(String::new());
let mut t_115: Arc<String> = Arc::new(String::new());
let mut t_116: Arc<String> = Arc::new(String::new());
let mut t_117: Arc<String> = Arc::new(String::new());
let mut t_118: Arc<String> = Arc::new(String::new());
let mut t_119: Arc<String> = Arc::new(String::new());
let mut t_120: Arc<String> = Arc::new(String::new());
let mut x_121: Arc<String> = Arc::new(String::new());
let mut t_122: Arc<String> = Arc::new(String::new());
let mut t_123: Arc<String> = Arc::new(String::new());
let mut t_124: Arc<String> = Arc::new(String::new());
let mut t_125: Arc<String> = Arc::new(String::new());
let mut t_126: Arc<String> = Arc::new(String::new());
t_0 = k_strata_verification_lean_write_scenario_08f568bd_u_k51df75f5();
t_1 = __nm_cat(a2, &*{t_0});
t_2 = __nm_bdec(a1);
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_verification_lean_write_scenario_08f568bd_u_k4ad0e77b();
x_5 = __nm_cat(t_3, &*{t_4});
t_6 = k_strata_verification_lean_Lcg_below_48a167a6_u(a0, 16u64);
t_7 = Big::S(10i64);
t_8 = __nm_bofu(((t_6.f_0) as u128));
x_9 = __nm_badd(t_7, t_8);
t_10 = Big::S(0i64);
t_11 = k_std_array_range_b5e8a0dd_u(t_10, x_9);
t_12 = Tstd_Tuple2_6d9f6a0b { f_0: t_6.f_1, f_1: x_5 };
t_13 = t_12;
t_15 = 0u64;
t_16 = (t_11.len() as u64);
'l_L_17: loop {
__nm_tick("strata.verification.lean.write_scenario");
if ((((t_15) >= (t_16)) as u8)) != 0 {
break 'l_L_17;
} else {
}
t_14 = t_11[__nm_ix(t_15)].clone();
t_18 = k_strata_verification_lean_Lcg_below_48a167a6_u(t_13.f_0, 12u64);
t_19 = (((t_18.f_0.clone()) == (0u64)) as u8);
if (t_19) != 0 {
r_24 = Big::S(3i64);
} else {
t_20 = (((1u64) <= (t_18.f_0.clone())) as u8);
t_21 = (((t_18.f_0) <= (2u64)) as u8);
t_22 = ((t_20) & (t_21));
if (t_22) != 0 {
r_23 = Big::S(2i64);
} else {
r_23 = Big::S(1i64);
}
r_24 = r_23;
}
x_25 = r_24;
t_26 = Big::S(2i64);
t_27 = __nm_beq(x_25.clone(), t_26);
if (t_27) != 0 {
r_28 = Big::S(200i64);
} else {
r_28 = Big::S(100i64);
}
x_29 = r_28;
t_30 = k_strata_verification_lean_Lcg_below_48a167a6_u(t_18.f_1, 14u64);
t_31 = (((t_30.f_0.clone()) == (0u64)) as u8);
if (t_31) != 0 {
r_52 = Big::S(999i64);
} else {
t_32 = (((t_30.f_0.clone()) == (1u64)) as u8);
if (t_32) != 0 {
t_33 = Big::S(100i64);
t_34 = __nm_beq(x_29.clone(), t_33);
if (t_34) != 0 {
r_35 = Big::S(201i64);
} else {
r_35 = Big::S(101i64);
}
r_51 = r_35;
} else {
t_36 = (((2u64) <= (t_30.f_0.clone())) as u8);
t_37 = (((t_30.f_0.clone()) <= (3u64)) as u8);
t_38 = ((t_36) & (t_37));
if (t_38) != 0 {
r_50 = x_29.clone();
} else {
t_39 = (((4u64) <= (t_30.f_0.clone())) as u8);
t_40 = (((t_30.f_0.clone()) <= (5u64)) as u8);
t_41 = ((t_39) & (t_40));
if (t_41) != 0 {
t_42 = Big::S(1i64);
r_49 = __nm_badd(x_29.clone(), t_42);
} else {
t_43 = (((6u64) <= (t_30.f_0.clone())) as u8);
t_44 = (((t_30.f_0) <= (9u64)) as u8);
t_45 = ((t_43) & (t_44));
if (t_45) != 0 {
t_46 = Big::S(2i64);
r_48 = __nm_badd(x_29.clone(), t_46);
} else {
t_47 = Big::S(3i64);
r_48 = __nm_badd(x_29.clone(), t_47);
}
r_49 = r_48;
}
r_50 = r_49;
}
r_51 = r_50;
}
r_52 = r_51;
}
x_53 = r_52;
t_54 = k_strata_verification_lean_Lcg_below_48a167a6_u(t_30.f_1, 20u64);
t_55 = (((0u64) <= (t_54.f_0.clone())) as u8);
t_56 = (((t_54.f_0.clone()) <= (7u64)) as u8);
t_57 = ((t_55) & (t_56));
if (t_57) != 0 {
t_58 = k_strata_verification_lean_field_tokens_0bd5f7df(t_54.f_1);
t_59 = k_strata_verification_lean_write_scenario_08f568bd_u_k2e219e82();
t_60 = __nm_cat(t_59, &*{t_58.f_0});
r_103 = Tstd_Tuple2_66af64d6 { f_0: t_60, f_1: t_58.f_1 };
} else {
t_61 = (((8u64) <= (t_54.f_0.clone())) as u8);
t_62 = (((t_54.f_0.clone()) <= (13u64)) as u8);
t_63 = ((t_61) & (t_62));
if (t_63) != 0 {
t_64 = k_strata_verification_lean_Lcg_below_48a167a6_u(t_54.f_1, 6u64);
t_65 = k_strata_verification_lean_field_tokens_0bd5f7df(t_64.f_1);
t_66 = k_strata_verification_lean_write_scenario_08f568bd_u_k2a4dad16();
t_67 = (1u64).wrapping_add(t_64.f_0);
t_68 = __nm_bofu(((t_67) as u128));
t_69 = __nm_bdec(t_68);
t_70 = __nm_cat(t_66, &*{t_69});
t_71 = k_strata_verification_lean_write_scenario_08f568bd_u_k4ed90b83();
t_72 = __nm_cat(t_70, &*{t_71});
t_73 = __nm_cat(t_72, &*{t_65.f_0});
r_102 = Tstd_Tuple2_66af64d6 { f_0: t_73, f_1: t_65.f_1 };
} else {
t_74 = (((14u64) <= (t_54.f_0.clone())) as u8);
t_75 = (((t_54.f_0.clone()) <= (16u64)) as u8);
t_76 = ((t_74) & (t_75));
if (t_76) != 0 {
t_77 = k_strata_verification_lean_Lcg_below_48a167a6_u(t_54.f_1, 6u64);
t_78 = k_strata_verification_lean_write_scenario_08f568bd_u_k571566b6();
t_79 = (1u64).wrapping_add(t_77.f_0);
t_80 = __nm_bofu(((t_79) as u128));
t_81 = __nm_bdec(t_80);
t_82 = __nm_cat(t_78, &*{t_81});
r_101 = Tstd_Tuple2_66af64d6 { f_0: t_82, f_1: t_77.f_1 };
} else {
t_83 = (((t_54.f_0) == (17u64)) as u8);
if (t_83) != 0 {
t_84 = k_strata_verification_lean_Lcg_below_48a167a6_u(t_54.f_1, 3u64);
t_85 = k_strata_verification_lean_write_scenario_08f568bd_u_kfa9d7e79();
t_86 = (1u64).wrapping_add(t_84.f_0);
t_87 = __nm_bofu(((t_86) as u128));
t_88 = __nm_bdec(t_87);
t_89 = __nm_cat(t_85, &*{t_88});
t_90 = k_strata_verification_lean_write_scenario_08f568bd_u_k9ca8ae60();
t_91 = __nm_cat(t_89, &*{t_90});
r_100 = Tstd_Tuple2_66af64d6 { f_0: t_91, f_1: t_84.f_1 };
} else {
t_92 = k_strata_verification_lean_Lcg_below_48a167a6_u(t_54.f_1, 3u64);
t_93 = k_strata_verification_lean_write_scenario_08f568bd_u_kfa9d7e79();
t_94 = (1u64).wrapping_add(t_92.f_0);
t_95 = __nm_bofu(((t_94) as u128));
t_96 = __nm_bdec(t_95);
t_97 = __nm_cat(t_93, &*{t_96});
t_98 = k_strata_verification_lean_write_scenario_08f568bd_u_k04b550da();
t_99 = __nm_cat(t_97, &*{t_98});
r_100 = Tstd_Tuple2_66af64d6 { f_0: t_99, f_1: t_92.f_1 };
}
r_101 = r_100;
}
r_102 = r_101;
}
r_103 = r_102;
}
t_104 = k_strata_verification_lean_write_scenario_08f568bd_u_k910f55dc();
x_105 = k_std_str_starts_with_27c40306_u(r_103.f_0.clone(), t_104);
if (x_105) != 0 {
t_106 = k_strata_verification_lean_Lcg_below_48a167a6_u(r_103.f_1, 4u64);
t_107 = (((t_106.f_0) == (0u64)) as u8);
t_108 = ((t_107) ^ (1u8));
if (t_108) != 0 {
r_109 = x_29;
} else {
r_109 = x_53;
}
r_110 = Tstd_Tuple2_3c389b07 { f_0: r_109, f_1: t_106.f_1 };
} else {
r_110 = Tstd_Tuple2_3c389b07 { f_0: x_53, f_1: r_103.f_1 };
}
t_111 = k_strata_verification_lean_write_scenario_08f568bd_u_k3a26da95();
t_112 = __nm_bdec(x_25);
t_113 = __nm_cat(t_111, &*{t_112});
t_114 = k_strata_verification_lean_write_scenario_08f568bd_u_k4ed90b83();
t_115 = __nm_cat(t_113, &*{t_114});
t_116 = __nm_bdec(r_110.f_0);
t_117 = __nm_cat(t_115, &*{t_116});
t_118 = k_strata_verification_lean_write_scenario_08f568bd_u_k4ed90b83();
t_119 = __nm_cat(t_117, &*{t_118});
t_120 = __nm_cat(t_119, &*{r_103.f_0});
x_121 = k_std_str_trim_end_108f2c27(t_120);
t_122 = __nm_cat(t_13.f_1, &*{x_121});
t_123 = k_strata_verification_lean_write_scenario_08f568bd_u_k4ad0e77b();
t_124 = __nm_cat(t_122, &*{t_123});
t_13 = Tstd_Tuple2_6d9f6a0b { f_0: r_110.f_1, f_1: t_124 };
t_15 = (t_15).wrapping_add(1u64);
}
t_125 = k_strata_verification_lean_write_scenario_08f568bd_u_k97438d79();
t_126 = __nm_cat(t_13.f_1, &*{t_125});
return Tstd_Tuple2_6d9f6a0b { f_0: t_13.f_0, f_1: t_126 };
}

fn k_strata_verification_lean_write_scenario_08f568bd_u_k04b550da__nm_init() -> Arc<String> {
return Arc::new(String::from(" lax"));
}

pub fn k_strata_verification_lean_write_scenario_08f568bd_u_k04b550da() -> Arc<String> { __nm_konst(4814689986850865132u64, "k_strata_verification_lean_write_scenario_08f568bd_u_k04b550da", k_strata_verification_lean_write_scenario_08f568bd_u_k04b550da__nm_init) }

fn k_strata_verification_lean_write_scenario_08f568bd_u_k2a4dad16__nm_init() -> Arc<String> {
return Arc::new(String::from("update "));
}

pub fn k_strata_verification_lean_write_scenario_08f568bd_u_k2a4dad16() -> Arc<String> { __nm_konst(17373834151689636130u64, "k_strata_verification_lean_write_scenario_08f568bd_u_k2a4dad16", k_strata_verification_lean_write_scenario_08f568bd_u_k2a4dad16__nm_init) }

fn k_strata_verification_lean_write_scenario_08f568bd_u_k2e219e82__nm_init() -> Arc<String> {
return Arc::new(String::from("create "));
}

pub fn k_strata_verification_lean_write_scenario_08f568bd_u_k2e219e82() -> Arc<String> { __nm_konst(12528813347636571968u64, "k_strata_verification_lean_write_scenario_08f568bd_u_k2e219e82", k_strata_verification_lean_write_scenario_08f568bd_u_k2e219e82__nm_init) }

fn k_strata_verification_lean_write_scenario_08f568bd_u_k3a26da95__nm_init() -> Arc<String> {
return Arc::new(String::from("op "));
}

pub fn k_strata_verification_lean_write_scenario_08f568bd_u_k3a26da95() -> Arc<String> { __nm_konst(8239341494016262901u64, "k_strata_verification_lean_write_scenario_08f568bd_u_k3a26da95", k_strata_verification_lean_write_scenario_08f568bd_u_k3a26da95__nm_init) }

fn k_strata_verification_lean_write_scenario_08f568bd_u_k4ad0e77b__nm_init() -> Arc<String> {
return Arc::new(String::from("\u{a}"));
}

pub fn k_strata_verification_lean_write_scenario_08f568bd_u_k4ad0e77b() -> Arc<String> { __nm_konst(18324580862557529509u64, "k_strata_verification_lean_write_scenario_08f568bd_u_k4ad0e77b", k_strata_verification_lean_write_scenario_08f568bd_u_k4ad0e77b__nm_init) }

fn k_strata_verification_lean_write_scenario_08f568bd_u_k4ed90b83__nm_init() -> Arc<String> {
return Arc::new(String::from(" "));
}

pub fn k_strata_verification_lean_write_scenario_08f568bd_u_k4ed90b83() -> Arc<String> { __nm_konst(4472470132942212688u64, "k_strata_verification_lean_write_scenario_08f568bd_u_k4ed90b83", k_strata_verification_lean_write_scenario_08f568bd_u_k4ed90b83__nm_init) }

fn k_strata_verification_lean_write_scenario_08f568bd_u_k51df75f5__nm_init() -> Arc<String> {
return Arc::new(String::from("scenario s"));
}

pub fn k_strata_verification_lean_write_scenario_08f568bd_u_k51df75f5() -> Arc<String> { __nm_konst(3891399154760934410u64, "k_strata_verification_lean_write_scenario_08f568bd_u_k51df75f5", k_strata_verification_lean_write_scenario_08f568bd_u_k51df75f5__nm_init) }

fn k_strata_verification_lean_write_scenario_08f568bd_u_k571566b6__nm_init() -> Arc<String> {
return Arc::new(String::from("delete "));
}

pub fn k_strata_verification_lean_write_scenario_08f568bd_u_k571566b6() -> Arc<String> { __nm_konst(11310556677268269589u64, "k_strata_verification_lean_write_scenario_08f568bd_u_k571566b6", k_strata_verification_lean_write_scenario_08f568bd_u_k571566b6__nm_init) }

fn k_strata_verification_lean_write_scenario_08f568bd_u_k910f55dc__nm_init() -> Arc<String> {
return Arc::new(String::from("require"));
}

pub fn k_strata_verification_lean_write_scenario_08f568bd_u_k910f55dc() -> Arc<String> { __nm_konst(10336184559342252624u64, "k_strata_verification_lean_write_scenario_08f568bd_u_k910f55dc", k_strata_verification_lean_write_scenario_08f568bd_u_k910f55dc__nm_init) }

fn k_strata_verification_lean_write_scenario_08f568bd_u_k97438d79__nm_init() -> Arc<String> {
return Arc::new(String::from("end\u{a}"));
}

pub fn k_strata_verification_lean_write_scenario_08f568bd_u_k97438d79() -> Arc<String> { __nm_konst(12452027746777042954u64, "k_strata_verification_lean_write_scenario_08f568bd_u_k97438d79", k_strata_verification_lean_write_scenario_08f568bd_u_k97438d79__nm_init) }

fn k_strata_verification_lean_write_scenario_08f568bd_u_k9ca8ae60__nm_init() -> Arc<String> {
return Arc::new(String::from(" strict"));
}

pub fn k_strata_verification_lean_write_scenario_08f568bd_u_k9ca8ae60() -> Arc<String> { __nm_konst(1434963397993832437u64, "k_strata_verification_lean_write_scenario_08f568bd_u_k9ca8ae60", k_strata_verification_lean_write_scenario_08f568bd_u_k9ca8ae60__nm_init) }

fn k_strata_verification_lean_write_scenario_08f568bd_u_kfa9d7e79__nm_init() -> Arc<String> {
return Arc::new(String::from("require "));
}

pub fn k_strata_verification_lean_write_scenario_08f568bd_u_kfa9d7e79() -> Arc<String> { __nm_konst(13686971400009290512u64, "k_strata_verification_lean_write_scenario_08f568bd_u_kfa9d7e79", k_strata_verification_lean_write_scenario_08f568bd_u_kfa9d7e79__nm_init) }

