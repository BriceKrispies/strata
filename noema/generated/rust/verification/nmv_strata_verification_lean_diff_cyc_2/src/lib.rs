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
use nmv_std_char_cyc_5::*;
use nmv_std_char_cyc_6::*;
use nmv_std_char_cyc_7::*;
use nmv_std_char_cyc_8::*;
use nmv_std_char_cyc_9::*;
use nmv_std_cmp::*;
use nmv_std_eq::*;
use nmv_std_set::*;
use nmv_std_utf8::*;
use nmv_strata_kernel_debug_cyc_1::*;
use nmv_strata_kernel_debug_cyc_2::*;
use nmv_strata_kernel_model::*;
use nmv_strata_types_1::*;
use nmv_strata_types_2::*;
use nmv_strata_verification_lean_diff_cyc_1::*;

#[derive(Clone)]
pub struct Tstd_Tuple2_e627a190 {
pub f_0: Tstrata_verification_lean_diff_Lcg,
pub f_1: Arc<Vec<i64>>,
}

impl Tstd_Tuple2_e627a190 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_e627a190 { f_0: Tstrata_verification_lean_diff_Lcg { f_0: 0u64 }, f_1: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple3_544b0e92 {
pub f_0: Arc<str>,
pub f_1: Arc<str>,
pub f_2: Tstrata_verification_lean_diff_Lcg,
}

impl Tstd_Tuple3_544b0e92 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple3_544b0e92 { f_0: Arc::<str>::from(""), f_1: Arc::<str>::from(""), f_2: Tstrata_verification_lean_diff_Lcg { f_0: 0u64 } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple3_8d4b9b2a {
pub f_0: Arc<str>,
pub f_1: Arc<Vec<Arc<str>>>,
pub f_2: Tstrata_verification_lean_diff_Lcg,
}

impl Tstd_Tuple3_8d4b9b2a {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple3_8d4b9b2a { f_0: Arc::<str>::from(""), f_1: Arc::new(Vec::new()), f_2: Tstrata_verification_lean_diff_Lcg { f_0: 0u64 } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple3_9474a0b9 {
pub f_0: Tstrata_verification_lean_diff_Lcg,
pub f_1: Tstrata_verification_lean_diff_SettingGuess,
pub f_2: Arc<Vec<Tstrata_verification_lean_diff_Op>>,
}

impl Tstd_Tuple3_9474a0b9 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple3_9474a0b9 { f_0: Tstrata_verification_lean_diff_Lcg { f_0: 0u64 }, f_1: Tstrata_verification_lean_diff_SettingGuess { f_0: Tstd_Map_035f244f { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Map_035f244f { f_0: Arc::new(Vec::new()) } }, f_2: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple3_b18943ad {
pub f_0: Arc<Vec<Arc<str>>>,
pub f_1: Tstrata_verification_lean_diff_Lcg,
pub f_2: Arc<Vec<Tstrata_verification_lean_diff_Op>>,
}

impl Tstd_Tuple3_b18943ad {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple3_b18943ad { f_0: Arc::new(Vec::new()), f_1: Tstrata_verification_lean_diff_Lcg { f_0: 0u64 }, f_2: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple3_b877ac5d {
pub f_0: Tstrata_verification_lean_diff_Op,
pub f_1: Tstrata_verification_lean_diff_Lcg,
pub f_2: Tstrata_verification_lean_diff_SettingGuess,
}

impl Tstd_Tuple3_b877ac5d {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple3_b877ac5d { f_0: Tstrata_verification_lean_diff_Op { f_0: 0u64, f_1: Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(0u64)) }, f_2: 0u64, f_3: Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C0(Arc::new(Vec::new()))) }, f_4: Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) } }, f_1: Tstrata_verification_lean_diff_Lcg { f_0: 0u64 }, f_2: Tstrata_verification_lean_diff_SettingGuess { f_0: Tstd_Map_035f244f { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Map_035f244f { f_0: Arc::new(Vec::new()) } } } }
}

#[derive(Clone)]
pub struct Tstrata_verification_lean_diff_SettingGuess {
pub f_0: Tstd_Map_035f244f,
pub f_1: Tstd_Map_035f244f,
}

impl Tstrata_verification_lean_diff_SettingGuess {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_verification_lean_diff_SettingGuess { f_0: Tstd_Map_035f244f { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Map_035f244f { f_0: Arc::new(Vec::new()) } } }
}

pub fn k_strata_verification_lean_diff_CURSOR_REC_9cf6d679(mut a0: u8) -> u64 {
return 18446744073709551615u64;
}

pub fn k_strata_verification_lean_diff_Caller_tok_21d737e6(mut a0: Tstrata_verification_lean_diff_Caller) -> Arc<str> {
let mut v_0: u64 = 0u64;
let mut t_1: Big = Big::default();
let mut r_2: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_verification_lean_diff_Caller::C0(__f0) => {
v_0 = __f0.clone();
t_1 = __nm_bofu(((v_0) as u128));
r_2 = __nm_bdec(t_1);
}
__nm_Tstrata_verification_lean_diff_Caller::C1 => {
r_2 = Arc::<str>::from("system");
}
__nm_Tstrata_verification_lean_diff_Caller::C2 => {
r_2 = Arc::<str>::from("anon");
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

pub fn k_strata_verification_lean_diff_INVOKE_KIN_dabb51a2(mut a0: u8) -> Arc<Vec<Arc<str>>> {
let mut t_0: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<str>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::<str>::from("invoke ok"); __nm_push("strata.verification.lean_diff.INVOKE_KINDS", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::<str>::from("invoke err unauthorized"); __nm_push("strata.verification.lean_diff.INVOKE_KINDS", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = Arc::<str>::from("invoke err invalid_intent"); __nm_push("strata.verification.lean_diff.INVOKE_KINDS", &mut __t, __v); __t };
t_4 = { let mut __t = t_3; let __v = Arc::<str>::from("invoke err invalid"); __nm_push("strata.verification.lean_diff.INVOKE_KINDS", &mut __t, __v); __t };
t_5 = { let mut __t = t_4; let __v = Arc::<str>::from("invoke err limit_exceeded"); __nm_push("strata.verification.lean_diff.INVOKE_KINDS", &mut __t, __v); __t };
t_6 = { let mut __t = t_5; let __v = Arc::<str>::from("invoke err not_found"); __nm_push("strata.verification.lean_diff.INVOKE_KINDS", &mut __t, __v); __t };
t_7 = { let mut __t = t_6; let __v = Arc::<str>::from("invoke err constraint_violated"); __nm_push("strata.verification.lean_diff.INVOKE_KINDS", &mut __t, __v); __t };
t_8 = { let mut __t = t_7; let __v = Arc::<str>::from("invoke err still_referenced"); __nm_push("strata.verification.lean_diff.INVOKE_KINDS", &mut __t, __v); __t };
return { let mut __t = t_8; let __v = Arc::<str>::from("invoke err version_conflict"); __nm_push("strata.verification.lean_diff.INVOKE_KINDS", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_diff_LEDGER_KIN_67d3f45b(mut a0: u8) -> Arc<Vec<Arc<str>>> {
let mut t_0: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_10: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_11: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_13: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_17: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_18: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_19: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_20: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_21: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_22: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<str>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::<str>::from("ledger-post ok"); __nm_push("strata.verification.lean_diff.LEDGER_KINDS", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::<str>::from("ledger-post ok replay"); __nm_push("strata.verification.lean_diff.LEDGER_KINDS", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = Arc::<str>::from("ledger-post ok correction"); __nm_push("strata.verification.lean_diff.LEDGER_KINDS", &mut __t, __v); __t };
t_4 = { let mut __t = t_3; let __v = Arc::<str>::from("ledger-post ok multi"); __nm_push("strata.verification.lean_diff.LEDGER_KINDS", &mut __t, __v); __t };
t_5 = { let mut __t = t_4; let __v = Arc::<str>::from("ledger-post err unauthorized"); __nm_push("strata.verification.lean_diff.LEDGER_KINDS", &mut __t, __v); __t };
t_6 = { let mut __t = t_5; let __v = Arc::<str>::from("ledger-post err not_found"); __nm_push("strata.verification.lean_diff.LEDGER_KINDS", &mut __t, __v); __t };
t_7 = { let mut __t = t_6; let __v = Arc::<str>::from("ledger-post err invalid_intent"); __nm_push("strata.verification.lean_diff.LEDGER_KINDS", &mut __t, __v); __t };
t_8 = { let mut __t = t_7; let __v = Arc::<str>::from("ledger-post err self_action"); __nm_push("strata.verification.lean_diff.LEDGER_KINDS", &mut __t, __v); __t };
t_9 = { let mut __t = t_8; let __v = Arc::<str>::from("ledger-post err version_conflict"); __nm_push("strata.verification.lean_diff.LEDGER_KINDS", &mut __t, __v); __t };
t_10 = { let mut __t = t_9; let __v = Arc::<str>::from("ledger-post err constraint_violated"); __nm_push("strata.verification.lean_diff.LEDGER_KINDS", &mut __t, __v); __t };
t_11 = { let mut __t = t_10; let __v = Arc::<str>::from("ledger-tx ok"); __nm_push("strata.verification.lean_diff.LEDGER_KINDS", &mut __t, __v); __t };
t_12 = { let mut __t = t_11; let __v = Arc::<str>::from("ledger-tx ok replay"); __nm_push("strata.verification.lean_diff.LEDGER_KINDS", &mut __t, __v); __t };
t_13 = { let mut __t = t_12; let __v = Arc::<str>::from("ledger-tx err unauthorized"); __nm_push("strata.verification.lean_diff.LEDGER_KINDS", &mut __t, __v); __t };
t_14 = { let mut __t = t_13; let __v = Arc::<str>::from("ledger-tx err invalid_intent"); __nm_push("strata.verification.lean_diff.LEDGER_KINDS", &mut __t, __v); __t };
t_15 = { let mut __t = t_14; let __v = Arc::<str>::from("ledger-tx err constraint_violated"); __nm_push("strata.verification.lean_diff.LEDGER_KINDS", &mut __t, __v); __t };
t_16 = { let mut __t = t_15; let __v = Arc::<str>::from("ledger-tx err version_conflict"); __nm_push("strata.verification.lean_diff.LEDGER_KINDS", &mut __t, __v); __t };
t_17 = { let mut __t = t_16; let __v = Arc::<str>::from("ledger-expire ok entries>0"); __nm_push("strata.verification.lean_diff.LEDGER_KINDS", &mut __t, __v); __t };
t_18 = { let mut __t = t_17; let __v = Arc::<str>::from("ledger-expire err unauthorized"); __nm_push("strata.verification.lean_diff.LEDGER_KINDS", &mut __t, __v); __t };
t_19 = { let mut __t = t_18; let __v = Arc::<str>::from("ledger-expire err invalid_intent"); __nm_push("strata.verification.lean_diff.LEDGER_KINDS", &mut __t, __v); __t };
t_20 = { let mut __t = t_19; let __v = Arc::<str>::from("read-ledger ok ledger-read"); __nm_push("strata.verification.lean_diff.LEDGER_KINDS", &mut __t, __v); __t };
t_21 = { let mut __t = t_20; let __v = Arc::<str>::from("read-ledger ok owner"); __nm_push("strata.verification.lean_diff.LEDGER_KINDS", &mut __t, __v); __t };
t_22 = { let mut __t = t_21; let __v = Arc::<str>::from("read-ledger err unauthorized"); __nm_push("strata.verification.lean_diff.LEDGER_KINDS", &mut __t, __v); __t };
return { let mut __t = t_22; let __v = Arc::<str>::from("read-ledger err not_found"); __nm_push("strata.verification.lean_diff.LEDGER_KINDS", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_diff_Lcg_pick_878a840c_u(mut a0: Tstrata_verification_lean_diff_Lcg, mut a1: Arc<Vec<i64>>) -> Tstd_Tuple2_96f9e85c {
let mut t_0: Big = Big::default();
let mut t_1: u64 = 0u64;
let mut x_2: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut x_3: u64 = 0u64;
let mut x_4: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: i64 = 0i64;
t_0 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_0.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.Lcg.pick", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_1 = ((__nm_btos(t_0)) as u64);
x_2 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(a0, t_1);
x_3 = x_2.f_0.clone();
x_4 = x_2.f_1.clone();
x_5 = __nm_bofu(((x_3) as u128));
t_6 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.Lcg.pick", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = a1[__nm_ix(((__nm_btos(x_5)) as u64))].clone();
return Tstd_Tuple2_96f9e85c { f_0: t_7, f_1: x_4 };
}

pub fn k_strata_verification_lean_diff_MIN_OUTCOM_f754e087(mut a0: u8) -> Big {
return Big::S(20i64);
}

pub fn k_strata_verification_lean_diff_Op_render_34bbe9e0(mut a0: Tstrata_verification_lean_diff_Op) -> Arc<str> {
let mut t_0: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_1: u64 = 0u64;
let mut t_2: Big = Big::default();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut r_4: Arc<str> = Arc::<str>::from("");
let mut x_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut x_7: Arc<str> = Arc::<str>::from("");
let mut t_8: u64 = 0u64;
let mut t_9: u8 = 0u8;
let mut t_10: u64 = 0u64;
let mut t_11: Big = Big::default();
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: u64 = 0u64;
let mut t_17: Big = Big::default();
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: u64 = 0u64;
let mut t_25: Big = Big::default();
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut r_27: Arc<str> = Arc::<str>::from("");
let mut x_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut v_30: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut v_33: u64 = 0u64;
let mut v_34: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_35: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Big = Big::default();
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut v_43: u64 = 0u64;
let mut v_44: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_45: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut v_52: u64 = 0u64;
let mut v_53: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut v_58: u64 = 0u64;
let mut v_59: u8 = 0u8;
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Big = Big::default();
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut r_65: Arc<str> = Arc::<str>::from("");
let mut v_66: u64 = 0u64;
let mut v_67: u8 = 0u8;
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Big = Big::default();
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut r_73: Arc<str> = Arc::<str>::from("");
let mut v_74: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut t_77: u64 = 0u64;
let mut t_78: u64 = 0u64;
let mut t_79: u64 = 0u64;
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Big = Big::default();
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut v_84: u64 = 0u64;
let mut v_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut t_87: Big = Big::default();
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Arc<str> = Arc::<str>::from("");
let mut v_91: u64 = 0u64;
let mut v_92: u64 = 0u64;
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut t_94: Big = Big::default();
let mut t_95: Arc<str> = Arc::<str>::from("");
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut t_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Big = Big::default();
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut v_100: u64 = 0u64;
let mut v_101: u64 = 0u64;
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: Big = Big::default();
let mut t_104: Arc<str> = Arc::<str>::from("");
let mut t_105: Arc<str> = Arc::<str>::from("");
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut t_107: Big = Big::default();
let mut t_108: Arc<str> = Arc::<str>::from("");
let mut v_109: u64 = 0u64;
let mut v_110: Arc<str> = Arc::<str>::from("");
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut t_112: Big = Big::default();
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut v_116: u64 = 0u64;
let mut v_117: u64 = 0u64;
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Big = Big::default();
let mut t_120: Arc<str> = Arc::<str>::from("");
let mut t_121: Arc<str> = Arc::<str>::from("");
let mut t_122: Arc<str> = Arc::<str>::from("");
let mut t_123: Big = Big::default();
let mut t_124: Arc<str> = Arc::<str>::from("");
let mut v_125: u64 = 0u64;
let mut v_126: u64 = 0u64;
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut t_128: Big = Big::default();
let mut t_129: Arc<str> = Arc::<str>::from("");
let mut t_130: Arc<str> = Arc::<str>::from("");
let mut t_131: Arc<str> = Arc::<str>::from("");
let mut t_132: Big = Big::default();
let mut t_133: Arc<str> = Arc::<str>::from("");
let mut v_134: u64 = 0u64;
let mut v_135: u64 = 0u64;
let mut t_136: Arc<str> = Arc::<str>::from("");
let mut t_137: Big = Big::default();
let mut t_138: Arc<str> = Arc::<str>::from("");
let mut t_139: Arc<str> = Arc::<str>::from("");
let mut t_140: Arc<str> = Arc::<str>::from("");
let mut t_141: Big = Big::default();
let mut t_142: Arc<str> = Arc::<str>::from("");
let mut v_143: u64 = 0u64;
let mut v_144: u64 = 0u64;
let mut t_145: Arc<str> = Arc::<str>::from("");
let mut t_146: Big = Big::default();
let mut t_147: Arc<str> = Arc::<str>::from("");
let mut t_148: Arc<str> = Arc::<str>::from("");
let mut t_149: Arc<str> = Arc::<str>::from("");
let mut t_150: Big = Big::default();
let mut t_151: Arc<str> = Arc::<str>::from("");
let mut v_152: u64 = 0u64;
let mut v_153: Arc<str> = Arc::<str>::from("");
let mut v_154: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut v_155: u64 = 0u64;
let mut t_156: Arc<str> = Arc::<str>::from("");
let mut t_157: Big = Big::default();
let mut t_158: Arc<str> = Arc::<str>::from("");
let mut t_159: Arc<str> = Arc::<str>::from("");
let mut t_160: Arc<str> = Arc::<str>::from("");
let mut t_161: Arc<str> = Arc::<str>::from("");
let mut t_162: Arc<str> = Arc::<str>::from("");
let mut t_163: Big = Big::default();
let mut t_164: Big = Big::default();
let mut t_165: u8 = 0u8;
let mut t_166: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_167: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_168: u64 = 0u64;
let mut t_169: u64 = 0u64;
let mut t_170: u64 = 0u64;
let mut t_172: Big = Big::default();
let mut t_173: Arc<str> = Arc::<str>::from("");
let mut v_174: Arc<str> = Arc::<str>::from("");
let mut t_175: Arc<str> = Arc::<str>::from("");
let mut t_176: Big = Big::default();
let mut t_177: Arc<str> = Arc::<str>::from("");
let mut t_178: Arc<str> = Arc::<str>::from("");
let mut r_179: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_180: Arc<str> = Arc::<str>::from("");
let mut r_181: Arc<str> = Arc::<str>::from("");
let mut r_182: Arc<str> = Arc::<str>::from("");
let mut t_183: Arc<str> = Arc::<str>::from("");
let mut t_184: Arc<str> = Arc::<str>::from("");
let mut t_185: Big = Big::default();
let mut t_186: Arc<str> = Arc::<str>::from("");
let mut v_187: u64 = 0u64;
let mut t_188: Arc<str> = Arc::<str>::from("");
let mut t_189: Big = Big::default();
let mut t_190: Arc<str> = Arc::<str>::from("");
let mut v_191: u64 = 0u64;
let mut v_192: u64 = 0u64;
let mut v_193: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_194: Arc<str> = Arc::<str>::from("");
let mut t_195: Big = Big::default();
let mut t_196: Arc<str> = Arc::<str>::from("");
let mut t_197: Arc<str> = Arc::<str>::from("");
let mut t_198: Arc<str> = Arc::<str>::from("");
let mut t_199: Big = Big::default();
let mut t_200: Arc<str> = Arc::<str>::from("");
let mut t_201: Arc<str> = Arc::<str>::from("");
let mut v_202: Arc<str> = Arc::<str>::from("");
let mut r_203: Arc<str> = Arc::<str>::from("");
let mut v_204: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_205: u8 = 0u8;
let mut v_206: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_207: Arc<str> = Arc::<str>::from("");
let mut t_208: Arc<str> = Arc::<str>::from("");
let mut t_209: Arc<str> = Arc::<str>::from("");
let mut t_210: Arc<str> = Arc::<str>::from("");
let mut r_211: Arc<str> = Arc::<str>::from("");
let mut t_212: Arc<str> = Arc::<str>::from("");
let mut t_213: Big = Big::default();
let mut t_214: Big = Big::default();
let mut t_215: u8 = 0u8;
let mut t_216: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_217: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_218: Arc<str> = Arc::<str>::from("");
let mut t_219: u64 = 0u64;
let mut t_220: u64 = 0u64;
let mut v_222: Arc<str> = Arc::<str>::from("");
let mut t_223: Arc<str> = Arc::<str>::from("");
let mut t_224: Arc<str> = Arc::<str>::from("");
let mut r_225: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_226: Arc<str> = Arc::<str>::from("");
let mut r_227: Arc<str> = Arc::<str>::from("");
let mut r_228: Arc<str> = Arc::<str>::from("");
let mut v_229: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_230: u64 = 0u64;
let mut t_231: Big = Big::default();
let mut t_232: Arc<str> = Arc::<str>::from("");
let mut t_233: Arc<str> = Arc::<str>::from("");
let mut t_234: Arc<str> = Arc::<str>::from("");
let mut t_235: Arc<str> = Arc::<str>::from("");
let mut t_236: Arc<str> = Arc::<str>::from("");
let mut t_237: u64 = 0u64;
let mut t_238: Big = Big::default();
let mut t_239: Arc<str> = Arc::<str>::from("");
let mut t_240: Arc<str> = Arc::<str>::from("");
let mut t_241: Arc<str> = Arc::<str>::from("");
let mut t_242: Arc<str> = Arc::<str>::from("");
let mut t_243: u64 = 0u64;
let mut t_244: u64 = 0u64;
let mut t_246: Arc<str> = Arc::<str>::from("");
let mut v_247: Arc<str> = Arc::<str>::from("");
let mut v_248: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_249: u64 = 0u64;
let mut t_250: Big = Big::default();
let mut t_251: Arc<str> = Arc::<str>::from("");
let mut t_252: Arc<str> = Arc::<str>::from("");
let mut t_253: Arc<str> = Arc::<str>::from("");
let mut t_254: Arc<str> = Arc::<str>::from("");
let mut t_255: Arc<str> = Arc::<str>::from("");
let mut t_256: Arc<str> = Arc::<str>::from("");
let mut t_257: Arc<str> = Arc::<str>::from("");
let mut t_258: Arc<str> = Arc::<str>::from("");
let mut t_259: u64 = 0u64;
let mut t_260: u64 = 0u64;
let mut t_262: Arc<str> = Arc::<str>::from("");
let mut v_263: Arc<str> = Arc::<str>::from("");
let mut v_264: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_265: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_266: u64 = 0u64;
let mut t_267: Big = Big::default();
let mut t_268: Arc<str> = Arc::<str>::from("");
let mut t_269: Arc<str> = Arc::<str>::from("");
let mut t_270: Arc<str> = Arc::<str>::from("");
let mut t_271: Arc<str> = Arc::<str>::from("");
let mut t_272: Arc<str> = Arc::<str>::from("");
let mut t_273: Arc<str> = Arc::<str>::from("");
let mut t_274: Arc<str> = Arc::<str>::from("");
let mut t_275: Arc<str> = Arc::<str>::from("");
let mut t_276: u64 = 0u64;
let mut t_277: u64 = 0u64;
let mut t_279: Arc<str> = Arc::<str>::from("");
let mut t_280: Arc<str> = Arc::<str>::from("");
let mut t_281: Arc<str> = Arc::<str>::from("");
let mut t_282: Arc<str> = Arc::<str>::from("");
let mut t_283: u64 = 0u64;
let mut t_284: u64 = 0u64;
let mut t_286: Arc<str> = Arc::<str>::from("");
let mut v_287: Arc<str> = Arc::<str>::from("");
let mut v_288: Arc<str> = Arc::<str>::from("");
let mut v_289: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_290: u64 = 0u64;
let mut t_291: Big = Big::default();
let mut t_292: Arc<str> = Arc::<str>::from("");
let mut t_293: Arc<str> = Arc::<str>::from("");
let mut t_294: Arc<str> = Arc::<str>::from("");
let mut t_295: Arc<str> = Arc::<str>::from("");
let mut t_296: Arc<str> = Arc::<str>::from("");
let mut t_297: Arc<str> = Arc::<str>::from("");
let mut t_298: Arc<str> = Arc::<str>::from("");
let mut t_299: Arc<str> = Arc::<str>::from("");
let mut t_300: Arc<str> = Arc::<str>::from("");
let mut t_301: Arc<str> = Arc::<str>::from("");
let mut t_302: u64 = 0u64;
let mut t_303: u64 = 0u64;
let mut t_305: Arc<str> = Arc::<str>::from("");
let mut v_306: Arc<str> = Arc::<str>::from("");
let mut v_307: Arc<str> = Arc::<str>::from("");
let mut v_308: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_309: u64 = 0u64;
let mut v_310: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_311: Arc<str> = Arc::<str>::from("");
let mut t_312: Arc<str> = Arc::<str>::from("");
let mut t_313: Arc<str> = Arc::<str>::from("");
let mut t_314: Arc<str> = Arc::<str>::from("");
let mut v_315: u64 = 0u64;
let mut t_316: Big = Big::default();
let mut t_317: Arc<str> = Arc::<str>::from("");
let mut r_318: Arc<str> = Arc::<str>::from("");
let mut t_319: Arc<str> = Arc::<str>::from("");
let mut t_320: u8 = 0u8;
let mut t_321: Big = Big::default();
let mut t_322: Arc<str> = Arc::<str>::from("");
let mut r_323: Arc<str> = Arc::<str>::from("");
let mut t_324: Arc<str> = Arc::<str>::from("");
let mut v_325: Arc<str> = Arc::<str>::from("");
let mut r_326: Arc<str> = Arc::<str>::from("");
let mut v_327: Arc<str> = Arc::<str>::from("");
let mut t_328: u64 = 0u64;
let mut t_329: Big = Big::default();
let mut t_330: Arc<str> = Arc::<str>::from("");
let mut t_331: Arc<str> = Arc::<str>::from("");
let mut t_332: Arc<str> = Arc::<str>::from("");
let mut t_333: Arc<str> = Arc::<str>::from("");
let mut t_334: Arc<str> = Arc::<str>::from("");
let mut v_335: i64 = 0i64;
let mut v_336: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_337: Arc<str> = Arc::<str>::from("");
let mut t_338: Big = Big::default();
let mut t_339: Arc<str> = Arc::<str>::from("");
let mut t_340: Arc<str> = Arc::<str>::from("");
let mut t_341: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_342: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_343: Arc<str> = Arc::<str>::from("");
let mut t_344: u64 = 0u64;
let mut t_345: u64 = 0u64;
let mut t_347: Arc<str> = Arc::<str>::from("");
let mut v_348: Arc<str> = Arc::<str>::from("");
let mut t_349: Arc<str> = Arc::<str>::from("");
let mut t_350: Arc<str> = Arc::<str>::from("");
let mut t_351: Arc<str> = Arc::<str>::from("");
let mut r_352: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_353: Arc<str> = Arc::<str>::from("");
let mut r_354: Arc<str> = Arc::<str>::from("");
let mut v_355: i64 = 0i64;
let mut v_356: u64 = 0u64;
let mut v_357: i64 = 0i64;
let mut t_358: Arc<str> = Arc::<str>::from("");
let mut t_359: Big = Big::default();
let mut t_360: Arc<str> = Arc::<str>::from("");
let mut t_361: Arc<str> = Arc::<str>::from("");
let mut t_362: Arc<str> = Arc::<str>::from("");
let mut t_363: Big = Big::default();
let mut t_364: Arc<str> = Arc::<str>::from("");
let mut t_365: Arc<str> = Arc::<str>::from("");
let mut t_366: Arc<str> = Arc::<str>::from("");
let mut t_367: Big = Big::default();
let mut t_368: Arc<str> = Arc::<str>::from("");
let mut v_369: i64 = 0i64;
let mut v_370: Arc<str> = Arc::<str>::from("");
let mut v_371: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_372: Arc<str> = Arc::<str>::from("");
let mut t_373: Big = Big::default();
let mut t_374: Arc<str> = Arc::<str>::from("");
let mut t_375: Arc<str> = Arc::<str>::from("");
let mut t_376: Arc<str> = Arc::<str>::from("");
let mut t_377: Arc<str> = Arc::<str>::from("");
let mut t_378: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_379: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_380: Arc<str> = Arc::<str>::from("");
let mut t_381: u64 = 0u64;
let mut t_382: u64 = 0u64;
let mut t_384: Arc<str> = Arc::<str>::from("");
let mut v_385: Arc<str> = Arc::<str>::from("");
let mut t_386: Arc<str> = Arc::<str>::from("");
let mut t_387: Arc<str> = Arc::<str>::from("");
let mut t_388: Arc<str> = Arc::<str>::from("");
let mut r_389: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_390: Arc<str> = Arc::<str>::from("");
let mut r_391: Arc<str> = Arc::<str>::from("");
let mut v_392: u64 = 0u64;
let mut v_393: Arc<str> = Arc::<str>::from("");
let mut v_394: Arc<str> = Arc::<str>::from("");
let mut v_395: u8 = 0u8;
let mut t_396: u64 = 0u64;
let mut t_397: Big = Big::default();
let mut t_398: Arc<str> = Arc::<str>::from("");
let mut t_399: Arc<str> = Arc::<str>::from("");
let mut t_400: Arc<str> = Arc::<str>::from("");
let mut t_401: Arc<str> = Arc::<str>::from("");
let mut t_402: Arc<str> = Arc::<str>::from("");
let mut t_403: Big = Big::default();
let mut t_404: Arc<str> = Arc::<str>::from("");
let mut t_405: Arc<str> = Arc::<str>::from("");
let mut t_406: Arc<str> = Arc::<str>::from("");
let mut t_407: Arc<str> = Arc::<str>::from("");
let mut t_408: u8 = 0u8;
let mut r_409: Arc<str> = Arc::<str>::from("");
let mut t_410: Arc<str> = Arc::<str>::from("");
let mut r_411: Arc<str> = Arc::<str>::from("");
let mut v_412: i64 = 0i64;
let mut v_413: Arc<str> = Arc::<str>::from("");
let mut v_414: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_415: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut t_416: Arc<str> = Arc::<str>::from("");
let mut t_417: Big = Big::default();
let mut t_418: Arc<str> = Arc::<str>::from("");
let mut t_419: Arc<str> = Arc::<str>::from("");
let mut t_420: Arc<str> = Arc::<str>::from("");
let mut t_421: Arc<str> = Arc::<str>::from("");
let mut v_422: Arc<str> = Arc::<str>::from("");
let mut r_423: Arc<str> = Arc::<str>::from("");
let mut t_424: Arc<str> = Arc::<str>::from("");
let mut t_425: Arc<str> = Arc::<str>::from("");
let mut t_426: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut t_427: u64 = 0u64;
let mut t_428: u64 = 0u64;
let mut t_430: Arc<str> = Arc::<str>::from("");
let mut t_431: Arc<str> = Arc::<str>::from("");
let mut t_432: Arc<str> = Arc::<str>::from("");
let mut t_433: Arc<str> = Arc::<str>::from("");
let mut t_434: Arc<str> = Arc::<str>::from("");
let mut v_435: Arc<str> = Arc::<str>::from("");
let mut t_436: Arc<str> = Arc::<str>::from("");
let mut v_437: Arc<str> = Arc::<str>::from("");
let mut t_438: u64 = 0u64;
let mut t_439: Big = Big::default();
let mut t_440: Arc<str> = Arc::<str>::from("");
let mut t_441: Arc<str> = Arc::<str>::from("");
let mut t_442: Arc<str> = Arc::<str>::from("");
let mut v_443: u64 = 0u64;
let mut v_444: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_445: u64 = 0u64;
let mut t_446: Big = Big::default();
let mut t_447: Arc<str> = Arc::<str>::from("");
let mut t_448: Arc<str> = Arc::<str>::from("");
let mut t_449: Arc<str> = Arc::<str>::from("");
let mut t_450: Arc<str> = Arc::<str>::from("");
let mut t_451: Arc<str> = Arc::<str>::from("");
let mut t_452: u64 = 0u64;
let mut t_453: Big = Big::default();
let mut t_454: Arc<str> = Arc::<str>::from("");
let mut t_455: Arc<str> = Arc::<str>::from("");
let mut t_456: Arc<str> = Arc::<str>::from("");
let mut t_457: Big = Big::default();
let mut t_458: Arc<str> = Arc::<str>::from("");
let mut t_459: Arc<str> = Arc::<str>::from("");
let mut t_460: Arc<str> = Arc::<str>::from("");
let mut t_461: Arc<str> = Arc::<str>::from("");
let mut t_462: u64 = 0u64;
let mut t_463: u64 = 0u64;
let mut t_465: Arc<str> = Arc::<str>::from("");
let mut r_466: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_4.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_4 = Arc::<str>::from("");
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_1 = __f0.clone();
t_2 = __nm_bofu(((v_1) as u128));
t_3 = __nm_bdec(t_2);
r_4 = __nm_cat(&*(Arc::<str>::from(" hop=")), &*(t_3));
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = a0.f_1.clone();
x_7 = k_strata_verification_lean_diff_Caller_tok_21d737e6(t_6);
t_8 = a0.f_2.clone();
t_9 = (((t_8) == (1u64)) as u8);
if (t_9) != 0 {
t_10 = a0.f_0.clone();
t_11 = __nm_bofu(((t_10) as u128));
t_12 = __nm_bdec(t_11);
t_13 = __nm_cat(&*(Arc::<str>::from("op ")), &*(t_12));
t_14 = __nm_cat(&*(t_13), &*(Arc::<str>::from(" ")));
t_15 = __nm_cat(&*(t_14), &*(x_7.clone()));
r_27 = __nm_cat(&*(t_15), &*(x_5));
} else {
t_16 = a0.f_0.clone();
t_17 = __nm_bofu(((t_16) as u128));
t_18 = __nm_bdec(t_17);
t_19 = __nm_cat(&*(Arc::<str>::from("op ")), &*(t_18));
t_20 = __nm_cat(&*(t_19), &*(Arc::<str>::from(" ")));
t_21 = __nm_cat(&*(t_20), &*(x_7.clone()));
t_22 = __nm_cat(&*(t_21), &*(x_5));
t_23 = __nm_cat(&*(t_22), &*(Arc::<str>::from(" type ")));
t_24 = a0.f_2.clone();
t_25 = __nm_bofu(((t_24) as u128));
t_26 = __nm_bdec(t_25);
r_27 = __nm_cat(&*(t_23), &*(t_26));
}
x_28 = r_27;
t_29 = a0.f_3.clone();
{ let __nm_s = t_29;
match &*__nm_s.v {
__nm_Tstrata_verification_lean_diff_OpKind::C0(__f0) => {
v_30 = __f0.clone();
t_31 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" create")));
t_32 = k_strata_verification_lean_diff_fields_tex_75065f6b(v_30);
r_466 = __nm_cat(&*(t_31), &*(t_32));
}
__nm_Tstrata_verification_lean_diff_OpKind::C1(__f0, __f1, __f2) => {
v_33 = __f0.clone();
v_34 = __f1.clone();
v_35 = __f2.clone();
t_36 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" update ")));
t_37 = __nm_bofu(((v_33) as u128));
t_38 = __nm_bdec(t_37);
t_39 = __nm_cat(&*(t_36), &*(t_38));
t_40 = k_strata_verification_lean_diff_expected_t_cd62cf55(v_34);
t_41 = __nm_cat(&*(t_39), &*(t_40));
t_42 = k_strata_verification_lean_diff_fields_tex_75065f6b(v_35);
r_466 = __nm_cat(&*(t_41), &*(t_42));
}
__nm_Tstrata_verification_lean_diff_OpKind::C2(__f0, __f1, __f2) => {
v_43 = __f0.clone();
v_44 = __f1.clone();
v_45 = __f2.clone();
t_46 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" patch ")));
t_47 = k_strata_verification_lean_diff_id_text_eb452c68(v_43);
t_48 = __nm_cat(&*(t_46), &*(t_47));
t_49 = k_strata_verification_lean_diff_expected_t_cd62cf55(v_44);
t_50 = __nm_cat(&*(t_48), &*(t_49));
t_51 = k_strata_verification_lean_diff_fields_tex_75065f6b(v_45);
r_466 = __nm_cat(&*(t_50), &*(t_51));
}
__nm_Tstrata_verification_lean_diff_OpKind::C3(__f0, __f1) => {
v_52 = __f0.clone();
v_53 = __f1.clone();
t_54 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" delete ")));
t_55 = k_strata_verification_lean_diff_id_text_eb452c68(v_52);
t_56 = __nm_cat(&*(t_54), &*(t_55));
t_57 = k_strata_verification_lean_diff_expected_t_cd62cf55(v_53);
r_466 = __nm_cat(&*(t_56), &*(t_57));
}
__nm_Tstrata_verification_lean_diff_OpKind::C4(__f0, __f1) => {
v_58 = __f0.clone();
v_59 = __f1.clone();
t_60 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" require ")));
t_61 = __nm_bofu(((v_58) as u128));
t_62 = __nm_bdec(t_61);
t_63 = __nm_cat(&*(t_60), &*(t_62));
t_64 = __nm_cat(&*(t_63), &*(Arc::<str>::from(" ")));
if (v_59) != 0 {
r_65 = Arc::<str>::from("strict");
} else {
r_65 = Arc::<str>::from("lax");
}
r_466 = __nm_cat(&*(t_64), &*(r_65));
}
__nm_Tstrata_verification_lean_diff_OpKind::C5(__f0, __f1) => {
v_66 = __f0.clone();
v_67 = __f1.clone();
t_68 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" unique ")));
t_69 = __nm_bofu(((v_66) as u128));
t_70 = __nm_bdec(t_69);
t_71 = __nm_cat(&*(t_68), &*(t_70));
t_72 = __nm_cat(&*(t_71), &*(Arc::<str>::from(" ")));
if (v_67) != 0 {
r_73 = Arc::<str>::from("strict");
} else {
r_73 = Arc::<str>::from("lax");
}
r_466 = __nm_cat(&*(t_72), &*(r_73));
}
__nm_Tstrata_verification_lean_diff_OpKind::C6(__f0) => {
v_74 = __f0.clone();
t_75 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" composite")));
t_76 = Arc::<str>::from("");
t_78 = 0u64;
t_79 = (v_74.len() as u64);
'l_L_80: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
if ((((t_78) >= (t_79)) as u8)) != 0 {
break 'l_L_80;
} else {
}
t_77 = v_74[__nm_ix(t_78)].clone();
t_81 = __nm_cat(&*(t_76), &*(Arc::<str>::from(" ")));
t_82 = __nm_bofu(((t_77) as u128));
t_83 = __nm_bdec(t_82);
t_76 = __nm_cat(&*(t_81), &*(t_83));
t_78 = (t_78).wrapping_add(1u64);
}
r_466 = __nm_cat(&*(t_75), &*(t_76));
}
__nm_Tstrata_verification_lean_diff_OpKind::C7(__f0, __f1) => {
v_84 = __f0.clone();
v_85 = __f1.clone();
t_86 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" create-tenant ")));
t_87 = __nm_bofu(((v_84) as u128));
t_88 = __nm_bdec(t_87);
t_89 = __nm_cat(&*(t_86), &*(t_88));
t_90 = __nm_cat(&*(t_89), &*(Arc::<str>::from(" ")));
r_466 = __nm_cat(&*(t_90), &*(v_85));
}
__nm_Tstrata_verification_lean_diff_OpKind::C8(__f0, __f1) => {
v_91 = __f0.clone();
v_92 = __f1.clone();
t_93 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" assign ")));
t_94 = __nm_bofu(((v_91) as u128));
t_95 = __nm_bdec(t_94);
t_96 = __nm_cat(&*(t_93), &*(t_95));
t_97 = __nm_cat(&*(t_96), &*(Arc::<str>::from(" ")));
t_98 = __nm_bofu(((v_92) as u128));
t_99 = __nm_bdec(t_98);
r_466 = __nm_cat(&*(t_97), &*(t_99));
}
__nm_Tstrata_verification_lean_diff_OpKind::C9(__f0, __f1) => {
v_100 = __f0.clone();
v_101 = __f1.clone();
t_102 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" revoke ")));
t_103 = __nm_bofu(((v_100) as u128));
t_104 = __nm_bdec(t_103);
t_105 = __nm_cat(&*(t_102), &*(t_104));
t_106 = __nm_cat(&*(t_105), &*(Arc::<str>::from(" ")));
t_107 = __nm_bofu(((v_101) as u128));
t_108 = __nm_bdec(t_107);
r_466 = __nm_cat(&*(t_106), &*(t_108));
}
__nm_Tstrata_verification_lean_diff_OpKind::C10(__f0, __f1) => {
v_109 = __f0.clone();
v_110 = __f1.clone();
t_111 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" team ")));
t_112 = __nm_bofu(((v_109) as u128));
t_113 = __nm_bdec(t_112);
t_114 = __nm_cat(&*(t_111), &*(t_113));
t_115 = __nm_cat(&*(t_114), &*(Arc::<str>::from(" ")));
r_466 = __nm_cat(&*(t_115), &*(v_110));
}
__nm_Tstrata_verification_lean_diff_OpKind::C11(__f0, __f1) => {
v_116 = __f0.clone();
v_117 = __f1.clone();
t_118 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" team-assign ")));
t_119 = __nm_bofu(((v_116) as u128));
t_120 = __nm_bdec(t_119);
t_121 = __nm_cat(&*(t_118), &*(t_120));
t_122 = __nm_cat(&*(t_121), &*(Arc::<str>::from(" ")));
t_123 = __nm_bofu(((v_117) as u128));
t_124 = __nm_bdec(t_123);
r_466 = __nm_cat(&*(t_122), &*(t_124));
}
__nm_Tstrata_verification_lean_diff_OpKind::C12(__f0, __f1) => {
v_125 = __f0.clone();
v_126 = __f1.clone();
t_127 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" team-revoke ")));
t_128 = __nm_bofu(((v_125) as u128));
t_129 = __nm_bdec(t_128);
t_130 = __nm_cat(&*(t_127), &*(t_129));
t_131 = __nm_cat(&*(t_130), &*(Arc::<str>::from(" ")));
t_132 = __nm_bofu(((v_126) as u128));
t_133 = __nm_bdec(t_132);
r_466 = __nm_cat(&*(t_131), &*(t_133));
}
__nm_Tstrata_verification_lean_diff_OpKind::C13(__f0, __f1) => {
v_134 = __f0.clone();
v_135 = __f1.clone();
t_136 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" team-add ")));
t_137 = __nm_bofu(((v_134) as u128));
t_138 = __nm_bdec(t_137);
t_139 = __nm_cat(&*(t_136), &*(t_138));
t_140 = __nm_cat(&*(t_139), &*(Arc::<str>::from(" ")));
t_141 = __nm_bofu(((v_135) as u128));
t_142 = __nm_bdec(t_141);
r_466 = __nm_cat(&*(t_140), &*(t_142));
}
__nm_Tstrata_verification_lean_diff_OpKind::C14(__f0, __f1) => {
v_143 = __f0.clone();
v_144 = __f1.clone();
t_145 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" team-remove ")));
t_146 = __nm_bofu(((v_143) as u128));
t_147 = __nm_bdec(t_146);
t_148 = __nm_cat(&*(t_145), &*(t_147));
t_149 = __nm_cat(&*(t_148), &*(Arc::<str>::from(" ")));
t_150 = __nm_bofu(((v_144) as u128));
t_151 = __nm_bdec(t_150);
r_466 = __nm_cat(&*(t_149), &*(t_151));
}
__nm_Tstrata_verification_lean_diff_OpKind::C15(__f0, __f1, __f2, __f3) => {
v_152 = __f0.clone();
v_153 = __f1.clone();
v_154 = __f2.clone();
v_155 = __f3.clone();
t_156 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" invite ")));
t_157 = __nm_bofu(((v_152) as u128));
t_158 = __nm_bdec(t_157);
t_159 = __nm_cat(&*(t_156), &*(t_158));
t_160 = __nm_cat(&*(t_159), &*(Arc::<str>::from(" ")));
t_161 = __nm_cat(&*(t_160), &*(v_153));
t_162 = __nm_cat(&*(t_161), &*(Arc::<str>::from(" ")));
t_163 = __nm_bofu((((v_154.len() as u64)) as u128));
t_164 = Big::S(0i64);
t_165 = __nm_beq(t_163, t_164);
if (t_165) != 0 {
r_182 = Arc::<str>::from("-");
} else {
t_166 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_167 = t_166;
t_169 = 0u64;
t_170 = (v_154.len() as u64);
'l_L_171: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
if ((((t_169) >= (t_170)) as u8)) != 0 {
break 'l_L_171;
} else {
}
t_168 = v_154[__nm_ix(t_169)].clone();
{ let __nm_s = t_167;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_172 = __nm_bofu(((t_168) as u128));
t_173 = __nm_bdec(t_172);
r_179 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_173)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_174 = __f0.clone();
t_175 = __nm_cat(&*(v_174), &*(Arc::<str>::from(",")));
t_176 = __nm_bofu(((t_168) as u128));
t_177 = __nm_bdec(t_176);
t_178 = __nm_cat(&*(t_175), &*(t_177));
r_179 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_178)) };
}
_ => {
__nm_trap();
}
}
}
t_167 = r_179;
t_169 = (t_169).wrapping_add(1u64);
}
{ let __nm_s = t_167;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_181 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_180 = __f0.clone();
r_181 = v_180;
}
_ => {
__nm_trap();
}
}
}
r_182 = r_181;
}
t_183 = __nm_cat(&*(t_162), &*(r_182));
t_184 = __nm_cat(&*(t_183), &*(Arc::<str>::from(" @")));
t_185 = __nm_bofu(((v_155) as u128));
t_186 = __nm_bdec(t_185);
r_466 = __nm_cat(&*(t_184), &*(t_186));
}
__nm_Tstrata_verification_lean_diff_OpKind::C16(__f0) => {
v_187 = __f0.clone();
t_188 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" invite-revoke ")));
t_189 = __nm_bofu(((v_187) as u128));
t_190 = __nm_bdec(t_189);
r_466 = __nm_cat(&*(t_188), &*(t_190));
}
__nm_Tstrata_verification_lean_diff_OpKind::C17(__f0, __f1, __f2) => {
v_191 = __f0.clone();
v_192 = __f1.clone();
v_193 = __f2.clone();
t_194 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" redeem ")));
t_195 = __nm_bofu(((v_191) as u128));
t_196 = __nm_bdec(t_195);
t_197 = __nm_cat(&*(t_194), &*(t_196));
t_198 = __nm_cat(&*(t_197), &*(Arc::<str>::from(" @")));
t_199 = __nm_bofu(((v_192) as u128));
t_200 = __nm_bdec(t_199);
t_201 = __nm_cat(&*(t_198), &*(t_200));
{ let __nm_s = v_193;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_203 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_202 = __f0.clone();
r_203 = __nm_cat(&*(Arc::<str>::from(" verified=")), &*(v_202));
}
_ => {
__nm_trap();
}
}
}
r_466 = __nm_cat(&*(t_201), &*(r_203));
}
__nm_Tstrata_verification_lean_diff_OpKind::C18(__f0, __f1, __f2) => {
v_204 = __f0.clone();
v_205 = __f1.clone();
v_206 = __f2.clone();
t_207 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" schema")));
t_208 = k_strata_verification_lean_diff_expected_t_cd62cf55(v_204);
t_209 = __nm_cat(&*(t_207), &*(t_208));
t_210 = __nm_cat(&*(t_209), &*(Arc::<str>::from(" ")));
if (v_205) != 0 {
r_211 = Arc::<str>::from("strict");
} else {
r_211 = Arc::<str>::from("lax");
}
t_212 = __nm_cat(&*(t_210), &*(r_211));
t_213 = __nm_bofu((((v_206.len() as u64)) as u128));
t_214 = Big::S(0i64);
t_215 = __nm_beq(t_213, t_214);
if (t_215) != 0 {
r_228 = Arc::<str>::from("");
} else {
t_216 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_217 = t_216;
t_219 = 0u64;
t_220 = (v_206.len() as u64);
'l_L_221: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
if ((((t_219) >= (t_220)) as u8)) != 0 {
break 'l_L_221;
} else {
}
t_218 = v_206[__nm_ix(t_219)].clone();
{ let __nm_s = t_217;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_225 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_218)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_222 = __f0.clone();
t_223 = __nm_cat(&*(v_222), &*(Arc::<str>::from(" ; ")));
t_224 = __nm_cat(&*(t_223), &*(t_218));
r_225 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_224)) };
}
_ => {
__nm_trap();
}
}
}
t_217 = r_225;
t_219 = (t_219).wrapping_add(1u64);
}
{ let __nm_s = t_217;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_227 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_226 = __f0.clone();
r_227 = v_226;
}
_ => {
__nm_trap();
}
}
}
r_228 = __nm_cat(&*(Arc::<str>::from(" ")), &*(r_227));
}
r_466 = __nm_cat(&*(t_212), &*(r_228));
}
__nm_Tstrata_verification_lean_diff_OpKind::C19(__f0) => {
v_229 = __f0.clone();
t_230 = a0.f_0.clone();
t_231 = __nm_bofu(((t_230) as u128));
t_232 = __nm_bdec(t_231);
t_233 = __nm_cat(&*(Arc::<str>::from("read ")), &*(t_232));
t_234 = __nm_cat(&*(t_233), &*(Arc::<str>::from(" ")));
t_235 = __nm_cat(&*(t_234), &*(x_7));
t_236 = __nm_cat(&*(t_235), &*(Arc::<str>::from(" records ")));
t_237 = a0.f_2.clone();
t_238 = __nm_bofu(((t_237) as u128));
t_239 = __nm_bdec(t_238);
t_240 = __nm_cat(&*(t_236), &*(t_239));
t_241 = Arc::<str>::from("");
t_243 = 0u64;
t_244 = (v_229.len() as u64);
'l_L_245: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
if ((((t_243) >= (t_244)) as u8)) != 0 {
break 'l_L_245;
} else {
}
t_242 = v_229[__nm_ix(t_243)].clone();
t_246 = __nm_cat(&*(t_241), &*(Arc::<str>::from(" ")));
t_241 = __nm_cat(&*(t_246), &*(t_242));
t_243 = (t_243).wrapping_add(1u64);
}
r_466 = __nm_cat(&*(t_240), &*(t_241));
}
__nm_Tstrata_verification_lean_diff_OpKind::C20(__f0, __f1) => {
v_247 = __f0.clone();
v_248 = __f1.clone();
t_249 = a0.f_0.clone();
t_250 = __nm_bofu(((t_249) as u128));
t_251 = __nm_bdec(t_250);
t_252 = __nm_cat(&*(Arc::<str>::from("read ")), &*(t_251));
t_253 = __nm_cat(&*(t_252), &*(Arc::<str>::from(" ")));
t_254 = __nm_cat(&*(t_253), &*(x_7));
t_255 = __nm_cat(&*(t_254), &*(Arc::<str>::from(" query ")));
t_256 = __nm_cat(&*(t_255), &*(v_247));
t_257 = Arc::<str>::from("");
t_259 = 0u64;
t_260 = (v_248.len() as u64);
'l_L_261: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
if ((((t_259) >= (t_260)) as u8)) != 0 {
break 'l_L_261;
} else {
}
t_258 = v_248[__nm_ix(t_259)].clone();
t_262 = __nm_cat(&*(t_257), &*(Arc::<str>::from(" ")));
t_257 = __nm_cat(&*(t_262), &*(t_258));
t_259 = (t_259).wrapping_add(1u64);
}
r_466 = __nm_cat(&*(t_256), &*(t_257));
}
__nm_Tstrata_verification_lean_diff_OpKind::C21(__f0, __f1, __f2) => {
v_263 = __f0.clone();
v_264 = __f1.clone();
v_265 = __f2.clone();
t_266 = a0.f_0.clone();
t_267 = __nm_bofu(((t_266) as u128));
t_268 = __nm_bdec(t_267);
t_269 = __nm_cat(&*(Arc::<str>::from("read ")), &*(t_268));
t_270 = __nm_cat(&*(t_269), &*(Arc::<str>::from(" ")));
t_271 = __nm_cat(&*(t_270), &*(x_7));
t_272 = __nm_cat(&*(t_271), &*(Arc::<str>::from(" search ")));
t_273 = __nm_cat(&*(t_272), &*(v_263));
t_274 = Arc::<str>::from("");
t_276 = 0u64;
t_277 = (v_264.len() as u64);
'l_L_278: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
if ((((t_276) >= (t_277)) as u8)) != 0 {
break 'l_L_278;
} else {
}
t_275 = v_264[__nm_ix(t_276)].clone();
t_279 = __nm_cat(&*(t_274), &*(Arc::<str>::from(" ")));
t_274 = __nm_cat(&*(t_279), &*(t_275));
t_276 = (t_276).wrapping_add(1u64);
}
t_280 = __nm_cat(&*(t_273), &*(t_274));
t_281 = Arc::<str>::from("");
t_283 = 0u64;
t_284 = (v_265.len() as u64);
'l_L_285: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
if ((((t_283) >= (t_284)) as u8)) != 0 {
break 'l_L_285;
} else {
}
t_282 = v_265[__nm_ix(t_283)].clone();
t_286 = __nm_cat(&*(t_281), &*(Arc::<str>::from(" ")));
t_281 = __nm_cat(&*(t_286), &*(t_282));
t_283 = (t_283).wrapping_add(1u64);
}
r_466 = __nm_cat(&*(t_280), &*(t_281));
}
__nm_Tstrata_verification_lean_diff_OpKind::C22(__f0, __f1, __f2) => {
v_287 = __f0.clone();
v_288 = __f1.clone();
v_289 = __f2.clone();
t_290 = a0.f_0.clone();
t_291 = __nm_bofu(((t_290) as u128));
t_292 = __nm_bdec(t_291);
t_293 = __nm_cat(&*(Arc::<str>::from("read ")), &*(t_292));
t_294 = __nm_cat(&*(t_293), &*(Arc::<str>::from(" ")));
t_295 = __nm_cat(&*(t_294), &*(x_7));
t_296 = __nm_cat(&*(t_295), &*(Arc::<str>::from(" aggregate ")));
t_297 = __nm_cat(&*(t_296), &*(v_287));
t_298 = __nm_cat(&*(t_297), &*(Arc::<str>::from(" ")));
t_299 = __nm_cat(&*(t_298), &*(v_288));
t_300 = Arc::<str>::from("");
t_302 = 0u64;
t_303 = (v_289.len() as u64);
'l_L_304: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
if ((((t_302) >= (t_303)) as u8)) != 0 {
break 'l_L_304;
} else {
}
t_301 = v_289[__nm_ix(t_302)].clone();
t_305 = __nm_cat(&*(t_300), &*(Arc::<str>::from(" ")));
t_300 = __nm_cat(&*(t_305), &*(t_301));
t_302 = (t_302).wrapping_add(1u64);
}
r_466 = __nm_cat(&*(t_299), &*(t_300));
}
__nm_Tstrata_verification_lean_diff_OpKind::C23(__f0, __f1, __f2, __f3, __f4) => {
v_306 = __f0.clone();
v_307 = __f1.clone();
v_308 = __f2.clone();
v_309 = __f3.clone();
v_310 = __f4.clone();
t_311 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" setting ")));
t_312 = __nm_cat(&*(t_311), &*(v_306));
t_313 = __nm_cat(&*(t_312), &*(Arc::<str>::from(" ")));
t_314 = __nm_cat(&*(t_313), &*(v_307));
{ let __nm_s = v_308;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_318 = Arc::<str>::from("");
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_315 = __f0.clone();
t_316 = __nm_bofu(((v_315) as u128));
t_317 = __nm_bdec(t_316);
r_318 = __nm_cat(&*(Arc::<str>::from(" team=")), &*(t_317));
}
_ => {
__nm_trap();
}
}
}
t_319 = __nm_cat(&*(t_314), &*(r_318));
t_320 = (((v_309) == (0u64)) as u8);
if (t_320) != 0 {
r_323 = Arc::<str>::from("");
} else {
t_321 = __nm_bofu(((v_309) as u128));
t_322 = __nm_bdec(t_321);
r_323 = __nm_cat(&*(Arc::<str>::from(" v=")), &*(t_322));
}
t_324 = __nm_cat(&*(t_319), &*(r_323));
{ let __nm_s = v_310;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_326 = Arc::<str>::from(" remove");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_325 = __f0.clone();
r_326 = __nm_cat(&*(Arc::<str>::from(" ")), &*(v_325));
}
_ => {
__nm_trap();
}
}
}
r_466 = __nm_cat(&*(t_324), &*(r_326));
}
__nm_Tstrata_verification_lean_diff_OpKind::C24(__f0) => {
v_327 = __f0.clone();
t_328 = a0.f_0.clone();
t_329 = __nm_bofu(((t_328) as u128));
t_330 = __nm_bdec(t_329);
t_331 = __nm_cat(&*(Arc::<str>::from("read ")), &*(t_330));
t_332 = __nm_cat(&*(t_331), &*(Arc::<str>::from(" ")));
t_333 = __nm_cat(&*(t_332), &*(x_7));
t_334 = __nm_cat(&*(t_333), &*(Arc::<str>::from(" setting ")));
r_466 = __nm_cat(&*(t_334), &*(v_327));
}
__nm_Tstrata_verification_lean_diff_OpKind::C25(__f0, __f1) => {
v_335 = __f0.clone();
v_336 = __f1.clone();
t_337 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" ledger post @")));
t_338 = __nm_bofs(((v_335) as i128));
t_339 = __nm_bdec(t_338);
t_340 = __nm_cat(&*(t_337), &*(t_339));
t_341 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_342 = t_341;
t_344 = 0u64;
t_345 = (v_336.len() as u64);
'l_L_346: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
if ((((t_344) >= (t_345)) as u8)) != 0 {
break 'l_L_346;
} else {
}
t_343 = v_336[__nm_ix(t_344)].clone();
{ let __nm_s = t_342;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_347 = __nm_cat(&*(Arc::<str>::from(" ")), &*(t_343));
r_352 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_347)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_348 = __f0.clone();
t_349 = __nm_cat(&*(v_348), &*(Arc::<str>::from(" ;")));
t_350 = __nm_cat(&*(Arc::<str>::from(" ")), &*(t_343));
t_351 = __nm_cat(&*(t_349), &*(t_350));
r_352 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_351)) };
}
_ => {
__nm_trap();
}
}
}
t_342 = r_352;
t_344 = (t_344).wrapping_add(1u64);
}
{ let __nm_s = t_342;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_354 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_353 = __f0.clone();
r_354 = v_353;
}
_ => {
__nm_trap();
}
}
}
r_466 = __nm_cat(&*(t_340), &*(r_354));
}
__nm_Tstrata_verification_lean_diff_OpKind::C26(__f0, __f1, __f2) => {
v_355 = __f0.clone();
v_356 = __f1.clone();
v_357 = __f2.clone();
t_358 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" ledger expire @")));
t_359 = __nm_bofs(((v_355) as i128));
t_360 = __nm_bdec(t_359);
t_361 = __nm_cat(&*(t_358), &*(t_360));
t_362 = __nm_cat(&*(t_361), &*(Arc::<str>::from(" ")));
t_363 = __nm_bofu(((v_356) as u128));
t_364 = __nm_bdec(t_363);
t_365 = __nm_cat(&*(t_362), &*(t_364));
t_366 = __nm_cat(&*(t_365), &*(Arc::<str>::from(" ")));
t_367 = __nm_bofs(((v_357) as i128));
t_368 = __nm_bdec(t_367);
r_466 = __nm_cat(&*(t_366), &*(t_368));
}
__nm_Tstrata_verification_lean_diff_OpKind::C27(__f0, __f1, __f2) => {
v_369 = __f0.clone();
v_370 = __f1.clone();
v_371 = __f2.clone();
t_372 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" ledger tx @")));
t_373 = __nm_bofs(((v_369) as i128));
t_374 = __nm_bdec(t_373);
t_375 = __nm_cat(&*(t_372), &*(t_374));
t_376 = __nm_cat(&*(t_375), &*(Arc::<str>::from(" ")));
t_377 = __nm_cat(&*(t_376), &*(v_370));
t_378 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_379 = t_378;
t_381 = 0u64;
t_382 = (v_371.len() as u64);
'l_L_383: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
if ((((t_381) >= (t_382)) as u8)) != 0 {
break 'l_L_383;
} else {
}
t_380 = v_371[__nm_ix(t_381)].clone();
{ let __nm_s = t_379;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_384 = __nm_cat(&*(Arc::<str>::from(" ")), &*(t_380));
r_389 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_384)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_385 = __f0.clone();
t_386 = __nm_cat(&*(v_385), &*(Arc::<str>::from(" ;")));
t_387 = __nm_cat(&*(Arc::<str>::from(" ")), &*(t_380));
t_388 = __nm_cat(&*(t_386), &*(t_387));
r_389 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_388)) };
}
_ => {
__nm_trap();
}
}
}
t_379 = r_389;
t_381 = (t_381).wrapping_add(1u64);
}
{ let __nm_s = t_379;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_391 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_390 = __f0.clone();
r_391 = v_390;
}
_ => {
__nm_trap();
}
}
}
r_466 = __nm_cat(&*(t_377), &*(r_391));
}
__nm_Tstrata_verification_lean_diff_OpKind::C28(__f0, __f1, __f2, __f3) => {
v_392 = __f0.clone();
v_393 = __f1.clone();
v_394 = __f2.clone();
v_395 = __f3.clone();
t_396 = a0.f_0.clone();
t_397 = __nm_bofu(((t_396) as u128));
t_398 = __nm_bdec(t_397);
t_399 = __nm_cat(&*(Arc::<str>::from("read ")), &*(t_398));
t_400 = __nm_cat(&*(t_399), &*(Arc::<str>::from(" ")));
t_401 = __nm_cat(&*(t_400), &*(x_7));
t_402 = __nm_cat(&*(t_401), &*(Arc::<str>::from(" ledger ")));
t_403 = __nm_bofu(((v_392) as u128));
t_404 = __nm_bdec(t_403);
t_405 = __nm_cat(&*(t_402), &*(t_404));
t_406 = __nm_cat(&*(t_405), &*(Arc::<str>::from(" ")));
t_407 = __nm_cat(&*(t_406), &*(v_393));
t_408 = __nm_seq(&*(v_394.clone()), &*(Arc::<str>::from("")));
if (t_408) != 0 {
r_409 = Arc::<str>::from("");
} else {
r_409 = __nm_cat(&*(Arc::<str>::from(" scope=")), &*(v_394));
}
t_410 = __nm_cat(&*(t_407), &*(r_409));
if (v_395) != 0 {
r_411 = Arc::<str>::from(" own");
} else {
r_411 = Arc::<str>::from("");
}
r_466 = __nm_cat(&*(t_410), &*(r_411));
}
__nm_Tstrata_verification_lean_diff_OpKind::C29(__f0, __f1, __f2, __f3) => {
v_412 = __f0.clone();
v_413 = __f1.clone();
v_414 = __f2.clone();
v_415 = __f3.clone();
t_416 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" invoke @")));
t_417 = __nm_bofs(((v_412) as i128));
t_418 = __nm_bdec(t_417);
t_419 = __nm_cat(&*(t_416), &*(t_418));
t_420 = __nm_cat(&*(t_419), &*(Arc::<str>::from(" ")));
t_421 = __nm_cat(&*(t_420), &*(v_413));
{ let __nm_s = v_414;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_423 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_422 = __f0.clone();
r_423 = __nm_cat(&*(Arc::<str>::from(" key=")), &*(v_422));
}
_ => {
__nm_trap();
}
}
}
t_424 = __nm_cat(&*(t_421), &*(r_423));
t_425 = Arc::<str>::from("");
t_427 = 0u64;
t_428 = (v_415.len() as u64);
'l_L_429: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
if ((((t_427) >= (t_428)) as u8)) != 0 {
break 'l_L_429;
} else {
}
t_426 = v_415[__nm_ix(t_427)].clone();
t_430 = __nm_cat(&*(t_425), &*(Arc::<str>::from(" ")));
t_431 = t_426.f_0.clone();
t_432 = __nm_cat(&*(t_430), &*(t_431));
t_433 = __nm_cat(&*(t_432), &*(Arc::<str>::from("=")));
t_434 = t_426.f_1.clone();
t_425 = __nm_cat(&*(t_433), &*(t_434));
t_427 = (t_427).wrapping_add(1u64);
}
r_466 = __nm_cat(&*(t_424), &*(t_425));
}
__nm_Tstrata_verification_lean_diff_OpKind::C30(__f0) => {
v_435 = __f0.clone();
t_436 = __nm_cat(&*(x_28), &*(Arc::<str>::from(" segment ")));
r_466 = __nm_cat(&*(t_436), &*(v_435));
}
__nm_Tstrata_verification_lean_diff_OpKind::C31(__f0) => {
v_437 = __f0.clone();
t_438 = a0.f_0.clone();
t_439 = __nm_bofu(((t_438) as u128));
t_440 = __nm_bdec(t_439);
t_441 = __nm_cat(&*(Arc::<str>::from("plan ")), &*(t_440));
t_442 = __nm_cat(&*(t_441), &*(Arc::<str>::from(" ")));
r_466 = __nm_cat(&*(t_442), &*(v_437));
}
__nm_Tstrata_verification_lean_diff_OpKind::C32(__f0, __f1) => {
v_443 = __f0.clone();
v_444 = __f1.clone();
t_445 = a0.f_0.clone();
t_446 = __nm_bofu(((t_445) as u128));
t_447 = __nm_bdec(t_446);
t_448 = __nm_cat(&*(Arc::<str>::from("fill ")), &*(t_447));
t_449 = __nm_cat(&*(t_448), &*(Arc::<str>::from(" ")));
t_450 = __nm_cat(&*(t_449), &*(x_7));
t_451 = __nm_cat(&*(t_450), &*(Arc::<str>::from(" type ")));
t_452 = a0.f_2.clone();
t_453 = __nm_bofu(((t_452) as u128));
t_454 = __nm_bdec(t_453);
t_455 = __nm_cat(&*(t_451), &*(t_454));
t_456 = __nm_cat(&*(t_455), &*(Arc::<str>::from(" ")));
t_457 = __nm_bofu(((v_443) as u128));
t_458 = __nm_bdec(t_457);
t_459 = __nm_cat(&*(t_456), &*(t_458));
t_460 = Arc::<str>::from("");
t_462 = 0u64;
t_463 = (v_444.len() as u64);
'l_L_464: loop {
__nm_tick("strata.verification.lean_diff.Op.render");
if ((((t_462) >= (t_463)) as u8)) != 0 {
break 'l_L_464;
} else {
}
t_461 = v_444[__nm_ix(t_462)].clone();
t_465 = __nm_cat(&*(t_460), &*(Arc::<str>::from(" ")));
t_460 = __nm_cat(&*(t_465), &*(t_461));
t_462 = (t_462).wrapping_add(1u64);
}
r_466 = __nm_cat(&*(t_459), &*(t_460));
}
_ => {
__nm_trap();
}
}
}
return r_466;
}

pub fn k_strata_verification_lean_diff_PAIR_QUERI_5b8554fc(mut a0: u8) -> Arc<Vec<Arc<str>>> {
let mut t_0: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<str>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::<str>::from("q_pair"); __nm_push("strata.verification.lean_diff.PAIR_QUERIES", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::<str>::from("q_in_pair"); __nm_push("strata.verification.lean_diff.PAIR_QUERIES", &mut __t, __v); __t };
return { let mut __t = t_2; let __v = Arc::<str>::from("q_in_pair_desc"); __nm_push("strata.verification.lean_diff.PAIR_QUERIES", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_diff_REQUIRED_P_ad52ece5(mut a0: u8) -> Arc<Vec<Arc<str>>> {
let mut t_0: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_10: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_11: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_13: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_17: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_18: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_19: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_20: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_21: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_22: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_23: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_24: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_25: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_26: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_27: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_28: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_29: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_30: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_31: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_32: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_33: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_34: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_35: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_36: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_37: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_38: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_39: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_40: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_41: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_42: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_43: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_44: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_45: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_46: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_47: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_48: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_49: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_50: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_51: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_52: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_53: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_54: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_55: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_56: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_57: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_58: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_59: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_60: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_61: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_62: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_63: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_64: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_65: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_66: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_67: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_68: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_69: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_70: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_71: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_72: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_73: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_74: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_75: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_76: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_77: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_78: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_79: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_80: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_81: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_82: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_83: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_84: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_85: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_86: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_87: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_88: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_89: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<str>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::<str>::from("create ok"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::<str>::from("update ok"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = Arc::<str>::from("delete ok"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_4 = { let mut __t = t_3; let __v = Arc::<str>::from("require-strict ok"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_5 = { let mut __t = t_4; let __v = Arc::<str>::from("require-lax ok"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_6 = { let mut __t = t_5; let __v = Arc::<str>::from("create err invalid"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_7 = { let mut __t = t_6; let __v = Arc::<str>::from("update err invalid"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_8 = { let mut __t = t_7; let __v = Arc::<str>::from("create err dangling_reference"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_9 = { let mut __t = t_8; let __v = Arc::<str>::from("update err dangling_reference"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_10 = { let mut __t = t_9; let __v = Arc::<str>::from("patch ok"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_11 = { let mut __t = t_10; let __v = Arc::<str>::from("patch err invalid"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_12 = { let mut __t = t_11; let __v = Arc::<str>::from("patch err dangling_reference"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_13 = { let mut __t = t_12; let __v = Arc::<str>::from("patch err not_found"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_14 = { let mut __t = t_13; let __v = Arc::<str>::from("patch err version_conflict"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_15 = { let mut __t = t_14; let __v = Arc::<str>::from("update err version_conflict"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_16 = { let mut __t = t_15; let __v = Arc::<str>::from("delete err version_conflict"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_17 = { let mut __t = t_16; let __v = Arc::<str>::from("create err limit_exceeded"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_18 = { let mut __t = t_17; let __v = Arc::<str>::from("update err limit_exceeded"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_19 = { let mut __t = t_18; let __v = Arc::<str>::from("patch err limit_exceeded"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_20 = { let mut __t = t_19; let __v = Arc::<str>::from("delete err still_referenced"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_21 = { let mut __t = t_20; let __v = Arc::<str>::from("delete err not_found"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_22 = { let mut __t = t_21; let __v = Arc::<str>::from("update err not_found"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_23 = { let mut __t = t_22; let __v = Arc::<str>::from("require-strict err migration_rejected"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_24 = { let mut __t = t_23; let __v = Arc::<str>::from("require-strict err unauthorized"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_25 = { let mut __t = t_24; let __v = Arc::<str>::from("schema ok"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_26 = { let mut __t = t_25; let __v = Arc::<str>::from("schema err unauthorized"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_27 = { let mut __t = t_26; let __v = Arc::<str>::from("schema err schema_conflict"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_28 = { let mut __t = t_27; let __v = Arc::<str>::from("schema err invalid_intent"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_29 = { let mut __t = t_28; let __v = Arc::<str>::from("schema err limit_exceeded"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_30 = { let mut __t = t_29; let __v = Arc::<str>::from("schema err invalid_schema"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_31 = { let mut __t = t_30; let __v = Arc::<str>::from("schema err migration_rejected"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_32 = { let mut __t = t_31; let __v = Arc::<str>::from("schema err no_tenant"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_33 = { let mut __t = t_32; let __v = Arc::<str>::from("delete err unauthorized"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_34 = { let mut __t = t_33; let __v = Arc::<str>::from("create-tenant ok"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_35 = { let mut __t = t_34; let __v = Arc::<str>::from("create-tenant err unauthorized"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_36 = { let mut __t = t_35; let __v = Arc::<str>::from("create-tenant err invalid_intent"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_37 = { let mut __t = t_36; let __v = Arc::<str>::from("create-tenant err tenant_exists"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_38 = { let mut __t = t_37; let __v = Arc::<str>::from("assign ok"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_39 = { let mut __t = t_38; let __v = Arc::<str>::from("assign err unauthorized"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_40 = { let mut __t = t_39; let __v = Arc::<str>::from("assign err unknown_role"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_41 = { let mut __t = t_40; let __v = Arc::<str>::from("assign err invalid_intent"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_42 = { let mut __t = t_41; let __v = Arc::<str>::from("revoke ok"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_43 = { let mut __t = t_42; let __v = Arc::<str>::from("revoke err unauthorized"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_44 = { let mut __t = t_43; let __v = Arc::<str>::from("revoke err last_owner"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_45 = { let mut __t = t_44; let __v = Arc::<str>::from("team ok"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_46 = { let mut __t = t_45; let __v = Arc::<str>::from("team err invalid_intent"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_47 = { let mut __t = t_46; let __v = Arc::<str>::from("team-assign ok"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_48 = { let mut __t = t_47; let __v = Arc::<str>::from("team-assign err invalid_intent"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_49 = { let mut __t = t_48; let __v = Arc::<str>::from("team-assign err unknown_role"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_50 = { let mut __t = t_49; let __v = Arc::<str>::from("team-revoke ok"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_51 = { let mut __t = t_50; let __v = Arc::<str>::from("team-add ok"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_52 = { let mut __t = t_51; let __v = Arc::<str>::from("team-add err invalid_intent"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_53 = { let mut __t = t_52; let __v = Arc::<str>::from("team-remove ok"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_54 = { let mut __t = t_53; let __v = Arc::<str>::from("invite ok"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_55 = { let mut __t = t_54; let __v = Arc::<str>::from("invite err unauthorized"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_56 = { let mut __t = t_55; let __v = Arc::<str>::from("invite err invalid_intent"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_57 = { let mut __t = t_56; let __v = Arc::<str>::from("invite err unknown_role"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_58 = { let mut __t = t_57; let __v = Arc::<str>::from("invite-revoke ok"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_59 = { let mut __t = t_58; let __v = Arc::<str>::from("invite-revoke err invalid_intent"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_60 = { let mut __t = t_59; let __v = Arc::<str>::from("redeem ok"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_61 = { let mut __t = t_60; let __v = Arc::<str>::from("redeem err unauthorized"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_62 = { let mut __t = t_61; let __v = Arc::<str>::from("redeem err invalid_intent"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_63 = { let mut __t = t_62; let __v = Arc::<str>::from("read-records ok"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_64 = { let mut __t = t_63; let __v = Arc::<str>::from("read-records ok rows>0"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_65 = { let mut __t = t_64; let __v = Arc::<str>::from("read-records ok rows=0"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_66 = { let mut __t = t_65; let __v = Arc::<str>::from("read-records err limit_exceeded"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_67 = { let mut __t = t_66; let __v = Arc::<str>::from("read-records err unknown_object"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_68 = { let mut __t = t_67; let __v = Arc::<str>::from("read-query ok"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_69 = { let mut __t = t_68; let __v = Arc::<str>::from("read-query ok rows>0"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_70 = { let mut __t = t_69; let __v = Arc::<str>::from("read-query ok rows=0"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_71 = { let mut __t = t_70; let __v = Arc::<str>::from("read-query ok next"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_72 = { let mut __t = t_71; let __v = Arc::<str>::from("read-query ok cursor"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_73 = { let mut __t = t_72; let __v = Arc::<str>::from("read-query err unknown_query"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_74 = { let mut __t = t_73; let __v = Arc::<str>::from("read-query err invalid_intent"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_75 = { let mut __t = t_74; let __v = Arc::<str>::from("read-query err limit_exceeded"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_76 = { let mut __t = t_75; let __v = Arc::<str>::from("setting ok"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_77 = { let mut __t = t_76; let __v = Arc::<str>::from("setting-remove ok"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_78 = { let mut __t = t_77; let __v = Arc::<str>::from("setting err unauthorized"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_79 = { let mut __t = t_78; let __v = Arc::<str>::from("setting err invalid_intent"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_80 = { let mut __t = t_79; let __v = Arc::<str>::from("setting err unknown_object"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_81 = { let mut __t = t_80; let __v = Arc::<str>::from("setting err invalid"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_82 = { let mut __t = t_81; let __v = Arc::<str>::from("setting err limit_exceeded"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_83 = { let mut __t = t_82; let __v = Arc::<str>::from("setting err version_conflict"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_84 = { let mut __t = t_83; let __v = Arc::<str>::from("setting-remove err invalid_intent"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_85 = { let mut __t = t_84; let __v = Arc::<str>::from("read-setting err unknown_object"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_86 = { let mut __t = t_85; let __v = Arc::<str>::from("read-setting err no_tenant"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_87 = { let mut __t = t_86; let __v = Arc::<str>::from("read-setting ok source person"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_88 = { let mut __t = t_87; let __v = Arc::<str>::from("read-setting ok source team"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
t_89 = { let mut __t = t_88; let __v = Arc::<str>::from("read-setting ok source tenant"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
return { let mut __t = t_89; let __v = Arc::<str>::from("read-setting ok source default"); __nm_push("strata.verification.lean_diff.REQUIRED_PER_INTENT", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_diff_SEGMENT_KI_a3f7483c(mut a0: u8) -> Arc<Vec<Arc<str>>> {
let mut t_0: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_10: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_11: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_13: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<str>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::<str>::from("segment-define ok"); __nm_push("strata.verification.lean_diff.SEGMENT_KINDS", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::<str>::from("segment-define err unauthorized"); __nm_push("strata.verification.lean_diff.SEGMENT_KINDS", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = Arc::<str>::from("segment-define err invalid_intent"); __nm_push("strata.verification.lean_diff.SEGMENT_KINDS", &mut __t, __v); __t };
t_4 = { let mut __t = t_3; let __v = Arc::<str>::from("segment-define err limit_exceeded"); __nm_push("strata.verification.lean_diff.SEGMENT_KINDS", &mut __t, __v); __t };
t_5 = { let mut __t = t_4; let __v = Arc::<str>::from("segment-remove ok"); __nm_push("strata.verification.lean_diff.SEGMENT_KINDS", &mut __t, __v); __t };
t_6 = { let mut __t = t_5; let __v = Arc::<str>::from("segment-remove err unauthorized"); __nm_push("strata.verification.lean_diff.SEGMENT_KINDS", &mut __t, __v); __t };
t_7 = { let mut __t = t_6; let __v = Arc::<str>::from("segment-remove err not_found"); __nm_push("strata.verification.lean_diff.SEGMENT_KINDS", &mut __t, __v); __t };
t_8 = { let mut __t = t_7; let __v = Arc::<str>::from("segment-rebuild ok"); __nm_push("strata.verification.lean_diff.SEGMENT_KINDS", &mut __t, __v); __t };
t_9 = { let mut __t = t_8; let __v = Arc::<str>::from("segment-event entered change"); __nm_push("strata.verification.lean_diff.SEGMENT_KINDS", &mut __t, __v); __t };
t_10 = { let mut __t = t_9; let __v = Arc::<str>::from("segment-event exited change"); __nm_push("strata.verification.lean_diff.SEGMENT_KINDS", &mut __t, __v); __t };
t_11 = { let mut __t = t_10; let __v = Arc::<str>::from("segment-event entered predicate-change"); __nm_push("strata.verification.lean_diff.SEGMENT_KINDS", &mut __t, __v); __t };
t_12 = { let mut __t = t_11; let __v = Arc::<str>::from("segment-event exited predicate-change"); __nm_push("strata.verification.lean_diff.SEGMENT_KINDS", &mut __t, __v); __t };
t_13 = { let mut __t = t_12; let __v = Arc::<str>::from("segment-event entered member-change"); __nm_push("strata.verification.lean_diff.SEGMENT_KINDS", &mut __t, __v); __t };
t_14 = { let mut __t = t_13; let __v = Arc::<str>::from("segment-event exited member-change"); __nm_push("strata.verification.lean_diff.SEGMENT_KINDS", &mut __t, __v); __t };
t_15 = { let mut __t = t_14; let __v = Arc::<str>::from("segment start-automation"); __nm_push("strata.verification.lean_diff.SEGMENT_KINDS", &mut __t, __v); __t };
return { let mut __t = t_15; let __v = Arc::<str>::from("segment decline-automation hop-limit"); __nm_push("strata.verification.lean_diff.SEGMENT_KINDS", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_diff_TRIGGER_KI_cd04ca38(mut a0: u8) -> Arc<Vec<Arc<str>>> {
let mut t_0: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<str>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::<str>::from("start-automation run-key"); __nm_push("strata.verification.lean_diff.TRIGGER_KINDS", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::<str>::from("start-automation no-run-key"); __nm_push("strata.verification.lean_diff.TRIGGER_KINDS", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = Arc::<str>::from("decline-automation hop-limit"); __nm_push("strata.verification.lean_diff.TRIGGER_KINDS", &mut __t, __v); __t };
t_4 = { let mut __t = t_3; let __v = Arc::<str>::from("decline-automation run-as-suspended"); __nm_push("strata.verification.lean_diff.TRIGGER_KINDS", &mut __t, __v); __t };
t_5 = { let mut __t = t_4; let __v = Arc::<str>::from("decline-automation condition-failed"); __nm_push("strata.verification.lean_diff.TRIGGER_KINDS", &mut __t, __v); __t };
t_6 = { let mut __t = t_5; let __v = Arc::<str>::from("decline-automation automation-inactive"); __nm_push("strata.verification.lean_diff.TRIGGER_KINDS", &mut __t, __v); __t };
return { let mut __t = t_6; let __v = Arc::<str>::from("event automation-suspended"); __nm_push("strata.verification.lean_diff.TRIGGER_KINDS", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_diff_aggregate__828bafd3(mut a0: Tstrata_verification_lean_diff_Lcg) -> Tstd_Tuple2_152e8e6e {
let mut t_0: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_1: u64 = 0u64;
let mut t_2: u8 = 0u8;
let mut t_3: u64 = 0u64;
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: u64 = 0u64;
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: u8 = 0u8;
let mut r_10: u64 = 0u64;
let mut r_11: u64 = 0u64;
let mut x_12: u64 = 0u64;
let mut t_13: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_14: u64 = 0u64;
let mut t_15: Tstd_Tuple2_3af57891 = Tstd_Tuple2_3af57891::__nm_zero();
let mut t_16: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_17: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_18: u64 = 0u64;
let mut t_19: u8 = 0u8;
let mut t_20: u64 = 0u64;
let mut t_21: u8 = 0u8;
let mut t_22: u8 = 0u8;
let mut t_23: u64 = 0u64;
let mut t_24: u8 = 0u8;
let mut t_25: u8 = 0u8;
let mut t_26: u8 = 0u8;
let mut t_27: u64 = 0u64;
let mut t_28: u8 = 0u8;
let mut t_29: u64 = 0u64;
let mut t_30: u8 = 0u8;
let mut t_31: u64 = 0u64;
let mut t_32: u8 = 0u8;
let mut r_33: Arc<str> = Arc::<str>::from("");
let mut r_34: Arc<str> = Arc::<str>::from("");
let mut r_35: Arc<str> = Arc::<str>::from("");
let mut r_36: Arc<str> = Arc::<str>::from("");
let mut r_37: Arc<str> = Arc::<str>::from("");
let mut x_38: Arc<str> = Arc::<str>::from("");
let mut t_39: u64 = 0u64;
let mut t_40: u8 = 0u8;
let mut t_41: u64 = 0u64;
let mut t_42: u8 = 0u8;
let mut t_43: u64 = 0u64;
let mut t_44: u8 = 0u8;
let mut t_45: u8 = 0u8;
let mut t_46: u64 = 0u64;
let mut t_47: u8 = 0u8;
let mut t_48: u8 = 0u8;
let mut t_49: u8 = 0u8;
let mut t_50: u64 = 0u64;
let mut t_51: u8 = 0u8;
let mut t_52: u8 = 0u8;
let mut t_53: u64 = 0u64;
let mut t_54: u8 = 0u8;
let mut t_55: u8 = 0u8;
let mut t_56: u8 = 0u8;
let mut t_57: u64 = 0u64;
let mut t_58: u8 = 0u8;
let mut t_59: u64 = 0u64;
let mut t_60: u8 = 0u8;
let mut t_61: u64 = 0u64;
let mut t_62: u8 = 0u8;
let mut t_63: u64 = 0u64;
let mut t_64: u8 = 0u8;
let mut t_65: u64 = 0u64;
let mut t_66: u8 = 0u8;
let mut t_67: u64 = 0u64;
let mut t_68: u8 = 0u8;
let mut t_69: u64 = 0u64;
let mut t_70: u8 = 0u8;
let mut r_71: Arc<str> = Arc::<str>::from("");
let mut r_72: Arc<str> = Arc::<str>::from("");
let mut r_73: Arc<str> = Arc::<str>::from("");
let mut r_74: Arc<str> = Arc::<str>::from("");
let mut r_75: Arc<str> = Arc::<str>::from("");
let mut r_76: Arc<str> = Arc::<str>::from("");
let mut r_77: Arc<str> = Arc::<str>::from("");
let mut r_78: Arc<str> = Arc::<str>::from("");
let mut r_79: Arc<str> = Arc::<str>::from("");
let mut r_80: Arc<str> = Arc::<str>::from("");
let mut r_81: Arc<str> = Arc::<str>::from("");
let mut x_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_84: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_85: u64 = 0u64;
let mut t_86: u8 = 0u8;
let mut t_87: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_88: u64 = 0u64;
let mut t_89: u8 = 0u8;
let mut t_90: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_91: u64 = 0u64;
let mut t_92: u8 = 0u8;
let mut t_93: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_94: u64 = 0u64;
let mut t_95: u8 = 0u8;
let mut t_96: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_97: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_98: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_99: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_100: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_101: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_102: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut t_103: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_104: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_105: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut t_106: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
t_0 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(a0, 12u64);
t_1 = t_0.f_0.clone();
t_2 = (((t_1) == (0u64)) as u8);
if (t_2) != 0 {
r_11 = 3u64;
} else {
t_3 = t_0.f_0.clone();
t_4 = (((t_3) < (1u64)) as u8);
t_5 = ((t_4) ^ (1u8));
t_6 = t_0.f_0.clone();
t_7 = (((2u64) < (t_6)) as u8);
t_8 = ((t_7) ^ (1u8));
t_9 = ((t_5) & (t_8));
if (t_9) != 0 {
r_10 = 2u64;
} else {
r_10 = 1u64;
}
r_11 = r_10;
}
x_12 = r_11;
t_13 = t_0.f_1.clone();
t_14 = k_strata_verification_lean_diff_home_of_1aea1bc5(x_12);
t_15 = k_strata_verification_lean_diff_read_calle_caf3b7f9_u(t_13, t_14);
t_16 = t_15.f_1.clone();
t_17 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_16, 14u64);
t_18 = t_17.f_0.clone();
t_19 = (((t_18) == (0u64)) as u8);
if (t_19) != 0 {
r_37 = Arc::<str>::from("nope");
} else {
t_20 = t_17.f_0.clone();
t_21 = (((t_20) < (1u64)) as u8);
t_22 = ((t_21) ^ (1u8));
t_23 = t_17.f_0.clone();
t_24 = (((9u64) < (t_23)) as u8);
t_25 = ((t_24) ^ (1u8));
t_26 = ((t_22) & (t_25));
if (t_26) != 0 {
r_36 = Arc::<str>::from("items_by_rank");
} else {
t_27 = t_17.f_0.clone();
t_28 = (((t_27) == (10u64)) as u8);
if (t_28) != 0 {
r_35 = Arc::<str>::from("items_not_elm");
} else {
t_29 = t_17.f_0.clone();
t_30 = (((t_29) == (11u64)) as u8);
if (t_30) != 0 {
r_34 = Arc::<str>::from("tickets_open");
} else {
t_31 = t_17.f_0.clone();
t_32 = (((t_31) == (12u64)) as u8);
if (t_32) != 0 {
r_33 = Arc::<str>::from("parts_ranked");
} else {
r_33 = Arc::<str>::from("tickets_open");
}
r_34 = r_33;
}
r_35 = r_34;
}
r_36 = r_35;
}
r_37 = r_36;
}
x_38 = r_37;
t_39 = t_17.f_0.clone();
t_40 = (((t_39) == (0u64)) as u8);
if (t_40) != 0 {
r_81 = Arc::<str>::from("count");
} else {
t_41 = t_17.f_0.clone();
t_42 = (((t_41) == (1u64)) as u8);
if (t_42) != 0 {
r_80 = Arc::<str>::from("nope");
} else {
t_43 = t_17.f_0.clone();
t_44 = (((t_43) < (2u64)) as u8);
t_45 = ((t_44) ^ (1u8));
t_46 = t_17.f_0.clone();
t_47 = (((3u64) < (t_46)) as u8);
t_48 = ((t_47) ^ (1u8));
t_49 = ((t_45) & (t_48));
if (t_49) != 0 {
r_79 = Arc::<str>::from("bounded_count");
} else {
t_50 = t_17.f_0.clone();
t_51 = (((t_50) < (4u64)) as u8);
t_52 = ((t_51) ^ (1u8));
t_53 = t_17.f_0.clone();
t_54 = (((5u64) < (t_53)) as u8);
t_55 = ((t_54) ^ (1u8));
t_56 = ((t_52) & (t_55));
if (t_56) != 0 {
r_78 = Arc::<str>::from("count_by_flag");
} else {
t_57 = t_17.f_0.clone();
t_58 = (((t_57) == (6u64)) as u8);
if (t_58) != 0 {
r_77 = Arc::<str>::from("top_rank");
} else {
t_59 = t_17.f_0.clone();
t_60 = (((t_59) == (7u64)) as u8);
if (t_60) != 0 {
r_76 = Arc::<str>::from("sum_rank");
} else {
t_61 = t_17.f_0.clone();
t_62 = (((t_61) == (8u64)) as u8);
if (t_62) != 0 {
r_75 = Arc::<str>::from("min_rank");
} else {
t_63 = t_17.f_0.clone();
t_64 = (((t_63) == (9u64)) as u8);
if (t_64) != 0 {
r_74 = Arc::<str>::from("max_rank");
} else {
t_65 = t_17.f_0.clone();
t_66 = (((t_65) == (10u64)) as u8);
if (t_66) != 0 {
r_73 = Arc::<str>::from("count");
} else {
t_67 = t_17.f_0.clone();
t_68 = (((t_67) == (11u64)) as u8);
if (t_68) != 0 {
r_72 = Arc::<str>::from("max_note");
} else {
t_69 = t_17.f_0.clone();
t_70 = (((t_69) == (12u64)) as u8);
if (t_70) != 0 {
r_71 = Arc::<str>::from("max");
} else {
r_71 = Arc::<str>::from("sum_votes");
}
r_72 = r_71;
}
r_73 = r_72;
}
r_74 = r_73;
}
r_75 = r_74;
}
r_76 = r_75;
}
r_77 = r_76;
}
r_78 = r_77;
}
r_79 = r_78;
}
r_80 = r_79;
}
r_81 = r_80;
}
x_82 = r_81;
t_83 = t_17.f_1.clone();
t_84 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_83, 8u64);
t_85 = t_84.f_0.clone();
t_86 = (((t_85) == (0u64)) as u8);
if (t_86) != 0 {
t_87 = Arc::new(Vec::<Arc<str>>::new());
r_100 = { let mut __t = t_87; let __v = Arc::<str>::from("tag=s:x"); __nm_push("strata.verification.lean_diff.aggregate_op", &mut __t, __v); __t };
} else {
t_88 = t_84.f_0.clone();
t_89 = (((t_88) == (1u64)) as u8);
if (t_89) != 0 {
t_90 = Arc::new(Vec::<Arc<str>>::new());
r_99 = { let mut __t = t_90; let __v = Arc::<str>::from("bogus=i:1"); __nm_push("strata.verification.lean_diff.aggregate_op", &mut __t, __v); __t };
} else {
t_91 = t_84.f_0.clone();
t_92 = (((t_91) == (2u64)) as u8);
if (t_92) != 0 {
t_93 = Arc::new(Vec::<Arc<str>>::new());
r_98 = { let mut __t = t_93; let __v = Arc::<str>::from("filter.3=b:1"); __nm_push("strata.verification.lean_diff.aggregate_op", &mut __t, __v); __t };
} else {
t_94 = t_84.f_0.clone();
t_95 = (((t_94) == (3u64)) as u8);
if (t_95) != 0 {
t_96 = Arc::new(Vec::<Arc<str>>::new());
r_97 = { let mut __t = t_96; let __v = Arc::<str>::from("filter.1=s:oak"); __nm_push("strata.verification.lean_diff.aggregate_op", &mut __t, __v); __t };
} else {
r_97 = Arc::new(Vec::<Arc<str>>::new());
}
r_98 = r_97;
}
r_99 = r_98;
}
r_100 = r_99;
}
x_101 = r_100;
t_102 = t_15.f_0.clone();
t_103 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C22(x_38, x_82, x_101)) };
t_104 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_105 = Tstrata_verification_lean_diff_Op { f_0: x_12, f_1: t_102, f_2: 1u64, f_3: t_103, f_4: t_104 };
t_106 = t_84.f_1.clone();
return Tstd_Tuple2_152e8e6e { f_0: t_105, f_1: t_106 };
}

pub fn k_strata_verification_lean_diff_case_seed_50d1adf0_u(mut a0: u64, mut a1: Big) -> u64 {
let mut t_0: u64 = 0u64;
let mut t_1: u64 = 0u64;
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), a1.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.case_seed", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_0 = ((__nm_btos(a1)) as u64);
t_1 = (t_0).wrapping_mul(2685821657736338717u64);
return (a0).wrapping_add(t_1);
}

pub fn k_strata_verification_lean_diff_check_cove_3437e15d(mut a0: Tstd_Map_8540dcbe) -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_6525f067> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Result_6525f067 { k_strata_verification_lean_diff_check_cove_3437e15d_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_6525f067>) };
}

pub fn k_strata_verification_lean_diff_check_cove_3437e15d_l_0(mut cp_9: Tstd_Map_8540dcbe, mut a0: Arc<str>) -> Tstrata_types_Result_6525f067 {
let mut t_1: Tstrata_types_Result_e190b6db = Tstrata_types_Result_e190b6db::__nm_zero();
let mut v_2: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_10: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_11: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_14: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_15: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_16: u64 = 0u64;
let mut t_17: u64 = 0u64;
let mut t_19: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_20: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_21: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_22: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_23: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_24: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_25: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_26: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_27: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_28: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_29: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_30: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_37: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_38: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_39: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_41: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_42: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_43: u64 = 0u64;
let mut t_44: u64 = 0u64;
let mut t_46: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_47: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_48: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_49: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_50: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_51: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_52: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_53: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_54: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_55: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_56: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_57: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_67: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_68: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_69: u64 = 0u64;
let mut t_70: u64 = 0u64;
let mut x_72: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_73: Big = Big::default();
let mut t_74: Big = Big::default();
let mut t_75: u8 = 0u8;
let mut t_76: Big = Big::default();
let mut t_78: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_79: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_80: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_81: Big = Big::default();
let mut t_82: u8 = 0u8;
let mut t_83: u8 = 0u8;
let mut t_84: Big = Big::default();
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut t_88: Big = Big::default();
let mut t_89: Big = Big::default();
let mut t_90: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_91: Arc<str> = Arc::<str>::from("");
let mut t_92: Big = Big::default();
let mut t_93: u64 = 0u64;
let mut t_94: u64 = 0u64;
let mut t_96: Big = Big::default();
let mut t_97: u8 = 0u8;
let mut r_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Big = Big::default();
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: Arc<str> = Arc::<str>::from("");
let mut t_105: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_106: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_107: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_108: Big = Big::default();
let mut t_109: Arc<str> = Arc::<str>::from("");
let mut t_110: Arc<str> = Arc::<str>::from("");
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut t_112: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_113: Arc<dyn Fn(Big) -> Arc<str>> = (Arc::new(|_p0: Big| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Big) -> Arc<str>>);
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut r_116: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_117: Arc<str> = Arc::<str>::from("");
let mut r_118: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
t_1 = k_strata_verification_lean_diff_lean_error_1a0d4d8d(a0);
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e190b6db::C0(__f0) => {
v_2 = __f0.clone();
t_10 = { let __c0 = cp_9.clone(); (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_verification_lean_diff_check_cove_3437e15d_l_3(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_11 = Arc::new(Vec::<Arc<str>>::new());
t_12 = { let mut __t = t_11; let __v = Arc::<str>::from("ok"); __nm_push("strata.verification.lean_diff.check_coverage", &mut __t, __v); __t };
t_14 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_verification_lean_diff_check_cove_3437e15d_l_13(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_15 = Arc::new(Vec::<Arc<str>>::new());
t_16 = 0u64;
t_17 = (v_2.len() as u64);
'l_L_18: loop {
__nm_tick("strata.verification.lean_diff.check_coverage");
if ((((t_16) >= (t_17)) as u8)) != 0 {
break 'l_L_18;
} else {
}
{ let __v = (&*(t_14.clone()))(v_2[__nm_ix(t_16)].clone()); __nm_push("strata.verification.lean_diff.check_coverage", &mut t_15, __v); }
t_16 = (t_16).wrapping_add(1u64);
}
t_19 = k_std_array_concat_2da9cacc_u(t_12, t_15);
t_20 = k_strata_verification_lean_diff_REQUIRED_P_ad52ece5(0u8);
t_21 = k_std_array_concat_2da9cacc_u(t_19, t_20);
t_22 = k_strata_verification_lean_diff_LEDGER_KIN_67d3f45b(0u8);
t_23 = k_std_array_concat_2da9cacc_u(t_21, t_22);
t_24 = k_strata_verification_lean_diff_INVOKE_KIN_dabb51a2(0u8);
t_25 = k_std_array_concat_2da9cacc_u(t_23, t_24);
t_26 = k_strata_verification_lean_diff_TRIGGER_KI_cd04ca38(0u8);
t_27 = k_std_array_concat_2da9cacc_u(t_25, t_26);
t_28 = k_strata_verification_lean_diff_SEGMENT_KI_a3f7483c(0u8);
t_29 = k_std_array_concat_2da9cacc_u(t_27, t_28);
x_30 = k_std_array_filter_f106dbf4_u(t_10, t_29);
t_37 = { let __c0 = cp_9.clone(); (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_verification_lean_diff_check_cove_3437e15d_l_31(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_38 = Arc::new(Vec::<Arc<str>>::new());
t_39 = { let mut __t = t_38; let __v = Arc::<str>::from("ok"); __nm_push("strata.verification.lean_diff.check_coverage", &mut __t, __v); __t };
t_41 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_verification_lean_diff_check_cove_3437e15d_l_40(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_42 = Arc::new(Vec::<Arc<str>>::new());
t_43 = 0u64;
t_44 = (v_2.len() as u64);
'l_L_45: loop {
__nm_tick("strata.verification.lean_diff.check_coverage");
if ((((t_43) >= (t_44)) as u8)) != 0 {
break 'l_L_45;
} else {
}
{ let __v = (&*(t_41.clone()))(v_2[__nm_ix(t_43)].clone()); __nm_push("strata.verification.lean_diff.check_coverage", &mut t_42, __v); }
t_43 = (t_43).wrapping_add(1u64);
}
t_46 = k_std_array_concat_2da9cacc_u(t_39, t_42);
t_47 = k_strata_verification_lean_diff_REQUIRED_P_ad52ece5(0u8);
t_48 = k_std_array_concat_2da9cacc_u(t_46, t_47);
t_49 = k_strata_verification_lean_diff_LEDGER_KIN_67d3f45b(0u8);
t_50 = k_std_array_concat_2da9cacc_u(t_48, t_49);
t_51 = k_strata_verification_lean_diff_INVOKE_KIN_dabb51a2(0u8);
t_52 = k_std_array_concat_2da9cacc_u(t_50, t_51);
t_53 = k_strata_verification_lean_diff_TRIGGER_KI_cd04ca38(0u8);
t_54 = k_std_array_concat_2da9cacc_u(t_52, t_53);
t_55 = k_strata_verification_lean_diff_SEGMENT_KI_a3f7483c(0u8);
t_56 = k_std_array_concat_2da9cacc_u(t_54, t_55);
t_57 = k_std_array_filter_f106dbf4_u(t_37, t_56);
t_67 = { let __c0 = cp_9.clone(); (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_verification_lean_diff_check_cove_3437e15d_l_58(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_68 = Arc::new(Vec::<Arc<str>>::new());
t_69 = 0u64;
t_70 = (t_57.len() as u64);
'l_L_71: loop {
__nm_tick("strata.verification.lean_diff.check_coverage");
if ((((t_69) >= (t_70)) as u8)) != 0 {
break 'l_L_71;
} else {
}
{ let __v = (&*(t_67.clone()))(t_57[__nm_ix(t_69)].clone()); __nm_push("strata.verification.lean_diff.check_coverage", &mut t_68, __v); }
t_69 = (t_69).wrapping_add(1u64);
}
x_72 = t_68;
t_73 = Big::S(0i64);
t_74 = __nm_bofu((((x_30.len() as u64)) as u128));
t_75 = __nm_blt(t_73, t_74);
t_76 = Big::S(0i64);
t_78 = { (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_verification_lean_diff_check_cove_3437e15d_l_77(_a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_79 = k_std_map_keys_61f4f2d9(cp_9.clone());
t_80 = k_std_array_filter_f106dbf4_u(t_78, t_79);
t_81 = __nm_bofu((((t_80.len() as u64)) as u128));
t_82 = __nm_blt(t_76, t_81);
t_83 = ((t_75) | (t_82));
if (t_83) != 0 {
t_84 = k_strata_verification_lean_diff_MIN_OUTCOM_f754e087(0u8);
t_85 = __nm_bdec(t_84);
t_86 = __nm_cat(&*(Arc::<str>::from("the generator does not reach every outcome (need ")), &*(t_85));
t_87 = __nm_cat(&*(t_86), &*(Arc::<str>::from(" each): ")));
t_88 = Big::S(0i64);
t_89 = __nm_bofu((((x_72.len() as u64)) as u128));
t_90 = k_std_array_range_b5e8a0dd_u(t_88, t_89);
t_91 = Arc::<str>::from("");
t_93 = 0u64;
t_94 = (t_90.len() as u64);
'l_L_95: loop {
__nm_tick("strata.verification.lean_diff.check_coverage");
if ((((t_93) >= (t_94)) as u8)) != 0 {
break 'l_L_95;
} else {
}
t_92 = t_90[__nm_ix(t_93)].clone();
t_96 = Big::S(0i64);
t_97 = __nm_blt(t_96, t_92.clone());
if (t_97) != 0 {
r_98 = Arc::<str>::from(", ");
} else {
r_98 = Arc::<str>::from("");
}
t_99 = __nm_cat(&*(t_91), &*(r_98));
t_100 = __nm_bofu((((x_72.len() as u64)) as u128));
if (((__nm_blt(t_92.clone(), Big::S(0i64))) | (__nm_ble(t_100, t_92.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.check_coverage", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_101 = x_72[__nm_ix(((__nm_btos(t_92)) as u64))].clone();
t_91 = __nm_cat(&*(t_99), &*(t_101));
t_93 = (t_93).wrapping_add(1u64);
}
t_102 = __nm_cat(&*(t_87), &*(t_91));
t_103 = __nm_cat(&*(t_102), &*(Arc::<str>::from("; unparsed lines: ")));
t_105 = { (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_verification_lean_diff_check_cove_3437e15d_l_104(_a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_106 = k_std_map_keys_61f4f2d9(cp_9.clone());
t_107 = k_std_array_filter_f106dbf4_u(t_105, t_106);
t_108 = __nm_bofu((((t_107.len() as u64)) as u128));
t_109 = __nm_bdec(t_108);
t_110 = __nm_cat(&*(t_103), &*(t_109));
t_111 = __nm_cat(&*(t_110), &*(Arc::<str>::from(". Counts: ")));
t_112 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_113 = { (Arc::new(move |_a0: Big| -> Arc<str> { k_strata_kernel_debug_int_23355a52(_a0) }) as Arc<dyn Fn(Big) -> Arc<str>>) };
t_114 = k_strata_kernel_debug_map_413a4c23_u(t_112, t_113, cp_9);
t_115 = __nm_cat(&*(t_111), &*(t_114));
r_116 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_115)) };
} else {
r_116 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
r_118 = r_116;
}
__nm_Tstrata_types_Result_e190b6db::C1(__f0) => {
v_117 = __f0.clone();
r_118 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_117)) };
}
_ => {
__nm_trap();
}
}
}
return r_118;
}

pub fn k_strata_verification_lean_diff_check_cove_3437e15d_l_104(mut a0: Arc<str>) -> u8 {
return k_std_str_starts_with_27c40306_u(a0, Arc::<str>::from("unparsed"));
}

pub fn k_strata_verification_lean_diff_check_cove_3437e15d_l_13(mut a0: Arc<str>) -> Arc<str> {
return __nm_cat(&*(Arc::<str>::from("err ")), &*(a0));
}

pub fn k_strata_verification_lean_diff_check_cove_3437e15d_l_3(mut cp_5: Tstd_Map_8540dcbe, mut a0: Arc<str>) -> u8 {
let mut t_4: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
t_4 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = Big::S(0i64);
t_7 = k_std_map_get_or_ed31ea8c_u(t_4, cp_5, a0, t_6);
t_8 = k_strata_verification_lean_diff_MIN_OUTCOM_f754e087(0u8);
return __nm_blt(t_7, t_8);
}

pub fn k_strata_verification_lean_diff_check_cove_3437e15d_l_31(mut cp_33: Tstd_Map_8540dcbe, mut a0: Arc<str>) -> u8 {
let mut t_32: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut t_36: Big = Big::default();
t_32 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_34 = Big::S(0i64);
t_35 = k_std_map_get_or_ed31ea8c_u(t_32, cp_33, a0, t_34);
t_36 = k_strata_verification_lean_diff_MIN_OUTCOM_f754e087(0u8);
return __nm_blt(t_35, t_36);
}

pub fn k_strata_verification_lean_diff_check_cove_3437e15d_l_40(mut a0: Arc<str>) -> Arc<str> {
return __nm_cat(&*(Arc::<str>::from("err ")), &*(a0));
}

pub fn k_strata_verification_lean_diff_check_cove_3437e15d_l_58(mut cp_61: Tstd_Map_8540dcbe, mut a0: Arc<str>) -> Arc<str> {
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_62: Big = Big::default();
let mut t_63: Big = Big::default();
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Arc<str> = Arc::<str>::from("");
t_59 = __nm_cat(&*(Arc::<str>::from("`")), &*(a0.clone()));
t_60 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_62 = Big::S(0i64);
t_63 = k_std_map_get_or_ed31ea8c_u(t_60, cp_61, a0, t_62);
t_64 = __nm_bdec(t_63);
t_65 = __nm_cat(&*(Arc::<str>::from("` ")), &*(t_64));
t_66 = __nm_cat(&*(t_59), &*(t_65));
return __nm_cat(&*(t_66), &*(Arc::<str>::from(" times")));
}

pub fn k_strata_verification_lean_diff_check_cove_3437e15d_l_77(mut a0: Arc<str>) -> u8 {
return k_std_str_starts_with_27c40306_u(a0, Arc::<str>::from("unparsed"));
}

pub fn k_strata_verification_lean_diff_check_cove_3437e15d_u(mut a0: Tstd_Map_8540dcbe, mut a1: Arc<str>) -> Tstrata_types_Result_6525f067 {
let mut t_0: Tstrata_types_Result_e190b6db = Tstrata_types_Result_e190b6db::__nm_zero();
let mut v_1: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_8: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_9: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_10: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_12: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_13: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_14: u64 = 0u64;
let mut t_15: u64 = 0u64;
let mut t_17: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_18: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_19: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_20: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_21: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_22: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_23: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_24: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_25: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_26: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_27: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_28: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_35: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_36: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_37: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_39: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_40: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_41: u64 = 0u64;
let mut t_42: u64 = 0u64;
let mut t_44: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_45: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_46: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_47: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_48: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_49: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_50: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_51: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_52: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_53: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_54: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_55: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_65: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_66: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_67: u64 = 0u64;
let mut t_68: u64 = 0u64;
let mut x_70: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_71: Big = Big::default();
let mut t_72: Big = Big::default();
let mut t_73: u8 = 0u8;
let mut t_74: Big = Big::default();
let mut t_76: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_77: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_78: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_79: Big = Big::default();
let mut t_80: u8 = 0u8;
let mut t_81: u8 = 0u8;
let mut t_82: Big = Big::default();
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Big = Big::default();
let mut t_87: Big = Big::default();
let mut t_88: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Big = Big::default();
let mut t_91: u64 = 0u64;
let mut t_92: u64 = 0u64;
let mut t_94: Big = Big::default();
let mut t_95: u8 = 0u8;
let mut r_96: Arc<str> = Arc::<str>::from("");
let mut t_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Big = Big::default();
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut t_103: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_104: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_105: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_106: Big = Big::default();
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Arc<str> = Arc::<str>::from("");
let mut t_109: Arc<str> = Arc::<str>::from("");
let mut t_110: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_111: Arc<dyn Fn(Big) -> Arc<str>> = (Arc::new(|_p0: Big| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Big) -> Arc<str>>);
let mut t_112: Arc<str> = Arc::<str>::from("");
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut r_114: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_115: Arc<str> = Arc::<str>::from("");
let mut r_116: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
t_0 = k_strata_verification_lean_diff_lean_error_1a0d4d8d(a1);
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e190b6db::C0(__f0) => {
v_1 = __f0.clone();
t_8 = { let __c0 = a0.clone(); (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_verification_lean_diff_check_cove_3437e15d_u_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_9 = Arc::new(Vec::<Arc<str>>::new());
t_10 = { let mut __t = t_9; let __v = Arc::<str>::from("ok"); __nm_push("strata.verification.lean_diff.check_coverage", &mut __t, __v); __t };
t_12 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_verification_lean_diff_check_cove_3437e15d_u_l_11(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_13 = Arc::new(Vec::<Arc<str>>::new());
t_14 = 0u64;
t_15 = (v_1.len() as u64);
'l_L_16: loop {
__nm_tick("strata.verification.lean_diff.check_coverage");
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
{ let __v = (&*(t_12.clone()))(v_1[__nm_ix(t_14)].clone()); __nm_push("strata.verification.lean_diff.check_coverage", &mut t_13, __v); }
t_14 = (t_14).wrapping_add(1u64);
}
t_17 = k_std_array_concat_2da9cacc_u(t_10, t_13);
t_18 = k_strata_verification_lean_diff_REQUIRED_P_ad52ece5(0u8);
t_19 = k_std_array_concat_2da9cacc_u(t_17, t_18);
t_20 = k_strata_verification_lean_diff_LEDGER_KIN_67d3f45b(0u8);
t_21 = k_std_array_concat_2da9cacc_u(t_19, t_20);
t_22 = k_strata_verification_lean_diff_INVOKE_KIN_dabb51a2(0u8);
t_23 = k_std_array_concat_2da9cacc_u(t_21, t_22);
t_24 = k_strata_verification_lean_diff_TRIGGER_KI_cd04ca38(0u8);
t_25 = k_std_array_concat_2da9cacc_u(t_23, t_24);
t_26 = k_strata_verification_lean_diff_SEGMENT_KI_a3f7483c(0u8);
t_27 = k_std_array_concat_2da9cacc_u(t_25, t_26);
x_28 = k_std_array_filter_f106dbf4_u(t_8, t_27);
t_35 = { let __c0 = a0.clone(); (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_verification_lean_diff_check_cove_3437e15d_u_l_29(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_36 = Arc::new(Vec::<Arc<str>>::new());
t_37 = { let mut __t = t_36; let __v = Arc::<str>::from("ok"); __nm_push("strata.verification.lean_diff.check_coverage", &mut __t, __v); __t };
t_39 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_verification_lean_diff_check_cove_3437e15d_u_l_38(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_40 = Arc::new(Vec::<Arc<str>>::new());
t_41 = 0u64;
t_42 = (v_1.len() as u64);
'l_L_43: loop {
__nm_tick("strata.verification.lean_diff.check_coverage");
if ((((t_41) >= (t_42)) as u8)) != 0 {
break 'l_L_43;
} else {
}
{ let __v = (&*(t_39.clone()))(v_1[__nm_ix(t_41)].clone()); __nm_push("strata.verification.lean_diff.check_coverage", &mut t_40, __v); }
t_41 = (t_41).wrapping_add(1u64);
}
t_44 = k_std_array_concat_2da9cacc_u(t_37, t_40);
t_45 = k_strata_verification_lean_diff_REQUIRED_P_ad52ece5(0u8);
t_46 = k_std_array_concat_2da9cacc_u(t_44, t_45);
t_47 = k_strata_verification_lean_diff_LEDGER_KIN_67d3f45b(0u8);
t_48 = k_std_array_concat_2da9cacc_u(t_46, t_47);
t_49 = k_strata_verification_lean_diff_INVOKE_KIN_dabb51a2(0u8);
t_50 = k_std_array_concat_2da9cacc_u(t_48, t_49);
t_51 = k_strata_verification_lean_diff_TRIGGER_KI_cd04ca38(0u8);
t_52 = k_std_array_concat_2da9cacc_u(t_50, t_51);
t_53 = k_strata_verification_lean_diff_SEGMENT_KI_a3f7483c(0u8);
t_54 = k_std_array_concat_2da9cacc_u(t_52, t_53);
t_55 = k_std_array_filter_f106dbf4_u(t_35, t_54);
t_65 = { let __c0 = a0.clone(); (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_verification_lean_diff_check_cove_3437e15d_u_l_56(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_66 = Arc::new(Vec::<Arc<str>>::new());
t_67 = 0u64;
t_68 = (t_55.len() as u64);
'l_L_69: loop {
__nm_tick("strata.verification.lean_diff.check_coverage");
if ((((t_67) >= (t_68)) as u8)) != 0 {
break 'l_L_69;
} else {
}
{ let __v = (&*(t_65.clone()))(t_55[__nm_ix(t_67)].clone()); __nm_push("strata.verification.lean_diff.check_coverage", &mut t_66, __v); }
t_67 = (t_67).wrapping_add(1u64);
}
x_70 = t_66;
t_71 = Big::S(0i64);
t_72 = __nm_bofu((((x_28.len() as u64)) as u128));
t_73 = __nm_blt(t_71, t_72);
t_74 = Big::S(0i64);
t_76 = { (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_verification_lean_diff_check_cove_3437e15d_u_l_75(_a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_77 = k_std_map_keys_61f4f2d9(a0.clone());
t_78 = k_std_array_filter_f106dbf4_u(t_76, t_77);
t_79 = __nm_bofu((((t_78.len() as u64)) as u128));
t_80 = __nm_blt(t_74, t_79);
t_81 = ((t_73) | (t_80));
if (t_81) != 0 {
t_82 = k_strata_verification_lean_diff_MIN_OUTCOM_f754e087(0u8);
t_83 = __nm_bdec(t_82);
t_84 = __nm_cat(&*(Arc::<str>::from("the generator does not reach every outcome (need ")), &*(t_83));
t_85 = __nm_cat(&*(t_84), &*(Arc::<str>::from(" each): ")));
t_86 = Big::S(0i64);
t_87 = __nm_bofu((((x_70.len() as u64)) as u128));
t_88 = k_std_array_range_b5e8a0dd_u(t_86, t_87);
t_89 = Arc::<str>::from("");
t_91 = 0u64;
t_92 = (t_88.len() as u64);
'l_L_93: loop {
__nm_tick("strata.verification.lean_diff.check_coverage");
if ((((t_91) >= (t_92)) as u8)) != 0 {
break 'l_L_93;
} else {
}
t_90 = t_88[__nm_ix(t_91)].clone();
t_94 = Big::S(0i64);
t_95 = __nm_blt(t_94, t_90.clone());
if (t_95) != 0 {
r_96 = Arc::<str>::from(", ");
} else {
r_96 = Arc::<str>::from("");
}
t_97 = __nm_cat(&*(t_89), &*(r_96));
t_98 = __nm_bofu((((x_70.len() as u64)) as u128));
if (((__nm_blt(t_90.clone(), Big::S(0i64))) | (__nm_ble(t_98, t_90.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.check_coverage", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_99 = x_70[__nm_ix(((__nm_btos(t_90)) as u64))].clone();
t_89 = __nm_cat(&*(t_97), &*(t_99));
t_91 = (t_91).wrapping_add(1u64);
}
t_100 = __nm_cat(&*(t_85), &*(t_89));
t_101 = __nm_cat(&*(t_100), &*(Arc::<str>::from("; unparsed lines: ")));
t_103 = { (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_verification_lean_diff_check_cove_3437e15d_u_l_102(_a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_104 = k_std_map_keys_61f4f2d9(a0.clone());
t_105 = k_std_array_filter_f106dbf4_u(t_103, t_104);
t_106 = __nm_bofu((((t_105.len() as u64)) as u128));
t_107 = __nm_bdec(t_106);
t_108 = __nm_cat(&*(t_101), &*(t_107));
t_109 = __nm_cat(&*(t_108), &*(Arc::<str>::from(". Counts: ")));
t_110 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_kernel_debug_str_366768f8(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_111 = { (Arc::new(move |_a0: Big| -> Arc<str> { k_strata_kernel_debug_int_23355a52(_a0) }) as Arc<dyn Fn(Big) -> Arc<str>>) };
t_112 = k_strata_kernel_debug_map_413a4c23_u(t_110, t_111, a0);
t_113 = __nm_cat(&*(t_109), &*(t_112));
r_114 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_113)) };
} else {
r_114 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
r_116 = r_114;
}
__nm_Tstrata_types_Result_e190b6db::C1(__f0) => {
v_115 = __f0.clone();
r_116 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_115)) };
}
_ => {
__nm_trap();
}
}
}
return r_116;
}

pub fn k_strata_verification_lean_diff_check_cove_3437e15d_u_l_102(mut a0: Arc<str>) -> u8 {
return k_std_str_starts_with_27c40306_u(a0, Arc::<str>::from("unparsed"));
}

pub fn k_strata_verification_lean_diff_check_cove_3437e15d_u_l_11(mut a0: Arc<str>) -> Arc<str> {
return __nm_cat(&*(Arc::<str>::from("err ")), &*(a0));
}

pub fn k_strata_verification_lean_diff_check_cove_3437e15d_u_l_2(mut cp_4: Tstd_Map_8540dcbe, mut a0: Arc<str>) -> u8 {
let mut t_3: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
t_3 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_5 = Big::S(0i64);
t_6 = k_std_map_get_or_ed31ea8c_u(t_3, cp_4, a0, t_5);
t_7 = k_strata_verification_lean_diff_MIN_OUTCOM_f754e087(0u8);
return __nm_blt(t_6, t_7);
}

pub fn k_strata_verification_lean_diff_check_cove_3437e15d_u_l_29(mut cp_31: Tstd_Map_8540dcbe, mut a0: Arc<str>) -> u8 {
let mut t_30: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_32: Big = Big::default();
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
t_30 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_32 = Big::S(0i64);
t_33 = k_std_map_get_or_ed31ea8c_u(t_30, cp_31, a0, t_32);
t_34 = k_strata_verification_lean_diff_MIN_OUTCOM_f754e087(0u8);
return __nm_blt(t_33, t_34);
}

pub fn k_strata_verification_lean_diff_check_cove_3437e15d_u_l_38(mut a0: Arc<str>) -> Arc<str> {
return __nm_cat(&*(Arc::<str>::from("err ")), &*(a0));
}

pub fn k_strata_verification_lean_diff_check_cove_3437e15d_u_l_56(mut cp_59: Tstd_Map_8540dcbe, mut a0: Arc<str>) -> Arc<str> {
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_60: Big = Big::default();
let mut t_61: Big = Big::default();
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Arc<str> = Arc::<str>::from("");
t_57 = __nm_cat(&*(Arc::<str>::from("`")), &*(a0.clone()));
t_58 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_60 = Big::S(0i64);
t_61 = k_std_map_get_or_ed31ea8c_u(t_58, cp_59, a0, t_60);
t_62 = __nm_bdec(t_61);
t_63 = __nm_cat(&*(Arc::<str>::from("` ")), &*(t_62));
t_64 = __nm_cat(&*(t_57), &*(t_63));
return __nm_cat(&*(t_64), &*(Arc::<str>::from(" times")));
}

pub fn k_strata_verification_lean_diff_check_cove_3437e15d_u_l_75(mut a0: Arc<str>) -> u8 {
return k_std_str_starts_with_27c40306_u(a0, Arc::<str>::from("unparsed"));
}

pub fn k_strata_verification_lean_diff_expected_t_cd62cf55(mut a0: Tstd_Option_dc91a3d8) -> Arc<str> {
let mut v_0: u64 = 0u64;
let mut t_1: Big = Big::default();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut r_3: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_3 = Arc::<str>::from("");
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_0 = __f0.clone();
t_1 = __nm_bofu(((v_0) as u128));
t_2 = __nm_bdec(t_1);
r_3 = __nm_cat(&*(Arc::<str>::from(" v=")), &*(t_2));
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_verification_lean_diff_fields_tex_75065f6b(mut a0: Arc<Vec<Tstd_Tuple2_c305c835>>) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: u64 = 0u64;
let mut t_7: Big = Big::default();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
t_0 = Arc::<str>::from("");
t_2 = 0u64;
t_3 = (a0.len() as u64);
'l_L_4: loop {
__nm_tick("strata.verification.lean_diff.fields_text");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a0[__nm_ix(t_2)].clone();
t_5 = __nm_cat(&*(t_0), &*(Arc::<str>::from(" ")));
t_6 = t_1.f_0.clone();
t_7 = __nm_bofu(((t_6) as u128));
t_8 = __nm_bdec(t_7);
t_9 = __nm_cat(&*(t_5), &*(t_8));
t_10 = __nm_cat(&*(t_9), &*(Arc::<str>::from("=")));
t_11 = t_1.f_1.clone();
t_0 = __nm_cat(&*(t_10), &*(t_11));
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_strata_verification_lean_diff_generate_r_2e4fd7f1(mut a0: u64) -> Arc<Vec<Tstrata_verification_lean_diff_Op>> {
let mut t_0: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
t_0 = k_strata_verification_lean_diff_generate_d38d3f5d(a0);
t_1 = k_strata_verification_lean_diff_with_queri_ed2aa1ac_u(a0, t_0);
t_2 = k_strata_verification_lean_diff_with_setti_2e3dd960_u(a0, t_1);
t_3 = k_strata_verification_lean_diff_with_ledge_dbd5a2f3_u(a0, t_2);
t_4 = k_strata_verification_lean_diff_with_invok_983d01fd_u(a0, t_3);
t_5 = k_strata_verification_lean_diff_with_segme_1f3ea677_u(a0, t_4);
return k_strata_verification_lean_diff_with_trigg_497cfbec_u(a0, t_5);
}

pub fn k_strata_verification_lean_diff_generate_s_366b9318(mut a0: u64) -> Arc<Vec<Tstrata_verification_lean_diff_Op>> {
let mut t_0: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
t_0 = k_strata_verification_lean_diff_generate_r_2e4fd7f1(a0);
t_1 = k_strata_verification_lean_diff_with_query_63b756a5_u(a0, t_0);
t_2 = k_strata_verification_lean_diff_with_curso_cd68cd61_u(a0, t_1);
return k_strata_verification_lean_diff_with_mine__92a42215_u(a0, t_2);
}

pub fn k_strata_verification_lean_diff_id_text_eb452c68(mut a0: u64) -> Arc<str> {
let mut t_0: u64 = 0u64;
let mut t_1: u8 = 0u8;
let mut t_2: Big = Big::default();
let mut r_3: Arc<str> = Arc::<str>::from("");
t_0 = k_strata_verification_lean_diff_CURSOR_REC_9cf6d679(0u8);
t_1 = (((a0) == (t_0)) as u8);
if (t_1) != 0 {
r_3 = Arc::<str>::from("@");
} else {
t_2 = __nm_bofu(((a0) as u128));
r_3 = __nm_bdec(t_2);
}
return r_3;
}

pub fn k_strata_verification_lean_diff_invoke_op_149dcfd4(mut a0: Tstrata_verification_lean_diff_Lcg) -> Tstd_Tuple2_152e8e6e {
let mut t_0: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_1: u64 = 0u64;
let mut t_2: u8 = 0u8;
let mut t_3: u64 = 0u64;
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: u64 = 0u64;
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut r_9: u64 = 0u64;
let mut r_10: u64 = 0u64;
let mut x_11: u64 = 0u64;
let mut x_12: u64 = 0u64;
let mut t_13: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_14: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_15: u64 = 0u64;
let mut t_16: u8 = 0u8;
let mut t_17: u8 = 0u8;
let mut t_18: u64 = 0u64;
let mut t_19: u8 = 0u8;
let mut t_20: u8 = 0u8;
let mut t_21: u64 = 0u64;
let mut t_22: u8 = 0u8;
let mut t_23: u64 = 0u64;
let mut t_24: u8 = 0u8;
let mut t_25: u64 = 0u64;
let mut t_26: u8 = 0u8;
let mut t_27: u8 = 0u8;
let mut t_28: u64 = 0u64;
let mut t_29: u8 = 0u8;
let mut t_30: u8 = 0u8;
let mut t_31: u64 = 0u64;
let mut t_32: u64 = 0u64;
let mut t_33: u8 = 0u8;
let mut t_34: u8 = 0u8;
let mut t_35: u64 = 0u64;
let mut t_36: u8 = 0u8;
let mut t_37: u8 = 0u8;
let mut t_38: u64 = 0u64;
let mut t_39: u64 = 0u64;
let mut t_40: u8 = 0u8;
let mut t_41: u64 = 0u64;
let mut r_42: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut r_43: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut r_44: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut r_45: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut r_46: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut r_47: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut x_48: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut t_49: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_50: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_51: u64 = 0u64;
let mut t_52: u8 = 0u8;
let mut t_53: u8 = 0u8;
let mut t_54: u64 = 0u64;
let mut t_55: u8 = 0u8;
let mut t_56: u8 = 0u8;
let mut t_57: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut t_58: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut t_59: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut t_60: u64 = 0u64;
let mut t_61: u8 = 0u8;
let mut t_62: u8 = 0u8;
let mut t_63: u64 = 0u64;
let mut t_64: u8 = 0u8;
let mut t_65: u8 = 0u8;
let mut t_66: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut t_67: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut t_68: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut t_69: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut t_70: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut t_71: u64 = 0u64;
let mut t_72: u8 = 0u8;
let mut t_73: u8 = 0u8;
let mut t_74: u64 = 0u64;
let mut t_75: u8 = 0u8;
let mut t_76: u8 = 0u8;
let mut t_77: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut t_78: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut t_79: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut t_80: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut t_81: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut t_82: u64 = 0u64;
let mut t_83: u8 = 0u8;
let mut t_84: u8 = 0u8;
let mut t_85: u64 = 0u64;
let mut t_86: u8 = 0u8;
let mut t_87: u8 = 0u8;
let mut t_88: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut t_89: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut t_90: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut t_91: u64 = 0u64;
let mut t_92: u8 = 0u8;
let mut t_93: u8 = 0u8;
let mut t_94: u64 = 0u64;
let mut t_95: u8 = 0u8;
let mut t_96: u8 = 0u8;
let mut t_97: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut t_98: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut t_99: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut t_100: u64 = 0u64;
let mut t_101: u8 = 0u8;
let mut t_102: u8 = 0u8;
let mut t_103: u64 = 0u64;
let mut t_104: u8 = 0u8;
let mut t_105: u8 = 0u8;
let mut t_106: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut t_107: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut t_108: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut t_109: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut t_110: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut t_111: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut r_112: Tstd_Tuple2_7a9f94b3 = Tstd_Tuple2_7a9f94b3::__nm_zero();
let mut r_113: Tstd_Tuple2_7a9f94b3 = Tstd_Tuple2_7a9f94b3::__nm_zero();
let mut r_114: Tstd_Tuple2_7a9f94b3 = Tstd_Tuple2_7a9f94b3::__nm_zero();
let mut r_115: Tstd_Tuple2_7a9f94b3 = Tstd_Tuple2_7a9f94b3::__nm_zero();
let mut r_116: Tstd_Tuple2_7a9f94b3 = Tstd_Tuple2_7a9f94b3::__nm_zero();
let mut r_117: Tstd_Tuple2_7a9f94b3 = Tstd_Tuple2_7a9f94b3::__nm_zero();
let mut t_118: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut t_119: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut t_120: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_121: Tstd_Tuple2_b6dfa422 = Tstd_Tuple2_b6dfa422::__nm_zero();
let mut t_122: Tstd_Tuple2_b6dfa422 = Tstd_Tuple2_b6dfa422::__nm_zero();
let mut t_123: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut t_124: u64 = 0u64;
let mut t_125: u64 = 0u64;
let mut t_127: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_128: Arc<str> = Arc::<str>::from("");
let mut t_129: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_130: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut t_131: Arc<str> = Arc::<str>::from("");
let mut t_132: Arc<str> = Arc::<str>::from("");
let mut t_133: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut t_134: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut t_135: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_136: Big = Big::default();
let mut t_137: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut t_138: Big = Big::default();
let mut t_139: u8 = 0u8;
let mut t_140: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_141: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_142: u64 = 0u64;
let mut t_143: u8 = 0u8;
let mut t_144: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_145: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut t_146: Big = Big::default();
let mut t_147: u64 = 0u64;
let mut t_148: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_149: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut t_150: u64 = 0u64;
let mut t_151: Big = Big::default();
let mut t_152: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut t_153: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_154: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut t_155: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_156: Tstd_Tuple2_b6dfa422 = Tstd_Tuple2_b6dfa422::__nm_zero();
let mut t_157: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut t_158: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_159: Tstd_Tuple2_b6dfa422 = Tstd_Tuple2_b6dfa422::__nm_zero();
let mut t_160: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_161: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_162: u64 = 0u64;
let mut t_163: u8 = 0u8;
let mut t_164: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut t_165: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut t_166: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut t_167: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_168: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut t_169: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_170: Tstd_Tuple2_b6dfa422 = Tstd_Tuple2_b6dfa422::__nm_zero();
let mut t_171: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_172: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_173: u64 = 0u64;
let mut t_174: u8 = 0u8;
let mut t_175: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_176: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_177: u64 = 0u64;
let mut t_178: u8 = 0u8;
let mut t_179: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_180: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_181: u64 = 0u64;
let mut t_182: u8 = 0u8;
let mut t_183: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_184: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_185: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_186: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_187: u64 = 0u64;
let mut t_188: Big = Big::default();
let mut t_189: Arc<str> = Arc::<str>::from("");
let mut t_190: Arc<str> = Arc::<str>::from("");
let mut t_191: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_192: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_193: Tstd_Tuple2_b507a8db = Tstd_Tuple2_b507a8db::__nm_zero();
let mut r_194: Tstd_Tuple2_b507a8db = Tstd_Tuple2_b507a8db::__nm_zero();
let mut r_195: Tstd_Tuple2_b507a8db = Tstd_Tuple2_b507a8db::__nm_zero();
let mut t_196: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_197: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_198: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_199: u64 = 0u64;
let mut t_200: Tstd_Tuple2_96f9e85c = Tstd_Tuple2_96f9e85c::__nm_zero();
let mut t_201: i64 = 0i64;
let mut t_202: Arc<str> = Arc::<str>::from("");
let mut t_203: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_204: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut t_205: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_206: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_207: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut t_208: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
t_0 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(a0, 20u64);
t_1 = t_0.f_0.clone();
t_2 = (((t_1) == (0u64)) as u8);
if (t_2) != 0 {
r_10 = 3u64;
} else {
t_3 = t_0.f_0.clone();
t_4 = (((t_3) < (1u64)) as u8);
t_5 = ((t_4) ^ (1u8));
t_6 = t_0.f_0.clone();
t_7 = (((t_6) < (4u64)) as u8);
t_8 = ((t_5) & (t_7));
if (t_8) != 0 {
r_9 = 2u64;
} else {
r_9 = 1u64;
}
r_10 = r_9;
}
x_11 = r_10;
x_12 = k_strata_verification_lean_diff_home_of_1aea1bc5(x_11);
t_13 = t_0.f_1.clone();
t_14 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_13, 20u64);
t_15 = t_14.f_0.clone();
t_16 = (((t_15) < (0u64)) as u8);
t_17 = ((t_16) ^ (1u8));
t_18 = t_14.f_0.clone();
t_19 = (((t_18) < (2u64)) as u8);
t_20 = ((t_17) & (t_19));
if (t_20) != 0 {
r_47 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C1) };
} else {
t_21 = t_14.f_0.clone();
t_22 = (((t_21) == (2u64)) as u8);
if (t_22) != 0 {
r_46 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C2) };
} else {
t_23 = t_14.f_0.clone();
t_24 = (((t_23) == (3u64)) as u8);
if (t_24) != 0 {
r_45 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(999u64)) };
} else {
t_25 = t_14.f_0.clone();
t_26 = (((t_25) < (4u64)) as u8);
t_27 = ((t_26) ^ (1u8));
t_28 = t_14.f_0.clone();
t_29 = (((t_28) < (8u64)) as u8);
t_30 = ((t_27) & (t_29));
if (t_30) != 0 {
t_31 = (x_12).wrapping_add(1u64);
r_44 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(t_31)) };
} else {
t_32 = t_14.f_0.clone();
t_33 = (((t_32) < (8u64)) as u8);
t_34 = ((t_33) ^ (1u8));
t_35 = t_14.f_0.clone();
t_36 = (((t_35) < (11u64)) as u8);
t_37 = ((t_34) & (t_36));
if (t_37) != 0 {
t_38 = (x_12).wrapping_add(2u64);
r_43 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(t_38)) };
} else {
t_39 = t_14.f_0.clone();
t_40 = (((t_39) == (11u64)) as u8);
if (t_40) != 0 {
t_41 = (x_12).wrapping_add(3u64);
r_42 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(t_41)) };
} else {
r_42 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(x_12)) };
}
r_43 = r_42;
}
r_44 = r_43;
}
r_45 = r_44;
}
r_46 = r_45;
}
r_47 = r_46;
}
x_48 = r_47;
t_49 = t_14.f_1.clone();
t_50 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_49, 25u64);
t_51 = t_50.f_0.clone();
t_52 = (((t_51) < (0u64)) as u8);
t_53 = ((t_52) ^ (1u8));
t_54 = t_50.f_0.clone();
t_55 = (((t_54) < (4u64)) as u8);
t_56 = ((t_53) & (t_55));
if (t_56) != 0 {
t_57 = Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
t_58 = Tstd_Tuple2_c93ae201 { f_0: Arc::<str>::from("text"), f_1: Arc::<str>::from("text") };
t_59 = { let mut __t = t_57; let __v = t_58; __nm_push("strata.verification.lean_diff.invoke_op", &mut __t, __v); __t };
r_117 = Tstd_Tuple2_7a9f94b3 { f_0: Arc::<str>::from("note"), f_1: t_59 };
} else {
t_60 = t_50.f_0.clone();
t_61 = (((t_60) < (4u64)) as u8);
t_62 = ((t_61) ^ (1u8));
t_63 = t_50.f_0.clone();
t_64 = (((t_63) < (8u64)) as u8);
t_65 = ((t_62) & (t_64));
if (t_65) != 0 {
t_66 = Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
t_67 = Tstd_Tuple2_c93ae201 { f_0: Arc::<str>::from("text"), f_1: Arc::<str>::from("text") };
t_68 = { let mut __t = t_66; let __v = t_67; __nm_push("strata.verification.lean_diff.invoke_op", &mut __t, __v); __t };
t_69 = Tstd_Tuple2_c93ae201 { f_0: Arc::<str>::from("count"), f_1: Arc::<str>::from("count") };
t_70 = { let mut __t = t_68; let __v = t_69; __nm_push("strata.verification.lean_diff.invoke_op", &mut __t, __v); __t };
r_116 = Tstd_Tuple2_7a9f94b3 { f_0: Arc::<str>::from("note_count"), f_1: t_70 };
} else {
t_71 = t_50.f_0.clone();
t_72 = (((t_71) < (8u64)) as u8);
t_73 = ((t_72) ^ (1u8));
t_74 = t_50.f_0.clone();
t_75 = (((t_74) < (12u64)) as u8);
t_76 = ((t_73) & (t_75));
if (t_76) != 0 {
t_77 = Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
t_78 = Tstd_Tuple2_c93ae201 { f_0: Arc::<str>::from("item"), f_1: Arc::<str>::from("item") };
t_79 = { let mut __t = t_77; let __v = t_78; __nm_push("strata.verification.lean_diff.invoke_op", &mut __t, __v); __t };
t_80 = Tstd_Tuple2_c93ae201 { f_0: Arc::<str>::from("text"), f_1: Arc::<str>::from("text") };
t_81 = { let mut __t = t_79; let __v = t_80; __nm_push("strata.verification.lean_diff.invoke_op", &mut __t, __v); __t };
r_115 = Tstd_Tuple2_7a9f94b3 { f_0: Arc::<str>::from("retag"), f_1: t_81 };
} else {
t_82 = t_50.f_0.clone();
t_83 = (((t_82) < (12u64)) as u8);
t_84 = ((t_83) ^ (1u8));
t_85 = t_50.f_0.clone();
t_86 = (((t_85) < (17u64)) as u8);
t_87 = ((t_84) & (t_86));
if (t_87) != 0 {
t_88 = Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
t_89 = Tstd_Tuple2_c93ae201 { f_0: Arc::<str>::from("item"), f_1: Arc::<str>::from("item") };
t_90 = { let mut __t = t_88; let __v = t_89; __nm_push("strata.verification.lean_diff.invoke_op", &mut __t, __v); __t };
r_114 = Tstd_Tuple2_7a9f94b3 { f_0: Arc::<str>::from("drop"), f_1: t_90 };
} else {
t_91 = t_50.f_0.clone();
t_92 = (((t_91) < (17u64)) as u8);
t_93 = ((t_92) ^ (1u8));
t_94 = t_50.f_0.clone();
t_95 = (((t_94) < (21u64)) as u8);
t_96 = ((t_93) & (t_95));
if (t_96) != 0 {
t_97 = Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
t_98 = Tstd_Tuple2_c93ae201 { f_0: Arc::<str>::from("amt"), f_1: Arc::<str>::from("amt") };
t_99 = { let mut __t = t_97; let __v = t_98; __nm_push("strata.verification.lean_diff.invoke_op", &mut __t, __v); __t };
r_113 = Tstd_Tuple2_7a9f94b3 { f_0: Arc::<str>::from("grant"), f_1: t_99 };
} else {
t_100 = t_50.f_0.clone();
t_101 = (((t_100) < (21u64)) as u8);
t_102 = ((t_101) ^ (1u8));
t_103 = t_50.f_0.clone();
t_104 = (((t_103) < (24u64)) as u8);
t_105 = ((t_102) & (t_104));
if (t_105) != 0 {
t_106 = Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
t_107 = Tstd_Tuple2_c93ae201 { f_0: Arc::<str>::from("text"), f_1: Arc::<str>::from("text") };
t_108 = { let mut __t = t_106; let __v = t_107; __nm_push("strata.verification.lean_diff.invoke_op", &mut __t, __v); __t };
t_109 = Tstd_Tuple2_c93ae201 { f_0: Arc::<str>::from("amt"), f_1: Arc::<str>::from("amt") };
t_110 = { let mut __t = t_108; let __v = t_109; __nm_push("strata.verification.lean_diff.invoke_op", &mut __t, __v); __t };
r_112 = Tstd_Tuple2_7a9f94b3 { f_0: Arc::<str>::from("note_grant"), f_1: t_110 };
} else {
t_111 = Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
r_112 = Tstd_Tuple2_7a9f94b3 { f_0: Arc::<str>::from("nope"), f_1: t_111 };
}
r_113 = r_112;
}
r_114 = r_113;
}
r_115 = r_114;
}
r_116 = r_115;
}
r_117 = r_116;
}
t_118 = r_117.f_1.clone();
t_119 = Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
t_120 = t_50.f_1.clone();
t_121 = Tstd_Tuple2_b6dfa422 { f_0: t_119, f_1: t_120 };
t_122 = t_121;
t_124 = 0u64;
t_125 = (t_118.len() as u64);
'l_L_126: loop {
__nm_tick("strata.verification.lean_diff.invoke_op");
if ((((t_124) >= (t_125)) as u8)) != 0 {
break 'l_L_126;
} else {
}
t_123 = t_118[__nm_ix(t_124)].clone();
t_127 = t_122.f_1.clone();
t_128 = t_123.f_1.clone();
t_129 = k_strata_verification_lean_diff_invoke_val_10654ced_u(t_127, t_128);
t_130 = t_122.f_0.clone();
t_131 = t_123.f_0.clone();
t_132 = t_129.f_0.clone();
t_133 = Tstd_Tuple2_c93ae201 { f_0: t_131, f_1: t_132 };
t_134 = { let mut __t = t_130; let __v = t_133; __nm_push("strata.verification.lean_diff.invoke_op", &mut __t, __v); __t };
t_135 = t_129.f_1.clone();
t_122 = Tstd_Tuple2_b6dfa422 { f_0: t_134, f_1: t_135 };
t_124 = (t_124).wrapping_add(1u64);
}
t_136 = Big::S(0i64);
t_137 = t_122.f_0.clone();
t_138 = __nm_bofu((((t_137.len() as u64)) as u128));
t_139 = __nm_blt(t_136, t_138);
if (t_139) != 0 {
t_140 = t_122.f_1.clone();
t_141 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_140, 12u64);
t_142 = t_141.f_0.clone();
t_143 = (((t_142) == (0u64)) as u8);
if (t_143) != 0 {
t_144 = t_141.f_1.clone();
t_145 = t_122.f_0.clone();
t_146 = __nm_bofu((((t_145.len() as u64)) as u128));
if (((__nm_blt(t_146.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_146.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.invoke_op", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_147 = ((__nm_btos(t_146)) as u64);
t_148 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_144, t_147);
t_149 = t_122.f_0.clone();
t_150 = t_148.f_0.clone();
t_151 = __nm_bofu(((t_150) as u128));
t_152 = k_std_array_remove_at_2c9abf04_u(t_149, t_151);
t_153 = t_148.f_1.clone();
r_156 = Tstd_Tuple2_b6dfa422 { f_0: t_152, f_1: t_153 };
} else {
t_154 = t_122.f_0.clone();
t_155 = t_141.f_1.clone();
r_156 = Tstd_Tuple2_b6dfa422 { f_0: t_154, f_1: t_155 };
}
r_159 = r_156;
} else {
t_157 = t_122.f_0.clone();
t_158 = t_122.f_1.clone();
r_159 = Tstd_Tuple2_b6dfa422 { f_0: t_157, f_1: t_158 };
}
t_160 = r_159.f_1.clone();
t_161 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_160, 12u64);
t_162 = t_161.f_0.clone();
t_163 = (((t_162) == (0u64)) as u8);
if (t_163) != 0 {
t_164 = r_159.f_0.clone();
t_165 = Tstd_Tuple2_c93ae201 { f_0: Arc::<str>::from("extra"), f_1: Arc::<str>::from("i:1") };
t_166 = { let mut __t = t_164; let __v = t_165; __nm_push("strata.verification.lean_diff.invoke_op", &mut __t, __v); __t };
t_167 = t_161.f_1.clone();
r_170 = Tstd_Tuple2_b6dfa422 { f_0: t_166, f_1: t_167 };
} else {
t_168 = r_159.f_0.clone();
t_169 = t_161.f_1.clone();
r_170 = Tstd_Tuple2_b6dfa422 { f_0: t_168, f_1: t_169 };
}
t_171 = r_170.f_1.clone();
t_172 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_171, 24u64);
t_173 = t_172.f_0.clone();
t_174 = (((t_173) == (0u64)) as u8);
if (t_174) != 0 {
t_175 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_176 = t_172.f_1.clone();
r_195 = Tstd_Tuple2_b507a8db { f_0: t_175, f_1: t_176 };
} else {
t_177 = t_172.f_0.clone();
t_178 = (((t_177) == (1u64)) as u8);
if (t_178) != 0 {
t_179 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("bad"))) };
t_180 = t_172.f_1.clone();
r_194 = Tstd_Tuple2_b507a8db { f_0: t_179, f_1: t_180 };
} else {
t_181 = t_172.f_0.clone();
t_182 = (((t_181) == (2u64)) as u8);
if (t_182) != 0 {
t_183 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from(""))) };
t_184 = t_172.f_1.clone();
r_193 = Tstd_Tuple2_b507a8db { f_0: t_183, f_1: t_184 };
} else {
t_185 = t_172.f_1.clone();
t_186 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_185, 6u64);
t_187 = t_186.f_0.clone();
t_188 = __nm_bofu(((t_187) as u128));
t_189 = __nm_bdec(t_188);
t_190 = __nm_cat(&*(Arc::<str>::from("k")), &*(t_189));
t_191 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_190)) };
t_192 = t_186.f_1.clone();
r_193 = Tstd_Tuple2_b507a8db { f_0: t_191, f_1: t_192 };
}
r_194 = r_193;
}
r_195 = r_194;
}
t_196 = r_195.f_1.clone();
t_197 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_196, 12u64);
t_198 = t_197.f_1.clone();
t_199 = t_197.f_0.clone();
t_200 = k_strata_verification_lean_diff_ledger_tim_c17acb1e_u(t_198, t_199);
t_201 = t_200.f_0.clone();
t_202 = r_117.f_0.clone();
t_203 = r_195.f_0.clone();
t_204 = r_170.f_0.clone();
t_205 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C29(t_201, t_202, t_203, t_204)) };
t_206 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_207 = Tstrata_verification_lean_diff_Op { f_0: x_11, f_1: x_48, f_2: 1u64, f_3: t_205, f_4: t_206 };
t_208 = t_200.f_1.clone();
return Tstd_Tuple2_152e8e6e { f_0: t_207, f_1: t_208 };
}

pub fn k_strata_verification_lean_diff_lean_error_1a0d4d8d(mut a0: Arc<str>) -> Tstrata_types_Result_e190b6db {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: u64 = 0u64;
let mut x_7: Arc<str> = Arc::<str>::from("");
let mut x_8: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_10: Tstd_Tuple2_c0727e14 = Tstd_Tuple2_c0727e14::__nm_zero();
let mut t_11: Tstd_Tuple2_c0727e14 = Tstd_Tuple2_c0727e14::__nm_zero();
let mut t_12: u32 = 0u32;
let mut t_13: u64 = 0u64;
let mut t_14: u64 = 0u64;
let mut t_16: u8 = 0u8;
let mut t_17: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut x_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: u8 = 0u8;
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: u8 = 0u8;
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut t_29: u64 = 0u64;
let mut r_30: Arc<str> = Arc::<str>::from("");
let mut r_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_33: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_36: Big = Big::default();
let mut t_37: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut r_40: Tstd_Tuple2_c0727e14 = Tstd_Tuple2_c0727e14::__nm_zero();
let mut x_41: Tstd_Tuple2_c0727e14 = Tstd_Tuple2_c0727e14::__nm_zero();
let mut t_42: Big = Big::default();
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Big = Big::default();
let mut t_45: u8 = 0u8;
let mut t_46: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut r_48: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_49: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_50: Big = Big::default();
let mut t_51: Big = Big::default();
let mut t_52: Big = Big::default();
let mut t_53: Big = Big::default();
let mut t_54: Big = Big::default();
let mut t_55: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_56: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_57: Tstd_Tuple2_4ba84d2b = Tstd_Tuple2_4ba84d2b::__nm_zero();
let mut t_58: Tstd_Tuple2_4ba84d2b = Tstd_Tuple2_4ba84d2b::__nm_zero();
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: u64 = 0u64;
let mut t_61: u64 = 0u64;
let mut t_63: u8 = 0u8;
let mut t_64: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_65: Tstd_Tuple2_df812b3d = Tstd_Tuple2_df812b3d::__nm_zero();
let mut t_66: Tstd_Tuple2_df812b3d = Tstd_Tuple2_df812b3d::__nm_zero();
let mut t_67: u32 = 0u32;
let mut t_68: u64 = 0u64;
let mut t_69: u64 = 0u64;
let mut t_71: u8 = 0u8;
let mut t_72: u8 = 0u8;
let mut t_73: u8 = 0u8;
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_77: Big = Big::default();
let mut t_78: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut r_81: Tstd_Tuple2_df812b3d = Tstd_Tuple2_df812b3d::__nm_zero();
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: u8 = 0u8;
let mut t_84: u8 = 0u8;
let mut x_85: Big = Big::default();
let mut t_86: Big = Big::default();
let mut t_87: u8 = 0u8;
let mut t_88: Big = Big::default();
let mut t_89: Big = Big::default();
let mut t_90: u64 = 0u64;
let mut t_91: Arc<str> = Arc::<str>::from("");
let mut t_92: Big = Big::default();
let mut t_93: Big = Big::default();
let mut t_94: Big = Big::default();
let mut t_95: Big = Big::default();
let mut t_96: Big = Big::default();
let mut t_97: Big = Big::default();
let mut t_98: Big = Big::default();
let mut t_99: u64 = 0u64;
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut t_101: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut r_102: Tstd_Option_28373926 = Tstd_Option_28373926::__nm_zero();
let mut v_103: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut t_104: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_105: Arc<str> = Arc::<str>::from("");
let mut t_106: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_107: Tstd_Tuple2_df812b3d = Tstd_Tuple2_df812b3d::__nm_zero();
let mut t_108: Tstd_Tuple2_df812b3d = Tstd_Tuple2_df812b3d::__nm_zero();
let mut t_109: u32 = 0u32;
let mut t_110: u64 = 0u64;
let mut t_111: u64 = 0u64;
let mut t_113: u8 = 0u8;
let mut t_114: u8 = 0u8;
let mut t_115: u8 = 0u8;
let mut t_116: Arc<str> = Arc::<str>::from("");
let mut t_117: Arc<str> = Arc::<str>::from("");
let mut t_118: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_119: Big = Big::default();
let mut t_120: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_121: Arc<str> = Arc::<str>::from("");
let mut t_122: Arc<str> = Arc::<str>::from("");
let mut r_123: Tstd_Tuple2_df812b3d = Tstd_Tuple2_df812b3d::__nm_zero();
let mut t_124: Arc<str> = Arc::<str>::from("");
let mut t_125: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_126: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut t_127: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut t_128: u32 = 0u32;
let mut t_129: u64 = 0u64;
let mut t_130: u64 = 0u64;
let mut t_132: u8 = 0u8;
let mut t_133: Arc<str> = Arc::<str>::from("");
let mut t_134: Arc<str> = Arc::<str>::from("");
let mut t_135: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_136: Big = Big::default();
let mut t_137: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_138: Arc<str> = Arc::<str>::from("");
let mut t_139: Arc<str> = Arc::<str>::from("");
let mut t_140: Arc<str> = Arc::<str>::from("");
let mut t_141: Arc<str> = Arc::<str>::from("");
let mut t_142: Arc<str> = Arc::<str>::from("");
let mut t_143: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_144: Big = Big::default();
let mut t_145: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_146: Arc<str> = Arc::<str>::from("");
let mut t_147: Arc<str> = Arc::<str>::from("");
let mut r_148: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut t_149: Arc<str> = Arc::<str>::from("");
let mut t_150: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_151: Tstd_Tuple2_df812b3d = Tstd_Tuple2_df812b3d::__nm_zero();
let mut t_152: Tstd_Tuple2_df812b3d = Tstd_Tuple2_df812b3d::__nm_zero();
let mut t_153: u32 = 0u32;
let mut t_154: u64 = 0u64;
let mut t_155: u64 = 0u64;
let mut t_157: u8 = 0u8;
let mut t_158: u8 = 0u8;
let mut t_159: u8 = 0u8;
let mut t_160: Arc<str> = Arc::<str>::from("");
let mut t_161: Arc<str> = Arc::<str>::from("");
let mut t_162: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_163: Big = Big::default();
let mut t_164: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_165: Arc<str> = Arc::<str>::from("");
let mut t_166: Arc<str> = Arc::<str>::from("");
let mut r_167: Tstd_Tuple2_df812b3d = Tstd_Tuple2_df812b3d::__nm_zero();
let mut t_168: Arc<str> = Arc::<str>::from("");
let mut t_169: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_170: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut t_171: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut t_172: u32 = 0u32;
let mut t_173: u64 = 0u64;
let mut t_174: u64 = 0u64;
let mut t_176: u8 = 0u8;
let mut t_177: Arc<str> = Arc::<str>::from("");
let mut t_178: Arc<str> = Arc::<str>::from("");
let mut t_179: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_180: Big = Big::default();
let mut t_181: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_182: Arc<str> = Arc::<str>::from("");
let mut t_183: Arc<str> = Arc::<str>::from("");
let mut t_184: Arc<str> = Arc::<str>::from("");
let mut t_185: Arc<str> = Arc::<str>::from("");
let mut t_186: Arc<str> = Arc::<str>::from("");
let mut t_187: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_188: Big = Big::default();
let mut t_189: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_190: Arc<str> = Arc::<str>::from("");
let mut t_191: Arc<str> = Arc::<str>::from("");
let mut r_192: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut t_193: Arc<str> = Arc::<str>::from("");
let mut r_194: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_195: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_196: Tstd_Tuple2_4ba84d2b = Tstd_Tuple2_4ba84d2b::__nm_zero();
let mut x_197: Tstd_Tuple2_4ba84d2b = Tstd_Tuple2_4ba84d2b::__nm_zero();
let mut t_198: Big = Big::default();
let mut t_199: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_200: Big = Big::default();
let mut t_201: u8 = 0u8;
let mut t_202: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_203: Tstrata_types_Result_e190b6db = Tstrata_types_Result_e190b6db::__nm_zero();
let mut r_204: Tstrata_types_Result_e190b6db = Tstrata_types_Result_e190b6db::__nm_zero();
x_0 = k_std_str_find_f01bda8b_u(a0.clone(), Arc::<str>::from("def showErr"));
t_1 = Big::S(0i64);
t_2 = __nm_blt(x_0.clone(), t_1);
if (t_2) != 0 {
r_204 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(Arc::<str>::from("Main.lean has no showErr"))) };
} else {
t_3 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
t_4 = __nm_bsub(t_3, x_0.clone());
t_5 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), x_0.clone())) | (__nm_blt(__nm_bsub(t_5.clone(), x_0.clone()), t_4.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_error_names", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_6 = (((__nm_btos(x_0.clone())) as u64)).wrapping_add(((__nm_btos(t_4.clone())) as u64));
if ((((((__nm_sbound(&*(a0.clone()), ((__nm_btos(x_0.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(a0.clone()), t_6)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_error_names", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
x_7 = __nm_sslice(&*(a0), ((__nm_btos(x_0)) as u64), ((__nm_btos(t_4)) as u64));
x_8 = k_std_str_chars_34ebed42(x_7);
t_9 = Arc::new(Vec::<Arc<str>>::new());
t_10 = Tstd_Tuple2_c0727e14 { f_0: t_9, f_1: Arc::<str>::from("") };
t_11 = t_10;
t_13 = 0u64;
t_14 = (x_8.len() as u64);
'l_L_15: loop {
__nm_tick("strata.verification.lean_diff.lean_error_names");
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
t_12 = x_8[__nm_ix(t_13)].clone();
t_16 = (((t_12) == (10u32)) as u8);
if (t_16) != 0 {
t_17 = t_11.f_0.clone();
t_18 = t_11.f_1.clone();
x_19 = __nm_bofu(((__nm_sblen(&*(t_18))) as u128));
t_20 = Big::S(0i64);
t_21 = __nm_blt(t_20, x_19.clone());
if (t_21) != 0 {
t_22 = t_11.f_1.clone();
t_23 = k_std_str_ends_with_8b272ed6_u(t_22, Arc::<str>::from("\u{d}"));
if (t_23) != 0 {
t_24 = t_11.f_1.clone();
t_25 = Big::S(0i64);
t_26 = Big::S(1i64);
t_27 = __nm_bsub(x_19, t_26);
t_28 = __nm_bofu(((__nm_sblen(&*(t_24.clone()))) as u128));
if (((__nm_blt(t_25.clone(), Big::S(0i64))) | (((__nm_blt(t_27.clone(), Big::S(0i64))) | (((__nm_blt(t_28.clone(), t_25.clone())) | (__nm_blt(__nm_bsub(t_28.clone(), t_25.clone()), t_27.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_error_names", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_29 = (((__nm_btos(t_25.clone())) as u64)).wrapping_add(((__nm_btos(t_27.clone())) as u64));
if ((((((__nm_sbound(&*(t_24.clone()), ((__nm_btos(t_25.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_24.clone()), t_29)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_error_names", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
r_30 = __nm_sslice(&*(t_24), ((__nm_btos(t_25)) as u64), ((__nm_btos(t_27)) as u64));
} else {
r_30 = t_11.f_1.clone();
}
r_31 = r_30;
} else {
r_31 = t_11.f_1.clone();
}
t_32 = { let mut __t = t_17; let __v = r_31; __nm_push("strata.verification.lean_diff.lean_error_names", &mut __t, __v); __t };
r_40 = Tstd_Tuple2_c0727e14 { f_0: t_32, f_1: Arc::<str>::from("") };
} else {
t_33 = t_11.f_0.clone();
t_34 = t_11.f_1.clone();
t_35 = Arc::new(Vec::<Big>::new());
t_36 = k_std_char_code_b1b749bb(t_12);
t_37 = { let mut __t = t_35; let __v = t_36; __nm_push("strata.verification.lean_diff.lean_error_names", &mut __t, __v); __t };
t_38 = k_std_unicode_encode_7dd1ca56(t_37);
t_39 = __nm_cat(&*(t_34), &*(t_38));
r_40 = Tstd_Tuple2_c0727e14 { f_0: t_33, f_1: t_39 };
}
t_11 = r_40;
t_13 = (t_13).wrapping_add(1u64);
}
x_41 = t_11;
t_42 = Big::S(0i64);
t_43 = x_41.f_1.clone();
t_44 = __nm_bofu(((__nm_sblen(&*(t_43))) as u128));
t_45 = __nm_blt(t_42, t_44);
if (t_45) != 0 {
t_46 = x_41.f_0.clone();
t_47 = x_41.f_1.clone();
r_48 = { let mut __t = t_46; let __v = t_47; __nm_push("strata.verification.lean_diff.lean_error_names", &mut __t, __v); __t };
} else {
r_48 = x_41.f_0.clone();
}
x_49 = r_48;
x_50 = __nm_bofu((((x_49.len() as u64)) as u128));
t_51 = Big::S(1i64);
t_52 = Big::S(1i64);
t_53 = __nm_bsub(x_50, t_52);
t_54 = __nm_bofu((((x_49.len() as u64)) as u128));
if (((__nm_blt(t_51.clone(), Big::S(0i64))) | (((__nm_blt(t_53.clone(), Big::S(0i64))) | (((__nm_blt(t_54.clone(), t_51.clone())) | (__nm_blt(__nm_bsub(t_54.clone(), t_51.clone()), t_53.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_error_names", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_55 = __nm_arr_slice("strata.verification.lean_diff.lean_error_names", x_49, ((__nm_btos(t_51)) as u64), ((__nm_btos(t_53)) as u64));
t_56 = Arc::new(Vec::<Arc<str>>::new());
t_57 = Tstd_Tuple2_4ba84d2b { f_0: 1u8, f_1: t_56 };
t_58 = t_57;
t_60 = 0u64;
t_61 = (t_55.len() as u64);
'l_L_62: loop {
__nm_tick("strata.verification.lean_diff.lean_error_names");
if ((((t_60) >= (t_61)) as u8)) != 0 {
break 'l_L_62;
} else {
}
t_59 = t_55[__nm_ix(t_60)].clone();
t_63 = t_58.f_0.clone();
t_64 = k_std_str_chars_34ebed42(t_59.clone());
t_65 = Tstd_Tuple2_df812b3d { f_0: Arc::<str>::from(""), f_1: 1u8 };
t_66 = t_65;
t_68 = 0u64;
t_69 = (t_64.len() as u64);
'l_L_70: loop {
__nm_tick("strata.verification.lean_diff.lean_error_names");
if ((((t_68) >= (t_69)) as u8)) != 0 {
break 'l_L_70;
} else {
}
t_67 = t_64[__nm_ix(t_68)].clone();
t_71 = t_66.f_1.clone();
t_72 = k_std_char_is_whitespace_b1bb973e(t_67);
t_73 = ((t_71) & (t_72));
if (t_73) != 0 {
t_74 = t_66.f_0.clone();
r_81 = Tstd_Tuple2_df812b3d { f_0: t_74, f_1: 1u8 };
} else {
t_75 = t_66.f_0.clone();
t_76 = Arc::new(Vec::<Big>::new());
t_77 = k_std_char_code_b1b749bb(t_67);
t_78 = { let mut __t = t_76; let __v = t_77; __nm_push("strata.verification.lean_diff.lean_error_names", &mut __t, __v); __t };
t_79 = k_std_unicode_encode_7dd1ca56(t_78);
t_80 = __nm_cat(&*(t_75), &*(t_79));
r_81 = Tstd_Tuple2_df812b3d { f_0: t_80, f_1: 0u8 };
}
t_66 = r_81;
t_68 = (t_68).wrapping_add(1u64);
}
t_82 = t_66.f_0.clone();
t_83 = k_std_str_starts_with_27c40306_u(t_82, Arc::<str>::from("|"));
t_84 = ((t_63) & (t_83));
if (t_84) != 0 {
x_85 = k_std_str_find_f01bda8b_u(t_59.clone(), Arc::<str>::from("=>"));
t_86 = Big::S(0i64);
t_87 = __nm_blt(x_85.clone(), t_86);
if (t_87) != 0 {
r_102 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
} else {
t_88 = Big::S(0i64);
t_89 = __nm_bofu(((__nm_sblen(&*(t_59.clone()))) as u128));
if (((__nm_blt(t_88.clone(), Big::S(0i64))) | (((__nm_blt(x_85.clone(), Big::S(0i64))) | (((__nm_blt(t_89.clone(), t_88.clone())) | (__nm_blt(__nm_bsub(t_89.clone(), t_88.clone()), x_85.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_error_names", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_90 = (((__nm_btos(t_88.clone())) as u64)).wrapping_add(((__nm_btos(x_85.clone())) as u64));
if ((((((__nm_sbound(&*(t_59.clone()), ((__nm_btos(t_88.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_59.clone()), t_90)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_error_names", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_91 = __nm_sslice(&*(t_59.clone()), ((__nm_btos(t_88)) as u64), ((__nm_btos(x_85.clone())) as u64));
t_92 = Big::S(2i64);
t_93 = __nm_badd(x_85.clone(), t_92);
t_94 = __nm_bofu(((__nm_sblen(&*(t_59.clone()))) as u128));
t_95 = Big::S(2i64);
t_96 = __nm_badd(x_85, t_95);
t_97 = __nm_bsub(t_94, t_96);
t_98 = __nm_bofu(((__nm_sblen(&*(t_59.clone()))) as u128));
if (((__nm_blt(t_93.clone(), Big::S(0i64))) | (((__nm_blt(t_97.clone(), Big::S(0i64))) | (((__nm_blt(t_98.clone(), t_93.clone())) | (__nm_blt(__nm_bsub(t_98.clone(), t_93.clone()), t_97.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_error_names", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_99 = (((__nm_btos(t_93.clone())) as u64)).wrapping_add(((__nm_btos(t_97.clone())) as u64));
if ((((((__nm_sbound(&*(t_59.clone()), ((__nm_btos(t_93.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_59.clone()), t_99)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_error_names", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_100 = __nm_sslice(&*(t_59), ((__nm_btos(t_93)) as u64), ((__nm_btos(t_97)) as u64));
t_101 = Tstd_Tuple2_c93ae201 { f_0: t_91, f_1: t_100 };
r_102 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_101)) };
}
{ let __nm_s = r_102;
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_194 = t_58.f_1.clone();
}
__nm_Tstd_Option_28373926::C1(__f0) => {
v_103 = __f0.clone();
t_104 = t_58.f_1.clone();
t_105 = v_103.f_1.clone();
t_106 = k_std_str_chars_34ebed42(t_105);
t_107 = Tstd_Tuple2_df812b3d { f_0: Arc::<str>::from(""), f_1: 1u8 };
t_108 = t_107;
t_110 = 0u64;
t_111 = (t_106.len() as u64);
'l_L_112: loop {
__nm_tick("strata.verification.lean_diff.lean_error_names");
if ((((t_110) >= (t_111)) as u8)) != 0 {
break 'l_L_112;
} else {
}
t_109 = t_106[__nm_ix(t_110)].clone();
t_113 = t_108.f_1.clone();
t_114 = k_std_char_is_whitespace_b1bb973e(t_109);
t_115 = ((t_113) & (t_114));
if (t_115) != 0 {
t_116 = t_108.f_0.clone();
r_123 = Tstd_Tuple2_df812b3d { f_0: t_116, f_1: 1u8 };
} else {
t_117 = t_108.f_0.clone();
t_118 = Arc::new(Vec::<Big>::new());
t_119 = k_std_char_code_b1b749bb(t_109);
t_120 = { let mut __t = t_118; let __v = t_119; __nm_push("strata.verification.lean_diff.lean_error_names", &mut __t, __v); __t };
t_121 = k_std_unicode_encode_7dd1ca56(t_120);
t_122 = __nm_cat(&*(t_117), &*(t_121));
r_123 = Tstd_Tuple2_df812b3d { f_0: t_122, f_1: 0u8 };
}
t_108 = r_123;
t_110 = (t_110).wrapping_add(1u64);
}
t_124 = t_108.f_0.clone();
t_125 = k_std_str_chars_34ebed42(t_124);
t_126 = Tstd_Tuple2_c93ae201 { f_0: Arc::<str>::from(""), f_1: Arc::<str>::from("") };
t_127 = t_126;
t_129 = 0u64;
t_130 = (t_125.len() as u64);
'l_L_131: loop {
__nm_tick("strata.verification.lean_diff.lean_error_names");
if ((((t_129) >= (t_130)) as u8)) != 0 {
break 'l_L_131;
} else {
}
t_128 = t_125[__nm_ix(t_129)].clone();
t_132 = k_std_char_is_whitespace_b1bb973e(t_128);
if (t_132) != 0 {
t_133 = t_127.f_0.clone();
t_134 = t_127.f_1.clone();
t_135 = Arc::new(Vec::<Big>::new());
t_136 = k_std_char_code_b1b749bb(t_128);
t_137 = { let mut __t = t_135; let __v = t_136; __nm_push("strata.verification.lean_diff.lean_error_names", &mut __t, __v); __t };
t_138 = k_std_unicode_encode_7dd1ca56(t_137);
t_139 = __nm_cat(&*(t_134), &*(t_138));
r_148 = Tstd_Tuple2_c93ae201 { f_0: t_133, f_1: t_139 };
} else {
t_140 = t_127.f_0.clone();
t_141 = t_127.f_1.clone();
t_142 = __nm_cat(&*(t_140), &*(t_141));
t_143 = Arc::new(Vec::<Big>::new());
t_144 = k_std_char_code_b1b749bb(t_128);
t_145 = { let mut __t = t_143; let __v = t_144; __nm_push("strata.verification.lean_diff.lean_error_names", &mut __t, __v); __t };
t_146 = k_std_unicode_encode_7dd1ca56(t_145);
t_147 = __nm_cat(&*(t_142), &*(t_146));
r_148 = Tstd_Tuple2_c93ae201 { f_0: t_147, f_1: Arc::<str>::from("") };
}
t_127 = r_148;
t_129 = (t_129).wrapping_add(1u64);
}
t_149 = t_127.f_0.clone();
t_150 = k_std_str_chars_34ebed42(t_149);
t_151 = Tstd_Tuple2_df812b3d { f_0: Arc::<str>::from(""), f_1: 1u8 };
t_152 = t_151;
t_154 = 0u64;
t_155 = (t_150.len() as u64);
'l_L_156: loop {
__nm_tick("strata.verification.lean_diff.lean_error_names");
if ((((t_154) >= (t_155)) as u8)) != 0 {
break 'l_L_156;
} else {
}
t_153 = t_150[__nm_ix(t_154)].clone();
t_157 = t_152.f_1.clone();
t_158 = (((t_153) == (34u32)) as u8);
t_159 = ((t_157) & (t_158));
if (t_159) != 0 {
t_160 = t_152.f_0.clone();
r_167 = Tstd_Tuple2_df812b3d { f_0: t_160, f_1: 1u8 };
} else {
t_161 = t_152.f_0.clone();
t_162 = Arc::new(Vec::<Big>::new());
t_163 = k_std_char_code_b1b749bb(t_153);
t_164 = { let mut __t = t_162; let __v = t_163; __nm_push("strata.verification.lean_diff.lean_error_names", &mut __t, __v); __t };
t_165 = k_std_unicode_encode_7dd1ca56(t_164);
t_166 = __nm_cat(&*(t_161), &*(t_165));
r_167 = Tstd_Tuple2_df812b3d { f_0: t_166, f_1: 0u8 };
}
t_152 = r_167;
t_154 = (t_154).wrapping_add(1u64);
}
t_168 = t_152.f_0.clone();
t_169 = k_std_str_chars_34ebed42(t_168);
t_170 = Tstd_Tuple2_c93ae201 { f_0: Arc::<str>::from(""), f_1: Arc::<str>::from("") };
t_171 = t_170;
t_173 = 0u64;
t_174 = (t_169.len() as u64);
'l_L_175: loop {
__nm_tick("strata.verification.lean_diff.lean_error_names");
if ((((t_173) >= (t_174)) as u8)) != 0 {
break 'l_L_175;
} else {
}
t_172 = t_169[__nm_ix(t_173)].clone();
t_176 = (((t_172) == (34u32)) as u8);
if (t_176) != 0 {
t_177 = t_171.f_0.clone();
t_178 = t_171.f_1.clone();
t_179 = Arc::new(Vec::<Big>::new());
t_180 = k_std_char_code_b1b749bb(t_172);
t_181 = { let mut __t = t_179; let __v = t_180; __nm_push("strata.verification.lean_diff.lean_error_names", &mut __t, __v); __t };
t_182 = k_std_unicode_encode_7dd1ca56(t_181);
t_183 = __nm_cat(&*(t_178), &*(t_182));
r_192 = Tstd_Tuple2_c93ae201 { f_0: t_177, f_1: t_183 };
} else {
t_184 = t_171.f_0.clone();
t_185 = t_171.f_1.clone();
t_186 = __nm_cat(&*(t_184), &*(t_185));
t_187 = Arc::new(Vec::<Big>::new());
t_188 = k_std_char_code_b1b749bb(t_172);
t_189 = { let mut __t = t_187; let __v = t_188; __nm_push("strata.verification.lean_diff.lean_error_names", &mut __t, __v); __t };
t_190 = k_std_unicode_encode_7dd1ca56(t_189);
t_191 = __nm_cat(&*(t_186), &*(t_190));
r_192 = Tstd_Tuple2_c93ae201 { f_0: t_191, f_1: Arc::<str>::from("") };
}
t_171 = r_192;
t_173 = (t_173).wrapping_add(1u64);
}
t_193 = t_171.f_0.clone();
r_194 = { let mut __t = t_104; let __v = t_193; __nm_push("strata.verification.lean_diff.lean_error_names", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_196 = Tstd_Tuple2_4ba84d2b { f_0: 1u8, f_1: r_194 };
} else {
t_195 = t_58.f_1.clone();
r_196 = Tstd_Tuple2_4ba84d2b { f_0: 0u8, f_1: t_195 };
}
t_58 = r_196;
t_60 = (t_60).wrapping_add(1u64);
}
x_197 = t_58;
t_198 = Big::S(0i64);
t_199 = x_197.f_1.clone();
t_200 = __nm_bofu((((t_199.len() as u64)) as u128));
t_201 = __nm_blt(t_198, t_200);
if (t_201) != 0 {
t_202 = x_197.f_1.clone();
r_203 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C0(t_202)) };
} else {
r_203 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(Arc::<str>::from("no error names found in showErr"))) };
}
r_204 = r_203;
}
return r_204;
}

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4(mut a0: Arc<str>) -> Tstrata_types_Result_e190b6db {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: u64 = 0u64;
let mut x_7: Arc<str> = Arc::<str>::from("");
let mut x_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: u8 = 0u8;
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: u64 = 0u64;
let mut x_15: Arc<str> = Arc::<str>::from("");
let mut x_16: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_17: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_18: Tstd_Tuple2_c0727e14 = Tstd_Tuple2_c0727e14::__nm_zero();
let mut t_19: Tstd_Tuple2_c0727e14 = Tstd_Tuple2_c0727e14::__nm_zero();
let mut t_20: u32 = 0u32;
let mut t_21: u64 = 0u64;
let mut t_22: u64 = 0u64;
let mut t_24: u8 = 0u8;
let mut t_25: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut x_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut t_29: u8 = 0u8;
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: u8 = 0u8;
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut t_36: Big = Big::default();
let mut t_37: u64 = 0u64;
let mut r_38: Arc<str> = Arc::<str>::from("");
let mut r_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_41: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_44: Big = Big::default();
let mut t_45: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut r_48: Tstd_Tuple2_c0727e14 = Tstd_Tuple2_c0727e14::__nm_zero();
let mut x_49: Tstd_Tuple2_c0727e14 = Tstd_Tuple2_c0727e14::__nm_zero();
let mut t_50: Big = Big::default();
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Big = Big::default();
let mut t_53: u8 = 0u8;
let mut t_54: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut r_56: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_57: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_58: Big = Big::default();
let mut t_59: Big = Big::default();
let mut t_60: Big = Big::default();
let mut t_61: Big = Big::default();
let mut t_62: Big = Big::default();
let mut t_63: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_64: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_65: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_66: Tstd_Tuple3_d1261013 = Tstd_Tuple3_d1261013::__nm_zero();
let mut t_67: Tstd_Tuple3_d1261013 = Tstd_Tuple3_d1261013::__nm_zero();
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: u64 = 0u64;
let mut t_70: u64 = 0u64;
let mut t_72: u8 = 0u8;
let mut t_73: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_74: Arc<str> = Arc::<str>::from("");
let mut r_75: u8 = 0u8;
let mut t_76: u8 = 0u8;
let mut t_77: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_78: u8 = 0u8;
let mut t_79: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_80: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_81: Tstd_Tuple2_df812b3d = Tstd_Tuple2_df812b3d::__nm_zero();
let mut t_82: Tstd_Tuple2_df812b3d = Tstd_Tuple2_df812b3d::__nm_zero();
let mut t_83: u32 = 0u32;
let mut t_84: u64 = 0u64;
let mut t_85: u64 = 0u64;
let mut t_87: u8 = 0u8;
let mut t_88: u8 = 0u8;
let mut t_89: u8 = 0u8;
let mut t_90: Arc<str> = Arc::<str>::from("");
let mut t_91: Arc<str> = Arc::<str>::from("");
let mut t_92: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_93: Big = Big::default();
let mut t_94: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_95: Arc<str> = Arc::<str>::from("");
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut r_97: Tstd_Tuple2_df812b3d = Tstd_Tuple2_df812b3d::__nm_zero();
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_100: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut t_101: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut t_102: u32 = 0u32;
let mut t_103: u64 = 0u64;
let mut t_104: u64 = 0u64;
let mut t_106: u8 = 0u8;
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Arc<str> = Arc::<str>::from("");
let mut t_109: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_110: Big = Big::default();
let mut t_111: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_112: Arc<str> = Arc::<str>::from("");
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut t_116: Arc<str> = Arc::<str>::from("");
let mut t_117: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_118: Big = Big::default();
let mut t_119: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_120: Arc<str> = Arc::<str>::from("");
let mut t_121: Arc<str> = Arc::<str>::from("");
let mut r_122: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut x_123: Arc<str> = Arc::<str>::from("");
let mut t_124: u8 = 0u8;
let mut t_125: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_126: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_127: u8 = 0u8;
let mut t_128: Big = Big::default();
let mut t_129: Big = Big::default();
let mut t_130: Big = Big::default();
let mut t_131: Big = Big::default();
let mut t_132: Big = Big::default();
let mut t_133: u64 = 0u64;
let mut t_134: Arc<str> = Arc::<str>::from("");
let mut r_135: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_136: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_137: u8 = 0u8;
let mut t_138: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_139: Arc<str> = Arc::<str>::from("");
let mut t_140: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_141: Tstd_Tuple2_df812b3d = Tstd_Tuple2_df812b3d::__nm_zero();
let mut t_142: Tstd_Tuple2_df812b3d = Tstd_Tuple2_df812b3d::__nm_zero();
let mut t_143: u32 = 0u32;
let mut t_144: u64 = 0u64;
let mut t_145: u64 = 0u64;
let mut t_147: u8 = 0u8;
let mut t_148: u8 = 0u8;
let mut t_149: u8 = 0u8;
let mut t_150: Arc<str> = Arc::<str>::from("");
let mut t_151: Arc<str> = Arc::<str>::from("");
let mut t_152: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_153: Big = Big::default();
let mut t_154: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_155: Arc<str> = Arc::<str>::from("");
let mut t_156: Arc<str> = Arc::<str>::from("");
let mut r_157: Tstd_Tuple2_df812b3d = Tstd_Tuple2_df812b3d::__nm_zero();
let mut x_158: Arc<str> = Arc::<str>::from("");
let mut t_159: u8 = 0u8;
let mut t_160: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_161: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_162: u8 = 0u8;
let mut t_163: Big = Big::default();
let mut t_164: Big = Big::default();
let mut t_165: Big = Big::default();
let mut t_166: Big = Big::default();
let mut t_167: Big = Big::default();
let mut t_168: u64 = 0u64;
let mut t_169: Arc<str> = Arc::<str>::from("");
let mut r_170: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_171: Arc<str> = Arc::<str>::from("");
let mut r_172: Arc<str> = Arc::<str>::from("");
let mut x_173: Arc<str> = Arc::<str>::from("");
let mut t_174: u8 = 0u8;
let mut t_175: Big = Big::default();
let mut t_176: Big = Big::default();
let mut t_177: Big = Big::default();
let mut t_178: Big = Big::default();
let mut t_179: Big = Big::default();
let mut t_180: u64 = 0u64;
let mut t_181: Arc<str> = Arc::<str>::from("");
let mut r_182: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_183: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_184: u8 = 0u8;
let mut t_185: Arc<str> = Arc::<str>::from("");
let mut t_186: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_187: Arc<str> = Arc::<str>::from("");
let mut x_188: Big = Big::default();
let mut t_189: Big = Big::default();
let mut t_190: u8 = 0u8;
let mut t_191: Big = Big::default();
let mut t_192: Big = Big::default();
let mut t_193: u64 = 0u64;
let mut t_194: Arc<str> = Arc::<str>::from("");
let mut t_195: Big = Big::default();
let mut t_196: Big = Big::default();
let mut t_197: Big = Big::default();
let mut t_198: Big = Big::default();
let mut t_199: Big = Big::default();
let mut t_200: Big = Big::default();
let mut t_201: Big = Big::default();
let mut t_202: u64 = 0u64;
let mut t_203: Arc<str> = Arc::<str>::from("");
let mut t_204: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut r_205: Tstd_Option_28373926 = Tstd_Option_28373926::__nm_zero();
let mut t_206: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_207: u8 = 0u8;
let mut t_208: Arc<str> = Arc::<str>::from("");
let mut t_209: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_210: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut t_213: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_214: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_215: u8 = 0u8;
let mut t_216: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_217: u8 = 0u8;
let mut t_218: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_219: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_220: Arc<str> = Arc::<str>::from("");
let mut t_221: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_222: u8 = 0u8;
let mut t_223: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_224: Tstd_Tuple3_d1261013 = Tstd_Tuple3_d1261013::__nm_zero();
let mut r_225: Tstd_Tuple3_d1261013 = Tstd_Tuple3_d1261013::__nm_zero();
let mut r_226: Tstd_Tuple3_d1261013 = Tstd_Tuple3_d1261013::__nm_zero();
let mut r_227: Tstd_Tuple3_d1261013 = Tstd_Tuple3_d1261013::__nm_zero();
let mut r_228: Tstd_Tuple3_d1261013 = Tstd_Tuple3_d1261013::__nm_zero();
let mut r_229: Tstd_Tuple3_d1261013 = Tstd_Tuple3_d1261013::__nm_zero();
let mut r_230: Tstd_Tuple3_d1261013 = Tstd_Tuple3_d1261013::__nm_zero();
let mut x_231: Tstd_Tuple3_d1261013 = Tstd_Tuple3_d1261013::__nm_zero();
let mut t_232: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_233: Big = Big::default();
let mut t_234: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_235: Big = Big::default();
let mut t_236: u8 = 0u8;
let mut t_237: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_238: Tstrata_types_Result_e190b6db = Tstrata_types_Result_e190b6db::__nm_zero();
let mut v_239: Arc<str> = Arc::<str>::from("");
let mut r_240: Tstrata_types_Result_e190b6db = Tstrata_types_Result_e190b6db::__nm_zero();
let mut r_241: Tstrata_types_Result_e190b6db = Tstrata_types_Result_e190b6db::__nm_zero();
let mut r_242: Tstrata_types_Result_e190b6db = Tstrata_types_Result_e190b6db::__nm_zero();
x_0 = k_std_str_find_f01bda8b_u(a0.clone(), Arc::<str>::from("def parseOp"));
t_1 = Big::S(0i64);
t_2 = __nm_blt(x_0.clone(), t_1);
if (t_2) != 0 {
r_242 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(Arc::<str>::from("Main.lean has no parseOp"))) };
} else {
t_3 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
t_4 = __nm_bsub(t_3, x_0.clone());
t_5 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), x_0.clone())) | (__nm_blt(__nm_bsub(t_5.clone(), x_0.clone()), t_4.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_6 = (((__nm_btos(x_0.clone())) as u64)).wrapping_add(((__nm_btos(t_4.clone())) as u64));
if ((((((__nm_sbound(&*(a0.clone()), ((__nm_btos(x_0.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(a0.clone()), t_6)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
x_7 = __nm_sslice(&*(a0), ((__nm_btos(x_0)) as u64), ((__nm_btos(t_4)) as u64));
x_8 = k_std_str_find_f01bda8b_u(x_7.clone(), Arc::<str>::from("match rest with"));
t_9 = Big::S(0i64);
t_10 = __nm_blt(x_8.clone(), t_9);
if (t_10) != 0 {
r_241 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(Arc::<str>::from("parseOp has no `match rest with`"))) };
} else {
t_11 = __nm_bofu(((__nm_sblen(&*(x_7.clone()))) as u128));
t_12 = __nm_bsub(t_11, x_8.clone());
t_13 = __nm_bofu(((__nm_sblen(&*(x_7.clone()))) as u128));
if (((__nm_blt(x_8.clone(), Big::S(0i64))) | (((__nm_blt(t_12.clone(), Big::S(0i64))) | (((__nm_blt(t_13.clone(), x_8.clone())) | (__nm_blt(__nm_bsub(t_13.clone(), x_8.clone()), t_12.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_14 = (((__nm_btos(x_8.clone())) as u64)).wrapping_add(((__nm_btos(t_12.clone())) as u64));
if ((((((__nm_sbound(&*(x_7.clone()), ((__nm_btos(x_8.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_7.clone()), t_14)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
x_15 = __nm_sslice(&*(x_7), ((__nm_btos(x_8)) as u64), ((__nm_btos(t_12)) as u64));
x_16 = k_std_str_chars_34ebed42(x_15);
t_17 = Arc::new(Vec::<Arc<str>>::new());
t_18 = Tstd_Tuple2_c0727e14 { f_0: t_17, f_1: Arc::<str>::from("") };
t_19 = t_18;
t_21 = 0u64;
t_22 = (x_16.len() as u64);
'l_L_23: loop {
__nm_tick("strata.verification.lean_diff.lean_intents");
if ((((t_21) >= (t_22)) as u8)) != 0 {
break 'l_L_23;
} else {
}
t_20 = x_16[__nm_ix(t_21)].clone();
t_24 = (((t_20) == (10u32)) as u8);
if (t_24) != 0 {
t_25 = t_19.f_0.clone();
t_26 = t_19.f_1.clone();
x_27 = __nm_bofu(((__nm_sblen(&*(t_26))) as u128));
t_28 = Big::S(0i64);
t_29 = __nm_blt(t_28, x_27.clone());
if (t_29) != 0 {
t_30 = t_19.f_1.clone();
t_31 = k_std_str_ends_with_8b272ed6_u(t_30, Arc::<str>::from("\u{d}"));
if (t_31) != 0 {
t_32 = t_19.f_1.clone();
t_33 = Big::S(0i64);
t_34 = Big::S(1i64);
t_35 = __nm_bsub(x_27, t_34);
t_36 = __nm_bofu(((__nm_sblen(&*(t_32.clone()))) as u128));
if (((__nm_blt(t_33.clone(), Big::S(0i64))) | (((__nm_blt(t_35.clone(), Big::S(0i64))) | (((__nm_blt(t_36.clone(), t_33.clone())) | (__nm_blt(__nm_bsub(t_36.clone(), t_33.clone()), t_35.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_37 = (((__nm_btos(t_33.clone())) as u64)).wrapping_add(((__nm_btos(t_35.clone())) as u64));
if ((((((__nm_sbound(&*(t_32.clone()), ((__nm_btos(t_33.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_32.clone()), t_37)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
r_38 = __nm_sslice(&*(t_32), ((__nm_btos(t_33)) as u64), ((__nm_btos(t_35)) as u64));
} else {
r_38 = t_19.f_1.clone();
}
r_39 = r_38;
} else {
r_39 = t_19.f_1.clone();
}
t_40 = { let mut __t = t_25; let __v = r_39; __nm_push("strata.verification.lean_diff.lean_intents", &mut __t, __v); __t };
r_48 = Tstd_Tuple2_c0727e14 { f_0: t_40, f_1: Arc::<str>::from("") };
} else {
t_41 = t_19.f_0.clone();
t_42 = t_19.f_1.clone();
t_43 = Arc::new(Vec::<Big>::new());
t_44 = k_std_char_code_b1b749bb(t_20);
t_45 = { let mut __t = t_43; let __v = t_44; __nm_push("strata.verification.lean_diff.lean_intents", &mut __t, __v); __t };
t_46 = k_std_unicode_encode_7dd1ca56(t_45);
t_47 = __nm_cat(&*(t_42), &*(t_46));
r_48 = Tstd_Tuple2_c0727e14 { f_0: t_41, f_1: t_47 };
}
t_19 = r_48;
t_21 = (t_21).wrapping_add(1u64);
}
x_49 = t_19;
t_50 = Big::S(0i64);
t_51 = x_49.f_1.clone();
t_52 = __nm_bofu(((__nm_sblen(&*(t_51))) as u128));
t_53 = __nm_blt(t_50, t_52);
if (t_53) != 0 {
t_54 = x_49.f_0.clone();
t_55 = x_49.f_1.clone();
r_56 = { let mut __t = t_54; let __v = t_55; __nm_push("strata.verification.lean_diff.lean_intents", &mut __t, __v); __t };
} else {
r_56 = x_49.f_0.clone();
}
x_57 = r_56;
x_58 = __nm_bofu((((x_57.len() as u64)) as u128));
t_59 = Big::S(1i64);
t_60 = Big::S(1i64);
t_61 = __nm_bsub(x_58, t_60);
t_62 = __nm_bofu((((x_57.len() as u64)) as u128));
if (((__nm_blt(t_59.clone(), Big::S(0i64))) | (((__nm_blt(t_61.clone(), Big::S(0i64))) | (((__nm_blt(t_62.clone(), t_59.clone())) | (__nm_blt(__nm_bsub(t_62.clone(), t_59.clone()), t_61.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_63 = __nm_arr_slice("strata.verification.lean_diff.lean_intents", x_57, ((__nm_btos(t_59)) as u64), ((__nm_btos(t_61)) as u64));
t_64 = Arc::new(Vec::<Arc<str>>::new());
t_65 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_66 = Tstd_Tuple3_d1261013 { f_0: t_64, f_1: 0u8, f_2: t_65 };
t_67 = t_66;
t_69 = 0u64;
t_70 = (t_63.len() as u64);
'l_L_71: loop {
__nm_tick("strata.verification.lean_diff.lean_intents");
if ((((t_69) >= (t_70)) as u8)) != 0 {
break 'l_L_71;
} else {
}
t_68 = t_63[__nm_ix(t_69)].clone();
t_72 = t_67.f_1.clone();
t_73 = t_67.f_2.clone();
{ let __nm_s = t_73;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_75 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_74 = __f0.clone();
r_75 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_76 = ((t_72) | (r_75));
if (t_76) != 0 {
t_77 = t_67.f_0.clone();
t_78 = t_67.f_1.clone();
t_79 = t_67.f_2.clone();
r_230 = Tstd_Tuple3_d1261013 { f_0: t_77, f_1: t_78, f_2: t_79 };
} else {
t_80 = k_std_str_chars_34ebed42(t_68);
t_81 = Tstd_Tuple2_df812b3d { f_0: Arc::<str>::from(""), f_1: 1u8 };
t_82 = t_81;
t_84 = 0u64;
t_85 = (t_80.len() as u64);
'l_L_86: loop {
__nm_tick("strata.verification.lean_diff.lean_intents");
if ((((t_84) >= (t_85)) as u8)) != 0 {
break 'l_L_86;
} else {
}
t_83 = t_80[__nm_ix(t_84)].clone();
t_87 = t_82.f_1.clone();
t_88 = k_std_char_is_whitespace_b1bb973e(t_83);
t_89 = ((t_87) & (t_88));
if (t_89) != 0 {
t_90 = t_82.f_0.clone();
r_97 = Tstd_Tuple2_df812b3d { f_0: t_90, f_1: 1u8 };
} else {
t_91 = t_82.f_0.clone();
t_92 = Arc::new(Vec::<Big>::new());
t_93 = k_std_char_code_b1b749bb(t_83);
t_94 = { let mut __t = t_92; let __v = t_93; __nm_push("strata.verification.lean_diff.lean_intents", &mut __t, __v); __t };
t_95 = k_std_unicode_encode_7dd1ca56(t_94);
t_96 = __nm_cat(&*(t_91), &*(t_95));
r_97 = Tstd_Tuple2_df812b3d { f_0: t_96, f_1: 0u8 };
}
t_82 = r_97;
t_84 = (t_84).wrapping_add(1u64);
}
t_98 = t_82.f_0.clone();
t_99 = k_std_str_chars_34ebed42(t_98);
t_100 = Tstd_Tuple2_c93ae201 { f_0: Arc::<str>::from(""), f_1: Arc::<str>::from("") };
t_101 = t_100;
t_103 = 0u64;
t_104 = (t_99.len() as u64);
'l_L_105: loop {
__nm_tick("strata.verification.lean_diff.lean_intents");
if ((((t_103) >= (t_104)) as u8)) != 0 {
break 'l_L_105;
} else {
}
t_102 = t_99[__nm_ix(t_103)].clone();
t_106 = k_std_char_is_whitespace_b1bb973e(t_102);
if (t_106) != 0 {
t_107 = t_101.f_0.clone();
t_108 = t_101.f_1.clone();
t_109 = Arc::new(Vec::<Big>::new());
t_110 = k_std_char_code_b1b749bb(t_102);
t_111 = { let mut __t = t_109; let __v = t_110; __nm_push("strata.verification.lean_diff.lean_intents", &mut __t, __v); __t };
t_112 = k_std_unicode_encode_7dd1ca56(t_111);
t_113 = __nm_cat(&*(t_108), &*(t_112));
r_122 = Tstd_Tuple2_c93ae201 { f_0: t_107, f_1: t_113 };
} else {
t_114 = t_101.f_0.clone();
t_115 = t_101.f_1.clone();
t_116 = __nm_cat(&*(t_114), &*(t_115));
t_117 = Arc::new(Vec::<Big>::new());
t_118 = k_std_char_code_b1b749bb(t_102);
t_119 = { let mut __t = t_117; let __v = t_118; __nm_push("strata.verification.lean_diff.lean_intents", &mut __t, __v); __t };
t_120 = k_std_unicode_encode_7dd1ca56(t_119);
t_121 = __nm_cat(&*(t_116), &*(t_120));
r_122 = Tstd_Tuple2_c93ae201 { f_0: t_121, f_1: Arc::<str>::from("") };
}
t_101 = r_122;
t_103 = (t_103).wrapping_add(1u64);
}
x_123 = t_101.f_0.clone();
t_124 = k_std_str_starts_with_27c40306_u(x_123.clone(), Arc::<str>::from("def "));
if (t_124) != 0 {
t_125 = t_67.f_0.clone();
t_126 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
r_229 = Tstd_Tuple3_d1261013 { f_0: t_125, f_1: 1u8, f_2: t_126 };
} else {
t_127 = k_std_str_starts_with_27c40306_u(x_123.clone(), Arc::<str>::from("|"));
if (t_127) != 0 {
t_128 = Big::S(1i64);
t_129 = __nm_bofu(((__nm_sblen(&*(x_123.clone()))) as u128));
t_130 = Big::S(1i64);
t_131 = __nm_bsub(t_129, t_130);
t_132 = __nm_bofu(((__nm_sblen(&*(x_123.clone()))) as u128));
if (((__nm_blt(t_128.clone(), Big::S(0i64))) | (((__nm_blt(t_131.clone(), Big::S(0i64))) | (((__nm_blt(t_132.clone(), t_128.clone())) | (__nm_blt(__nm_bsub(t_132.clone(), t_128.clone()), t_131.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_133 = (((__nm_btos(t_128.clone())) as u64)).wrapping_add(((__nm_btos(t_131.clone())) as u64));
if ((((((__nm_sbound(&*(x_123.clone()), ((__nm_btos(t_128.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_123.clone()), t_133)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_134 = __nm_sslice(&*(x_123.clone()), ((__nm_btos(t_128)) as u64), ((__nm_btos(t_131)) as u64));
r_135 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_134)) };
} else {
r_135 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
{ let __nm_s = r_135;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_136 = t_67.f_0.clone();
t_137 = t_67.f_1.clone();
t_138 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
r_228 = Tstd_Tuple3_d1261013 { f_0: t_136, f_1: t_137, f_2: t_138 };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_139 = __f0.clone();
t_140 = k_std_str_chars_34ebed42(v_139);
t_141 = Tstd_Tuple2_df812b3d { f_0: Arc::<str>::from(""), f_1: 1u8 };
t_142 = t_141;
t_144 = 0u64;
t_145 = (t_140.len() as u64);
'l_L_146: loop {
__nm_tick("strata.verification.lean_diff.lean_intents");
if ((((t_144) >= (t_145)) as u8)) != 0 {
break 'l_L_146;
} else {
}
t_143 = t_140[__nm_ix(t_144)].clone();
t_147 = t_142.f_1.clone();
t_148 = k_std_char_is_whitespace_b1bb973e(t_143);
t_149 = ((t_147) & (t_148));
if (t_149) != 0 {
t_150 = t_142.f_0.clone();
r_157 = Tstd_Tuple2_df812b3d { f_0: t_150, f_1: 1u8 };
} else {
t_151 = t_142.f_0.clone();
t_152 = Arc::new(Vec::<Big>::new());
t_153 = k_std_char_code_b1b749bb(t_143);
t_154 = { let mut __t = t_152; let __v = t_153; __nm_push("strata.verification.lean_diff.lean_intents", &mut __t, __v); __t };
t_155 = k_std_unicode_encode_7dd1ca56(t_154);
t_156 = __nm_cat(&*(t_151), &*(t_155));
r_157 = Tstd_Tuple2_df812b3d { f_0: t_156, f_1: 0u8 };
}
t_142 = r_157;
t_144 = (t_144).wrapping_add(1u64);
}
x_158 = t_142.f_0.clone();
t_159 = k_std_str_starts_with_27c40306_u(x_158.clone(), Arc::<str>::from("_"));
if (t_159) != 0 {
t_160 = t_67.f_0.clone();
t_161 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
r_227 = Tstd_Tuple3_d1261013 { f_0: t_160, f_1: 1u8, f_2: t_161 };
} else {
t_162 = k_std_str_starts_with_27c40306_u(x_158.clone(), Arc::<str>::from("["));
if (t_162) != 0 {
t_163 = Big::S(1i64);
t_164 = __nm_bofu(((__nm_sblen(&*(x_158.clone()))) as u128));
t_165 = Big::S(1i64);
t_166 = __nm_bsub(t_164, t_165);
t_167 = __nm_bofu(((__nm_sblen(&*(x_158.clone()))) as u128));
if (((__nm_blt(t_163.clone(), Big::S(0i64))) | (((__nm_blt(t_166.clone(), Big::S(0i64))) | (((__nm_blt(t_167.clone(), t_163.clone())) | (__nm_blt(__nm_bsub(t_167.clone(), t_163.clone()), t_166.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_168 = (((__nm_btos(t_163.clone())) as u64)).wrapping_add(((__nm_btos(t_166.clone())) as u64));
if ((((((__nm_sbound(&*(x_158.clone()), ((__nm_btos(t_163.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_158.clone()), t_168)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_169 = __nm_sslice(&*(x_158.clone()), ((__nm_btos(t_163)) as u64), ((__nm_btos(t_166)) as u64));
r_170 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_169)) };
} else {
r_170 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
{ let __nm_s = r_170;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_172 = x_158;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_171 = __f0.clone();
r_172 = v_171;
}
_ => {
__nm_trap();
}
}
}
x_173 = r_172;
t_174 = k_std_str_starts_with_27c40306_u(x_173.clone(), Arc::<str>::from("\""));
if (t_174) != 0 {
t_175 = Big::S(1i64);
t_176 = __nm_bofu(((__nm_sblen(&*(x_173.clone()))) as u128));
t_177 = Big::S(1i64);
t_178 = __nm_bsub(t_176, t_177);
t_179 = __nm_bofu(((__nm_sblen(&*(x_173.clone()))) as u128));
if (((__nm_blt(t_175.clone(), Big::S(0i64))) | (((__nm_blt(t_178.clone(), Big::S(0i64))) | (((__nm_blt(t_179.clone(), t_175.clone())) | (__nm_blt(__nm_bsub(t_179.clone(), t_175.clone()), t_178.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_180 = (((__nm_btos(t_175.clone())) as u64)).wrapping_add(((__nm_btos(t_178.clone())) as u64));
if ((((((__nm_sbound(&*(x_173.clone()), ((__nm_btos(t_175.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_173.clone()), t_180)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_181 = __nm_sslice(&*(x_173), ((__nm_btos(t_175)) as u64), ((__nm_btos(t_178)) as u64));
r_182 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_181)) };
} else {
r_182 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
{ let __nm_s = r_182;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_183 = t_67.f_0.clone();
t_184 = t_67.f_1.clone();
t_185 = __nm_cat(&*(Arc::<str>::from("cannot read the intent of this parseOp arm: ")), &*(x_123));
t_186 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_185)) };
r_226 = Tstd_Tuple3_d1261013 { f_0: t_183, f_1: t_184, f_2: t_186 };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_187 = __f0.clone();
x_188 = k_std_str_find_f01bda8b_u(v_187.clone(), Arc::<str>::from("\""));
t_189 = Big::S(0i64);
t_190 = __nm_blt(x_188.clone(), t_189);
if (t_190) != 0 {
r_205 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
} else {
t_191 = Big::S(0i64);
t_192 = __nm_bofu(((__nm_sblen(&*(v_187.clone()))) as u128));
if (((__nm_blt(t_191.clone(), Big::S(0i64))) | (((__nm_blt(x_188.clone(), Big::S(0i64))) | (((__nm_blt(t_192.clone(), t_191.clone())) | (__nm_blt(__nm_bsub(t_192.clone(), t_191.clone()), x_188.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_193 = (((__nm_btos(t_191.clone())) as u64)).wrapping_add(((__nm_btos(x_188.clone())) as u64));
if ((((((__nm_sbound(&*(v_187.clone()), ((__nm_btos(t_191.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(v_187.clone()), t_193)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_194 = __nm_sslice(&*(v_187.clone()), ((__nm_btos(t_191)) as u64), ((__nm_btos(x_188.clone())) as u64));
t_195 = Big::S(1i64);
t_196 = __nm_badd(x_188.clone(), t_195);
t_197 = __nm_bofu(((__nm_sblen(&*(v_187.clone()))) as u128));
t_198 = Big::S(1i64);
t_199 = __nm_badd(x_188, t_198);
t_200 = __nm_bsub(t_197, t_199);
t_201 = __nm_bofu(((__nm_sblen(&*(v_187.clone()))) as u128));
if (((__nm_blt(t_196.clone(), Big::S(0i64))) | (((__nm_blt(t_200.clone(), Big::S(0i64))) | (((__nm_blt(t_201.clone(), t_196.clone())) | (__nm_blt(__nm_bsub(t_201.clone(), t_196.clone()), t_200.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_202 = (((__nm_btos(t_196.clone())) as u64)).wrapping_add(((__nm_btos(t_200.clone())) as u64));
if ((((((__nm_sbound(&*(v_187.clone()), ((__nm_btos(t_196.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(v_187.clone()), t_202)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_203 = __nm_sslice(&*(v_187), ((__nm_btos(t_196)) as u64), ((__nm_btos(t_200)) as u64));
t_204 = Tstd_Tuple2_c93ae201 { f_0: t_194, f_1: t_203 };
r_205 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_204)) };
}
{ let __nm_s = r_205;
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
t_206 = t_67.f_0.clone();
t_207 = t_67.f_1.clone();
t_208 = __nm_cat(&*(Arc::<str>::from("cannot read the intent of this parseOp arm: ")), &*(x_123));
t_209 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_208)) };
r_225 = Tstd_Tuple3_d1261013 { f_0: t_206, f_1: t_207, f_2: t_209 };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
v_210 = __f0.clone();
t_213 = { let __c0 = v_210.f_0.clone(); (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_verification_lean_diff_lean_inten_63c335e4_l_211(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_214 = t_67.f_0.clone();
t_215 = k_std_array_any_2cbde623_u(t_213, t_214);
if (t_215) != 0 {
t_216 = t_67.f_0.clone();
t_217 = t_67.f_1.clone();
t_218 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
r_224 = Tstd_Tuple3_d1261013 { f_0: t_216, f_1: t_217, f_2: t_218 };
} else {
t_219 = t_67.f_0.clone();
t_220 = v_210.f_0.clone();
t_221 = { let mut __t = t_219; let __v = t_220; __nm_push("strata.verification.lean_diff.lean_intents", &mut __t, __v); __t };
t_222 = t_67.f_1.clone();
t_223 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
r_224 = Tstd_Tuple3_d1261013 { f_0: t_221, f_1: t_222, f_2: t_223 };
}
r_225 = r_224;
}
_ => {
__nm_trap();
}
}
}
r_226 = r_225;
}
_ => {
__nm_trap();
}
}
}
r_227 = r_226;
}
r_228 = r_227;
}
_ => {
__nm_trap();
}
}
}
r_229 = r_228;
}
r_230 = r_229;
}
t_67 = r_230;
t_69 = (t_69).wrapping_add(1u64);
}
x_231 = t_67;
t_232 = x_231.f_2.clone();
{ let __nm_s = t_232;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_233 = Big::S(0i64);
t_234 = x_231.f_0.clone();
t_235 = __nm_bofu((((t_234.len() as u64)) as u128));
t_236 = __nm_blt(t_233, t_235);
if (t_236) != 0 {
t_237 = x_231.f_0.clone();
r_238 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C0(t_237)) };
} else {
r_238 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(Arc::<str>::from("no intent arms found in parseOp"))) };
}
r_240 = r_238;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_239 = __f0.clone();
r_240 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(v_239)) };
}
_ => {
__nm_trap();
}
}
}
r_241 = r_240;
}
r_242 = r_241;
}
return r_242;
}

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4_l_211(mut cp_212: Arc<str>, mut a0: Arc<str>) -> u8 {
return __nm_seq(&*(a0), &*(cp_212));
}

pub fn k_strata_verification_lean_diff_ledger_exp_6ead885e(mut a0: Tstrata_verification_lean_diff_Lcg) -> Tstd_Tuple2_152e8e6e {
let mut t_0: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_1: u64 = 0u64;
let mut t_2: u8 = 0u8;
let mut r_3: u64 = 0u64;
let mut x_4: u64 = 0u64;
let mut x_5: u64 = 0u64;
let mut t_6: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_7: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_8: u64 = 0u64;
let mut t_9: u8 = 0u8;
let mut t_10: u8 = 0u8;
let mut t_11: u64 = 0u64;
let mut t_12: u8 = 0u8;
let mut t_13: u8 = 0u8;
let mut t_14: u8 = 0u8;
let mut t_15: u64 = 0u64;
let mut t_16: u8 = 0u8;
let mut t_17: u8 = 0u8;
let mut t_18: u64 = 0u64;
let mut t_19: u8 = 0u8;
let mut t_20: u8 = 0u8;
let mut t_21: u8 = 0u8;
let mut t_22: u64 = 0u64;
let mut t_23: u8 = 0u8;
let mut t_24: u64 = 0u64;
let mut t_25: u64 = 0u64;
let mut t_26: u8 = 0u8;
let mut r_27: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut r_28: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut r_29: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut r_30: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut x_31: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut t_32: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_33: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_34: u64 = 0u64;
let mut t_35: u8 = 0u8;
let mut t_36: u8 = 0u8;
let mut t_37: u64 = 0u64;
let mut t_38: u8 = 0u8;
let mut t_39: u8 = 0u8;
let mut t_40: u8 = 0u8;
let mut t_41: u64 = 0u64;
let mut t_42: u8 = 0u8;
let mut t_43: u64 = 0u64;
let mut t_44: u8 = 0u8;
let mut r_45: u64 = 0u64;
let mut r_46: u64 = 0u64;
let mut r_47: u64 = 0u64;
let mut x_48: u64 = 0u64;
let mut t_49: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_50: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_51: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_52: u64 = 0u64;
let mut t_53: Tstd_Tuple2_96f9e85c = Tstd_Tuple2_96f9e85c::__nm_zero();
let mut x_54: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut t_55: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_56: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_57: u64 = 0u64;
let mut t_58: Big = Big::default();
let mut t_59: Big = Big::default();
let mut t_60: u8 = 0u8;
let mut t_61: u64 = 0u64;
let mut t_62: Big = Big::default();
let mut t_63: Big = Big::default();
let mut r_64: i64 = 0i64;
let mut r_65: i64 = 0i64;
let mut x_66: i64 = 0i64;
let mut t_67: i64 = 0i64;
let mut t_68: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_69: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_70: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut t_71: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
t_0 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(a0, 10u64);
t_1 = t_0.f_0.clone();
t_2 = (((t_1) == (0u64)) as u8);
if (t_2) != 0 {
r_3 = 2u64;
} else {
r_3 = 1u64;
}
x_4 = r_3;
x_5 = k_strata_verification_lean_diff_home_of_1aea1bc5(x_4);
t_6 = t_0.f_1.clone();
t_7 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_6, 10u64);
t_8 = t_7.f_0.clone();
t_9 = (((t_8) < (0u64)) as u8);
t_10 = ((t_9) ^ (1u8));
t_11 = t_7.f_0.clone();
t_12 = (((3u64) < (t_11)) as u8);
t_13 = ((t_12) ^ (1u8));
t_14 = ((t_10) & (t_13));
if (t_14) != 0 {
r_30 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C1) };
} else {
t_15 = t_7.f_0.clone();
t_16 = (((t_15) < (4u64)) as u8);
t_17 = ((t_16) ^ (1u8));
t_18 = t_7.f_0.clone();
t_19 = (((6u64) < (t_18)) as u8);
t_20 = ((t_19) ^ (1u8));
t_21 = ((t_17) & (t_20));
if (t_21) != 0 {
r_29 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(x_5)) };
} else {
t_22 = t_7.f_0.clone();
t_23 = (((t_22) == (7u64)) as u8);
if (t_23) != 0 {
t_24 = (x_5).wrapping_add(1u64);
r_28 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(t_24)) };
} else {
t_25 = t_7.f_0.clone();
t_26 = (((t_25) == (8u64)) as u8);
if (t_26) != 0 {
r_27 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C2) };
} else {
r_27 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(999u64)) };
}
r_28 = r_27;
}
r_29 = r_28;
}
r_30 = r_29;
}
x_31 = r_30;
t_32 = t_7.f_1.clone();
t_33 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_32, 10u64);
t_34 = t_33.f_0.clone();
t_35 = (((t_34) < (0u64)) as u8);
t_36 = ((t_35) ^ (1u8));
t_37 = t_33.f_0.clone();
t_38 = (((6u64) < (t_37)) as u8);
t_39 = ((t_38) ^ (1u8));
t_40 = ((t_36) & (t_39));
if (t_40) != 0 {
r_47 = 3u64;
} else {
t_41 = t_33.f_0.clone();
t_42 = (((t_41) == (7u64)) as u8);
if (t_42) != 0 {
r_46 = 1u64;
} else {
t_43 = t_33.f_0.clone();
t_44 = (((t_43) == (8u64)) as u8);
if (t_44) != 0 {
r_45 = 2u64;
} else {
r_45 = 9u64;
}
r_46 = r_45;
}
r_47 = r_46;
}
x_48 = r_47;
t_49 = t_33.f_1.clone();
t_50 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_49, 10u64);
t_51 = t_50.f_1.clone();
t_52 = t_50.f_0.clone();
t_53 = k_strata_verification_lean_diff_ledger_tim_c17acb1e_u(t_51, t_52);
x_54 = k_strata_verification_lean_diff_LEDGER_MON_b4b7fe09(0u8);
t_55 = t_53.f_1.clone();
t_56 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_55, 10u64);
t_57 = t_56.f_0.clone();
t_58 = __nm_bofu(((t_57) as u128));
t_59 = __nm_bofu((((x_54.len() as u64)) as u128));
t_60 = __nm_blt(t_58, t_59);
if (t_60) != 0 {
t_61 = t_56.f_0.clone();
t_62 = __nm_bofu(((t_61) as u128));
t_63 = __nm_bofu((((x_54.len() as u64)) as u128));
if (((__nm_blt(t_62.clone(), Big::S(0i64))) | (__nm_ble(t_63, t_62.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_expire_op", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_65 = x_54[__nm_ix(((__nm_btos(t_62)) as u64))].clone();
} else {
__nm_fail("strata.verification.lean_diff.ledger_expire_op", &*(Arc::<str>::from("index out of bounds")));
r_65 = r_64;
}
x_66 = r_65;
t_67 = t_53.f_0.clone();
t_68 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C26(t_67, x_48, x_66)) };
t_69 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_70 = Tstrata_verification_lean_diff_Op { f_0: x_4, f_1: x_31, f_2: 1u64, f_3: t_68, f_4: t_69 };
t_71 = t_56.f_1.clone();
return Tstd_Tuple2_152e8e6e { f_0: t_70, f_1: t_71 };
}

pub fn k_strata_verification_lean_diff_ledger_leg_9e5dbe50_u(mut a0: Tstrata_verification_lean_diff_Lcg, mut a1: u64, mut a2: u64, mut a3: i64) -> Tstd_Tuple2_6bb4b856 {
let mut t_0: u8 = 0u8;
let mut t_1: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_4: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_5: u8 = 0u8;
let mut t_6: u8 = 0u8;
let mut t_7: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_8: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_9: u64 = 0u64;
let mut t_10: u8 = 0u8;
let mut r_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_13: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_14: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_15: Big = Big::default();
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Big = Big::default();
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
t_0 = (((a2) == (3u64)) as u8);
if (t_0) != 0 {
r_4 = Tstd_Tuple2_6bb4b856 { f_0: Arc::<str>::from("100"), f_1: a0 };
} else {
t_1 = k_strata_verification_lean_diff_ledger_own_1e31f20a_u(a0, a1);
t_2 = t_1.f_0.clone();
t_3 = t_1.f_1.clone();
r_4 = Tstd_Tuple2_6bb4b856 { f_0: t_2, f_1: t_3 };
}
t_5 = (((a2) == (3u64)) as u8);
t_6 = ((t_5) ^ (1u8));
if (t_6) != 0 {
t_7 = r_4.f_1.clone();
t_8 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_7, 6u64);
t_9 = t_8.f_0.clone();
t_10 = (((t_9) == (0u64)) as u8);
if (t_10) != 0 {
r_11 = Arc::<str>::from(" scope=s1");
} else {
r_11 = Arc::<str>::from("");
}
t_12 = t_8.f_1.clone();
r_14 = Tstd_Tuple2_6bb4b856 { f_0: r_11, f_1: t_12 };
} else {
t_13 = r_4.f_1.clone();
r_14 = Tstd_Tuple2_6bb4b856 { f_0: Arc::<str>::from(""), f_1: t_13 };
}
t_15 = __nm_bofu(((a2) as u128));
t_16 = __nm_bdec(t_15);
t_17 = __nm_cat(&*(t_16), &*(Arc::<str>::from(" ")));
t_18 = r_4.f_0.clone();
t_19 = __nm_cat(&*(t_17), &*(t_18));
t_20 = __nm_cat(&*(t_19), &*(Arc::<str>::from(" ")));
t_21 = __nm_bofs(((a3) as i128));
t_22 = __nm_bdec(t_21);
t_23 = __nm_cat(&*(t_20), &*(t_22));
t_24 = r_14.f_0.clone();
t_25 = __nm_cat(&*(t_23), &*(t_24));
return Tstd_Tuple2_6bb4b856 { f_0: t_25, ..r_14 };
}

pub fn k_strata_verification_lean_diff_ledger_own_1e31f20a_u(mut a0: Tstrata_verification_lean_diff_Lcg, mut a1: u64) -> Tstd_Tuple2_6bb4b856 {
let mut t_0: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_1: u64 = 0u64;
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut t_4: u64 = 0u64;
let mut t_5: u8 = 0u8;
let mut t_6: u8 = 0u8;
let mut t_7: u8 = 0u8;
let mut t_8: Big = Big::default();
let mut t_9: u64 = 0u64;
let mut t_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
let mut t_12: u64 = 0u64;
let mut t_13: u8 = 0u8;
let mut t_14: u8 = 0u8;
let mut t_15: u8 = 0u8;
let mut t_16: u64 = 0u64;
let mut t_17: Big = Big::default();
let mut t_18: u64 = 0u64;
let mut t_19: u8 = 0u8;
let mut t_20: u64 = 0u64;
let mut t_21: Big = Big::default();
let mut t_22: u64 = 0u64;
let mut t_23: u8 = 0u8;
let mut t_24: u64 = 0u64;
let mut t_25: u8 = 0u8;
let mut t_26: u8 = 0u8;
let mut t_27: u64 = 0u64;
let mut t_28: u8 = 0u8;
let mut t_29: u8 = 0u8;
let mut t_30: u8 = 0u8;
let mut t_31: u64 = 0u64;
let mut t_32: u8 = 0u8;
let mut t_33: u64 = 0u64;
let mut t_34: Big = Big::default();
let mut r_35: Arc<str> = Arc::<str>::from("");
let mut r_36: Arc<str> = Arc::<str>::from("");
let mut r_37: Arc<str> = Arc::<str>::from("");
let mut r_38: Arc<str> = Arc::<str>::from("");
let mut r_39: Arc<str> = Arc::<str>::from("");
let mut r_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
t_0 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(a0, 20u64);
t_1 = t_0.f_0.clone();
t_2 = (((t_1) < (0u64)) as u8);
t_3 = ((t_2) ^ (1u8));
t_4 = t_0.f_0.clone();
t_5 = (((9u64) < (t_4)) as u8);
t_6 = ((t_5) ^ (1u8));
t_7 = ((t_3) & (t_6));
if (t_7) != 0 {
t_8 = __nm_bofu(((a1) as u128));
r_40 = __nm_bdec(t_8);
} else {
t_9 = t_0.f_0.clone();
t_10 = (((t_9) < (10u64)) as u8);
t_11 = ((t_10) ^ (1u8));
t_12 = t_0.f_0.clone();
t_13 = (((11u64) < (t_12)) as u8);
t_14 = ((t_13) ^ (1u8));
t_15 = ((t_11) & (t_14));
if (t_15) != 0 {
t_16 = (a1).wrapping_add(1u64);
t_17 = __nm_bofu(((t_16) as u128));
r_39 = __nm_bdec(t_17);
} else {
t_18 = t_0.f_0.clone();
t_19 = (((t_18) == (12u64)) as u8);
if (t_19) != 0 {
t_20 = (a1).wrapping_add(2u64);
t_21 = __nm_bofu(((t_20) as u128));
r_38 = __nm_bdec(t_21);
} else {
t_22 = t_0.f_0.clone();
t_23 = (((t_22) == (13u64)) as u8);
if (t_23) != 0 {
r_37 = Arc::<str>::from("999");
} else {
t_24 = t_0.f_0.clone();
t_25 = (((t_24) < (14u64)) as u8);
t_26 = ((t_25) ^ (1u8));
t_27 = t_0.f_0.clone();
t_28 = (((15u64) < (t_27)) as u8);
t_29 = ((t_28) ^ (1u8));
t_30 = ((t_26) & (t_29));
if (t_30) != 0 {
r_36 = Arc::<str>::from("pool1");
} else {
t_31 = t_0.f_0.clone();
t_32 = (((t_31) == (16u64)) as u8);
if (t_32) != 0 {
r_35 = Arc::<str>::from("pool2");
} else {
t_33 = (a1).wrapping_add(3u64);
t_34 = __nm_bofu(((t_33) as u128));
r_35 = __nm_bdec(t_34);
}
r_36 = r_35;
}
r_37 = r_36;
}
r_38 = r_37;
}
r_39 = r_38;
}
r_40 = r_39;
}
t_41 = t_0.f_1.clone();
return Tstd_Tuple2_6bb4b856 { f_0: r_40, f_1: t_41 };
}

pub fn k_strata_verification_lean_diff_ledger_pos_ab236743_u(mut a0: Tstrata_verification_lean_diff_Lcg, mut a1: u64) -> Tstd_Tuple2_6bb4b856 {
let mut t_0: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_1: u64 = 0u64;
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut t_4: u64 = 0u64;
let mut t_5: u8 = 0u8;
let mut t_6: u8 = 0u8;
let mut t_7: u8 = 0u8;
let mut t_8: u64 = 0u64;
let mut t_9: u8 = 0u8;
let mut t_10: u8 = 0u8;
let mut t_11: u64 = 0u64;
let mut t_12: u8 = 0u8;
let mut t_13: u8 = 0u8;
let mut t_14: u8 = 0u8;
let mut t_15: u64 = 0u64;
let mut t_16: u8 = 0u8;
let mut t_17: u8 = 0u8;
let mut t_18: u64 = 0u64;
let mut t_19: u8 = 0u8;
let mut t_20: u8 = 0u8;
let mut t_21: u8 = 0u8;
let mut r_22: u64 = 0u64;
let mut r_23: u64 = 0u64;
let mut r_24: u64 = 0u64;
let mut x_25: u64 = 0u64;
let mut t_26: u8 = 0u8;
let mut t_27: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_28: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_29: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_32: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_33: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_34: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_35: u64 = 0u64;
let mut t_36: u8 = 0u8;
let mut t_37: Big = Big::default();
let mut t_38: i64 = 0i64;
let mut t_39: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_40: u8 = 0u8;
let mut t_41: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_42: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_43: u64 = 0u64;
let mut t_44: u8 = 0u8;
let mut t_45: u8 = 0u8;
let mut t_46: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_47: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_48: u64 = 0u64;
let mut t_49: i64 = 0i64;
let mut t_50: Big = Big::default();
let mut t_51: i64 = 0i64;
let mut t_52: i64 = 0i64;
let mut t_53: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_54: u8 = 0u8;
let mut t_55: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_56: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_57: u64 = 0u64;
let mut t_58: i64 = 0i64;
let mut t_59: Big = Big::default();
let mut t_60: i64 = 0i64;
let mut t_61: i64 = 0i64;
let mut t_62: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_63: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_64: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_65: u64 = 0u64;
let mut t_66: i64 = 0i64;
let mut t_67: Big = Big::default();
let mut t_68: i64 = 0i64;
let mut t_69: i64 = 0i64;
let mut t_70: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_71: Tstd_Tuple2_96f9e85c = Tstd_Tuple2_96f9e85c::__nm_zero();
let mut t_72: i64 = 0i64;
let mut t_73: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_74: Tstd_Tuple2_96f9e85c = Tstd_Tuple2_96f9e85c::__nm_zero();
let mut t_75: i64 = 0i64;
let mut t_76: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_77: u8 = 0u8;
let mut t_78: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_79: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_80: u64 = 0u64;
let mut t_81: i64 = 0i64;
let mut t_82: Big = Big::default();
let mut t_83: i64 = 0i64;
let mut t_84: i64 = 0i64;
let mut t_85: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_86: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_87: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_88: u64 = 0u64;
let mut t_89: i64 = 0i64;
let mut t_90: Big = Big::default();
let mut t_91: i64 = 0i64;
let mut t_92: i64 = 0i64;
let mut t_93: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_94: Tstd_Tuple2_96f9e85c = Tstd_Tuple2_96f9e85c::__nm_zero();
let mut t_95: i64 = 0i64;
let mut t_96: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_97: Tstd_Tuple2_96f9e85c = Tstd_Tuple2_96f9e85c::__nm_zero();
let mut t_98: i64 = 0i64;
let mut t_99: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_100: Tstd_Tuple2_96f9e85c = Tstd_Tuple2_96f9e85c::__nm_zero();
let mut t_101: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_102: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_103: u64 = 0u64;
let mut t_104: u8 = 0u8;
let mut t_105: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_106: u64 = 0u64;
let mut t_107: u8 = 0u8;
let mut t_108: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_109: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_110: u64 = 0u64;
let mut t_111: Big = Big::default();
let mut t_112: Arc<str> = Arc::<str>::from("");
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_115: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_116: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_117: u64 = 0u64;
let mut t_118: Big = Big::default();
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut t_120: Arc<str> = Arc::<str>::from("");
let mut t_121: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_122: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut r_123: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_124: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_125: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_126: u64 = 0u64;
let mut t_127: u8 = 0u8;
let mut t_128: u8 = 0u8;
let mut t_129: u64 = 0u64;
let mut t_130: u8 = 0u8;
let mut t_131: u8 = 0u8;
let mut t_132: u8 = 0u8;
let mut t_133: u64 = 0u64;
let mut t_134: u8 = 0u8;
let mut t_135: u8 = 0u8;
let mut t_136: u64 = 0u64;
let mut t_137: u8 = 0u8;
let mut t_138: u8 = 0u8;
let mut t_139: u8 = 0u8;
let mut t_140: u64 = 0u64;
let mut t_141: u8 = 0u8;
let mut r_142: Arc<str> = Arc::<str>::from("");
let mut r_143: Arc<str> = Arc::<str>::from("");
let mut r_144: Arc<str> = Arc::<str>::from("");
let mut x_145: Arc<str> = Arc::<str>::from("");
let mut t_146: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_147: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_148: u64 = 0u64;
let mut t_149: u8 = 0u8;
let mut t_150: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_151: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_152: u64 = 0u64;
let mut t_153: Big = Big::default();
let mut t_154: Arc<str> = Arc::<str>::from("");
let mut t_155: Arc<str> = Arc::<str>::from("");
let mut t_156: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_157: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_158: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_159: u8 = 0u8;
let mut t_160: u8 = 0u8;
let mut t_161: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_162: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_163: u64 = 0u64;
let mut t_164: u8 = 0u8;
let mut r_165: Arc<str> = Arc::<str>::from("");
let mut t_166: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_167: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_168: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_169: Big = Big::default();
let mut t_170: Arc<str> = Arc::<str>::from("");
let mut t_171: Arc<str> = Arc::<str>::from("");
let mut t_172: Arc<str> = Arc::<str>::from("");
let mut t_173: Arc<str> = Arc::<str>::from("");
let mut t_174: Arc<str> = Arc::<str>::from("");
let mut t_175: i64 = 0i64;
let mut t_176: Big = Big::default();
let mut t_177: Arc<str> = Arc::<str>::from("");
let mut t_178: Arc<str> = Arc::<str>::from("");
let mut t_179: Arc<str> = Arc::<str>::from("");
let mut t_180: Arc<str> = Arc::<str>::from("");
let mut t_181: Arc<str> = Arc::<str>::from("");
let mut t_182: Arc<str> = Arc::<str>::from("");
let mut t_183: Arc<str> = Arc::<str>::from("");
let mut t_184: Arc<str> = Arc::<str>::from("");
let mut t_185: Arc<str> = Arc::<str>::from("");
let mut t_186: Arc<str> = Arc::<str>::from("");
t_0 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(a0, 10u64);
t_1 = t_0.f_0.clone();
t_2 = (((t_1) < (0u64)) as u8);
t_3 = ((t_2) ^ (1u8));
t_4 = t_0.f_0.clone();
t_5 = (((3u64) < (t_4)) as u8);
t_6 = ((t_5) ^ (1u8));
t_7 = ((t_3) & (t_6));
if (t_7) != 0 {
r_24 = 1u64;
} else {
t_8 = t_0.f_0.clone();
t_9 = (((t_8) < (4u64)) as u8);
t_10 = ((t_9) ^ (1u8));
t_11 = t_0.f_0.clone();
t_12 = (((5u64) < (t_11)) as u8);
t_13 = ((t_12) ^ (1u8));
t_14 = ((t_10) & (t_13));
if (t_14) != 0 {
r_23 = 2u64;
} else {
t_15 = t_0.f_0.clone();
t_16 = (((t_15) < (6u64)) as u8);
t_17 = ((t_16) ^ (1u8));
t_18 = t_0.f_0.clone();
t_19 = (((8u64) < (t_18)) as u8);
t_20 = ((t_19) ^ (1u8));
t_21 = ((t_17) & (t_20));
if (t_21) != 0 {
r_22 = 3u64;
} else {
r_22 = 4u64;
}
r_23 = r_22;
}
r_24 = r_23;
}
x_25 = r_24;
t_26 = (((x_25) == (3u64)) as u8);
if (t_26) != 0 {
t_27 = t_0.f_1.clone();
r_32 = Tstd_Tuple2_6bb4b856 { f_0: Arc::<str>::from("100"), f_1: t_27 };
} else {
t_28 = t_0.f_1.clone();
t_29 = k_strata_verification_lean_diff_ledger_own_1e31f20a_u(t_28, a1);
t_30 = t_29.f_0.clone();
t_31 = t_29.f_1.clone();
r_32 = Tstd_Tuple2_6bb4b856 { f_0: t_30, f_1: t_31 };
}
t_33 = r_32.f_1.clone();
t_34 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_33, 30u64);
t_35 = t_34.f_0.clone();
t_36 = (((t_35) == (0u64)) as u8);
if (t_36) != 0 {
t_37 = Big::S(0i64);
if (((__nm_blt(t_37.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_37.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_posting", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_38 = ((__nm_btos(t_37)) as i64);
t_39 = t_34.f_1.clone();
r_100 = Tstd_Tuple2_96f9e85c { f_0: t_38, f_1: t_39 };
} else {
t_40 = (((x_25) == (3u64)) as u8);
if (t_40) != 0 {
t_41 = t_34.f_1.clone();
t_42 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_41, 4u64);
t_43 = t_42.f_0.clone();
t_44 = (((t_43) == (0u64)) as u8);
t_45 = ((t_44) ^ (1u8));
if (t_45) != 0 {
t_46 = t_42.f_1.clone();
t_47 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_46, 100000u64);
t_48 = t_47.f_0.clone();
t_49 = ((t_48) as i64);
t_50 = Big::S(1i64);
if (((__nm_blt(t_50.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_50.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_posting", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_51 = ((__nm_btos(t_50)) as i64);
t_52 = (t_49).wrapping_add(t_51);
t_53 = t_47.f_1.clone();
r_74 = Tstd_Tuple2_96f9e85c { f_0: t_52, f_1: t_53 };
} else {
t_54 = (((x_25) == (1u64)) as u8);
if (t_54) != 0 {
t_55 = t_42.f_1.clone();
t_56 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_55, 2001u64);
t_57 = t_56.f_0.clone();
t_58 = ((t_57) as i64);
t_59 = Big::S(1000i64);
if (((__nm_blt(t_59.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_59.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_posting", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_60 = ((__nm_btos(t_59)) as i64);
t_61 = (t_58).wrapping_sub(t_60);
t_62 = t_56.f_1.clone();
r_71 = Tstd_Tuple2_96f9e85c { f_0: t_61, f_1: t_62 };
} else {
t_63 = t_42.f_1.clone();
t_64 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_63, 200001u64);
t_65 = t_64.f_0.clone();
t_66 = ((t_65) as i64);
t_67 = Big::S(100000i64);
if (((__nm_blt(t_67.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_67.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_posting", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_68 = ((__nm_btos(t_67)) as i64);
t_69 = (t_66).wrapping_sub(t_68);
t_70 = t_64.f_1.clone();
r_71 = Tstd_Tuple2_96f9e85c { f_0: t_69, f_1: t_70 };
}
t_72 = r_71.f_0.clone();
t_73 = r_71.f_1.clone();
r_74 = Tstd_Tuple2_96f9e85c { f_0: t_72, f_1: t_73 };
}
t_75 = r_74.f_0.clone();
t_76 = r_74.f_1.clone();
r_97 = Tstd_Tuple2_96f9e85c { f_0: t_75, f_1: t_76 };
} else {
t_77 = (((x_25) == (1u64)) as u8);
if (t_77) != 0 {
t_78 = t_34.f_1.clone();
t_79 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_78, 2001u64);
t_80 = t_79.f_0.clone();
t_81 = ((t_80) as i64);
t_82 = Big::S(1000i64);
if (((__nm_blt(t_82.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_82.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_posting", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_83 = ((__nm_btos(t_82)) as i64);
t_84 = (t_81).wrapping_sub(t_83);
t_85 = t_79.f_1.clone();
r_94 = Tstd_Tuple2_96f9e85c { f_0: t_84, f_1: t_85 };
} else {
t_86 = t_34.f_1.clone();
t_87 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_86, 200001u64);
t_88 = t_87.f_0.clone();
t_89 = ((t_88) as i64);
t_90 = Big::S(100000i64);
if (((__nm_blt(t_90.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_90.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_posting", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_91 = ((__nm_btos(t_90)) as i64);
t_92 = (t_89).wrapping_sub(t_91);
t_93 = t_87.f_1.clone();
r_94 = Tstd_Tuple2_96f9e85c { f_0: t_92, f_1: t_93 };
}
t_95 = r_94.f_0.clone();
t_96 = r_94.f_1.clone();
r_97 = Tstd_Tuple2_96f9e85c { f_0: t_95, f_1: t_96 };
}
t_98 = r_97.f_0.clone();
t_99 = r_97.f_1.clone();
r_100 = Tstd_Tuple2_96f9e85c { f_0: t_98, f_1: t_99 };
}
t_101 = r_100.f_1.clone();
t_102 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_101, 40u64);
t_103 = t_102.f_0.clone();
t_104 = (((t_103) == (0u64)) as u8);
if (t_104) != 0 {
t_105 = t_102.f_1.clone();
r_123 = Tstd_Tuple2_6bb4b856 { f_0: Arc::<str>::from("key="), f_1: t_105 };
} else {
t_106 = t_102.f_0.clone();
t_107 = (((t_106) == (1u64)) as u8);
if (t_107) != 0 {
t_108 = t_102.f_1.clone();
t_109 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_108, 3u64);
t_110 = t_109.f_0.clone();
t_111 = __nm_bofu(((t_110) as u128));
t_112 = __nm_bdec(t_111);
t_113 = __nm_cat(&*(Arc::<str>::from("key=expiry:")), &*(t_112));
t_114 = t_109.f_1.clone();
r_122 = Tstd_Tuple2_6bb4b856 { f_0: t_113, f_1: t_114 };
} else {
t_115 = t_102.f_1.clone();
t_116 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_115, 8u64);
t_117 = t_116.f_0.clone();
t_118 = __nm_bofu(((t_117) as u128));
t_119 = __nm_bdec(t_118);
t_120 = __nm_cat(&*(Arc::<str>::from("key=k")), &*(t_119));
t_121 = t_116.f_1.clone();
r_122 = Tstd_Tuple2_6bb4b856 { f_0: t_120, f_1: t_121 };
}
r_123 = r_122;
}
t_124 = r_123.f_1.clone();
t_125 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_124, 20u64);
t_126 = t_125.f_0.clone();
t_127 = (((t_126) < (0u64)) as u8);
t_128 = ((t_127) ^ (1u8));
t_129 = t_125.f_0.clone();
t_130 = (((9u64) < (t_129)) as u8);
t_131 = ((t_130) ^ (1u8));
t_132 = ((t_128) & (t_131));
if (t_132) != 0 {
r_144 = Arc::<str>::from("");
} else {
t_133 = t_125.f_0.clone();
t_134 = (((t_133) < (10u64)) as u8);
t_135 = ((t_134) ^ (1u8));
t_136 = t_125.f_0.clone();
t_137 = (((11u64) < (t_136)) as u8);
t_138 = ((t_137) ^ (1u8));
t_139 = ((t_135) & (t_138));
if (t_139) != 0 {
r_143 = Arc::<str>::from(" reason=adjust");
} else {
t_140 = t_125.f_0.clone();
t_141 = (((t_140) == (12u64)) as u8);
if (t_141) != 0 {
r_142 = Arc::<str>::from(" reason=reverse");
} else {
r_142 = Arc::<str>::from(" reason=pay");
}
r_143 = r_142;
}
r_144 = r_143;
}
x_145 = r_144;
t_146 = t_125.f_1.clone();
t_147 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_146, 10u64);
t_148 = t_147.f_0.clone();
t_149 = (((t_148) < (2u64)) as u8);
if (t_149) != 0 {
t_150 = t_147.f_1.clone();
t_151 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_150, 6u64);
t_152 = t_151.f_0.clone();
t_153 = __nm_bofu(((t_152) as u128));
t_154 = __nm_bdec(t_153);
t_155 = __nm_cat(&*(Arc::<str>::from(" corrects=")), &*(t_154));
t_156 = t_151.f_1.clone();
r_158 = Tstd_Tuple2_6bb4b856 { f_0: t_155, f_1: t_156 };
} else {
t_157 = t_147.f_1.clone();
r_158 = Tstd_Tuple2_6bb4b856 { f_0: Arc::<str>::from(""), f_1: t_157 };
}
t_159 = (((x_25) == (3u64)) as u8);
t_160 = ((t_159) ^ (1u8));
if (t_160) != 0 {
t_161 = r_158.f_1.clone();
t_162 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_161, 6u64);
t_163 = t_162.f_0.clone();
t_164 = (((t_163) == (0u64)) as u8);
if (t_164) != 0 {
r_165 = Arc::<str>::from(" scope=s1");
} else {
r_165 = Arc::<str>::from("");
}
t_166 = t_162.f_1.clone();
r_168 = Tstd_Tuple2_6bb4b856 { f_0: r_165, f_1: t_166 };
} else {
t_167 = r_158.f_1.clone();
r_168 = Tstd_Tuple2_6bb4b856 { f_0: Arc::<str>::from(""), f_1: t_167 };
}
t_169 = __nm_bofu(((x_25) as u128));
t_170 = __nm_bdec(t_169);
t_171 = __nm_cat(&*(t_170), &*(Arc::<str>::from(" ")));
t_172 = r_32.f_0.clone();
t_173 = __nm_cat(&*(t_171), &*(t_172));
t_174 = __nm_cat(&*(t_173), &*(Arc::<str>::from(" ")));
t_175 = r_100.f_0.clone();
t_176 = __nm_bofs(((t_175) as i128));
t_177 = __nm_bdec(t_176);
t_178 = __nm_cat(&*(t_174), &*(t_177));
t_179 = __nm_cat(&*(t_178), &*(Arc::<str>::from(" ")));
t_180 = r_123.f_0.clone();
t_181 = __nm_cat(&*(t_179), &*(t_180));
t_182 = __nm_cat(&*(t_181), &*(x_145));
t_183 = r_158.f_0.clone();
t_184 = __nm_cat(&*(t_182), &*(t_183));
t_185 = r_168.f_0.clone();
t_186 = __nm_cat(&*(t_184), &*(t_185));
return Tstd_Tuple2_6bb4b856 { f_0: t_186, ..r_168 };
}

pub fn k_strata_verification_lean_diff_ledger_pos_af308a1f(mut a0: Tstrata_verification_lean_diff_Lcg) -> Tstd_Tuple2_152e8e6e {
let mut t_0: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_1: u64 = 0u64;
let mut t_2: u8 = 0u8;
let mut t_3: u64 = 0u64;
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: u64 = 0u64;
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: u8 = 0u8;
let mut r_10: u64 = 0u64;
let mut r_11: u64 = 0u64;
let mut x_12: u64 = 0u64;
let mut x_13: u64 = 0u64;
let mut t_14: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_15: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_16: u64 = 0u64;
let mut t_17: u8 = 0u8;
let mut t_18: u64 = 0u64;
let mut t_19: u8 = 0u8;
let mut t_20: u64 = 0u64;
let mut t_21: u8 = 0u8;
let mut t_22: u64 = 0u64;
let mut t_23: u8 = 0u8;
let mut t_24: u8 = 0u8;
let mut t_25: u64 = 0u64;
let mut t_26: u8 = 0u8;
let mut t_27: u8 = 0u8;
let mut t_28: u8 = 0u8;
let mut t_29: u64 = 0u64;
let mut t_30: u64 = 0u64;
let mut t_31: u8 = 0u8;
let mut t_32: u64 = 0u64;
let mut r_33: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut r_34: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut r_35: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut r_36: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut r_37: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut x_38: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut t_39: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_40: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_41: u64 = 0u64;
let mut t_42: u8 = 0u8;
let mut t_43: u8 = 0u8;
let mut t_44: u64 = 0u64;
let mut t_45: u8 = 0u8;
let mut t_46: u8 = 0u8;
let mut t_47: u8 = 0u8;
let mut t_48: u64 = 0u64;
let mut t_49: u8 = 0u8;
let mut t_50: u8 = 0u8;
let mut t_51: u64 = 0u64;
let mut t_52: u8 = 0u8;
let mut t_53: u8 = 0u8;
let mut t_54: u8 = 0u8;
let mut r_55: u64 = 0u64;
let mut r_56: u64 = 0u64;
let mut x_57: u64 = 0u64;
let mut x_58: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_59: Big = Big::default();
let mut t_60: Big = Big::default();
let mut t_61: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_62: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_63: Tstd_Tuple2_15f49440 = Tstd_Tuple2_15f49440::__nm_zero();
let mut t_64: Tstd_Tuple2_15f49440 = Tstd_Tuple2_15f49440::__nm_zero();
let mut t_65: Big = Big::default();
let mut t_66: u64 = 0u64;
let mut t_67: u64 = 0u64;
let mut t_69: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_70: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_71: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut x_73: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_74: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_75: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_76: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_77: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_78: u64 = 0u64;
let mut t_79: Tstd_Tuple2_96f9e85c = Tstd_Tuple2_96f9e85c::__nm_zero();
let mut t_80: i64 = 0i64;
let mut t_81: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_82: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_83: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_84: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut t_85: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
t_0 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(a0, 20u64);
t_1 = t_0.f_0.clone();
t_2 = (((t_1) == (0u64)) as u8);
if (t_2) != 0 {
r_11 = 3u64;
} else {
t_3 = t_0.f_0.clone();
t_4 = (((t_3) < (1u64)) as u8);
t_5 = ((t_4) ^ (1u8));
t_6 = t_0.f_0.clone();
t_7 = (((3u64) < (t_6)) as u8);
t_8 = ((t_7) ^ (1u8));
t_9 = ((t_5) & (t_8));
if (t_9) != 0 {
r_10 = 2u64;
} else {
r_10 = 1u64;
}
r_11 = r_10;
}
x_12 = r_11;
x_13 = k_strata_verification_lean_diff_home_of_1aea1bc5(x_12);
t_14 = t_0.f_1.clone();
t_15 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_14, 20u64);
t_16 = t_15.f_0.clone();
t_17 = (((t_16) == (0u64)) as u8);
if (t_17) != 0 {
r_37 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C1) };
} else {
t_18 = t_15.f_0.clone();
t_19 = (((t_18) == (1u64)) as u8);
if (t_19) != 0 {
r_36 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C2) };
} else {
t_20 = t_15.f_0.clone();
t_21 = (((t_20) == (2u64)) as u8);
if (t_21) != 0 {
r_35 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(999u64)) };
} else {
t_22 = t_15.f_0.clone();
t_23 = (((t_22) < (3u64)) as u8);
t_24 = ((t_23) ^ (1u8));
t_25 = t_15.f_0.clone();
t_26 = (((5u64) < (t_25)) as u8);
t_27 = ((t_26) ^ (1u8));
t_28 = ((t_24) & (t_27));
if (t_28) != 0 {
t_29 = (x_13).wrapping_add(1u64);
r_34 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(t_29)) };
} else {
t_30 = t_15.f_0.clone();
t_31 = (((t_30) == (6u64)) as u8);
if (t_31) != 0 {
t_32 = (x_13).wrapping_add(2u64);
r_33 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(t_32)) };
} else {
r_33 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(x_13)) };
}
r_34 = r_33;
}
r_35 = r_34;
}
r_36 = r_35;
}
r_37 = r_36;
}
x_38 = r_37;
t_39 = t_15.f_1.clone();
t_40 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_39, 10u64);
t_41 = t_40.f_0.clone();
t_42 = (((t_41) < (0u64)) as u8);
t_43 = ((t_42) ^ (1u8));
t_44 = t_40.f_0.clone();
t_45 = (((6u64) < (t_44)) as u8);
t_46 = ((t_45) ^ (1u8));
t_47 = ((t_43) & (t_46));
if (t_47) != 0 {
r_56 = 1u64;
} else {
t_48 = t_40.f_0.clone();
t_49 = (((t_48) < (7u64)) as u8);
t_50 = ((t_49) ^ (1u8));
t_51 = t_40.f_0.clone();
t_52 = (((8u64) < (t_51)) as u8);
t_53 = ((t_52) ^ (1u8));
t_54 = ((t_50) & (t_53));
if (t_54) != 0 {
r_55 = 2u64;
} else {
r_55 = 3u64;
}
r_56 = r_55;
}
x_57 = r_56;
x_58 = Arc::new(Vec::<Arc<str>>::new());
t_59 = Big::S(0i64);
t_60 = __nm_bofu(((x_57) as u128));
t_61 = k_std_array_range_b5e8a0dd_u(t_59, t_60);
t_62 = t_40.f_1.clone();
t_63 = Tstd_Tuple2_15f49440 { f_0: t_62, f_1: x_58 };
t_64 = t_63;
t_66 = 0u64;
t_67 = (t_61.len() as u64);
'l_L_68: loop {
__nm_tick("strata.verification.lean_diff.ledger_post_op");
if ((((t_66) >= (t_67)) as u8)) != 0 {
break 'l_L_68;
} else {
}
t_65 = t_61[__nm_ix(t_66)].clone();
t_69 = t_64.f_0.clone();
t_70 = k_strata_verification_lean_diff_ledger_pos_ab236743_u(t_69, x_13);
t_71 = t_64.f_1.clone();
t_72 = t_70.f_0.clone();
x_73 = { let mut __t = t_71; let __v = t_72; __nm_push("strata.verification.lean_diff.ledger_post_op", &mut __t, __v); __t };
t_74 = t_70.f_1.clone();
t_64 = Tstd_Tuple2_15f49440 { f_0: t_74, f_1: x_73 };
t_66 = (t_66).wrapping_add(1u64);
}
t_75 = t_64.f_0.clone();
t_76 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_75, 12u64);
t_77 = t_76.f_1.clone();
t_78 = t_76.f_0.clone();
t_79 = k_strata_verification_lean_diff_ledger_tim_c17acb1e_u(t_77, t_78);
t_80 = t_79.f_0.clone();
t_81 = t_64.f_1.clone();
t_82 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C25(t_80, t_81)) };
t_83 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_84 = Tstrata_verification_lean_diff_Op { f_0: x_12, f_1: x_38, f_2: 1u64, f_3: t_82, f_4: t_83 };
t_85 = t_79.f_1.clone();
return Tstd_Tuple2_152e8e6e { f_0: t_84, f_1: t_85 };
}

pub fn k_strata_verification_lean_diff_ledger_rea_cb1e53dc(mut a0: Tstrata_verification_lean_diff_Lcg) -> Tstd_Tuple2_152e8e6e {
let mut t_0: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_1: u64 = 0u64;
let mut t_2: u8 = 0u8;
let mut t_3: u64 = 0u64;
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: u64 = 0u64;
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: u8 = 0u8;
let mut r_10: u64 = 0u64;
let mut r_11: u64 = 0u64;
let mut x_12: u64 = 0u64;
let mut x_13: u64 = 0u64;
let mut t_14: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_15: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_16: u64 = 0u64;
let mut t_17: u8 = 0u8;
let mut t_18: u64 = 0u64;
let mut t_19: u8 = 0u8;
let mut t_20: u64 = 0u64;
let mut t_21: u8 = 0u8;
let mut t_22: u64 = 0u64;
let mut t_23: u8 = 0u8;
let mut t_24: u8 = 0u8;
let mut t_25: u64 = 0u64;
let mut t_26: u8 = 0u8;
let mut t_27: u8 = 0u8;
let mut t_28: u8 = 0u8;
let mut t_29: u64 = 0u64;
let mut t_30: u8 = 0u8;
let mut t_31: u8 = 0u8;
let mut t_32: u64 = 0u64;
let mut t_33: u8 = 0u8;
let mut t_34: u8 = 0u8;
let mut t_35: u8 = 0u8;
let mut t_36: u64 = 0u64;
let mut t_37: u64 = 0u64;
let mut t_38: u8 = 0u8;
let mut t_39: u8 = 0u8;
let mut t_40: u64 = 0u64;
let mut t_41: u8 = 0u8;
let mut t_42: u8 = 0u8;
let mut t_43: u8 = 0u8;
let mut t_44: u64 = 0u64;
let mut t_45: u64 = 0u64;
let mut r_46: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut r_47: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut r_48: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut r_49: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut r_50: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut r_51: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut x_52: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut t_53: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_54: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_55: u64 = 0u64;
let mut t_56: u8 = 0u8;
let mut t_57: u8 = 0u8;
let mut t_58: u64 = 0u64;
let mut t_59: u8 = 0u8;
let mut t_60: u8 = 0u8;
let mut t_61: u8 = 0u8;
let mut t_62: u64 = 0u64;
let mut t_63: u8 = 0u8;
let mut t_64: u8 = 0u8;
let mut t_65: u64 = 0u64;
let mut t_66: u8 = 0u8;
let mut t_67: u8 = 0u8;
let mut t_68: u8 = 0u8;
let mut t_69: u64 = 0u64;
let mut t_70: u8 = 0u8;
let mut t_71: u8 = 0u8;
let mut t_72: u64 = 0u64;
let mut t_73: u8 = 0u8;
let mut t_74: u8 = 0u8;
let mut t_75: u8 = 0u8;
let mut r_76: u64 = 0u64;
let mut r_77: u64 = 0u64;
let mut r_78: u64 = 0u64;
let mut x_79: u64 = 0u64;
let mut t_80: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_81: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_82: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_83: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_84: u64 = 0u64;
let mut t_85: u8 = 0u8;
let mut r_86: Arc<str> = Arc::<str>::from("");
let mut x_87: Arc<str> = Arc::<str>::from("");
let mut t_88: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_89: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_90: u64 = 0u64;
let mut x_91: u8 = 0u8;
let mut t_92: Arc<str> = Arc::<str>::from("");
let mut t_93: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_94: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_95: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut t_96: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
t_0 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(a0, 20u64);
t_1 = t_0.f_0.clone();
t_2 = (((t_1) == (0u64)) as u8);
if (t_2) != 0 {
r_11 = 3u64;
} else {
t_3 = t_0.f_0.clone();
t_4 = (((t_3) < (1u64)) as u8);
t_5 = ((t_4) ^ (1u8));
t_6 = t_0.f_0.clone();
t_7 = (((2u64) < (t_6)) as u8);
t_8 = ((t_7) ^ (1u8));
t_9 = ((t_5) & (t_8));
if (t_9) != 0 {
r_10 = 2u64;
} else {
r_10 = 1u64;
}
r_11 = r_10;
}
x_12 = r_11;
x_13 = k_strata_verification_lean_diff_home_of_1aea1bc5(x_12);
t_14 = t_0.f_1.clone();
t_15 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_14, 20u64);
t_16 = t_15.f_0.clone();
t_17 = (((t_16) == (0u64)) as u8);
if (t_17) != 0 {
r_51 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C1) };
} else {
t_18 = t_15.f_0.clone();
t_19 = (((t_18) == (1u64)) as u8);
if (t_19) != 0 {
r_50 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C2) };
} else {
t_20 = t_15.f_0.clone();
t_21 = (((t_20) == (2u64)) as u8);
if (t_21) != 0 {
r_49 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(999u64)) };
} else {
t_22 = t_15.f_0.clone();
t_23 = (((t_22) < (3u64)) as u8);
t_24 = ((t_23) ^ (1u8));
t_25 = t_15.f_0.clone();
t_26 = (((8u64) < (t_25)) as u8);
t_27 = ((t_26) ^ (1u8));
t_28 = ((t_24) & (t_27));
if (t_28) != 0 {
r_48 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(x_13)) };
} else {
t_29 = t_15.f_0.clone();
t_30 = (((t_29) < (9u64)) as u8);
t_31 = ((t_30) ^ (1u8));
t_32 = t_15.f_0.clone();
t_33 = (((14u64) < (t_32)) as u8);
t_34 = ((t_33) ^ (1u8));
t_35 = ((t_31) & (t_34));
if (t_35) != 0 {
t_36 = (x_13).wrapping_add(1u64);
r_47 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(t_36)) };
} else {
t_37 = t_15.f_0.clone();
t_38 = (((t_37) < (15u64)) as u8);
t_39 = ((t_38) ^ (1u8));
t_40 = t_15.f_0.clone();
t_41 = (((16u64) < (t_40)) as u8);
t_42 = ((t_41) ^ (1u8));
t_43 = ((t_39) & (t_42));
if (t_43) != 0 {
t_44 = (x_13).wrapping_add(2u64);
r_46 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(t_44)) };
} else {
t_45 = (x_13).wrapping_add(3u64);
r_46 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(t_45)) };
}
r_47 = r_46;
}
r_48 = r_47;
}
r_49 = r_48;
}
r_50 = r_49;
}
r_51 = r_50;
}
x_52 = r_51;
t_53 = t_15.f_1.clone();
t_54 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_53, 10u64);
t_55 = t_54.f_0.clone();
t_56 = (((t_55) < (0u64)) as u8);
t_57 = ((t_56) ^ (1u8));
t_58 = t_54.f_0.clone();
t_59 = (((3u64) < (t_58)) as u8);
t_60 = ((t_59) ^ (1u8));
t_61 = ((t_57) & (t_60));
if (t_61) != 0 {
r_78 = 1u64;
} else {
t_62 = t_54.f_0.clone();
t_63 = (((t_62) < (4u64)) as u8);
t_64 = ((t_63) ^ (1u8));
t_65 = t_54.f_0.clone();
t_66 = (((5u64) < (t_65)) as u8);
t_67 = ((t_66) ^ (1u8));
t_68 = ((t_64) & (t_67));
if (t_68) != 0 {
r_77 = 2u64;
} else {
t_69 = t_54.f_0.clone();
t_70 = (((t_69) < (6u64)) as u8);
t_71 = ((t_70) ^ (1u8));
t_72 = t_54.f_0.clone();
t_73 = (((8u64) < (t_72)) as u8);
t_74 = ((t_73) ^ (1u8));
t_75 = ((t_71) & (t_74));
if (t_75) != 0 {
r_76 = 3u64;
} else {
r_76 = 4u64;
}
r_77 = r_76;
}
r_78 = r_77;
}
x_79 = r_78;
t_80 = t_54.f_1.clone();
t_81 = k_strata_verification_lean_diff_ledger_own_1e31f20a_u(t_80, x_13);
t_82 = t_81.f_1.clone();
t_83 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_82, 6u64);
t_84 = t_83.f_0.clone();
t_85 = (((t_84) == (0u64)) as u8);
if (t_85) != 0 {
r_86 = Arc::<str>::from("s1");
} else {
r_86 = Arc::<str>::from("");
}
x_87 = r_86;
t_88 = t_83.f_1.clone();
t_89 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_88, 3u64);
t_90 = t_89.f_0.clone();
x_91 = (((t_90) == (0u64)) as u8);
t_92 = t_81.f_0.clone();
t_93 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C28(x_79, t_92, x_87, x_91)) };
t_94 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_95 = Tstrata_verification_lean_diff_Op { f_0: x_12, f_1: x_52, f_2: 1u64, f_3: t_93, f_4: t_94 };
t_96 = t_89.f_1.clone();
return Tstd_Tuple2_152e8e6e { f_0: t_95, f_1: t_96 };
}

pub fn k_strata_verification_lean_diff_ledger_rep_51e6493a_u(mut a0: Tstrata_verification_lean_diff_Lcg, mut a1: Tstrata_verification_lean_diff_Op, mut a2: i64, mut a3: Arc<Vec<Arc<str>>>) -> Tstd_Tuple2_152e8e6e {
let mut t_0: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_1: u64 = 0u64;
let mut x_2: u8 = 0u8;
let mut t_3: u64 = 0u64;
let mut t_4: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: Big = Big::default();
let mut t_7: i64 = 0i64;
let mut t_8: i64 = 0i64;
let mut t_161: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_162: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_163: u64 = 0u64;
let mut t_164: u64 = 0u64;
let mut t_166: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_167: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_168: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut t_169: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
t_0 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(a0, 2u64);
t_1 = t_0.f_0.clone();
x_2 = (((t_1) == (0u64)) as u8);
t_3 = a1.f_0.clone();
t_4 = a1.f_1.clone();
t_5 = a1.f_2.clone();
t_6 = Big::S(3600000i64);
if (((__nm_blt(t_6.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_6.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_repeat", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_7 = ((__nm_btos(t_6)) as i64);
t_8 = (a2).wrapping_add(t_7);
t_161 = { let __c0 = x_2; (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_verification_lean_diff_ledger_rep_51e6493a_u_l_9(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_162 = Arc::new(Vec::<Arc<str>>::new());
t_163 = 0u64;
t_164 = (a3.len() as u64);
'l_L_165: loop {
__nm_tick("strata.verification.lean_diff.ledger_repeat");
if ((((t_163) >= (t_164)) as u8)) != 0 {
break 'l_L_165;
} else {
}
{ let __v = (&*(t_161.clone()))(a3[__nm_ix(t_163)].clone()); __nm_push("strata.verification.lean_diff.ledger_repeat", &mut t_162, __v); }
t_163 = (t_163).wrapping_add(1u64);
}
t_166 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C25(t_8, t_162)) };
t_167 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_168 = Tstrata_verification_lean_diff_Op { f_0: t_3, f_1: t_4, f_2: t_5, f_3: t_166, f_4: t_167 };
t_169 = t_0.f_1.clone();
return Tstd_Tuple2_152e8e6e { f_0: t_168, f_1: t_169 };
}

pub fn k_strata_verification_lean_diff_ledger_rep_51e6493a_u_l_9(mut cp_159: u8, mut a0: Arc<str>) -> Arc<str> {
let mut x_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_13: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_14: Big = Big::default();
let mut t_15: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut t_16: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut t_17: Big = Big::default();
let mut t_18: u64 = 0u64;
let mut t_19: u64 = 0u64;
let mut t_21: Big = Big::default();
let mut t_22: u8 = 0u8;
let mut t_23: u8 = 0u8;
let mut t_24: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut t_29: u64 = 0u64;
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_32: Big = Big::default();
let mut t_33: Big = Big::default();
let mut r_34: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut t_35: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut t_40: u64 = 0u64;
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut x_42: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_43: Big = Big::default();
let mut t_44: Big = Big::default();
let mut t_45: u8 = 0u8;
let mut t_46: Big = Big::default();
let mut t_47: Big = Big::default();
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Big = Big::default();
let mut t_50: Big = Big::default();
let mut x_51: u8 = 0u8;
let mut t_52: Big = Big::default();
let mut t_53: Big = Big::default();
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut x_55: Big = Big::default();
let mut t_56: Big = Big::default();
let mut t_57: Big = Big::default();
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Big = Big::default();
let mut t_60: Big = Big::default();
let mut x_61: u8 = 0u8;
let mut x_62: u8 = 0u8;
let mut x_63: u8 = 0u8;
let mut t_64: u8 = 0u8;
let mut r_65: Big = Big::default();
let mut x_66: Big = Big::default();
let mut x_67: u8 = 0u8;
let mut t_68: u8 = 0u8;
let mut t_69: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_70: Big = Big::default();
let mut t_71: Tstd_Tuple2_1cc43dc5 = Tstd_Tuple2_1cc43dc5::__nm_zero();
let mut t_72: Tstd_Tuple2_1cc43dc5 = Tstd_Tuple2_1cc43dc5::__nm_zero();
let mut t_73: Big = Big::default();
let mut t_74: u64 = 0u64;
let mut t_75: u64 = 0u64;
let mut t_77: Big = Big::default();
let mut t_78: Big = Big::default();
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut t_80: Big = Big::default();
let mut t_81: u8 = 0u8;
let mut t_82: Big = Big::default();
let mut t_83: Big = Big::default();
let mut x_84: Big = Big::default();
let mut t_85: u8 = 0u8;
let mut t_86: Big = Big::default();
let mut t_87: u8 = 0u8;
let mut t_88: u8 = 0u8;
let mut t_89: Big = Big::default();
let mut t_90: u8 = 0u8;
let mut t_91: u8 = 0u8;
let mut t_92: u8 = 0u8;
let mut t_93: u8 = 0u8;
let mut t_94: Big = Big::default();
let mut t_95: Big = Big::default();
let mut t_96: Big = Big::default();
let mut t_97: Big = Big::default();
let mut t_98: u8 = 0u8;
let mut t_99: Big = Big::default();
let mut r_100: Big = Big::default();
let mut x_101: Big = Big::default();
let mut t_102: Big = Big::default();
let mut r_103: Big = Big::default();
let mut t_104: Big = Big::default();
let mut t_105: Big = Big::default();
let mut t_106: u8 = 0u8;
let mut t_107: u8 = 0u8;
let mut t_108: Big = Big::default();
let mut t_109: Big = Big::default();
let mut r_110: Big = Big::default();
let mut t_111: u8 = 0u8;
let mut t_112: u8 = 0u8;
let mut t_113: u8 = 0u8;
let mut t_114: Big = Big::default();
let mut r_115: Big = Big::default();
let mut r_116: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut r_117: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut r_118: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut r_119: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut x_120: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut r_121: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut x_122: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut v_123: Big = Big::default();
let mut t_124: Big = Big::default();
let mut t_125: Big = Big::default();
let mut t_126: u8 = 0u8;
let mut t_127: Big = Big::default();
let mut r_128: Big = Big::default();
let mut x_129: Big = Big::default();
let mut t_130: Big = Big::default();
let mut t_131: Big = Big::default();
let mut t_132: u8 = 0u8;
let mut t_133: u8 = 0u8;
let mut t_134: Big = Big::default();
let mut t_135: u8 = 0u8;
let mut t_136: u8 = 0u8;
let mut t_137: u8 = 0u8;
let mut t_138: Big = Big::default();
let mut t_139: Arc<str> = Arc::<str>::from("");
let mut t_140: Big = Big::default();
let mut t_141: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_142: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_143: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_144: Arc<str> = Arc::<str>::from("");
let mut t_145: u64 = 0u64;
let mut t_146: u64 = 0u64;
let mut v_148: Arc<str> = Arc::<str>::from("");
let mut t_149: Arc<str> = Arc::<str>::from("");
let mut t_150: Arc<str> = Arc::<str>::from("");
let mut r_151: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_152: Arc<str> = Arc::<str>::from("");
let mut r_153: Arc<str> = Arc::<str>::from("");
let mut x_154: Arc<str> = Arc::<str>::from("");
let mut r_155: Arc<str> = Arc::<str>::from("");
let mut r_156: Arc<str> = Arc::<str>::from("");
let mut r_157: Arc<str> = Arc::<str>::from("");
let mut x_158: Arc<str> = Arc::<str>::from("");
let mut r_160: Arc<str> = Arc::<str>::from("");
x_10 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
t_11 = Big::S(0i64);
t_12 = k_std_array_range_b5e8a0dd_u(t_11, x_10.clone());
t_13 = Arc::new(Vec::<Arc<str>>::new());
t_14 = Big::S(0i64);
t_15 = Tstd_Tuple2_809a89e4 { f_0: t_13, f_1: t_14 };
t_16 = t_15;
t_18 = 0u64;
t_19 = (t_12.len() as u64);
'l_L_20: loop {
__nm_tick("strata.verification.lean_diff.ledger_repeat");
if ((((t_18) >= (t_19)) as u8)) != 0 {
break 'l_L_20;
} else {
}
t_17 = t_12[__nm_ix(t_18)].clone();
t_21 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
if (((__nm_blt(t_17.clone(), Big::S(0i64))) | (__nm_ble(t_21, t_17.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_repeat", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_22 = __nm_sbat(&*(a0.clone()), ((__nm_btos(t_17.clone())) as u64));
t_23 = (((t_22) == (32u8)) as u8);
if (t_23) != 0 {
t_24 = t_16.f_0.clone();
t_25 = t_16.f_1.clone();
t_26 = t_16.f_1.clone();
t_27 = __nm_bsub(t_17.clone(), t_26);
t_28 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
if (((__nm_blt(t_25.clone(), Big::S(0i64))) | (((__nm_blt(t_27.clone(), Big::S(0i64))) | (((__nm_blt(t_28.clone(), t_25.clone())) | (__nm_blt(__nm_bsub(t_28.clone(), t_25.clone()), t_27.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_repeat", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_29 = (((__nm_btos(t_25.clone())) as u64)).wrapping_add(((__nm_btos(t_27.clone())) as u64));
if ((((((__nm_sbound(&*(a0.clone()), ((__nm_btos(t_25.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(a0.clone()), t_29)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_repeat", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_30 = __nm_sslice(&*(a0.clone()), ((__nm_btos(t_25)) as u64), ((__nm_btos(t_27)) as u64));
t_31 = { let mut __t = t_24; let __v = t_30; __nm_push("strata.verification.lean_diff.ledger_repeat", &mut __t, __v); __t };
t_32 = Big::S(1i64);
t_33 = __nm_badd(t_17, t_32);
r_34 = Tstd_Tuple2_809a89e4 { f_0: t_31, f_1: t_33 };
} else {
r_34 = t_16;
}
t_16 = r_34;
t_18 = (t_18).wrapping_add(1u64);
}
t_35 = t_16.f_0.clone();
t_36 = t_16.f_1.clone();
t_37 = t_16.f_1.clone();
t_38 = __nm_bsub(x_10, t_37);
t_39 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
if (((__nm_blt(t_36.clone(), Big::S(0i64))) | (((__nm_blt(t_38.clone(), Big::S(0i64))) | (((__nm_blt(t_39.clone(), t_36.clone())) | (__nm_blt(__nm_bsub(t_39.clone(), t_36.clone()), t_38.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_repeat", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_40 = (((__nm_btos(t_36.clone())) as u64)).wrapping_add(((__nm_btos(t_38.clone())) as u64));
if ((((((__nm_sbound(&*(a0.clone()), ((__nm_btos(t_36.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(a0.clone()), t_40)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_repeat", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_41 = __nm_sslice(&*(a0.clone()), ((__nm_btos(t_36)) as u64), ((__nm_btos(t_38)) as u64));
x_42 = { let mut __t = t_35; let __v = t_41; __nm_push("strata.verification.lean_diff.ledger_repeat", &mut __t, __v); __t };
t_43 = Big::S(2i64);
t_44 = __nm_bofu((((x_42.len() as u64)) as u128));
t_45 = __nm_blt(t_43, t_44);
if (t_45) != 0 {
t_46 = Big::S(2i64);
t_47 = __nm_bofu((((x_42.len() as u64)) as u128));
if (((__nm_blt(t_46.clone(), Big::S(0i64))) | (__nm_ble(t_47, t_46.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_repeat", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_48 = x_42[__nm_ix(((__nm_btos(t_46)) as u64))].clone();
t_49 = __nm_bofu(((__nm_sblen(&*(t_48))) as u128));
t_50 = Big::S(0i64);
x_51 = __nm_beq(t_49, t_50);
if (x_51) != 0 {
r_119 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C0) };
} else {
t_52 = Big::S(2i64);
t_53 = __nm_bofu((((x_42.len() as u64)) as u128));
if (((__nm_blt(t_52.clone(), Big::S(0i64))) | (__nm_ble(t_53, t_52.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_repeat", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_54 = x_42[__nm_ix(((__nm_btos(t_52)) as u64))].clone();
x_55 = __nm_bofu(((__nm_sblen(&*(t_54))) as u128));
t_56 = Big::S(2i64);
t_57 = __nm_bofu((((x_42.len() as u64)) as u128));
if (((__nm_blt(t_56.clone(), Big::S(0i64))) | (__nm_ble(t_57, t_56.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_repeat", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_58 = x_42[__nm_ix(((__nm_btos(t_56)) as u64))].clone();
t_59 = Big::S(0i64);
t_60 = __nm_bofu(((__nm_sblen(&*(t_58.clone()))) as u128));
if (((__nm_blt(t_59.clone(), Big::S(0i64))) | (__nm_ble(t_60, t_59.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_repeat", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
x_61 = __nm_sbat(&*(t_58), ((__nm_btos(t_59)) as u64));
x_62 = (((x_61) == (45u8)) as u8);
x_63 = (((x_61) == (43u8)) as u8);
t_64 = ((x_62) | (x_63));
if (t_64) != 0 {
r_65 = Big::S(1i64);
} else {
r_65 = Big::S(0i64);
}
x_66 = r_65;
x_67 = __nm_blt(x_66.clone(), x_55.clone());
t_68 = ((x_67) ^ (1u8));
if (t_68) != 0 {
r_118 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C0) };
} else {
t_69 = k_std_array_range_b5e8a0dd_u(x_66, x_55);
t_70 = Big::S(0i64);
t_71 = Tstd_Tuple2_1cc43dc5 { f_0: 1u8, f_1: t_70 };
t_72 = t_71;
t_74 = 0u64;
t_75 = (t_69.len() as u64);
'l_L_76: loop {
__nm_tick("strata.verification.lean_diff.ledger_repeat");
if ((((t_74) >= (t_75)) as u8)) != 0 {
break 'l_L_76;
} else {
}
t_73 = t_69[__nm_ix(t_74)].clone();
t_77 = Big::S(2i64);
t_78 = __nm_bofu((((x_42.len() as u64)) as u128));
if (((__nm_blt(t_77.clone(), Big::S(0i64))) | (__nm_ble(t_78, t_77.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_repeat", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_79 = x_42[__nm_ix(((__nm_btos(t_77)) as u64))].clone();
t_80 = __nm_bofu(((__nm_sblen(&*(t_79.clone()))) as u128));
if (((__nm_blt(t_73.clone(), Big::S(0i64))) | (__nm_ble(t_80, t_73.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_repeat", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_81 = __nm_sbat(&*(t_79), ((__nm_btos(t_73)) as u64));
t_82 = __nm_bofu(((t_81) as u128));
t_83 = Big::S(48i64);
x_84 = __nm_bsub(t_82, t_83);
t_85 = t_72.f_0.clone();
t_86 = Big::S(0i64);
t_87 = __nm_blt(x_84.clone(), t_86);
t_88 = ((t_87) ^ (1u8));
t_89 = Big::S(9i64);
t_90 = __nm_blt(t_89, x_84.clone());
t_91 = ((t_90) ^ (1u8));
t_92 = ((t_88) & (t_91));
t_93 = ((t_85) & (t_92));
t_94 = t_72.f_1.clone();
t_95 = Big::S(10i64);
t_96 = __nm_bmul(t_94, t_95);
t_97 = __nm_badd(t_96, x_84);
t_72 = Tstd_Tuple2_1cc43dc5 { f_0: t_93, f_1: t_97 };
t_74 = (t_74).wrapping_add(1u64);
}
t_98 = t_72.f_0.clone();
if (t_98) != 0 {
if (x_62) != 0 {
t_99 = t_72.f_1.clone();
r_100 = __nm_bneg(t_99);
} else {
r_100 = t_72.f_1.clone();
}
x_101 = r_100;
if (x_62) != 0 {
t_102 = t_72.f_1.clone();
r_103 = __nm_bneg(t_102);
} else {
r_103 = t_72.f_1.clone();
}
t_104 = __nm_blit("9223372036854775808");
t_105 = __nm_bneg(t_104);
t_106 = __nm_blt(r_103, t_105);
t_107 = ((t_106) ^ (1u8));
t_108 = Big::S(9223372036854775807i64);
if (x_62) != 0 {
t_109 = t_72.f_1.clone();
r_110 = __nm_bneg(t_109);
} else {
r_110 = t_72.f_1.clone();
}
t_111 = __nm_blt(t_108, r_110);
t_112 = ((t_111) ^ (1u8));
t_113 = ((t_107) & (t_112));
if (t_113) != 0 {
if (x_62) != 0 {
t_114 = t_72.f_1.clone();
r_115 = __nm_bneg(t_114);
} else {
r_115 = t_72.f_1.clone();
}
r_116 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C1(r_115)) };
} else {
r_116 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C0) };
}
r_117 = r_116;
} else {
r_117 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C0) };
}
r_118 = r_117;
}
r_119 = r_118;
}
x_120 = r_119;
r_121 = x_120;
} else {
r_121 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C0) };
}
x_122 = r_121;
{ let __nm_s = x_122;
match &*__nm_s.v {
__nm_Tstd_Option_fe180200::C0 => {
r_157 = a0.clone();
}
__nm_Tstd_Option_fe180200::C1(__f0) => {
v_123 = __f0.clone();
t_124 = Big::S(1i64);
t_125 = __nm_bneg(t_124);
t_126 = __nm_beq(v_123.clone(), t_125);
if (t_126) != 0 {
r_128 = Big::S(2i64);
} else {
t_127 = Big::S(1i64);
r_128 = __nm_badd(v_123, t_127);
}
x_129 = r_128;
t_130 = __nm_blit("9223372036854775808");
t_131 = __nm_bneg(t_130);
t_132 = __nm_blt(x_129.clone(), t_131);
t_133 = ((t_132) ^ (1u8));
t_134 = Big::S(9223372036854775807i64);
t_135 = __nm_blt(t_134, x_129.clone());
t_136 = ((t_135) ^ (1u8));
t_137 = ((t_133) & (t_136));
if (t_137) != 0 {
t_138 = Big::S(2i64);
t_139 = __nm_bdec(x_129);
t_140 = __nm_bofu((((x_42.len() as u64)) as u128));
if (((__nm_blt(t_138.clone(), Big::S(0i64))) | (__nm_ble(t_140, t_138.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_repeat", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_141 = { let mut __t = x_42; let __i = __nm_ix(((__nm_btos(t_138)) as u64)); let __v = t_139; __nm_set("strata.verification.lean_diff.ledger_repeat", &mut __t, __i, __v); __t };
t_142 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_143 = t_142;
t_145 = 0u64;
t_146 = (t_141.len() as u64);
'l_L_147: loop {
__nm_tick("strata.verification.lean_diff.ledger_repeat");
if ((((t_145) >= (t_146)) as u8)) != 0 {
break 'l_L_147;
} else {
}
t_144 = t_141[__nm_ix(t_145)].clone();
{ let __nm_s = t_143;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_151 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_144)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_148 = __f0.clone();
t_149 = __nm_cat(&*(v_148), &*(Arc::<str>::from(" ")));
t_150 = __nm_cat(&*(t_149), &*(t_144));
r_151 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_150)) };
}
_ => {
__nm_trap();
}
}
}
t_143 = r_151;
t_145 = (t_145).wrapping_add(1u64);
}
{ let __nm_s = t_143;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_153 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_152 = __f0.clone();
r_153 = v_152;
}
_ => {
__nm_trap();
}
}
}
x_154 = r_153;
r_156 = x_154;
} else {
__nm_fail("strata.verification.lean_diff.ledger_repeat", &*(Arc::<str>::from("attempt to add with overflow")));
r_156 = r_155;
}
r_157 = r_156;
}
_ => {
__nm_trap();
}
}
}
x_158 = r_157;
if (cp_159) != 0 {
r_160 = a0;
} else {
r_160 = x_158;
}
return r_160;
}

pub fn k_strata_verification_lean_diff_ledger_tx__7e1e810d(mut a0: Tstrata_verification_lean_diff_Lcg) -> Tstd_Tuple2_152e8e6e {
let mut t_0: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_1: u64 = 0u64;
let mut t_2: u8 = 0u8;
let mut t_3: u64 = 0u64;
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: u64 = 0u64;
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: u8 = 0u8;
let mut r_10: u64 = 0u64;
let mut r_11: u64 = 0u64;
let mut x_12: u64 = 0u64;
let mut x_13: u64 = 0u64;
let mut t_14: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_15: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_16: u64 = 0u64;
let mut t_17: u8 = 0u8;
let mut t_18: u64 = 0u64;
let mut t_19: u8 = 0u8;
let mut t_20: u64 = 0u64;
let mut t_21: u8 = 0u8;
let mut t_22: u64 = 0u64;
let mut t_23: u8 = 0u8;
let mut t_24: u8 = 0u8;
let mut t_25: u64 = 0u64;
let mut t_26: u8 = 0u8;
let mut t_27: u8 = 0u8;
let mut t_28: u8 = 0u8;
let mut t_29: u64 = 0u64;
let mut t_30: u64 = 0u64;
let mut t_31: u8 = 0u8;
let mut t_32: u64 = 0u64;
let mut r_33: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut r_34: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut r_35: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut r_36: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut r_37: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut x_38: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut t_39: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_40: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_41: u64 = 0u64;
let mut x_42: u8 = 0u8;
let mut t_43: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_44: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_45: u64 = 0u64;
let mut t_46: u8 = 0u8;
let mut r_47: Arc<str> = Arc::<str>::from("");
let mut x_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_50: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_51: u64 = 0u64;
let mut t_52: u8 = 0u8;
let mut t_53: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_54: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_55: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_56: u64 = 0u64;
let mut t_57: Big = Big::default();
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_61: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_62: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_63: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_64: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_65: u64 = 0u64;
let mut t_66: u8 = 0u8;
let mut t_67: u8 = 0u8;
let mut t_68: u64 = 0u64;
let mut t_69: u8 = 0u8;
let mut t_70: u8 = 0u8;
let mut t_71: u8 = 0u8;
let mut t_72: u64 = 0u64;
let mut t_73: u8 = 0u8;
let mut t_74: u8 = 0u8;
let mut t_75: u64 = 0u64;
let mut t_76: u8 = 0u8;
let mut t_77: u8 = 0u8;
let mut t_78: u8 = 0u8;
let mut t_79: u64 = 0u64;
let mut t_80: u8 = 0u8;
let mut r_81: Arc<str> = Arc::<str>::from("");
let mut r_82: Arc<str> = Arc::<str>::from("");
let mut r_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_85: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_86: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_87: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_88: u64 = 0u64;
let mut t_89: u8 = 0u8;
let mut t_90: u64 = 0u64;
let mut t_91: u8 = 0u8;
let mut t_92: u8 = 0u8;
let mut t_93: u64 = 0u64;
let mut t_94: u8 = 0u8;
let mut t_95: u8 = 0u8;
let mut t_96: u8 = 0u8;
let mut t_97: u64 = 0u64;
let mut t_98: u8 = 0u8;
let mut t_99: u8 = 0u8;
let mut t_100: u64 = 0u64;
let mut t_101: u8 = 0u8;
let mut t_102: u8 = 0u8;
let mut t_103: u8 = 0u8;
let mut r_104: u64 = 0u64;
let mut r_105: u64 = 0u64;
let mut r_106: u64 = 0u64;
let mut x_107: u64 = 0u64;
let mut t_108: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_109: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_110: u64 = 0u64;
let mut t_111: i64 = 0i64;
let mut t_112: Big = Big::default();
let mut t_113: i64 = 0i64;
let mut x_114: i64 = 0i64;
let mut t_115: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_116: i64 = 0i64;
let mut t_117: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_118: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_119: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_120: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_121: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_122: u64 = 0u64;
let mut t_123: u8 = 0u8;
let mut t_124: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_125: Arc<str> = Arc::<str>::from("");
let mut t_126: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut t_128: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_129: Arc<str> = Arc::<str>::from("");
let mut t_130: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_131: Arc<str> = Arc::<str>::from("");
let mut r_132: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_133: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_134: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_135: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_136: u64 = 0u64;
let mut t_137: u8 = 0u8;
let mut t_138: u64 = 0u64;
let mut t_139: u8 = 0u8;
let mut t_140: u8 = 0u8;
let mut t_141: u64 = 0u64;
let mut t_142: u8 = 0u8;
let mut t_143: u8 = 0u8;
let mut t_144: u8 = 0u8;
let mut t_145: u64 = 0u64;
let mut t_146: u8 = 0u8;
let mut t_147: u8 = 0u8;
let mut t_148: u64 = 0u64;
let mut t_149: u8 = 0u8;
let mut t_150: u8 = 0u8;
let mut t_151: u8 = 0u8;
let mut r_152: u64 = 0u64;
let mut r_153: u64 = 0u64;
let mut r_154: u64 = 0u64;
let mut x_155: u64 = 0u64;
let mut x_156: Big = Big::default();
let mut x_157: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut t_158: Big = Big::default();
let mut t_159: Big = Big::default();
let mut t_160: Big = Big::default();
let mut t_161: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_162: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_163: Tstd_Tuple2_e627a190 = Tstd_Tuple2_e627a190::__nm_zero();
let mut t_164: Tstd_Tuple2_e627a190 = Tstd_Tuple2_e627a190::__nm_zero();
let mut t_165: Big = Big::default();
let mut t_166: u64 = 0u64;
let mut t_167: u64 = 0u64;
let mut t_169: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_170: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_171: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut t_172: u64 = 0u64;
let mut t_173: i64 = 0i64;
let mut t_174: Big = Big::default();
let mut t_175: i64 = 0i64;
let mut t_176: i64 = 0i64;
let mut x_177: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut t_178: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_179: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut t_180: Big = Big::default();
let mut t_181: i64 = 0i64;
let mut t_182: i64 = 0i64;
let mut t_183: i64 = 0i64;
let mut t_184: u64 = 0u64;
let mut t_185: u64 = 0u64;
let mut x_187: i64 = 0i64;
let mut t_188: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_189: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_190: i64 = 0i64;
let mut t_191: u64 = 0u64;
let mut t_192: u8 = 0u8;
let mut t_193: Big = Big::default();
let mut t_194: Big = Big::default();
let mut r_195: i64 = 0i64;
let mut x_196: i64 = 0i64;
let mut t_197: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut x_198: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut x_199: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_200: Big = Big::default();
let mut t_201: Big = Big::default();
let mut t_202: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_203: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_204: Tstd_Tuple2_15f49440 = Tstd_Tuple2_15f49440::__nm_zero();
let mut t_205: Tstd_Tuple2_15f49440 = Tstd_Tuple2_15f49440::__nm_zero();
let mut t_206: Big = Big::default();
let mut t_207: u64 = 0u64;
let mut t_208: u64 = 0u64;
let mut t_210: Big = Big::default();
let mut x_211: i64 = 0i64;
let mut t_212: Big = Big::default();
let mut t_213: Big = Big::default();
let mut t_214: u8 = 0u8;
let mut t_215: Big = Big::default();
let mut t_216: u8 = 0u8;
let mut t_217: u8 = 0u8;
let mut t_218: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_219: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_220: u64 = 0u64;
let mut t_221: u8 = 0u8;
let mut r_222: u64 = 0u64;
let mut t_223: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_224: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_225: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_226: u64 = 0u64;
let mut t_227: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_228: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_229: Arc<str> = Arc::<str>::from("");
let mut x_230: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_231: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_232: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_233: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_234: Tstd_Tuple2_5718d8bf = Tstd_Tuple2_5718d8bf::__nm_zero();
let mut t_235: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_236: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_237: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_238: u64 = 0u64;
let mut t_239: Tstd_Tuple2_96f9e85c = Tstd_Tuple2_96f9e85c::__nm_zero();
let mut t_240: i64 = 0i64;
let mut t_241: Arc<str> = Arc::<str>::from("");
let mut t_242: Arc<str> = Arc::<str>::from("");
let mut t_243: Arc<str> = Arc::<str>::from("");
let mut t_244: Arc<str> = Arc::<str>::from("");
let mut t_245: Arc<str> = Arc::<str>::from("");
let mut t_246: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_247: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_248: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_249: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut t_250: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
t_0 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(a0, 20u64);
t_1 = t_0.f_0.clone();
t_2 = (((t_1) == (0u64)) as u8);
if (t_2) != 0 {
r_11 = 3u64;
} else {
t_3 = t_0.f_0.clone();
t_4 = (((t_3) < (1u64)) as u8);
t_5 = ((t_4) ^ (1u8));
t_6 = t_0.f_0.clone();
t_7 = (((3u64) < (t_6)) as u8);
t_8 = ((t_7) ^ (1u8));
t_9 = ((t_5) & (t_8));
if (t_9) != 0 {
r_10 = 2u64;
} else {
r_10 = 1u64;
}
r_11 = r_10;
}
x_12 = r_11;
x_13 = k_strata_verification_lean_diff_home_of_1aea1bc5(x_12);
t_14 = t_0.f_1.clone();
t_15 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_14, 20u64);
t_16 = t_15.f_0.clone();
t_17 = (((t_16) == (0u64)) as u8);
if (t_17) != 0 {
r_37 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C1) };
} else {
t_18 = t_15.f_0.clone();
t_19 = (((t_18) == (1u64)) as u8);
if (t_19) != 0 {
r_36 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C2) };
} else {
t_20 = t_15.f_0.clone();
t_21 = (((t_20) == (2u64)) as u8);
if (t_21) != 0 {
r_35 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(999u64)) };
} else {
t_22 = t_15.f_0.clone();
t_23 = (((t_22) < (3u64)) as u8);
t_24 = ((t_23) ^ (1u8));
t_25 = t_15.f_0.clone();
t_26 = (((5u64) < (t_25)) as u8);
t_27 = ((t_26) ^ (1u8));
t_28 = ((t_24) & (t_27));
if (t_28) != 0 {
t_29 = (x_13).wrapping_add(1u64);
r_34 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(t_29)) };
} else {
t_30 = t_15.f_0.clone();
t_31 = (((t_30) == (6u64)) as u8);
if (t_31) != 0 {
t_32 = (x_13).wrapping_add(2u64);
r_33 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(t_32)) };
} else {
r_33 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(x_13)) };
}
r_34 = r_33;
}
r_35 = r_34;
}
r_36 = r_35;
}
r_37 = r_36;
}
x_38 = r_37;
t_39 = t_15.f_1.clone();
t_40 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_39, 5u64);
t_41 = t_40.f_0.clone();
x_42 = (((t_41) == (0u64)) as u8);
t_43 = t_40.f_1.clone();
t_44 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_43, 25u64);
t_45 = t_44.f_0.clone();
t_46 = (((t_45) == (0u64)) as u8);
if (t_46) != 0 {
r_47 = Arc::<str>::from("op=");
} else {
r_47 = Arc::<str>::from("op=pay");
}
x_48 = r_47;
t_49 = t_44.f_1.clone();
t_50 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_49, 25u64);
t_51 = t_50.f_0.clone();
t_52 = (((t_51) == (0u64)) as u8);
if (t_52) != 0 {
t_53 = t_50.f_1.clone();
r_61 = Tstd_Tuple2_6bb4b856 { f_0: Arc::<str>::from("key="), f_1: t_53 };
} else {
t_54 = t_50.f_1.clone();
t_55 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_54, 6u64);
t_56 = t_55.f_0.clone();
t_57 = __nm_bofu(((t_56) as u128));
t_58 = __nm_bdec(t_57);
t_59 = __nm_cat(&*(Arc::<str>::from("key=t")), &*(t_58));
t_60 = t_55.f_1.clone();
r_61 = Tstd_Tuple2_6bb4b856 { f_0: t_59, f_1: t_60 };
}
if (x_42) != 0 {
t_62 = r_61.f_1.clone();
r_85 = Tstd_Tuple2_6bb4b856 { f_0: Arc::<str>::from(" reason=transfer"), f_1: t_62 };
} else {
t_63 = r_61.f_1.clone();
t_64 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_63, 10u64);
t_65 = t_64.f_0.clone();
t_66 = (((t_65) < (0u64)) as u8);
t_67 = ((t_66) ^ (1u8));
t_68 = t_64.f_0.clone();
t_69 = (((4u64) < (t_68)) as u8);
t_70 = ((t_69) ^ (1u8));
t_71 = ((t_67) & (t_70));
if (t_71) != 0 {
r_83 = Arc::<str>::from("");
} else {
t_72 = t_64.f_0.clone();
t_73 = (((t_72) < (5u64)) as u8);
t_74 = ((t_73) ^ (1u8));
t_75 = t_64.f_0.clone();
t_76 = (((6u64) < (t_75)) as u8);
t_77 = ((t_76) ^ (1u8));
t_78 = ((t_74) & (t_77));
if (t_78) != 0 {
r_82 = Arc::<str>::from(" reason=pay");
} else {
t_79 = t_64.f_0.clone();
t_80 = (((t_79) == (7u64)) as u8);
if (t_80) != 0 {
r_81 = Arc::<str>::from(" reason=adjust");
} else {
r_81 = Arc::<str>::from(" reason=reverse");
}
r_82 = r_81;
}
r_83 = r_82;
}
t_84 = t_64.f_1.clone();
r_85 = Tstd_Tuple2_6bb4b856 { f_0: r_83, f_1: t_84 };
}
t_86 = r_85.f_1.clone();
t_87 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_86, 10u64);
t_88 = t_87.f_0.clone();
t_89 = (((t_88) == (0u64)) as u8);
if (t_89) != 0 {
r_106 = 3u64;
} else {
t_90 = t_87.f_0.clone();
t_91 = (((t_90) < (1u64)) as u8);
t_92 = ((t_91) ^ (1u8));
t_93 = t_87.f_0.clone();
t_94 = (((4u64) < (t_93)) as u8);
t_95 = ((t_94) ^ (1u8));
t_96 = ((t_92) & (t_95));
if (t_96) != 0 {
r_105 = 1u64;
} else {
t_97 = t_87.f_0.clone();
t_98 = (((t_97) < (5u64)) as u8);
t_99 = ((t_98) ^ (1u8));
t_100 = t_87.f_0.clone();
t_101 = (((7u64) < (t_100)) as u8);
t_102 = ((t_101) ^ (1u8));
t_103 = ((t_99) & (t_102));
if (t_103) != 0 {
r_104 = 2u64;
} else {
r_104 = 4u64;
}
r_105 = r_104;
}
r_106 = r_105;
}
x_107 = r_106;
if (x_42) != 0 {
t_108 = t_87.f_1.clone();
t_109 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_108, 60u64);
t_110 = t_109.f_0.clone();
t_111 = ((t_110) as i64);
t_112 = Big::S(1i64);
if (((__nm_blt(t_112.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_112.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_tx_op", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_113 = ((__nm_btos(t_112)) as i64);
x_114 = (t_111).wrapping_add(t_113);
t_115 = t_109.f_1.clone();
t_116 = ((0u64 as i64)).wrapping_sub(x_114);
t_117 = k_strata_verification_lean_diff_ledger_leg_9e5dbe50_u(t_115, x_13, x_107, t_116);
t_118 = t_117.f_1.clone();
t_119 = k_strata_verification_lean_diff_ledger_leg_9e5dbe50_u(t_118, x_13, x_107, x_114);
t_120 = t_119.f_1.clone();
t_121 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_120, 2u64);
t_122 = t_121.f_0.clone();
t_123 = (((t_122) == (0u64)) as u8);
if (t_123) != 0 {
t_124 = Arc::new(Vec::<Arc<str>>::new());
t_125 = t_117.f_0.clone();
t_126 = { let mut __t = t_124; let __v = t_125; __nm_push("strata.verification.lean_diff.ledger_tx_op", &mut __t, __v); __t };
t_127 = t_119.f_0.clone();
r_132 = { let mut __t = t_126; let __v = t_127; __nm_push("strata.verification.lean_diff.ledger_tx_op", &mut __t, __v); __t };
} else {
t_128 = Arc::new(Vec::<Arc<str>>::new());
t_129 = t_119.f_0.clone();
t_130 = { let mut __t = t_128; let __v = t_129; __nm_push("strata.verification.lean_diff.ledger_tx_op", &mut __t, __v); __t };
t_131 = t_117.f_0.clone();
r_132 = { let mut __t = t_130; let __v = t_131; __nm_push("strata.verification.lean_diff.ledger_tx_op", &mut __t, __v); __t };
}
t_133 = t_121.f_1.clone();
r_234 = Tstd_Tuple2_5718d8bf { f_0: r_132, f_1: t_133 };
} else {
t_134 = t_87.f_1.clone();
t_135 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_134, 10u64);
t_136 = t_135.f_0.clone();
t_137 = (((t_136) == (0u64)) as u8);
if (t_137) != 0 {
r_154 = 1u64;
} else {
t_138 = t_135.f_0.clone();
t_139 = (((t_138) < (1u64)) as u8);
t_140 = ((t_139) ^ (1u8));
t_141 = t_135.f_0.clone();
t_142 = (((6u64) < (t_141)) as u8);
t_143 = ((t_142) ^ (1u8));
t_144 = ((t_140) & (t_143));
if (t_144) != 0 {
r_153 = 2u64;
} else {
t_145 = t_135.f_0.clone();
t_146 = (((t_145) < (7u64)) as u8);
t_147 = ((t_146) ^ (1u8));
t_148 = t_135.f_0.clone();
t_149 = (((8u64) < (t_148)) as u8);
t_150 = ((t_149) ^ (1u8));
t_151 = ((t_147) & (t_150));
if (t_151) != 0 {
r_152 = 3u64;
} else {
r_152 = 4u64;
}
r_153 = r_152;
}
r_154 = r_153;
}
x_155 = r_154;
x_156 = __nm_bofu(((x_155) as u128));
x_157 = Arc::new(Vec::<i64>::new());
t_158 = Big::S(0i64);
t_159 = Big::S(1i64);
t_160 = __nm_bsub(x_156.clone(), t_159);
t_161 = k_std_array_range_b5e8a0dd_u(t_158, t_160);
t_162 = t_135.f_1.clone();
t_163 = Tstd_Tuple2_e627a190 { f_0: t_162, f_1: x_157 };
t_164 = t_163;
t_166 = 0u64;
t_167 = (t_161.len() as u64);
'l_L_168: loop {
__nm_tick("strata.verification.lean_diff.ledger_tx_op");
if ((((t_166) >= (t_167)) as u8)) != 0 {
break 'l_L_168;
} else {
}
t_165 = t_161[__nm_ix(t_166)].clone();
t_169 = t_164.f_0.clone();
t_170 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_169, 120u64);
t_171 = t_164.f_1.clone();
t_172 = t_170.f_0.clone();
t_173 = ((t_172) as i64);
t_174 = Big::S(60i64);
if (((__nm_blt(t_174.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_174.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_tx_op", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_175 = ((__nm_btos(t_174)) as i64);
t_176 = (t_173).wrapping_sub(t_175);
x_177 = { let mut __t = t_171; let __v = t_176; __nm_push("strata.verification.lean_diff.ledger_tx_op", &mut __t, __v); __t };
t_178 = t_170.f_1.clone();
t_164 = Tstd_Tuple2_e627a190 { f_0: t_178, f_1: x_177 };
t_166 = (t_166).wrapping_add(1u64);
}
t_179 = t_164.f_1.clone();
t_180 = Big::S(0i64);
if (((__nm_blt(t_180.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_180.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_tx_op", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_181 = ((__nm_btos(t_180)) as i64);
t_182 = t_181;
t_184 = 0u64;
t_185 = (t_179.len() as u64);
'l_L_186: loop {
__nm_tick("strata.verification.lean_diff.ledger_tx_op");
if ((((t_184) >= (t_185)) as u8)) != 0 {
break 'l_L_186;
} else {
}
t_183 = t_179[__nm_ix(t_184)].clone();
t_182 = (t_182).wrapping_add(t_183);
t_184 = (t_184).wrapping_add(1u64);
}
x_187 = t_182;
t_188 = t_164.f_0.clone();
t_189 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_188, 8u64);
t_190 = ((0u64 as i64)).wrapping_sub(x_187);
t_191 = t_189.f_0.clone();
t_192 = (((t_191) == (0u64)) as u8);
if (t_192) != 0 {
t_193 = Big::S(1i64);
if (((__nm_blt(t_193.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_193.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_tx_op", &*(Arc::<str>::from("i64 out of range")));
} else {
}
r_195 = ((__nm_btos(t_193)) as i64);
} else {
t_194 = Big::S(0i64);
if (((__nm_blt(t_194.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_194.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_tx_op", &*(Arc::<str>::from("i64 out of range")));
} else {
}
r_195 = ((__nm_btos(t_194)) as i64);
}
x_196 = (t_190).wrapping_add(r_195);
t_197 = t_164.f_1.clone();
x_198 = { let mut __t = t_197; let __v = x_196; __nm_push("strata.verification.lean_diff.ledger_tx_op", &mut __t, __v); __t };
x_199 = Arc::new(Vec::<Arc<str>>::new());
t_200 = Big::S(0i64);
t_201 = __nm_bofu((((x_198.len() as u64)) as u128));
t_202 = k_std_array_range_b5e8a0dd_u(t_200, t_201);
t_203 = t_189.f_1.clone();
t_204 = Tstd_Tuple2_15f49440 { f_0: t_203, f_1: x_199 };
t_205 = t_204;
t_207 = 0u64;
t_208 = (t_202.len() as u64);
'l_L_209: loop {
__nm_tick("strata.verification.lean_diff.ledger_tx_op");
if ((((t_207) >= (t_208)) as u8)) != 0 {
break 'l_L_209;
} else {
}
t_206 = t_202[__nm_ix(t_207)].clone();
t_210 = __nm_bofu((((x_198.len() as u64)) as u128));
if (((__nm_blt(t_206.clone(), Big::S(0i64))) | (__nm_ble(t_210, t_206.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_tx_op", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_211 = x_198[__nm_ix(((__nm_btos(t_206.clone())) as u64))].clone();
t_212 = Big::S(1i64);
t_213 = __nm_badd(t_206, t_212);
t_214 = __nm_beq(t_213, x_156.clone());
t_215 = Big::S(1i64);
t_216 = __nm_blt(t_215, x_156.clone());
t_217 = ((t_214) & (t_216));
if (t_217) != 0 {
t_218 = t_205.f_0.clone();
t_219 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_218, 10u64);
t_220 = t_219.f_0.clone();
t_221 = (((t_220) == (0u64)) as u8);
if (t_221) != 0 {
r_222 = 4u64;
} else {
r_222 = x_107;
}
r_224 = Tstd_Tuple2_7557765a { f_0: r_222, ..t_219 };
} else {
t_223 = t_205.f_0.clone();
r_224 = Tstd_Tuple2_7557765a { f_0: x_107, f_1: t_223 };
}
t_225 = r_224.f_1.clone();
t_226 = r_224.f_0.clone();
t_227 = k_strata_verification_lean_diff_ledger_leg_9e5dbe50_u(t_225, x_13, t_226, x_211);
t_228 = t_205.f_1.clone();
t_229 = t_227.f_0.clone();
x_230 = { let mut __t = t_228; let __v = t_229; __nm_push("strata.verification.lean_diff.ledger_tx_op", &mut __t, __v); __t };
t_231 = t_227.f_1.clone();
t_205 = Tstd_Tuple2_15f49440 { f_0: t_231, f_1: x_230 };
t_207 = (t_207).wrapping_add(1u64);
}
t_232 = t_205.f_1.clone();
t_233 = t_205.f_0.clone();
r_234 = Tstd_Tuple2_5718d8bf { f_0: t_232, f_1: t_233 };
}
t_235 = r_234.f_1.clone();
t_236 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_235, 12u64);
t_237 = t_236.f_1.clone();
t_238 = t_236.f_0.clone();
t_239 = k_strata_verification_lean_diff_ledger_tim_c17acb1e_u(t_237, t_238);
t_240 = t_239.f_0.clone();
t_241 = __nm_cat(&*(x_48), &*(Arc::<str>::from(" ")));
t_242 = r_61.f_0.clone();
t_243 = __nm_cat(&*(t_241), &*(t_242));
t_244 = r_85.f_0.clone();
t_245 = __nm_cat(&*(t_243), &*(t_244));
t_246 = r_234.f_0.clone();
t_247 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C27(t_240, t_245, t_246)) };
t_248 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_249 = Tstrata_verification_lean_diff_Op { f_0: x_12, f_1: x_38, f_2: 1u64, f_3: t_247, f_4: t_248 };
t_250 = t_239.f_1.clone();
return Tstd_Tuple2_152e8e6e { f_0: t_249, f_1: t_250 };
}

pub fn k_strata_verification_lean_diff_ledger_tx__97c8d372_u(mut a0: Tstrata_verification_lean_diff_Lcg, mut a1: Tstrata_verification_lean_diff_Op, mut a2: i64, mut a3: Arc<str>, mut a4: Arc<Vec<Arc<str>>>) -> Tstd_Tuple2_152e8e6e {
let mut t_0: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_1: u64 = 0u64;
let mut x_2: u8 = 0u8;
let mut t_3: u64 = 0u64;
let mut t_4: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: Big = Big::default();
let mut t_7: i64 = 0i64;
let mut t_8: i64 = 0i64;
let mut t_9: Big = Big::default();
let mut t_172: Arc<dyn Fn(Big) -> Arc<str>> = (Arc::new(|_p0: Big| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Big) -> Arc<str>>);
let mut t_173: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_174: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_175: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_176: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut t_177: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
t_0 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(a0, 2u64);
t_1 = t_0.f_0.clone();
x_2 = (((t_1) == (0u64)) as u8);
t_3 = a1.f_0.clone();
t_4 = a1.f_1.clone();
t_5 = a1.f_2.clone();
t_6 = Big::S(3600000i64);
if (((__nm_blt(t_6.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_6.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_tx_repeat", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_7 = ((__nm_btos(t_6)) as i64);
t_8 = (a2).wrapping_add(t_7);
t_9 = __nm_bofu((((a4.len() as u64)) as u128));
t_172 = { let __c0 = a4; let __c1 = x_2; (Arc::new(move |_a0: Big| -> Arc<str> { k_strata_verification_lean_diff_ledger_tx__97c8d372_u_l_10(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Big) -> Arc<str>>) };
t_173 = k_std_array_tabulate_359b5a43_u(t_9, t_172);
t_174 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C27(t_8, a3, t_173)) };
t_175 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_176 = Tstrata_verification_lean_diff_Op { f_0: t_3, f_1: t_4, f_2: t_5, f_3: t_174, f_4: t_175 };
t_177 = t_0.f_1.clone();
return Tstd_Tuple2_152e8e6e { f_0: t_176, f_1: t_177 };
}

pub fn k_strata_verification_lean_diff_ledger_tx__97c8d372_u_l_10(mut cp_11: Arc<Vec<Arc<str>>>, mut cp_167: u8, mut a0: Big) -> Arc<str> {
let mut t_12: Big = Big::default();
let mut x_13: Arc<str> = Arc::<str>::from("");
let mut x_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_17: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_18: Big = Big::default();
let mut t_19: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut t_20: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut t_21: Big = Big::default();
let mut t_22: u64 = 0u64;
let mut t_23: u64 = 0u64;
let mut t_25: Big = Big::default();
let mut t_26: u8 = 0u8;
let mut t_27: u8 = 0u8;
let mut t_28: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_29: Big = Big::default();
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut t_32: Big = Big::default();
let mut t_33: u64 = 0u64;
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut r_38: Tstd_Tuple2_809a89e4 = Tstd_Tuple2_809a89e4::__nm_zero();
let mut t_39: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: Big = Big::default();
let mut t_44: u64 = 0u64;
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut x_46: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_47: Big = Big::default();
let mut t_48: Big = Big::default();
let mut t_49: u8 = 0u8;
let mut t_50: Big = Big::default();
let mut t_51: Big = Big::default();
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Big = Big::default();
let mut t_54: Big = Big::default();
let mut x_55: u8 = 0u8;
let mut t_56: Big = Big::default();
let mut t_57: Big = Big::default();
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut x_59: Big = Big::default();
let mut t_60: Big = Big::default();
let mut t_61: Big = Big::default();
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Big = Big::default();
let mut t_64: Big = Big::default();
let mut x_65: u8 = 0u8;
let mut x_66: u8 = 0u8;
let mut x_67: u8 = 0u8;
let mut t_68: u8 = 0u8;
let mut r_69: Big = Big::default();
let mut x_70: Big = Big::default();
let mut x_71: u8 = 0u8;
let mut t_72: u8 = 0u8;
let mut t_73: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_74: Big = Big::default();
let mut t_75: Tstd_Tuple2_1cc43dc5 = Tstd_Tuple2_1cc43dc5::__nm_zero();
let mut t_76: Tstd_Tuple2_1cc43dc5 = Tstd_Tuple2_1cc43dc5::__nm_zero();
let mut t_77: Big = Big::default();
let mut t_78: u64 = 0u64;
let mut t_79: u64 = 0u64;
let mut t_81: Big = Big::default();
let mut t_82: Big = Big::default();
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Big = Big::default();
let mut t_85: u8 = 0u8;
let mut t_86: Big = Big::default();
let mut t_87: Big = Big::default();
let mut x_88: Big = Big::default();
let mut t_89: u8 = 0u8;
let mut t_90: Big = Big::default();
let mut t_91: u8 = 0u8;
let mut t_92: u8 = 0u8;
let mut t_93: Big = Big::default();
let mut t_94: u8 = 0u8;
let mut t_95: u8 = 0u8;
let mut t_96: u8 = 0u8;
let mut t_97: u8 = 0u8;
let mut t_98: Big = Big::default();
let mut t_99: Big = Big::default();
let mut t_100: Big = Big::default();
let mut t_101: Big = Big::default();
let mut t_102: u8 = 0u8;
let mut t_103: Big = Big::default();
let mut r_104: Big = Big::default();
let mut x_105: Big = Big::default();
let mut t_106: Big = Big::default();
let mut r_107: Big = Big::default();
let mut t_108: Big = Big::default();
let mut t_109: Big = Big::default();
let mut t_110: u8 = 0u8;
let mut t_111: u8 = 0u8;
let mut t_112: Big = Big::default();
let mut t_113: Big = Big::default();
let mut r_114: Big = Big::default();
let mut t_115: u8 = 0u8;
let mut t_116: u8 = 0u8;
let mut t_117: u8 = 0u8;
let mut t_118: Big = Big::default();
let mut r_119: Big = Big::default();
let mut r_120: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut r_121: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut r_122: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut r_123: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut x_124: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut r_125: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut x_126: Tstd_Option_fe180200 = Tstd_Option_fe180200::__nm_zero();
let mut v_127: Big = Big::default();
let mut t_128: Big = Big::default();
let mut t_129: u8 = 0u8;
let mut t_130: Big = Big::default();
let mut t_131: Big = Big::default();
let mut r_132: Big = Big::default();
let mut x_133: Big = Big::default();
let mut t_134: Big = Big::default();
let mut t_135: Big = Big::default();
let mut t_136: u8 = 0u8;
let mut t_137: u8 = 0u8;
let mut t_138: Big = Big::default();
let mut t_139: u8 = 0u8;
let mut t_140: u8 = 0u8;
let mut t_141: u8 = 0u8;
let mut t_142: Big = Big::default();
let mut t_143: Arc<str> = Arc::<str>::from("");
let mut t_144: Big = Big::default();
let mut t_145: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_146: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_147: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_148: Arc<str> = Arc::<str>::from("");
let mut t_149: u64 = 0u64;
let mut t_150: u64 = 0u64;
let mut v_152: Arc<str> = Arc::<str>::from("");
let mut t_153: Arc<str> = Arc::<str>::from("");
let mut t_154: Arc<str> = Arc::<str>::from("");
let mut r_155: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_156: Arc<str> = Arc::<str>::from("");
let mut r_157: Arc<str> = Arc::<str>::from("");
let mut x_158: Arc<str> = Arc::<str>::from("");
let mut t_159: Big = Big::default();
let mut t_160: u8 = 0u8;
let mut r_161: Arc<str> = Arc::<str>::from("");
let mut r_162: Arc<str> = Arc::<str>::from("");
let mut r_163: Arc<str> = Arc::<str>::from("");
let mut r_164: Arc<str> = Arc::<str>::from("");
let mut r_165: Arc<str> = Arc::<str>::from("");
let mut x_166: Arc<str> = Arc::<str>::from("");
let mut t_168: Big = Big::default();
let mut t_169: u8 = 0u8;
let mut t_170: u8 = 0u8;
let mut r_171: Arc<str> = Arc::<str>::from("");
t_12 = __nm_bofu((((cp_11.len() as u64)) as u128));
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_ble(t_12, a0.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_tx_repeat", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_13 = cp_11[__nm_ix(((__nm_btos(a0.clone())) as u64))].clone();
x_14 = __nm_bofu(((__nm_sblen(&*(x_13.clone()))) as u128));
t_15 = Big::S(0i64);
t_16 = k_std_array_range_b5e8a0dd_u(t_15, x_14.clone());
t_17 = Arc::new(Vec::<Arc<str>>::new());
t_18 = Big::S(0i64);
t_19 = Tstd_Tuple2_809a89e4 { f_0: t_17, f_1: t_18 };
t_20 = t_19;
t_22 = 0u64;
t_23 = (t_16.len() as u64);
'l_L_24: loop {
__nm_tick("strata.verification.lean_diff.ledger_tx_repeat");
if ((((t_22) >= (t_23)) as u8)) != 0 {
break 'l_L_24;
} else {
}
t_21 = t_16[__nm_ix(t_22)].clone();
t_25 = __nm_bofu(((__nm_sblen(&*(x_13.clone()))) as u128));
if (((__nm_blt(t_21.clone(), Big::S(0i64))) | (__nm_ble(t_25, t_21.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_tx_repeat", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_26 = __nm_sbat(&*(x_13.clone()), ((__nm_btos(t_21.clone())) as u64));
t_27 = (((t_26) == (32u8)) as u8);
if (t_27) != 0 {
t_28 = t_20.f_0.clone();
t_29 = t_20.f_1.clone();
t_30 = t_20.f_1.clone();
t_31 = __nm_bsub(t_21.clone(), t_30);
t_32 = __nm_bofu(((__nm_sblen(&*(x_13.clone()))) as u128));
if (((__nm_blt(t_29.clone(), Big::S(0i64))) | (((__nm_blt(t_31.clone(), Big::S(0i64))) | (((__nm_blt(t_32.clone(), t_29.clone())) | (__nm_blt(__nm_bsub(t_32.clone(), t_29.clone()), t_31.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_tx_repeat", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_33 = (((__nm_btos(t_29.clone())) as u64)).wrapping_add(((__nm_btos(t_31.clone())) as u64));
if ((((((__nm_sbound(&*(x_13.clone()), ((__nm_btos(t_29.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_13.clone()), t_33)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_tx_repeat", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_34 = __nm_sslice(&*(x_13.clone()), ((__nm_btos(t_29)) as u64), ((__nm_btos(t_31)) as u64));
t_35 = { let mut __t = t_28; let __v = t_34; __nm_push("strata.verification.lean_diff.ledger_tx_repeat", &mut __t, __v); __t };
t_36 = Big::S(1i64);
t_37 = __nm_badd(t_21, t_36);
r_38 = Tstd_Tuple2_809a89e4 { f_0: t_35, f_1: t_37 };
} else {
r_38 = t_20;
}
t_20 = r_38;
t_22 = (t_22).wrapping_add(1u64);
}
t_39 = t_20.f_0.clone();
t_40 = t_20.f_1.clone();
t_41 = t_20.f_1.clone();
t_42 = __nm_bsub(x_14, t_41);
t_43 = __nm_bofu(((__nm_sblen(&*(x_13.clone()))) as u128));
if (((__nm_blt(t_40.clone(), Big::S(0i64))) | (((__nm_blt(t_42.clone(), Big::S(0i64))) | (((__nm_blt(t_43.clone(), t_40.clone())) | (__nm_blt(__nm_bsub(t_43.clone(), t_40.clone()), t_42.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_tx_repeat", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_44 = (((__nm_btos(t_40.clone())) as u64)).wrapping_add(((__nm_btos(t_42.clone())) as u64));
if ((((((__nm_sbound(&*(x_13.clone()), ((__nm_btos(t_40.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_13.clone()), t_44)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_tx_repeat", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_45 = __nm_sslice(&*(x_13.clone()), ((__nm_btos(t_40)) as u64), ((__nm_btos(t_42)) as u64));
x_46 = { let mut __t = t_39; let __v = t_45; __nm_push("strata.verification.lean_diff.ledger_tx_repeat", &mut __t, __v); __t };
t_47 = Big::S(2i64);
t_48 = __nm_bofu((((x_46.len() as u64)) as u128));
t_49 = __nm_blt(t_47, t_48);
if (t_49) != 0 {
t_50 = Big::S(2i64);
t_51 = __nm_bofu((((x_46.len() as u64)) as u128));
if (((__nm_blt(t_50.clone(), Big::S(0i64))) | (__nm_ble(t_51, t_50.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_tx_repeat", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_52 = x_46[__nm_ix(((__nm_btos(t_50)) as u64))].clone();
t_53 = __nm_bofu(((__nm_sblen(&*(t_52))) as u128));
t_54 = Big::S(0i64);
x_55 = __nm_beq(t_53, t_54);
if (x_55) != 0 {
r_123 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C0) };
} else {
t_56 = Big::S(2i64);
t_57 = __nm_bofu((((x_46.len() as u64)) as u128));
if (((__nm_blt(t_56.clone(), Big::S(0i64))) | (__nm_ble(t_57, t_56.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_tx_repeat", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_58 = x_46[__nm_ix(((__nm_btos(t_56)) as u64))].clone();
x_59 = __nm_bofu(((__nm_sblen(&*(t_58))) as u128));
t_60 = Big::S(2i64);
t_61 = __nm_bofu((((x_46.len() as u64)) as u128));
if (((__nm_blt(t_60.clone(), Big::S(0i64))) | (__nm_ble(t_61, t_60.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_tx_repeat", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_62 = x_46[__nm_ix(((__nm_btos(t_60)) as u64))].clone();
t_63 = Big::S(0i64);
t_64 = __nm_bofu(((__nm_sblen(&*(t_62.clone()))) as u128));
if (((__nm_blt(t_63.clone(), Big::S(0i64))) | (__nm_ble(t_64, t_63.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_tx_repeat", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
x_65 = __nm_sbat(&*(t_62), ((__nm_btos(t_63)) as u64));
x_66 = (((x_65) == (45u8)) as u8);
x_67 = (((x_65) == (43u8)) as u8);
t_68 = ((x_66) | (x_67));
if (t_68) != 0 {
r_69 = Big::S(1i64);
} else {
r_69 = Big::S(0i64);
}
x_70 = r_69;
x_71 = __nm_blt(x_70.clone(), x_59.clone());
t_72 = ((x_71) ^ (1u8));
if (t_72) != 0 {
r_122 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C0) };
} else {
t_73 = k_std_array_range_b5e8a0dd_u(x_70, x_59);
t_74 = Big::S(0i64);
t_75 = Tstd_Tuple2_1cc43dc5 { f_0: 1u8, f_1: t_74 };
t_76 = t_75;
t_78 = 0u64;
t_79 = (t_73.len() as u64);
'l_L_80: loop {
__nm_tick("strata.verification.lean_diff.ledger_tx_repeat");
if ((((t_78) >= (t_79)) as u8)) != 0 {
break 'l_L_80;
} else {
}
t_77 = t_73[__nm_ix(t_78)].clone();
t_81 = Big::S(2i64);
t_82 = __nm_bofu((((x_46.len() as u64)) as u128));
if (((__nm_blt(t_81.clone(), Big::S(0i64))) | (__nm_ble(t_82, t_81.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_tx_repeat", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_83 = x_46[__nm_ix(((__nm_btos(t_81)) as u64))].clone();
t_84 = __nm_bofu(((__nm_sblen(&*(t_83.clone()))) as u128));
if (((__nm_blt(t_77.clone(), Big::S(0i64))) | (__nm_ble(t_84, t_77.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_tx_repeat", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_85 = __nm_sbat(&*(t_83), ((__nm_btos(t_77)) as u64));
t_86 = __nm_bofu(((t_85) as u128));
t_87 = Big::S(48i64);
x_88 = __nm_bsub(t_86, t_87);
t_89 = t_76.f_0.clone();
t_90 = Big::S(0i64);
t_91 = __nm_blt(x_88.clone(), t_90);
t_92 = ((t_91) ^ (1u8));
t_93 = Big::S(9i64);
t_94 = __nm_blt(t_93, x_88.clone());
t_95 = ((t_94) ^ (1u8));
t_96 = ((t_92) & (t_95));
t_97 = ((t_89) & (t_96));
t_98 = t_76.f_1.clone();
t_99 = Big::S(10i64);
t_100 = __nm_bmul(t_98, t_99);
t_101 = __nm_badd(t_100, x_88);
t_76 = Tstd_Tuple2_1cc43dc5 { f_0: t_97, f_1: t_101 };
t_78 = (t_78).wrapping_add(1u64);
}
t_102 = t_76.f_0.clone();
if (t_102) != 0 {
if (x_66) != 0 {
t_103 = t_76.f_1.clone();
r_104 = __nm_bneg(t_103);
} else {
r_104 = t_76.f_1.clone();
}
x_105 = r_104;
if (x_66) != 0 {
t_106 = t_76.f_1.clone();
r_107 = __nm_bneg(t_106);
} else {
r_107 = t_76.f_1.clone();
}
t_108 = __nm_blit("9223372036854775808");
t_109 = __nm_bneg(t_108);
t_110 = __nm_blt(r_107, t_109);
t_111 = ((t_110) ^ (1u8));
t_112 = Big::S(9223372036854775807i64);
if (x_66) != 0 {
t_113 = t_76.f_1.clone();
r_114 = __nm_bneg(t_113);
} else {
r_114 = t_76.f_1.clone();
}
t_115 = __nm_blt(t_112, r_114);
t_116 = ((t_115) ^ (1u8));
t_117 = ((t_111) & (t_116));
if (t_117) != 0 {
if (x_66) != 0 {
t_118 = t_76.f_1.clone();
r_119 = __nm_bneg(t_118);
} else {
r_119 = t_76.f_1.clone();
}
r_120 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C1(r_119)) };
} else {
r_120 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C0) };
}
r_121 = r_120;
} else {
r_121 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C0) };
}
r_122 = r_121;
}
r_123 = r_122;
}
x_124 = r_123;
r_125 = x_124;
} else {
r_125 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C0) };
}
x_126 = r_125;
{ let __nm_s = x_126;
match &*__nm_s.v {
__nm_Tstd_Option_fe180200::C0 => {
r_165 = x_13.clone();
}
__nm_Tstd_Option_fe180200::C1(__f0) => {
v_127 = __f0.clone();
t_128 = Big::S(0i64);
t_129 = __nm_beq(a0.clone(), t_128);
if (t_129) != 0 {
t_130 = Big::S(1i64);
r_132 = __nm_badd(v_127, t_130);
} else {
t_131 = Big::S(1i64);
r_132 = __nm_bsub(v_127, t_131);
}
x_133 = r_132;
t_134 = __nm_blit("9223372036854775808");
t_135 = __nm_bneg(t_134);
t_136 = __nm_blt(x_133.clone(), t_135);
t_137 = ((t_136) ^ (1u8));
t_138 = Big::S(9223372036854775807i64);
t_139 = __nm_blt(t_138, x_133.clone());
t_140 = ((t_139) ^ (1u8));
t_141 = ((t_137) & (t_140));
if (t_141) != 0 {
t_142 = Big::S(2i64);
t_143 = __nm_bdec(x_133);
t_144 = __nm_bofu((((x_46.len() as u64)) as u128));
if (((__nm_blt(t_142.clone(), Big::S(0i64))) | (__nm_ble(t_144, t_142.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_tx_repeat", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_145 = { let mut __t = x_46; let __i = __nm_ix(((__nm_btos(t_142)) as u64)); let __v = t_143; __nm_set("strata.verification.lean_diff.ledger_tx_repeat", &mut __t, __i, __v); __t };
t_146 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_147 = t_146;
t_149 = 0u64;
t_150 = (t_145.len() as u64);
'l_L_151: loop {
__nm_tick("strata.verification.lean_diff.ledger_tx_repeat");
if ((((t_149) >= (t_150)) as u8)) != 0 {
break 'l_L_151;
} else {
}
t_148 = t_145[__nm_ix(t_149)].clone();
{ let __nm_s = t_147;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_155 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_148)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_152 = __f0.clone();
t_153 = __nm_cat(&*(v_152), &*(Arc::<str>::from(" ")));
t_154 = __nm_cat(&*(t_153), &*(t_148));
r_155 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_154)) };
}
_ => {
__nm_trap();
}
}
}
t_147 = r_155;
t_149 = (t_149).wrapping_add(1u64);
}
{ let __nm_s = t_147;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_157 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_156 = __f0.clone();
r_157 = v_156;
}
_ => {
__nm_trap();
}
}
}
x_158 = r_157;
r_164 = x_158;
} else {
t_159 = Big::S(0i64);
t_160 = __nm_beq(a0, t_159);
if (t_160) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_tx_repeat", &*(Arc::<str>::from("attempt to add with overflow")));
r_163 = r_161;
} else {
__nm_fail("strata.verification.lean_diff.ledger_tx_repeat", &*(Arc::<str>::from("attempt to subtract with overflow")));
r_163 = r_162;
}
r_164 = r_163;
}
r_165 = r_164;
}
_ => {
__nm_trap();
}
}
}
x_166 = r_165;
t_168 = Big::S(1i64);
t_169 = __nm_blt(t_168, a0);
t_170 = ((cp_167) | (t_169));
if (t_170) != 0 {
r_171 = x_13;
} else {
r_171 = x_166;
}
return r_171;
}

pub fn k_strata_verification_lean_diff_read_calle_caf3b7f9_u(mut a0: Tstrata_verification_lean_diff_Lcg, mut a1: u64) -> Tstd_Tuple2_3af57891 {
let mut t_0: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_1: u64 = 0u64;
let mut t_2: u8 = 0u8;
let mut t_3: u64 = 0u64;
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: u64 = 0u64;
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: u8 = 0u8;
let mut t_10: u64 = 0u64;
let mut t_11: u8 = 0u8;
let mut t_12: u64 = 0u64;
let mut t_13: u8 = 0u8;
let mut t_14: u8 = 0u8;
let mut r_15: u64 = 0u64;
let mut t_16: u64 = 0u64;
let mut t_17: u8 = 0u8;
let mut t_18: u8 = 0u8;
let mut t_19: u64 = 0u64;
let mut t_20: u8 = 0u8;
let mut t_21: u8 = 0u8;
let mut t_22: u8 = 0u8;
let mut t_23: u64 = 0u64;
let mut t_24: u8 = 0u8;
let mut t_25: u8 = 0u8;
let mut t_26: u64 = 0u64;
let mut t_27: u8 = 0u8;
let mut t_28: u8 = 0u8;
let mut t_29: u8 = 0u8;
let mut t_30: u64 = 0u64;
let mut t_31: u64 = 0u64;
let mut t_32: u8 = 0u8;
let mut t_33: u8 = 0u8;
let mut t_34: u64 = 0u64;
let mut t_35: u8 = 0u8;
let mut t_36: u8 = 0u8;
let mut t_37: u8 = 0u8;
let mut t_38: u64 = 0u64;
let mut t_39: u64 = 0u64;
let mut r_40: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut r_41: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut r_42: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut r_43: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut r_44: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut r_45: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut r_46: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut t_47: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
t_0 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(a0, 20u64);
t_1 = t_0.f_0.clone();
t_2 = (((t_1) == (0u64)) as u8);
if (t_2) != 0 {
r_46 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C1) };
} else {
t_3 = t_0.f_0.clone();
t_4 = (((t_3) < (1u64)) as u8);
t_5 = ((t_4) ^ (1u8));
t_6 = t_0.f_0.clone();
t_7 = (((2u64) < (t_6)) as u8);
t_8 = ((t_7) ^ (1u8));
t_9 = ((t_5) & (t_8));
if (t_9) != 0 {
r_45 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C2) };
} else {
t_10 = t_0.f_0.clone();
t_11 = (((t_10) == (3u64)) as u8);
if (t_11) != 0 {
r_44 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(999u64)) };
} else {
t_12 = t_0.f_0.clone();
t_13 = (((t_12) == (4u64)) as u8);
if (t_13) != 0 {
t_14 = (((a1) == (100u64)) as u8);
if (t_14) != 0 {
r_15 = 201u64;
} else {
r_15 = 101u64;
}
r_43 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(r_15)) };
} else {
t_16 = t_0.f_0.clone();
t_17 = (((t_16) < (5u64)) as u8);
t_18 = ((t_17) ^ (1u8));
t_19 = t_0.f_0.clone();
t_20 = (((7u64) < (t_19)) as u8);
t_21 = ((t_20) ^ (1u8));
t_22 = ((t_18) & (t_21));
if (t_22) != 0 {
r_42 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(a1)) };
} else {
t_23 = t_0.f_0.clone();
t_24 = (((t_23) < (8u64)) as u8);
t_25 = ((t_24) ^ (1u8));
t_26 = t_0.f_0.clone();
t_27 = (((10u64) < (t_26)) as u8);
t_28 = ((t_27) ^ (1u8));
t_29 = ((t_25) & (t_28));
if (t_29) != 0 {
t_30 = (a1).wrapping_add(1u64);
r_41 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(t_30)) };
} else {
t_31 = t_0.f_0.clone();
t_32 = (((t_31) < (11u64)) as u8);
t_33 = ((t_32) ^ (1u8));
t_34 = t_0.f_0.clone();
t_35 = (((15u64) < (t_34)) as u8);
t_36 = ((t_35) ^ (1u8));
t_37 = ((t_33) & (t_36));
if (t_37) != 0 {
t_38 = (a1).wrapping_add(2u64);
r_40 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(t_38)) };
} else {
t_39 = (a1).wrapping_add(3u64);
r_40 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(t_39)) };
}
r_41 = r_40;
}
r_42 = r_41;
}
r_43 = r_42;
}
r_44 = r_43;
}
r_45 = r_44;
}
r_46 = r_45;
}
t_47 = t_0.f_1.clone();
return Tstd_Tuple2_3af57891 { f_0: r_46, f_1: t_47 };
}

pub fn k_strata_verification_lean_diff_render_f9de1619(mut a0: Arc<str>) -> Arc<dyn Fn(Arc<Vec<Arc<Vec<Tstrata_verification_lean_diff_Op>>>>) -> Arc<str>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Arc<Vec<Tstrata_verification_lean_diff_Op>>>>| -> Arc<str> { k_strata_verification_lean_diff_render_f9de1619_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Arc<Vec<Tstrata_verification_lean_diff_Op>>>>) -> Arc<str>>) };
}

pub fn k_strata_verification_lean_diff_render_f9de1619_l_0(mut cp_12: Arc<str>, mut a0: Arc<Vec<Arc<Vec<Tstrata_verification_lean_diff_Op>>>>) -> Arc<str> {
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Big = Big::default();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_9: Big = Big::default();
let mut x_10: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut t_19: u64 = 0u64;
let mut t_20: u64 = 0u64;
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
t_1 = Big::S(0i64);
t_2 = __nm_bofu((((a0.len() as u64)) as u128));
t_3 = k_std_array_range_b5e8a0dd_u(t_1, t_2);
t_4 = Arc::<str>::from("");
t_6 = 0u64;
t_7 = (t_3.len() as u64);
'l_L_8: loop {
__nm_tick("strata.verification.lean_diff.render");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_3[__nm_ix(t_6)].clone();
t_9 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_5.clone(), Big::S(0i64))) | (__nm_ble(t_9, t_5.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.render", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_10 = a0[__nm_ix(((__nm_btos(t_5.clone())) as u64))].clone();
t_11 = __nm_cat(&*(t_4), &*(Arc::<str>::from("scenario ")));
t_13 = __nm_cat(&*(t_11), &*(cp_12.clone()));
t_14 = __nm_bdec(t_5);
t_15 = __nm_cat(&*(t_13), &*(t_14));
t_16 = __nm_cat(&*(t_15), &*(Arc::<str>::from("\u{a}")));
t_17 = Arc::<str>::from("");
t_19 = 0u64;
t_20 = (x_10.len() as u64);
'l_L_21: loop {
__nm_tick("strata.verification.lean_diff.render");
if ((((t_19) >= (t_20)) as u8)) != 0 {
break 'l_L_21;
} else {
}
t_18 = x_10[__nm_ix(t_19)].clone();
t_22 = k_strata_verification_lean_diff_Op_render_34bbe9e0(t_18);
t_23 = __nm_cat(&*(t_17), &*(t_22));
t_17 = __nm_cat(&*(t_23), &*(Arc::<str>::from("\u{a}")));
t_19 = (t_19).wrapping_add(1u64);
}
t_24 = __nm_cat(&*(t_16), &*(t_17));
t_4 = __nm_cat(&*(t_24), &*(Arc::<str>::from("end\u{a}")));
t_6 = (t_6).wrapping_add(1u64);
}
return t_4;
}

pub fn k_strata_verification_lean_diff_render_f9de1619_u(mut a0: Arc<str>, mut a1: Arc<Vec<Arc<Vec<Tstrata_verification_lean_diff_Op>>>>) -> Arc<str> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Big = Big::default();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Big = Big::default();
let mut x_9: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut t_17: u64 = 0u64;
let mut t_18: u64 = 0u64;
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a1.len() as u64)) as u128));
t_2 = k_std_array_range_b5e8a0dd_u(t_0, t_1);
t_3 = Arc::<str>::from("");
t_5 = 0u64;
t_6 = (t_2.len() as u64);
'l_L_7: loop {
__nm_tick("strata.verification.lean_diff.render");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_2[__nm_ix(t_5)].clone();
t_8 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (__nm_ble(t_8, t_4.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.render", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_9 = a1[__nm_ix(((__nm_btos(t_4.clone())) as u64))].clone();
t_10 = __nm_cat(&*(t_3), &*(Arc::<str>::from("scenario ")));
t_11 = __nm_cat(&*(t_10), &*(a0.clone()));
t_12 = __nm_bdec(t_4);
t_13 = __nm_cat(&*(t_11), &*(t_12));
t_14 = __nm_cat(&*(t_13), &*(Arc::<str>::from("\u{a}")));
t_15 = Arc::<str>::from("");
t_17 = 0u64;
t_18 = (x_9.len() as u64);
'l_L_19: loop {
__nm_tick("strata.verification.lean_diff.render");
if ((((t_17) >= (t_18)) as u8)) != 0 {
break 'l_L_19;
} else {
}
t_16 = x_9[__nm_ix(t_17)].clone();
t_20 = k_strata_verification_lean_diff_Op_render_34bbe9e0(t_16);
t_21 = __nm_cat(&*(t_15), &*(t_20));
t_15 = __nm_cat(&*(t_21), &*(Arc::<str>::from("\u{a}")));
t_17 = (t_17).wrapping_add(1u64);
}
t_22 = __nm_cat(&*(t_14), &*(t_15));
t_3 = __nm_cat(&*(t_22), &*(Arc::<str>::from("end\u{a}")));
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

pub fn k_strata_verification_lean_diff_search_op_493b7ed4(mut a0: Tstrata_verification_lean_diff_Lcg) -> Tstd_Tuple2_152e8e6e {
let mut t_0: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_1: u64 = 0u64;
let mut t_2: u8 = 0u8;
let mut t_3: u64 = 0u64;
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: u64 = 0u64;
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: u8 = 0u8;
let mut r_10: u64 = 0u64;
let mut r_11: u64 = 0u64;
let mut x_12: u64 = 0u64;
let mut t_13: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_14: u64 = 0u64;
let mut t_15: Tstd_Tuple2_3af57891 = Tstd_Tuple2_3af57891::__nm_zero();
let mut t_16: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_17: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_18: u64 = 0u64;
let mut t_19: u8 = 0u8;
let mut t_20: u64 = 0u64;
let mut t_21: u8 = 0u8;
let mut t_22: u64 = 0u64;
let mut t_23: u8 = 0u8;
let mut t_24: u64 = 0u64;
let mut t_25: u8 = 0u8;
let mut r_26: Arc<str> = Arc::<str>::from("");
let mut r_27: Arc<str> = Arc::<str>::from("");
let mut r_28: Arc<str> = Arc::<str>::from("");
let mut r_29: Arc<str> = Arc::<str>::from("");
let mut x_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_32: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_33: u64 = 0u64;
let mut t_34: u8 = 0u8;
let mut t_35: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_36: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_37: u64 = 0u64;
let mut t_38: u8 = 0u8;
let mut t_39: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_40: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_41: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_42: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_43: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_44: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_45: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_46: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_47: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_48: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_49: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_50: u64 = 0u64;
let mut t_51: u8 = 0u8;
let mut t_52: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_53: Big = Big::default();
let mut t_54: Big = Big::default();
let mut t_55: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Big = Big::default();
let mut t_58: u64 = 0u64;
let mut t_59: u64 = 0u64;
let mut t_61: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_62: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_63: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_64: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut x_65: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_66: Big = Big::default();
let mut t_67: u64 = 0u64;
let mut t_68: u64 = 0u64;
let mut t_69: Big = Big::default();
let mut t_70: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_71: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_72: Tstd_Tuple2_15f49440 = Tstd_Tuple2_15f49440::__nm_zero();
let mut t_73: Tstd_Tuple2_15f49440 = Tstd_Tuple2_15f49440::__nm_zero();
let mut t_74: Big = Big::default();
let mut t_75: u64 = 0u64;
let mut t_76: u64 = 0u64;
let mut t_78: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_79: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_80: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_81: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_82: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_83: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_84: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_85: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_86: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut x_88: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_89: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_90: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_91: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_92: Tstd_Tuple2_5718d8bf = Tstd_Tuple2_5718d8bf::__nm_zero();
let mut r_93: Tstd_Tuple2_5718d8bf = Tstd_Tuple2_5718d8bf::__nm_zero();
let mut r_94: Tstd_Tuple2_5718d8bf = Tstd_Tuple2_5718d8bf::__nm_zero();
let mut t_95: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_96: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_97: u64 = 0u64;
let mut t_98: u8 = 0u8;
let mut t_99: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_100: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_101: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_102: u64 = 0u64;
let mut t_103: u8 = 0u8;
let mut t_104: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_105: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_106: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_107: u64 = 0u64;
let mut t_108: u8 = 0u8;
let mut t_109: u8 = 0u8;
let mut t_110: u64 = 0u64;
let mut t_111: u8 = 0u8;
let mut t_112: u8 = 0u8;
let mut t_113: u8 = 0u8;
let mut t_114: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_115: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_116: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_117: u64 = 0u64;
let mut t_118: u64 = 0u64;
let mut t_119: Big = Big::default();
let mut t_120: Arc<str> = Arc::<str>::from("");
let mut t_121: Arc<str> = Arc::<str>::from("");
let mut t_122: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_123: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_124: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_125: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_126: Tstd_Tuple2_5718d8bf = Tstd_Tuple2_5718d8bf::__nm_zero();
let mut r_127: Tstd_Tuple2_5718d8bf = Tstd_Tuple2_5718d8bf::__nm_zero();
let mut r_128: Tstd_Tuple2_5718d8bf = Tstd_Tuple2_5718d8bf::__nm_zero();
let mut t_129: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut t_130: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_131: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_132: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_133: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_134: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut t_135: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
t_0 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(a0, 12u64);
t_1 = t_0.f_0.clone();
t_2 = (((t_1) == (0u64)) as u8);
if (t_2) != 0 {
r_11 = 3u64;
} else {
t_3 = t_0.f_0.clone();
t_4 = (((t_3) < (1u64)) as u8);
t_5 = ((t_4) ^ (1u8));
t_6 = t_0.f_0.clone();
t_7 = (((2u64) < (t_6)) as u8);
t_8 = ((t_7) ^ (1u8));
t_9 = ((t_5) & (t_8));
if (t_9) != 0 {
r_10 = 2u64;
} else {
r_10 = 1u64;
}
r_11 = r_10;
}
x_12 = r_11;
t_13 = t_0.f_1.clone();
t_14 = k_strata_verification_lean_diff_home_of_1aea1bc5(x_12);
t_15 = k_strata_verification_lean_diff_read_calle_caf3b7f9_u(t_13, t_14);
t_16 = t_15.f_1.clone();
t_17 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_16, 8u64);
t_18 = t_17.f_0.clone();
t_19 = (((t_18) == (0u64)) as u8);
if (t_19) != 0 {
r_29 = Arc::<str>::from("*");
} else {
t_20 = t_17.f_0.clone();
t_21 = (((t_20) == (1u64)) as u8);
if (t_21) != 0 {
r_28 = Arc::<str>::from("9");
} else {
t_22 = t_17.f_0.clone();
t_23 = (((t_22) == (2u64)) as u8);
if (t_23) != 0 {
r_27 = Arc::<str>::from("2");
} else {
t_24 = t_17.f_0.clone();
t_25 = (((t_24) == (3u64)) as u8);
if (t_25) != 0 {
r_26 = Arc::<str>::from("4");
} else {
r_26 = Arc::<str>::from("1");
}
r_27 = r_26;
}
r_28 = r_27;
}
r_29 = r_28;
}
x_30 = r_29;
t_31 = t_17.f_1.clone();
t_32 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_31, 12u64);
t_33 = t_32.f_0.clone();
t_34 = (((t_33) == (0u64)) as u8);
if (t_34) != 0 {
t_35 = Arc::new(Vec::<Arc<str>>::new());
t_36 = t_32.f_1.clone();
r_94 = Tstd_Tuple2_5718d8bf { f_0: t_35, f_1: t_36 };
} else {
t_37 = t_32.f_0.clone();
t_38 = (((t_37) == (1u64)) as u8);
if (t_38) != 0 {
t_39 = Arc::new(Vec::<Arc<str>>::new());
t_40 = { let mut __t = t_39; let __v = Arc::<str>::from("a"); __nm_push("strata.verification.lean_diff.search_op", &mut __t, __v); __t };
t_41 = { let mut __t = t_40; let __v = Arc::<str>::from("b"); __nm_push("strata.verification.lean_diff.search_op", &mut __t, __v); __t };
t_42 = { let mut __t = t_41; let __v = Arc::<str>::from("c"); __nm_push("strata.verification.lean_diff.search_op", &mut __t, __v); __t };
t_43 = { let mut __t = t_42; let __v = Arc::<str>::from("d"); __nm_push("strata.verification.lean_diff.search_op", &mut __t, __v); __t };
t_44 = { let mut __t = t_43; let __v = Arc::<str>::from("e"); __nm_push("strata.verification.lean_diff.search_op", &mut __t, __v); __t };
t_45 = { let mut __t = t_44; let __v = Arc::<str>::from("f"); __nm_push("strata.verification.lean_diff.search_op", &mut __t, __v); __t };
t_46 = { let mut __t = t_45; let __v = Arc::<str>::from("g"); __nm_push("strata.verification.lean_diff.search_op", &mut __t, __v); __t };
t_47 = { let mut __t = t_46; let __v = Arc::<str>::from("h"); __nm_push("strata.verification.lean_diff.search_op", &mut __t, __v); __t };
t_48 = { let mut __t = t_47; let __v = Arc::<str>::from("i"); __nm_push("strata.verification.lean_diff.search_op", &mut __t, __v); __t };
t_49 = t_32.f_1.clone();
r_93 = Tstd_Tuple2_5718d8bf { f_0: t_48, f_1: t_49 };
} else {
t_50 = t_32.f_0.clone();
t_51 = (((t_50) == (2u64)) as u8);
if (t_51) != 0 {
t_52 = Arc::new(Vec::<Arc<str>>::new());
t_53 = Big::S(0i64);
t_54 = Big::S(201i64);
t_55 = k_std_array_range_b5e8a0dd_u(t_53, t_54);
t_56 = Arc::<str>::from("");
t_58 = 0u64;
t_59 = (t_55.len() as u64);
'l_L_60: loop {
__nm_tick("strata.verification.lean_diff.search_op");
if ((((t_58) >= (t_59)) as u8)) != 0 {
break 'l_L_60;
} else {
}
t_57 = t_55[__nm_ix(t_58)].clone();
t_56 = __nm_cat(&*(t_56), &*(Arc::<str>::from("a")));
t_58 = (t_58).wrapping_add(1u64);
}
t_61 = { let mut __t = t_52; let __v = t_56; __nm_push("strata.verification.lean_diff.search_op", &mut __t, __v); __t };
t_62 = t_32.f_1.clone();
r_92 = Tstd_Tuple2_5718d8bf { f_0: t_61, f_1: t_62 };
} else {
t_63 = t_32.f_1.clone();
t_64 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_63, 2u64);
x_65 = Arc::new(Vec::<Arc<str>>::new());
t_66 = Big::S(0i64);
t_67 = t_64.f_0.clone();
t_68 = (1u64).wrapping_add(t_67);
t_69 = __nm_bofu(((t_68) as u128));
t_70 = k_std_array_range_b5e8a0dd_u(t_66, t_69);
t_71 = t_64.f_1.clone();
t_72 = Tstd_Tuple2_15f49440 { f_0: t_71, f_1: x_65 };
t_73 = t_72;
t_75 = 0u64;
t_76 = (t_70.len() as u64);
'l_L_77: loop {
__nm_tick("strata.verification.lean_diff.search_op");
if ((((t_75) >= (t_76)) as u8)) != 0 {
break 'l_L_77;
} else {
}
t_74 = t_70[__nm_ix(t_75)].clone();
t_78 = t_73.f_0.clone();
t_79 = Arc::new(Vec::<Arc<str>>::new());
t_80 = { let mut __t = t_79; let __v = Arc::<str>::from("oak"); __nm_push("strata.verification.lean_diff.search_op", &mut __t, __v); __t };
t_81 = { let mut __t = t_80; let __v = Arc::<str>::from("ash"); __nm_push("strata.verification.lean_diff.search_op", &mut __t, __v); __t };
t_82 = { let mut __t = t_81; let __v = Arc::<str>::from("elm"); __nm_push("strata.verification.lean_diff.search_op", &mut __t, __v); __t };
t_83 = { let mut __t = t_82; let __v = Arc::<str>::from("fir"); __nm_push("strata.verification.lean_diff.search_op", &mut __t, __v); __t };
t_84 = { let mut __t = t_83; let __v = Arc::<str>::from("yew"); __nm_push("strata.verification.lean_diff.search_op", &mut __t, __v); __t };
t_85 = k_strata_verification_lean_diff_Lcg_pick_01f2e795_u(t_78, t_84);
t_86 = t_73.f_1.clone();
t_87 = t_85.f_0.clone();
x_88 = { let mut __t = t_86; let __v = t_87; __nm_push("strata.verification.lean_diff.search_op", &mut __t, __v); __t };
t_89 = t_85.f_1.clone();
t_73 = Tstd_Tuple2_15f49440 { f_0: t_89, f_1: x_88 };
t_75 = (t_75).wrapping_add(1u64);
}
t_90 = t_73.f_1.clone();
t_91 = t_73.f_0.clone();
r_92 = Tstd_Tuple2_5718d8bf { f_0: t_90, f_1: t_91 };
}
r_93 = r_92;
}
r_94 = r_93;
}
t_95 = r_94.f_1.clone();
t_96 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_95, 10u64);
t_97 = t_96.f_0.clone();
t_98 = (((t_97) == (0u64)) as u8);
if (t_98) != 0 {
t_99 = Arc::new(Vec::<Arc<str>>::new());
t_100 = { let mut __t = t_99; let __v = Arc::<str>::from("page=0"); __nm_push("strata.verification.lean_diff.search_op", &mut __t, __v); __t };
t_101 = t_96.f_1.clone();
r_128 = Tstd_Tuple2_5718d8bf { f_0: t_100, f_1: t_101 };
} else {
t_102 = t_96.f_0.clone();
t_103 = (((t_102) == (1u64)) as u8);
if (t_103) != 0 {
t_104 = Arc::new(Vec::<Arc<str>>::new());
t_105 = { let mut __t = t_104; let __v = Arc::<str>::from("page=201"); __nm_push("strata.verification.lean_diff.search_op", &mut __t, __v); __t };
t_106 = t_96.f_1.clone();
r_127 = Tstd_Tuple2_5718d8bf { f_0: t_105, f_1: t_106 };
} else {
t_107 = t_96.f_0.clone();
t_108 = (((t_107) < (2u64)) as u8);
t_109 = ((t_108) ^ (1u8));
t_110 = t_96.f_0.clone();
t_111 = (((5u64) < (t_110)) as u8);
t_112 = ((t_111) ^ (1u8));
t_113 = ((t_109) & (t_112));
if (t_113) != 0 {
t_114 = t_96.f_1.clone();
t_115 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_114, 3u64);
t_116 = Arc::new(Vec::<Arc<str>>::new());
t_117 = t_115.f_0.clone();
t_118 = (1u64).wrapping_add(t_117);
t_119 = __nm_bofu(((t_118) as u128));
t_120 = __nm_bdec(t_119);
t_121 = __nm_cat(&*(Arc::<str>::from("page=")), &*(t_120));
t_122 = { let mut __t = t_116; let __v = t_121; __nm_push("strata.verification.lean_diff.search_op", &mut __t, __v); __t };
t_123 = t_115.f_1.clone();
r_126 = Tstd_Tuple2_5718d8bf { f_0: t_122, f_1: t_123 };
} else {
t_124 = Arc::new(Vec::<Arc<str>>::new());
t_125 = t_96.f_1.clone();
r_126 = Tstd_Tuple2_5718d8bf { f_0: t_124, f_1: t_125 };
}
r_127 = r_126;
}
r_128 = r_127;
}
t_129 = t_15.f_0.clone();
t_130 = r_94.f_0.clone();
t_131 = r_128.f_0.clone();
t_132 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C21(x_30, t_130, t_131)) };
t_133 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_134 = Tstrata_verification_lean_diff_Op { f_0: x_12, f_1: t_129, f_2: 1u64, f_3: t_132, f_4: t_133 };
t_135 = r_128.f_1.clone();
return Tstd_Tuple2_152e8e6e { f_0: t_134, f_1: t_135 };
}

pub fn k_strata_verification_lean_diff_setting_le_7cb6d118(mut a0: Tstrata_verification_lean_diff_Lcg) -> Tstd_Tuple2_6bb4b856 {
let mut t_0: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_1: u64 = 0u64;
let mut t_2: u8 = 0u8;
let mut t_3: u64 = 0u64;
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: u64 = 0u64;
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: u8 = 0u8;
let mut t_10: u64 = 0u64;
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut t_13: u64 = 0u64;
let mut t_14: u8 = 0u8;
let mut t_15: u8 = 0u8;
let mut t_16: u8 = 0u8;
let mut r_17: Arc<str> = Arc::<str>::from("");
let mut r_18: Arc<str> = Arc::<str>::from("");
let mut r_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
t_0 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(a0, 10u64);
t_1 = t_0.f_0.clone();
t_2 = (((t_1) == (0u64)) as u8);
if (t_2) != 0 {
r_19 = Arc::<str>::from("platform");
} else {
t_3 = t_0.f_0.clone();
t_4 = (((t_3) < (1u64)) as u8);
t_5 = ((t_4) ^ (1u8));
t_6 = t_0.f_0.clone();
t_7 = (((3u64) < (t_6)) as u8);
t_8 = ((t_7) ^ (1u8));
t_9 = ((t_5) & (t_8));
if (t_9) != 0 {
r_18 = Arc::<str>::from("tenant");
} else {
t_10 = t_0.f_0.clone();
t_11 = (((t_10) < (4u64)) as u8);
t_12 = ((t_11) ^ (1u8));
t_13 = t_0.f_0.clone();
t_14 = (((6u64) < (t_13)) as u8);
t_15 = ((t_14) ^ (1u8));
t_16 = ((t_12) & (t_15));
if (t_16) != 0 {
r_17 = Arc::<str>::from("team");
} else {
r_17 = Arc::<str>::from("person");
}
r_18 = r_17;
}
r_19 = r_18;
}
t_20 = t_0.f_1.clone();
return Tstd_Tuple2_6bb4b856 { f_0: r_19, f_1: t_20 };
}

pub fn k_strata_verification_lean_diff_setting_na_981cad64(mut a0: Tstrata_verification_lean_diff_Lcg) -> Tstd_Tuple2_6bb4b856 {
let mut t_0: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_1: u64 = 0u64;
let mut t_2: u8 = 0u8;
let mut t_3: u64 = 0u64;
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: u64 = 0u64;
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: u8 = 0u8;
let mut t_10: u64 = 0u64;
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut t_13: u64 = 0u64;
let mut t_14: u8 = 0u8;
let mut t_15: u8 = 0u8;
let mut t_16: u8 = 0u8;
let mut t_17: u64 = 0u64;
let mut t_18: u8 = 0u8;
let mut t_19: u8 = 0u8;
let mut t_20: u64 = 0u64;
let mut t_21: u8 = 0u8;
let mut t_22: u8 = 0u8;
let mut t_23: u8 = 0u8;
let mut t_24: u64 = 0u64;
let mut t_25: u8 = 0u8;
let mut t_26: u64 = 0u64;
let mut t_27: u8 = 0u8;
let mut t_28: u8 = 0u8;
let mut t_29: u64 = 0u64;
let mut t_30: u8 = 0u8;
let mut t_31: u8 = 0u8;
let mut t_32: u8 = 0u8;
let mut r_33: Arc<str> = Arc::<str>::from("");
let mut r_34: Arc<str> = Arc::<str>::from("");
let mut r_35: Arc<str> = Arc::<str>::from("");
let mut r_36: Arc<str> = Arc::<str>::from("");
let mut r_37: Arc<str> = Arc::<str>::from("");
let mut r_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
t_0 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(a0, 14u64);
t_1 = t_0.f_0.clone();
t_2 = (((t_1) == (0u64)) as u8);
if (t_2) != 0 {
r_38 = Arc::<str>::from("nope");
} else {
t_3 = t_0.f_0.clone();
t_4 = (((t_3) < (1u64)) as u8);
t_5 = ((t_4) ^ (1u8));
t_6 = t_0.f_0.clone();
t_7 = (((2u64) < (t_6)) as u8);
t_8 = ((t_7) ^ (1u8));
t_9 = ((t_5) & (t_8));
if (t_9) != 0 {
r_37 = Arc::<str>::from("notify");
} else {
t_10 = t_0.f_0.clone();
t_11 = (((t_10) < (3u64)) as u8);
t_12 = ((t_11) ^ (1u8));
t_13 = t_0.f_0.clone();
t_14 = (((4u64) < (t_13)) as u8);
t_15 = ((t_14) ^ (1u8));
t_16 = ((t_12) & (t_15));
if (t_16) != 0 {
r_36 = Arc::<str>::from("density");
} else {
t_17 = t_0.f_0.clone();
t_18 = (((t_17) < (5u64)) as u8);
t_19 = ((t_18) ^ (1u8));
t_20 = t_0.f_0.clone();
t_21 = (((6u64) < (t_20)) as u8);
t_22 = ((t_21) ^ (1u8));
t_23 = ((t_19) & (t_22));
if (t_23) != 0 {
r_35 = Arc::<str>::from("label");
} else {
t_24 = t_0.f_0.clone();
t_25 = (((t_24) == (7u64)) as u8);
if (t_25) != 0 {
r_34 = Arc::<str>::from("banner");
} else {
t_26 = t_0.f_0.clone();
t_27 = (((t_26) < (8u64)) as u8);
t_28 = ((t_27) ^ (1u8));
t_29 = t_0.f_0.clone();
t_30 = (((9u64) < (t_29)) as u8);
t_31 = ((t_30) ^ (1u8));
t_32 = ((t_28) & (t_31));
if (t_32) != 0 {
r_33 = Arc::<str>::from("mode");
} else {
r_33 = Arc::<str>::from("member_names");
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
t_39 = t_0.f_1.clone();
return Tstd_Tuple2_6bb4b856 { f_0: r_38, f_1: t_39 };
}

pub fn k_strata_verification_lean_diff_setting_re_f523a221(mut a0: Tstrata_verification_lean_diff_Lcg) -> Tstd_Tuple2_152e8e6e {
let mut t_0: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_1: u64 = 0u64;
let mut t_2: u8 = 0u8;
let mut t_3: u64 = 0u64;
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: u64 = 0u64;
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: u8 = 0u8;
let mut r_10: u64 = 0u64;
let mut r_11: u64 = 0u64;
let mut x_12: u64 = 0u64;
let mut t_13: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_14: u64 = 0u64;
let mut t_15: Tstd_Tuple2_3af57891 = Tstd_Tuple2_3af57891::__nm_zero();
let mut t_16: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_17: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_18: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_21: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_22: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut t_23: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
t_0 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(a0, 12u64);
t_1 = t_0.f_0.clone();
t_2 = (((t_1) == (0u64)) as u8);
if (t_2) != 0 {
r_11 = 3u64;
} else {
t_3 = t_0.f_0.clone();
t_4 = (((t_3) < (1u64)) as u8);
t_5 = ((t_4) ^ (1u8));
t_6 = t_0.f_0.clone();
t_7 = (((2u64) < (t_6)) as u8);
t_8 = ((t_7) ^ (1u8));
t_9 = ((t_5) & (t_8));
if (t_9) != 0 {
r_10 = 2u64;
} else {
r_10 = 1u64;
}
r_11 = r_10;
}
x_12 = r_11;
t_13 = t_0.f_1.clone();
t_14 = k_strata_verification_lean_diff_home_of_1aea1bc5(x_12);
t_15 = k_strata_verification_lean_diff_read_calle_caf3b7f9_u(t_13, t_14);
t_16 = t_15.f_1.clone();
t_17 = k_strata_verification_lean_diff_setting_na_981cad64(t_16);
t_18 = t_15.f_0.clone();
t_19 = t_17.f_0.clone();
t_20 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C24(t_19)) };
t_21 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_22 = Tstrata_verification_lean_diff_Op { f_0: x_12, f_1: t_18, f_2: 1u64, f_3: t_20, f_4: t_21 };
t_23 = t_17.f_1.clone();
return Tstd_Tuple2_152e8e6e { f_0: t_22, f_1: t_23 };
}

pub fn k_strata_verification_lean_diff_setting_su_ea41d46a_u(mut a0: Arc<str>, mut a1: Tstd_Option_dc91a3d8, mut a2: Tstrata_verification_lean_diff_Caller) -> Arc<str> {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut v_2: u64 = 0u64;
let mut r_3: u64 = 0u64;
let mut t_4: Big = Big::default();
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: u8 = 0u8;
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut r_8: Arc<str> = Arc::<str>::from("");
let mut r_9: Arc<str> = Arc::<str>::from("");
let mut r_10: Arc<str> = Arc::<str>::from("");
t_0 = __nm_seq(&*(a0.clone()), &*(Arc::<str>::from("tenant")));
if (t_0) != 0 {
r_10 = Arc::<str>::from("tenant");
} else {
t_1 = __nm_seq(&*(a0.clone()), &*(Arc::<str>::from("team")));
if (t_1) != 0 {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_3 = 0u64;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_2 = __f0.clone();
r_3 = v_2;
}
_ => {
__nm_trap();
}
}
}
t_4 = __nm_bofu(((r_3) as u128));
t_5 = __nm_bdec(t_4);
r_9 = __nm_cat(&*(Arc::<str>::from("team")), &*(t_5));
} else {
t_6 = __nm_seq(&*(a0), &*(Arc::<str>::from("person")));
if (t_6) != 0 {
t_7 = k_strata_verification_lean_diff_Caller_tok_21d737e6(a2);
r_8 = __nm_cat(&*(Arc::<str>::from("p")), &*(t_7));
} else {
r_8 = Arc::<str>::from("platform");
}
r_9 = r_8;
}
r_10 = r_9;
}
return r_10;
}

pub fn k_strata_verification_lean_diff_setting_te_aecb54c5(mut a0: Tstrata_verification_lean_diff_Lcg) -> Tstd_Tuple2_5c82f32a {
let mut t_0: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_1: u64 = 0u64;
let mut t_2: u8 = 0u8;
let mut r_3: u64 = 0u64;
let mut x_4: u64 = 0u64;
let mut x_5: u64 = 0u64;
let mut t_6: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_7: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_8: u64 = 0u64;
let mut x_9: u64 = 0u64;
let mut t_10: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_11: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_12: u64 = 0u64;
let mut x_13: u64 = 0u64;
let mut t_14: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_15: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut t_16: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_17: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_18: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut t_19: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_20: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut t_21: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_22: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_23: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut t_24: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_25: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
t_0 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(a0, 4u64);
t_1 = t_0.f_0.clone();
t_2 = (((t_1) == (0u64)) as u8);
if (t_2) != 0 {
r_3 = 2u64;
} else {
r_3 = 1u64;
}
x_4 = r_3;
x_5 = k_strata_verification_lean_diff_home_of_1aea1bc5(x_4);
t_6 = t_0.f_1.clone();
t_7 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_6, 2u64);
t_8 = t_7.f_0.clone();
x_9 = (1u64).wrapping_add(t_8);
t_10 = t_7.f_1.clone();
t_11 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_10, 4u64);
t_12 = t_11.f_0.clone();
x_13 = (x_5).wrapping_add(t_12);
t_14 = Arc::new(Vec::<Tstrata_verification_lean_diff_Op>::new());
t_15 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(x_5)) };
t_16 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C10(x_9, Arc::<str>::from("s:ops"))) };
t_17 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_18 = Tstrata_verification_lean_diff_Op { f_0: x_4, f_1: t_15, f_2: 1u64, f_3: t_16, f_4: t_17 };
t_19 = { let mut __t = t_14; let __v = t_18; __nm_push("strata.verification.lean_diff.setting_team_setup", &mut __t, __v); __t };
t_20 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(x_5)) };
t_21 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C13(x_9, x_13)) };
t_22 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_23 = Tstrata_verification_lean_diff_Op { f_0: x_4, f_1: t_20, f_2: 1u64, f_3: t_21, f_4: t_22 };
t_24 = { let mut __t = t_19; let __v = t_23; __nm_push("strata.verification.lean_diff.setting_team_setup", &mut __t, __v); __t };
t_25 = t_11.f_1.clone();
return Tstd_Tuple2_5c82f32a { f_0: t_24, f_1: t_25 };
}

pub fn k_strata_verification_lean_diff_setting_va_e6767d51_u(mut a0: Tstrata_verification_lean_diff_Lcg, mut a1: Arc<str>) -> Tstd_Tuple2_b507a8db {
let mut t_0: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_1: u64 = 0u64;
let mut t_2: u8 = 0u8;
let mut t_3: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_4: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_5: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_6: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u8 = 0u8;
let mut t_9: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_10: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_11: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_12: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_13: u64 = 0u64;
let mut t_14: u8 = 0u8;
let mut t_15: u8 = 0u8;
let mut t_16: u8 = 0u8;
let mut r_17: Arc<str> = Arc::<str>::from("");
let mut r_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_20: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_21: u8 = 0u8;
let mut t_22: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_23: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_24: u8 = 0u8;
let mut t_25: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_26: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_27: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_28: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_29: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_30: u8 = 0u8;
let mut t_31: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_32: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_33: u8 = 0u8;
let mut t_34: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_35: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_36: u8 = 0u8;
let mut t_37: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_38: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_39: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_40: u8 = 0u8;
let mut t_41: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_42: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_43: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_44: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_45: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_46: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_47: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_48: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_49: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_50: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_51: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_52: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_53: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_54: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_55: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_56: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_59: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_60: Tstd_Tuple2_b507a8db = Tstd_Tuple2_b507a8db::__nm_zero();
let mut r_61: Tstd_Tuple2_b507a8db = Tstd_Tuple2_b507a8db::__nm_zero();
let mut r_62: Tstd_Tuple2_b507a8db = Tstd_Tuple2_b507a8db::__nm_zero();
t_0 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(a0, 5u64);
t_1 = t_0.f_0.clone();
t_2 = (((t_1) == (0u64)) as u8);
if (t_2) != 0 {
t_3 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_4 = t_0.f_1.clone();
r_62 = Tstd_Tuple2_b507a8db { f_0: t_3, f_1: t_4 };
} else {
t_5 = t_0.f_1.clone();
t_6 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_5, 12u64);
t_7 = t_6.f_0.clone();
t_8 = (((t_7) == (0u64)) as u8);
if (t_8) != 0 {
t_9 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("n"))) };
t_10 = t_6.f_1.clone();
r_61 = Tstd_Tuple2_b507a8db { f_0: t_9, f_1: t_10 };
} else {
t_11 = t_6.f_1.clone();
t_12 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_11, 10u64);
t_13 = t_12.f_0.clone();
t_14 = (((t_13) == (0u64)) as u8);
if (t_14) != 0 {
t_15 = __nm_seq(&*(a1.clone()), &*(Arc::<str>::from("notify")));
if (t_15) != 0 {
r_18 = Arc::<str>::from("s:x");
} else {
t_16 = __nm_seq(&*(a1), &*(Arc::<str>::from("density")));
if (t_16) != 0 {
r_17 = Arc::<str>::from("s:3");
} else {
r_17 = Arc::<str>::from("i:1");
}
r_18 = r_17;
}
t_19 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(r_18)) };
t_20 = t_12.f_1.clone();
r_60 = Tstd_Tuple2_b507a8db { f_0: t_19, f_1: t_20 };
} else {
t_21 = __nm_seq(&*(a1.clone()), &*(Arc::<str>::from("notify")));
if (t_21) != 0 {
t_22 = Arc::new(Vec::<Arc<str>>::new());
t_23 = { let mut __t = t_22; let __v = Arc::<str>::from("b:0"); __nm_push("strata.verification.lean_diff.setting_value", &mut __t, __v); __t };
r_53 = { let mut __t = t_23; let __v = Arc::<str>::from("b:1"); __nm_push("strata.verification.lean_diff.setting_value", &mut __t, __v); __t };
} else {
t_24 = __nm_seq(&*(a1.clone()), &*(Arc::<str>::from("density")));
if (t_24) != 0 {
t_25 = Arc::new(Vec::<Arc<str>>::new());
t_26 = { let mut __t = t_25; let __v = Arc::<str>::from("i:0"); __nm_push("strata.verification.lean_diff.setting_value", &mut __t, __v); __t };
t_27 = { let mut __t = t_26; let __v = Arc::<str>::from("i:3"); __nm_push("strata.verification.lean_diff.setting_value", &mut __t, __v); __t };
t_28 = { let mut __t = t_27; let __v = Arc::<str>::from("i:9"); __nm_push("strata.verification.lean_diff.setting_value", &mut __t, __v); __t };
t_29 = { let mut __t = t_28; let __v = Arc::<str>::from("i:10"); __nm_push("strata.verification.lean_diff.setting_value", &mut __t, __v); __t };
r_52 = { let mut __t = t_29; let __v = Arc::<str>::from("i:-1"); __nm_push("strata.verification.lean_diff.setting_value", &mut __t, __v); __t };
} else {
t_30 = __nm_seq(&*(a1.clone()), &*(Arc::<str>::from("label")));
if (t_30) != 0 {
t_31 = Arc::new(Vec::<Arc<str>>::new());
t_32 = { let mut __t = t_31; let __v = Arc::<str>::from("s:x"); __nm_push("strata.verification.lean_diff.setting_value", &mut __t, __v); __t };
r_51 = { let mut __t = t_32; let __v = Arc::<str>::from("s:a_b"); __nm_push("strata.verification.lean_diff.setting_value", &mut __t, __v); __t };
} else {
t_33 = __nm_seq(&*(a1.clone()), &*(Arc::<str>::from("banner")));
if (t_33) != 0 {
t_34 = Arc::new(Vec::<Arc<str>>::new());
t_35 = { let mut __t = t_34; let __v = Arc::<str>::from("s:hi"); __nm_push("strata.verification.lean_diff.setting_value", &mut __t, __v); __t };
r_50 = { let mut __t = t_35; let __v = Arc::<str>::from("s:none"); __nm_push("strata.verification.lean_diff.setting_value", &mut __t, __v); __t };
} else {
t_36 = __nm_seq(&*(a1.clone()), &*(Arc::<str>::from("mode")));
if (t_36) != 0 {
t_37 = Arc::new(Vec::<Arc<str>>::new());
t_38 = { let mut __t = t_37; let __v = Arc::<str>::from("s:plain"); __nm_push("strata.verification.lean_diff.setting_value", &mut __t, __v); __t };
t_39 = { let mut __t = t_38; let __v = Arc::<str>::from("s:bold"); __nm_push("strata.verification.lean_diff.setting_value", &mut __t, __v); __t };
r_49 = { let mut __t = t_39; let __v = Arc::<str>::from("s:italic"); __nm_push("strata.verification.lean_diff.setting_value", &mut __t, __v); __t };
} else {
t_40 = __nm_seq(&*(a1), &*(Arc::<str>::from("member_names")));
if (t_40) != 0 {
t_41 = Arc::new(Vec::<Arc<str>>::new());
t_42 = { let mut __t = t_41; let __v = Arc::<str>::from("s:members"); __nm_push("strata.verification.lean_diff.setting_value", &mut __t, __v); __t };
t_43 = { let mut __t = t_42; let __v = Arc::<str>::from("s:everyone"); __nm_push("strata.verification.lean_diff.setting_value", &mut __t, __v); __t };
t_44 = { let mut __t = t_43; let __v = Arc::<str>::from("s:nobody"); __nm_push("strata.verification.lean_diff.setting_value", &mut __t, __v); __t };
r_48 = { let mut __t = t_44; let __v = Arc::<str>::from("s:anyone"); __nm_push("strata.verification.lean_diff.setting_value", &mut __t, __v); __t };
} else {
t_45 = Arc::new(Vec::<Arc<str>>::new());
t_46 = { let mut __t = t_45; let __v = Arc::<str>::from("s:x"); __nm_push("strata.verification.lean_diff.setting_value", &mut __t, __v); __t };
t_47 = { let mut __t = t_46; let __v = Arc::<str>::from("i:1"); __nm_push("strata.verification.lean_diff.setting_value", &mut __t, __v); __t };
r_48 = { let mut __t = t_47; let __v = Arc::<str>::from("b:1"); __nm_push("strata.verification.lean_diff.setting_value", &mut __t, __v); __t };
}
r_49 = r_48;
}
r_50 = r_49;
}
r_51 = r_50;
}
r_52 = r_51;
}
r_53 = r_52;
}
x_54 = r_53;
t_55 = t_12.f_1.clone();
t_56 = k_strata_verification_lean_diff_Lcg_pick_01f2e795_u(t_55, x_54);
t_57 = t_56.f_0.clone();
t_58 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_57)) };
t_59 = t_56.f_1.clone();
r_60 = Tstd_Tuple2_b507a8db { f_0: t_58, f_1: t_59 };
}
r_61 = r_60;
}
r_62 = r_61;
}
return r_62;
}

pub fn k_strata_verification_lean_diff_setting_wr_067246fb_u(mut a0: Tstrata_verification_lean_diff_Lcg, mut a1: Tstrata_verification_lean_diff_SettingGuess) -> Tstd_Tuple3_b877ac5d {
let mut t_0: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_1: u64 = 0u64;
let mut t_2: u8 = 0u8;
let mut t_3: u64 = 0u64;
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: u64 = 0u64;
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: u8 = 0u8;
let mut r_10: u64 = 0u64;
let mut r_11: u64 = 0u64;
let mut x_12: u64 = 0u64;
let mut x_13: u64 = 0u64;
let mut t_14: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_15: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_16: u64 = 0u64;
let mut t_17: u8 = 0u8;
let mut t_18: u64 = 0u64;
let mut t_19: u8 = 0u8;
let mut t_20: u8 = 0u8;
let mut t_21: u64 = 0u64;
let mut t_22: u8 = 0u8;
let mut t_23: u8 = 0u8;
let mut t_24: u8 = 0u8;
let mut t_25: u64 = 0u64;
let mut t_26: u8 = 0u8;
let mut t_27: u64 = 0u64;
let mut t_28: u8 = 0u8;
let mut t_29: u8 = 0u8;
let mut r_30: u64 = 0u64;
let mut t_31: u64 = 0u64;
let mut t_32: u8 = 0u8;
let mut t_33: u8 = 0u8;
let mut t_34: u64 = 0u64;
let mut t_35: u8 = 0u8;
let mut t_36: u8 = 0u8;
let mut t_37: u8 = 0u8;
let mut t_38: u64 = 0u64;
let mut t_39: u8 = 0u8;
let mut t_40: u8 = 0u8;
let mut t_41: u64 = 0u64;
let mut t_42: u8 = 0u8;
let mut t_43: u8 = 0u8;
let mut t_44: u8 = 0u8;
let mut t_45: u64 = 0u64;
let mut t_46: u64 = 0u64;
let mut t_47: u8 = 0u8;
let mut t_48: u8 = 0u8;
let mut t_49: u64 = 0u64;
let mut t_50: u8 = 0u8;
let mut t_51: u8 = 0u8;
let mut t_52: u8 = 0u8;
let mut t_53: u64 = 0u64;
let mut t_54: u64 = 0u64;
let mut r_55: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut r_56: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut r_57: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut r_58: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut r_59: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut r_60: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut r_61: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut x_62: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut t_63: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_64: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_65: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_66: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: u8 = 0u8;
let mut t_69: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_70: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_71: u64 = 0u64;
let mut t_72: u8 = 0u8;
let mut t_73: u8 = 0u8;
let mut t_74: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_75: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_76: u64 = 0u64;
let mut t_77: u64 = 0u64;
let mut t_78: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_79: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_80: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_81: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_82: Tstd_Tuple2_cfa18f76 = Tstd_Tuple2_cfa18f76::__nm_zero();
let mut t_83: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_84: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_85: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_86: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_87: u64 = 0u64;
let mut t_88: u8 = 0u8;
let mut t_89: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_90: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_91: u64 = 0u64;
let mut t_92: u64 = 0u64;
let mut t_93: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_94: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_95: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_96: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_97: Tstd_Tuple2_cfa18f76 = Tstd_Tuple2_cfa18f76::__nm_zero();
let mut t_98: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_99: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_100: Tstd_Tuple2_cfa18f76 = Tstd_Tuple2_cfa18f76::__nm_zero();
let mut t_101: Big = Big::default();
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: Arc<str> = Arc::<str>::from("");
let mut t_104: Arc<str> = Arc::<str>::from("");
let mut t_105: Arc<str> = Arc::<str>::from("");
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_109: Arc<str> = Arc::<str>::from("");
let mut x_110: Arc<str> = Arc::<str>::from("");
let mut t_111: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_112: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_113: u64 = 0u64;
let mut t_114: u8 = 0u8;
let mut t_115: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_116: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_117: u64 = 0u64;
let mut t_118: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_119: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_120: Tstd_Map_035f244f = Tstd_Map_035f244f::__nm_zero();
let mut t_121: u64 = 0u64;
let mut t_122: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_123: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_124: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_125: Arc<str> = Arc::<str>::from("");
let mut t_126: Tstd_Tuple2_b507a8db = Tstd_Tuple2_b507a8db::__nm_zero();
let mut t_127: Big = Big::default();
let mut t_128: Arc<str> = Arc::<str>::from("");
let mut t_129: Arc<str> = Arc::<str>::from("");
let mut t_130: Arc<str> = Arc::<str>::from("");
let mut x_131: Arc<str> = Arc::<str>::from("");
let mut t_132: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_133: Tstd_Map_035f244f = Tstd_Map_035f244f::__nm_zero();
let mut x_134: u64 = 0u64;
let mut x_135: u64 = 0u64;
let mut t_136: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_137: Tstd_Map_035f244f = Tstd_Map_035f244f::__nm_zero();
let mut x_138: Tstd_Map_035f244f = Tstd_Map_035f244f::__nm_zero();
let mut t_139: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_140: Arc<str> = Arc::<str>::from("");
let mut r_141: u8 = 0u8;
let mut x_142: u8 = 0u8;
let mut t_143: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_144: Tstd_Map_035f244f = Tstd_Map_035f244f::__nm_zero();
let mut t_145: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_146: Tstd_Map_035f244f = Tstd_Map_035f244f::__nm_zero();
let mut r_147: Tstd_Map_035f244f = Tstd_Map_035f244f::__nm_zero();
let mut x_148: Tstd_Map_035f244f = Tstd_Map_035f244f::__nm_zero();
let mut x_149: Tstrata_verification_lean_diff_SettingGuess = Tstrata_verification_lean_diff_SettingGuess::__nm_zero();
let mut t_150: Arc<str> = Arc::<str>::from("");
let mut t_151: Arc<str> = Arc::<str>::from("");
let mut t_152: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_153: u64 = 0u64;
let mut t_154: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_155: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_156: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_157: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut t_158: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
t_0 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(a0, 12u64);
t_1 = t_0.f_0.clone();
t_2 = (((t_1) == (0u64)) as u8);
if (t_2) != 0 {
r_11 = 3u64;
} else {
t_3 = t_0.f_0.clone();
t_4 = (((t_3) < (1u64)) as u8);
t_5 = ((t_4) ^ (1u8));
t_6 = t_0.f_0.clone();
t_7 = (((2u64) < (t_6)) as u8);
t_8 = ((t_7) ^ (1u8));
t_9 = ((t_5) & (t_8));
if (t_9) != 0 {
r_10 = 2u64;
} else {
r_10 = 1u64;
}
r_11 = r_10;
}
x_12 = r_11;
x_13 = k_strata_verification_lean_diff_home_of_1aea1bc5(x_12);
t_14 = t_0.f_1.clone();
t_15 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_14, 20u64);
t_16 = t_15.f_0.clone();
t_17 = (((t_16) == (0u64)) as u8);
if (t_17) != 0 {
r_61 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C1) };
} else {
t_18 = t_15.f_0.clone();
t_19 = (((t_18) < (1u64)) as u8);
t_20 = ((t_19) ^ (1u8));
t_21 = t_15.f_0.clone();
t_22 = (((2u64) < (t_21)) as u8);
t_23 = ((t_22) ^ (1u8));
t_24 = ((t_20) & (t_23));
if (t_24) != 0 {
r_60 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C2) };
} else {
t_25 = t_15.f_0.clone();
t_26 = (((t_25) == (3u64)) as u8);
if (t_26) != 0 {
r_59 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(999u64)) };
} else {
t_27 = t_15.f_0.clone();
t_28 = (((t_27) == (4u64)) as u8);
if (t_28) != 0 {
t_29 = (((x_13) == (100u64)) as u8);
if (t_29) != 0 {
r_30 = 201u64;
} else {
r_30 = 101u64;
}
r_58 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(r_30)) };
} else {
t_31 = t_15.f_0.clone();
t_32 = (((t_31) < (5u64)) as u8);
t_33 = ((t_32) ^ (1u8));
t_34 = t_15.f_0.clone();
t_35 = (((9u64) < (t_34)) as u8);
t_36 = ((t_35) ^ (1u8));
t_37 = ((t_33) & (t_36));
if (t_37) != 0 {
r_57 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(x_13)) };
} else {
t_38 = t_15.f_0.clone();
t_39 = (((t_38) < (10u64)) as u8);
t_40 = ((t_39) ^ (1u8));
t_41 = t_15.f_0.clone();
t_42 = (((13u64) < (t_41)) as u8);
t_43 = ((t_42) ^ (1u8));
t_44 = ((t_40) & (t_43));
if (t_44) != 0 {
t_45 = (x_13).wrapping_add(1u64);
r_56 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(t_45)) };
} else {
t_46 = t_15.f_0.clone();
t_47 = (((t_46) < (14u64)) as u8);
t_48 = ((t_47) ^ (1u8));
t_49 = t_15.f_0.clone();
t_50 = (((16u64) < (t_49)) as u8);
t_51 = ((t_50) ^ (1u8));
t_52 = ((t_48) & (t_51));
if (t_52) != 0 {
t_53 = (x_13).wrapping_add(2u64);
r_55 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(t_53)) };
} else {
t_54 = (x_13).wrapping_add(3u64);
r_55 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(t_54)) };
}
r_56 = r_55;
}
r_57 = r_56;
}
r_58 = r_57;
}
r_59 = r_58;
}
r_60 = r_59;
}
r_61 = r_60;
}
x_62 = r_61;
t_63 = t_15.f_1.clone();
t_64 = k_strata_verification_lean_diff_setting_na_981cad64(t_63);
t_65 = t_64.f_1.clone();
t_66 = k_strata_verification_lean_diff_setting_le_7cb6d118(t_65);
t_67 = t_66.f_0.clone();
t_68 = __nm_seq(&*(t_67), &*(Arc::<str>::from("team")));
if (t_68) != 0 {
t_69 = t_66.f_1.clone();
t_70 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_69, 10u64);
t_71 = t_70.f_0.clone();
t_72 = (((t_71) == (0u64)) as u8);
t_73 = ((t_72) ^ (1u8));
if (t_73) != 0 {
t_74 = t_70.f_1.clone();
t_75 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_74, 3u64);
t_76 = t_75.f_0.clone();
t_77 = (1u64).wrapping_add(t_76);
t_78 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(t_77)) };
t_79 = t_75.f_1.clone();
r_82 = Tstd_Tuple2_cfa18f76 { f_0: t_78, f_1: t_79 };
} else {
t_80 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_81 = t_70.f_1.clone();
r_82 = Tstd_Tuple2_cfa18f76 { f_0: t_80, f_1: t_81 };
}
t_83 = r_82.f_0.clone();
t_84 = r_82.f_1.clone();
r_100 = Tstd_Tuple2_cfa18f76 { f_0: t_83, f_1: t_84 };
} else {
t_85 = t_66.f_1.clone();
t_86 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_85, 8u64);
t_87 = t_86.f_0.clone();
t_88 = (((t_87) == (0u64)) as u8);
if (t_88) != 0 {
t_89 = t_86.f_1.clone();
t_90 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_89, 3u64);
t_91 = t_90.f_0.clone();
t_92 = (1u64).wrapping_add(t_91);
t_93 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(t_92)) };
t_94 = t_90.f_1.clone();
r_97 = Tstd_Tuple2_cfa18f76 { f_0: t_93, f_1: t_94 };
} else {
t_95 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_96 = t_86.f_1.clone();
r_97 = Tstd_Tuple2_cfa18f76 { f_0: t_95, f_1: t_96 };
}
t_98 = r_97.f_0.clone();
t_99 = r_97.f_1.clone();
r_100 = Tstd_Tuple2_cfa18f76 { f_0: t_98, f_1: t_99 };
}
t_101 = __nm_bofu(((x_12) as u128));
t_102 = __nm_bdec(t_101);
t_103 = __nm_cat(&*(t_102), &*(Arc::<str>::from("/")));
t_104 = t_64.f_0.clone();
t_105 = __nm_cat(&*(t_103), &*(t_104));
t_106 = __nm_cat(&*(t_105), &*(Arc::<str>::from("/")));
t_107 = t_66.f_0.clone();
t_108 = r_100.f_0.clone();
t_109 = k_strata_verification_lean_diff_setting_su_ea41d46a_u(t_107, t_108, x_62.clone());
x_110 = __nm_cat(&*(t_106), &*(t_109));
t_111 = r_100.f_1.clone();
t_112 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_111, 6u64);
t_113 = t_112.f_0.clone();
t_114 = (((t_113) == (0u64)) as u8);
if (t_114) != 0 {
t_115 = t_112.f_1.clone();
t_116 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_115, 4u64);
t_117 = t_116.f_0.clone();
t_118 = t_116.f_1.clone();
r_123 = Tstd_Tuple2_7557765a { f_0: t_117, f_1: t_118 };
} else {
t_119 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_120 = a1.f_0.clone();
t_121 = k_std_map_get_or_49313b25_u(t_119, t_120, x_110.clone(), 0u64);
t_122 = t_112.f_1.clone();
r_123 = Tstd_Tuple2_7557765a { f_0: t_121, f_1: t_122 };
}
t_124 = r_123.f_1.clone();
t_125 = t_64.f_0.clone();
t_126 = k_strata_verification_lean_diff_setting_va_e6767d51_u(t_124, t_125);
t_127 = __nm_bofu(((x_12) as u128));
t_128 = __nm_bdec(t_127);
t_129 = __nm_cat(&*(t_128), &*(Arc::<str>::from("/")));
t_130 = t_64.f_0.clone();
x_131 = __nm_cat(&*(t_129), &*(t_130));
t_132 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_133 = a1.f_1.clone();
x_134 = k_std_map_get_or_49313b25_u(t_132, t_133, x_131.clone(), 0u64);
x_135 = (x_134).wrapping_add(1u64);
t_136 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_137 = a1.f_1.clone();
x_138 = k_std_map_insert_3344fe7b_u(t_136, t_137, x_131, x_135);
t_139 = t_126.f_0.clone();
{ let __nm_s = t_139;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_141 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_140 = __f0.clone();
r_141 = 1u8;
}
_ => {
__nm_trap();
}
}
}
x_142 = r_141;
if (x_142) != 0 {
t_143 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_144 = a1.f_0.clone();
r_147 = k_std_map_insert_3344fe7b_u(t_143, t_144, x_110, x_135);
} else {
t_145 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_146 = a1.f_0.clone();
r_147 = k_std_map_remove_33491e74_u(t_145, t_146, x_110);
}
x_148 = r_147;
x_149 = Tstrata_verification_lean_diff_SettingGuess { f_0: x_148, f_1: x_138 };
t_150 = t_64.f_0.clone();
t_151 = t_66.f_0.clone();
t_152 = r_100.f_0.clone();
t_153 = r_123.f_0.clone();
t_154 = t_126.f_0.clone();
t_155 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C23(t_150, t_151, t_152, t_153, t_154)) };
t_156 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_157 = Tstrata_verification_lean_diff_Op { f_0: x_12, f_1: x_62, f_2: 1u64, f_3: t_155, f_4: t_156 };
t_158 = t_126.f_1.clone();
return Tstd_Tuple3_b877ac5d { f_0: t_157, f_1: t_158, f_2: x_149 };
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61(mut a0: u64) -> Arc<dyn Fn(Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_verification_lean_diff_Op>>| -> Arc<Vec<Tstrata_verification_lean_diff_Op>> { k_strata_verification_lean_diff_with_curso_cd68cd61_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>>>) };
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_l_0(mut cp_1: u64, mut a0: Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>> {
let mut t_2: u64 = 0u64;
let mut x_3: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_4: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u8 = 0u8;
let mut t_7: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_8: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_9: u64 = 0u64;
let mut t_10: u8 = 0u8;
let mut t_11: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_12: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_13: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_16: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_17: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut r_20: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_21: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_22: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_23: u64 = 0u64;
let mut t_24: u8 = 0u8;
let mut t_25: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_26: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_27: u64 = 0u64;
let mut t_28: u64 = 0u64;
let mut t_29: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_30: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_31: u64 = 0u64;
let mut t_32: u64 = 0u64;
let mut r_33: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_34: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_35: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_36: u64 = 0u64;
let mut x_37: i64 = 0i64;
let mut t_38: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_39: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_40: u64 = 0u64;
let mut t_41: u8 = 0u8;
let mut t_42: Big = Big::default();
let mut t_43: Big = Big::default();
let mut t_44: Big = Big::default();
let mut r_45: i64 = 0i64;
let mut x_46: i64 = 0i64;
let mut t_47: u64 = 0u64;
let mut x_48: i64 = 0i64;
let mut t_49: Big = Big::default();
let mut t_50: i64 = 0i64;
let mut t_51: u8 = 0u8;
let mut t_52: i64 = 0i64;
let mut t_53: Big = Big::default();
let mut t_54: i64 = 0i64;
let mut r_55: i64 = 0i64;
let mut x_56: i64 = 0i64;
let mut t_57: Big = Big::default();
let mut t_58: i64 = 0i64;
let mut t_59: u8 = 0u8;
let mut t_60: i64 = 0i64;
let mut t_61: Big = Big::default();
let mut t_62: i64 = 0i64;
let mut r_63: i64 = 0i64;
let mut x_64: i64 = 0i64;
let mut t_65: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_66: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut t_67: u64 = 0u64;
let mut t_68: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut t_71: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_72: Big = Big::default();
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Big = Big::default();
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_80: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_81: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_82: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_83: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut x_84: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_85: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_86: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_87: u64 = 0u64;
let mut t_88: u8 = 0u8;
let mut t_89: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_90: Arc<str> = Arc::<str>::from("");
let mut t_91: Arc<str> = Arc::<str>::from("");
let mut t_92: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_93: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_94: u64 = 0u64;
let mut t_95: u8 = 0u8;
let mut t_96: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_97: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_98: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: Arc<str> = Arc::<str>::from("");
let mut t_104: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_105: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_106: u64 = 0u64;
let mut t_107: u8 = 0u8;
let mut t_108: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_109: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_110: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_111: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_112: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_113: u64 = 0u64;
let mut t_114: i64 = 0i64;
let mut t_115: i64 = 0i64;
let mut t_116: Big = Big::default();
let mut t_117: i64 = 0i64;
let mut t_118: i64 = 0i64;
let mut t_119: Big = Big::default();
let mut t_120: Arc<str> = Arc::<str>::from("");
let mut t_121: Arc<str> = Arc::<str>::from("");
let mut t_122: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_123: u64 = 0u64;
let mut t_124: i64 = 0i64;
let mut t_125: i64 = 0i64;
let mut t_126: Big = Big::default();
let mut t_127: i64 = 0i64;
let mut t_128: i64 = 0i64;
let mut t_129: Big = Big::default();
let mut t_130: Arc<str> = Arc::<str>::from("");
let mut t_131: Arc<str> = Arc::<str>::from("");
let mut t_132: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_133: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_134: u64 = 0u64;
let mut t_135: u8 = 0u8;
let mut t_136: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_137: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_138: u64 = 0u64;
let mut t_139: u8 = 0u8;
let mut t_140: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_141: Arc<str> = Arc::<str>::from("");
let mut t_142: Arc<str> = Arc::<str>::from("");
let mut t_143: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_144: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_145: u64 = 0u64;
let mut t_146: u8 = 0u8;
let mut t_147: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_148: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_149: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_150: Arc<str> = Arc::<str>::from("");
let mut t_151: Arc<str> = Arc::<str>::from("");
let mut t_152: Arc<str> = Arc::<str>::from("");
let mut t_153: Arc<str> = Arc::<str>::from("");
let mut t_154: Arc<str> = Arc::<str>::from("");
let mut t_155: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_156: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_157: u64 = 0u64;
let mut t_158: u8 = 0u8;
let mut t_159: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_160: Arc<str> = Arc::<str>::from("");
let mut t_161: Arc<str> = Arc::<str>::from("");
let mut t_162: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_163: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_164: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_165: u64 = 0u64;
let mut t_166: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_167: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_168: u64 = 0u64;
let mut t_169: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_170: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_171: u64 = 0u64;
let mut t_172: i64 = 0i64;
let mut t_173: i64 = 0i64;
let mut t_174: Big = Big::default();
let mut t_175: Arc<str> = Arc::<str>::from("");
let mut t_176: Arc<str> = Arc::<str>::from("");
let mut t_177: Arc<str> = Arc::<str>::from("");
let mut t_178: u64 = 0u64;
let mut t_179: i64 = 0i64;
let mut t_180: i64 = 0i64;
let mut t_181: Big = Big::default();
let mut t_182: Arc<str> = Arc::<str>::from("");
let mut t_183: Arc<str> = Arc::<str>::from("");
let mut t_184: Arc<str> = Arc::<str>::from("");
let mut t_185: Big = Big::default();
let mut t_186: Arc<str> = Arc::<str>::from("");
let mut t_187: Arc<str> = Arc::<str>::from("");
let mut t_188: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_189: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_190: Tstd_Tuple3_8d4b9b2a = Tstd_Tuple3_8d4b9b2a::__nm_zero();
let mut r_191: Tstd_Tuple3_8d4b9b2a = Tstd_Tuple3_8d4b9b2a::__nm_zero();
let mut r_192: Tstd_Tuple3_8d4b9b2a = Tstd_Tuple3_8d4b9b2a::__nm_zero();
let mut r_193: Tstd_Tuple3_8d4b9b2a = Tstd_Tuple3_8d4b9b2a::__nm_zero();
let mut r_194: Tstd_Tuple3_8d4b9b2a = Tstd_Tuple3_8d4b9b2a::__nm_zero();
let mut r_195: Tstd_Tuple3_8d4b9b2a = Tstd_Tuple3_8d4b9b2a::__nm_zero();
let mut r_196: Tstd_Tuple3_8d4b9b2a = Tstd_Tuple3_8d4b9b2a::__nm_zero();
let mut t_197: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_198: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_199: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_200: u64 = 0u64;
let mut t_201: u8 = 0u8;
let mut t_202: u64 = 0u64;
let mut t_203: u8 = 0u8;
let mut t_204: u64 = 0u64;
let mut t_205: u8 = 0u8;
let mut t_206: u8 = 0u8;
let mut t_207: u64 = 0u64;
let mut t_208: u8 = 0u8;
let mut t_209: u8 = 0u8;
let mut t_210: u8 = 0u8;
let mut t_211: u64 = 0u64;
let mut t_212: u8 = 0u8;
let mut r_213: u64 = 0u64;
let mut r_214: u64 = 0u64;
let mut r_215: u64 = 0u64;
let mut r_216: u64 = 0u64;
let mut t_217: Big = Big::default();
let mut t_218: Arc<str> = Arc::<str>::from("");
let mut t_219: Arc<str> = Arc::<str>::from("");
let mut x_220: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_221: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_222: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_223: Big = Big::default();
let mut t_224: u64 = 0u64;
let mut t_225: u64 = 0u64;
let mut t_226: Big = Big::default();
let mut t_227: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_228: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_229: Tstd_Tuple2_47d8a419 = Tstd_Tuple2_47d8a419::__nm_zero();
let mut t_230: Tstd_Tuple2_47d8a419 = Tstd_Tuple2_47d8a419::__nm_zero();
let mut t_231: Big = Big::default();
let mut t_232: u64 = 0u64;
let mut t_233: u64 = 0u64;
let mut t_235: Big = Big::default();
let mut t_236: u8 = 0u8;
let mut t_237: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_238: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_239: u64 = 0u64;
let mut t_240: u8 = 0u8;
let mut t_241: u8 = 0u8;
let mut t_242: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_243: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_244: u64 = 0u64;
let mut t_245: u8 = 0u8;
let mut t_246: u64 = 0u64;
let mut t_247: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_248: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_249: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_250: u64 = 0u64;
let mut t_251: u8 = 0u8;
let mut t_252: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_253: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_254: u64 = 0u64;
let mut t_255: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_256: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_257: Arc<str> = Arc::<str>::from("");
let mut t_258: Arc<str> = Arc::<str>::from("");
let mut t_259: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_260: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_261: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_262: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_263: u64 = 0u64;
let mut t_264: u8 = 0u8;
let mut t_265: u64 = 0u64;
let mut t_266: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_267: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_268: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_269: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_270: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_271: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_272: u64 = 0u64;
let mut t_273: u8 = 0u8;
let mut t_274: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_275: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut t_276: Big = Big::default();
let mut t_277: Big = Big::default();
let mut t_278: i64 = 0i64;
let mut t_279: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut t_280: Big = Big::default();
let mut t_281: i64 = 0i64;
let mut t_282: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut t_283: Tstd_Tuple2_96f9e85c = Tstd_Tuple2_96f9e85c::__nm_zero();
let mut t_284: u64 = 0u64;
let mut t_285: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_286: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_287: i64 = 0i64;
let mut t_288: Big = Big::default();
let mut t_289: Arc<str> = Arc::<str>::from("");
let mut t_290: Arc<str> = Arc::<str>::from("");
let mut t_291: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_292: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_293: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_294: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_295: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_296: u64 = 0u64;
let mut t_297: u64 = 0u64;
let mut t_298: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_299: u64 = 0u64;
let mut t_300: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_301: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_302: u64 = 0u64;
let mut t_303: i64 = 0i64;
let mut t_304: i64 = 0i64;
let mut t_305: Big = Big::default();
let mut t_306: i64 = 0i64;
let mut t_307: i64 = 0i64;
let mut t_308: Big = Big::default();
let mut t_309: Arc<str> = Arc::<str>::from("");
let mut t_310: Arc<str> = Arc::<str>::from("");
let mut t_311: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_312: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_313: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_314: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_315: Tstd_Tuple2_45ef2c52 = Tstd_Tuple2_45ef2c52::__nm_zero();
let mut r_316: Tstd_Tuple2_45ef2c52 = Tstd_Tuple2_45ef2c52::__nm_zero();
let mut r_317: Tstd_Tuple2_45ef2c52 = Tstd_Tuple2_45ef2c52::__nm_zero();
let mut r_318: Tstd_Tuple2_45ef2c52 = Tstd_Tuple2_45ef2c52::__nm_zero();
let mut t_319: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_320: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut t_321: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_322: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_323: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut x_324: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_325: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_326: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_327: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut r_328: Tstd_Tuple2_47d8a419 = Tstd_Tuple2_47d8a419::__nm_zero();
let mut t_329: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_330: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_331: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_332: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_333: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut r_334: Tstd_Tuple3_b18943ad = Tstd_Tuple3_b18943ad::__nm_zero();
let mut t_335: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_336: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut t_337: Arc<str> = Arc::<str>::from("");
let mut t_338: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_339: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_340: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_341: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut x_342: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_343: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut x_344: Big = Big::default();
let mut t_345: Big = Big::default();
let mut x_346: Big = Big::default();
let mut t_347: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_348: Big = Big::default();
let mut t_349: Big = Big::default();
let mut t_350: u64 = 0u64;
let mut t_351: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_352: u64 = 0u64;
let mut t_353: Big = Big::default();
let mut x_354: Big = Big::default();
let mut t_355: Big = Big::default();
let mut t_356: Big = Big::default();
let mut t_357: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_358: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_359: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_360: Big = Big::default();
let mut t_361: Big = Big::default();
let mut t_362: Big = Big::default();
let mut t_363: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut r_364: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
t_2 = ((cp_1) ^ (7166760222146584429u64));
x_3 = Tstrata_verification_lean_diff_Lcg { f_0: t_2 };
t_4 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(x_3, 4u64);
t_5 = t_4.f_0.clone();
t_6 = (((t_5) == (0u64)) as u8);
if (t_6) != 0 {
r_364 = a0;
} else {
t_7 = t_4.f_1.clone();
t_8 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_7, 4u64);
t_9 = t_8.f_0.clone();
t_10 = (((t_9) == (0u64)) as u8);
if (t_10) != 0 {
t_11 = t_8.f_1.clone();
t_12 = k_strata_verification_lean_diff_LONG_NAMES_6bd9b0f0(0u8);
t_13 = k_strata_verification_lean_diff_Lcg_pick_01f2e795_u(t_11, t_12);
t_14 = t_13.f_0.clone();
t_15 = t_13.f_1.clone();
r_20 = Tstd_Tuple2_6bb4b856 { f_0: t_14, f_1: t_15 };
} else {
t_16 = t_8.f_1.clone();
t_17 = k_strata_verification_lean_diff_word_3de29cea(t_16);
t_18 = t_17.f_0.clone();
t_19 = __nm_cat(&*(Arc::<str>::from("s:")), &*(t_18));
r_20 = Tstd_Tuple2_6bb4b856 { f_0: t_19, ..t_17 };
}
t_21 = r_20.f_1.clone();
t_22 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_21, 8u64);
t_23 = t_22.f_0.clone();
t_24 = (((t_23) == (0u64)) as u8);
if (t_24) != 0 {
t_25 = t_22.f_1.clone();
t_26 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_25, 3u64);
t_27 = t_26.f_0.clone();
t_28 = (199u64).wrapping_add(t_27);
r_33 = Tstd_Tuple2_7557765a { f_0: t_28, ..t_26 };
} else {
t_29 = t_22.f_1.clone();
t_30 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_29, 30u64);
t_31 = t_30.f_0.clone();
t_32 = (4u64).wrapping_add(t_31);
r_33 = Tstd_Tuple2_7557765a { f_0: t_32, ..t_30 };
}
t_34 = r_33.f_1.clone();
t_35 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_34, 10u64);
t_36 = t_35.f_0.clone();
x_37 = ((t_36) as i64);
t_38 = t_35.f_1.clone();
t_39 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_38, 2u64);
t_40 = t_39.f_0.clone();
t_41 = (((t_40) == (0u64)) as u8);
if (t_41) != 0 {
t_42 = Big::S(1i64);
if (((__nm_blt(t_42.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_42.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*(Arc::<str>::from("i64 out of range")));
} else {
}
r_45 = ((__nm_btos(t_42)) as i64);
} else {
t_43 = Big::S(1i64);
t_44 = __nm_bneg(t_43);
if (((__nm_blt(t_44.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_44.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*(Arc::<str>::from("i64 out of range")));
} else {
}
r_45 = ((__nm_btos(t_44)) as i64);
}
x_46 = r_45;
t_47 = r_33.f_0.clone();
x_48 = ((t_47) as i64);
t_49 = Big::S(1i64);
if (((__nm_blt(t_49.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_49.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_50 = ((__nm_btos(t_49)) as i64);
t_51 = (((x_46) == (t_50)) as u8);
if (t_51) != 0 {
r_55 = x_37;
} else {
t_52 = (x_37).wrapping_sub(x_48);
t_53 = Big::S(1i64);
if (((__nm_blt(t_53.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_53.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_54 = ((__nm_btos(t_53)) as i64);
r_55 = (t_52).wrapping_add(t_54);
}
x_56 = r_55;
t_57 = Big::S(1i64);
if (((__nm_blt(t_57.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_57.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_58 = ((__nm_btos(t_57)) as i64);
t_59 = (((x_46) == (t_58)) as u8);
if (t_59) != 0 {
t_60 = (x_37).wrapping_add(x_48);
t_61 = Big::S(1i64);
if (((__nm_blt(t_61.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_61.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_62 = ((__nm_btos(t_61)) as i64);
r_63 = (t_60).wrapping_sub(t_62);
} else {
r_63 = x_37;
}
x_64 = r_63;
t_65 = Arc::new(Vec::<Tstrata_verification_lean_diff_Op>::new());
t_66 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(100u64)) };
t_67 = r_33.f_0.clone();
t_68 = Arc::new(Vec::<Arc<str>>::new());
t_69 = r_20.f_0.clone();
t_70 = __nm_cat(&*(Arc::<str>::from("1=")), &*(t_69));
t_71 = { let mut __t = t_68; let __v = t_70; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_72 = __nm_bofs(((x_37) as i128));
t_73 = __nm_bdec(t_72);
t_74 = __nm_cat(&*(Arc::<str>::from("2=seq:")), &*(t_73));
t_75 = __nm_cat(&*(t_74), &*(Arc::<str>::from(":")));
t_76 = __nm_bofs(((x_46) as i128));
t_77 = __nm_bdec(t_76);
t_78 = __nm_cat(&*(t_75), &*(t_77));
t_79 = { let mut __t = t_71; let __v = t_78; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_80 = { let mut __t = t_79; let __v = Arc::<str>::from("3=b:1"); __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_81 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C32(t_67, t_80)) };
t_82 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_83 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_66, f_2: 1u64, f_3: t_81, f_4: t_82 };
x_84 = { let mut __t = t_65; let __v = t_83; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_85 = t_39.f_1.clone();
t_86 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_85, 8u64);
t_87 = t_86.f_0.clone();
t_88 = (((t_87) == (6u64)) as u8);
if (t_88) != 0 {
t_89 = Arc::new(Vec::<Arc<str>>::new());
t_90 = r_20.f_0.clone();
t_91 = __nm_cat(&*(Arc::<str>::from("name=")), &*(t_90));
t_92 = { let mut __t = t_89; let __v = t_91; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_93 = t_86.f_1.clone();
r_196 = Tstd_Tuple3_8d4b9b2a { f_0: Arc::<str>::from("q_name"), f_1: t_92, f_2: t_93 };
} else {
t_94 = t_86.f_0.clone();
t_95 = (((t_94) == (7u64)) as u8);
if (t_95) != 0 {
t_96 = t_86.f_1.clone();
t_97 = k_strata_verification_lean_diff_word_3de29cea(t_96);
t_98 = Arc::new(Vec::<Arc<str>>::new());
t_99 = r_20.f_0.clone();
t_100 = __nm_cat(&*(Arc::<str>::from("names=l:")), &*(t_99));
t_101 = __nm_cat(&*(t_100), &*(Arc::<str>::from(",s:")));
t_102 = t_97.f_0.clone();
t_103 = __nm_cat(&*(t_101), &*(t_102));
t_104 = { let mut __t = t_98; let __v = t_103; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_105 = t_97.f_1.clone();
r_195 = Tstd_Tuple3_8d4b9b2a { f_0: Arc::<str>::from("q_inp"), f_1: t_104, f_2: t_105 };
} else {
t_106 = t_86.f_0.clone();
t_107 = (((t_106) == (0u64)) as u8);
if (t_107) != 0 {
t_108 = t_86.f_1.clone();
t_109 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_108, 3u64);
t_110 = t_109.f_1.clone();
t_111 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_110, 3u64);
t_112 = Arc::new(Vec::<Arc<str>>::new());
t_113 = t_109.f_0.clone();
t_114 = ((t_113) as i64);
t_115 = (x_56).wrapping_add(t_114);
t_116 = Big::S(1i64);
if (((__nm_blt(t_116.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_116.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_117 = ((__nm_btos(t_116)) as i64);
t_118 = (t_115).wrapping_sub(t_117);
t_119 = __nm_bofs(((t_118) as i128));
t_120 = __nm_bdec(t_119);
t_121 = __nm_cat(&*(Arc::<str>::from("lo=i:")), &*(t_120));
t_122 = { let mut __t = t_112; let __v = t_121; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_123 = t_111.f_0.clone();
t_124 = ((t_123) as i64);
t_125 = (x_64).wrapping_add(t_124);
t_126 = Big::S(1i64);
if (((__nm_blt(t_126.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_126.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_127 = ((__nm_btos(t_126)) as i64);
t_128 = (t_125).wrapping_sub(t_127);
t_129 = __nm_bofs(((t_128) as i128));
t_130 = __nm_bdec(t_129);
t_131 = __nm_cat(&*(Arc::<str>::from("hi=i:")), &*(t_130));
t_132 = { let mut __t = t_122; let __v = t_131; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_133 = t_111.f_1.clone();
r_194 = Tstd_Tuple3_8d4b9b2a { f_0: Arc::<str>::from("q_range"), f_1: t_132, f_2: t_133 };
} else {
t_134 = t_86.f_0.clone();
t_135 = (((t_134) == (1u64)) as u8);
if (t_135) != 0 {
t_136 = Arc::new(Vec::<Arc<str>>::new());
t_137 = t_86.f_1.clone();
r_193 = Tstd_Tuple3_8d4b9b2a { f_0: Arc::<str>::from("q_high"), f_1: t_136, f_2: t_137 };
} else {
t_138 = t_86.f_0.clone();
t_139 = (((t_138) == (2u64)) as u8);
if (t_139) != 0 {
t_140 = Arc::new(Vec::<Arc<str>>::new());
t_141 = r_20.f_0.clone();
t_142 = __nm_cat(&*(Arc::<str>::from("name=")), &*(t_141));
t_143 = { let mut __t = t_140; let __v = t_142; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_144 = t_86.f_1.clone();
r_192 = Tstd_Tuple3_8d4b9b2a { f_0: Arc::<str>::from("q_pair"), f_1: t_143, f_2: t_144 };
} else {
t_145 = t_86.f_0.clone();
t_146 = (((t_145) == (3u64)) as u8);
if (t_146) != 0 {
t_147 = t_86.f_1.clone();
t_148 = k_strata_verification_lean_diff_word_3de29cea(t_147);
t_149 = Arc::new(Vec::<Arc<str>>::new());
t_150 = r_20.f_0.clone();
t_151 = __nm_cat(&*(Arc::<str>::from("names=l:")), &*(t_150));
t_152 = __nm_cat(&*(t_151), &*(Arc::<str>::from(",s:")));
t_153 = t_148.f_0.clone();
t_154 = __nm_cat(&*(t_152), &*(t_153));
t_155 = { let mut __t = t_149; let __v = t_154; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_156 = t_148.f_1.clone();
r_191 = Tstd_Tuple3_8d4b9b2a { f_0: Arc::<str>::from("q_in_pair"), f_1: t_155, f_2: t_156 };
} else {
t_157 = t_86.f_0.clone();
t_158 = (((t_157) == (4u64)) as u8);
if (t_158) != 0 {
t_159 = Arc::new(Vec::<Arc<str>>::new());
t_160 = r_20.f_0.clone();
t_161 = __nm_cat(&*(Arc::<str>::from("names=l:")), &*(t_160));
t_162 = { let mut __t = t_159; let __v = t_161; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_163 = t_86.f_1.clone();
r_190 = Tstd_Tuple3_8d4b9b2a { f_0: Arc::<str>::from("q_in_pair_desc"), f_1: t_162, f_2: t_163 };
} else {
t_164 = t_86.f_1.clone();
t_165 = r_33.f_0.clone();
t_166 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_164, t_165);
t_167 = t_166.f_1.clone();
t_168 = r_33.f_0.clone();
t_169 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_167, t_168);
t_170 = Arc::new(Vec::<Arc<str>>::new());
t_171 = t_166.f_0.clone();
t_172 = ((t_171) as i64);
t_173 = (x_56).wrapping_add(t_172);
t_174 = __nm_bofs(((t_173) as i128));
t_175 = __nm_bdec(t_174);
t_176 = __nm_cat(&*(Arc::<str>::from("ranks=l:i:")), &*(t_175));
t_177 = __nm_cat(&*(t_176), &*(Arc::<str>::from(",i:")));
t_178 = t_169.f_0.clone();
t_179 = ((t_178) as i64);
t_180 = (x_56).wrapping_add(t_179);
t_181 = __nm_bofs(((t_180) as i128));
t_182 = __nm_bdec(t_181);
t_183 = __nm_cat(&*(t_177), &*(t_182));
t_184 = __nm_cat(&*(t_183), &*(Arc::<str>::from(",i:")));
t_185 = __nm_bofs(((x_64) as i128));
t_186 = __nm_bdec(t_185);
t_187 = __nm_cat(&*(t_184), &*(t_186));
t_188 = { let mut __t = t_170; let __v = t_187; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_189 = t_169.f_1.clone();
r_190 = Tstd_Tuple3_8d4b9b2a { f_0: Arc::<str>::from("q_in_rank"), f_1: t_188, f_2: t_189 };
}
r_191 = r_190;
}
r_192 = r_191;
}
r_193 = r_192;
}
r_194 = r_193;
}
r_195 = r_194;
}
r_196 = r_195;
}
t_197 = r_196.f_2.clone();
t_198 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_197, 5u64);
t_199 = r_196.f_1.clone();
t_200 = t_198.f_0.clone();
t_201 = (((t_200) == (0u64)) as u8);
if (t_201) != 0 {
r_216 = 1u64;
} else {
t_202 = t_198.f_0.clone();
t_203 = (((t_202) == (1u64)) as u8);
if (t_203) != 0 {
r_215 = 2u64;
} else {
t_204 = t_198.f_0.clone();
t_205 = (((t_204) < (2u64)) as u8);
t_206 = ((t_205) ^ (1u8));
t_207 = t_198.f_0.clone();
t_208 = (((3u64) < (t_207)) as u8);
t_209 = ((t_208) ^ (1u8));
t_210 = ((t_206) & (t_209));
if (t_210) != 0 {
r_214 = 3u64;
} else {
t_211 = t_198.f_0.clone();
t_212 = (((t_211) == (4u64)) as u8);
if (t_212) != 0 {
r_213 = 50u64;
} else {
r_213 = 50u64;
}
r_214 = r_213;
}
r_215 = r_214;
}
r_216 = r_215;
}
t_217 = __nm_bofu(((r_216) as u128));
t_218 = __nm_bdec(t_217);
t_219 = __nm_cat(&*(Arc::<str>::from("page=")), &*(t_218));
x_220 = { let mut __t = t_199; let __v = t_219; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_221 = t_198.f_1.clone();
t_222 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_221, 6u64);
t_223 = Big::S(0i64);
t_224 = t_222.f_0.clone();
t_225 = (3u64).wrapping_add(t_224);
t_226 = __nm_bofu(((t_225) as u128));
t_227 = k_std_array_range_b5e8a0dd_u(t_223, t_226);
t_228 = t_222.f_1.clone();
t_229 = Tstd_Tuple2_47d8a419 { f_0: t_228, f_1: x_84 };
t_230 = t_229;
t_232 = 0u64;
t_233 = (t_227.len() as u64);
'l_L_234: loop {
__nm_tick("strata.verification.lean_diff.with_cursor_moves");
if ((((t_232) >= (t_233)) as u8)) != 0 {
break 'l_L_234;
} else {
}
t_231 = t_227[__nm_ix(t_232)].clone();
t_235 = Big::S(0i64);
t_236 = __nm_blt(t_235, t_231);
if (t_236) != 0 {
t_237 = t_230.f_0.clone();
t_238 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_237, 4u64);
t_239 = t_238.f_0.clone();
t_240 = (((t_239) == (0u64)) as u8);
t_241 = ((t_240) ^ (1u8));
if (t_241) != 0 {
t_242 = t_238.f_1.clone();
t_243 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_242, 10u64);
t_244 = t_243.f_0.clone();
t_245 = (((t_244) == (0u64)) as u8);
if (t_245) != 0 {
t_246 = k_strata_verification_lean_diff_CURSOR_REC_9cf6d679(0u8);
t_247 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_248 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C3(t_246, t_247)) };
t_249 = t_243.f_1.clone();
r_318 = Tstd_Tuple2_45ef2c52 { f_0: t_248, f_1: t_249 };
} else {
t_250 = t_243.f_0.clone();
t_251 = (((t_250) == (1u64)) as u8);
if (t_251) != 0 {
t_252 = t_243.f_1.clone();
t_253 = k_strata_verification_lean_diff_word_3de29cea(t_252);
t_254 = k_strata_verification_lean_diff_CURSOR_REC_9cf6d679(0u8);
t_255 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_256 = Arc::new(Vec::<Tstd_Tuple2_c305c835>::new());
t_257 = t_253.f_0.clone();
t_258 = __nm_cat(&*(Arc::<str>::from("s:")), &*(t_257));
t_259 = Tstd_Tuple2_c305c835 { f_0: 1u64, f_1: t_258 };
t_260 = { let mut __t = t_256; let __v = t_259; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_261 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C2(t_254, t_255, t_260)) };
t_262 = t_253.f_1.clone();
r_317 = Tstd_Tuple2_45ef2c52 { f_0: t_261, f_1: t_262 };
} else {
t_263 = t_243.f_0.clone();
t_264 = (((t_263) == (2u64)) as u8);
if (t_264) != 0 {
t_265 = k_strata_verification_lean_diff_CURSOR_REC_9cf6d679(0u8);
t_266 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_267 = Arc::new(Vec::<Tstd_Tuple2_c305c835>::new());
t_268 = Tstd_Tuple2_c305c835 { f_0: 2u64, f_1: Arc::<str>::from("n") };
t_269 = { let mut __t = t_267; let __v = t_268; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_270 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C2(t_265, t_266, t_269)) };
t_271 = t_243.f_1.clone();
r_316 = Tstd_Tuple2_45ef2c52 { f_0: t_270, f_1: t_271 };
} else {
t_272 = t_243.f_0.clone();
t_273 = (((t_272) == (3u64)) as u8);
if (t_273) != 0 {
t_274 = t_243.f_1.clone();
t_275 = Arc::new(Vec::<i64>::new());
t_276 = __nm_blit("9223372036854775808");
t_277 = __nm_bneg(t_276);
if (((__nm_blt(t_277.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_277.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_278 = ((__nm_btos(t_277)) as i64);
t_279 = { let mut __t = t_275; let __v = t_278; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_280 = Big::S(9223372036854775807i64);
if (((__nm_blt(t_280.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_280.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_281 = ((__nm_btos(t_280)) as i64);
t_282 = { let mut __t = t_279; let __v = t_281; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_283 = k_strata_verification_lean_diff_Lcg_pick_878a840c_u(t_274, t_282);
t_284 = k_strata_verification_lean_diff_CURSOR_REC_9cf6d679(0u8);
t_285 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_286 = Arc::new(Vec::<Tstd_Tuple2_c305c835>::new());
t_287 = t_283.f_0.clone();
t_288 = __nm_bofs(((t_287) as i128));
t_289 = __nm_bdec(t_288);
t_290 = __nm_cat(&*(Arc::<str>::from("i:")), &*(t_289));
t_291 = Tstd_Tuple2_c305c835 { f_0: 2u64, f_1: t_290 };
t_292 = { let mut __t = t_286; let __v = t_291; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_293 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C2(t_284, t_285, t_292)) };
t_294 = t_283.f_1.clone();
r_315 = Tstd_Tuple2_45ef2c52 { f_0: t_293, f_1: t_294 };
} else {
t_295 = t_243.f_1.clone();
t_296 = r_33.f_0.clone();
t_297 = (t_296).wrapping_add(6u64);
t_298 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_295, t_297);
t_299 = k_strata_verification_lean_diff_CURSOR_REC_9cf6d679(0u8);
t_300 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_301 = Arc::new(Vec::<Tstd_Tuple2_c305c835>::new());
t_302 = t_298.f_0.clone();
t_303 = ((t_302) as i64);
t_304 = (x_56).wrapping_add(t_303);
t_305 = Big::S(3i64);
if (((__nm_blt(t_305.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_305.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_306 = ((__nm_btos(t_305)) as i64);
t_307 = (t_304).wrapping_sub(t_306);
t_308 = __nm_bofs(((t_307) as i128));
t_309 = __nm_bdec(t_308);
t_310 = __nm_cat(&*(Arc::<str>::from("i:")), &*(t_309));
t_311 = Tstd_Tuple2_c305c835 { f_0: 2u64, f_1: t_310 };
t_312 = { let mut __t = t_301; let __v = t_311; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_313 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C2(t_299, t_300, t_312)) };
t_314 = t_298.f_1.clone();
r_315 = Tstd_Tuple2_45ef2c52 { f_0: t_313, f_1: t_314 };
}
r_316 = r_315;
}
r_317 = r_316;
}
r_318 = r_317;
}
t_319 = t_230.f_1.clone();
t_320 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(100u64)) };
t_321 = r_318.f_0.clone();
t_322 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_323 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_320, f_2: 1u64, f_3: t_321, f_4: t_322 };
x_324 = { let mut __t = t_319; let __v = t_323; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_325 = r_318.f_1.clone();
r_328 = Tstd_Tuple2_47d8a419 { f_0: t_325, f_1: x_324 };
} else {
t_326 = t_238.f_1.clone();
t_327 = t_230.f_1.clone();
r_328 = Tstd_Tuple2_47d8a419 { f_0: t_326, f_1: t_327 };
}
t_329 = { let mut __t = x_220.clone(); let __v = Arc::<str>::from("cursor=next"); __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_330 = r_328.f_0.clone();
t_331 = r_328.f_1.clone();
r_334 = Tstd_Tuple3_b18943ad { f_0: t_329, f_1: t_330, f_2: t_331 };
} else {
t_332 = t_230.f_0.clone();
t_333 = t_230.f_1.clone();
r_334 = Tstd_Tuple3_b18943ad { f_0: x_220.clone(), f_1: t_332, f_2: t_333 };
}
t_335 = r_334.f_2.clone();
t_336 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(100u64)) };
t_337 = r_196.f_0.clone();
t_338 = r_334.f_0.clone();
t_339 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C20(t_337, t_338)) };
t_340 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_341 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_336, f_2: 1u64, f_3: t_339, f_4: t_340 };
x_342 = { let mut __t = t_335; let __v = t_341; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_343 = r_334.f_1.clone();
t_230 = Tstd_Tuple2_47d8a419 { f_0: t_343, f_1: x_342 };
t_232 = (t_232).wrapping_add(1u64);
}
x_344 = __nm_bofu((((a0.len() as u64)) as u128));
t_345 = Big::S(2i64);
if (__nm_beq(t_345.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*(Arc::<str>::from("division by zero")));
} else {
}
x_346 = __nm_bediv(x_344, t_345);
t_347 = t_230.f_0.clone();
t_348 = Big::S(1i64);
t_349 = __nm_badd(x_346.clone(), t_348);
if (((__nm_blt(t_349.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_349.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_350 = ((__nm_btos(t_349)) as u64);
t_351 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_347, t_350);
t_352 = t_351.f_0.clone();
t_353 = __nm_bofu(((t_352) as u128));
x_354 = __nm_badd(x_346, t_353);
t_355 = Big::S(0i64);
t_356 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_355.clone(), Big::S(0i64))) | (((__nm_blt(x_354.clone(), Big::S(0i64))) | (((__nm_blt(t_356.clone(), t_355.clone())) | (__nm_blt(__nm_bsub(t_356.clone(), t_355.clone()), x_354.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_357 = __nm_arr_slice("strata.verification.lean_diff.with_cursor_moves", a0.clone(), ((__nm_btos(t_355)) as u64), ((__nm_btos(x_354.clone())) as u64));
t_358 = t_230.f_1.clone();
t_359 = k_std_array_concat_f8f7cdcc_u(t_357, t_358);
t_360 = __nm_bofu((((a0.len() as u64)) as u128));
t_361 = __nm_bsub(t_360, x_354.clone());
t_362 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(x_354.clone(), Big::S(0i64))) | (((__nm_blt(t_361.clone(), Big::S(0i64))) | (((__nm_blt(t_362.clone(), x_354.clone())) | (__nm_blt(__nm_bsub(t_362.clone(), x_354.clone()), t_361.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_363 = __nm_arr_slice("strata.verification.lean_diff.with_cursor_moves", a0, ((__nm_btos(x_354)) as u64), ((__nm_btos(t_361)) as u64));
r_364 = k_std_array_concat_f8f7cdcc_u(t_359, t_363);
}
return r_364;
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_u(mut a0: u64, mut a1: Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>> {
let mut t_0: u64 = 0u64;
let mut x_1: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_2: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u8 = 0u8;
let mut t_5: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_6: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u8 = 0u8;
let mut t_9: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_10: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_11: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_14: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_15: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut r_18: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_19: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_20: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_21: u64 = 0u64;
let mut t_22: u8 = 0u8;
let mut t_23: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_24: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_25: u64 = 0u64;
let mut t_26: u64 = 0u64;
let mut t_27: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_28: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_29: u64 = 0u64;
let mut t_30: u64 = 0u64;
let mut r_31: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_32: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_33: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_34: u64 = 0u64;
let mut x_35: i64 = 0i64;
let mut t_36: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_37: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_38: u64 = 0u64;
let mut t_39: u8 = 0u8;
let mut t_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut r_43: i64 = 0i64;
let mut x_44: i64 = 0i64;
let mut t_45: u64 = 0u64;
let mut x_46: i64 = 0i64;
let mut t_47: Big = Big::default();
let mut t_48: i64 = 0i64;
let mut t_49: u8 = 0u8;
let mut t_50: i64 = 0i64;
let mut t_51: Big = Big::default();
let mut t_52: i64 = 0i64;
let mut r_53: i64 = 0i64;
let mut x_54: i64 = 0i64;
let mut t_55: Big = Big::default();
let mut t_56: i64 = 0i64;
let mut t_57: u8 = 0u8;
let mut t_58: i64 = 0i64;
let mut t_59: Big = Big::default();
let mut t_60: i64 = 0i64;
let mut r_61: i64 = 0i64;
let mut x_62: i64 = 0i64;
let mut t_63: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_64: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut t_65: u64 = 0u64;
let mut t_66: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_70: Big = Big::default();
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Big = Big::default();
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut t_77: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_78: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_79: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_80: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_81: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut x_82: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_83: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_84: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_85: u64 = 0u64;
let mut t_86: u8 = 0u8;
let mut t_87: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_91: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_92: u64 = 0u64;
let mut t_93: u8 = 0u8;
let mut t_94: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_95: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_96: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut t_102: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_103: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_104: u64 = 0u64;
let mut t_105: u8 = 0u8;
let mut t_106: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_107: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_108: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_109: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_110: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_111: u64 = 0u64;
let mut t_112: i64 = 0i64;
let mut t_113: i64 = 0i64;
let mut t_114: Big = Big::default();
let mut t_115: i64 = 0i64;
let mut t_116: i64 = 0i64;
let mut t_117: Big = Big::default();
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut t_120: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_121: u64 = 0u64;
let mut t_122: i64 = 0i64;
let mut t_123: i64 = 0i64;
let mut t_124: Big = Big::default();
let mut t_125: i64 = 0i64;
let mut t_126: i64 = 0i64;
let mut t_127: Big = Big::default();
let mut t_128: Arc<str> = Arc::<str>::from("");
let mut t_129: Arc<str> = Arc::<str>::from("");
let mut t_130: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_131: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_132: u64 = 0u64;
let mut t_133: u8 = 0u8;
let mut t_134: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_135: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_136: u64 = 0u64;
let mut t_137: u8 = 0u8;
let mut t_138: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_139: Arc<str> = Arc::<str>::from("");
let mut t_140: Arc<str> = Arc::<str>::from("");
let mut t_141: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_142: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_143: u64 = 0u64;
let mut t_144: u8 = 0u8;
let mut t_145: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_146: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_147: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_148: Arc<str> = Arc::<str>::from("");
let mut t_149: Arc<str> = Arc::<str>::from("");
let mut t_150: Arc<str> = Arc::<str>::from("");
let mut t_151: Arc<str> = Arc::<str>::from("");
let mut t_152: Arc<str> = Arc::<str>::from("");
let mut t_153: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_154: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_155: u64 = 0u64;
let mut t_156: u8 = 0u8;
let mut t_157: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_158: Arc<str> = Arc::<str>::from("");
let mut t_159: Arc<str> = Arc::<str>::from("");
let mut t_160: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_161: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_162: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_163: u64 = 0u64;
let mut t_164: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_165: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_166: u64 = 0u64;
let mut t_167: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_168: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_169: u64 = 0u64;
let mut t_170: i64 = 0i64;
let mut t_171: i64 = 0i64;
let mut t_172: Big = Big::default();
let mut t_173: Arc<str> = Arc::<str>::from("");
let mut t_174: Arc<str> = Arc::<str>::from("");
let mut t_175: Arc<str> = Arc::<str>::from("");
let mut t_176: u64 = 0u64;
let mut t_177: i64 = 0i64;
let mut t_178: i64 = 0i64;
let mut t_179: Big = Big::default();
let mut t_180: Arc<str> = Arc::<str>::from("");
let mut t_181: Arc<str> = Arc::<str>::from("");
let mut t_182: Arc<str> = Arc::<str>::from("");
let mut t_183: Big = Big::default();
let mut t_184: Arc<str> = Arc::<str>::from("");
let mut t_185: Arc<str> = Arc::<str>::from("");
let mut t_186: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_187: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_188: Tstd_Tuple3_8d4b9b2a = Tstd_Tuple3_8d4b9b2a::__nm_zero();
let mut r_189: Tstd_Tuple3_8d4b9b2a = Tstd_Tuple3_8d4b9b2a::__nm_zero();
let mut r_190: Tstd_Tuple3_8d4b9b2a = Tstd_Tuple3_8d4b9b2a::__nm_zero();
let mut r_191: Tstd_Tuple3_8d4b9b2a = Tstd_Tuple3_8d4b9b2a::__nm_zero();
let mut r_192: Tstd_Tuple3_8d4b9b2a = Tstd_Tuple3_8d4b9b2a::__nm_zero();
let mut r_193: Tstd_Tuple3_8d4b9b2a = Tstd_Tuple3_8d4b9b2a::__nm_zero();
let mut r_194: Tstd_Tuple3_8d4b9b2a = Tstd_Tuple3_8d4b9b2a::__nm_zero();
let mut t_195: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_196: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_197: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_198: u64 = 0u64;
let mut t_199: u8 = 0u8;
let mut t_200: u64 = 0u64;
let mut t_201: u8 = 0u8;
let mut t_202: u64 = 0u64;
let mut t_203: u8 = 0u8;
let mut t_204: u8 = 0u8;
let mut t_205: u64 = 0u64;
let mut t_206: u8 = 0u8;
let mut t_207: u8 = 0u8;
let mut t_208: u8 = 0u8;
let mut t_209: u64 = 0u64;
let mut t_210: u8 = 0u8;
let mut r_211: u64 = 0u64;
let mut r_212: u64 = 0u64;
let mut r_213: u64 = 0u64;
let mut r_214: u64 = 0u64;
let mut t_215: Big = Big::default();
let mut t_216: Arc<str> = Arc::<str>::from("");
let mut t_217: Arc<str> = Arc::<str>::from("");
let mut x_218: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_219: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_220: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_221: Big = Big::default();
let mut t_222: u64 = 0u64;
let mut t_223: u64 = 0u64;
let mut t_224: Big = Big::default();
let mut t_225: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_226: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_227: Tstd_Tuple2_47d8a419 = Tstd_Tuple2_47d8a419::__nm_zero();
let mut t_228: Tstd_Tuple2_47d8a419 = Tstd_Tuple2_47d8a419::__nm_zero();
let mut t_229: Big = Big::default();
let mut t_230: u64 = 0u64;
let mut t_231: u64 = 0u64;
let mut t_233: Big = Big::default();
let mut t_234: u8 = 0u8;
let mut t_235: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_236: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_237: u64 = 0u64;
let mut t_238: u8 = 0u8;
let mut t_239: u8 = 0u8;
let mut t_240: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_241: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_242: u64 = 0u64;
let mut t_243: u8 = 0u8;
let mut t_244: u64 = 0u64;
let mut t_245: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_246: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_247: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_248: u64 = 0u64;
let mut t_249: u8 = 0u8;
let mut t_250: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_251: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_252: u64 = 0u64;
let mut t_253: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_254: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_255: Arc<str> = Arc::<str>::from("");
let mut t_256: Arc<str> = Arc::<str>::from("");
let mut t_257: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_258: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_259: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_260: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_261: u64 = 0u64;
let mut t_262: u8 = 0u8;
let mut t_263: u64 = 0u64;
let mut t_264: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_265: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_266: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_267: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_268: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_269: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_270: u64 = 0u64;
let mut t_271: u8 = 0u8;
let mut t_272: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_273: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut t_274: Big = Big::default();
let mut t_275: Big = Big::default();
let mut t_276: i64 = 0i64;
let mut t_277: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut t_278: Big = Big::default();
let mut t_279: i64 = 0i64;
let mut t_280: Arc<Vec<i64>> = Arc::new(Vec::new());
let mut t_281: Tstd_Tuple2_96f9e85c = Tstd_Tuple2_96f9e85c::__nm_zero();
let mut t_282: u64 = 0u64;
let mut t_283: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_284: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_285: i64 = 0i64;
let mut t_286: Big = Big::default();
let mut t_287: Arc<str> = Arc::<str>::from("");
let mut t_288: Arc<str> = Arc::<str>::from("");
let mut t_289: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_290: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_291: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_292: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_293: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_294: u64 = 0u64;
let mut t_295: u64 = 0u64;
let mut t_296: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_297: u64 = 0u64;
let mut t_298: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_299: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_300: u64 = 0u64;
let mut t_301: i64 = 0i64;
let mut t_302: i64 = 0i64;
let mut t_303: Big = Big::default();
let mut t_304: i64 = 0i64;
let mut t_305: i64 = 0i64;
let mut t_306: Big = Big::default();
let mut t_307: Arc<str> = Arc::<str>::from("");
let mut t_308: Arc<str> = Arc::<str>::from("");
let mut t_309: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_310: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_311: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_312: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_313: Tstd_Tuple2_45ef2c52 = Tstd_Tuple2_45ef2c52::__nm_zero();
let mut r_314: Tstd_Tuple2_45ef2c52 = Tstd_Tuple2_45ef2c52::__nm_zero();
let mut r_315: Tstd_Tuple2_45ef2c52 = Tstd_Tuple2_45ef2c52::__nm_zero();
let mut r_316: Tstd_Tuple2_45ef2c52 = Tstd_Tuple2_45ef2c52::__nm_zero();
let mut t_317: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_318: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut t_319: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_320: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_321: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut x_322: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_323: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_324: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_325: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut r_326: Tstd_Tuple2_47d8a419 = Tstd_Tuple2_47d8a419::__nm_zero();
let mut t_327: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_328: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_329: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_330: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_331: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut r_332: Tstd_Tuple3_b18943ad = Tstd_Tuple3_b18943ad::__nm_zero();
let mut t_333: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_334: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut t_335: Arc<str> = Arc::<str>::from("");
let mut t_336: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_337: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_338: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_339: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut x_340: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_341: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut x_342: Big = Big::default();
let mut t_343: Big = Big::default();
let mut x_344: Big = Big::default();
let mut t_345: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_346: Big = Big::default();
let mut t_347: Big = Big::default();
let mut t_348: u64 = 0u64;
let mut t_349: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_350: u64 = 0u64;
let mut t_351: Big = Big::default();
let mut x_352: Big = Big::default();
let mut t_353: Big = Big::default();
let mut t_354: Big = Big::default();
let mut t_355: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_356: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_357: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_358: Big = Big::default();
let mut t_359: Big = Big::default();
let mut t_360: Big = Big::default();
let mut t_361: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut r_362: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
t_0 = ((a0) ^ (7166760222146584429u64));
x_1 = Tstrata_verification_lean_diff_Lcg { f_0: t_0 };
t_2 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(x_1, 4u64);
t_3 = t_2.f_0.clone();
t_4 = (((t_3) == (0u64)) as u8);
if (t_4) != 0 {
r_362 = a1;
} else {
t_5 = t_2.f_1.clone();
t_6 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_5, 4u64);
t_7 = t_6.f_0.clone();
t_8 = (((t_7) == (0u64)) as u8);
if (t_8) != 0 {
t_9 = t_6.f_1.clone();
t_10 = k_strata_verification_lean_diff_LONG_NAMES_6bd9b0f0(0u8);
t_11 = k_strata_verification_lean_diff_Lcg_pick_01f2e795_u(t_9, t_10);
t_12 = t_11.f_0.clone();
t_13 = t_11.f_1.clone();
r_18 = Tstd_Tuple2_6bb4b856 { f_0: t_12, f_1: t_13 };
} else {
t_14 = t_6.f_1.clone();
t_15 = k_strata_verification_lean_diff_word_3de29cea(t_14);
t_16 = t_15.f_0.clone();
t_17 = __nm_cat(&*(Arc::<str>::from("s:")), &*(t_16));
r_18 = Tstd_Tuple2_6bb4b856 { f_0: t_17, ..t_15 };
}
t_19 = r_18.f_1.clone();
t_20 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_19, 8u64);
t_21 = t_20.f_0.clone();
t_22 = (((t_21) == (0u64)) as u8);
if (t_22) != 0 {
t_23 = t_20.f_1.clone();
t_24 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_23, 3u64);
t_25 = t_24.f_0.clone();
t_26 = (199u64).wrapping_add(t_25);
r_31 = Tstd_Tuple2_7557765a { f_0: t_26, ..t_24 };
} else {
t_27 = t_20.f_1.clone();
t_28 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_27, 30u64);
t_29 = t_28.f_0.clone();
t_30 = (4u64).wrapping_add(t_29);
r_31 = Tstd_Tuple2_7557765a { f_0: t_30, ..t_28 };
}
t_32 = r_31.f_1.clone();
t_33 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_32, 10u64);
t_34 = t_33.f_0.clone();
x_35 = ((t_34) as i64);
t_36 = t_33.f_1.clone();
t_37 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_36, 2u64);
t_38 = t_37.f_0.clone();
t_39 = (((t_38) == (0u64)) as u8);
if (t_39) != 0 {
t_40 = Big::S(1i64);
if (((__nm_blt(t_40.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_40.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*(Arc::<str>::from("i64 out of range")));
} else {
}
r_43 = ((__nm_btos(t_40)) as i64);
} else {
t_41 = Big::S(1i64);
t_42 = __nm_bneg(t_41);
if (((__nm_blt(t_42.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_42.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*(Arc::<str>::from("i64 out of range")));
} else {
}
r_43 = ((__nm_btos(t_42)) as i64);
}
x_44 = r_43;
t_45 = r_31.f_0.clone();
x_46 = ((t_45) as i64);
t_47 = Big::S(1i64);
if (((__nm_blt(t_47.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_47.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_48 = ((__nm_btos(t_47)) as i64);
t_49 = (((x_44) == (t_48)) as u8);
if (t_49) != 0 {
r_53 = x_35;
} else {
t_50 = (x_35).wrapping_sub(x_46);
t_51 = Big::S(1i64);
if (((__nm_blt(t_51.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_51.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_52 = ((__nm_btos(t_51)) as i64);
r_53 = (t_50).wrapping_add(t_52);
}
x_54 = r_53;
t_55 = Big::S(1i64);
if (((__nm_blt(t_55.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_55.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_56 = ((__nm_btos(t_55)) as i64);
t_57 = (((x_44) == (t_56)) as u8);
if (t_57) != 0 {
t_58 = (x_35).wrapping_add(x_46);
t_59 = Big::S(1i64);
if (((__nm_blt(t_59.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_59.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_60 = ((__nm_btos(t_59)) as i64);
r_61 = (t_58).wrapping_sub(t_60);
} else {
r_61 = x_35;
}
x_62 = r_61;
t_63 = Arc::new(Vec::<Tstrata_verification_lean_diff_Op>::new());
t_64 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(100u64)) };
t_65 = r_31.f_0.clone();
t_66 = Arc::new(Vec::<Arc<str>>::new());
t_67 = r_18.f_0.clone();
t_68 = __nm_cat(&*(Arc::<str>::from("1=")), &*(t_67));
t_69 = { let mut __t = t_66; let __v = t_68; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_70 = __nm_bofs(((x_35) as i128));
t_71 = __nm_bdec(t_70);
t_72 = __nm_cat(&*(Arc::<str>::from("2=seq:")), &*(t_71));
t_73 = __nm_cat(&*(t_72), &*(Arc::<str>::from(":")));
t_74 = __nm_bofs(((x_44) as i128));
t_75 = __nm_bdec(t_74);
t_76 = __nm_cat(&*(t_73), &*(t_75));
t_77 = { let mut __t = t_69; let __v = t_76; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_78 = { let mut __t = t_77; let __v = Arc::<str>::from("3=b:1"); __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_79 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C32(t_65, t_78)) };
t_80 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_81 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_64, f_2: 1u64, f_3: t_79, f_4: t_80 };
x_82 = { let mut __t = t_63; let __v = t_81; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_83 = t_37.f_1.clone();
t_84 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_83, 8u64);
t_85 = t_84.f_0.clone();
t_86 = (((t_85) == (6u64)) as u8);
if (t_86) != 0 {
t_87 = Arc::new(Vec::<Arc<str>>::new());
t_88 = r_18.f_0.clone();
t_89 = __nm_cat(&*(Arc::<str>::from("name=")), &*(t_88));
t_90 = { let mut __t = t_87; let __v = t_89; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_91 = t_84.f_1.clone();
r_194 = Tstd_Tuple3_8d4b9b2a { f_0: Arc::<str>::from("q_name"), f_1: t_90, f_2: t_91 };
} else {
t_92 = t_84.f_0.clone();
t_93 = (((t_92) == (7u64)) as u8);
if (t_93) != 0 {
t_94 = t_84.f_1.clone();
t_95 = k_strata_verification_lean_diff_word_3de29cea(t_94);
t_96 = Arc::new(Vec::<Arc<str>>::new());
t_97 = r_18.f_0.clone();
t_98 = __nm_cat(&*(Arc::<str>::from("names=l:")), &*(t_97));
t_99 = __nm_cat(&*(t_98), &*(Arc::<str>::from(",s:")));
t_100 = t_95.f_0.clone();
t_101 = __nm_cat(&*(t_99), &*(t_100));
t_102 = { let mut __t = t_96; let __v = t_101; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_103 = t_95.f_1.clone();
r_193 = Tstd_Tuple3_8d4b9b2a { f_0: Arc::<str>::from("q_inp"), f_1: t_102, f_2: t_103 };
} else {
t_104 = t_84.f_0.clone();
t_105 = (((t_104) == (0u64)) as u8);
if (t_105) != 0 {
t_106 = t_84.f_1.clone();
t_107 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_106, 3u64);
t_108 = t_107.f_1.clone();
t_109 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_108, 3u64);
t_110 = Arc::new(Vec::<Arc<str>>::new());
t_111 = t_107.f_0.clone();
t_112 = ((t_111) as i64);
t_113 = (x_54).wrapping_add(t_112);
t_114 = Big::S(1i64);
if (((__nm_blt(t_114.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_114.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_115 = ((__nm_btos(t_114)) as i64);
t_116 = (t_113).wrapping_sub(t_115);
t_117 = __nm_bofs(((t_116) as i128));
t_118 = __nm_bdec(t_117);
t_119 = __nm_cat(&*(Arc::<str>::from("lo=i:")), &*(t_118));
t_120 = { let mut __t = t_110; let __v = t_119; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_121 = t_109.f_0.clone();
t_122 = ((t_121) as i64);
t_123 = (x_62).wrapping_add(t_122);
t_124 = Big::S(1i64);
if (((__nm_blt(t_124.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_124.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_125 = ((__nm_btos(t_124)) as i64);
t_126 = (t_123).wrapping_sub(t_125);
t_127 = __nm_bofs(((t_126) as i128));
t_128 = __nm_bdec(t_127);
t_129 = __nm_cat(&*(Arc::<str>::from("hi=i:")), &*(t_128));
t_130 = { let mut __t = t_120; let __v = t_129; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_131 = t_109.f_1.clone();
r_192 = Tstd_Tuple3_8d4b9b2a { f_0: Arc::<str>::from("q_range"), f_1: t_130, f_2: t_131 };
} else {
t_132 = t_84.f_0.clone();
t_133 = (((t_132) == (1u64)) as u8);
if (t_133) != 0 {
t_134 = Arc::new(Vec::<Arc<str>>::new());
t_135 = t_84.f_1.clone();
r_191 = Tstd_Tuple3_8d4b9b2a { f_0: Arc::<str>::from("q_high"), f_1: t_134, f_2: t_135 };
} else {
t_136 = t_84.f_0.clone();
t_137 = (((t_136) == (2u64)) as u8);
if (t_137) != 0 {
t_138 = Arc::new(Vec::<Arc<str>>::new());
t_139 = r_18.f_0.clone();
t_140 = __nm_cat(&*(Arc::<str>::from("name=")), &*(t_139));
t_141 = { let mut __t = t_138; let __v = t_140; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_142 = t_84.f_1.clone();
r_190 = Tstd_Tuple3_8d4b9b2a { f_0: Arc::<str>::from("q_pair"), f_1: t_141, f_2: t_142 };
} else {
t_143 = t_84.f_0.clone();
t_144 = (((t_143) == (3u64)) as u8);
if (t_144) != 0 {
t_145 = t_84.f_1.clone();
t_146 = k_strata_verification_lean_diff_word_3de29cea(t_145);
t_147 = Arc::new(Vec::<Arc<str>>::new());
t_148 = r_18.f_0.clone();
t_149 = __nm_cat(&*(Arc::<str>::from("names=l:")), &*(t_148));
t_150 = __nm_cat(&*(t_149), &*(Arc::<str>::from(",s:")));
t_151 = t_146.f_0.clone();
t_152 = __nm_cat(&*(t_150), &*(t_151));
t_153 = { let mut __t = t_147; let __v = t_152; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_154 = t_146.f_1.clone();
r_189 = Tstd_Tuple3_8d4b9b2a { f_0: Arc::<str>::from("q_in_pair"), f_1: t_153, f_2: t_154 };
} else {
t_155 = t_84.f_0.clone();
t_156 = (((t_155) == (4u64)) as u8);
if (t_156) != 0 {
t_157 = Arc::new(Vec::<Arc<str>>::new());
t_158 = r_18.f_0.clone();
t_159 = __nm_cat(&*(Arc::<str>::from("names=l:")), &*(t_158));
t_160 = { let mut __t = t_157; let __v = t_159; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_161 = t_84.f_1.clone();
r_188 = Tstd_Tuple3_8d4b9b2a { f_0: Arc::<str>::from("q_in_pair_desc"), f_1: t_160, f_2: t_161 };
} else {
t_162 = t_84.f_1.clone();
t_163 = r_31.f_0.clone();
t_164 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_162, t_163);
t_165 = t_164.f_1.clone();
t_166 = r_31.f_0.clone();
t_167 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_165, t_166);
t_168 = Arc::new(Vec::<Arc<str>>::new());
t_169 = t_164.f_0.clone();
t_170 = ((t_169) as i64);
t_171 = (x_54).wrapping_add(t_170);
t_172 = __nm_bofs(((t_171) as i128));
t_173 = __nm_bdec(t_172);
t_174 = __nm_cat(&*(Arc::<str>::from("ranks=l:i:")), &*(t_173));
t_175 = __nm_cat(&*(t_174), &*(Arc::<str>::from(",i:")));
t_176 = t_167.f_0.clone();
t_177 = ((t_176) as i64);
t_178 = (x_54).wrapping_add(t_177);
t_179 = __nm_bofs(((t_178) as i128));
t_180 = __nm_bdec(t_179);
t_181 = __nm_cat(&*(t_175), &*(t_180));
t_182 = __nm_cat(&*(t_181), &*(Arc::<str>::from(",i:")));
t_183 = __nm_bofs(((x_62) as i128));
t_184 = __nm_bdec(t_183);
t_185 = __nm_cat(&*(t_182), &*(t_184));
t_186 = { let mut __t = t_168; let __v = t_185; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_187 = t_167.f_1.clone();
r_188 = Tstd_Tuple3_8d4b9b2a { f_0: Arc::<str>::from("q_in_rank"), f_1: t_186, f_2: t_187 };
}
r_189 = r_188;
}
r_190 = r_189;
}
r_191 = r_190;
}
r_192 = r_191;
}
r_193 = r_192;
}
r_194 = r_193;
}
t_195 = r_194.f_2.clone();
t_196 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_195, 5u64);
t_197 = r_194.f_1.clone();
t_198 = t_196.f_0.clone();
t_199 = (((t_198) == (0u64)) as u8);
if (t_199) != 0 {
r_214 = 1u64;
} else {
t_200 = t_196.f_0.clone();
t_201 = (((t_200) == (1u64)) as u8);
if (t_201) != 0 {
r_213 = 2u64;
} else {
t_202 = t_196.f_0.clone();
t_203 = (((t_202) < (2u64)) as u8);
t_204 = ((t_203) ^ (1u8));
t_205 = t_196.f_0.clone();
t_206 = (((3u64) < (t_205)) as u8);
t_207 = ((t_206) ^ (1u8));
t_208 = ((t_204) & (t_207));
if (t_208) != 0 {
r_212 = 3u64;
} else {
t_209 = t_196.f_0.clone();
t_210 = (((t_209) == (4u64)) as u8);
if (t_210) != 0 {
r_211 = 50u64;
} else {
r_211 = 50u64;
}
r_212 = r_211;
}
r_213 = r_212;
}
r_214 = r_213;
}
t_215 = __nm_bofu(((r_214) as u128));
t_216 = __nm_bdec(t_215);
t_217 = __nm_cat(&*(Arc::<str>::from("page=")), &*(t_216));
x_218 = { let mut __t = t_197; let __v = t_217; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_219 = t_196.f_1.clone();
t_220 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_219, 6u64);
t_221 = Big::S(0i64);
t_222 = t_220.f_0.clone();
t_223 = (3u64).wrapping_add(t_222);
t_224 = __nm_bofu(((t_223) as u128));
t_225 = k_std_array_range_b5e8a0dd_u(t_221, t_224);
t_226 = t_220.f_1.clone();
t_227 = Tstd_Tuple2_47d8a419 { f_0: t_226, f_1: x_82 };
t_228 = t_227;
t_230 = 0u64;
t_231 = (t_225.len() as u64);
'l_L_232: loop {
__nm_tick("strata.verification.lean_diff.with_cursor_moves");
if ((((t_230) >= (t_231)) as u8)) != 0 {
break 'l_L_232;
} else {
}
t_229 = t_225[__nm_ix(t_230)].clone();
t_233 = Big::S(0i64);
t_234 = __nm_blt(t_233, t_229);
if (t_234) != 0 {
t_235 = t_228.f_0.clone();
t_236 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_235, 4u64);
t_237 = t_236.f_0.clone();
t_238 = (((t_237) == (0u64)) as u8);
t_239 = ((t_238) ^ (1u8));
if (t_239) != 0 {
t_240 = t_236.f_1.clone();
t_241 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_240, 10u64);
t_242 = t_241.f_0.clone();
t_243 = (((t_242) == (0u64)) as u8);
if (t_243) != 0 {
t_244 = k_strata_verification_lean_diff_CURSOR_REC_9cf6d679(0u8);
t_245 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_246 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C3(t_244, t_245)) };
t_247 = t_241.f_1.clone();
r_316 = Tstd_Tuple2_45ef2c52 { f_0: t_246, f_1: t_247 };
} else {
t_248 = t_241.f_0.clone();
t_249 = (((t_248) == (1u64)) as u8);
if (t_249) != 0 {
t_250 = t_241.f_1.clone();
t_251 = k_strata_verification_lean_diff_word_3de29cea(t_250);
t_252 = k_strata_verification_lean_diff_CURSOR_REC_9cf6d679(0u8);
t_253 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_254 = Arc::new(Vec::<Tstd_Tuple2_c305c835>::new());
t_255 = t_251.f_0.clone();
t_256 = __nm_cat(&*(Arc::<str>::from("s:")), &*(t_255));
t_257 = Tstd_Tuple2_c305c835 { f_0: 1u64, f_1: t_256 };
t_258 = { let mut __t = t_254; let __v = t_257; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_259 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C2(t_252, t_253, t_258)) };
t_260 = t_251.f_1.clone();
r_315 = Tstd_Tuple2_45ef2c52 { f_0: t_259, f_1: t_260 };
} else {
t_261 = t_241.f_0.clone();
t_262 = (((t_261) == (2u64)) as u8);
if (t_262) != 0 {
t_263 = k_strata_verification_lean_diff_CURSOR_REC_9cf6d679(0u8);
t_264 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_265 = Arc::new(Vec::<Tstd_Tuple2_c305c835>::new());
t_266 = Tstd_Tuple2_c305c835 { f_0: 2u64, f_1: Arc::<str>::from("n") };
t_267 = { let mut __t = t_265; let __v = t_266; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_268 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C2(t_263, t_264, t_267)) };
t_269 = t_241.f_1.clone();
r_314 = Tstd_Tuple2_45ef2c52 { f_0: t_268, f_1: t_269 };
} else {
t_270 = t_241.f_0.clone();
t_271 = (((t_270) == (3u64)) as u8);
if (t_271) != 0 {
t_272 = t_241.f_1.clone();
t_273 = Arc::new(Vec::<i64>::new());
t_274 = __nm_blit("9223372036854775808");
t_275 = __nm_bneg(t_274);
if (((__nm_blt(t_275.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_275.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_276 = ((__nm_btos(t_275)) as i64);
t_277 = { let mut __t = t_273; let __v = t_276; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_278 = Big::S(9223372036854775807i64);
if (((__nm_blt(t_278.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_278.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_279 = ((__nm_btos(t_278)) as i64);
t_280 = { let mut __t = t_277; let __v = t_279; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_281 = k_strata_verification_lean_diff_Lcg_pick_878a840c_u(t_272, t_280);
t_282 = k_strata_verification_lean_diff_CURSOR_REC_9cf6d679(0u8);
t_283 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_284 = Arc::new(Vec::<Tstd_Tuple2_c305c835>::new());
t_285 = t_281.f_0.clone();
t_286 = __nm_bofs(((t_285) as i128));
t_287 = __nm_bdec(t_286);
t_288 = __nm_cat(&*(Arc::<str>::from("i:")), &*(t_287));
t_289 = Tstd_Tuple2_c305c835 { f_0: 2u64, f_1: t_288 };
t_290 = { let mut __t = t_284; let __v = t_289; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_291 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C2(t_282, t_283, t_290)) };
t_292 = t_281.f_1.clone();
r_313 = Tstd_Tuple2_45ef2c52 { f_0: t_291, f_1: t_292 };
} else {
t_293 = t_241.f_1.clone();
t_294 = r_31.f_0.clone();
t_295 = (t_294).wrapping_add(6u64);
t_296 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_293, t_295);
t_297 = k_strata_verification_lean_diff_CURSOR_REC_9cf6d679(0u8);
t_298 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_299 = Arc::new(Vec::<Tstd_Tuple2_c305c835>::new());
t_300 = t_296.f_0.clone();
t_301 = ((t_300) as i64);
t_302 = (x_54).wrapping_add(t_301);
t_303 = Big::S(3i64);
if (((__nm_blt(t_303.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_303.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_304 = ((__nm_btos(t_303)) as i64);
t_305 = (t_302).wrapping_sub(t_304);
t_306 = __nm_bofs(((t_305) as i128));
t_307 = __nm_bdec(t_306);
t_308 = __nm_cat(&*(Arc::<str>::from("i:")), &*(t_307));
t_309 = Tstd_Tuple2_c305c835 { f_0: 2u64, f_1: t_308 };
t_310 = { let mut __t = t_299; let __v = t_309; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_311 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C2(t_297, t_298, t_310)) };
t_312 = t_296.f_1.clone();
r_313 = Tstd_Tuple2_45ef2c52 { f_0: t_311, f_1: t_312 };
}
r_314 = r_313;
}
r_315 = r_314;
}
r_316 = r_315;
}
t_317 = t_228.f_1.clone();
t_318 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(100u64)) };
t_319 = r_316.f_0.clone();
t_320 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_321 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_318, f_2: 1u64, f_3: t_319, f_4: t_320 };
x_322 = { let mut __t = t_317; let __v = t_321; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_323 = r_316.f_1.clone();
r_326 = Tstd_Tuple2_47d8a419 { f_0: t_323, f_1: x_322 };
} else {
t_324 = t_236.f_1.clone();
t_325 = t_228.f_1.clone();
r_326 = Tstd_Tuple2_47d8a419 { f_0: t_324, f_1: t_325 };
}
t_327 = { let mut __t = x_218.clone(); let __v = Arc::<str>::from("cursor=next"); __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_328 = r_326.f_0.clone();
t_329 = r_326.f_1.clone();
r_332 = Tstd_Tuple3_b18943ad { f_0: t_327, f_1: t_328, f_2: t_329 };
} else {
t_330 = t_228.f_0.clone();
t_331 = t_228.f_1.clone();
r_332 = Tstd_Tuple3_b18943ad { f_0: x_218.clone(), f_1: t_330, f_2: t_331 };
}
t_333 = r_332.f_2.clone();
t_334 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(100u64)) };
t_335 = r_194.f_0.clone();
t_336 = r_332.f_0.clone();
t_337 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C20(t_335, t_336)) };
t_338 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_339 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_334, f_2: 1u64, f_3: t_337, f_4: t_338 };
x_340 = { let mut __t = t_333; let __v = t_339; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_341 = r_332.f_1.clone();
t_228 = Tstd_Tuple2_47d8a419 { f_0: t_341, f_1: x_340 };
t_230 = (t_230).wrapping_add(1u64);
}
x_342 = __nm_bofu((((a1.len() as u64)) as u128));
t_343 = Big::S(2i64);
if (__nm_beq(t_343.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*(Arc::<str>::from("division by zero")));
} else {
}
x_344 = __nm_bediv(x_342, t_343);
t_345 = t_228.f_0.clone();
t_346 = Big::S(1i64);
t_347 = __nm_badd(x_344.clone(), t_346);
if (((__nm_blt(t_347.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_347.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_348 = ((__nm_btos(t_347)) as u64);
t_349 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_345, t_348);
t_350 = t_349.f_0.clone();
t_351 = __nm_bofu(((t_350) as u128));
x_352 = __nm_badd(x_344, t_351);
t_353 = Big::S(0i64);
t_354 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_353.clone(), Big::S(0i64))) | (((__nm_blt(x_352.clone(), Big::S(0i64))) | (((__nm_blt(t_354.clone(), t_353.clone())) | (__nm_blt(__nm_bsub(t_354.clone(), t_353.clone()), x_352.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_355 = __nm_arr_slice("strata.verification.lean_diff.with_cursor_moves", a1.clone(), ((__nm_btos(t_353)) as u64), ((__nm_btos(x_352.clone())) as u64));
t_356 = t_228.f_1.clone();
t_357 = k_std_array_concat_f8f7cdcc_u(t_355, t_356);
t_358 = __nm_bofu((((a1.len() as u64)) as u128));
t_359 = __nm_bsub(t_358, x_352.clone());
t_360 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(x_352.clone(), Big::S(0i64))) | (((__nm_blt(t_359.clone(), Big::S(0i64))) | (((__nm_blt(t_360.clone(), x_352.clone())) | (__nm_blt(__nm_bsub(t_360.clone(), x_352.clone()), t_359.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_361 = __nm_arr_slice("strata.verification.lean_diff.with_cursor_moves", a1, ((__nm_btos(x_352)) as u64), ((__nm_btos(t_359)) as u64));
r_362 = k_std_array_concat_f8f7cdcc_u(t_357, t_361);
}
return r_362;
}

pub fn k_strata_verification_lean_diff_with_invok_983d01fd_u(mut a0: u64, mut a1: Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>> {
let mut t_0: u64 = 0u64;
let mut t_1: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_2: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_3: Big = Big::default();
let mut t_4: u64 = 0u64;
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_8: Tstd_Tuple2_18050d6a = Tstd_Tuple2_18050d6a::__nm_zero();
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_12: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_13: Tstd_Tuple2_5c82f32a = Tstd_Tuple2_5c82f32a::__nm_zero();
let mut t_14: Tstd_Tuple2_5c82f32a = Tstd_Tuple2_5c82f32a::__nm_zero();
let mut t_15: Big = Big::default();
let mut t_16: u64 = 0u64;
let mut t_17: u64 = 0u64;
let mut t_19: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut x_22: Big = Big::default();
let mut t_23: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_24: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut t_27: u64 = 0u64;
let mut t_28: u64 = 0u64;
let mut t_29: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_30: u64 = 0u64;
let mut t_31: Big = Big::default();
let mut x_32: Big = Big::default();
let mut t_33: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_34: Tstd_Tuple2_152e8e6e = Tstd_Tuple2_152e8e6e::__nm_zero();
let mut t_35: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut t_36: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut v_37: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_38: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_39: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_40: u64 = 0u64;
let mut v_41: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_42: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_43: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_44: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_45: u64 = 0u64;
let mut v_46: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_47: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_48: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_49: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_50: u64 = 0u64;
let mut v_51: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_52: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_53: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_54: u64 = 0u64;
let mut v_55: u8 = 0u8;
let mut t_56: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_57: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_58: u64 = 0u64;
let mut v_59: u8 = 0u8;
let mut t_60: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_61: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_62: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_63: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_64: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_65: u64 = 0u64;
let mut v_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_68: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_69: u64 = 0u64;
let mut v_70: u64 = 0u64;
let mut t_71: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_72: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_73: u64 = 0u64;
let mut v_74: u64 = 0u64;
let mut t_75: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_76: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_77: u64 = 0u64;
let mut v_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_80: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_81: u64 = 0u64;
let mut v_82: u64 = 0u64;
let mut t_83: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_84: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_85: u64 = 0u64;
let mut v_86: u64 = 0u64;
let mut t_87: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_88: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_89: u64 = 0u64;
let mut v_90: u64 = 0u64;
let mut t_91: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_92: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_93: u64 = 0u64;
let mut v_94: u64 = 0u64;
let mut t_95: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_96: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_97: u64 = 0u64;
let mut v_98: Arc<str> = Arc::<str>::from("");
let mut v_99: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut v_100: u64 = 0u64;
let mut t_101: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_102: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_103: u64 = 0u64;
let mut t_104: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_105: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_106: u64 = 0u64;
let mut v_107: u64 = 0u64;
let mut v_108: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_109: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_110: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_111: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_112: u8 = 0u8;
let mut v_113: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_114: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_115: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_116: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_117: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_118: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_119: Arc<str> = Arc::<str>::from("");
let mut v_120: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_121: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_122: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_123: Arc<str> = Arc::<str>::from("");
let mut v_124: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_125: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_126: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_127: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_128: Arc<str> = Arc::<str>::from("");
let mut v_129: Arc<str> = Arc::<str>::from("");
let mut v_130: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_131: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_132: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_133: Arc<str> = Arc::<str>::from("");
let mut v_134: Arc<str> = Arc::<str>::from("");
let mut v_135: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_136: u64 = 0u64;
let mut v_137: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_138: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_139: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_140: Arc<str> = Arc::<str>::from("");
let mut t_141: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_142: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_143: i64 = 0i64;
let mut v_144: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_145: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_146: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_147: i64 = 0i64;
let mut v_148: u64 = 0u64;
let mut v_149: i64 = 0i64;
let mut t_150: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_151: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_152: i64 = 0i64;
let mut v_153: Arc<str> = Arc::<str>::from("");
let mut v_154: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_155: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_156: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_157: u64 = 0u64;
let mut v_158: Arc<str> = Arc::<str>::from("");
let mut v_159: Arc<str> = Arc::<str>::from("");
let mut v_160: u8 = 0u8;
let mut t_161: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_162: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_163: i64 = 0i64;
let mut v_164: Arc<str> = Arc::<str>::from("");
let mut v_165: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_166: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut t_167: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_168: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_169: u64 = 0u64;
let mut t_170: u8 = 0u8;
let mut t_171: u64 = 0u64;
let mut t_172: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut t_173: u64 = 0u64;
let mut t_174: i64 = 0i64;
let mut t_175: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_176: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_177: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut t_178: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_179: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_180: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_181: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_182: Tstd_Tuple2_d20bcab1 = Tstd_Tuple2_d20bcab1::__nm_zero();
let mut v_183: Arc<str> = Arc::<str>::from("");
let mut t_184: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_185: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_186: Arc<str> = Arc::<str>::from("");
let mut t_187: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_188: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_189: u64 = 0u64;
let mut v_190: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_191: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_192: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_193: Tstd_Tuple2_d20bcab1 = Tstd_Tuple2_d20bcab1::__nm_zero();
let mut t_194: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_195: Big = Big::default();
let mut t_196: Big = Big::default();
let mut t_197: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_198: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_199: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut t_200: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_201: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_202: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_203: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_204: Big = Big::default();
let mut t_205: Big = Big::default();
let mut t_206: Big = Big::default();
let mut t_207: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut x_208: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_209: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut v_210: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut t_211: Big = Big::default();
let mut t_212: Big = Big::default();
let mut t_213: Big = Big::default();
let mut t_214: Big = Big::default();
let mut t_215: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_216: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_217: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_218: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_219: Big = Big::default();
let mut t_220: Big = Big::default();
let mut t_221: Big = Big::default();
let mut t_222: Big = Big::default();
let mut t_223: Big = Big::default();
let mut t_224: Big = Big::default();
let mut t_225: Big = Big::default();
let mut t_226: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut r_227: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut x_228: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_229: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
t_0 = ((a0) ^ (7597139842335846708u64));
t_1 = Tstrata_verification_lean_diff_Lcg { f_0: t_0 };
t_2 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_1, 10u64);
t_3 = Big::S(6i64);
t_4 = t_2.f_0.clone();
t_5 = __nm_bofu(((t_4) as u128));
t_6 = __nm_badd(t_3, t_5);
t_7 = t_2.f_1.clone();
t_8 = Tstd_Tuple2_18050d6a { f_0: t_6, f_1: t_7 };
t_9 = Big::S(0i64);
t_10 = t_8.f_0.clone();
t_11 = k_std_array_range_b5e8a0dd_u(t_9, t_10);
t_12 = t_8.f_1.clone();
t_13 = Tstd_Tuple2_5c82f32a { f_0: a1, f_1: t_12 };
t_14 = t_13;
t_16 = 0u64;
t_17 = (t_11.len() as u64);
'l_L_18: loop {
__nm_tick("strata.verification.lean_diff.with_invokes");
if ((((t_16) >= (t_17)) as u8)) != 0 {
break 'l_L_18;
} else {
}
t_15 = t_11[__nm_ix(t_16)].clone();
t_19 = t_14.f_0.clone();
t_20 = __nm_bofu((((t_19.len() as u64)) as u128));
t_21 = Big::S(3i64);
if (__nm_beq(t_21.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.verification.lean_diff.with_invokes", &*(Arc::<str>::from("division by zero")));
} else {
}
x_22 = __nm_bediv(t_20, t_21);
t_23 = t_14.f_1.clone();
t_24 = t_14.f_0.clone();
t_25 = __nm_bofu((((t_24.len() as u64)) as u128));
t_26 = __nm_bsub(t_25, x_22.clone());
if (((__nm_blt(t_26.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_26.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_invokes", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_27 = ((__nm_btos(t_26)) as u64);
t_28 = (t_27).wrapping_add(1u64);
t_29 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_23, t_28);
t_30 = t_29.f_0.clone();
t_31 = __nm_bofu(((t_30) as u128));
x_32 = __nm_badd(x_22, t_31);
t_33 = t_29.f_1.clone();
t_34 = k_strata_verification_lean_diff_invoke_op_149dcfd4(t_33);
t_35 = t_34.f_0.clone();
t_36 = t_35.f_3.clone();
{ let __nm_s = t_36;
match &*__nm_s.v {
__nm_Tstrata_verification_lean_diff_OpKind::C0(__f0) => {
v_37 = __f0.clone();
t_38 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_39 = t_34.f_1.clone();
r_193 = Tstd_Tuple2_d20bcab1 { f_0: t_38, f_1: t_39 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C1(__f0, __f1, __f2) => {
v_40 = __f0.clone();
v_41 = __f1.clone();
v_42 = __f2.clone();
t_43 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_44 = t_34.f_1.clone();
r_193 = Tstd_Tuple2_d20bcab1 { f_0: t_43, f_1: t_44 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C2(__f0, __f1, __f2) => {
v_45 = __f0.clone();
v_46 = __f1.clone();
v_47 = __f2.clone();
t_48 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_49 = t_34.f_1.clone();
r_193 = Tstd_Tuple2_d20bcab1 { f_0: t_48, f_1: t_49 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C3(__f0, __f1) => {
v_50 = __f0.clone();
v_51 = __f1.clone();
t_52 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_53 = t_34.f_1.clone();
r_193 = Tstd_Tuple2_d20bcab1 { f_0: t_52, f_1: t_53 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C4(__f0, __f1) => {
v_54 = __f0.clone();
v_55 = __f1.clone();
t_56 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_57 = t_34.f_1.clone();
r_193 = Tstd_Tuple2_d20bcab1 { f_0: t_56, f_1: t_57 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C5(__f0, __f1) => {
v_58 = __f0.clone();
v_59 = __f1.clone();
t_60 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_61 = t_34.f_1.clone();
r_193 = Tstd_Tuple2_d20bcab1 { f_0: t_60, f_1: t_61 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C6(__f0) => {
v_62 = __f0.clone();
t_63 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_64 = t_34.f_1.clone();
r_193 = Tstd_Tuple2_d20bcab1 { f_0: t_63, f_1: t_64 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C7(__f0, __f1) => {
v_65 = __f0.clone();
v_66 = __f1.clone();
t_67 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_68 = t_34.f_1.clone();
r_193 = Tstd_Tuple2_d20bcab1 { f_0: t_67, f_1: t_68 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C8(__f0, __f1) => {
v_69 = __f0.clone();
v_70 = __f1.clone();
t_71 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_72 = t_34.f_1.clone();
r_193 = Tstd_Tuple2_d20bcab1 { f_0: t_71, f_1: t_72 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C9(__f0, __f1) => {
v_73 = __f0.clone();
v_74 = __f1.clone();
t_75 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_76 = t_34.f_1.clone();
r_193 = Tstd_Tuple2_d20bcab1 { f_0: t_75, f_1: t_76 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C10(__f0, __f1) => {
v_77 = __f0.clone();
v_78 = __f1.clone();
t_79 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_80 = t_34.f_1.clone();
r_193 = Tstd_Tuple2_d20bcab1 { f_0: t_79, f_1: t_80 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C11(__f0, __f1) => {
v_81 = __f0.clone();
v_82 = __f1.clone();
t_83 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_84 = t_34.f_1.clone();
r_193 = Tstd_Tuple2_d20bcab1 { f_0: t_83, f_1: t_84 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C12(__f0, __f1) => {
v_85 = __f0.clone();
v_86 = __f1.clone();
t_87 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_88 = t_34.f_1.clone();
r_193 = Tstd_Tuple2_d20bcab1 { f_0: t_87, f_1: t_88 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C13(__f0, __f1) => {
v_89 = __f0.clone();
v_90 = __f1.clone();
t_91 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_92 = t_34.f_1.clone();
r_193 = Tstd_Tuple2_d20bcab1 { f_0: t_91, f_1: t_92 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C14(__f0, __f1) => {
v_93 = __f0.clone();
v_94 = __f1.clone();
t_95 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_96 = t_34.f_1.clone();
r_193 = Tstd_Tuple2_d20bcab1 { f_0: t_95, f_1: t_96 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C15(__f0, __f1, __f2, __f3) => {
v_97 = __f0.clone();
v_98 = __f1.clone();
v_99 = __f2.clone();
v_100 = __f3.clone();
t_101 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_102 = t_34.f_1.clone();
r_193 = Tstd_Tuple2_d20bcab1 { f_0: t_101, f_1: t_102 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C16(__f0) => {
v_103 = __f0.clone();
t_104 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_105 = t_34.f_1.clone();
r_193 = Tstd_Tuple2_d20bcab1 { f_0: t_104, f_1: t_105 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C17(__f0, __f1, __f2) => {
v_106 = __f0.clone();
v_107 = __f1.clone();
v_108 = __f2.clone();
t_109 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_110 = t_34.f_1.clone();
r_193 = Tstd_Tuple2_d20bcab1 { f_0: t_109, f_1: t_110 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C18(__f0, __f1, __f2) => {
v_111 = __f0.clone();
v_112 = __f1.clone();
v_113 = __f2.clone();
t_114 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_115 = t_34.f_1.clone();
r_193 = Tstd_Tuple2_d20bcab1 { f_0: t_114, f_1: t_115 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C19(__f0) => {
v_116 = __f0.clone();
t_117 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_118 = t_34.f_1.clone();
r_193 = Tstd_Tuple2_d20bcab1 { f_0: t_117, f_1: t_118 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C20(__f0, __f1) => {
v_119 = __f0.clone();
v_120 = __f1.clone();
t_121 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_122 = t_34.f_1.clone();
r_193 = Tstd_Tuple2_d20bcab1 { f_0: t_121, f_1: t_122 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C21(__f0, __f1, __f2) => {
v_123 = __f0.clone();
v_124 = __f1.clone();
v_125 = __f2.clone();
t_126 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_127 = t_34.f_1.clone();
r_193 = Tstd_Tuple2_d20bcab1 { f_0: t_126, f_1: t_127 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C22(__f0, __f1, __f2) => {
v_128 = __f0.clone();
v_129 = __f1.clone();
v_130 = __f2.clone();
t_131 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_132 = t_34.f_1.clone();
r_193 = Tstd_Tuple2_d20bcab1 { f_0: t_131, f_1: t_132 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C23(__f0, __f1, __f2, __f3, __f4) => {
v_133 = __f0.clone();
v_134 = __f1.clone();
v_135 = __f2.clone();
v_136 = __f3.clone();
v_137 = __f4.clone();
t_138 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_139 = t_34.f_1.clone();
r_193 = Tstd_Tuple2_d20bcab1 { f_0: t_138, f_1: t_139 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C24(__f0) => {
v_140 = __f0.clone();
t_141 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_142 = t_34.f_1.clone();
r_193 = Tstd_Tuple2_d20bcab1 { f_0: t_141, f_1: t_142 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C25(__f0, __f1) => {
v_143 = __f0.clone();
v_144 = __f1.clone();
t_145 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_146 = t_34.f_1.clone();
r_193 = Tstd_Tuple2_d20bcab1 { f_0: t_145, f_1: t_146 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C26(__f0, __f1, __f2) => {
v_147 = __f0.clone();
v_148 = __f1.clone();
v_149 = __f2.clone();
t_150 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_151 = t_34.f_1.clone();
r_193 = Tstd_Tuple2_d20bcab1 { f_0: t_150, f_1: t_151 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C27(__f0, __f1, __f2) => {
v_152 = __f0.clone();
v_153 = __f1.clone();
v_154 = __f2.clone();
t_155 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_156 = t_34.f_1.clone();
r_193 = Tstd_Tuple2_d20bcab1 { f_0: t_155, f_1: t_156 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C28(__f0, __f1, __f2, __f3) => {
v_157 = __f0.clone();
v_158 = __f1.clone();
v_159 = __f2.clone();
v_160 = __f3.clone();
t_161 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_162 = t_34.f_1.clone();
r_193 = Tstd_Tuple2_d20bcab1 { f_0: t_161, f_1: t_162 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C29(__f0, __f1, __f2, __f3) => {
v_163 = __f0.clone();
v_164 = __f1.clone();
v_165 = __f2.clone();
v_166 = __f3.clone();
t_167 = t_34.f_1.clone();
t_168 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_167, 4u64);
t_169 = t_168.f_0.clone();
t_170 = (((t_169) == (0u64)) as u8);
if (t_170) != 0 {
t_171 = t_35.f_0.clone();
t_172 = t_35.f_1.clone();
t_173 = t_35.f_2.clone();
t_174 = (v_163).wrapping_add((3600000u64 as i64));
t_175 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C29(t_174, v_164, v_165, v_166)) };
t_176 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_177 = Tstrata_verification_lean_diff_Op { f_0: t_171, f_1: t_172, f_2: t_173, f_3: t_175, f_4: t_176 };
t_178 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C1(t_177)) };
t_179 = t_168.f_1.clone();
r_182 = Tstd_Tuple2_d20bcab1 { f_0: t_178, f_1: t_179 };
} else {
t_180 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_181 = t_168.f_1.clone();
r_182 = Tstd_Tuple2_d20bcab1 { f_0: t_180, f_1: t_181 };
}
r_193 = r_182;
}
__nm_Tstrata_verification_lean_diff_OpKind::C30(__f0) => {
v_183 = __f0.clone();
t_184 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_185 = t_34.f_1.clone();
r_193 = Tstd_Tuple2_d20bcab1 { f_0: t_184, f_1: t_185 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C31(__f0) => {
v_186 = __f0.clone();
t_187 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_188 = t_34.f_1.clone();
r_193 = Tstd_Tuple2_d20bcab1 { f_0: t_187, f_1: t_188 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C32(__f0, __f1) => {
v_189 = __f0.clone();
v_190 = __f1.clone();
t_191 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_192 = t_34.f_1.clone();
r_193 = Tstd_Tuple2_d20bcab1 { f_0: t_191, f_1: t_192 };
}
_ => {
__nm_trap();
}
}
}
t_194 = t_14.f_0.clone();
t_195 = Big::S(0i64);
t_196 = __nm_bofu((((t_194.len() as u64)) as u128));
if (((__nm_blt(t_195.clone(), Big::S(0i64))) | (((__nm_blt(x_32.clone(), Big::S(0i64))) | (((__nm_blt(t_196.clone(), t_195.clone())) | (__nm_blt(__nm_bsub(t_196.clone(), t_195.clone()), x_32.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.with_invokes", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_197 = __nm_arr_slice("strata.verification.lean_diff.with_invokes", t_194, ((__nm_btos(t_195)) as u64), ((__nm_btos(x_32.clone())) as u64));
t_198 = Arc::new(Vec::<Tstrata_verification_lean_diff_Op>::new());
t_199 = t_34.f_0.clone();
t_200 = { let mut __t = t_198; let __v = t_199; __nm_push("strata.verification.lean_diff.with_invokes", &mut __t, __v); __t };
t_201 = k_std_array_concat_f8f7cdcc_u(t_197, t_200);
t_202 = t_14.f_0.clone();
t_203 = t_14.f_0.clone();
t_204 = __nm_bofu((((t_203.len() as u64)) as u128));
t_205 = __nm_bsub(t_204, x_32.clone());
t_206 = __nm_bofu((((t_202.len() as u64)) as u128));
if (((__nm_blt(x_32.clone(), Big::S(0i64))) | (((__nm_blt(t_205.clone(), Big::S(0i64))) | (((__nm_blt(t_206.clone(), x_32.clone())) | (__nm_blt(__nm_bsub(t_206.clone(), x_32.clone()), t_205.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.with_invokes", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_207 = __nm_arr_slice("strata.verification.lean_diff.with_invokes", t_202, ((__nm_btos(x_32.clone())) as u64), ((__nm_btos(t_205)) as u64));
x_208 = k_std_array_concat_f8f7cdcc_u(t_201, t_207);
t_209 = r_193.f_0.clone();
{ let __nm_s = t_209;
match &*__nm_s.v {
__nm_Tstd_Option_83a0f4f1::C0 => {
r_227 = x_208;
}
__nm_Tstd_Option_83a0f4f1::C1(__f0) => {
v_210 = __f0.clone();
t_211 = Big::S(0i64);
t_212 = Big::S(1i64);
t_213 = __nm_badd(x_32.clone(), t_212);
t_214 = __nm_bofu((((x_208.len() as u64)) as u128));
if (((__nm_blt(t_211.clone(), Big::S(0i64))) | (((__nm_blt(t_213.clone(), Big::S(0i64))) | (((__nm_blt(t_214.clone(), t_211.clone())) | (__nm_blt(__nm_bsub(t_214.clone(), t_211.clone()), t_213.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.with_invokes", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_215 = __nm_arr_slice("strata.verification.lean_diff.with_invokes", x_208.clone(), ((__nm_btos(t_211)) as u64), ((__nm_btos(t_213)) as u64));
t_216 = Arc::new(Vec::<Tstrata_verification_lean_diff_Op>::new());
t_217 = { let mut __t = t_216; let __v = v_210; __nm_push("strata.verification.lean_diff.with_invokes", &mut __t, __v); __t };
t_218 = k_std_array_concat_f8f7cdcc_u(t_215, t_217);
t_219 = Big::S(1i64);
t_220 = __nm_badd(x_32.clone(), t_219);
t_221 = __nm_bofu((((x_208.len() as u64)) as u128));
t_222 = Big::S(1i64);
t_223 = __nm_badd(x_32, t_222);
t_224 = __nm_bsub(t_221, t_223);
t_225 = __nm_bofu((((x_208.len() as u64)) as u128));
if (((__nm_blt(t_220.clone(), Big::S(0i64))) | (((__nm_blt(t_224.clone(), Big::S(0i64))) | (((__nm_blt(t_225.clone(), t_220.clone())) | (__nm_blt(__nm_bsub(t_225.clone(), t_220.clone()), t_224.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.with_invokes", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_226 = __nm_arr_slice("strata.verification.lean_diff.with_invokes", x_208, ((__nm_btos(t_220)) as u64), ((__nm_btos(t_224)) as u64));
r_227 = k_std_array_concat_f8f7cdcc_u(t_218, t_226);
}
_ => {
__nm_trap();
}
}
}
x_228 = r_227;
t_229 = r_193.f_1.clone();
t_14 = Tstd_Tuple2_5c82f32a { f_0: x_228, f_1: t_229 };
t_16 = (t_16).wrapping_add(1u64);
}
return t_14.f_0.clone();
}

pub fn k_strata_verification_lean_diff_with_ledge_dbd5a2f3_u(mut a0: u64, mut a1: Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>> {
let mut t_0: u64 = 0u64;
let mut x_1: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_2: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_3: Big = Big::default();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_8: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_9: Tstd_Tuple2_47d8a419 = Tstd_Tuple2_47d8a419::__nm_zero();
let mut t_10: Tstd_Tuple2_47d8a419 = Tstd_Tuple2_47d8a419::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut t_15: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut x_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut x_18: Big = Big::default();
let mut t_19: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut t_23: u64 = 0u64;
let mut t_24: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_25: u64 = 0u64;
let mut t_26: Big = Big::default();
let mut x_27: Big = Big::default();
let mut t_28: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_29: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_30: u64 = 0u64;
let mut t_31: u8 = 0u8;
let mut t_32: u8 = 0u8;
let mut t_33: u64 = 0u64;
let mut t_34: u8 = 0u8;
let mut t_35: u8 = 0u8;
let mut t_36: u8 = 0u8;
let mut t_37: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_38: Tstd_Tuple2_152e8e6e = Tstd_Tuple2_152e8e6e::__nm_zero();
let mut t_39: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut t_40: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_41: u64 = 0u64;
let mut t_42: u8 = 0u8;
let mut t_43: u8 = 0u8;
let mut t_44: u64 = 0u64;
let mut t_45: u8 = 0u8;
let mut t_46: u8 = 0u8;
let mut t_47: u8 = 0u8;
let mut t_48: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_49: Tstd_Tuple2_152e8e6e = Tstd_Tuple2_152e8e6e::__nm_zero();
let mut t_50: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut t_51: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_52: u64 = 0u64;
let mut t_53: u8 = 0u8;
let mut t_54: u8 = 0u8;
let mut t_55: u64 = 0u64;
let mut t_56: u8 = 0u8;
let mut t_57: u8 = 0u8;
let mut t_58: u8 = 0u8;
let mut t_59: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_60: Tstd_Tuple2_152e8e6e = Tstd_Tuple2_152e8e6e::__nm_zero();
let mut t_61: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut t_62: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_63: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_64: Tstd_Tuple2_152e8e6e = Tstd_Tuple2_152e8e6e::__nm_zero();
let mut t_65: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut t_66: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_67: Tstd_Tuple2_152e8e6e = Tstd_Tuple2_152e8e6e::__nm_zero();
let mut r_68: Tstd_Tuple2_152e8e6e = Tstd_Tuple2_152e8e6e::__nm_zero();
let mut r_69: Tstd_Tuple2_152e8e6e = Tstd_Tuple2_152e8e6e::__nm_zero();
let mut t_70: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut t_71: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut v_72: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_73: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_74: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_75: u64 = 0u64;
let mut v_76: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_77: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_78: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_79: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_80: u64 = 0u64;
let mut v_81: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_82: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_83: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_84: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_85: u64 = 0u64;
let mut v_86: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_87: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_88: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_89: u64 = 0u64;
let mut v_90: u8 = 0u8;
let mut t_91: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_92: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_93: u64 = 0u64;
let mut v_94: u8 = 0u8;
let mut t_95: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_96: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_97: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_98: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_99: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_100: u64 = 0u64;
let mut v_101: Arc<str> = Arc::<str>::from("");
let mut t_102: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_103: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_104: u64 = 0u64;
let mut v_105: u64 = 0u64;
let mut t_106: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_107: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_108: u64 = 0u64;
let mut v_109: u64 = 0u64;
let mut t_110: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_111: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_112: u64 = 0u64;
let mut v_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_115: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_116: u64 = 0u64;
let mut v_117: u64 = 0u64;
let mut t_118: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_119: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_120: u64 = 0u64;
let mut v_121: u64 = 0u64;
let mut t_122: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_123: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_124: u64 = 0u64;
let mut v_125: u64 = 0u64;
let mut t_126: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_127: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_128: u64 = 0u64;
let mut v_129: u64 = 0u64;
let mut t_130: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_131: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_132: u64 = 0u64;
let mut v_133: Arc<str> = Arc::<str>::from("");
let mut v_134: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut v_135: u64 = 0u64;
let mut t_136: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_137: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_138: u64 = 0u64;
let mut t_139: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_140: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_141: u64 = 0u64;
let mut v_142: u64 = 0u64;
let mut v_143: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_144: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_145: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_146: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_147: u8 = 0u8;
let mut v_148: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_149: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_150: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_151: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_152: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_153: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_154: Arc<str> = Arc::<str>::from("");
let mut v_155: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_156: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_157: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_158: Arc<str> = Arc::<str>::from("");
let mut v_159: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_160: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_161: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_162: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_163: Arc<str> = Arc::<str>::from("");
let mut v_164: Arc<str> = Arc::<str>::from("");
let mut v_165: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_166: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_167: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_168: Arc<str> = Arc::<str>::from("");
let mut v_169: Arc<str> = Arc::<str>::from("");
let mut v_170: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_171: u64 = 0u64;
let mut v_172: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_173: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_174: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_175: Arc<str> = Arc::<str>::from("");
let mut t_176: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_177: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_178: i64 = 0i64;
let mut v_179: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_180: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_181: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_182: u64 = 0u64;
let mut t_183: u8 = 0u8;
let mut t_184: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_185: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut t_186: Tstd_Tuple2_152e8e6e = Tstd_Tuple2_152e8e6e::__nm_zero();
let mut t_187: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut t_188: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_189: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_190: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_191: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_192: Tstd_Tuple2_d20bcab1 = Tstd_Tuple2_d20bcab1::__nm_zero();
let mut t_193: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_194: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_195: i64 = 0i64;
let mut v_196: u64 = 0u64;
let mut v_197: i64 = 0i64;
let mut t_198: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_199: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_200: i64 = 0i64;
let mut v_201: Arc<str> = Arc::<str>::from("");
let mut v_202: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_203: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_204: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_205: u64 = 0u64;
let mut t_206: u8 = 0u8;
let mut t_207: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_208: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut t_209: Tstd_Tuple2_152e8e6e = Tstd_Tuple2_152e8e6e::__nm_zero();
let mut t_210: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut t_211: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_212: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_213: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_214: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_215: Tstd_Tuple2_d20bcab1 = Tstd_Tuple2_d20bcab1::__nm_zero();
let mut t_216: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_217: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_218: u64 = 0u64;
let mut v_219: Arc<str> = Arc::<str>::from("");
let mut v_220: Arc<str> = Arc::<str>::from("");
let mut v_221: u8 = 0u8;
let mut t_222: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_223: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_224: i64 = 0i64;
let mut v_225: Arc<str> = Arc::<str>::from("");
let mut v_226: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_227: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut t_228: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_229: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_230: Arc<str> = Arc::<str>::from("");
let mut t_231: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_232: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_233: Arc<str> = Arc::<str>::from("");
let mut t_234: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_235: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut v_236: u64 = 0u64;
let mut v_237: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_238: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut t_239: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_240: Tstd_Tuple2_d20bcab1 = Tstd_Tuple2_d20bcab1::__nm_zero();
let mut t_241: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_242: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut x_243: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_244: Tstd_Option_83a0f4f1 = Tstd_Option_83a0f4f1::__nm_zero();
let mut v_245: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut t_246: Big = Big::default();
let mut t_247: Big = Big::default();
let mut r_248: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut x_249: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_250: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
t_0 = ((a0) ^ (7810759523990372371u64));
x_1 = Tstrata_verification_lean_diff_Lcg { f_0: t_0 };
t_2 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(x_1, 8u64);
t_3 = Big::S(0i64);
t_4 = t_2.f_0.clone();
t_5 = (4u64).wrapping_add(t_4);
t_6 = __nm_bofu(((t_5) as u128));
t_7 = k_std_array_range_b5e8a0dd_u(t_3, t_6);
t_8 = t_2.f_1.clone();
t_9 = Tstd_Tuple2_47d8a419 { f_0: t_8, f_1: a1 };
t_10 = t_9;
t_12 = 0u64;
t_13 = (t_7.len() as u64);
'l_L_14: loop {
__nm_tick("strata.verification.lean_diff.with_ledger");
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = t_7[__nm_ix(t_12)].clone();
t_15 = t_10.f_1.clone();
x_16 = __nm_bofu((((t_15.len() as u64)) as u128));
t_17 = Big::S(3i64);
if (__nm_beq(t_17.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.verification.lean_diff.with_ledger", &*(Arc::<str>::from("division by zero")));
} else {
}
x_18 = __nm_bediv(x_16.clone(), t_17);
t_19 = t_10.f_0.clone();
t_20 = __nm_bsub(x_16, x_18.clone());
t_21 = Big::S(1i64);
t_22 = __nm_badd(t_20, t_21);
if (((__nm_blt(t_22.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_22.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_ledger", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_23 = ((__nm_btos(t_22)) as u64);
t_24 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_19, t_23);
t_25 = t_24.f_0.clone();
t_26 = __nm_bofu(((t_25) as u128));
x_27 = __nm_badd(x_18, t_26);
t_28 = t_24.f_1.clone();
t_29 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_28, 20u64);
t_30 = t_29.f_0.clone();
t_31 = (((t_30) < (0u64)) as u8);
t_32 = ((t_31) ^ (1u8));
t_33 = t_29.f_0.clone();
t_34 = (((8u64) < (t_33)) as u8);
t_35 = ((t_34) ^ (1u8));
t_36 = ((t_32) & (t_35));
if (t_36) != 0 {
t_37 = t_29.f_1.clone();
t_38 = k_strata_verification_lean_diff_ledger_pos_af308a1f(t_37);
t_39 = t_38.f_0.clone();
t_40 = t_38.f_1.clone();
r_69 = Tstd_Tuple2_152e8e6e { f_0: t_39, f_1: t_40 };
} else {
t_41 = t_29.f_0.clone();
t_42 = (((t_41) < (9u64)) as u8);
t_43 = ((t_42) ^ (1u8));
t_44 = t_29.f_0.clone();
t_45 = (((11u64) < (t_44)) as u8);
t_46 = ((t_45) ^ (1u8));
t_47 = ((t_43) & (t_46));
if (t_47) != 0 {
t_48 = t_29.f_1.clone();
t_49 = k_strata_verification_lean_diff_ledger_tx__7e1e810d(t_48);
t_50 = t_49.f_0.clone();
t_51 = t_49.f_1.clone();
r_68 = Tstd_Tuple2_152e8e6e { f_0: t_50, f_1: t_51 };
} else {
t_52 = t_29.f_0.clone();
t_53 = (((t_52) < (12u64)) as u8);
t_54 = ((t_53) ^ (1u8));
t_55 = t_29.f_0.clone();
t_56 = (((14u64) < (t_55)) as u8);
t_57 = ((t_56) ^ (1u8));
t_58 = ((t_54) & (t_57));
if (t_58) != 0 {
t_59 = t_29.f_1.clone();
t_60 = k_strata_verification_lean_diff_ledger_exp_6ead885e(t_59);
t_61 = t_60.f_0.clone();
t_62 = t_60.f_1.clone();
r_67 = Tstd_Tuple2_152e8e6e { f_0: t_61, f_1: t_62 };
} else {
t_63 = t_29.f_1.clone();
t_64 = k_strata_verification_lean_diff_ledger_rea_cb1e53dc(t_63);
t_65 = t_64.f_0.clone();
t_66 = t_64.f_1.clone();
r_67 = Tstd_Tuple2_152e8e6e { f_0: t_65, f_1: t_66 };
}
r_68 = r_67;
}
r_69 = r_68;
}
t_70 = r_69.f_0.clone();
t_71 = t_70.f_3.clone();
{ let __nm_s = t_71;
match &*__nm_s.v {
__nm_Tstrata_verification_lean_diff_OpKind::C0(__f0) => {
v_72 = __f0.clone();
t_73 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_74 = r_69.f_1.clone();
r_240 = Tstd_Tuple2_d20bcab1 { f_0: t_73, f_1: t_74 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C1(__f0, __f1, __f2) => {
v_75 = __f0.clone();
v_76 = __f1.clone();
v_77 = __f2.clone();
t_78 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_79 = r_69.f_1.clone();
r_240 = Tstd_Tuple2_d20bcab1 { f_0: t_78, f_1: t_79 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C2(__f0, __f1, __f2) => {
v_80 = __f0.clone();
v_81 = __f1.clone();
v_82 = __f2.clone();
t_83 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_84 = r_69.f_1.clone();
r_240 = Tstd_Tuple2_d20bcab1 { f_0: t_83, f_1: t_84 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C3(__f0, __f1) => {
v_85 = __f0.clone();
v_86 = __f1.clone();
t_87 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_88 = r_69.f_1.clone();
r_240 = Tstd_Tuple2_d20bcab1 { f_0: t_87, f_1: t_88 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C4(__f0, __f1) => {
v_89 = __f0.clone();
v_90 = __f1.clone();
t_91 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_92 = r_69.f_1.clone();
r_240 = Tstd_Tuple2_d20bcab1 { f_0: t_91, f_1: t_92 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C5(__f0, __f1) => {
v_93 = __f0.clone();
v_94 = __f1.clone();
t_95 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_96 = r_69.f_1.clone();
r_240 = Tstd_Tuple2_d20bcab1 { f_0: t_95, f_1: t_96 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C6(__f0) => {
v_97 = __f0.clone();
t_98 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_99 = r_69.f_1.clone();
r_240 = Tstd_Tuple2_d20bcab1 { f_0: t_98, f_1: t_99 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C7(__f0, __f1) => {
v_100 = __f0.clone();
v_101 = __f1.clone();
t_102 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_103 = r_69.f_1.clone();
r_240 = Tstd_Tuple2_d20bcab1 { f_0: t_102, f_1: t_103 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C8(__f0, __f1) => {
v_104 = __f0.clone();
v_105 = __f1.clone();
t_106 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_107 = r_69.f_1.clone();
r_240 = Tstd_Tuple2_d20bcab1 { f_0: t_106, f_1: t_107 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C9(__f0, __f1) => {
v_108 = __f0.clone();
v_109 = __f1.clone();
t_110 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_111 = r_69.f_1.clone();
r_240 = Tstd_Tuple2_d20bcab1 { f_0: t_110, f_1: t_111 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C10(__f0, __f1) => {
v_112 = __f0.clone();
v_113 = __f1.clone();
t_114 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_115 = r_69.f_1.clone();
r_240 = Tstd_Tuple2_d20bcab1 { f_0: t_114, f_1: t_115 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C11(__f0, __f1) => {
v_116 = __f0.clone();
v_117 = __f1.clone();
t_118 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_119 = r_69.f_1.clone();
r_240 = Tstd_Tuple2_d20bcab1 { f_0: t_118, f_1: t_119 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C12(__f0, __f1) => {
v_120 = __f0.clone();
v_121 = __f1.clone();
t_122 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_123 = r_69.f_1.clone();
r_240 = Tstd_Tuple2_d20bcab1 { f_0: t_122, f_1: t_123 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C13(__f0, __f1) => {
v_124 = __f0.clone();
v_125 = __f1.clone();
t_126 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_127 = r_69.f_1.clone();
r_240 = Tstd_Tuple2_d20bcab1 { f_0: t_126, f_1: t_127 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C14(__f0, __f1) => {
v_128 = __f0.clone();
v_129 = __f1.clone();
t_130 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_131 = r_69.f_1.clone();
r_240 = Tstd_Tuple2_d20bcab1 { f_0: t_130, f_1: t_131 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C15(__f0, __f1, __f2, __f3) => {
v_132 = __f0.clone();
v_133 = __f1.clone();
v_134 = __f2.clone();
v_135 = __f3.clone();
t_136 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_137 = r_69.f_1.clone();
r_240 = Tstd_Tuple2_d20bcab1 { f_0: t_136, f_1: t_137 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C16(__f0) => {
v_138 = __f0.clone();
t_139 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_140 = r_69.f_1.clone();
r_240 = Tstd_Tuple2_d20bcab1 { f_0: t_139, f_1: t_140 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C17(__f0, __f1, __f2) => {
v_141 = __f0.clone();
v_142 = __f1.clone();
v_143 = __f2.clone();
t_144 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_145 = r_69.f_1.clone();
r_240 = Tstd_Tuple2_d20bcab1 { f_0: t_144, f_1: t_145 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C18(__f0, __f1, __f2) => {
v_146 = __f0.clone();
v_147 = __f1.clone();
v_148 = __f2.clone();
t_149 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_150 = r_69.f_1.clone();
r_240 = Tstd_Tuple2_d20bcab1 { f_0: t_149, f_1: t_150 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C19(__f0) => {
v_151 = __f0.clone();
t_152 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_153 = r_69.f_1.clone();
r_240 = Tstd_Tuple2_d20bcab1 { f_0: t_152, f_1: t_153 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C20(__f0, __f1) => {
v_154 = __f0.clone();
v_155 = __f1.clone();
t_156 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_157 = r_69.f_1.clone();
r_240 = Tstd_Tuple2_d20bcab1 { f_0: t_156, f_1: t_157 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C21(__f0, __f1, __f2) => {
v_158 = __f0.clone();
v_159 = __f1.clone();
v_160 = __f2.clone();
t_161 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_162 = r_69.f_1.clone();
r_240 = Tstd_Tuple2_d20bcab1 { f_0: t_161, f_1: t_162 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C22(__f0, __f1, __f2) => {
v_163 = __f0.clone();
v_164 = __f1.clone();
v_165 = __f2.clone();
t_166 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_167 = r_69.f_1.clone();
r_240 = Tstd_Tuple2_d20bcab1 { f_0: t_166, f_1: t_167 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C23(__f0, __f1, __f2, __f3, __f4) => {
v_168 = __f0.clone();
v_169 = __f1.clone();
v_170 = __f2.clone();
v_171 = __f3.clone();
v_172 = __f4.clone();
t_173 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_174 = r_69.f_1.clone();
r_240 = Tstd_Tuple2_d20bcab1 { f_0: t_173, f_1: t_174 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C24(__f0) => {
v_175 = __f0.clone();
t_176 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_177 = r_69.f_1.clone();
r_240 = Tstd_Tuple2_d20bcab1 { f_0: t_176, f_1: t_177 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C25(__f0, __f1) => {
v_178 = __f0.clone();
v_179 = __f1.clone();
t_180 = r_69.f_1.clone();
t_181 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_180, 3u64);
t_182 = t_181.f_0.clone();
t_183 = (((t_182) == (0u64)) as u8);
if (t_183) != 0 {
t_184 = t_181.f_1.clone();
t_185 = r_69.f_0.clone();
t_186 = k_strata_verification_lean_diff_ledger_rep_51e6493a_u(t_184, t_185, v_178, v_179);
t_187 = t_186.f_0.clone();
t_188 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C1(t_187)) };
t_189 = t_186.f_1.clone();
r_192 = Tstd_Tuple2_d20bcab1 { f_0: t_188, f_1: t_189 };
} else {
t_190 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_191 = t_181.f_1.clone();
r_192 = Tstd_Tuple2_d20bcab1 { f_0: t_190, f_1: t_191 };
}
t_193 = r_192.f_0.clone();
t_194 = r_192.f_1.clone();
r_240 = Tstd_Tuple2_d20bcab1 { f_0: t_193, f_1: t_194 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C26(__f0, __f1, __f2) => {
v_195 = __f0.clone();
v_196 = __f1.clone();
v_197 = __f2.clone();
t_198 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_199 = r_69.f_1.clone();
r_240 = Tstd_Tuple2_d20bcab1 { f_0: t_198, f_1: t_199 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C27(__f0, __f1, __f2) => {
v_200 = __f0.clone();
v_201 = __f1.clone();
v_202 = __f2.clone();
t_203 = r_69.f_1.clone();
t_204 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_203, 3u64);
t_205 = t_204.f_0.clone();
t_206 = (((t_205) == (0u64)) as u8);
if (t_206) != 0 {
t_207 = t_204.f_1.clone();
t_208 = r_69.f_0.clone();
t_209 = k_strata_verification_lean_diff_ledger_tx__97c8d372_u(t_207, t_208, v_200, v_201, v_202);
t_210 = t_209.f_0.clone();
t_211 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C1(t_210)) };
t_212 = t_209.f_1.clone();
r_215 = Tstd_Tuple2_d20bcab1 { f_0: t_211, f_1: t_212 };
} else {
t_213 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_214 = t_204.f_1.clone();
r_215 = Tstd_Tuple2_d20bcab1 { f_0: t_213, f_1: t_214 };
}
t_216 = r_215.f_0.clone();
t_217 = r_215.f_1.clone();
r_240 = Tstd_Tuple2_d20bcab1 { f_0: t_216, f_1: t_217 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C28(__f0, __f1, __f2, __f3) => {
v_218 = __f0.clone();
v_219 = __f1.clone();
v_220 = __f2.clone();
v_221 = __f3.clone();
t_222 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_223 = r_69.f_1.clone();
r_240 = Tstd_Tuple2_d20bcab1 { f_0: t_222, f_1: t_223 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C29(__f0, __f1, __f2, __f3) => {
v_224 = __f0.clone();
v_225 = __f1.clone();
v_226 = __f2.clone();
v_227 = __f3.clone();
t_228 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_229 = r_69.f_1.clone();
r_240 = Tstd_Tuple2_d20bcab1 { f_0: t_228, f_1: t_229 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C30(__f0) => {
v_230 = __f0.clone();
t_231 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_232 = r_69.f_1.clone();
r_240 = Tstd_Tuple2_d20bcab1 { f_0: t_231, f_1: t_232 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C31(__f0) => {
v_233 = __f0.clone();
t_234 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_235 = r_69.f_1.clone();
r_240 = Tstd_Tuple2_d20bcab1 { f_0: t_234, f_1: t_235 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C32(__f0, __f1) => {
v_236 = __f0.clone();
v_237 = __f1.clone();
t_238 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C0) };
t_239 = r_69.f_1.clone();
r_240 = Tstd_Tuple2_d20bcab1 { f_0: t_238, f_1: t_239 };
}
_ => {
__nm_trap();
}
}
}
t_241 = t_10.f_1.clone();
t_242 = r_69.f_0.clone();
x_243 = k_std_array_insert_at_9eeecb22_u(t_241, x_27.clone(), t_242);
t_244 = r_240.f_0.clone();
{ let __nm_s = t_244;
match &*__nm_s.v {
__nm_Tstd_Option_83a0f4f1::C0 => {
r_248 = x_243;
}
__nm_Tstd_Option_83a0f4f1::C1(__f0) => {
v_245 = __f0.clone();
t_246 = Big::S(1i64);
t_247 = __nm_badd(x_27, t_246);
r_248 = k_std_array_insert_at_9eeecb22_u(x_243, t_247, v_245);
}
_ => {
__nm_trap();
}
}
}
x_249 = r_248;
t_250 = r_240.f_1.clone();
t_10 = Tstd_Tuple2_47d8a419 { f_0: t_250, f_1: x_249 };
t_12 = (t_12).wrapping_add(1u64);
}
return t_10.f_1.clone();
}

pub fn k_strata_verification_lean_diff_with_mine__92a42215(mut a0: u64) -> Arc<dyn Fn(Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_verification_lean_diff_Op>>| -> Arc<Vec<Tstrata_verification_lean_diff_Op>> { k_strata_verification_lean_diff_with_mine__92a42215_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>>>) };
}

pub fn k_strata_verification_lean_diff_with_mine__92a42215_l_0(mut cp_1: u64, mut a0: Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>> {
let mut t_2: u64 = 0u64;
let mut x_3: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_4: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u8 = 0u8;
let mut t_7: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_8: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut t_9: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_10: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_11: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_12: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_13: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_14: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut x_15: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_16: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_17: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_18: Big = Big::default();
let mut t_19: u64 = 0u64;
let mut t_20: u64 = 0u64;
let mut t_21: Big = Big::default();
let mut t_22: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_23: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_24: Tstd_Tuple2_47d8a419 = Tstd_Tuple2_47d8a419::__nm_zero();
let mut t_25: Tstd_Tuple2_47d8a419 = Tstd_Tuple2_47d8a419::__nm_zero();
let mut t_26: Big = Big::default();
let mut t_27: u64 = 0u64;
let mut t_28: u64 = 0u64;
let mut t_30: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_31: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_32: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_33: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_34: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_35: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_36: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_37: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_38: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_39: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_40: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_41: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_42: u64 = 0u64;
let mut t_43: u8 = 0u8;
let mut t_44: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_45: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_46: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_47: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_48: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_49: Tstd_Tuple2_5718d8bf = Tstd_Tuple2_5718d8bf::__nm_zero();
let mut t_50: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_51: Tstd_Tuple2_3af57891 = Tstd_Tuple2_3af57891::__nm_zero();
let mut t_52: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_53: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_56: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_57: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_58: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut x_59: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_60: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_61: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_62: u64 = 0u64;
let mut t_63: u8 = 0u8;
let mut t_64: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_65: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_66: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_67: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_68: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_69: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_70: u64 = 0u64;
let mut t_71: u64 = 0u64;
let mut t_72: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut t_73: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_77: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_78: u64 = 0u64;
let mut t_79: Big = Big::default();
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_83: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_84: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_85: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_86: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_87: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_88: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut x_89: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_90: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_91: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_92: Tstd_Tuple2_47d8a419 = Tstd_Tuple2_47d8a419::__nm_zero();
let mut t_93: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_94: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut x_95: Big = Big::default();
let mut t_96: Big = Big::default();
let mut x_97: Big = Big::default();
let mut t_98: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_99: Big = Big::default();
let mut t_100: Big = Big::default();
let mut t_101: u64 = 0u64;
let mut t_102: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_103: u64 = 0u64;
let mut t_104: Big = Big::default();
let mut x_105: Big = Big::default();
let mut t_106: Big = Big::default();
let mut t_107: Big = Big::default();
let mut t_108: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_109: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_110: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_111: Big = Big::default();
let mut t_112: Big = Big::default();
let mut t_113: Big = Big::default();
let mut t_114: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut r_115: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
t_2 = ((cp_1) ^ (7883954004359735143u64));
x_3 = Tstrata_verification_lean_diff_Lcg { f_0: t_2 };
t_4 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(x_3, 3u64);
t_5 = t_4.f_0.clone();
t_6 = (((t_5) == (0u64)) as u8);
if (t_6) != 0 {
r_115 = a0;
} else {
t_7 = Arc::new(Vec::<Tstrata_verification_lean_diff_Op>::new());
t_8 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(100u64)) };
t_9 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_10 = Arc::new(Vec::<Arc<str>>::new());
t_11 = { let mut __t = t_10; let __v = Arc::<str>::from("define-query q_mine_agg"); __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_12 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C18(t_9, 1u8, t_11)) };
t_13 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_14 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_8, f_2: 1u64, f_3: t_12, f_4: t_13 };
x_15 = { let mut __t = t_7; let __v = t_14; __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_16 = t_4.f_1.clone();
t_17 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_16, 5u64);
t_18 = Big::S(0i64);
t_19 = t_17.f_0.clone();
t_20 = (2u64).wrapping_add(t_19);
t_21 = __nm_bofu(((t_20) as u128));
t_22 = k_std_array_range_b5e8a0dd_u(t_18, t_21);
t_23 = t_17.f_1.clone();
t_24 = Tstd_Tuple2_47d8a419 { f_0: t_23, f_1: x_15 };
t_25 = t_24;
t_27 = 0u64;
t_28 = (t_22.len() as u64);
'l_L_29: loop {
__nm_tick("strata.verification.lean_diff.with_mine_aggregates");
if ((((t_27) >= (t_28)) as u8)) != 0 {
break 'l_L_29;
} else {
}
t_26 = t_22[__nm_ix(t_27)].clone();
t_30 = t_25.f_0.clone();
t_31 = Arc::new(Vec::<Arc<str>>::new());
t_32 = { let mut __t = t_31; let __v = Arc::<str>::from("count"); __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_33 = { let mut __t = t_32; let __v = Arc::<str>::from("bounded_count"); __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_34 = { let mut __t = t_33; let __v = Arc::<str>::from("sum_rank"); __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_35 = { let mut __t = t_34; let __v = Arc::<str>::from("min_rank"); __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_36 = { let mut __t = t_35; let __v = Arc::<str>::from("max_rank"); __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_37 = { let mut __t = t_36; let __v = Arc::<str>::from("top_rank"); __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_38 = { let mut __t = t_37; let __v = Arc::<str>::from("count_by_flag"); __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_39 = k_strata_verification_lean_diff_Lcg_pick_01f2e795_u(t_30, t_38);
t_40 = t_39.f_1.clone();
t_41 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_40, 4u64);
t_42 = t_41.f_0.clone();
t_43 = (((t_42) == (0u64)) as u8);
if (t_43) != 0 {
t_44 = Arc::new(Vec::<Arc<str>>::new());
t_45 = { let mut __t = t_44; let __v = Arc::<str>::from("filter.3=b:1"); __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_46 = t_41.f_1.clone();
r_49 = Tstd_Tuple2_5718d8bf { f_0: t_45, f_1: t_46 };
} else {
t_47 = Arc::new(Vec::<Arc<str>>::new());
t_48 = t_41.f_1.clone();
r_49 = Tstd_Tuple2_5718d8bf { f_0: t_47, f_1: t_48 };
}
t_50 = r_49.f_1.clone();
t_51 = k_strata_verification_lean_diff_read_calle_caf3b7f9_u(t_50, 100u64);
t_52 = t_25.f_1.clone();
t_53 = t_51.f_0.clone();
t_54 = t_39.f_0.clone();
t_55 = r_49.f_0.clone();
t_56 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C22(Arc::<str>::from("q_mine_agg"), t_54, t_55)) };
t_57 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_58 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_53, f_2: 1u64, f_3: t_56, f_4: t_57 };
x_59 = { let mut __t = t_52; let __v = t_58; __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_60 = t_51.f_1.clone();
t_61 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_60, 3u64);
t_62 = t_61.f_0.clone();
t_63 = (((t_62) == (0u64)) as u8);
if (t_63) != 0 {
t_64 = t_61.f_1.clone();
t_65 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_64, 3u64);
t_66 = t_65.f_1.clone();
t_67 = k_strata_verification_lean_diff_word_3de29cea(t_66);
t_68 = t_67.f_1.clone();
t_69 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_68, 9u64);
t_70 = t_65.f_0.clone();
t_71 = (100u64).wrapping_add(t_70);
t_72 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(t_71)) };
t_73 = Arc::new(Vec::<Tstd_Tuple2_c305c835>::new());
t_74 = t_67.f_0.clone();
t_75 = __nm_cat(&*(Arc::<str>::from("s:")), &*(t_74));
t_76 = Tstd_Tuple2_c305c835 { f_0: 1u64, f_1: t_75 };
t_77 = { let mut __t = t_73; let __v = t_76; __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_78 = t_69.f_0.clone();
t_79 = __nm_bofu(((t_78) as u128));
t_80 = __nm_bdec(t_79);
t_81 = __nm_cat(&*(Arc::<str>::from("i:")), &*(t_80));
t_82 = Tstd_Tuple2_c305c835 { f_0: 2u64, f_1: t_81 };
t_83 = { let mut __t = t_77; let __v = t_82; __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_84 = Tstd_Tuple2_c305c835 { f_0: 3u64, f_1: Arc::<str>::from("b:1") };
t_85 = { let mut __t = t_83; let __v = t_84; __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_86 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C0(t_85)) };
t_87 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_88 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_72, f_2: 1u64, f_3: t_86, f_4: t_87 };
x_89 = { let mut __t = x_59; let __v = t_88; __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_90 = t_69.f_1.clone();
r_92 = Tstd_Tuple2_47d8a419 { f_0: t_90, f_1: x_89 };
} else {
t_91 = t_61.f_1.clone();
r_92 = Tstd_Tuple2_47d8a419 { f_0: t_91, f_1: x_59 };
}
t_93 = r_92.f_0.clone();
t_94 = r_92.f_1.clone();
t_25 = Tstd_Tuple2_47d8a419 { f_0: t_93, f_1: t_94 };
t_27 = (t_27).wrapping_add(1u64);
}
x_95 = __nm_bofu((((a0.len() as u64)) as u128));
t_96 = Big::S(2i64);
if (__nm_beq(t_96.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.verification.lean_diff.with_mine_aggregates", &*(Arc::<str>::from("division by zero")));
} else {
}
x_97 = __nm_bediv(x_95, t_96);
t_98 = t_25.f_0.clone();
t_99 = Big::S(1i64);
t_100 = __nm_badd(x_97.clone(), t_99);
if (((__nm_blt(t_100.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_100.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_mine_aggregates", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_101 = ((__nm_btos(t_100)) as u64);
t_102 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_98, t_101);
t_103 = t_102.f_0.clone();
t_104 = __nm_bofu(((t_103) as u128));
x_105 = __nm_badd(x_97, t_104);
t_106 = Big::S(0i64);
t_107 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_106.clone(), Big::S(0i64))) | (((__nm_blt(x_105.clone(), Big::S(0i64))) | (((__nm_blt(t_107.clone(), t_106.clone())) | (__nm_blt(__nm_bsub(t_107.clone(), t_106.clone()), x_105.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.with_mine_aggregates", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_108 = __nm_arr_slice("strata.verification.lean_diff.with_mine_aggregates", a0.clone(), ((__nm_btos(t_106)) as u64), ((__nm_btos(x_105.clone())) as u64));
t_109 = t_25.f_1.clone();
t_110 = k_std_array_concat_f8f7cdcc_u(t_108, t_109);
t_111 = __nm_bofu((((a0.len() as u64)) as u128));
t_112 = __nm_bsub(t_111, x_105.clone());
t_113 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(x_105.clone(), Big::S(0i64))) | (((__nm_blt(t_112.clone(), Big::S(0i64))) | (((__nm_blt(t_113.clone(), x_105.clone())) | (__nm_blt(__nm_bsub(t_113.clone(), x_105.clone()), t_112.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.with_mine_aggregates", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_114 = __nm_arr_slice("strata.verification.lean_diff.with_mine_aggregates", a0, ((__nm_btos(x_105)) as u64), ((__nm_btos(t_112)) as u64));
r_115 = k_std_array_concat_f8f7cdcc_u(t_110, t_114);
}
return r_115;
}

pub fn k_strata_verification_lean_diff_with_mine__92a42215_u(mut a0: u64, mut a1: Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>> {
let mut t_0: u64 = 0u64;
let mut x_1: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_2: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u8 = 0u8;
let mut t_5: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_6: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut t_7: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_8: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_10: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_11: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_12: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut x_13: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_14: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_15: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_16: Big = Big::default();
let mut t_17: u64 = 0u64;
let mut t_18: u64 = 0u64;
let mut t_19: Big = Big::default();
let mut t_20: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_21: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_22: Tstd_Tuple2_47d8a419 = Tstd_Tuple2_47d8a419::__nm_zero();
let mut t_23: Tstd_Tuple2_47d8a419 = Tstd_Tuple2_47d8a419::__nm_zero();
let mut t_24: Big = Big::default();
let mut t_25: u64 = 0u64;
let mut t_26: u64 = 0u64;
let mut t_28: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_29: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_30: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_31: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_32: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_33: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_34: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_35: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_36: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_37: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_38: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_39: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_40: u64 = 0u64;
let mut t_41: u8 = 0u8;
let mut t_42: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_43: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_44: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_45: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_46: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_47: Tstd_Tuple2_5718d8bf = Tstd_Tuple2_5718d8bf::__nm_zero();
let mut t_48: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_49: Tstd_Tuple2_3af57891 = Tstd_Tuple2_3af57891::__nm_zero();
let mut t_50: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_51: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_54: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_55: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_56: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut x_57: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_58: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_59: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_60: u64 = 0u64;
let mut t_61: u8 = 0u8;
let mut t_62: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_63: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_64: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_65: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_66: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_67: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_68: u64 = 0u64;
let mut t_69: u64 = 0u64;
let mut t_70: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut t_71: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_75: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_76: u64 = 0u64;
let mut t_77: Big = Big::default();
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut t_80: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_81: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_82: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_83: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_84: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_85: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_86: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut x_87: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_88: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_89: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_90: Tstd_Tuple2_47d8a419 = Tstd_Tuple2_47d8a419::__nm_zero();
let mut t_91: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_92: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut x_93: Big = Big::default();
let mut t_94: Big = Big::default();
let mut x_95: Big = Big::default();
let mut t_96: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_97: Big = Big::default();
let mut t_98: Big = Big::default();
let mut t_99: u64 = 0u64;
let mut t_100: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_101: u64 = 0u64;
let mut t_102: Big = Big::default();
let mut x_103: Big = Big::default();
let mut t_104: Big = Big::default();
let mut t_105: Big = Big::default();
let mut t_106: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_107: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_108: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_109: Big = Big::default();
let mut t_110: Big = Big::default();
let mut t_111: Big = Big::default();
let mut t_112: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut r_113: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
t_0 = ((a0) ^ (7883954004359735143u64));
x_1 = Tstrata_verification_lean_diff_Lcg { f_0: t_0 };
t_2 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(x_1, 3u64);
t_3 = t_2.f_0.clone();
t_4 = (((t_3) == (0u64)) as u8);
if (t_4) != 0 {
r_113 = a1;
} else {
t_5 = Arc::new(Vec::<Tstrata_verification_lean_diff_Op>::new());
t_6 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(100u64)) };
t_7 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_8 = Arc::new(Vec::<Arc<str>>::new());
t_9 = { let mut __t = t_8; let __v = Arc::<str>::from("define-query q_mine_agg"); __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_10 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C18(t_7, 1u8, t_9)) };
t_11 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_12 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_6, f_2: 1u64, f_3: t_10, f_4: t_11 };
x_13 = { let mut __t = t_5; let __v = t_12; __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_14 = t_2.f_1.clone();
t_15 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_14, 5u64);
t_16 = Big::S(0i64);
t_17 = t_15.f_0.clone();
t_18 = (2u64).wrapping_add(t_17);
t_19 = __nm_bofu(((t_18) as u128));
t_20 = k_std_array_range_b5e8a0dd_u(t_16, t_19);
t_21 = t_15.f_1.clone();
t_22 = Tstd_Tuple2_47d8a419 { f_0: t_21, f_1: x_13 };
t_23 = t_22;
t_25 = 0u64;
t_26 = (t_20.len() as u64);
'l_L_27: loop {
__nm_tick("strata.verification.lean_diff.with_mine_aggregates");
if ((((t_25) >= (t_26)) as u8)) != 0 {
break 'l_L_27;
} else {
}
t_24 = t_20[__nm_ix(t_25)].clone();
t_28 = t_23.f_0.clone();
t_29 = Arc::new(Vec::<Arc<str>>::new());
t_30 = { let mut __t = t_29; let __v = Arc::<str>::from("count"); __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_31 = { let mut __t = t_30; let __v = Arc::<str>::from("bounded_count"); __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_32 = { let mut __t = t_31; let __v = Arc::<str>::from("sum_rank"); __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_33 = { let mut __t = t_32; let __v = Arc::<str>::from("min_rank"); __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_34 = { let mut __t = t_33; let __v = Arc::<str>::from("max_rank"); __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_35 = { let mut __t = t_34; let __v = Arc::<str>::from("top_rank"); __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_36 = { let mut __t = t_35; let __v = Arc::<str>::from("count_by_flag"); __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_37 = k_strata_verification_lean_diff_Lcg_pick_01f2e795_u(t_28, t_36);
t_38 = t_37.f_1.clone();
t_39 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_38, 4u64);
t_40 = t_39.f_0.clone();
t_41 = (((t_40) == (0u64)) as u8);
if (t_41) != 0 {
t_42 = Arc::new(Vec::<Arc<str>>::new());
t_43 = { let mut __t = t_42; let __v = Arc::<str>::from("filter.3=b:1"); __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_44 = t_39.f_1.clone();
r_47 = Tstd_Tuple2_5718d8bf { f_0: t_43, f_1: t_44 };
} else {
t_45 = Arc::new(Vec::<Arc<str>>::new());
t_46 = t_39.f_1.clone();
r_47 = Tstd_Tuple2_5718d8bf { f_0: t_45, f_1: t_46 };
}
t_48 = r_47.f_1.clone();
t_49 = k_strata_verification_lean_diff_read_calle_caf3b7f9_u(t_48, 100u64);
t_50 = t_23.f_1.clone();
t_51 = t_49.f_0.clone();
t_52 = t_37.f_0.clone();
t_53 = r_47.f_0.clone();
t_54 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C22(Arc::<str>::from("q_mine_agg"), t_52, t_53)) };
t_55 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_56 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_51, f_2: 1u64, f_3: t_54, f_4: t_55 };
x_57 = { let mut __t = t_50; let __v = t_56; __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_58 = t_49.f_1.clone();
t_59 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_58, 3u64);
t_60 = t_59.f_0.clone();
t_61 = (((t_60) == (0u64)) as u8);
if (t_61) != 0 {
t_62 = t_59.f_1.clone();
t_63 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_62, 3u64);
t_64 = t_63.f_1.clone();
t_65 = k_strata_verification_lean_diff_word_3de29cea(t_64);
t_66 = t_65.f_1.clone();
t_67 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_66, 9u64);
t_68 = t_63.f_0.clone();
t_69 = (100u64).wrapping_add(t_68);
t_70 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(t_69)) };
t_71 = Arc::new(Vec::<Tstd_Tuple2_c305c835>::new());
t_72 = t_65.f_0.clone();
t_73 = __nm_cat(&*(Arc::<str>::from("s:")), &*(t_72));
t_74 = Tstd_Tuple2_c305c835 { f_0: 1u64, f_1: t_73 };
t_75 = { let mut __t = t_71; let __v = t_74; __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_76 = t_67.f_0.clone();
t_77 = __nm_bofu(((t_76) as u128));
t_78 = __nm_bdec(t_77);
t_79 = __nm_cat(&*(Arc::<str>::from("i:")), &*(t_78));
t_80 = Tstd_Tuple2_c305c835 { f_0: 2u64, f_1: t_79 };
t_81 = { let mut __t = t_75; let __v = t_80; __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_82 = Tstd_Tuple2_c305c835 { f_0: 3u64, f_1: Arc::<str>::from("b:1") };
t_83 = { let mut __t = t_81; let __v = t_82; __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_84 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C0(t_83)) };
t_85 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_86 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_70, f_2: 1u64, f_3: t_84, f_4: t_85 };
x_87 = { let mut __t = x_57; let __v = t_86; __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_88 = t_67.f_1.clone();
r_90 = Tstd_Tuple2_47d8a419 { f_0: t_88, f_1: x_87 };
} else {
t_89 = t_59.f_1.clone();
r_90 = Tstd_Tuple2_47d8a419 { f_0: t_89, f_1: x_57 };
}
t_91 = r_90.f_0.clone();
t_92 = r_90.f_1.clone();
t_23 = Tstd_Tuple2_47d8a419 { f_0: t_91, f_1: t_92 };
t_25 = (t_25).wrapping_add(1u64);
}
x_93 = __nm_bofu((((a1.len() as u64)) as u128));
t_94 = Big::S(2i64);
if (__nm_beq(t_94.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.verification.lean_diff.with_mine_aggregates", &*(Arc::<str>::from("division by zero")));
} else {
}
x_95 = __nm_bediv(x_93, t_94);
t_96 = t_23.f_0.clone();
t_97 = Big::S(1i64);
t_98 = __nm_badd(x_95.clone(), t_97);
if (((__nm_blt(t_98.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_98.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_mine_aggregates", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_99 = ((__nm_btos(t_98)) as u64);
t_100 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_96, t_99);
t_101 = t_100.f_0.clone();
t_102 = __nm_bofu(((t_101) as u128));
x_103 = __nm_badd(x_95, t_102);
t_104 = Big::S(0i64);
t_105 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_104.clone(), Big::S(0i64))) | (((__nm_blt(x_103.clone(), Big::S(0i64))) | (((__nm_blt(t_105.clone(), t_104.clone())) | (__nm_blt(__nm_bsub(t_105.clone(), t_104.clone()), x_103.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.with_mine_aggregates", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_106 = __nm_arr_slice("strata.verification.lean_diff.with_mine_aggregates", a1.clone(), ((__nm_btos(t_104)) as u64), ((__nm_btos(x_103.clone())) as u64));
t_107 = t_23.f_1.clone();
t_108 = k_std_array_concat_f8f7cdcc_u(t_106, t_107);
t_109 = __nm_bofu((((a1.len() as u64)) as u128));
t_110 = __nm_bsub(t_109, x_103.clone());
t_111 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(x_103.clone(), Big::S(0i64))) | (((__nm_blt(t_110.clone(), Big::S(0i64))) | (((__nm_blt(t_111.clone(), x_103.clone())) | (__nm_blt(__nm_bsub(t_111.clone(), x_103.clone()), t_110.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.with_mine_aggregates", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_112 = __nm_arr_slice("strata.verification.lean_diff.with_mine_aggregates", a1, ((__nm_btos(x_103)) as u64), ((__nm_btos(t_110)) as u64));
r_113 = k_std_array_concat_f8f7cdcc_u(t_108, t_112);
}
return r_113;
}

pub fn k_strata_verification_lean_diff_with_queri_ed2aa1ac_u(mut a0: u64, mut a1: Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>> {
let mut t_0: u64 = 0u64;
let mut x_1: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_5: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_6: Big = Big::default();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut x_11: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_12: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_13: Big = Big::default();
let mut t_14: u64 = 0u64;
let mut t_15: u64 = 0u64;
let mut t_16: Big = Big::default();
let mut t_17: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_18: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_19: Tstd_Tuple2_47d8a419 = Tstd_Tuple2_47d8a419::__nm_zero();
let mut t_20: Tstd_Tuple2_47d8a419 = Tstd_Tuple2_47d8a419::__nm_zero();
let mut t_21: Big = Big::default();
let mut t_22: u64 = 0u64;
let mut t_23: u64 = 0u64;
let mut t_25: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut x_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut x_28: Big = Big::default();
let mut t_29: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut t_32: Big = Big::default();
let mut t_33: u64 = 0u64;
let mut t_34: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_35: u64 = 0u64;
let mut t_36: Big = Big::default();
let mut x_37: Big = Big::default();
let mut t_38: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_39: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_40: u64 = 0u64;
let mut t_41: u8 = 0u8;
let mut t_42: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_43: Tstd_Tuple2_152e8e6e = Tstd_Tuple2_152e8e6e::__nm_zero();
let mut t_44: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut t_45: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_46: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_47: Tstd_Tuple2_152e8e6e = Tstd_Tuple2_152e8e6e::__nm_zero();
let mut t_48: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut t_49: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_50: Tstd_Tuple2_152e8e6e = Tstd_Tuple2_152e8e6e::__nm_zero();
let mut t_51: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_52: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut x_53: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_54: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
t_0 = ((a0) ^ (8175552240897962288u64));
x_1 = Tstrata_verification_lean_diff_Lcg { f_0: t_0 };
t_2 = Big::S(0i64);
t_3 = Big::S(4i64);
t_4 = k_std_array_range_b5e8a0dd_u(t_2, t_3);
t_5 = x_1;
t_7 = 0u64;
t_8 = (t_4.len() as u64);
'l_L_9: loop {
__nm_tick("strata.verification.lean_diff.with_queries");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_4[__nm_ix(t_7)].clone();
t_10 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_5, 2u64);
t_5 = t_10.f_1.clone();
t_7 = (t_7).wrapping_add(1u64);
}
x_11 = t_5;
t_12 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(x_11, 6u64);
t_13 = Big::S(0i64);
t_14 = t_12.f_0.clone();
t_15 = (3u64).wrapping_add(t_14);
t_16 = __nm_bofu(((t_15) as u128));
t_17 = k_std_array_range_b5e8a0dd_u(t_13, t_16);
t_18 = t_12.f_1.clone();
t_19 = Tstd_Tuple2_47d8a419 { f_0: t_18, f_1: a1 };
t_20 = t_19;
t_22 = 0u64;
t_23 = (t_17.len() as u64);
'l_L_24: loop {
__nm_tick("strata.verification.lean_diff.with_queries");
if ((((t_22) >= (t_23)) as u8)) != 0 {
break 'l_L_24;
} else {
}
t_21 = t_17[__nm_ix(t_22)].clone();
t_25 = t_20.f_1.clone();
x_26 = __nm_bofu((((t_25.len() as u64)) as u128));
t_27 = Big::S(3i64);
if (__nm_beq(t_27.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.verification.lean_diff.with_queries", &*(Arc::<str>::from("division by zero")));
} else {
}
x_28 = __nm_bediv(x_26.clone(), t_27);
t_29 = t_20.f_0.clone();
t_30 = __nm_bsub(x_26, x_28.clone());
t_31 = Big::S(1i64);
t_32 = __nm_badd(t_30, t_31);
if (((__nm_blt(t_32.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_32.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_queries", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_33 = ((__nm_btos(t_32)) as u64);
t_34 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_29, t_33);
t_35 = t_34.f_0.clone();
t_36 = __nm_bofu(((t_35) as u128));
x_37 = __nm_badd(x_28, t_36);
t_38 = t_34.f_1.clone();
t_39 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_38, 2u64);
t_40 = t_39.f_0.clone();
t_41 = (((t_40) == (0u64)) as u8);
if (t_41) != 0 {
t_42 = t_39.f_1.clone();
t_43 = k_strata_verification_lean_diff_search_op_493b7ed4(t_42);
t_44 = t_43.f_0.clone();
t_45 = t_43.f_1.clone();
r_50 = Tstd_Tuple2_152e8e6e { f_0: t_44, f_1: t_45 };
} else {
t_46 = t_39.f_1.clone();
t_47 = k_strata_verification_lean_diff_aggregate__828bafd3(t_46);
t_48 = t_47.f_0.clone();
t_49 = t_47.f_1.clone();
r_50 = Tstd_Tuple2_152e8e6e { f_0: t_48, f_1: t_49 };
}
t_51 = t_20.f_1.clone();
t_52 = r_50.f_0.clone();
x_53 = k_std_array_insert_at_9eeecb22_u(t_51, x_37, t_52);
t_54 = r_50.f_1.clone();
t_20 = Tstd_Tuple2_47d8a419 { f_0: t_54, f_1: x_53 };
t_22 = (t_22).wrapping_add(1u64);
}
return t_20.f_1.clone();
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5(mut a0: u64) -> Arc<dyn Fn(Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_verification_lean_diff_Op>>| -> Arc<Vec<Tstrata_verification_lean_diff_Op>> { k_strata_verification_lean_diff_with_query_63b756a5_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>>>) };
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_l_0(mut cp_1: u64, mut a0: Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>> {
let mut t_2: u64 = 0u64;
let mut x_3: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_4: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u8 = 0u8;
let mut t_7: u8 = 0u8;
let mut t_8: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_9: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_10: u64 = 0u64;
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut t_13: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_14: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_15: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_16: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_17: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_18: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_21: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_22: Tstd_Tuple2_5718d8bf = Tstd_Tuple2_5718d8bf::__nm_zero();
let mut x_23: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_24: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut t_25: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_26: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_28: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_29: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_30: u64 = 0u64;
let mut t_31: u64 = 0u64;
let mut t_33: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_34: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_35: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut x_36: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_37: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_38: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_39: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut t_40: Big = Big::default();
let mut t_41: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_42: Big = Big::default();
let mut t_43: u8 = 0u8;
let mut t_44: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_45: Big = Big::default();
let mut t_46: Big = Big::default();
let mut r_47: Arc<str> = Arc::<str>::from("");
let mut r_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_53: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_54: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_55: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut x_56: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_57: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_58: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_59: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_60: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_61: Big = Big::default();
let mut t_62: u64 = 0u64;
let mut t_63: u64 = 0u64;
let mut t_64: Big = Big::default();
let mut t_65: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_66: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_67: Tstd_Tuple2_47d8a419 = Tstd_Tuple2_47d8a419::__nm_zero();
let mut t_68: Tstd_Tuple2_47d8a419 = Tstd_Tuple2_47d8a419::__nm_zero();
let mut t_69: Big = Big::default();
let mut t_70: u64 = 0u64;
let mut t_71: u64 = 0u64;
let mut t_73: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_74: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_75: u64 = 0u64;
let mut t_76: u8 = 0u8;
let mut t_77: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_78: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_79: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_80: u64 = 0u64;
let mut t_81: Big = Big::default();
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_85: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_86: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_87: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut t_88: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Arc<str> = Arc::<str>::from("");
let mut t_91: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_92: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut t_94: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_95: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_96: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_97: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_98: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut x_99: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_100: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_101: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_102: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_103: u64 = 0u64;
let mut t_104: u8 = 0u8;
let mut t_105: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_106: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_107: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_108: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut t_109: u64 = 0u64;
let mut t_110: u64 = 0u64;
let mut t_111: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_112: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_113: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_114: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_115: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_116: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_117: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut x_118: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_119: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_120: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_121: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut r_122: Tstd_Tuple2_47d8a419 = Tstd_Tuple2_47d8a419::__nm_zero();
let mut t_123: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_124: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut t_125: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_126: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_128: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_129: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_130: u64 = 0u64;
let mut t_131: u64 = 0u64;
let mut t_133: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_134: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_135: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut x_136: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_138: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_139: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_140: u8 = 0u8;
let mut t_141: Arc<str> = Arc::<str>::from("");
let mut t_142: Arc<str> = Arc::<str>::from("");
let mut t_143: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_145: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_146: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_147: u8 = 0u8;
let mut t_148: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_149: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_150: Arc<str> = Arc::<str>::from("");
let mut t_151: Arc<str> = Arc::<str>::from("");
let mut t_152: Arc<str> = Arc::<str>::from("");
let mut t_153: Arc<str> = Arc::<str>::from("");
let mut t_154: Arc<str> = Arc::<str>::from("");
let mut t_155: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_156: Arc<str> = Arc::<str>::from("");
let mut t_157: Arc<str> = Arc::<str>::from("");
let mut t_158: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_159: Tstd_Tuple3_544b0e92 = Tstd_Tuple3_544b0e92::__nm_zero();
let mut r_160: Tstd_Tuple3_544b0e92 = Tstd_Tuple3_544b0e92::__nm_zero();
let mut t_161: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_162: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_163: Big = Big::default();
let mut t_164: u64 = 0u64;
let mut t_165: u64 = 0u64;
let mut t_166: Big = Big::default();
let mut t_167: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_168: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_169: Tstd_Tuple2_47d8a419 = Tstd_Tuple2_47d8a419::__nm_zero();
let mut t_170: Tstd_Tuple2_47d8a419 = Tstd_Tuple2_47d8a419::__nm_zero();
let mut t_171: Big = Big::default();
let mut t_172: u64 = 0u64;
let mut t_173: u64 = 0u64;
let mut t_175: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_176: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_177: Big = Big::default();
let mut t_178: u8 = 0u8;
let mut t_179: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_180: Arc<str> = Arc::<str>::from("");
let mut t_181: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_182: u64 = 0u64;
let mut t_183: u64 = 0u64;
let mut t_184: Big = Big::default();
let mut t_185: Arc<str> = Arc::<str>::from("");
let mut t_186: Arc<str> = Arc::<str>::from("");
let mut t_187: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_188: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_189: Arc<str> = Arc::<str>::from("");
let mut t_190: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_191: u64 = 0u64;
let mut t_192: u64 = 0u64;
let mut t_193: Big = Big::default();
let mut t_194: Arc<str> = Arc::<str>::from("");
let mut t_195: Arc<str> = Arc::<str>::from("");
let mut r_196: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_197: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_198: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_199: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut t_200: Arc<str> = Arc::<str>::from("");
let mut t_201: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_202: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_203: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut x_204: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_205: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_206: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_207: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut t_208: Arc<str> = Arc::<str>::from("");
let mut t_209: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_210: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_211: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut x_212: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut x_213: Big = Big::default();
let mut t_214: Big = Big::default();
let mut x_215: Big = Big::default();
let mut t_216: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_217: Big = Big::default();
let mut t_218: Big = Big::default();
let mut t_219: u64 = 0u64;
let mut t_220: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_221: u64 = 0u64;
let mut t_222: Big = Big::default();
let mut x_223: Big = Big::default();
let mut t_224: Big = Big::default();
let mut t_225: Big = Big::default();
let mut t_226: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_227: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_228: Big = Big::default();
let mut t_229: Big = Big::default();
let mut t_230: Big = Big::default();
let mut t_231: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut r_232: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
t_2 = ((cp_1) ^ (8175552240897975398u64));
x_3 = Tstrata_verification_lean_diff_Lcg { f_0: t_2 };
t_4 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(x_3, 3u64);
t_5 = t_4.f_0.clone();
t_6 = (((t_5) == (0u64)) as u8);
t_7 = ((t_6) ^ (1u8));
if (t_7) != 0 {
r_232 = a0;
} else {
t_8 = t_4.f_1.clone();
t_9 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_8, 3u64);
t_10 = t_9.f_0.clone();
t_11 = (((t_10) == (0u64)) as u8);
t_12 = ((t_11) ^ (1u8));
if (t_12) != 0 {
t_13 = k_strata_verification_lean_diff_PAIR_QUERI_5b8554fc(0u8);
t_14 = t_9.f_1.clone();
r_22 = Tstd_Tuple2_5718d8bf { f_0: t_13, f_1: t_14 };
} else {
t_15 = t_9.f_1.clone();
t_16 = k_strata_verification_lean_diff_PAIR_QUERI_5b8554fc(0u8);
t_17 = k_strata_verification_lean_diff_Lcg_pick_01f2e795_u(t_15, t_16);
t_18 = Arc::new(Vec::<Arc<str>>::new());
t_19 = t_17.f_0.clone();
t_20 = { let mut __t = t_18; let __v = t_19; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_21 = t_17.f_1.clone();
r_22 = Tstd_Tuple2_5718d8bf { f_0: t_20, f_1: t_21 };
}
x_23 = Arc::new(Vec::<Tstrata_verification_lean_diff_Op>::new());
t_24 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(100u64)) };
t_25 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_26 = r_22.f_0.clone();
t_28 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_verification_lean_diff_with_query_63b756a5_l_27(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_29 = Arc::new(Vec::<Arc<str>>::new());
t_30 = 0u64;
t_31 = (t_26.len() as u64);
'l_L_32: loop {
__nm_tick("strata.verification.lean_diff.with_query_changes");
if ((((t_30) >= (t_31)) as u8)) != 0 {
break 'l_L_32;
} else {
}
{ let __v = (&*(t_28.clone()))(t_26[__nm_ix(t_30)].clone()); __nm_push("strata.verification.lean_diff.with_query_changes", &mut t_29, __v); }
t_30 = (t_30).wrapping_add(1u64);
}
t_33 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C18(t_25, 1u8, t_29)) };
t_34 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_35 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_24, f_2: 1u64, f_3: t_33, f_4: t_34 };
x_36 = { let mut __t = x_23; let __v = t_35; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_37 = r_22.f_1.clone();
t_38 = k_strata_verification_lean_diff_word_3de29cea(t_37);
t_39 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(100u64)) };
t_40 = Big::S(0i64);
t_41 = r_22.f_0.clone();
t_42 = __nm_bofu((((t_41.len() as u64)) as u128));
t_43 = __nm_blt(t_40, t_42);
if (t_43) != 0 {
t_44 = r_22.f_0.clone();
t_45 = Big::S(0i64);
t_46 = __nm_bofu((((t_44.len() as u64)) as u128));
if (((__nm_blt(t_45.clone(), Big::S(0i64))) | (__nm_ble(t_46, t_45.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_query_changes", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_48 = t_44[__nm_ix(((__nm_btos(t_45)) as u64))].clone();
} else {
__nm_fail("strata.verification.lean_diff.with_query_changes", &*(Arc::<str>::from("index out of bounds")));
r_48 = r_47;
}
t_49 = Arc::new(Vec::<Arc<str>>::new());
t_50 = t_38.f_0.clone();
t_51 = __nm_cat(&*(Arc::<str>::from("name=s:")), &*(t_50));
t_52 = { let mut __t = t_49; let __v = t_51; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_53 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C20(r_48, t_52)) };
t_54 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_55 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_39, f_2: 1u64, f_3: t_53, f_4: t_54 };
x_56 = { let mut __t = x_36; let __v = t_55; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_57 = t_38.f_1.clone();
t_58 = k_strata_verification_lean_diff_word_3de29cea(t_57);
t_59 = t_58.f_1.clone();
t_60 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_59, 4u64);
t_61 = Big::S(0i64);
t_62 = t_60.f_0.clone();
t_63 = (1u64).wrapping_add(t_62);
t_64 = __nm_bofu(((t_63) as u128));
t_65 = k_std_array_range_b5e8a0dd_u(t_61, t_64);
t_66 = t_60.f_1.clone();
t_67 = Tstd_Tuple2_47d8a419 { f_0: t_66, f_1: x_56 };
t_68 = t_67;
t_70 = 0u64;
t_71 = (t_65.len() as u64);
'l_L_72: loop {
__nm_tick("strata.verification.lean_diff.with_query_changes");
if ((((t_70) >= (t_71)) as u8)) != 0 {
break 'l_L_72;
} else {
}
t_69 = t_65[__nm_ix(t_70)].clone();
t_73 = t_68.f_0.clone();
t_74 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_73, 5u64);
t_75 = t_74.f_0.clone();
t_76 = (((t_75) == (0u64)) as u8);
if (t_76) != 0 {
t_77 = t_74.f_1.clone();
r_85 = Tstd_Tuple2_6bb4b856 { f_0: Arc::<str>::from("n"), f_1: t_77 };
} else {
t_78 = t_74.f_1.clone();
t_79 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_78, 8u64);
t_80 = t_79.f_0.clone();
t_81 = __nm_bofu(((t_80) as u128));
t_82 = __nm_bdec(t_81);
t_83 = __nm_cat(&*(Arc::<str>::from("i:")), &*(t_82));
t_84 = t_79.f_1.clone();
r_85 = Tstd_Tuple2_6bb4b856 { f_0: t_83, f_1: t_84 };
}
t_86 = t_68.f_1.clone();
t_87 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(100u64)) };
t_88 = Arc::new(Vec::<Tstd_Tuple2_c305c835>::new());
t_89 = t_58.f_0.clone();
t_90 = __nm_cat(&*(Arc::<str>::from("s:")), &*(t_89));
t_91 = Tstd_Tuple2_c305c835 { f_0: 1u64, f_1: t_90 };
t_92 = { let mut __t = t_88; let __v = t_91; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_93 = r_85.f_0.clone();
t_94 = Tstd_Tuple2_c305c835 { f_0: 2u64, f_1: t_93 };
t_95 = { let mut __t = t_92; let __v = t_94; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_96 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C0(t_95)) };
t_97 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_98 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_87, f_2: 1u64, f_3: t_96, f_4: t_97 };
x_99 = { let mut __t = t_86; let __v = t_98; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_100 = r_85.f_1.clone();
t_68 = Tstd_Tuple2_47d8a419 { f_0: t_100, f_1: x_99 };
t_70 = (t_70).wrapping_add(1u64);
}
t_101 = t_68.f_0.clone();
t_102 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_101, 2u64);
t_103 = t_102.f_0.clone();
t_104 = (((t_103) == (0u64)) as u8);
if (t_104) != 0 {
t_105 = t_102.f_1.clone();
t_106 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_105, 8u64);
t_107 = t_68.f_1.clone();
t_108 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(100u64)) };
t_109 = t_106.f_0.clone();
t_110 = (1u64).wrapping_add(t_109);
t_111 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_112 = Arc::new(Vec::<Tstd_Tuple2_c305c835>::new());
t_113 = Tstd_Tuple2_c305c835 { f_0: 2u64, f_1: Arc::<str>::from("i:3") };
t_114 = { let mut __t = t_112; let __v = t_113; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_115 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C2(t_110, t_111, t_114)) };
t_116 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_117 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_108, f_2: 1u64, f_3: t_115, f_4: t_116 };
x_118 = { let mut __t = t_107; let __v = t_117; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_119 = t_106.f_1.clone();
r_122 = Tstd_Tuple2_47d8a419 { f_0: t_119, f_1: x_118 };
} else {
t_120 = t_102.f_1.clone();
t_121 = t_68.f_1.clone();
r_122 = Tstd_Tuple2_47d8a419 { f_0: t_120, f_1: t_121 };
}
t_123 = r_122.f_1.clone();
t_124 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(100u64)) };
t_125 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_126 = r_22.f_0.clone();
t_128 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_verification_lean_diff_with_query_63b756a5_l_127(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_129 = Arc::new(Vec::<Arc<str>>::new());
t_130 = 0u64;
t_131 = (t_126.len() as u64);
'l_L_132: loop {
__nm_tick("strata.verification.lean_diff.with_query_changes");
if ((((t_130) >= (t_131)) as u8)) != 0 {
break 'l_L_132;
} else {
}
{ let __v = (&*(t_128.clone()))(t_126[__nm_ix(t_130)].clone()); __nm_push("strata.verification.lean_diff.with_query_changes", &mut t_129, __v); }
t_130 = (t_130).wrapping_add(1u64);
}
t_133 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C18(t_125, 1u8, t_129)) };
t_134 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_135 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_124, f_2: 1u64, f_3: t_133, f_4: t_134 };
x_136 = { let mut __t = t_123; let __v = t_135; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_138 = { (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_verification_lean_diff_with_query_63b756a5_l_137(_a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_139 = r_22.f_0.clone();
t_140 = k_std_array_any_2cbde623_u(t_138, t_139);
if (t_140) != 0 {
t_141 = t_58.f_0.clone();
t_142 = __nm_cat(&*(Arc::<str>::from("name=s:")), &*(t_141));
t_143 = r_122.f_0.clone();
r_160 = Tstd_Tuple3_544b0e92 { f_0: Arc::<str>::from("q_pair"), f_1: t_142, f_2: t_143 };
} else {
t_145 = { (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_verification_lean_diff_with_query_63b756a5_l_144(_a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_146 = r_22.f_0.clone();
t_147 = k_std_array_any_2cbde623_u(t_145, t_146);
if (t_147) != 0 {
t_148 = r_122.f_0.clone();
t_149 = k_strata_verification_lean_diff_word_3de29cea(t_148);
t_150 = t_58.f_0.clone();
t_151 = __nm_cat(&*(Arc::<str>::from("names=l:s:")), &*(t_150));
t_152 = __nm_cat(&*(t_151), &*(Arc::<str>::from(",s:")));
t_153 = t_149.f_0.clone();
t_154 = __nm_cat(&*(t_152), &*(t_153));
t_155 = t_149.f_1.clone();
r_159 = Tstd_Tuple3_544b0e92 { f_0: Arc::<str>::from("q_in_pair"), f_1: t_154, f_2: t_155 };
} else {
t_156 = t_58.f_0.clone();
t_157 = __nm_cat(&*(Arc::<str>::from("names=l:s:")), &*(t_156));
t_158 = r_122.f_0.clone();
r_159 = Tstd_Tuple3_544b0e92 { f_0: Arc::<str>::from("q_in_pair_desc"), f_1: t_157, f_2: t_158 };
}
r_160 = r_159;
}
t_161 = r_160.f_2.clone();
t_162 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_161, 3u64);
t_163 = Big::S(0i64);
t_164 = t_162.f_0.clone();
t_165 = (2u64).wrapping_add(t_164);
t_166 = __nm_bofu(((t_165) as u128));
t_167 = k_std_array_range_b5e8a0dd_u(t_163, t_166);
t_168 = t_162.f_1.clone();
t_169 = Tstd_Tuple2_47d8a419 { f_0: t_168, f_1: x_136 };
t_170 = t_169;
t_172 = 0u64;
t_173 = (t_167.len() as u64);
'l_L_174: loop {
__nm_tick("strata.verification.lean_diff.with_query_changes");
if ((((t_172) >= (t_173)) as u8)) != 0 {
break 'l_L_174;
} else {
}
t_171 = t_167[__nm_ix(t_172)].clone();
t_175 = t_170.f_0.clone();
t_176 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_175, 3u64);
t_177 = Big::S(0i64);
t_178 = __nm_blt(t_177, t_171);
if (t_178) != 0 {
t_179 = Arc::new(Vec::<Arc<str>>::new());
t_180 = r_160.f_1.clone();
t_181 = { let mut __t = t_179; let __v = t_180; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_182 = t_176.f_0.clone();
t_183 = (1u64).wrapping_add(t_182);
t_184 = __nm_bofu(((t_183) as u128));
t_185 = __nm_bdec(t_184);
t_186 = __nm_cat(&*(Arc::<str>::from("page=")), &*(t_185));
t_187 = { let mut __t = t_181; let __v = t_186; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
r_196 = { let mut __t = t_187; let __v = Arc::<str>::from("cursor=next"); __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
} else {
t_188 = Arc::new(Vec::<Arc<str>>::new());
t_189 = r_160.f_1.clone();
t_190 = { let mut __t = t_188; let __v = t_189; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_191 = t_176.f_0.clone();
t_192 = (1u64).wrapping_add(t_191);
t_193 = __nm_bofu(((t_192) as u128));
t_194 = __nm_bdec(t_193);
t_195 = __nm_cat(&*(Arc::<str>::from("page=")), &*(t_194));
r_196 = { let mut __t = t_190; let __v = t_195; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
}
x_197 = r_196;
t_198 = t_170.f_1.clone();
t_199 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(100u64)) };
t_200 = r_160.f_0.clone();
t_201 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C20(t_200, x_197)) };
t_202 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_203 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_199, f_2: 1u64, f_3: t_201, f_4: t_202 };
x_204 = { let mut __t = t_198; let __v = t_203; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_205 = t_176.f_1.clone();
t_170 = Tstd_Tuple2_47d8a419 { f_0: t_205, f_1: x_204 };
t_172 = (t_172).wrapping_add(1u64);
}
t_206 = t_170.f_1.clone();
t_207 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(100u64)) };
t_208 = r_160.f_0.clone();
t_209 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C31(t_208)) };
t_210 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_211 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_207, f_2: 1u64, f_3: t_209, f_4: t_210 };
x_212 = { let mut __t = t_206; let __v = t_211; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
x_213 = __nm_bofu((((a0.len() as u64)) as u128));
t_214 = Big::S(2i64);
if (__nm_beq(t_214.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.verification.lean_diff.with_query_changes", &*(Arc::<str>::from("division by zero")));
} else {
}
x_215 = __nm_bediv(x_213, t_214);
t_216 = t_170.f_0.clone();
t_217 = Big::S(1i64);
t_218 = __nm_badd(x_215.clone(), t_217);
if (((__nm_blt(t_218.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_218.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_query_changes", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_219 = ((__nm_btos(t_218)) as u64);
t_220 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_216, t_219);
t_221 = t_220.f_0.clone();
t_222 = __nm_bofu(((t_221) as u128));
x_223 = __nm_badd(x_215, t_222);
t_224 = Big::S(0i64);
t_225 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_224.clone(), Big::S(0i64))) | (((__nm_blt(x_223.clone(), Big::S(0i64))) | (((__nm_blt(t_225.clone(), t_224.clone())) | (__nm_blt(__nm_bsub(t_225.clone(), t_224.clone()), x_223.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.with_query_changes", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_226 = __nm_arr_slice("strata.verification.lean_diff.with_query_changes", a0.clone(), ((__nm_btos(t_224)) as u64), ((__nm_btos(x_223.clone())) as u64));
t_227 = k_std_array_concat_f8f7cdcc_u(t_226, x_212);
t_228 = __nm_bofu((((a0.len() as u64)) as u128));
t_229 = __nm_bsub(t_228, x_223.clone());
t_230 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(x_223.clone(), Big::S(0i64))) | (((__nm_blt(t_229.clone(), Big::S(0i64))) | (((__nm_blt(t_230.clone(), x_223.clone())) | (__nm_blt(__nm_bsub(t_230.clone(), x_223.clone()), t_229.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.with_query_changes", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_231 = __nm_arr_slice("strata.verification.lean_diff.with_query_changes", a0, ((__nm_btos(x_223)) as u64), ((__nm_btos(t_229)) as u64));
r_232 = k_std_array_concat_f8f7cdcc_u(t_227, t_231);
}
return r_232;
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_l_127(mut a0: Arc<str>) -> Arc<str> {
return __nm_cat(&*(Arc::<str>::from("define-query ")), &*(a0));
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_l_137(mut a0: Arc<str>) -> u8 {
return __nm_seq(&*(a0), &*(Arc::<str>::from("q_pair")));
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_l_144(mut a0: Arc<str>) -> u8 {
return __nm_seq(&*(a0), &*(Arc::<str>::from("q_in_pair")));
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_l_27(mut a0: Arc<str>) -> Arc<str> {
return __nm_cat(&*(Arc::<str>::from("remove-query ")), &*(a0));
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u(mut a0: u64, mut a1: Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>> {
let mut t_0: u64 = 0u64;
let mut x_1: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_2: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_7: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_8: u64 = 0u64;
let mut t_9: u8 = 0u8;
let mut t_10: u8 = 0u8;
let mut t_11: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_12: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_13: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_14: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_15: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_16: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_19: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_20: Tstd_Tuple2_5718d8bf = Tstd_Tuple2_5718d8bf::__nm_zero();
let mut x_21: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_22: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut t_23: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_24: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_26: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_27: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_28: u64 = 0u64;
let mut t_29: u64 = 0u64;
let mut t_31: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_32: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_33: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut x_34: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_35: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_36: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_37: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut t_38: Big = Big::default();
let mut t_39: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_40: Big = Big::default();
let mut t_41: u8 = 0u8;
let mut t_42: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_43: Big = Big::default();
let mut t_44: Big = Big::default();
let mut r_45: Arc<str> = Arc::<str>::from("");
let mut r_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_51: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_52: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_53: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut x_54: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_55: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_56: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_57: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_58: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_59: Big = Big::default();
let mut t_60: u64 = 0u64;
let mut t_61: u64 = 0u64;
let mut t_62: Big = Big::default();
let mut t_63: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_64: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_65: Tstd_Tuple2_47d8a419 = Tstd_Tuple2_47d8a419::__nm_zero();
let mut t_66: Tstd_Tuple2_47d8a419 = Tstd_Tuple2_47d8a419::__nm_zero();
let mut t_67: Big = Big::default();
let mut t_68: u64 = 0u64;
let mut t_69: u64 = 0u64;
let mut t_71: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_72: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_73: u64 = 0u64;
let mut t_74: u8 = 0u8;
let mut t_75: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_76: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_77: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_78: u64 = 0u64;
let mut t_79: Big = Big::default();
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_83: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_84: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_85: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut t_86: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_90: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_91: Arc<str> = Arc::<str>::from("");
let mut t_92: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_93: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_94: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_95: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_96: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut x_97: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_98: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_99: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_100: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_101: u64 = 0u64;
let mut t_102: u8 = 0u8;
let mut t_103: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_104: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_105: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_106: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut t_107: u64 = 0u64;
let mut t_108: u64 = 0u64;
let mut t_109: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_110: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_111: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_112: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_113: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_114: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_115: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut x_116: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_117: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_118: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_119: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut r_120: Tstd_Tuple2_47d8a419 = Tstd_Tuple2_47d8a419::__nm_zero();
let mut t_121: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_122: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut t_123: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_124: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_126: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_127: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_128: u64 = 0u64;
let mut t_129: u64 = 0u64;
let mut t_131: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_132: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_133: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut x_134: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_136: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_137: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_138: u8 = 0u8;
let mut t_139: Arc<str> = Arc::<str>::from("");
let mut t_140: Arc<str> = Arc::<str>::from("");
let mut t_141: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_143: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_144: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_145: u8 = 0u8;
let mut t_146: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_147: Tstd_Tuple2_6bb4b856 = Tstd_Tuple2_6bb4b856::__nm_zero();
let mut t_148: Arc<str> = Arc::<str>::from("");
let mut t_149: Arc<str> = Arc::<str>::from("");
let mut t_150: Arc<str> = Arc::<str>::from("");
let mut t_151: Arc<str> = Arc::<str>::from("");
let mut t_152: Arc<str> = Arc::<str>::from("");
let mut t_153: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_154: Arc<str> = Arc::<str>::from("");
let mut t_155: Arc<str> = Arc::<str>::from("");
let mut t_156: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_157: Tstd_Tuple3_544b0e92 = Tstd_Tuple3_544b0e92::__nm_zero();
let mut r_158: Tstd_Tuple3_544b0e92 = Tstd_Tuple3_544b0e92::__nm_zero();
let mut t_159: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_160: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_161: Big = Big::default();
let mut t_162: u64 = 0u64;
let mut t_163: u64 = 0u64;
let mut t_164: Big = Big::default();
let mut t_165: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_166: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_167: Tstd_Tuple2_47d8a419 = Tstd_Tuple2_47d8a419::__nm_zero();
let mut t_168: Tstd_Tuple2_47d8a419 = Tstd_Tuple2_47d8a419::__nm_zero();
let mut t_169: Big = Big::default();
let mut t_170: u64 = 0u64;
let mut t_171: u64 = 0u64;
let mut t_173: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_174: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_175: Big = Big::default();
let mut t_176: u8 = 0u8;
let mut t_177: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_178: Arc<str> = Arc::<str>::from("");
let mut t_179: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_180: u64 = 0u64;
let mut t_181: u64 = 0u64;
let mut t_182: Big = Big::default();
let mut t_183: Arc<str> = Arc::<str>::from("");
let mut t_184: Arc<str> = Arc::<str>::from("");
let mut t_185: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_186: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_187: Arc<str> = Arc::<str>::from("");
let mut t_188: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_189: u64 = 0u64;
let mut t_190: u64 = 0u64;
let mut t_191: Big = Big::default();
let mut t_192: Arc<str> = Arc::<str>::from("");
let mut t_193: Arc<str> = Arc::<str>::from("");
let mut r_194: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_195: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_196: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_197: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut t_198: Arc<str> = Arc::<str>::from("");
let mut t_199: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_200: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_201: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut x_202: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_203: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_204: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_205: Tstrata_verification_lean_diff_Caller = Tstrata_verification_lean_diff_Caller::__nm_zero();
let mut t_206: Arc<str> = Arc::<str>::from("");
let mut t_207: Tstrata_verification_lean_diff_OpKind = Tstrata_verification_lean_diff_OpKind::__nm_zero();
let mut t_208: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_209: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut x_210: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut x_211: Big = Big::default();
let mut t_212: Big = Big::default();
let mut x_213: Big = Big::default();
let mut t_214: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_215: Big = Big::default();
let mut t_216: Big = Big::default();
let mut t_217: u64 = 0u64;
let mut t_218: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_219: u64 = 0u64;
let mut t_220: Big = Big::default();
let mut x_221: Big = Big::default();
let mut t_222: Big = Big::default();
let mut t_223: Big = Big::default();
let mut t_224: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_225: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_226: Big = Big::default();
let mut t_227: Big = Big::default();
let mut t_228: Big = Big::default();
let mut t_229: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut r_230: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
t_0 = ((a0) ^ (8175552240897975398u64));
x_1 = Tstrata_verification_lean_diff_Lcg { f_0: t_0 };
t_2 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(x_1, 3u64);
t_3 = t_2.f_0.clone();
t_4 = (((t_3) == (0u64)) as u8);
t_5 = ((t_4) ^ (1u8));
if (t_5) != 0 {
r_230 = a1;
} else {
t_6 = t_2.f_1.clone();
t_7 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_6, 3u64);
t_8 = t_7.f_0.clone();
t_9 = (((t_8) == (0u64)) as u8);
t_10 = ((t_9) ^ (1u8));
if (t_10) != 0 {
t_11 = k_strata_verification_lean_diff_PAIR_QUERI_5b8554fc(0u8);
t_12 = t_7.f_1.clone();
r_20 = Tstd_Tuple2_5718d8bf { f_0: t_11, f_1: t_12 };
} else {
t_13 = t_7.f_1.clone();
t_14 = k_strata_verification_lean_diff_PAIR_QUERI_5b8554fc(0u8);
t_15 = k_strata_verification_lean_diff_Lcg_pick_01f2e795_u(t_13, t_14);
t_16 = Arc::new(Vec::<Arc<str>>::new());
t_17 = t_15.f_0.clone();
t_18 = { let mut __t = t_16; let __v = t_17; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_19 = t_15.f_1.clone();
r_20 = Tstd_Tuple2_5718d8bf { f_0: t_18, f_1: t_19 };
}
x_21 = Arc::new(Vec::<Tstrata_verification_lean_diff_Op>::new());
t_22 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(100u64)) };
t_23 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_24 = r_20.f_0.clone();
t_26 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_verification_lean_diff_with_query_63b756a5_u_l_25(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_27 = Arc::new(Vec::<Arc<str>>::new());
t_28 = 0u64;
t_29 = (t_24.len() as u64);
'l_L_30: loop {
__nm_tick("strata.verification.lean_diff.with_query_changes");
if ((((t_28) >= (t_29)) as u8)) != 0 {
break 'l_L_30;
} else {
}
{ let __v = (&*(t_26.clone()))(t_24[__nm_ix(t_28)].clone()); __nm_push("strata.verification.lean_diff.with_query_changes", &mut t_27, __v); }
t_28 = (t_28).wrapping_add(1u64);
}
t_31 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C18(t_23, 1u8, t_27)) };
t_32 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_33 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_22, f_2: 1u64, f_3: t_31, f_4: t_32 };
x_34 = { let mut __t = x_21; let __v = t_33; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_35 = r_20.f_1.clone();
t_36 = k_strata_verification_lean_diff_word_3de29cea(t_35);
t_37 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(100u64)) };
t_38 = Big::S(0i64);
t_39 = r_20.f_0.clone();
t_40 = __nm_bofu((((t_39.len() as u64)) as u128));
t_41 = __nm_blt(t_38, t_40);
if (t_41) != 0 {
t_42 = r_20.f_0.clone();
t_43 = Big::S(0i64);
t_44 = __nm_bofu((((t_42.len() as u64)) as u128));
if (((__nm_blt(t_43.clone(), Big::S(0i64))) | (__nm_ble(t_44, t_43.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_query_changes", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_46 = t_42[__nm_ix(((__nm_btos(t_43)) as u64))].clone();
} else {
__nm_fail("strata.verification.lean_diff.with_query_changes", &*(Arc::<str>::from("index out of bounds")));
r_46 = r_45;
}
t_47 = Arc::new(Vec::<Arc<str>>::new());
t_48 = t_36.f_0.clone();
t_49 = __nm_cat(&*(Arc::<str>::from("name=s:")), &*(t_48));
t_50 = { let mut __t = t_47; let __v = t_49; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_51 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C20(r_46, t_50)) };
t_52 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_53 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_37, f_2: 1u64, f_3: t_51, f_4: t_52 };
x_54 = { let mut __t = x_34; let __v = t_53; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_55 = t_36.f_1.clone();
t_56 = k_strata_verification_lean_diff_word_3de29cea(t_55);
t_57 = t_56.f_1.clone();
t_58 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_57, 4u64);
t_59 = Big::S(0i64);
t_60 = t_58.f_0.clone();
t_61 = (1u64).wrapping_add(t_60);
t_62 = __nm_bofu(((t_61) as u128));
t_63 = k_std_array_range_b5e8a0dd_u(t_59, t_62);
t_64 = t_58.f_1.clone();
t_65 = Tstd_Tuple2_47d8a419 { f_0: t_64, f_1: x_54 };
t_66 = t_65;
t_68 = 0u64;
t_69 = (t_63.len() as u64);
'l_L_70: loop {
__nm_tick("strata.verification.lean_diff.with_query_changes");
if ((((t_68) >= (t_69)) as u8)) != 0 {
break 'l_L_70;
} else {
}
t_67 = t_63[__nm_ix(t_68)].clone();
t_71 = t_66.f_0.clone();
t_72 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_71, 5u64);
t_73 = t_72.f_0.clone();
t_74 = (((t_73) == (0u64)) as u8);
if (t_74) != 0 {
t_75 = t_72.f_1.clone();
r_83 = Tstd_Tuple2_6bb4b856 { f_0: Arc::<str>::from("n"), f_1: t_75 };
} else {
t_76 = t_72.f_1.clone();
t_77 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_76, 8u64);
t_78 = t_77.f_0.clone();
t_79 = __nm_bofu(((t_78) as u128));
t_80 = __nm_bdec(t_79);
t_81 = __nm_cat(&*(Arc::<str>::from("i:")), &*(t_80));
t_82 = t_77.f_1.clone();
r_83 = Tstd_Tuple2_6bb4b856 { f_0: t_81, f_1: t_82 };
}
t_84 = t_66.f_1.clone();
t_85 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(100u64)) };
t_86 = Arc::new(Vec::<Tstd_Tuple2_c305c835>::new());
t_87 = t_56.f_0.clone();
t_88 = __nm_cat(&*(Arc::<str>::from("s:")), &*(t_87));
t_89 = Tstd_Tuple2_c305c835 { f_0: 1u64, f_1: t_88 };
t_90 = { let mut __t = t_86; let __v = t_89; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_91 = r_83.f_0.clone();
t_92 = Tstd_Tuple2_c305c835 { f_0: 2u64, f_1: t_91 };
t_93 = { let mut __t = t_90; let __v = t_92; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_94 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C0(t_93)) };
t_95 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_96 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_85, f_2: 1u64, f_3: t_94, f_4: t_95 };
x_97 = { let mut __t = t_84; let __v = t_96; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_98 = r_83.f_1.clone();
t_66 = Tstd_Tuple2_47d8a419 { f_0: t_98, f_1: x_97 };
t_68 = (t_68).wrapping_add(1u64);
}
t_99 = t_66.f_0.clone();
t_100 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_99, 2u64);
t_101 = t_100.f_0.clone();
t_102 = (((t_101) == (0u64)) as u8);
if (t_102) != 0 {
t_103 = t_100.f_1.clone();
t_104 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_103, 8u64);
t_105 = t_66.f_1.clone();
t_106 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(100u64)) };
t_107 = t_104.f_0.clone();
t_108 = (1u64).wrapping_add(t_107);
t_109 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_110 = Arc::new(Vec::<Tstd_Tuple2_c305c835>::new());
t_111 = Tstd_Tuple2_c305c835 { f_0: 2u64, f_1: Arc::<str>::from("i:3") };
t_112 = { let mut __t = t_110; let __v = t_111; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_113 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C2(t_108, t_109, t_112)) };
t_114 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_115 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_106, f_2: 1u64, f_3: t_113, f_4: t_114 };
x_116 = { let mut __t = t_105; let __v = t_115; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_117 = t_104.f_1.clone();
r_120 = Tstd_Tuple2_47d8a419 { f_0: t_117, f_1: x_116 };
} else {
t_118 = t_100.f_1.clone();
t_119 = t_66.f_1.clone();
r_120 = Tstd_Tuple2_47d8a419 { f_0: t_118, f_1: t_119 };
}
t_121 = r_120.f_1.clone();
t_122 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(100u64)) };
t_123 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_124 = r_20.f_0.clone();
t_126 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_verification_lean_diff_with_query_63b756a5_u_l_125(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_127 = Arc::new(Vec::<Arc<str>>::new());
t_128 = 0u64;
t_129 = (t_124.len() as u64);
'l_L_130: loop {
__nm_tick("strata.verification.lean_diff.with_query_changes");
if ((((t_128) >= (t_129)) as u8)) != 0 {
break 'l_L_130;
} else {
}
{ let __v = (&*(t_126.clone()))(t_124[__nm_ix(t_128)].clone()); __nm_push("strata.verification.lean_diff.with_query_changes", &mut t_127, __v); }
t_128 = (t_128).wrapping_add(1u64);
}
t_131 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C18(t_123, 1u8, t_127)) };
t_132 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_133 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_122, f_2: 1u64, f_3: t_131, f_4: t_132 };
x_134 = { let mut __t = t_121; let __v = t_133; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_136 = { (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_verification_lean_diff_with_query_63b756a5_u_l_135(_a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_137 = r_20.f_0.clone();
t_138 = k_std_array_any_2cbde623_u(t_136, t_137);
if (t_138) != 0 {
t_139 = t_56.f_0.clone();
t_140 = __nm_cat(&*(Arc::<str>::from("name=s:")), &*(t_139));
t_141 = r_120.f_0.clone();
r_158 = Tstd_Tuple3_544b0e92 { f_0: Arc::<str>::from("q_pair"), f_1: t_140, f_2: t_141 };
} else {
t_143 = { (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_verification_lean_diff_with_query_63b756a5_u_l_142(_a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_144 = r_20.f_0.clone();
t_145 = k_std_array_any_2cbde623_u(t_143, t_144);
if (t_145) != 0 {
t_146 = r_120.f_0.clone();
t_147 = k_strata_verification_lean_diff_word_3de29cea(t_146);
t_148 = t_56.f_0.clone();
t_149 = __nm_cat(&*(Arc::<str>::from("names=l:s:")), &*(t_148));
t_150 = __nm_cat(&*(t_149), &*(Arc::<str>::from(",s:")));
t_151 = t_147.f_0.clone();
t_152 = __nm_cat(&*(t_150), &*(t_151));
t_153 = t_147.f_1.clone();
r_157 = Tstd_Tuple3_544b0e92 { f_0: Arc::<str>::from("q_in_pair"), f_1: t_152, f_2: t_153 };
} else {
t_154 = t_56.f_0.clone();
t_155 = __nm_cat(&*(Arc::<str>::from("names=l:s:")), &*(t_154));
t_156 = r_120.f_0.clone();
r_157 = Tstd_Tuple3_544b0e92 { f_0: Arc::<str>::from("q_in_pair_desc"), f_1: t_155, f_2: t_156 };
}
r_158 = r_157;
}
t_159 = r_158.f_2.clone();
t_160 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_159, 3u64);
t_161 = Big::S(0i64);
t_162 = t_160.f_0.clone();
t_163 = (2u64).wrapping_add(t_162);
t_164 = __nm_bofu(((t_163) as u128));
t_165 = k_std_array_range_b5e8a0dd_u(t_161, t_164);
t_166 = t_160.f_1.clone();
t_167 = Tstd_Tuple2_47d8a419 { f_0: t_166, f_1: x_134 };
t_168 = t_167;
t_170 = 0u64;
t_171 = (t_165.len() as u64);
'l_L_172: loop {
__nm_tick("strata.verification.lean_diff.with_query_changes");
if ((((t_170) >= (t_171)) as u8)) != 0 {
break 'l_L_172;
} else {
}
t_169 = t_165[__nm_ix(t_170)].clone();
t_173 = t_168.f_0.clone();
t_174 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_173, 3u64);
t_175 = Big::S(0i64);
t_176 = __nm_blt(t_175, t_169);
if (t_176) != 0 {
t_177 = Arc::new(Vec::<Arc<str>>::new());
t_178 = r_158.f_1.clone();
t_179 = { let mut __t = t_177; let __v = t_178; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_180 = t_174.f_0.clone();
t_181 = (1u64).wrapping_add(t_180);
t_182 = __nm_bofu(((t_181) as u128));
t_183 = __nm_bdec(t_182);
t_184 = __nm_cat(&*(Arc::<str>::from("page=")), &*(t_183));
t_185 = { let mut __t = t_179; let __v = t_184; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
r_194 = { let mut __t = t_185; let __v = Arc::<str>::from("cursor=next"); __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
} else {
t_186 = Arc::new(Vec::<Arc<str>>::new());
t_187 = r_158.f_1.clone();
t_188 = { let mut __t = t_186; let __v = t_187; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_189 = t_174.f_0.clone();
t_190 = (1u64).wrapping_add(t_189);
t_191 = __nm_bofu(((t_190) as u128));
t_192 = __nm_bdec(t_191);
t_193 = __nm_cat(&*(Arc::<str>::from("page=")), &*(t_192));
r_194 = { let mut __t = t_188; let __v = t_193; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
}
x_195 = r_194;
t_196 = t_168.f_1.clone();
t_197 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(100u64)) };
t_198 = r_158.f_0.clone();
t_199 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C20(t_198, x_195)) };
t_200 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_201 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_197, f_2: 1u64, f_3: t_199, f_4: t_200 };
x_202 = { let mut __t = t_196; let __v = t_201; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_203 = t_174.f_1.clone();
t_168 = Tstd_Tuple2_47d8a419 { f_0: t_203, f_1: x_202 };
t_170 = (t_170).wrapping_add(1u64);
}
t_204 = t_168.f_1.clone();
t_205 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(100u64)) };
t_206 = r_158.f_0.clone();
t_207 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C31(t_206)) };
t_208 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_209 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_205, f_2: 1u64, f_3: t_207, f_4: t_208 };
x_210 = { let mut __t = t_204; let __v = t_209; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
x_211 = __nm_bofu((((a1.len() as u64)) as u128));
t_212 = Big::S(2i64);
if (__nm_beq(t_212.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.verification.lean_diff.with_query_changes", &*(Arc::<str>::from("division by zero")));
} else {
}
x_213 = __nm_bediv(x_211, t_212);
t_214 = t_168.f_0.clone();
t_215 = Big::S(1i64);
t_216 = __nm_badd(x_213.clone(), t_215);
if (((__nm_blt(t_216.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_216.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_query_changes", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_217 = ((__nm_btos(t_216)) as u64);
t_218 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_214, t_217);
t_219 = t_218.f_0.clone();
t_220 = __nm_bofu(((t_219) as u128));
x_221 = __nm_badd(x_213, t_220);
t_222 = Big::S(0i64);
t_223 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_222.clone(), Big::S(0i64))) | (((__nm_blt(x_221.clone(), Big::S(0i64))) | (((__nm_blt(t_223.clone(), t_222.clone())) | (__nm_blt(__nm_bsub(t_223.clone(), t_222.clone()), x_221.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.with_query_changes", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_224 = __nm_arr_slice("strata.verification.lean_diff.with_query_changes", a1.clone(), ((__nm_btos(t_222)) as u64), ((__nm_btos(x_221.clone())) as u64));
t_225 = k_std_array_concat_f8f7cdcc_u(t_224, x_210);
t_226 = __nm_bofu((((a1.len() as u64)) as u128));
t_227 = __nm_bsub(t_226, x_221.clone());
t_228 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(x_221.clone(), Big::S(0i64))) | (((__nm_blt(t_227.clone(), Big::S(0i64))) | (((__nm_blt(t_228.clone(), x_221.clone())) | (__nm_blt(__nm_bsub(t_228.clone(), x_221.clone()), t_227.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.with_query_changes", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_229 = __nm_arr_slice("strata.verification.lean_diff.with_query_changes", a1, ((__nm_btos(x_221)) as u64), ((__nm_btos(t_227)) as u64));
r_230 = k_std_array_concat_f8f7cdcc_u(t_225, t_229);
}
return r_230;
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_l_125(mut a0: Arc<str>) -> Arc<str> {
return __nm_cat(&*(Arc::<str>::from("define-query ")), &*(a0));
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_l_135(mut a0: Arc<str>) -> u8 {
return __nm_seq(&*(a0), &*(Arc::<str>::from("q_pair")));
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_l_142(mut a0: Arc<str>) -> u8 {
return __nm_seq(&*(a0), &*(Arc::<str>::from("q_in_pair")));
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_l_25(mut a0: Arc<str>) -> Arc<str> {
return __nm_cat(&*(Arc::<str>::from("remove-query ")), &*(a0));
}

pub fn k_strata_verification_lean_diff_with_setti_2e3dd960_u(mut a0: u64, mut a1: Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>> {
let mut t_0: u64 = 0u64;
let mut x_1: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_5: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_6: Big = Big::default();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut x_11: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_12: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_13: u64 = 0u64;
let mut t_14: u8 = 0u8;
let mut x_15: Big = Big::default();
let mut t_16: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: u64 = 0u64;
let mut t_22: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_23: u64 = 0u64;
let mut x_24: Big = Big::default();
let mut t_25: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_26: Tstd_Tuple2_5c82f32a = Tstd_Tuple2_5c82f32a::__nm_zero();
let mut x_27: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_28: Big = Big::default();
let mut t_29: Big = Big::default();
let mut t_30: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_31: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_32: Big = Big::default();
let mut t_33: u64 = 0u64;
let mut t_34: u64 = 0u64;
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut t_38: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut x_39: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut x_40: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_41: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_42: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut r_43: Tstd_Tuple2_47d8a419 = Tstd_Tuple2_47d8a419::__nm_zero();
let mut t_44: Tstd_Map_035f244f = Tstd_Map_035f244f::__nm_zero();
let mut t_45: Tstd_Map_035f244f = Tstd_Map_035f244f::__nm_zero();
let mut x_46: Tstrata_verification_lean_diff_SettingGuess = Tstrata_verification_lean_diff_SettingGuess::__nm_zero();
let mut t_47: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_48: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_49: Big = Big::default();
let mut t_50: u64 = 0u64;
let mut t_51: u64 = 0u64;
let mut t_52: Big = Big::default();
let mut t_53: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_54: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_55: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_56: Tstd_Tuple3_9474a0b9 = Tstd_Tuple3_9474a0b9::__nm_zero();
let mut t_57: Tstd_Tuple3_9474a0b9 = Tstd_Tuple3_9474a0b9::__nm_zero();
let mut t_58: Big = Big::default();
let mut t_59: u64 = 0u64;
let mut t_60: u64 = 0u64;
let mut t_62: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut x_63: Big = Big::default();
let mut t_64: Big = Big::default();
let mut x_65: Big = Big::default();
let mut t_66: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_67: Big = Big::default();
let mut t_68: Big = Big::default();
let mut t_69: Big = Big::default();
let mut t_70: u64 = 0u64;
let mut t_71: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_72: u64 = 0u64;
let mut t_73: Big = Big::default();
let mut x_74: Big = Big::default();
let mut t_75: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_76: Tstd_Tuple2_7557765a = Tstd_Tuple2_7557765a::__nm_zero();
let mut t_77: u64 = 0u64;
let mut t_78: u8 = 0u8;
let mut t_79: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_80: Tstd_Tuple2_152e8e6e = Tstd_Tuple2_152e8e6e::__nm_zero();
let mut t_81: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut t_82: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_83: Tstrata_verification_lean_diff_SettingGuess = Tstrata_verification_lean_diff_SettingGuess::__nm_zero();
let mut t_84: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_85: Tstrata_verification_lean_diff_SettingGuess = Tstrata_verification_lean_diff_SettingGuess::__nm_zero();
let mut t_86: Tstd_Tuple3_b877ac5d = Tstd_Tuple3_b877ac5d::__nm_zero();
let mut t_87: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut t_88: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_89: Tstrata_verification_lean_diff_SettingGuess = Tstrata_verification_lean_diff_SettingGuess::__nm_zero();
let mut r_90: Tstd_Tuple3_b877ac5d = Tstd_Tuple3_b877ac5d::__nm_zero();
let mut t_91: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_92: Tstrata_verification_lean_diff_Op = Tstrata_verification_lean_diff_Op::__nm_zero();
let mut x_93: Arc<Vec<Tstrata_verification_lean_diff_Op>> = Arc::new(Vec::new());
let mut t_94: Tstrata_verification_lean_diff_Lcg = Tstrata_verification_lean_diff_Lcg::__nm_zero();
let mut t_95: Tstrata_verification_lean_diff_SettingGuess = Tstrata_verification_lean_diff_SettingGuess::__nm_zero();
t_0 = ((a0) ^ (8315180330343360371u64));
x_1 = Tstrata_verification_lean_diff_Lcg { f_0: t_0 };
t_2 = Big::S(0i64);
t_3 = Big::S(4i64);
t_4 = k_std_array_range_b5e8a0dd_u(t_2, t_3);
t_5 = x_1;
t_7 = 0u64;
t_8 = (t_4.len() as u64);
'l_L_9: loop {
__nm_tick("strata.verification.lean_diff.with_settings");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_4[__nm_ix(t_7)].clone();
t_10 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_5, 2u64);
t_5 = t_10.f_1.clone();
t_7 = (t_7).wrapping_add(1u64);
}
x_11 = t_5;
t_12 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(x_11, 2u64);
t_13 = t_12.f_0.clone();
t_14 = (((t_13) == (0u64)) as u8);
if (t_14) != 0 {
x_15 = __nm_bofu((((a1.len() as u64)) as u128));
t_16 = t_12.f_1.clone();
t_17 = Big::S(3i64);
if (__nm_beq(t_17.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.verification.lean_diff.with_settings", &*(Arc::<str>::from("division by zero")));
} else {
}
t_18 = __nm_bediv(x_15, t_17);
t_19 = Big::S(1i64);
t_20 = __nm_badd(t_18, t_19);
if (((__nm_blt(t_20.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_20.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_settings", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_21 = ((__nm_btos(t_20)) as u64);
t_22 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_16, t_21);
t_23 = t_22.f_0.clone();
x_24 = __nm_bofu(((t_23) as u128));
t_25 = t_22.f_1.clone();
t_26 = k_strata_verification_lean_diff_setting_te_aecb54c5(t_25);
x_27 = t_26.f_0.clone();
t_28 = Big::S(0i64);
t_29 = __nm_bofu((((x_27.len() as u64)) as u128));
t_30 = k_std_array_range_b5e8a0dd_u(t_28, t_29);
t_31 = a1;
t_33 = 0u64;
t_34 = (t_30.len() as u64);
'l_L_35: loop {
__nm_tick("strata.verification.lean_diff.with_settings");
if ((((t_33) >= (t_34)) as u8)) != 0 {
break 'l_L_35;
} else {
}
t_32 = t_30[__nm_ix(t_33)].clone();
t_36 = __nm_badd(x_24.clone(), t_32.clone());
t_37 = __nm_bofu((((x_27.len() as u64)) as u128));
if (((__nm_blt(t_32.clone(), Big::S(0i64))) | (__nm_ble(t_37, t_32.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_settings", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_38 = x_27[__nm_ix(((__nm_btos(t_32)) as u64))].clone();
x_39 = k_std_array_insert_at_9eeecb22_u(t_31, t_36, t_38);
t_31 = x_39;
t_33 = (t_33).wrapping_add(1u64);
}
x_40 = t_31;
t_41 = t_26.f_1.clone();
r_43 = Tstd_Tuple2_47d8a419 { f_0: t_41, f_1: x_40 };
} else {
t_42 = t_12.f_1.clone();
r_43 = Tstd_Tuple2_47d8a419 { f_0: t_42, f_1: a1 };
}
t_44 = k_std_map_empty_0d60471a();
t_45 = k_std_map_empty_0d60471a();
x_46 = Tstrata_verification_lean_diff_SettingGuess { f_0: t_44, f_1: t_45 };
t_47 = r_43.f_0.clone();
t_48 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_47, 8u64);
t_49 = Big::S(0i64);
t_50 = t_48.f_0.clone();
t_51 = (4u64).wrapping_add(t_50);
t_52 = __nm_bofu(((t_51) as u128));
t_53 = k_std_array_range_b5e8a0dd_u(t_49, t_52);
t_54 = t_48.f_1.clone();
t_55 = r_43.f_1.clone();
t_56 = Tstd_Tuple3_9474a0b9 { f_0: t_54, f_1: x_46, f_2: t_55 };
t_57 = t_56;
t_59 = 0u64;
t_60 = (t_53.len() as u64);
'l_L_61: loop {
__nm_tick("strata.verification.lean_diff.with_settings");
if ((((t_59) >= (t_60)) as u8)) != 0 {
break 'l_L_61;
} else {
}
t_58 = t_53[__nm_ix(t_59)].clone();
t_62 = t_57.f_2.clone();
x_63 = __nm_bofu((((t_62.len() as u64)) as u128));
t_64 = Big::S(3i64);
if (__nm_beq(t_64.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.verification.lean_diff.with_settings", &*(Arc::<str>::from("division by zero")));
} else {
}
x_65 = __nm_bediv(x_63.clone(), t_64);
t_66 = t_57.f_0.clone();
t_67 = __nm_bsub(x_63, x_65.clone());
t_68 = Big::S(1i64);
t_69 = __nm_badd(t_67, t_68);
if (((__nm_blt(t_69.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_69.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_settings", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_70 = ((__nm_btos(t_69)) as u64);
t_71 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_66, t_70);
t_72 = t_71.f_0.clone();
t_73 = __nm_bofu(((t_72) as u128));
x_74 = __nm_badd(x_65, t_73);
t_75 = t_71.f_1.clone();
t_76 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_75, 4u64);
t_77 = t_76.f_0.clone();
t_78 = (((t_77) == (0u64)) as u8);
if (t_78) != 0 {
t_79 = t_76.f_1.clone();
t_80 = k_strata_verification_lean_diff_setting_re_f523a221(t_79);
t_81 = t_80.f_0.clone();
t_82 = t_80.f_1.clone();
t_83 = t_57.f_1.clone();
r_90 = Tstd_Tuple3_b877ac5d { f_0: t_81, f_1: t_82, f_2: t_83 };
} else {
t_84 = t_76.f_1.clone();
t_85 = t_57.f_1.clone();
t_86 = k_strata_verification_lean_diff_setting_wr_067246fb_u(t_84, t_85);
t_87 = t_86.f_0.clone();
t_88 = t_86.f_1.clone();
t_89 = t_86.f_2.clone();
r_90 = Tstd_Tuple3_b877ac5d { f_0: t_87, f_1: t_88, f_2: t_89 };
}
t_91 = t_57.f_2.clone();
t_92 = r_90.f_0.clone();
x_93 = k_std_array_insert_at_9eeecb22_u(t_91, x_74, t_92);
t_94 = r_90.f_1.clone();
t_95 = r_90.f_2.clone();
t_57 = Tstd_Tuple3_9474a0b9 { f_0: t_94, f_1: t_95, f_2: x_93 };
t_59 = (t_59).wrapping_add(1u64);
}
return t_57.f_2.clone();
}

