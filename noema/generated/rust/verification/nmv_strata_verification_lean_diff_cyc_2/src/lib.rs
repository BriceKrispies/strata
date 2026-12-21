#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmv_rt::*;
use nmv_std::*;
use nmv_std_array::*;
use nmv_std_char_cyc::*;
use nmv_std_cmp::*;
use nmv_std_eq::*;
use nmv_std_set::*;
use nmv_std_utf8::*;
use nmv_strata_types_1::*;
use nmv_strata_verification_lean_diff_cyc_1::*;

#[derive(Clone)]
pub struct Tstd_Tuple3_544b0e92 {
pub f_0: Arc<String>,
pub f_1: Arc<String>,
pub f_2: Tstrata_verification_lean_diff_Lcg,
}

impl Tstd_Tuple3_544b0e92 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple3_544b0e92 { f_0: Arc::new(String::new()), f_1: Arc::new(String::new()), f_2: Tstrata_verification_lean_diff_Lcg { f_0: 0u64 } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple3_8d4b9b2a {
pub f_0: Arc<String>,
pub f_1: Arc<Vec<Arc<String>>>,
pub f_2: Tstrata_verification_lean_diff_Lcg,
}

impl Tstd_Tuple3_8d4b9b2a {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple3_8d4b9b2a { f_0: Arc::new(String::new()), f_1: Arc::new(Vec::new()), f_2: Tstrata_verification_lean_diff_Lcg { f_0: 0u64 } } }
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
pub f_0: Arc<Vec<Arc<String>>>,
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

pub fn k_strata_verification_lean_diff_Caller_tok_21d737e6(mut a0: Tstrata_verification_lean_diff_Caller) -> Arc<String> {
let mut r_2: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_verification_lean_diff_Caller::C0(__f0) => {
let mut v_0: u64;
let mut t_1: Big;
v_0 = __f0;
t_1 = __nm_bofu(((v_0) as u128));
r_2 = __nm_bdec(t_1);
}
__nm_Tstrata_verification_lean_diff_Caller::C1 => {
r_2 = k_strata_verification_lean_diff_Caller_tok_21d737e6_k6c423133();
}
__nm_Tstrata_verification_lean_diff_Caller::C2 => {
r_2 = k_strata_verification_lean_diff_Caller_tok_21d737e6_kd5751768();
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

fn k_strata_verification_lean_diff_Caller_tok_21d737e6_k6c423133__nm_init() -> Arc<String> {
return Arc::new(String::from("system"));
}

pub fn k_strata_verification_lean_diff_Caller_tok_21d737e6_k6c423133() -> Arc<String> { __nm_konst(17448962376606332273u64, "k_strata_verification_lean_diff_Caller_tok_21d737e6_k6c423133", k_strata_verification_lean_diff_Caller_tok_21d737e6_k6c423133__nm_init) }

fn k_strata_verification_lean_diff_Caller_tok_21d737e6_kd5751768__nm_init() -> Arc<String> {
return Arc::new(String::from("anon"));
}

pub fn k_strata_verification_lean_diff_Caller_tok_21d737e6_kd5751768() -> Arc<String> { __nm_konst(17044000524130422112u64, "k_strata_verification_lean_diff_Caller_tok_21d737e6_kd5751768", k_strata_verification_lean_diff_Caller_tok_21d737e6_kd5751768__nm_init) }

pub fn k_strata_verification_lean_diff_Lcg_pick_878a840c_u(mut a0: Tstrata_verification_lean_diff_Lcg, mut a1: Arc<Vec<i64>>) -> Tstd_Tuple2_96f9e85c {
let mut t_0: Big;
let mut t_1: u64;
let mut x_2: Tstd_Tuple2_7557765a;
let mut x_3: u64;
let mut x_4: Tstrata_verification_lean_diff_Lcg;
let mut x_5: Big;
let mut t_6: Big;
let mut t_7: i64;
t_0 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_0.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.Lcg.pick", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_1 = ((__nm_btos(t_0)) as u64);
x_2 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(a0, t_1);
x_3 = x_2.f_0;
x_4 = x_2.f_1;
x_5 = __nm_bofu(((x_3) as u128));
t_6 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.Lcg.pick", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = {a1}[__nm_ix(((__nm_btos(x_5)) as u64))].clone();
return Tstd_Tuple2_96f9e85c { f_0: t_7, f_1: x_4 };
}

pub fn k_strata_verification_lean_diff_PAIR_QUERI_5b8554fc(mut a0: u8) -> Arc<Vec<Arc<String>>> {
return k_strata_verification_lean_diff_PAIR_QUERI_5b8554fc_k2331f4db();
}

fn k_strata_verification_lean_diff_PAIR_QUERI_5b8554fc_k2331f4db__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_2: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("q_pair")); __nm_push("strata.verification.lean_diff.PAIR_QUERIES", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("q_in_pair")); __nm_push("strata.verification.lean_diff.PAIR_QUERIES", &mut __t, __v); __t };
return { let mut __t = t_2; let __v = Arc::new(String::from("q_in_pair_desc")); __nm_push("strata.verification.lean_diff.PAIR_QUERIES", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_diff_PAIR_QUERI_5b8554fc_k2331f4db() -> Arc<Vec<Arc<String>>> { __nm_konst(3739977836449548673u64, "k_strata_verification_lean_diff_PAIR_QUERI_5b8554fc_k2331f4db", k_strata_verification_lean_diff_PAIR_QUERI_5b8554fc_k2331f4db__nm_init) }

pub fn k_strata_verification_lean_diff_aggregate__828bafd3(mut a0: Tstrata_verification_lean_diff_Lcg) -> Tstd_Tuple2_152e8e6e {
let mut t_0: Tstd_Tuple2_7557765a;
let mut t_1: u8;
let mut r_8: u64;
let mut x_9: u64;
let mut t_10: u64;
let mut t_11: Tstd_Tuple2_3af57891;
let mut t_12: Tstd_Tuple2_7557765a;
let mut t_13: u8;
let mut r_26: Arc<String>;
let mut x_27: Arc<String>;
let mut t_28: u8;
let mut r_57: Arc<String>;
let mut x_58: Arc<String>;
let mut t_59: Tstd_Tuple2_7557765a;
let mut t_60: u8;
let mut r_67: Arc<Vec<Arc<String>>>;
let mut x_68: Arc<Vec<Arc<String>>>;
let mut t_69: Tstrata_verification_lean_diff_OpKind;
let mut t_70: Tstd_Option_dc91a3d8;
let mut t_71: Tstrata_verification_lean_diff_Op;
t_0 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(a0, 12u64);
t_1 = (((t_0.f_0.clone()) == (0u64)) as u8);
if (t_1) != 0 {
r_8 = 3u64;
} else {
let mut t_2: u8;
let mut t_3: u8;
let mut t_4: u8;
let mut t_5: u8;
let mut t_6: u8;
let mut r_7: u64;
t_2 = (((t_0.f_0.clone()) < (1u64)) as u8);
t_3 = ((t_2) ^ (1u8));
t_4 = (((2u64) < (t_0.f_0)) as u8);
t_5 = ((t_4) ^ (1u8));
t_6 = ((t_3) & (t_5));
if (t_6) != 0 {
r_7 = 2u64;
} else {
r_7 = 1u64;
}
r_8 = r_7;
}
x_9 = r_8;
t_10 = k_strata_verification_lean_diff_home_of_1aea1bc5(x_9);
t_11 = k_strata_verification_lean_diff_read_calle_caf3b7f9_u(t_0.f_1, t_10);
t_12 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_11.f_1, 14u64);
t_13 = (((t_12.f_0.clone()) == (0u64)) as u8);
if (t_13) != 0 {
r_26 = k_strata_verification_lean_diff_aggregate__828bafd3_k36030e58();
} else {
let mut t_14: u8;
let mut t_15: u8;
let mut t_16: u8;
let mut t_17: u8;
let mut t_18: u8;
let mut r_25: Arc<String>;
t_14 = (((t_12.f_0.clone()) < (1u64)) as u8);
t_15 = ((t_14) ^ (1u8));
t_16 = (((9u64) < (t_12.f_0.clone())) as u8);
t_17 = ((t_16) ^ (1u8));
t_18 = ((t_15) & (t_17));
if (t_18) != 0 {
r_25 = k_strata_verification_lean_diff_aggregate__828bafd3_ke84c37e2();
} else {
let mut t_19: u8;
let mut r_24: Arc<String>;
t_19 = (((t_12.f_0.clone()) == (10u64)) as u8);
if (t_19) != 0 {
r_24 = k_strata_verification_lean_diff_aggregate__828bafd3_k1b597ef0();
} else {
let mut t_20: u8;
let mut r_23: Arc<String>;
t_20 = (((t_12.f_0.clone()) == (11u64)) as u8);
if (t_20) != 0 {
r_23 = k_strata_verification_lean_diff_aggregate__828bafd3_k57552192();
} else {
let mut t_21: u8;
let mut r_22: Arc<String>;
t_21 = (((t_12.f_0.clone()) == (12u64)) as u8);
if (t_21) != 0 {
r_22 = k_strata_verification_lean_diff_aggregate__828bafd3_ke5be68ce();
} else {
r_22 = k_strata_verification_lean_diff_aggregate__828bafd3_k57552192();
}
r_23 = r_22;
}
r_24 = r_23;
}
r_25 = r_24;
}
r_26 = r_25;
}
x_27 = r_26;
t_28 = (((t_12.f_0.clone()) == (0u64)) as u8);
if (t_28) != 0 {
r_57 = k_strata_verification_lean_diff_aggregate__828bafd3_k7588a25f();
} else {
let mut t_29: u8;
let mut r_56: Arc<String>;
t_29 = (((t_12.f_0.clone()) == (1u64)) as u8);
if (t_29) != 0 {
r_56 = k_strata_verification_lean_diff_aggregate__828bafd3_k36030e58();
} else {
let mut t_30: u8;
let mut t_31: u8;
let mut t_32: u8;
let mut t_33: u8;
let mut t_34: u8;
let mut r_55: Arc<String>;
t_30 = (((t_12.f_0.clone()) < (2u64)) as u8);
t_31 = ((t_30) ^ (1u8));
t_32 = (((3u64) < (t_12.f_0.clone())) as u8);
t_33 = ((t_32) ^ (1u8));
t_34 = ((t_31) & (t_33));
if (t_34) != 0 {
r_55 = k_strata_verification_lean_diff_aggregate__828bafd3_k2e03a41a();
} else {
let mut t_35: u8;
let mut t_36: u8;
let mut t_37: u8;
let mut t_38: u8;
let mut t_39: u8;
let mut r_54: Arc<String>;
t_35 = (((t_12.f_0.clone()) < (4u64)) as u8);
t_36 = ((t_35) ^ (1u8));
t_37 = (((5u64) < (t_12.f_0.clone())) as u8);
t_38 = ((t_37) ^ (1u8));
t_39 = ((t_36) & (t_38));
if (t_39) != 0 {
r_54 = k_strata_verification_lean_diff_aggregate__828bafd3_k040bedd2();
} else {
let mut t_40: u8;
let mut r_53: Arc<String>;
t_40 = (((t_12.f_0.clone()) == (6u64)) as u8);
if (t_40) != 0 {
r_53 = k_strata_verification_lean_diff_aggregate__828bafd3_k56564941();
} else {
let mut t_41: u8;
let mut r_52: Arc<String>;
t_41 = (((t_12.f_0.clone()) == (7u64)) as u8);
if (t_41) != 0 {
r_52 = k_strata_verification_lean_diff_aggregate__828bafd3_k3442c021();
} else {
let mut t_42: u8;
let mut r_51: Arc<String>;
t_42 = (((t_12.f_0.clone()) == (8u64)) as u8);
if (t_42) != 0 {
r_51 = k_strata_verification_lean_diff_aggregate__828bafd3_k414382ef();
} else {
let mut t_43: u8;
let mut r_50: Arc<String>;
t_43 = (((t_12.f_0.clone()) == (9u64)) as u8);
if (t_43) != 0 {
r_50 = k_strata_verification_lean_diff_aggregate__828bafd3_k3c3fb5f9();
} else {
let mut t_44: u8;
let mut r_49: Arc<String>;
t_44 = (((t_12.f_0.clone()) == (10u64)) as u8);
if (t_44) != 0 {
r_49 = k_strata_verification_lean_diff_aggregate__828bafd3_k7588a25f();
} else {
let mut t_45: u8;
let mut r_48: Arc<String>;
t_45 = (((t_12.f_0.clone()) == (11u64)) as u8);
if (t_45) != 0 {
r_48 = k_strata_verification_lean_diff_aggregate__828bafd3_ke5d62947();
} else {
let mut t_46: u8;
let mut r_47: Arc<String>;
t_46 = (((t_12.f_0) == (12u64)) as u8);
if (t_46) != 0 {
r_47 = k_strata_verification_lean_diff_aggregate__828bafd3_kedbade6f();
} else {
r_47 = k_strata_verification_lean_diff_aggregate__828bafd3_k591e562c();
}
r_48 = r_47;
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
r_54 = r_53;
}
r_55 = r_54;
}
r_56 = r_55;
}
r_57 = r_56;
}
x_58 = r_57;
t_59 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_12.f_1, 8u64);
t_60 = (((t_59.f_0.clone()) == (0u64)) as u8);
if (t_60) != 0 {
r_67 = k_strata_verification_lean_diff_aggregate__828bafd3_k232de68a();
} else {
let mut t_61: u8;
let mut r_66: Arc<Vec<Arc<String>>>;
t_61 = (((t_59.f_0.clone()) == (1u64)) as u8);
if (t_61) != 0 {
r_66 = k_strata_verification_lean_diff_aggregate__828bafd3_kcab96b0d();
} else {
let mut t_62: u8;
let mut r_65: Arc<Vec<Arc<String>>>;
t_62 = (((t_59.f_0.clone()) == (2u64)) as u8);
if (t_62) != 0 {
r_65 = k_strata_verification_lean_diff_aggregate__828bafd3_k85a0d374();
} else {
let mut t_63: u8;
let mut r_64: Arc<Vec<Arc<String>>>;
t_63 = (((t_59.f_0) == (3u64)) as u8);
if (t_63) != 0 {
r_64 = k_strata_verification_lean_diff_aggregate__828bafd3_k66cd3ecd();
} else {
r_64 = k_strata_verification_lean_diff_aggregate__828bafd3_k8c1ee6ec();
}
r_65 = r_64;
}
r_66 = r_65;
}
r_67 = r_66;
}
x_68 = r_67;
t_69 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C22(x_27, x_58, x_68)) };
t_70 = k_strata_verification_lean_diff_aggregate__828bafd3_k34ec8f7b();
t_71 = Tstrata_verification_lean_diff_Op { f_0: x_9, f_1: t_11.f_0, f_2: 1u64, f_3: t_69, f_4: t_70 };
return Tstd_Tuple2_152e8e6e { f_0: t_71, f_1: t_59.f_1 };
}

fn k_strata_verification_lean_diff_aggregate__828bafd3_k040bedd2__nm_init() -> Arc<String> {
return Arc::new(String::from("count_by_flag"));
}

pub fn k_strata_verification_lean_diff_aggregate__828bafd3_k040bedd2() -> Arc<String> { __nm_konst(663853224375952305u64, "k_strata_verification_lean_diff_aggregate__828bafd3_k040bedd2", k_strata_verification_lean_diff_aggregate__828bafd3_k040bedd2__nm_init) }

fn k_strata_verification_lean_diff_aggregate__828bafd3_k1b597ef0__nm_init() -> Arc<String> {
return Arc::new(String::from("items_not_elm"));
}

pub fn k_strata_verification_lean_diff_aggregate__828bafd3_k1b597ef0() -> Arc<String> { __nm_konst(17027955382097477432u64, "k_strata_verification_lean_diff_aggregate__828bafd3_k1b597ef0", k_strata_verification_lean_diff_aggregate__828bafd3_k1b597ef0__nm_init) }

fn k_strata_verification_lean_diff_aggregate__828bafd3_k232de68a__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = Arc::new(String::from("tag=s:x")); __nm_push("strata.verification.lean_diff.aggregate_op", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_diff_aggregate__828bafd3_k232de68a() -> Arc<Vec<Arc<String>>> { __nm_konst(4748722632059347685u64, "k_strata_verification_lean_diff_aggregate__828bafd3_k232de68a", k_strata_verification_lean_diff_aggregate__828bafd3_k232de68a__nm_init) }

fn k_strata_verification_lean_diff_aggregate__828bafd3_k2e03a41a__nm_init() -> Arc<String> {
return Arc::new(String::from("bounded_count"));
}

pub fn k_strata_verification_lean_diff_aggregate__828bafd3_k2e03a41a() -> Arc<String> { __nm_konst(10328397062977293875u64, "k_strata_verification_lean_diff_aggregate__828bafd3_k2e03a41a", k_strata_verification_lean_diff_aggregate__828bafd3_k2e03a41a__nm_init) }

fn k_strata_verification_lean_diff_aggregate__828bafd3_k3442c021__nm_init() -> Arc<String> {
return Arc::new(String::from("sum_rank"));
}

pub fn k_strata_verification_lean_diff_aggregate__828bafd3_k3442c021() -> Arc<String> { __nm_konst(5977899054044752565u64, "k_strata_verification_lean_diff_aggregate__828bafd3_k3442c021", k_strata_verification_lean_diff_aggregate__828bafd3_k3442c021__nm_init) }

fn k_strata_verification_lean_diff_aggregate__828bafd3_k34ec8f7b__nm_init() -> Tstd_Option_dc91a3d8 {
return Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
}

pub fn k_strata_verification_lean_diff_aggregate__828bafd3_k34ec8f7b() -> Tstd_Option_dc91a3d8 { __nm_konst(4016632930397327893u64, "k_strata_verification_lean_diff_aggregate__828bafd3_k34ec8f7b", k_strata_verification_lean_diff_aggregate__828bafd3_k34ec8f7b__nm_init) }

fn k_strata_verification_lean_diff_aggregate__828bafd3_k36030e58__nm_init() -> Arc<String> {
return Arc::new(String::from("nope"));
}

pub fn k_strata_verification_lean_diff_aggregate__828bafd3_k36030e58() -> Arc<String> { __nm_konst(68652325672525461u64, "k_strata_verification_lean_diff_aggregate__828bafd3_k36030e58", k_strata_verification_lean_diff_aggregate__828bafd3_k36030e58__nm_init) }

fn k_strata_verification_lean_diff_aggregate__828bafd3_k3c3fb5f9__nm_init() -> Arc<String> {
return Arc::new(String::from("max_rank"));
}

pub fn k_strata_verification_lean_diff_aggregate__828bafd3_k3c3fb5f9() -> Arc<String> { __nm_konst(6408476462065359119u64, "k_strata_verification_lean_diff_aggregate__828bafd3_k3c3fb5f9", k_strata_verification_lean_diff_aggregate__828bafd3_k3c3fb5f9__nm_init) }

fn k_strata_verification_lean_diff_aggregate__828bafd3_k414382ef__nm_init() -> Arc<String> {
return Arc::new(String::from("min_rank"));
}

pub fn k_strata_verification_lean_diff_aggregate__828bafd3_k414382ef() -> Arc<String> { __nm_konst(13144375180360455081u64, "k_strata_verification_lean_diff_aggregate__828bafd3_k414382ef", k_strata_verification_lean_diff_aggregate__828bafd3_k414382ef__nm_init) }

fn k_strata_verification_lean_diff_aggregate__828bafd3_k56564941__nm_init() -> Arc<String> {
return Arc::new(String::from("top_rank"));
}

pub fn k_strata_verification_lean_diff_aggregate__828bafd3_k56564941() -> Arc<String> { __nm_konst(6683603205581933916u64, "k_strata_verification_lean_diff_aggregate__828bafd3_k56564941", k_strata_verification_lean_diff_aggregate__828bafd3_k56564941__nm_init) }

fn k_strata_verification_lean_diff_aggregate__828bafd3_k57552192__nm_init() -> Arc<String> {
return Arc::new(String::from("tickets_open"));
}

pub fn k_strata_verification_lean_diff_aggregate__828bafd3_k57552192() -> Arc<String> { __nm_konst(14392772637137410408u64, "k_strata_verification_lean_diff_aggregate__828bafd3_k57552192", k_strata_verification_lean_diff_aggregate__828bafd3_k57552192__nm_init) }

fn k_strata_verification_lean_diff_aggregate__828bafd3_k591e562c__nm_init() -> Arc<String> {
return Arc::new(String::from("sum_votes"));
}

pub fn k_strata_verification_lean_diff_aggregate__828bafd3_k591e562c() -> Arc<String> { __nm_konst(1590220347362074266u64, "k_strata_verification_lean_diff_aggregate__828bafd3_k591e562c", k_strata_verification_lean_diff_aggregate__828bafd3_k591e562c__nm_init) }

fn k_strata_verification_lean_diff_aggregate__828bafd3_k66cd3ecd__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = Arc::new(String::from("filter.1=s:oak")); __nm_push("strata.verification.lean_diff.aggregate_op", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_diff_aggregate__828bafd3_k66cd3ecd() -> Arc<Vec<Arc<String>>> { __nm_konst(11371890738716171941u64, "k_strata_verification_lean_diff_aggregate__828bafd3_k66cd3ecd", k_strata_verification_lean_diff_aggregate__828bafd3_k66cd3ecd__nm_init) }

fn k_strata_verification_lean_diff_aggregate__828bafd3_k7588a25f__nm_init() -> Arc<String> {
return Arc::new(String::from("count"));
}

pub fn k_strata_verification_lean_diff_aggregate__828bafd3_k7588a25f() -> Arc<String> { __nm_konst(3859235243144815595u64, "k_strata_verification_lean_diff_aggregate__828bafd3_k7588a25f", k_strata_verification_lean_diff_aggregate__828bafd3_k7588a25f__nm_init) }

fn k_strata_verification_lean_diff_aggregate__828bafd3_k85a0d374__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = Arc::new(String::from("filter.3=b:1")); __nm_push("strata.verification.lean_diff.aggregate_op", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_diff_aggregate__828bafd3_k85a0d374() -> Arc<Vec<Arc<String>>> { __nm_konst(3135392541135601926u64, "k_strata_verification_lean_diff_aggregate__828bafd3_k85a0d374", k_strata_verification_lean_diff_aggregate__828bafd3_k85a0d374__nm_init) }

fn k_strata_verification_lean_diff_aggregate__828bafd3_k8c1ee6ec__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_verification_lean_diff_aggregate__828bafd3_k8c1ee6ec() -> Arc<Vec<Arc<String>>> { __nm_konst(447970534668156175u64, "k_strata_verification_lean_diff_aggregate__828bafd3_k8c1ee6ec", k_strata_verification_lean_diff_aggregate__828bafd3_k8c1ee6ec__nm_init) }

fn k_strata_verification_lean_diff_aggregate__828bafd3_kcab96b0d__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = Arc::new(String::from("bogus=i:1")); __nm_push("strata.verification.lean_diff.aggregate_op", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_diff_aggregate__828bafd3_kcab96b0d() -> Arc<Vec<Arc<String>>> { __nm_konst(11855687427126605218u64, "k_strata_verification_lean_diff_aggregate__828bafd3_kcab96b0d", k_strata_verification_lean_diff_aggregate__828bafd3_kcab96b0d__nm_init) }

fn k_strata_verification_lean_diff_aggregate__828bafd3_ke5be68ce__nm_init() -> Arc<String> {
return Arc::new(String::from("parts_ranked"));
}

pub fn k_strata_verification_lean_diff_aggregate__828bafd3_ke5be68ce() -> Arc<String> { __nm_konst(10036715931076165599u64, "k_strata_verification_lean_diff_aggregate__828bafd3_ke5be68ce", k_strata_verification_lean_diff_aggregate__828bafd3_ke5be68ce__nm_init) }

fn k_strata_verification_lean_diff_aggregate__828bafd3_ke5d62947__nm_init() -> Arc<String> {
return Arc::new(String::from("max_note"));
}

pub fn k_strata_verification_lean_diff_aggregate__828bafd3_ke5d62947() -> Arc<String> { __nm_konst(1315887254535478312u64, "k_strata_verification_lean_diff_aggregate__828bafd3_ke5d62947", k_strata_verification_lean_diff_aggregate__828bafd3_ke5d62947__nm_init) }

fn k_strata_verification_lean_diff_aggregate__828bafd3_ke84c37e2__nm_init() -> Arc<String> {
return Arc::new(String::from("items_by_rank"));
}

pub fn k_strata_verification_lean_diff_aggregate__828bafd3_ke84c37e2() -> Arc<String> { __nm_konst(4656177479927081397u64, "k_strata_verification_lean_diff_aggregate__828bafd3_ke84c37e2", k_strata_verification_lean_diff_aggregate__828bafd3_ke84c37e2__nm_init) }

fn k_strata_verification_lean_diff_aggregate__828bafd3_kedbade6f__nm_init() -> Arc<String> {
return Arc::new(String::from("max"));
}

pub fn k_strata_verification_lean_diff_aggregate__828bafd3_kedbade6f() -> Arc<String> { __nm_konst(2654659084722848894u64, "k_strata_verification_lean_diff_aggregate__828bafd3_kedbade6f", k_strata_verification_lean_diff_aggregate__828bafd3_kedbade6f__nm_init) }

pub fn k_strata_verification_lean_diff_case_seed_50d1adf0_u(mut a0: u64, mut a1: Big) -> u64 {
let mut t_0: u64;
let mut t_1: u64;
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), a1.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.case_seed", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_0 = ((__nm_btos(a1)) as u64);
t_1 = (t_0).wrapping_mul(2685821657736338717u64);
return (a0).wrapping_add(t_1);
}

pub fn k_strata_verification_lean_diff_expected_t_cd62cf55(mut a0: Tstd_Option_dc91a3d8) -> Arc<String> {
let mut r_4: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_4 = k_strata_verification_lean_diff_expected_t_cd62cf55_k5f8009a3();
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
let mut v_0: u64;
let mut t_1: Arc<String>;
let mut t_2: Big;
let mut t_3: Arc<String>;
v_0 = __f0;
t_1 = k_strata_verification_lean_diff_expected_t_cd62cf55_ka161552f();
t_2 = __nm_bofu(((v_0) as u128));
t_3 = __nm_bdec(t_2);
r_4 = __nm_cat(t_1, &*{t_3});
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

fn k_strata_verification_lean_diff_expected_t_cd62cf55_k5f8009a3__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_verification_lean_diff_expected_t_cd62cf55_k5f8009a3() -> Arc<String> { __nm_konst(10357792527432545884u64, "k_strata_verification_lean_diff_expected_t_cd62cf55_k5f8009a3", k_strata_verification_lean_diff_expected_t_cd62cf55_k5f8009a3__nm_init) }

fn k_strata_verification_lean_diff_expected_t_cd62cf55_ka161552f__nm_init() -> Arc<String> {
return Arc::new(String::from(" v="));
}

pub fn k_strata_verification_lean_diff_expected_t_cd62cf55_ka161552f() -> Arc<String> { __nm_konst(1118896291708289274u64, "k_strata_verification_lean_diff_expected_t_cd62cf55_ka161552f", k_strata_verification_lean_diff_expected_t_cd62cf55_ka161552f__nm_init) }

pub fn k_strata_verification_lean_diff_fields_tex_75065f6b(mut a0: Arc<Vec<Tstd_Tuple2_c305c835>>) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_3: u64;
let mut t_4: u64;
t_0 = k_strata_verification_lean_diff_fields_tex_75065f6b_kae1197cc();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.verification.lean_diff.fields_text");
let mut t_2: Tstd_Tuple2_c305c835;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Big;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0[__nm_ix(t_3)].clone();
t_6 = k_strata_verification_lean_diff_fields_tex_75065f6b_k638f16a7();
t_7 = __nm_cat(t_1, &*{t_6});
t_8 = __nm_bofu(((t_2.f_0) as u128));
t_9 = __nm_bdec(t_8);
t_10 = __nm_cat(t_7, &*{t_9});
t_11 = k_strata_verification_lean_diff_fields_tex_75065f6b_k42a011c5();
t_12 = __nm_cat(t_10, &*{t_11});
t_1 = __nm_cat(t_12, &*{t_2.f_1});
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

fn k_strata_verification_lean_diff_fields_tex_75065f6b_k42a011c5__nm_init() -> Arc<String> {
return Arc::new(String::from("="));
}

pub fn k_strata_verification_lean_diff_fields_tex_75065f6b_k42a011c5() -> Arc<String> { __nm_konst(14075826614698592759u64, "k_strata_verification_lean_diff_fields_tex_75065f6b_k42a011c5", k_strata_verification_lean_diff_fields_tex_75065f6b_k42a011c5__nm_init) }

fn k_strata_verification_lean_diff_fields_tex_75065f6b_k638f16a7__nm_init() -> Arc<String> {
return Arc::new(String::from(" "));
}

pub fn k_strata_verification_lean_diff_fields_tex_75065f6b_k638f16a7() -> Arc<String> { __nm_konst(5734643929988787432u64, "k_strata_verification_lean_diff_fields_tex_75065f6b_k638f16a7", k_strata_verification_lean_diff_fields_tex_75065f6b_k638f16a7__nm_init) }

fn k_strata_verification_lean_diff_fields_tex_75065f6b_kae1197cc__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_verification_lean_diff_fields_tex_75065f6b_kae1197cc() -> Arc<String> { __nm_konst(5017932344514013121u64, "k_strata_verification_lean_diff_fields_tex_75065f6b_kae1197cc", k_strata_verification_lean_diff_fields_tex_75065f6b_kae1197cc__nm_init) }

pub fn k_strata_verification_lean_diff_generate_r_2e4fd7f1(mut a0: u64) -> Arc<Vec<Tstrata_verification_lean_diff_Op>> {
let mut t_0: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_1: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_2: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_3: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_4: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_5: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
t_0 = k_strata_verification_lean_diff_generate_d38d3f5d(a0);
t_1 = k_strata_verification_lean_diff_with_queri_ed2aa1ac_u(a0, t_0);
t_2 = k_strata_verification_lean_diff_with_setti_2e3dd960_u(a0, t_1);
t_3 = k_strata_verification_lean_diff_with_ledge_dbd5a2f3_u(a0, t_2);
t_4 = k_strata_verification_lean_diff_with_invok_983d01fd_u(a0, t_3);
t_5 = k_strata_verification_lean_diff_with_segme_1f3ea677_u(a0, t_4);
return k_strata_verification_lean_diff_with_trigg_497cfbec_u(a0, t_5);
}

pub fn k_strata_verification_lean_diff_generate_s_366b9318(mut a0: u64) -> Arc<Vec<Tstrata_verification_lean_diff_Op>> {
let mut t_0: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_1: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_2: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
t_0 = k_strata_verification_lean_diff_generate_r_2e4fd7f1(a0);
t_1 = k_strata_verification_lean_diff_with_query_63b756a5_u(a0, t_0);
t_2 = k_strata_verification_lean_diff_with_curso_cd68cd61_u(a0, t_1);
return k_strata_verification_lean_diff_with_mine__92a42215_u(a0, t_2);
}

pub fn k_strata_verification_lean_diff_id_text_eb452c68(mut a0: u64) -> Arc<String> {
let mut t_0: u64;
let mut t_1: u8;
let mut r_3: Arc<String>;
t_0 = k_strata_verification_lean_diff_CURSOR_REC_9cf6d679(0u8);
t_1 = (((a0) == (t_0)) as u8);
if (t_1) != 0 {
r_3 = k_strata_verification_lean_diff_id_text_eb452c68_k7e8f706d();
} else {
let mut t_2: Big;
t_2 = __nm_bofu(((a0) as u128));
r_3 = __nm_bdec(t_2);
}
return r_3;
}

fn k_strata_verification_lean_diff_id_text_eb452c68_k7e8f706d__nm_init() -> Arc<String> {
return Arc::new(String::from("@"));
}

pub fn k_strata_verification_lean_diff_id_text_eb452c68_k7e8f706d() -> Arc<String> { __nm_konst(16852589989953387402u64, "k_strata_verification_lean_diff_id_text_eb452c68_k7e8f706d", k_strata_verification_lean_diff_id_text_eb452c68_k7e8f706d__nm_init) }

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4(mut a0: Arc<String>) -> Tstrata_types_Result_e190b6db {
let mut t_0: Arc<String>;
let mut x_1: Big;
let mut t_2: Big;
let mut t_3: u8;
let mut r_210: Tstrata_types_Result_e190b6db;
t_0 = k_strata_verification_lean_diff_lean_inten_63c335e4_k3c02290c();
x_1 = k_std_str_find_f01bda8b_u(a0.clone(), t_0);
t_2 = Big::S(0i64);
t_3 = __nm_blt(x_1.clone(), t_2);
if (t_3) != 0 {
r_210 = k_strata_verification_lean_diff_lean_inten_63c335e4_k1ee948a1();
} else {
r_210 = k_strata_verification_lean_diff_lean_inten_63c335e4_o0(a0, x_1);
}
return r_210;
}

fn k_strata_verification_lean_diff_lean_inten_63c335e4_k049665ff__nm_init() -> Tstd_Tuple2_df812b3d {
return Tstd_Tuple2_df812b3d { f_0: Arc::new(String::new()), f_1: 1u8 };
}

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4_k049665ff() -> Tstd_Tuple2_df812b3d { __nm_konst(18225097390861479626u64, "k_strata_verification_lean_diff_lean_inten_63c335e4_k049665ff", k_strata_verification_lean_diff_lean_inten_63c335e4_k049665ff__nm_init) }

fn k_strata_verification_lean_diff_lean_inten_63c335e4_k0780f348__nm_init() -> Arc<String> {
return Arc::new(String::from("\""));
}

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4_k0780f348() -> Arc<String> { __nm_konst(13759180362712268854u64, "k_strata_verification_lean_diff_lean_inten_63c335e4_k0780f348", k_strata_verification_lean_diff_lean_inten_63c335e4_k0780f348__nm_init) }

fn k_strata_verification_lean_diff_lean_inten_63c335e4_k1b6a4fa5__nm_init() -> Arc<String> {
return Arc::new(String::from("def "));
}

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4_k1b6a4fa5() -> Arc<String> { __nm_konst(15905513992847459678u64, "k_strata_verification_lean_diff_lean_inten_63c335e4_k1b6a4fa5", k_strata_verification_lean_diff_lean_inten_63c335e4_k1b6a4fa5__nm_init) }

fn k_strata_verification_lean_diff_lean_inten_63c335e4_k1ede2448__nm_init() -> Tstrata_types_Result_e190b6db {
return Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(Arc::new(String::from("parseOp has no `match rest with`")))) };
}

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4_k1ede2448() -> Tstrata_types_Result_e190b6db { __nm_konst(13651645972593668930u64, "k_strata_verification_lean_diff_lean_inten_63c335e4_k1ede2448", k_strata_verification_lean_diff_lean_inten_63c335e4_k1ede2448__nm_init) }

fn k_strata_verification_lean_diff_lean_inten_63c335e4_k1ee948a1__nm_init() -> Tstrata_types_Result_e190b6db {
return Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(Arc::new(String::from("Main.lean has no parseOp")))) };
}

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4_k1ee948a1() -> Tstrata_types_Result_e190b6db { __nm_konst(4936268896277700726u64, "k_strata_verification_lean_diff_lean_inten_63c335e4_k1ee948a1", k_strata_verification_lean_diff_lean_inten_63c335e4_k1ee948a1__nm_init) }

fn k_strata_verification_lean_diff_lean_inten_63c335e4_k3c02290c__nm_init() -> Arc<String> {
return Arc::new(String::from("def parseOp"));
}

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4_k3c02290c() -> Arc<String> { __nm_konst(13899971161881291482u64, "k_strata_verification_lean_diff_lean_inten_63c335e4_k3c02290c", k_strata_verification_lean_diff_lean_inten_63c335e4_k3c02290c__nm_init) }

fn k_strata_verification_lean_diff_lean_inten_63c335e4_k47de93be__nm_init() -> Arc<String> {
return Arc::new(String::from("cannot read the intent of this parseOp arm: "));
}

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4_k47de93be() -> Arc<String> { __nm_konst(9584867587441009453u64, "k_strata_verification_lean_diff_lean_inten_63c335e4_k47de93be", k_strata_verification_lean_diff_lean_inten_63c335e4_k47de93be__nm_init) }

fn k_strata_verification_lean_diff_lean_inten_63c335e4_k4f0e1c4c__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4_k4f0e1c4c() -> Tstd_Option_28373926 { __nm_konst(8143162289262736249u64, "k_strata_verification_lean_diff_lean_inten_63c335e4_k4f0e1c4c", k_strata_verification_lean_diff_lean_inten_63c335e4_k4f0e1c4c__nm_init) }

fn k_strata_verification_lean_diff_lean_inten_63c335e4_k5d47acdc__nm_init() -> Arc<String> {
return Arc::new(String::from("_"));
}

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4_k5d47acdc() -> Arc<String> { __nm_konst(8835114682976821146u64, "k_strata_verification_lean_diff_lean_inten_63c335e4_k5d47acdc", k_strata_verification_lean_diff_lean_inten_63c335e4_k5d47acdc__nm_init) }

fn k_strata_verification_lean_diff_lean_inten_63c335e4_k70b7f7cd__nm_init() -> Tstd_Tuple2_c0727e14 {
let mut t_0: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
return Tstd_Tuple2_c0727e14 { f_0: t_0, f_1: Arc::new(String::new()) };
}

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4_k70b7f7cd() -> Tstd_Tuple2_c0727e14 { __nm_konst(1831389533662502317u64, "k_strata_verification_lean_diff_lean_inten_63c335e4_k70b7f7cd", k_strata_verification_lean_diff_lean_inten_63c335e4_k70b7f7cd__nm_init) }

fn k_strata_verification_lean_diff_lean_inten_63c335e4_k72deb7e7__nm_init() -> Tstd_Tuple3_d1261013 {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Tstd_Option_ac72a09a;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
return Tstd_Tuple3_d1261013 { f_0: t_0, f_1: 0u8, f_2: t_1 };
}

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4_k72deb7e7() -> Tstd_Tuple3_d1261013 { __nm_konst(2740733627255500110u64, "k_strata_verification_lean_diff_lean_inten_63c335e4_k72deb7e7", k_strata_verification_lean_diff_lean_inten_63c335e4_k72deb7e7__nm_init) }

fn k_strata_verification_lean_diff_lean_inten_63c335e4_k80e26533__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4_k80e26533() -> Tstd_Option_ac72a09a { __nm_konst(12077597469765918698u64, "k_strata_verification_lean_diff_lean_inten_63c335e4_k80e26533", k_strata_verification_lean_diff_lean_inten_63c335e4_k80e26533__nm_init) }

fn k_strata_verification_lean_diff_lean_inten_63c335e4_k93951ad3__nm_init() -> Tstrata_types_Result_e190b6db {
return Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(Arc::new(String::from("no intent arms found in parseOp")))) };
}

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4_k93951ad3() -> Tstrata_types_Result_e190b6db { __nm_konst(8704106807856084697u64, "k_strata_verification_lean_diff_lean_inten_63c335e4_k93951ad3", k_strata_verification_lean_diff_lean_inten_63c335e4_k93951ad3__nm_init) }

fn k_strata_verification_lean_diff_lean_inten_63c335e4_ka6e84f7c__nm_init() -> Arc<Vec<Big>> {
return Arc::new(Vec::<Big>::new());
}

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4_ka6e84f7c() -> Arc<Vec<Big>> { __nm_konst(8634637968500261754u64, "k_strata_verification_lean_diff_lean_inten_63c335e4_ka6e84f7c", k_strata_verification_lean_diff_lean_inten_63c335e4_ka6e84f7c__nm_init) }

fn k_strata_verification_lean_diff_lean_inten_63c335e4_ka78f00c9__nm_init() -> Tstd_Tuple2_c93ae201 {
return Tstd_Tuple2_c93ae201 { f_0: Arc::new(String::new()), f_1: Arc::new(String::new()) };
}

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4_ka78f00c9() -> Tstd_Tuple2_c93ae201 { __nm_konst(2887544387441820481u64, "k_strata_verification_lean_diff_lean_inten_63c335e4_ka78f00c9", k_strata_verification_lean_diff_lean_inten_63c335e4_ka78f00c9__nm_init) }

fn k_strata_verification_lean_diff_lean_inten_63c335e4_kbabdb7a1__nm_init() -> Arc<String> {
return Arc::new(String::from("["));
}

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4_kbabdb7a1() -> Arc<String> { __nm_konst(13710215104182714431u64, "k_strata_verification_lean_diff_lean_inten_63c335e4_kbabdb7a1", k_strata_verification_lean_diff_lean_inten_63c335e4_kbabdb7a1__nm_init) }

fn k_strata_verification_lean_diff_lean_inten_63c335e4_kbd354819__nm_init() -> Arc<String> {
return Arc::new(String::from("match rest with"));
}

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4_kbd354819() -> Arc<String> { __nm_konst(18194204588179138974u64, "k_strata_verification_lean_diff_lean_inten_63c335e4_kbd354819", k_strata_verification_lean_diff_lean_inten_63c335e4_kbd354819__nm_init) }

fn k_strata_verification_lean_diff_lean_inten_63c335e4_ke8d3930a__nm_init() -> Arc<String> {
return Arc::new(String::from("|"));
}

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4_ke8d3930a() -> Arc<String> { __nm_konst(4145149421874918929u64, "k_strata_verification_lean_diff_lean_inten_63c335e4_ke8d3930a", k_strata_verification_lean_diff_lean_inten_63c335e4_ke8d3930a__nm_init) }

fn k_strata_verification_lean_diff_lean_inten_63c335e4_kfbd040aa__nm_init() -> Arc<String> {
return Arc::new(String::from("\u{d}"));
}

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4_kfbd040aa() -> Arc<String> { __nm_konst(5894869999140396367u64, "k_strata_verification_lean_diff_lean_inten_63c335e4_kfbd040aa", k_strata_verification_lean_diff_lean_inten_63c335e4_kfbd040aa__nm_init) }

fn k_strata_verification_lean_diff_lean_inten_63c335e4_kfcb538ff__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4_kfcb538ff() -> Arc<String> { __nm_konst(3265848851540940419u64, "k_strata_verification_lean_diff_lean_inten_63c335e4_kfcb538ff", k_strata_verification_lean_diff_lean_inten_63c335e4_kfcb538ff__nm_init) }

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4_l_188(mut cp_189: Arc<String>, mut a0: Arc<String>) -> u8 {
return __nm_seq(&*{a0}, &*{cp_189});
}

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4_o0(mut a0: Arc<String>, mut x_1: Big) -> Tstrata_types_Result_e190b6db {
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: Big;
let mut t_7: u64;
let mut x_8: Arc<String>;
let mut t_9: Arc<String>;
let mut x_10: Big;
let mut t_11: Big;
let mut t_12: u8;
let mut r_209: Tstrata_types_Result_e190b6db;
let mut r_210: Tstrata_types_Result_e190b6db;
t_4 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_5 = __nm_bsub(t_4, x_1.clone());
t_6 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), x_1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), x_1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_7 = (((__nm_btos(x_1.clone())) as u64)).wrapping_add(((__nm_btos(t_5.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(x_1.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_7)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
x_8 = __nm_sslice(&*{a0}, ((__nm_btos(x_1)) as u64), ((__nm_btos(t_5)) as u64));
t_9 = k_strata_verification_lean_diff_lean_inten_63c335e4_kbd354819();
x_10 = k_std_str_find_f01bda8b_u(x_8.clone(), t_9);
t_11 = Big::S(0i64);
t_12 = __nm_blt(x_10.clone(), t_11);
if (t_12) != 0 {
r_209 = k_strata_verification_lean_diff_lean_inten_63c335e4_k1ede2448();
} else {
r_209 = k_strata_verification_lean_diff_lean_inten_63c335e4_o1(x_8, x_10);
}
r_210 = r_209;
return r_210;
}

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4_o1(mut x_8: Arc<String>, mut x_10: Big) -> Tstrata_types_Result_e190b6db {
let mut t_13: Big;
let mut t_14: Big;
let mut t_15: Big;
let mut t_16: u64;
let mut x_17: Arc<String>;
let mut x_18: Arc<Vec<u32>>;
let mut t_19: Tstd_Tuple2_c0727e14;
let mut t_20: Tstd_Tuple2_c0727e14;
let mut t_22: u64;
let mut t_23: u64;
let mut x_46: Tstd_Tuple2_c0727e14;
let mut t_47: Big;
let mut t_48: Big;
let mut t_49: u8;
let mut r_50: Arc<Vec<Arc<String>>>;
let mut x_51: Arc<Vec<Arc<String>>>;
let mut x_52: Big;
let mut t_53: Big;
let mut t_54: Big;
let mut t_55: Big;
let mut t_56: Big;
let mut t_57: Arc<Vec<Arc<String>>>;
let mut t_58: Tstd_Tuple3_d1261013;
let mut t_59: Tstd_Tuple3_d1261013;
let mut t_61: u64;
let mut t_62: u64;
let mut x_202: Tstd_Tuple3_d1261013;
let mut r_208: Tstrata_types_Result_e190b6db;
let mut r_209: Tstrata_types_Result_e190b6db;
t_13 = __nm_bofu(((__nm_sblen(&*{x_8.clone()})) as u128));
t_14 = __nm_bsub(t_13, x_10.clone());
t_15 = __nm_bofu(((__nm_sblen(&*{x_8.clone()})) as u128));
if (((__nm_blt(x_10.clone(), Big::S(0i64))) | (((__nm_blt(t_14.clone(), Big::S(0i64))) | (((__nm_blt(t_15.clone(), x_10.clone())) | (__nm_blt(__nm_bsub(t_15.clone(), x_10.clone()), t_14.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_16 = (((__nm_btos(x_10.clone())) as u64)).wrapping_add(((__nm_btos(t_14.clone())) as u64));
if ((((((__nm_sbound(&*{x_8.clone()}, ((__nm_btos(x_10.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_8.clone()}, t_16)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
x_17 = __nm_sslice(&*{x_8}, ((__nm_btos(x_10)) as u64), ((__nm_btos(t_14)) as u64));
x_18 = k_std_str_chars_34ebed42(x_17);
t_19 = k_strata_verification_lean_diff_lean_inten_63c335e4_k70b7f7cd();
t_20 = t_19;
t_22 = 0u64;
t_23 = (x_18.len() as u64);
'l_L_24: loop {
__nm_tick("strata.verification.lean_diff.lean_intents");
let mut t_21: u32;
let mut t_25: u8;
let mut r_45: Tstd_Tuple2_c0727e14;
if ((((t_22) >= (t_23)) as u8)) != 0 {
break 'l_L_24;
} else {
}
t_21 = x_18[__nm_ix(t_22)].clone();
t_25 = (((t_21) == (10u32)) as u8);
if (t_25) != 0 {
r_45 = k_strata_verification_lean_diff_lean_inten_63c335e4_o2(t_20);
} else {
let mut t_40: Arc<Vec<Big>>;
let mut t_41: Big;
let mut t_42: Arc<Vec<Big>>;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
t_40 = k_strata_verification_lean_diff_lean_inten_63c335e4_ka6e84f7c();
t_41 = k_std_char_code_b1b749bb(t_21);
t_42 = { let mut __t = t_40; let __v = t_41; __nm_push("strata.verification.lean_diff.lean_intents", &mut __t, __v); __t };
t_43 = k_std_unicode_encode_7dd1ca56(t_42);
t_44 = __nm_cat(t_20.f_1, &*{t_43});
r_45 = Tstd_Tuple2_c0727e14 { f_0: t_20.f_0, f_1: t_44 };
}
t_20 = r_45;
t_22 = (t_22).wrapping_add(1u64);
}
x_46 = t_20;
t_47 = Big::S(0i64);
t_48 = __nm_bofu(((__nm_sblen(&*{x_46.f_1.clone()})) as u128));
t_49 = __nm_blt(t_47, t_48);
if (t_49) != 0 {
r_50 = { let mut __t = x_46.f_0; let __v = x_46.f_1; __nm_push("strata.verification.lean_diff.lean_intents", &mut __t, __v); __t };
} else {
r_50 = x_46.f_0;
}
x_51 = r_50;
x_52 = __nm_bofu((((x_51.len() as u64)) as u128));
t_53 = Big::S(1i64);
t_54 = Big::S(1i64);
t_55 = __nm_bsub(x_52, t_54);
t_56 = __nm_bofu((((x_51.len() as u64)) as u128));
if (((__nm_blt(t_53.clone(), Big::S(0i64))) | (((__nm_blt(t_55.clone(), Big::S(0i64))) | (((__nm_blt(t_56.clone(), t_53.clone())) | (__nm_blt(__nm_bsub(t_56.clone(), t_53.clone()), t_55.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_57 = __nm_arr_slice("strata.verification.lean_diff.lean_intents", x_51, ((__nm_btos(t_53)) as u64), ((__nm_btos(t_55)) as u64));
t_58 = k_strata_verification_lean_diff_lean_inten_63c335e4_k72deb7e7();
t_59 = t_58;
t_61 = 0u64;
t_62 = (t_57.len() as u64);
'l_L_63: loop {
__nm_tick("strata.verification.lean_diff.lean_intents");
let mut t_60: Arc<String>;
let mut r_65: u8;
let mut t_66: u8;
let mut r_201: Tstd_Tuple3_d1261013;
if ((((t_61) >= (t_62)) as u8)) != 0 {
break 'l_L_63;
} else {
}
t_60 = t_57[__nm_ix(t_61)].clone();
{ let __nm_s = t_59.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_65 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_65 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_66 = ((t_59.f_1.clone()) | (r_65));
if (t_66) != 0 {
r_201 = Tstd_Tuple3_d1261013 { f_0: t_59.f_0, f_1: t_59.f_1, f_2: t_59.f_2 };
} else {
r_201 = k_strata_verification_lean_diff_lean_inten_63c335e4_o3(t_60, t_59);
}
t_59 = r_201;
t_61 = (t_61).wrapping_add(1u64);
}
x_202 = t_59;
{ let __nm_s = x_202.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_203: Big;
let mut t_204: Big;
let mut t_205: u8;
let mut r_206: Tstrata_types_Result_e190b6db;
t_203 = Big::S(0i64);
t_204 = __nm_bofu((((x_202.f_0.len() as u64)) as u128));
t_205 = __nm_blt(t_203, t_204);
if (t_205) != 0 {
r_206 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C0(x_202.f_0)) };
} else {
r_206 = k_strata_verification_lean_diff_lean_inten_63c335e4_k93951ad3();
}
r_208 = r_206;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_207: Arc<String>;
v_207 = __f0;
r_208 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(v_207)) };
}
_ => {
__nm_trap();
}
}
}
r_209 = r_208;
return r_209;
}

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4_o2(mut t_20: Tstd_Tuple2_c0727e14) -> Tstd_Tuple2_c0727e14 {
let mut x_26: Big;
let mut t_27: Big;
let mut t_28: u8;
let mut r_37: Arc<String>;
let mut t_38: Arc<Vec<Arc<String>>>;
let mut t_39: Arc<String>;
let mut r_45: Tstd_Tuple2_c0727e14;
x_26 = __nm_bofu(((__nm_sblen(&*{t_20.f_1.clone()})) as u128));
t_27 = Big::S(0i64);
t_28 = __nm_blt(t_27, x_26.clone());
if (t_28) != 0 {
let mut t_29: Arc<String>;
let mut t_30: u8;
let mut r_36: Arc<String>;
t_29 = k_strata_verification_lean_diff_lean_inten_63c335e4_kfbd040aa();
t_30 = k_std_str_ends_with_8b272ed6_u(t_20.f_1.clone(), t_29);
if (t_30) != 0 {
let mut t_31: Big;
let mut t_32: Big;
let mut t_33: Big;
let mut t_34: Big;
let mut t_35: u64;
t_31 = Big::S(0i64);
t_32 = Big::S(1i64);
t_33 = __nm_bsub(x_26, t_32);
t_34 = __nm_bofu(((__nm_sblen(&*{t_20.f_1.clone()})) as u128));
if (((__nm_blt(t_31.clone(), Big::S(0i64))) | (((__nm_blt(t_33.clone(), Big::S(0i64))) | (((__nm_blt(t_34.clone(), t_31.clone())) | (__nm_blt(__nm_bsub(t_34.clone(), t_31.clone()), t_33.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_35 = (((__nm_btos(t_31.clone())) as u64)).wrapping_add(((__nm_btos(t_33.clone())) as u64));
if ((((((__nm_sbound(&*{t_20.f_1.clone()}, ((__nm_btos(t_31.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_20.f_1.clone()}, t_35)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
r_36 = __nm_sslice(&*{t_20.f_1}, ((__nm_btos(t_31)) as u64), ((__nm_btos(t_33)) as u64));
} else {
r_36 = t_20.f_1;
}
r_37 = r_36;
} else {
r_37 = t_20.f_1;
}
t_38 = { let mut __t = t_20.f_0; let __v = r_37; __nm_push("strata.verification.lean_diff.lean_intents", &mut __t, __v); __t };
t_39 = k_strata_verification_lean_diff_lean_inten_63c335e4_kfcb538ff();
r_45 = Tstd_Tuple2_c0727e14 { f_0: t_38, f_1: t_39 };
return r_45;
}

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4_o3(mut t_60: Arc<String>, mut t_59: Tstd_Tuple3_d1261013) -> Tstd_Tuple3_d1261013 {
let mut t_67: Arc<Vec<u32>>;
let mut t_68: Tstd_Tuple2_df812b3d;
let mut t_69: Tstd_Tuple2_df812b3d;
let mut t_71: u64;
let mut t_72: u64;
let mut t_82: Arc<Vec<u32>>;
let mut t_83: Tstd_Tuple2_c93ae201;
let mut t_84: Tstd_Tuple2_c93ae201;
let mut t_86: u64;
let mut t_87: u64;
let mut x_103: Arc<String>;
let mut t_104: Arc<String>;
let mut t_105: u8;
let mut r_200: Tstd_Tuple3_d1261013;
let mut r_201: Tstd_Tuple3_d1261013;
t_67 = k_std_str_chars_34ebed42(t_60);
t_68 = k_strata_verification_lean_diff_lean_inten_63c335e4_k049665ff();
t_69 = t_68;
t_71 = 0u64;
t_72 = (t_67.len() as u64);
'l_L_73: loop {
__nm_tick("strata.verification.lean_diff.lean_intents");
let mut t_70: u32;
let mut t_74: u8;
let mut t_75: u8;
let mut r_81: Tstd_Tuple2_df812b3d;
if ((((t_71) >= (t_72)) as u8)) != 0 {
break 'l_L_73;
} else {
}
t_70 = t_67[__nm_ix(t_71)].clone();
t_74 = k_std_char_is_whitespace_b1bb973e(t_70);
t_75 = ((t_69.f_1) & (t_74));
if (t_75) != 0 {
r_81 = Tstd_Tuple2_df812b3d { f_0: t_69.f_0, f_1: 1u8 };
} else {
let mut t_76: Arc<Vec<Big>>;
let mut t_77: Big;
let mut t_78: Arc<Vec<Big>>;
let mut t_79: Arc<String>;
let mut t_80: Arc<String>;
t_76 = k_strata_verification_lean_diff_lean_inten_63c335e4_ka6e84f7c();
t_77 = k_std_char_code_b1b749bb(t_70);
t_78 = { let mut __t = t_76; let __v = t_77; __nm_push("strata.verification.lean_diff.lean_intents", &mut __t, __v); __t };
t_79 = k_std_unicode_encode_7dd1ca56(t_78);
t_80 = __nm_cat(t_69.f_0, &*{t_79});
r_81 = Tstd_Tuple2_df812b3d { f_0: t_80, f_1: 0u8 };
}
t_69 = r_81;
t_71 = (t_71).wrapping_add(1u64);
}
t_82 = k_std_str_chars_34ebed42(t_69.f_0);
t_83 = k_strata_verification_lean_diff_lean_inten_63c335e4_ka78f00c9();
t_84 = t_83;
t_86 = 0u64;
t_87 = (t_82.len() as u64);
'l_L_88: loop {
__nm_tick("strata.verification.lean_diff.lean_intents");
let mut t_85: u32;
let mut t_89: u8;
let mut r_102: Tstd_Tuple2_c93ae201;
if ((((t_86) >= (t_87)) as u8)) != 0 {
break 'l_L_88;
} else {
}
t_85 = t_82[__nm_ix(t_86)].clone();
t_89 = k_std_char_is_whitespace_b1bb973e(t_85);
if (t_89) != 0 {
let mut t_90: Arc<Vec<Big>>;
let mut t_91: Big;
let mut t_92: Arc<Vec<Big>>;
let mut t_93: Arc<String>;
let mut t_94: Arc<String>;
t_90 = k_strata_verification_lean_diff_lean_inten_63c335e4_ka6e84f7c();
t_91 = k_std_char_code_b1b749bb(t_85);
t_92 = { let mut __t = t_90; let __v = t_91; __nm_push("strata.verification.lean_diff.lean_intents", &mut __t, __v); __t };
t_93 = k_std_unicode_encode_7dd1ca56(t_92);
t_94 = __nm_cat(t_84.f_1, &*{t_93});
r_102 = Tstd_Tuple2_c93ae201 { f_0: t_84.f_0, f_1: t_94 };
} else {
let mut t_95: Arc<String>;
let mut t_96: Arc<Vec<Big>>;
let mut t_97: Big;
let mut t_98: Arc<Vec<Big>>;
let mut t_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: Arc<String>;
t_95 = __nm_cat(t_84.f_0, &*{t_84.f_1});
t_96 = k_strata_verification_lean_diff_lean_inten_63c335e4_ka6e84f7c();
t_97 = k_std_char_code_b1b749bb(t_85);
t_98 = { let mut __t = t_96; let __v = t_97; __nm_push("strata.verification.lean_diff.lean_intents", &mut __t, __v); __t };
t_99 = k_std_unicode_encode_7dd1ca56(t_98);
t_100 = __nm_cat(t_95, &*{t_99});
t_101 = k_strata_verification_lean_diff_lean_inten_63c335e4_kfcb538ff();
r_102 = Tstd_Tuple2_c93ae201 { f_0: t_100, f_1: t_101 };
}
t_84 = r_102;
t_86 = (t_86).wrapping_add(1u64);
}
x_103 = t_84.f_0;
t_104 = k_strata_verification_lean_diff_lean_inten_63c335e4_k1b6a4fa5();
t_105 = k_std_str_starts_with_27c40306_u(x_103.clone(), t_104);
if (t_105) != 0 {
let mut t_106: Tstd_Option_ac72a09a;
t_106 = k_strata_verification_lean_diff_lean_inten_63c335e4_k80e26533();
r_200 = Tstd_Tuple3_d1261013 { f_0: t_59.f_0, f_1: 1u8, f_2: t_106 };
} else {
r_200 = k_strata_verification_lean_diff_lean_inten_63c335e4_o4(x_103, t_59);
}
r_201 = r_200;
return r_201;
}

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4_o4(mut x_103: Arc<String>, mut t_59: Tstd_Tuple3_d1261013) -> Tstd_Tuple3_d1261013 {
let mut t_107: Arc<String>;
let mut t_108: u8;
let mut r_116: Tstd_Option_ac72a09a;
let mut r_199: Tstd_Tuple3_d1261013;
let mut r_200: Tstd_Tuple3_d1261013;
t_107 = k_strata_verification_lean_diff_lean_inten_63c335e4_ke8d3930a();
t_108 = k_std_str_starts_with_27c40306_u(x_103.clone(), t_107);
if (t_108) != 0 {
r_116 = k_strata_verification_lean_diff_lean_inten_63c335e4_o5(x_103.clone());
} else {
r_116 = k_strata_verification_lean_diff_lean_inten_63c335e4_k80e26533();
}
{ let __nm_s = r_116;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_117: Tstd_Option_ac72a09a;
t_117 = k_strata_verification_lean_diff_lean_inten_63c335e4_k80e26533();
r_199 = Tstd_Tuple3_d1261013 { f_0: t_59.f_0, f_1: t_59.f_1, f_2: t_117 };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_118: Arc<String>;
v_118 = __f0;
r_199 = k_strata_verification_lean_diff_lean_inten_63c335e4_o6(v_118, t_59, x_103);
}
_ => {
__nm_trap();
}
}
}
r_200 = r_199;
return r_200;
}

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4_o5(mut x_103: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_109: Big;
let mut t_110: Big;
let mut t_111: Big;
let mut t_112: Big;
let mut t_113: Big;
let mut t_114: u64;
let mut t_115: Arc<String>;
let mut r_116: Tstd_Option_ac72a09a;
t_109 = Big::S(1i64);
t_110 = __nm_bofu(((__nm_sblen(&*{x_103.clone()})) as u128));
t_111 = Big::S(1i64);
t_112 = __nm_bsub(t_110, t_111);
t_113 = __nm_bofu(((__nm_sblen(&*{x_103.clone()})) as u128));
if (((__nm_blt(t_109.clone(), Big::S(0i64))) | (((__nm_blt(t_112.clone(), Big::S(0i64))) | (((__nm_blt(t_113.clone(), t_109.clone())) | (__nm_blt(__nm_bsub(t_113.clone(), t_109.clone()), t_112.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_114 = (((__nm_btos(t_109.clone())) as u64)).wrapping_add(((__nm_btos(t_112.clone())) as u64));
if ((((((__nm_sbound(&*{x_103.clone()}, ((__nm_btos(t_109.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_103.clone()}, t_114)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_115 = __nm_sslice(&*{x_103}, ((__nm_btos(t_109)) as u64), ((__nm_btos(t_112)) as u64));
r_116 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_115)) };
return r_116;
}

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4_o6(mut v_118: Arc<String>, mut t_59: Tstd_Tuple3_d1261013, mut x_103: Arc<String>) -> Tstd_Tuple3_d1261013 {
let mut t_119: Arc<Vec<u32>>;
let mut t_120: Tstd_Tuple2_df812b3d;
let mut t_121: Tstd_Tuple2_df812b3d;
let mut t_123: u64;
let mut t_124: u64;
let mut x_134: Arc<String>;
let mut t_135: Arc<String>;
let mut t_136: u8;
let mut r_198: Tstd_Tuple3_d1261013;
let mut r_199: Tstd_Tuple3_d1261013;
t_119 = k_std_str_chars_34ebed42(v_118);
t_120 = k_strata_verification_lean_diff_lean_inten_63c335e4_k049665ff();
t_121 = t_120;
t_123 = 0u64;
t_124 = (t_119.len() as u64);
'l_L_125: loop {
__nm_tick("strata.verification.lean_diff.lean_intents");
let mut t_122: u32;
let mut t_126: u8;
let mut t_127: u8;
let mut r_133: Tstd_Tuple2_df812b3d;
if ((((t_123) >= (t_124)) as u8)) != 0 {
break 'l_L_125;
} else {
}
t_122 = t_119[__nm_ix(t_123)].clone();
t_126 = k_std_char_is_whitespace_b1bb973e(t_122);
t_127 = ((t_121.f_1) & (t_126));
if (t_127) != 0 {
r_133 = Tstd_Tuple2_df812b3d { f_0: t_121.f_0, f_1: 1u8 };
} else {
let mut t_128: Arc<Vec<Big>>;
let mut t_129: Big;
let mut t_130: Arc<Vec<Big>>;
let mut t_131: Arc<String>;
let mut t_132: Arc<String>;
t_128 = k_strata_verification_lean_diff_lean_inten_63c335e4_ka6e84f7c();
t_129 = k_std_char_code_b1b749bb(t_122);
t_130 = { let mut __t = t_128; let __v = t_129; __nm_push("strata.verification.lean_diff.lean_intents", &mut __t, __v); __t };
t_131 = k_std_unicode_encode_7dd1ca56(t_130);
t_132 = __nm_cat(t_121.f_0, &*{t_131});
r_133 = Tstd_Tuple2_df812b3d { f_0: t_132, f_1: 0u8 };
}
t_121 = r_133;
t_123 = (t_123).wrapping_add(1u64);
}
x_134 = t_121.f_0;
t_135 = k_strata_verification_lean_diff_lean_inten_63c335e4_k5d47acdc();
t_136 = k_std_str_starts_with_27c40306_u(x_134.clone(), t_135);
if (t_136) != 0 {
let mut t_137: Tstd_Option_ac72a09a;
t_137 = k_strata_verification_lean_diff_lean_inten_63c335e4_k80e26533();
r_198 = Tstd_Tuple3_d1261013 { f_0: t_59.f_0, f_1: 1u8, f_2: t_137 };
} else {
let mut t_138: Arc<String>;
let mut t_139: u8;
let mut r_147: Tstd_Option_ac72a09a;
let mut r_149: Arc<String>;
let mut x_150: Arc<String>;
let mut t_151: Arc<String>;
let mut t_152: u8;
let mut r_160: Tstd_Option_ac72a09a;
let mut r_197: Tstd_Tuple3_d1261013;
t_138 = k_strata_verification_lean_diff_lean_inten_63c335e4_kbabdb7a1();
t_139 = k_std_str_starts_with_27c40306_u(x_134.clone(), t_138);
if (t_139) != 0 {
let mut t_140: Big;
let mut t_141: Big;
let mut t_142: Big;
let mut t_143: Big;
let mut t_144: Big;
let mut t_145: u64;
let mut t_146: Arc<String>;
t_140 = Big::S(1i64);
t_141 = __nm_bofu(((__nm_sblen(&*{x_134.clone()})) as u128));
t_142 = Big::S(1i64);
t_143 = __nm_bsub(t_141, t_142);
t_144 = __nm_bofu(((__nm_sblen(&*{x_134.clone()})) as u128));
if (((__nm_blt(t_140.clone(), Big::S(0i64))) | (((__nm_blt(t_143.clone(), Big::S(0i64))) | (((__nm_blt(t_144.clone(), t_140.clone())) | (__nm_blt(__nm_bsub(t_144.clone(), t_140.clone()), t_143.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_145 = (((__nm_btos(t_140.clone())) as u64)).wrapping_add(((__nm_btos(t_143.clone())) as u64));
if ((((((__nm_sbound(&*{x_134.clone()}, ((__nm_btos(t_140.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_134.clone()}, t_145)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_146 = __nm_sslice(&*{x_134.clone()}, ((__nm_btos(t_140)) as u64), ((__nm_btos(t_143)) as u64));
r_147 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_146)) };
} else {
r_147 = k_strata_verification_lean_diff_lean_inten_63c335e4_k80e26533();
}
{ let __nm_s = r_147;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_149 = x_134;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_148: Arc<String>;
v_148 = __f0;
r_149 = v_148;
}
_ => {
__nm_trap();
}
}
}
x_150 = r_149;
t_151 = k_strata_verification_lean_diff_lean_inten_63c335e4_k0780f348();
t_152 = k_std_str_starts_with_27c40306_u(x_150.clone(), t_151);
if (t_152) != 0 {
let mut t_153: Big;
let mut t_154: Big;
let mut t_155: Big;
let mut t_156: Big;
let mut t_157: Big;
let mut t_158: u64;
let mut t_159: Arc<String>;
t_153 = Big::S(1i64);
t_154 = __nm_bofu(((__nm_sblen(&*{x_150.clone()})) as u128));
t_155 = Big::S(1i64);
t_156 = __nm_bsub(t_154, t_155);
t_157 = __nm_bofu(((__nm_sblen(&*{x_150.clone()})) as u128));
if (((__nm_blt(t_153.clone(), Big::S(0i64))) | (((__nm_blt(t_156.clone(), Big::S(0i64))) | (((__nm_blt(t_157.clone(), t_153.clone())) | (__nm_blt(__nm_bsub(t_157.clone(), t_153.clone()), t_156.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_158 = (((__nm_btos(t_153.clone())) as u64)).wrapping_add(((__nm_btos(t_156.clone())) as u64));
if ((((((__nm_sbound(&*{x_150.clone()}, ((__nm_btos(t_153.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_150.clone()}, t_158)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_159 = __nm_sslice(&*{x_150}, ((__nm_btos(t_153)) as u64), ((__nm_btos(t_156)) as u64));
r_160 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_159)) };
} else {
r_160 = k_strata_verification_lean_diff_lean_inten_63c335e4_k80e26533();
}
{ let __nm_s = r_160;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_161: Arc<String>;
let mut t_162: Arc<String>;
let mut t_163: Tstd_Option_ac72a09a;
t_161 = k_strata_verification_lean_diff_lean_inten_63c335e4_k47de93be();
t_162 = __nm_cat(t_161, &*{x_103});
t_163 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_162)) };
r_197 = Tstd_Tuple3_d1261013 { f_0: t_59.f_0, f_1: t_59.f_1, f_2: t_163 };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_164: Arc<String>;
let mut t_165: Arc<String>;
let mut x_166: Big;
let mut t_167: Big;
let mut t_168: u8;
let mut r_183: Tstd_Option_28373926;
let mut r_196: Tstd_Tuple3_d1261013;
v_164 = __f0;
t_165 = k_strata_verification_lean_diff_lean_inten_63c335e4_k0780f348();
x_166 = k_std_str_find_f01bda8b_u(v_164.clone(), t_165);
t_167 = Big::S(0i64);
t_168 = __nm_blt(x_166.clone(), t_167);
if (t_168) != 0 {
r_183 = k_strata_verification_lean_diff_lean_inten_63c335e4_k4f0e1c4c();
} else {
let mut t_169: Big;
let mut t_170: Big;
let mut t_171: u64;
let mut t_172: Arc<String>;
let mut t_173: Big;
let mut t_174: Big;
let mut t_175: Big;
let mut t_176: Big;
let mut t_177: Big;
let mut t_178: Big;
let mut t_179: Big;
let mut t_180: u64;
let mut t_181: Arc<String>;
let mut t_182: Tstd_Tuple2_c93ae201;
t_169 = Big::S(0i64);
t_170 = __nm_bofu(((__nm_sblen(&*{v_164.clone()})) as u128));
if (((__nm_blt(t_169.clone(), Big::S(0i64))) | (((__nm_blt(x_166.clone(), Big::S(0i64))) | (((__nm_blt(t_170.clone(), t_169.clone())) | (__nm_blt(__nm_bsub(t_170.clone(), t_169.clone()), x_166.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_171 = (((__nm_btos(t_169.clone())) as u64)).wrapping_add(((__nm_btos(x_166.clone())) as u64));
if ((((((__nm_sbound(&*{v_164.clone()}, ((__nm_btos(t_169.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{v_164.clone()}, t_171)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_172 = __nm_sslice(&*{v_164.clone()}, ((__nm_btos(t_169)) as u64), ((__nm_btos(x_166.clone())) as u64));
t_173 = Big::S(1i64);
t_174 = __nm_badd(x_166.clone(), t_173);
t_175 = __nm_bofu(((__nm_sblen(&*{v_164.clone()})) as u128));
t_176 = Big::S(1i64);
t_177 = __nm_badd(x_166, t_176);
t_178 = __nm_bsub(t_175, t_177);
t_179 = __nm_bofu(((__nm_sblen(&*{v_164.clone()})) as u128));
if (((__nm_blt(t_174.clone(), Big::S(0i64))) | (((__nm_blt(t_178.clone(), Big::S(0i64))) | (((__nm_blt(t_179.clone(), t_174.clone())) | (__nm_blt(__nm_bsub(t_179.clone(), t_174.clone()), t_178.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_180 = (((__nm_btos(t_174.clone())) as u64)).wrapping_add(((__nm_btos(t_178.clone())) as u64));
if ((((((__nm_sbound(&*{v_164.clone()}, ((__nm_btos(t_174.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{v_164.clone()}, t_180)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_181 = __nm_sslice(&*{v_164}, ((__nm_btos(t_174)) as u64), ((__nm_btos(t_178)) as u64));
t_182 = Tstd_Tuple2_c93ae201 { f_0: t_172, f_1: t_181 };
r_183 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_182)) };
}
{ let __nm_s = r_183;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut t_184: Arc<String>;
let mut t_185: Arc<String>;
let mut t_186: Tstd_Option_ac72a09a;
t_184 = k_strata_verification_lean_diff_lean_inten_63c335e4_k47de93be();
t_185 = __nm_cat(t_184, &*{x_103});
t_186 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_185)) };
r_196 = Tstd_Tuple3_d1261013 { f_0: t_59.f_0, f_1: t_59.f_1, f_2: t_186 };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_187: Tstd_Tuple2_c93ae201;
let mut t_190: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_191: u8;
let mut r_195: Tstd_Tuple3_d1261013;
v_187 = __f0;
t_190 = { let __c0 = v_187.f_0.clone(); (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_verification_lean_diff_lean_inten_63c335e4_l_188(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_191 = k_std_array_any_2cbde623_u(t_190, t_59.f_0.clone());
if (t_191) != 0 {
let mut t_192: Tstd_Option_ac72a09a;
t_192 = k_strata_verification_lean_diff_lean_inten_63c335e4_k80e26533();
r_195 = Tstd_Tuple3_d1261013 { f_0: t_59.f_0, f_1: t_59.f_1, f_2: t_192 };
} else {
let mut t_193: Arc<Vec<Arc<String>>>;
let mut t_194: Tstd_Option_ac72a09a;
t_193 = { let mut __t = t_59.f_0; let __v = v_187.f_0; __nm_push("strata.verification.lean_diff.lean_intents", &mut __t, __v); __t };
t_194 = k_strata_verification_lean_diff_lean_inten_63c335e4_k80e26533();
r_195 = Tstd_Tuple3_d1261013 { f_0: t_193, f_1: t_59.f_1, f_2: t_194 };
}
r_196 = r_195;
}
_ => {
__nm_trap();
}
}
}
r_197 = r_196;
}
_ => {
__nm_trap();
}
}
}
r_198 = r_197;
}
r_199 = r_198;
return r_199;
}

pub fn k_strata_verification_lean_diff_ledger_exp_6ead885e(mut a0: Tstrata_verification_lean_diff_Lcg) -> Tstd_Tuple2_152e8e6e {
let mut t_0: Tstd_Tuple2_7557765a;
let mut t_1: u8;
let mut r_2: u64;
let mut x_3: u64;
let mut x_4: u64;
let mut t_5: Tstd_Tuple2_7557765a;
let mut t_6: u8;
let mut t_7: u8;
let mut t_8: u8;
let mut t_9: u8;
let mut t_10: u8;
let mut r_22: Tstrata_verification_lean_diff_Caller;
let mut x_23: Tstrata_verification_lean_diff_Caller;
let mut t_24: Tstd_Tuple2_7557765a;
let mut t_25: u8;
let mut t_26: u8;
let mut t_27: u8;
let mut t_28: u8;
let mut t_29: u8;
let mut r_34: u64;
let mut x_35: u64;
let mut t_36: Tstd_Tuple2_7557765a;
let mut t_37: Tstd_Tuple2_96f9e85c;
let mut x_38: Arc<Vec<i64>>;
let mut t_39: Tstd_Tuple2_7557765a;
let mut t_40: Big;
let mut t_41: Big;
let mut t_42: u8;
let mut r_46: i64;
let mut x_47: i64;
let mut t_48: Tstrata_verification_lean_diff_OpKind;
let mut t_49: Tstd_Option_dc91a3d8;
let mut t_50: Tstrata_verification_lean_diff_Op;
t_0 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(a0, 10u64);
t_1 = (((t_0.f_0) == (0u64)) as u8);
if (t_1) != 0 {
r_2 = 2u64;
} else {
r_2 = 1u64;
}
x_3 = r_2;
x_4 = k_strata_verification_lean_diff_home_of_1aea1bc5(x_3);
t_5 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_0.f_1, 10u64);
t_6 = { let _ = t_5.f_0.clone(); 0u8 };
t_7 = ((t_6) ^ (1u8));
t_8 = (((3u64) < (t_5.f_0.clone())) as u8);
t_9 = ((t_8) ^ (1u8));
t_10 = ((t_7) & (t_9));
if (t_10) != 0 {
r_22 = k_strata_verification_lean_diff_ledger_exp_6ead885e_k7533258b();
} else {
let mut t_11: u8;
let mut t_12: u8;
let mut t_13: u8;
let mut t_14: u8;
let mut t_15: u8;
let mut r_21: Tstrata_verification_lean_diff_Caller;
t_11 = (((t_5.f_0.clone()) < (4u64)) as u8);
t_12 = ((t_11) ^ (1u8));
t_13 = (((6u64) < (t_5.f_0.clone())) as u8);
t_14 = ((t_13) ^ (1u8));
t_15 = ((t_12) & (t_14));
if (t_15) != 0 {
r_21 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(x_4)) };
} else {
let mut t_16: u8;
let mut r_20: Tstrata_verification_lean_diff_Caller;
t_16 = (((t_5.f_0.clone()) == (7u64)) as u8);
if (t_16) != 0 {
let mut t_17: u64;
t_17 = (x_4).wrapping_add(1u64);
r_20 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(t_17)) };
} else {
let mut t_18: u8;
let mut r_19: Tstrata_verification_lean_diff_Caller;
t_18 = (((t_5.f_0) == (8u64)) as u8);
if (t_18) != 0 {
r_19 = k_strata_verification_lean_diff_ledger_exp_6ead885e_k522d8980();
} else {
r_19 = k_strata_verification_lean_diff_ledger_exp_6ead885e_kec9a46db();
}
r_20 = r_19;
}
r_21 = r_20;
}
r_22 = r_21;
}
x_23 = r_22;
t_24 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_5.f_1, 10u64);
t_25 = { let _ = t_24.f_0.clone(); 0u8 };
t_26 = ((t_25) ^ (1u8));
t_27 = (((6u64) < (t_24.f_0.clone())) as u8);
t_28 = ((t_27) ^ (1u8));
t_29 = ((t_26) & (t_28));
if (t_29) != 0 {
r_34 = 3u64;
} else {
let mut t_30: u8;
let mut r_33: u64;
t_30 = (((t_24.f_0.clone()) == (7u64)) as u8);
if (t_30) != 0 {
r_33 = 1u64;
} else {
let mut t_31: u8;
let mut r_32: u64;
t_31 = (((t_24.f_0) == (8u64)) as u8);
if (t_31) != 0 {
r_32 = 2u64;
} else {
r_32 = 9u64;
}
r_33 = r_32;
}
r_34 = r_33;
}
x_35 = r_34;
t_36 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_24.f_1, 10u64);
t_37 = k_strata_verification_lean_diff_ledger_tim_c17acb1e_u(t_36.f_1, t_36.f_0);
x_38 = k_strata_verification_lean_diff_LEDGER_MON_b4b7fe09(0u8);
t_39 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_37.f_1, 10u64);
t_40 = __nm_bofu(((t_39.f_0.clone()) as u128));
t_41 = __nm_bofu((((x_38.len() as u64)) as u128));
t_42 = __nm_blt(t_40, t_41);
if (t_42) != 0 {
let mut t_43: Big;
let mut t_44: Big;
t_43 = __nm_bofu(((t_39.f_0) as u128));
t_44 = __nm_bofu((((x_38.len() as u64)) as u128));
if (((__nm_blt(t_43.clone(), Big::S(0i64))) | (__nm_ble(t_44, t_43.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_expire_op", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_46 = {x_38}[__nm_ix(((__nm_btos(t_43)) as u64))].clone();
} else {
let mut r_45: i64;
__nm_fail("strata.verification.lean_diff.ledger_expire_op", &*{Arc::new(String::from("index out of bounds"))});
r_46 = r_45;
}
x_47 = r_46;
t_48 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C26(t_37.f_0, x_35, x_47)) };
t_49 = k_strata_verification_lean_diff_ledger_exp_6ead885e_kb167a0d6();
t_50 = Tstrata_verification_lean_diff_Op { f_0: x_3, f_1: x_23, f_2: 1u64, f_3: t_48, f_4: t_49 };
return Tstd_Tuple2_152e8e6e { f_0: t_50, f_1: t_39.f_1 };
}

fn k_strata_verification_lean_diff_ledger_exp_6ead885e_k522d8980__nm_init() -> Tstrata_verification_lean_diff_Caller {
return Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C2) };
}

pub fn k_strata_verification_lean_diff_ledger_exp_6ead885e_k522d8980() -> Tstrata_verification_lean_diff_Caller { __nm_konst(15040245067477826968u64, "k_strata_verification_lean_diff_ledger_exp_6ead885e_k522d8980", k_strata_verification_lean_diff_ledger_exp_6ead885e_k522d8980__nm_init) }

fn k_strata_verification_lean_diff_ledger_exp_6ead885e_k7533258b__nm_init() -> Tstrata_verification_lean_diff_Caller {
return Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C1) };
}

pub fn k_strata_verification_lean_diff_ledger_exp_6ead885e_k7533258b() -> Tstrata_verification_lean_diff_Caller { __nm_konst(3759591950182108779u64, "k_strata_verification_lean_diff_ledger_exp_6ead885e_k7533258b", k_strata_verification_lean_diff_ledger_exp_6ead885e_k7533258b__nm_init) }

fn k_strata_verification_lean_diff_ledger_exp_6ead885e_kb167a0d6__nm_init() -> Tstd_Option_dc91a3d8 {
return Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
}

pub fn k_strata_verification_lean_diff_ledger_exp_6ead885e_kb167a0d6() -> Tstd_Option_dc91a3d8 { __nm_konst(12233033380202499896u64, "k_strata_verification_lean_diff_ledger_exp_6ead885e_kb167a0d6", k_strata_verification_lean_diff_ledger_exp_6ead885e_kb167a0d6__nm_init) }

fn k_strata_verification_lean_diff_ledger_exp_6ead885e_kec9a46db__nm_init() -> Tstrata_verification_lean_diff_Caller {
return Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(999u64)) };
}

pub fn k_strata_verification_lean_diff_ledger_exp_6ead885e_kec9a46db() -> Tstrata_verification_lean_diff_Caller { __nm_konst(6719654323250370396u64, "k_strata_verification_lean_diff_ledger_exp_6ead885e_kec9a46db", k_strata_verification_lean_diff_ledger_exp_6ead885e_kec9a46db__nm_init) }

pub fn k_strata_verification_lean_diff_ledger_leg_9e5dbe50_u(mut a0: Tstrata_verification_lean_diff_Lcg, mut a1: u64, mut a2: u64, mut a3: i64) -> Tstd_Tuple2_6bb4b856 {
let mut t_0: u8;
let mut r_3: Tstd_Tuple2_6bb4b856;
let mut t_4: u8;
let mut t_5: u8;
let mut r_10: Tstd_Tuple2_6bb4b856;
let mut t_11: Big;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Big;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
t_0 = (((a2) == (3u64)) as u8);
if (t_0) != 0 {
let mut t_1: Arc<String>;
t_1 = k_strata_verification_lean_diff_ledger_leg_9e5dbe50_u_k1e4e5b9c();
r_3 = Tstd_Tuple2_6bb4b856 { f_0: t_1, f_1: a0 };
} else {
let mut t_2: Tstd_Tuple2_6bb4b856;
t_2 = k_strata_verification_lean_diff_ledger_own_1e31f20a_u(a0, a1);
r_3 = Tstd_Tuple2_6bb4b856 { f_0: t_2.f_0, f_1: t_2.f_1 };
}
t_4 = (((a2) == (3u64)) as u8);
t_5 = ((t_4) ^ (1u8));
if (t_5) != 0 {
let mut t_6: Tstd_Tuple2_7557765a;
let mut t_7: u8;
let mut r_8: Arc<String>;
t_6 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(r_3.f_1, 6u64);
t_7 = (((t_6.f_0) == (0u64)) as u8);
if (t_7) != 0 {
r_8 = k_strata_verification_lean_diff_ledger_leg_9e5dbe50_u_kfee4d1e7();
} else {
r_8 = k_strata_verification_lean_diff_ledger_leg_9e5dbe50_u_kd88654fd();
}
r_10 = Tstd_Tuple2_6bb4b856 { f_0: r_8, f_1: t_6.f_1 };
} else {
let mut t_9: Arc<String>;
t_9 = k_strata_verification_lean_diff_ledger_leg_9e5dbe50_u_kd88654fd();
r_10 = Tstd_Tuple2_6bb4b856 { f_0: t_9, f_1: r_3.f_1 };
}
t_11 = __nm_bofu(((a2) as u128));
t_12 = __nm_bdec(t_11);
t_13 = k_strata_verification_lean_diff_ledger_leg_9e5dbe50_u_k383639f2();
t_14 = __nm_cat(t_12, &*{t_13});
t_15 = __nm_cat(t_14, &*{r_3.f_0});
t_16 = k_strata_verification_lean_diff_ledger_leg_9e5dbe50_u_k383639f2();
t_17 = __nm_cat(t_15, &*{t_16});
t_18 = __nm_bofs(((a3) as i128));
t_19 = __nm_bdec(t_18);
t_20 = __nm_cat(t_17, &*{t_19});
t_21 = __nm_cat(t_20, &*{r_10.f_0});
return Tstd_Tuple2_6bb4b856 { f_0: t_21, f_1: r_10.f_1 };
}

fn k_strata_verification_lean_diff_ledger_leg_9e5dbe50_u_k383639f2__nm_init() -> Arc<String> {
return Arc::new(String::from(" "));
}

pub fn k_strata_verification_lean_diff_ledger_leg_9e5dbe50_u_k383639f2() -> Arc<String> { __nm_konst(1144069801775518686u64, "k_strata_verification_lean_diff_ledger_leg_9e5dbe50_u_k383639f2", k_strata_verification_lean_diff_ledger_leg_9e5dbe50_u_k383639f2__nm_init) }

fn k_strata_verification_lean_diff_ledger_leg_9e5dbe50_u_kd88654fd__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_verification_lean_diff_ledger_leg_9e5dbe50_u_kd88654fd() -> Arc<String> { __nm_konst(10909787499978723701u64, "k_strata_verification_lean_diff_ledger_leg_9e5dbe50_u_kd88654fd", k_strata_verification_lean_diff_ledger_leg_9e5dbe50_u_kd88654fd__nm_init) }

fn k_strata_verification_lean_diff_ledger_leg_9e5dbe50_u_kfee4d1e7__nm_init() -> Arc<String> {
return Arc::new(String::from(" scope=s1"));
}

pub fn k_strata_verification_lean_diff_ledger_leg_9e5dbe50_u_kfee4d1e7() -> Arc<String> { __nm_konst(6320847008550594919u64, "k_strata_verification_lean_diff_ledger_leg_9e5dbe50_u_kfee4d1e7", k_strata_verification_lean_diff_ledger_leg_9e5dbe50_u_kfee4d1e7__nm_init) }

pub fn k_strata_verification_lean_diff_ledger_rea_cb1e53dc(mut a0: Tstrata_verification_lean_diff_Lcg) -> Tstd_Tuple2_152e8e6e {
let mut t_0: Tstd_Tuple2_7557765a;
let mut t_1: u8;
let mut r_8: u64;
let mut x_9: u64;
let mut x_10: u64;
let mut t_11: Tstd_Tuple2_7557765a;
let mut t_12: u8;
let mut r_38: Tstrata_verification_lean_diff_Caller;
let mut x_39: Tstrata_verification_lean_diff_Caller;
let mut t_40: Tstd_Tuple2_7557765a;
let mut t_41: u8;
let mut t_42: u8;
let mut t_43: u8;
let mut t_44: u8;
let mut t_45: u8;
let mut r_58: u64;
let mut x_59: u64;
let mut t_60: Tstd_Tuple2_6bb4b856;
let mut t_61: Tstd_Tuple2_7557765a;
let mut t_62: u8;
let mut r_63: Arc<String>;
let mut x_64: Arc<String>;
let mut t_65: Tstd_Tuple2_7557765a;
let mut x_66: u8;
let mut t_67: Tstrata_verification_lean_diff_OpKind;
let mut t_68: Tstd_Option_dc91a3d8;
let mut t_69: Tstrata_verification_lean_diff_Op;
t_0 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(a0, 20u64);
t_1 = (((t_0.f_0.clone()) == (0u64)) as u8);
if (t_1) != 0 {
r_8 = 3u64;
} else {
let mut t_2: u8;
let mut t_3: u8;
let mut t_4: u8;
let mut t_5: u8;
let mut t_6: u8;
let mut r_7: u64;
t_2 = (((t_0.f_0.clone()) < (1u64)) as u8);
t_3 = ((t_2) ^ (1u8));
t_4 = (((2u64) < (t_0.f_0)) as u8);
t_5 = ((t_4) ^ (1u8));
t_6 = ((t_3) & (t_5));
if (t_6) != 0 {
r_7 = 2u64;
} else {
r_7 = 1u64;
}
r_8 = r_7;
}
x_9 = r_8;
x_10 = k_strata_verification_lean_diff_home_of_1aea1bc5(x_9);
t_11 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_0.f_1, 20u64);
t_12 = (((t_11.f_0.clone()) == (0u64)) as u8);
if (t_12) != 0 {
r_38 = k_strata_verification_lean_diff_ledger_rea_cb1e53dc_k71257b84();
} else {
let mut t_13: u8;
let mut r_37: Tstrata_verification_lean_diff_Caller;
t_13 = (((t_11.f_0.clone()) == (1u64)) as u8);
if (t_13) != 0 {
r_37 = k_strata_verification_lean_diff_ledger_rea_cb1e53dc_k93fe12f0();
} else {
let mut t_14: u8;
let mut r_36: Tstrata_verification_lean_diff_Caller;
t_14 = (((t_11.f_0.clone()) == (2u64)) as u8);
if (t_14) != 0 {
r_36 = k_strata_verification_lean_diff_ledger_rea_cb1e53dc_k0542435d();
} else {
let mut t_15: u8;
let mut t_16: u8;
let mut t_17: u8;
let mut t_18: u8;
let mut t_19: u8;
let mut r_35: Tstrata_verification_lean_diff_Caller;
t_15 = (((t_11.f_0.clone()) < (3u64)) as u8);
t_16 = ((t_15) ^ (1u8));
t_17 = (((8u64) < (t_11.f_0.clone())) as u8);
t_18 = ((t_17) ^ (1u8));
t_19 = ((t_16) & (t_18));
if (t_19) != 0 {
r_35 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(x_10)) };
} else {
let mut t_20: u8;
let mut t_21: u8;
let mut t_22: u8;
let mut t_23: u8;
let mut t_24: u8;
let mut r_34: Tstrata_verification_lean_diff_Caller;
t_20 = (((t_11.f_0.clone()) < (9u64)) as u8);
t_21 = ((t_20) ^ (1u8));
t_22 = (((14u64) < (t_11.f_0.clone())) as u8);
t_23 = ((t_22) ^ (1u8));
t_24 = ((t_21) & (t_23));
if (t_24) != 0 {
let mut t_25: u64;
t_25 = (x_10).wrapping_add(1u64);
r_34 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(t_25)) };
} else {
let mut t_26: u8;
let mut t_27: u8;
let mut t_28: u8;
let mut t_29: u8;
let mut t_30: u8;
let mut r_33: Tstrata_verification_lean_diff_Caller;
t_26 = (((t_11.f_0.clone()) < (15u64)) as u8);
t_27 = ((t_26) ^ (1u8));
t_28 = (((16u64) < (t_11.f_0)) as u8);
t_29 = ((t_28) ^ (1u8));
t_30 = ((t_27) & (t_29));
if (t_30) != 0 {
let mut t_31: u64;
t_31 = (x_10).wrapping_add(2u64);
r_33 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(t_31)) };
} else {
let mut t_32: u64;
t_32 = (x_10).wrapping_add(3u64);
r_33 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(t_32)) };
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
x_39 = r_38;
t_40 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_11.f_1, 10u64);
t_41 = { let _ = t_40.f_0.clone(); 0u8 };
t_42 = ((t_41) ^ (1u8));
t_43 = (((3u64) < (t_40.f_0.clone())) as u8);
t_44 = ((t_43) ^ (1u8));
t_45 = ((t_42) & (t_44));
if (t_45) != 0 {
r_58 = 1u64;
} else {
let mut t_46: u8;
let mut t_47: u8;
let mut t_48: u8;
let mut t_49: u8;
let mut t_50: u8;
let mut r_57: u64;
t_46 = (((t_40.f_0.clone()) < (4u64)) as u8);
t_47 = ((t_46) ^ (1u8));
t_48 = (((5u64) < (t_40.f_0.clone())) as u8);
t_49 = ((t_48) ^ (1u8));
t_50 = ((t_47) & (t_49));
if (t_50) != 0 {
r_57 = 2u64;
} else {
let mut t_51: u8;
let mut t_52: u8;
let mut t_53: u8;
let mut t_54: u8;
let mut t_55: u8;
let mut r_56: u64;
t_51 = (((t_40.f_0.clone()) < (6u64)) as u8);
t_52 = ((t_51) ^ (1u8));
t_53 = (((8u64) < (t_40.f_0)) as u8);
t_54 = ((t_53) ^ (1u8));
t_55 = ((t_52) & (t_54));
if (t_55) != 0 {
r_56 = 3u64;
} else {
r_56 = 4u64;
}
r_57 = r_56;
}
r_58 = r_57;
}
x_59 = r_58;
t_60 = k_strata_verification_lean_diff_ledger_own_1e31f20a_u(t_40.f_1, x_10);
t_61 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_60.f_1, 6u64);
t_62 = (((t_61.f_0) == (0u64)) as u8);
if (t_62) != 0 {
r_63 = k_strata_verification_lean_diff_ledger_rea_cb1e53dc_k7000ee7a();
} else {
r_63 = k_strata_verification_lean_diff_ledger_rea_cb1e53dc_k554a2e0b();
}
x_64 = r_63;
t_65 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_61.f_1, 3u64);
x_66 = (((t_65.f_0) == (0u64)) as u8);
t_67 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C28(x_59, t_60.f_0, x_64, x_66)) };
t_68 = k_strata_verification_lean_diff_ledger_rea_cb1e53dc_kb4e0dca8();
t_69 = Tstrata_verification_lean_diff_Op { f_0: x_9, f_1: x_39, f_2: 1u64, f_3: t_67, f_4: t_68 };
return Tstd_Tuple2_152e8e6e { f_0: t_69, f_1: t_65.f_1 };
}

fn k_strata_verification_lean_diff_ledger_rea_cb1e53dc_k0542435d__nm_init() -> Tstrata_verification_lean_diff_Caller {
return Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(999u64)) };
}

pub fn k_strata_verification_lean_diff_ledger_rea_cb1e53dc_k0542435d() -> Tstrata_verification_lean_diff_Caller { __nm_konst(2545291142960437242u64, "k_strata_verification_lean_diff_ledger_rea_cb1e53dc_k0542435d", k_strata_verification_lean_diff_ledger_rea_cb1e53dc_k0542435d__nm_init) }

fn k_strata_verification_lean_diff_ledger_rea_cb1e53dc_k554a2e0b__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_verification_lean_diff_ledger_rea_cb1e53dc_k554a2e0b() -> Arc<String> { __nm_konst(6848661492919691862u64, "k_strata_verification_lean_diff_ledger_rea_cb1e53dc_k554a2e0b", k_strata_verification_lean_diff_ledger_rea_cb1e53dc_k554a2e0b__nm_init) }

fn k_strata_verification_lean_diff_ledger_rea_cb1e53dc_k7000ee7a__nm_init() -> Arc<String> {
return Arc::new(String::from("s1"));
}

pub fn k_strata_verification_lean_diff_ledger_rea_cb1e53dc_k7000ee7a() -> Arc<String> { __nm_konst(11762377011750908923u64, "k_strata_verification_lean_diff_ledger_rea_cb1e53dc_k7000ee7a", k_strata_verification_lean_diff_ledger_rea_cb1e53dc_k7000ee7a__nm_init) }

fn k_strata_verification_lean_diff_ledger_rea_cb1e53dc_k71257b84__nm_init() -> Tstrata_verification_lean_diff_Caller {
return Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C1) };
}

pub fn k_strata_verification_lean_diff_ledger_rea_cb1e53dc_k71257b84() -> Tstrata_verification_lean_diff_Caller { __nm_konst(9245548261191504870u64, "k_strata_verification_lean_diff_ledger_rea_cb1e53dc_k71257b84", k_strata_verification_lean_diff_ledger_rea_cb1e53dc_k71257b84__nm_init) }

fn k_strata_verification_lean_diff_ledger_rea_cb1e53dc_k93fe12f0__nm_init() -> Tstrata_verification_lean_diff_Caller {
return Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C2) };
}

pub fn k_strata_verification_lean_diff_ledger_rea_cb1e53dc_k93fe12f0() -> Tstrata_verification_lean_diff_Caller { __nm_konst(60266595476409419u64, "k_strata_verification_lean_diff_ledger_rea_cb1e53dc_k93fe12f0", k_strata_verification_lean_diff_ledger_rea_cb1e53dc_k93fe12f0__nm_init) }

fn k_strata_verification_lean_diff_ledger_rea_cb1e53dc_kb4e0dca8__nm_init() -> Tstd_Option_dc91a3d8 {
return Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
}

pub fn k_strata_verification_lean_diff_ledger_rea_cb1e53dc_kb4e0dca8() -> Tstd_Option_dc91a3d8 { __nm_konst(17948901989347672713u64, "k_strata_verification_lean_diff_ledger_rea_cb1e53dc_kb4e0dca8", k_strata_verification_lean_diff_ledger_rea_cb1e53dc_kb4e0dca8__nm_init) }

pub fn k_strata_verification_lean_diff_ledger_rep_51e6493a_u(mut a0: Tstrata_verification_lean_diff_Lcg, mut a1: Tstrata_verification_lean_diff_Op, mut a2: i64, mut a3: Arc<Vec<Arc<String>>>) -> Tstd_Tuple2_152e8e6e {
let mut t_0: Tstd_Tuple2_7557765a;
let mut x_1: u8;
let mut t_2: Big;
let mut t_3: i64;
let mut t_4: i64;
let mut t_141: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_142: Arc<Vec<Arc<String>>>;
let mut t_143: u64;
let mut t_144: u64;
let mut t_146: Tstrata_verification_lean_diff_OpKind;
let mut t_147: Tstd_Option_dc91a3d8;
let mut t_148: Tstrata_verification_lean_diff_Op;
t_0 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(a0, 2u64);
x_1 = (((t_0.f_0) == (0u64)) as u8);
t_2 = Big::S(3600000i64);
if (((__nm_blt(t_2.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_2.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_repeat", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_3 = ((__nm_btos(t_2)) as i64);
t_4 = (a2).wrapping_add(t_3);
t_141 = { let __c0 = x_1; (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_verification_lean_diff_ledger_rep_51e6493a_u_l_5(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_142 = Arc::new(Vec::<Arc<String>>::new());
t_143 = 0u64;
t_144 = (a3.len() as u64);
'l_L_145: loop {
__nm_tick("strata.verification.lean_diff.ledger_repeat");
if ((((t_143) >= (t_144)) as u8)) != 0 {
break 'l_L_145;
} else {
}
{ let __v = (&*(t_141.clone()))(a3[__nm_ix(t_143)].clone()); __nm_push("strata.verification.lean_diff.ledger_repeat", &mut t_142, __v); }
t_143 = (t_143).wrapping_add(1u64);
}
t_146 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C25(t_4, t_142)) };
t_147 = k_strata_verification_lean_diff_ledger_rep_51e6493a_u_kdc4d3e54();
t_148 = Tstrata_verification_lean_diff_Op { f_0: a1.f_0, f_1: a1.f_1, f_2: a1.f_2, f_3: t_146, f_4: t_147 };
return Tstd_Tuple2_152e8e6e { f_0: t_148, f_1: t_0.f_1 };
}

fn k_strata_verification_lean_diff_ledger_rep_51e6493a_u_k3230161b__nm_init() -> Big {
let mut t_0: Big;
t_0 = __nm_blit("9223372036854775808");
return __nm_bneg(t_0);
}

pub fn k_strata_verification_lean_diff_ledger_rep_51e6493a_u_k3230161b() -> Big { __nm_konst(13958667247439912506u64, "k_strata_verification_lean_diff_ledger_rep_51e6493a_u_k3230161b", k_strata_verification_lean_diff_ledger_rep_51e6493a_u_k3230161b__nm_init) }

fn k_strata_verification_lean_diff_ledger_rep_51e6493a_u_k4e004a47__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_verification_lean_diff_ledger_rep_51e6493a_u_k4e004a47() -> Arc<String> { __nm_konst(11478677148802732213u64, "k_strata_verification_lean_diff_ledger_rep_51e6493a_u_k4e004a47", k_strata_verification_lean_diff_ledger_rep_51e6493a_u_k4e004a47__nm_init) }

fn k_strata_verification_lean_diff_ledger_rep_51e6493a_u_k551b720e__nm_init() -> Arc<String> {
return Arc::new(String::from(" "));
}

pub fn k_strata_verification_lean_diff_ledger_rep_51e6493a_u_k551b720e() -> Arc<String> { __nm_konst(15032214950276396270u64, "k_strata_verification_lean_diff_ledger_rep_51e6493a_u_k551b720e", k_strata_verification_lean_diff_ledger_rep_51e6493a_u_k551b720e__nm_init) }

fn k_strata_verification_lean_diff_ledger_rep_51e6493a_u_k5e10419e__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_verification_lean_diff_ledger_rep_51e6493a_u_k5e10419e() -> Tstd_Option_ac72a09a { __nm_konst(5868885658975042431u64, "k_strata_verification_lean_diff_ledger_rep_51e6493a_u_k5e10419e", k_strata_verification_lean_diff_ledger_rep_51e6493a_u_k5e10419e__nm_init) }

fn k_strata_verification_lean_diff_ledger_rep_51e6493a_u_kc5ed0740__nm_init() -> Tstd_Option_fe180200 {
return Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C0) };
}

pub fn k_strata_verification_lean_diff_ledger_rep_51e6493a_u_kc5ed0740() -> Tstd_Option_fe180200 { __nm_konst(6434542915349055181u64, "k_strata_verification_lean_diff_ledger_rep_51e6493a_u_kc5ed0740", k_strata_verification_lean_diff_ledger_rep_51e6493a_u_kc5ed0740__nm_init) }

fn k_strata_verification_lean_diff_ledger_rep_51e6493a_u_kd1eb7a53__nm_init() -> Tstd_Tuple2_809a89e4 {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Big;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = Big::S(0i64);
return Tstd_Tuple2_809a89e4 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_verification_lean_diff_ledger_rep_51e6493a_u_kd1eb7a53() -> Tstd_Tuple2_809a89e4 { __nm_konst(1704569502449063751u64, "k_strata_verification_lean_diff_ledger_rep_51e6493a_u_kd1eb7a53", k_strata_verification_lean_diff_ledger_rep_51e6493a_u_kd1eb7a53__nm_init) }

fn k_strata_verification_lean_diff_ledger_rep_51e6493a_u_kdc4d3e54__nm_init() -> Tstd_Option_dc91a3d8 {
return Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
}

pub fn k_strata_verification_lean_diff_ledger_rep_51e6493a_u_kdc4d3e54() -> Tstd_Option_dc91a3d8 { __nm_konst(6623722590402120723u64, "k_strata_verification_lean_diff_ledger_rep_51e6493a_u_kdc4d3e54", k_strata_verification_lean_diff_ledger_rep_51e6493a_u_kdc4d3e54__nm_init) }

pub fn k_strata_verification_lean_diff_ledger_rep_51e6493a_u_l_5(mut cp_139: u8, mut a0: Arc<String>) -> Arc<String> {
let mut x_6: Big;
let mut t_7: Big;
let mut t_8: Arc<Vec<Big>>;
let mut t_9: Tstd_Tuple2_809a89e4;
let mut t_10: Tstd_Tuple2_809a89e4;
let mut t_12: u64;
let mut t_13: u64;
let mut t_26: Big;
let mut t_27: Big;
let mut t_28: u64;
let mut t_29: Arc<String>;
let mut x_30: Arc<Vec<Arc<String>>>;
let mut t_31: Big;
let mut t_32: Big;
let mut t_33: u8;
let mut r_101: Tstd_Option_fe180200;
let mut x_102: Tstd_Option_fe180200;
let mut r_137: Arc<String>;
let mut x_138: Arc<String>;
let mut r_140: Arc<String>;
x_6 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_7 = Big::S(0i64);
t_8 = k_std_array_range_b5e8a0dd_u(t_7, x_6.clone());
t_9 = k_strata_verification_lean_diff_ledger_rep_51e6493a_u_kd1eb7a53();
t_10 = t_9;
t_12 = 0u64;
t_13 = (t_8.len() as u64);
'l_L_14: loop {
__nm_tick("strata.verification.lean_diff.ledger_repeat");
let mut t_11: Big;
let mut t_15: Big;
let mut t_16: u8;
let mut t_17: u8;
let mut r_25: Tstd_Tuple2_809a89e4;
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = t_8[__nm_ix(t_12)].clone();
t_15 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_11.clone(), Big::S(0i64))) | (__nm_ble(t_15, t_11.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_repeat", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_16 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_11.clone())) as u64));
t_17 = (((t_16) == (32u8)) as u8);
if (t_17) != 0 {
r_25 = k_strata_verification_lean_diff_ledger_rep_51e6493a_u_l_5_o0(t_11, t_10, a0.clone());
} else {
r_25 = t_10;
}
t_10 = r_25;
t_12 = (t_12).wrapping_add(1u64);
}
t_26 = __nm_bsub(x_6, t_10.f_1.clone());
t_27 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_10.f_1.clone(), Big::S(0i64))) | (((__nm_blt(t_26.clone(), Big::S(0i64))) | (((__nm_blt(t_27.clone(), t_10.f_1.clone())) | (__nm_blt(__nm_bsub(t_27.clone(), t_10.f_1.clone()), t_26.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_repeat", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_28 = (((__nm_btos(t_10.f_1.clone())) as u64)).wrapping_add(((__nm_btos(t_26.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_10.f_1.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_28)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_repeat", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_29 = __nm_sslice(&*{a0.clone()}, ((__nm_btos(t_10.f_1)) as u64), ((__nm_btos(t_26)) as u64));
x_30 = { let mut __t = t_10.f_0; let __v = t_29; __nm_push("strata.verification.lean_diff.ledger_repeat", &mut __t, __v); __t };
t_31 = Big::S(2i64);
t_32 = __nm_bofu((((x_30.len() as u64)) as u128));
t_33 = __nm_blt(t_31, t_32);
if (t_33) != 0 {
r_101 = k_strata_verification_lean_diff_ledger_rep_51e6493a_u_l_5_o1(x_30.clone());
} else {
r_101 = k_strata_verification_lean_diff_ledger_rep_51e6493a_u_kc5ed0740();
}
x_102 = r_101;
{ let __nm_s = x_102;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fe180200::C0 => {
r_137 = a0.clone();
}
__nm_Tstd_Option_fe180200::C1(__f0) => {
let mut v_103: Big;
v_103 = __f0;
r_137 = k_strata_verification_lean_diff_ledger_rep_51e6493a_u_l_5_o2(v_103, x_30);
}
_ => {
__nm_trap();
}
}
}
x_138 = r_137;
if (cp_139) != 0 {
r_140 = a0;
} else {
r_140 = x_138;
}
return r_140;
}

pub fn k_strata_verification_lean_diff_ledger_rep_51e6493a_u_l_5_o0(mut t_11: Big, mut t_10: Tstd_Tuple2_809a89e4, mut a0: Arc<String>) -> Tstd_Tuple2_809a89e4 {
let mut t_18: Big;
let mut t_19: Big;
let mut t_20: u64;
let mut t_21: Arc<String>;
let mut t_22: Arc<Vec<Arc<String>>>;
let mut t_23: Big;
let mut t_24: Big;
let mut r_25: Tstd_Tuple2_809a89e4;
t_18 = __nm_bsub(t_11.clone(), t_10.f_1.clone());
t_19 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_10.f_1.clone(), Big::S(0i64))) | (((__nm_blt(t_18.clone(), Big::S(0i64))) | (((__nm_blt(t_19.clone(), t_10.f_1.clone())) | (__nm_blt(__nm_bsub(t_19.clone(), t_10.f_1.clone()), t_18.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_repeat", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_20 = (((__nm_btos(t_10.f_1.clone())) as u64)).wrapping_add(((__nm_btos(t_18.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_10.f_1.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_20)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_repeat", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_21 = __nm_sslice(&*{a0}, ((__nm_btos(t_10.f_1)) as u64), ((__nm_btos(t_18)) as u64));
t_22 = { let mut __t = t_10.f_0; let __v = t_21; __nm_push("strata.verification.lean_diff.ledger_repeat", &mut __t, __v); __t };
t_23 = Big::S(1i64);
t_24 = __nm_badd(t_11, t_23);
r_25 = Tstd_Tuple2_809a89e4 { f_0: t_22, f_1: t_24 };
return r_25;
}

pub fn k_strata_verification_lean_diff_ledger_rep_51e6493a_u_l_5_o1(mut x_30: Arc<Vec<Arc<String>>>) -> Tstd_Option_fe180200 {
let mut t_34: Big;
let mut t_35: Big;
let mut t_36: Arc<String>;
let mut t_37: Big;
let mut t_38: Big;
let mut x_39: u8;
let mut r_99: Tstd_Option_fe180200;
let mut x_100: Tstd_Option_fe180200;
let mut r_101: Tstd_Option_fe180200;
t_34 = Big::S(2i64);
t_35 = __nm_bofu((((x_30.len() as u64)) as u128));
if (((__nm_blt(t_34.clone(), Big::S(0i64))) | (__nm_ble(t_35, t_34.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_repeat", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_36 = x_30[__nm_ix(((__nm_btos(t_34)) as u64))].clone();
t_37 = __nm_bofu(((__nm_sblen(&*{t_36})) as u128));
t_38 = Big::S(0i64);
x_39 = __nm_beq(t_37, t_38);
if (x_39) != 0 {
r_99 = k_strata_verification_lean_diff_ledger_rep_51e6493a_u_kc5ed0740();
} else {
let mut t_40: Big;
let mut t_41: Big;
let mut t_42: Arc<String>;
let mut x_43: Big;
let mut t_44: Big;
let mut t_45: Big;
let mut t_46: Arc<String>;
let mut t_47: Big;
let mut t_48: Big;
let mut x_49: u8;
let mut x_50: u8;
let mut x_51: u8;
let mut t_52: u8;
let mut r_53: Big;
let mut x_54: Big;
let mut x_55: u8;
let mut t_56: u8;
let mut r_98: Tstd_Option_fe180200;
t_40 = Big::S(2i64);
t_41 = __nm_bofu((((x_30.len() as u64)) as u128));
if (((__nm_blt(t_40.clone(), Big::S(0i64))) | (__nm_ble(t_41, t_40.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_repeat", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_42 = x_30[__nm_ix(((__nm_btos(t_40)) as u64))].clone();
x_43 = __nm_bofu(((__nm_sblen(&*{t_42})) as u128));
t_44 = Big::S(2i64);
t_45 = __nm_bofu((((x_30.len() as u64)) as u128));
if (((__nm_blt(t_44.clone(), Big::S(0i64))) | (__nm_ble(t_45, t_44.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_repeat", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_46 = x_30[__nm_ix(((__nm_btos(t_44)) as u64))].clone();
t_47 = Big::S(0i64);
t_48 = __nm_bofu(((__nm_sblen(&*{t_46.clone()})) as u128));
if (((__nm_blt(t_47.clone(), Big::S(0i64))) | (__nm_ble(t_48, t_47.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_repeat", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
x_49 = __nm_sbat(&*{t_46}, ((__nm_btos(t_47)) as u64));
x_50 = (((x_49) == (45u8)) as u8);
x_51 = (((x_49) == (43u8)) as u8);
t_52 = ((x_50) | (x_51));
if (t_52) != 0 {
r_53 = Big::S(1i64);
} else {
r_53 = Big::S(0i64);
}
x_54 = r_53;
x_55 = __nm_blt(x_54.clone(), x_43.clone());
t_56 = ((x_55) ^ (1u8));
if (t_56) != 0 {
r_98 = k_strata_verification_lean_diff_ledger_rep_51e6493a_u_kc5ed0740();
} else {
let mut t_57: Arc<Vec<Big>>;
let mut t_58: Big;
let mut t_59: Tstd_Tuple2_1cc43dc5;
let mut t_60: Tstd_Tuple2_1cc43dc5;
let mut t_62: u64;
let mut t_63: u64;
let mut r_97: Tstd_Option_fe180200;
t_57 = k_std_array_range_b5e8a0dd_u(x_54, x_43);
t_58 = Big::S(0i64);
t_59 = Tstd_Tuple2_1cc43dc5 { f_0: 1u8, f_1: t_58 };
t_60 = t_59;
t_62 = 0u64;
t_63 = (t_57.len() as u64);
'l_L_64: loop {
__nm_tick("strata.verification.lean_diff.ledger_repeat");
let mut t_61: Big;
let mut t_65: Big;
let mut t_66: Big;
let mut t_67: Arc<String>;
let mut t_68: Big;
let mut t_69: u8;
let mut t_70: Big;
let mut t_71: Big;
let mut x_72: Big;
let mut t_73: Big;
let mut t_74: u8;
let mut t_75: u8;
let mut t_76: Big;
let mut t_77: u8;
let mut t_78: u8;
let mut t_79: u8;
let mut t_80: u8;
let mut t_81: Big;
let mut t_82: Big;
let mut t_83: Big;
if ((((t_62) >= (t_63)) as u8)) != 0 {
break 'l_L_64;
} else {
}
t_61 = t_57[__nm_ix(t_62)].clone();
t_65 = Big::S(2i64);
t_66 = __nm_bofu((((x_30.len() as u64)) as u128));
if (((__nm_blt(t_65.clone(), Big::S(0i64))) | (__nm_ble(t_66, t_65.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_repeat", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_67 = x_30[__nm_ix(((__nm_btos(t_65)) as u64))].clone();
t_68 = __nm_bofu(((__nm_sblen(&*{t_67.clone()})) as u128));
if (((__nm_blt(t_61.clone(), Big::S(0i64))) | (__nm_ble(t_68, t_61.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_repeat", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_69 = __nm_sbat(&*{t_67}, ((__nm_btos(t_61)) as u64));
t_70 = __nm_bofu(((t_69) as u128));
t_71 = Big::S(48i64);
x_72 = __nm_bsub(t_70, t_71);
t_73 = Big::S(0i64);
t_74 = __nm_blt(x_72.clone(), t_73);
t_75 = ((t_74) ^ (1u8));
t_76 = Big::S(9i64);
t_77 = __nm_blt(t_76, x_72.clone());
t_78 = ((t_77) ^ (1u8));
t_79 = ((t_75) & (t_78));
t_80 = ((t_60.f_0) & (t_79));
t_81 = Big::S(10i64);
t_82 = __nm_bmul(t_60.f_1, t_81);
t_83 = __nm_badd(t_82, x_72);
t_60 = Tstd_Tuple2_1cc43dc5 { f_0: t_80, f_1: t_83 };
t_62 = (t_62).wrapping_add(1u64);
}
if (t_60.f_0) != 0 {
let mut r_84: Big;
let mut x_85: Big;
let mut r_86: Big;
let mut t_87: Big;
let mut t_88: u8;
let mut t_89: u8;
let mut t_90: Big;
let mut r_91: Big;
let mut t_92: u8;
let mut t_93: u8;
let mut t_94: u8;
let mut r_96: Tstd_Option_fe180200;
if (x_50) != 0 {
r_84 = __nm_bneg(t_60.f_1.clone());
} else {
r_84 = t_60.f_1.clone();
}
x_85 = r_84;
if (x_50) != 0 {
r_86 = __nm_bneg(t_60.f_1.clone());
} else {
r_86 = t_60.f_1.clone();
}
t_87 = k_strata_verification_lean_diff_ledger_rep_51e6493a_u_k3230161b();
t_88 = __nm_blt(r_86, t_87);
t_89 = ((t_88) ^ (1u8));
t_90 = Big::S(9223372036854775807i64);
if (x_50) != 0 {
r_91 = __nm_bneg(t_60.f_1.clone());
} else {
r_91 = t_60.f_1.clone();
}
t_92 = __nm_blt(t_90, r_91);
t_93 = ((t_92) ^ (1u8));
t_94 = ((t_89) & (t_93));
if (t_94) != 0 {
let mut r_95: Big;
if (x_50) != 0 {
r_95 = __nm_bneg(t_60.f_1);
} else {
r_95 = t_60.f_1;
}
r_96 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C1(r_95)) };
} else {
r_96 = k_strata_verification_lean_diff_ledger_rep_51e6493a_u_kc5ed0740();
}
r_97 = r_96;
} else {
r_97 = k_strata_verification_lean_diff_ledger_rep_51e6493a_u_kc5ed0740();
}
r_98 = r_97;
}
r_99 = r_98;
}
x_100 = r_99;
r_101 = x_100;
return r_101;
}

pub fn k_strata_verification_lean_diff_ledger_rep_51e6493a_u_l_5_o2(mut v_103: Big, mut x_30: Arc<Vec<Arc<String>>>) -> Arc<String> {
let mut t_104: Big;
let mut t_105: Big;
let mut t_106: u8;
let mut r_108: Big;
let mut x_109: Big;
let mut t_110: Big;
let mut t_111: u8;
let mut t_112: u8;
let mut t_113: Big;
let mut t_114: u8;
let mut t_115: u8;
let mut t_116: u8;
let mut r_136: Arc<String>;
let mut r_137: Arc<String>;
t_104 = Big::S(1i64);
t_105 = __nm_bneg(t_104);
t_106 = __nm_beq(v_103.clone(), t_105);
if (t_106) != 0 {
r_108 = Big::S(2i64);
} else {
let mut t_107: Big;
t_107 = Big::S(1i64);
r_108 = __nm_badd(v_103, t_107);
}
x_109 = r_108;
t_110 = k_strata_verification_lean_diff_ledger_rep_51e6493a_u_k3230161b();
t_111 = __nm_blt(x_109.clone(), t_110);
t_112 = ((t_111) ^ (1u8));
t_113 = Big::S(9223372036854775807i64);
t_114 = __nm_blt(t_113, x_109.clone());
t_115 = ((t_114) ^ (1u8));
t_116 = ((t_112) & (t_115));
if (t_116) != 0 {
let mut t_117: Big;
let mut t_118: Arc<String>;
let mut t_119: Big;
let mut t_120: Arc<Vec<Arc<String>>>;
let mut t_121: Tstd_Option_ac72a09a;
let mut t_122: Tstd_Option_ac72a09a;
let mut t_124: u64;
let mut t_125: u64;
let mut r_133: Arc<String>;
let mut x_134: Arc<String>;
t_117 = Big::S(2i64);
t_118 = __nm_bdec(x_109);
t_119 = __nm_bofu((((x_30.len() as u64)) as u128));
if (((__nm_blt(t_117.clone(), Big::S(0i64))) | (__nm_ble(t_119, t_117.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_repeat", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_120 = { let mut __t = x_30; let __i = __nm_ix(((__nm_btos(t_117)) as u64)); let __v = t_118; __nm_set("strata.verification.lean_diff.ledger_repeat", &mut __t, __i, __v); __t };
t_121 = k_strata_verification_lean_diff_ledger_rep_51e6493a_u_k5e10419e();
t_122 = t_121;
t_124 = 0u64;
t_125 = (t_120.len() as u64);
'l_L_126: loop {
__nm_tick("strata.verification.lean_diff.ledger_repeat");
let mut t_123: Arc<String>;
let mut r_131: Tstd_Option_ac72a09a;
if ((((t_124) >= (t_125)) as u8)) != 0 {
break 'l_L_126;
} else {
}
t_123 = t_120[__nm_ix(t_124)].clone();
{ let __nm_s = t_122;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_131 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_123)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_127: Arc<String>;
let mut t_128: Arc<String>;
let mut t_129: Arc<String>;
let mut t_130: Arc<String>;
v_127 = __f0;
t_128 = k_strata_verification_lean_diff_ledger_rep_51e6493a_u_k551b720e();
t_129 = __nm_cat(v_127, &*{t_128});
t_130 = __nm_cat(t_129, &*{t_123});
r_131 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_130)) };
}
_ => {
__nm_trap();
}
}
}
t_122 = r_131;
t_124 = (t_124).wrapping_add(1u64);
}
{ let __nm_s = t_122;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_133 = k_strata_verification_lean_diff_ledger_rep_51e6493a_u_k4e004a47();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_132: Arc<String>;
v_132 = __f0;
r_133 = v_132;
}
_ => {
__nm_trap();
}
}
}
x_134 = r_133;
r_136 = x_134;
} else {
let mut r_135: Arc<String>;
__nm_fail("strata.verification.lean_diff.ledger_repeat", &*{Arc::new(String::from("attempt to add with overflow"))});
r_136 = r_135;
}
r_137 = r_136;
return r_137;
}

pub fn k_strata_verification_lean_diff_ledger_tx__7e1e810d(mut a0: Tstrata_verification_lean_diff_Lcg) -> Tstd_Tuple2_152e8e6e {
let mut t_0: Tstd_Tuple2_7557765a;
let mut t_1: u8;
let mut r_8: u64;
let mut x_9: u64;
let mut x_10: u64;
let mut t_11: Tstd_Tuple2_7557765a;
let mut t_12: u8;
let mut r_27: Tstrata_verification_lean_diff_Caller;
let mut x_28: Tstrata_verification_lean_diff_Caller;
let mut t_29: Tstd_Tuple2_7557765a;
let mut x_30: u8;
let mut t_31: Tstd_Tuple2_7557765a;
let mut t_32: u8;
let mut r_33: Arc<String>;
let mut x_34: Arc<String>;
let mut t_35: Tstd_Tuple2_7557765a;
let mut t_36: u8;
let mut r_43: Tstd_Tuple2_6bb4b856;
let mut r_60: Tstd_Tuple2_6bb4b856;
let mut t_61: Tstd_Tuple2_7557765a;
let mut t_62: u8;
let mut r_75: u64;
let mut x_76: u64;
let mut r_166: Tstd_Tuple2_5718d8bf;
let mut t_167: Tstd_Tuple2_7557765a;
let mut t_168: Tstd_Tuple2_96f9e85c;
let mut t_169: Arc<String>;
let mut t_170: Arc<String>;
let mut t_171: Arc<String>;
let mut t_172: Arc<String>;
let mut t_173: Tstrata_verification_lean_diff_OpKind;
let mut t_174: Tstd_Option_dc91a3d8;
let mut t_175: Tstrata_verification_lean_diff_Op;
t_0 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(a0, 20u64);
t_1 = (((t_0.f_0.clone()) == (0u64)) as u8);
if (t_1) != 0 {
r_8 = 3u64;
} else {
let mut t_2: u8;
let mut t_3: u8;
let mut t_4: u8;
let mut t_5: u8;
let mut t_6: u8;
let mut r_7: u64;
t_2 = (((t_0.f_0.clone()) < (1u64)) as u8);
t_3 = ((t_2) ^ (1u8));
t_4 = (((3u64) < (t_0.f_0)) as u8);
t_5 = ((t_4) ^ (1u8));
t_6 = ((t_3) & (t_5));
if (t_6) != 0 {
r_7 = 2u64;
} else {
r_7 = 1u64;
}
r_8 = r_7;
}
x_9 = r_8;
x_10 = k_strata_verification_lean_diff_home_of_1aea1bc5(x_9);
t_11 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_0.f_1, 20u64);
t_12 = (((t_11.f_0.clone()) == (0u64)) as u8);
if (t_12) != 0 {
r_27 = k_strata_verification_lean_diff_ledger_tx__7e1e810d_kf55e39b7();
} else {
r_27 = k_strata_verification_lean_diff_ledger_tx__7e1e810d_o0(t_11.clone(), x_10);
}
x_28 = r_27;
t_29 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_11.f_1, 5u64);
x_30 = (((t_29.f_0) == (0u64)) as u8);
t_31 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_29.f_1, 25u64);
t_32 = (((t_31.f_0) == (0u64)) as u8);
if (t_32) != 0 {
r_33 = k_strata_verification_lean_diff_ledger_tx__7e1e810d_k5fdb7e33();
} else {
r_33 = k_strata_verification_lean_diff_ledger_tx__7e1e810d_k856552f3();
}
x_34 = r_33;
t_35 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_31.f_1, 25u64);
t_36 = (((t_35.f_0) == (0u64)) as u8);
if (t_36) != 0 {
let mut t_37: Arc<String>;
t_37 = k_strata_verification_lean_diff_ledger_tx__7e1e810d_kf152d805();
r_43 = Tstd_Tuple2_6bb4b856 { f_0: t_37, f_1: t_35.f_1 };
} else {
let mut t_38: Tstd_Tuple2_7557765a;
let mut t_39: Arc<String>;
let mut t_40: Big;
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
t_38 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_35.f_1, 6u64);
t_39 = k_strata_verification_lean_diff_ledger_tx__7e1e810d_ka9f81db7();
t_40 = __nm_bofu(((t_38.f_0) as u128));
t_41 = __nm_bdec(t_40);
t_42 = __nm_cat(t_39, &*{t_41});
r_43 = Tstd_Tuple2_6bb4b856 { f_0: t_42, f_1: t_38.f_1 };
}
if (x_30) != 0 {
let mut t_44: Arc<String>;
t_44 = k_strata_verification_lean_diff_ledger_tx__7e1e810d_k7f17cfc9();
r_60 = Tstd_Tuple2_6bb4b856 { f_0: t_44, f_1: r_43.f_1 };
} else {
r_60 = k_strata_verification_lean_diff_ledger_tx__7e1e810d_o1(r_43.clone());
}
t_61 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(r_60.f_1, 10u64);
t_62 = (((t_61.f_0.clone()) == (0u64)) as u8);
if (t_62) != 0 {
r_75 = 3u64;
} else {
r_75 = k_strata_verification_lean_diff_ledger_tx__7e1e810d_o2(t_61.clone());
}
x_76 = r_75;
if (x_30) != 0 {
r_166 = k_strata_verification_lean_diff_ledger_tx__7e1e810d_o3(t_61, x_10, x_76);
} else {
r_166 = k_strata_verification_lean_diff_ledger_tx__7e1e810d_o4(t_61, x_76, x_10);
}
t_167 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(r_166.f_1, 12u64);
t_168 = k_strata_verification_lean_diff_ledger_tim_c17acb1e_u(t_167.f_1, t_167.f_0);
t_169 = k_strata_verification_lean_diff_ledger_tx__7e1e810d_kb2fd6fdc();
t_170 = __nm_cat(x_34, &*{t_169});
t_171 = __nm_cat(t_170, &*{r_43.f_0});
t_172 = __nm_cat(t_171, &*{r_60.f_0});
t_173 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C27(t_168.f_0, t_172, r_166.f_0)) };
t_174 = k_strata_verification_lean_diff_ledger_tx__7e1e810d_k9e89c398();
t_175 = Tstrata_verification_lean_diff_Op { f_0: x_9, f_1: x_28, f_2: 1u64, f_3: t_173, f_4: t_174 };
return Tstd_Tuple2_152e8e6e { f_0: t_175, f_1: t_168.f_1 };
}

fn k_strata_verification_lean_diff_ledger_tx__7e1e810d_k29c25bbf__nm_init() -> Arc<Vec<i64>> {
return Arc::new(Vec::<i64>::new());
}

pub fn k_strata_verification_lean_diff_ledger_tx__7e1e810d_k29c25bbf() -> Arc<Vec<i64>> { __nm_konst(14112863508468726509u64, "k_strata_verification_lean_diff_ledger_tx__7e1e810d_k29c25bbf", k_strata_verification_lean_diff_ledger_tx__7e1e810d_k29c25bbf__nm_init) }

pub fn k_strata_verification_lean_diff_ledger_tx__7e1e810d_o3(mut t_61: Tstd_Tuple2_7557765a, mut x_10: u64, mut x_76: u64) -> Tstd_Tuple2_5718d8bf {
let mut t_77: Tstd_Tuple2_7557765a;
let mut t_78: i64;
let mut t_79: Big;
let mut t_80: i64;
let mut x_81: i64;
let mut t_82: i64;
let mut t_83: Tstd_Tuple2_6bb4b856;
let mut t_84: Tstd_Tuple2_6bb4b856;
let mut t_85: Tstd_Tuple2_7557765a;
let mut t_86: u8;
let mut r_91: Arc<Vec<Arc<String>>>;
let mut r_166: Tstd_Tuple2_5718d8bf;
t_77 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_61.f_1, 60u64);
t_78 = ((t_77.f_0) as i64);
t_79 = Big::S(1i64);
if (((__nm_blt(t_79.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_79.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_tx_op", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_80 = ((__nm_btos(t_79)) as i64);
x_81 = (t_78).wrapping_add(t_80);
t_82 = ((0u64 as i64)).wrapping_sub(x_81);
t_83 = k_strata_verification_lean_diff_ledger_leg_9e5dbe50_u(t_77.f_1, x_10, x_76, t_82);
t_84 = k_strata_verification_lean_diff_ledger_leg_9e5dbe50_u(t_83.f_1, x_10, x_76, x_81);
t_85 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_84.f_1, 2u64);
t_86 = (((t_85.f_0) == (0u64)) as u8);
if (t_86) != 0 {
let mut t_87: Arc<Vec<Arc<String>>>;
let mut t_88: Arc<Vec<Arc<String>>>;
t_87 = k_strata_verification_lean_diff_ledger_tx__7e1e810d_k51535d2a();
t_88 = { let mut __t = t_87; let __v = t_83.f_0; __nm_push("strata.verification.lean_diff.ledger_tx_op", &mut __t, __v); __t };
r_91 = { let mut __t = t_88; let __v = t_84.f_0; __nm_push("strata.verification.lean_diff.ledger_tx_op", &mut __t, __v); __t };
} else {
let mut t_89: Arc<Vec<Arc<String>>>;
let mut t_90: Arc<Vec<Arc<String>>>;
t_89 = k_strata_verification_lean_diff_ledger_tx__7e1e810d_k51535d2a();
t_90 = { let mut __t = t_89; let __v = t_84.f_0; __nm_push("strata.verification.lean_diff.ledger_tx_op", &mut __t, __v); __t };
r_91 = { let mut __t = t_90; let __v = t_83.f_0; __nm_push("strata.verification.lean_diff.ledger_tx_op", &mut __t, __v); __t };
}
r_166 = Tstd_Tuple2_5718d8bf { f_0: r_91, f_1: t_85.f_1 };
return r_166;
}

pub fn k_strata_verification_lean_diff_ledger_tx__7e1e810d_o4(mut t_61: Tstd_Tuple2_7557765a, mut x_76: u64, mut x_10: u64) -> Tstd_Tuple2_5718d8bf {
let mut t_92: Tstd_Tuple2_7557765a;
let mut t_93: u8;
let mut r_106: u64;
let mut x_107: u64;
let mut x_108: Big;
let mut x_109: Arc<Vec<i64>>;
let mut t_110: Big;
let mut t_111: Big;
let mut t_112: Big;
let mut t_113: Arc<Vec<Big>>;
let mut t_114: Tstd_Tuple2_e627a190;
let mut t_115: Tstd_Tuple2_e627a190;
let mut t_117: u64;
let mut t_118: u64;
let mut t_126: Big;
let mut t_127: i64;
let mut t_128: i64;
let mut t_130: u64;
let mut t_131: u64;
let mut x_133: i64;
let mut t_134: Tstd_Tuple2_7557765a;
let mut t_135: i64;
let mut t_136: u8;
let mut r_139: i64;
let mut x_140: i64;
let mut x_141: Arc<Vec<i64>>;
let mut x_142: Arc<Vec<Arc<String>>>;
let mut t_143: Big;
let mut t_144: Big;
let mut t_145: Arc<Vec<Big>>;
let mut t_146: Tstd_Tuple2_15f49440;
let mut t_147: Tstd_Tuple2_15f49440;
let mut t_149: u64;
let mut t_150: u64;
let mut r_166: Tstd_Tuple2_5718d8bf;
t_92 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_61.f_1, 10u64);
t_93 = (((t_92.f_0.clone()) == (0u64)) as u8);
if (t_93) != 0 {
r_106 = 1u64;
} else {
let mut t_94: u8;
let mut t_95: u8;
let mut t_96: u8;
let mut t_97: u8;
let mut t_98: u8;
let mut r_105: u64;
t_94 = (((t_92.f_0.clone()) < (1u64)) as u8);
t_95 = ((t_94) ^ (1u8));
t_96 = (((6u64) < (t_92.f_0.clone())) as u8);
t_97 = ((t_96) ^ (1u8));
t_98 = ((t_95) & (t_97));
if (t_98) != 0 {
r_105 = 2u64;
} else {
let mut t_99: u8;
let mut t_100: u8;
let mut t_101: u8;
let mut t_102: u8;
let mut t_103: u8;
let mut r_104: u64;
t_99 = (((t_92.f_0.clone()) < (7u64)) as u8);
t_100 = ((t_99) ^ (1u8));
t_101 = (((8u64) < (t_92.f_0)) as u8);
t_102 = ((t_101) ^ (1u8));
t_103 = ((t_100) & (t_102));
if (t_103) != 0 {
r_104 = 3u64;
} else {
r_104 = 4u64;
}
r_105 = r_104;
}
r_106 = r_105;
}
x_107 = r_106;
x_108 = __nm_bofu(((x_107) as u128));
x_109 = k_strata_verification_lean_diff_ledger_tx__7e1e810d_k29c25bbf();
t_110 = Big::S(0i64);
t_111 = Big::S(1i64);
t_112 = __nm_bsub(x_108.clone(), t_111);
t_113 = k_std_array_range_b5e8a0dd_u(t_110, t_112);
t_114 = Tstd_Tuple2_e627a190 { f_0: t_92.f_1, f_1: x_109 };
t_115 = t_114;
t_117 = 0u64;
t_118 = (t_113.len() as u64);
'l_L_119: loop {
__nm_tick("strata.verification.lean_diff.ledger_tx_op");
let mut t_116: Big;
let mut t_120: Tstd_Tuple2_7557765a;
let mut t_121: i64;
let mut t_122: Big;
let mut t_123: i64;
let mut t_124: i64;
let mut x_125: Arc<Vec<i64>>;
if ((((t_117) >= (t_118)) as u8)) != 0 {
break 'l_L_119;
} else {
}
t_116 = t_113[__nm_ix(t_117)].clone();
t_120 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_115.f_0, 120u64);
t_121 = ((t_120.f_0) as i64);
t_122 = Big::S(60i64);
if (((__nm_blt(t_122.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_122.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_tx_op", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_123 = ((__nm_btos(t_122)) as i64);
t_124 = (t_121).wrapping_sub(t_123);
x_125 = { let mut __t = t_115.f_1; let __v = t_124; __nm_push("strata.verification.lean_diff.ledger_tx_op", &mut __t, __v); __t };
t_115 = Tstd_Tuple2_e627a190 { f_0: t_120.f_1, f_1: x_125 };
t_117 = (t_117).wrapping_add(1u64);
}
t_126 = Big::S(0i64);
if (((__nm_blt(t_126.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_126.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_tx_op", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_127 = ((__nm_btos(t_126)) as i64);
t_128 = t_127;
t_130 = 0u64;
t_131 = (t_115.f_1.len() as u64);
'l_L_132: loop {
__nm_tick("strata.verification.lean_diff.ledger_tx_op");
let mut t_129: i64;
if ((((t_130) >= (t_131)) as u8)) != 0 {
break 'l_L_132;
} else {
}
t_129 = t_115.f_1[__nm_ix(t_130)].clone();
t_128 = (t_128).wrapping_add(t_129);
t_130 = (t_130).wrapping_add(1u64);
}
x_133 = t_128;
t_134 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_115.f_0, 8u64);
t_135 = ((0u64 as i64)).wrapping_sub(x_133);
t_136 = (((t_134.f_0) == (0u64)) as u8);
if (t_136) != 0 {
let mut t_137: Big;
t_137 = Big::S(1i64);
if (((__nm_blt(t_137.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_137.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_tx_op", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
r_139 = ((__nm_btos(t_137)) as i64);
} else {
let mut t_138: Big;
t_138 = Big::S(0i64);
if (((__nm_blt(t_138.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_138.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_tx_op", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
r_139 = ((__nm_btos(t_138)) as i64);
}
x_140 = (t_135).wrapping_add(r_139);
x_141 = { let mut __t = t_115.f_1; let __v = x_140; __nm_push("strata.verification.lean_diff.ledger_tx_op", &mut __t, __v); __t };
x_142 = k_strata_verification_lean_diff_ledger_tx__7e1e810d_k51535d2a();
t_143 = Big::S(0i64);
t_144 = __nm_bofu((((x_141.len() as u64)) as u128));
t_145 = k_std_array_range_b5e8a0dd_u(t_143, t_144);
t_146 = Tstd_Tuple2_15f49440 { f_0: t_134.f_1, f_1: x_142 };
t_147 = t_146;
t_149 = 0u64;
t_150 = (t_145.len() as u64);
'l_L_151: loop {
__nm_tick("strata.verification.lean_diff.ledger_tx_op");
let mut t_148: Big;
let mut t_152: Big;
let mut x_153: i64;
let mut t_154: Big;
let mut t_155: Big;
let mut t_156: u8;
let mut t_157: Big;
let mut t_158: u8;
let mut t_159: u8;
let mut r_163: Tstd_Tuple2_7557765a;
let mut t_164: Tstd_Tuple2_6bb4b856;
let mut x_165: Arc<Vec<Arc<String>>>;
if ((((t_149) >= (t_150)) as u8)) != 0 {
break 'l_L_151;
} else {
}
t_148 = t_145[__nm_ix(t_149)].clone();
t_152 = __nm_bofu((((x_141.len() as u64)) as u128));
if (((__nm_blt(t_148.clone(), Big::S(0i64))) | (__nm_ble(t_152, t_148.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_tx_op", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_153 = x_141[__nm_ix(((__nm_btos(t_148.clone())) as u64))].clone();
t_154 = Big::S(1i64);
t_155 = __nm_badd(t_148, t_154);
t_156 = __nm_beq(t_155, x_108.clone());
t_157 = Big::S(1i64);
t_158 = __nm_blt(t_157, x_108.clone());
t_159 = ((t_156) & (t_158));
if (t_159) != 0 {
let mut t_160: Tstd_Tuple2_7557765a;
let mut t_161: u8;
let mut r_162: u64;
t_160 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_147.f_0, 10u64);
t_161 = (((t_160.f_0) == (0u64)) as u8);
if (t_161) != 0 {
r_162 = 4u64;
} else {
r_162 = x_76;
}
r_163 = Tstd_Tuple2_7557765a { f_0: r_162, f_1: t_160.f_1 };
} else {
r_163 = Tstd_Tuple2_7557765a { f_0: x_76, f_1: t_147.f_0 };
}
t_164 = k_strata_verification_lean_diff_ledger_leg_9e5dbe50_u(r_163.f_1, x_10, r_163.f_0, x_153);
x_165 = { let mut __t = t_147.f_1; let __v = t_164.f_0; __nm_push("strata.verification.lean_diff.ledger_tx_op", &mut __t, __v); __t };
t_147 = Tstd_Tuple2_15f49440 { f_0: t_164.f_1, f_1: x_165 };
t_149 = (t_149).wrapping_add(1u64);
}
r_166 = Tstd_Tuple2_5718d8bf { f_0: t_147.f_1, f_1: t_147.f_0 };
return r_166;
}

pub fn k_strata_verification_lean_diff_ledger_tx__97c8d372_u(mut a0: Tstrata_verification_lean_diff_Lcg, mut a1: Tstrata_verification_lean_diff_Op, mut a2: i64, mut a3: Arc<String>, mut a4: Arc<Vec<Arc<String>>>) -> Tstd_Tuple2_152e8e6e {
let mut t_0: Tstd_Tuple2_7557765a;
let mut x_1: u8;
let mut t_2: Big;
let mut t_3: i64;
let mut t_4: i64;
let mut t_5: Big;
let mut t_152: Arc<dyn Fn(Big) -> Arc<String>>;
let mut t_153: Arc<Vec<Arc<String>>>;
let mut t_154: Tstrata_verification_lean_diff_OpKind;
let mut t_155: Tstd_Option_dc91a3d8;
let mut t_156: Tstrata_verification_lean_diff_Op;
t_0 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(a0, 2u64);
x_1 = (((t_0.f_0) == (0u64)) as u8);
t_2 = Big::S(3600000i64);
if (((__nm_blt(t_2.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_2.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_tx_repeat", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_3 = ((__nm_btos(t_2)) as i64);
t_4 = (a2).wrapping_add(t_3);
t_5 = __nm_bofu((((a4.len() as u64)) as u128));
t_152 = { let __c0 = a4; let __c1 = x_1; (Arc::new(move |_a0: Big| -> Arc<String> { k_strata_verification_lean_diff_ledger_tx__97c8d372_u_l_6(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Big) -> Arc<String>>) };
t_153 = k_std_array_tabulate_359b5a43_u(t_5, t_152);
t_154 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C27(t_4, a3, t_153)) };
t_155 = k_strata_verification_lean_diff_ledger_tx__97c8d372_u_k6abee12e();
t_156 = Tstrata_verification_lean_diff_Op { f_0: a1.f_0, f_1: a1.f_1, f_2: a1.f_2, f_3: t_154, f_4: t_155 };
return Tstd_Tuple2_152e8e6e { f_0: t_156, f_1: t_0.f_1 };
}

fn k_strata_verification_lean_diff_ledger_tx__97c8d372_u_k006eac91__nm_init() -> Tstd_Option_fe180200 {
return Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C0) };
}

pub fn k_strata_verification_lean_diff_ledger_tx__97c8d372_u_k006eac91() -> Tstd_Option_fe180200 { __nm_konst(1883313341939930429u64, "k_strata_verification_lean_diff_ledger_tx__97c8d372_u_k006eac91", k_strata_verification_lean_diff_ledger_tx__97c8d372_u_k006eac91__nm_init) }

fn k_strata_verification_lean_diff_ledger_tx__97c8d372_u_k45aae3f9__nm_init() -> Big {
let mut t_0: Big;
t_0 = __nm_blit("9223372036854775808");
return __nm_bneg(t_0);
}

pub fn k_strata_verification_lean_diff_ledger_tx__97c8d372_u_k45aae3f9() -> Big { __nm_konst(2023962422394539503u64, "k_strata_verification_lean_diff_ledger_tx__97c8d372_u_k45aae3f9", k_strata_verification_lean_diff_ledger_tx__97c8d372_u_k45aae3f9__nm_init) }

fn k_strata_verification_lean_diff_ledger_tx__97c8d372_u_k645f3ff2__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_verification_lean_diff_ledger_tx__97c8d372_u_k645f3ff2() -> Tstd_Option_ac72a09a { __nm_konst(16838511811410513993u64, "k_strata_verification_lean_diff_ledger_tx__97c8d372_u_k645f3ff2", k_strata_verification_lean_diff_ledger_tx__97c8d372_u_k645f3ff2__nm_init) }

fn k_strata_verification_lean_diff_ledger_tx__97c8d372_u_k6abee12e__nm_init() -> Tstd_Option_dc91a3d8 {
return Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
}

pub fn k_strata_verification_lean_diff_ledger_tx__97c8d372_u_k6abee12e() -> Tstd_Option_dc91a3d8 { __nm_konst(7779082751988707134u64, "k_strata_verification_lean_diff_ledger_tx__97c8d372_u_k6abee12e", k_strata_verification_lean_diff_ledger_tx__97c8d372_u_k6abee12e__nm_init) }

fn k_strata_verification_lean_diff_ledger_tx__97c8d372_u_kbbf1d6f9__nm_init() -> Tstd_Tuple2_809a89e4 {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Big;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = Big::S(0i64);
return Tstd_Tuple2_809a89e4 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_verification_lean_diff_ledger_tx__97c8d372_u_kbbf1d6f9() -> Tstd_Tuple2_809a89e4 { __nm_konst(5110291870229712240u64, "k_strata_verification_lean_diff_ledger_tx__97c8d372_u_kbbf1d6f9", k_strata_verification_lean_diff_ledger_tx__97c8d372_u_kbbf1d6f9__nm_init) }

fn k_strata_verification_lean_diff_ledger_tx__97c8d372_u_kf2543429__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_verification_lean_diff_ledger_tx__97c8d372_u_kf2543429() -> Arc<String> { __nm_konst(5173697924359516064u64, "k_strata_verification_lean_diff_ledger_tx__97c8d372_u_kf2543429", k_strata_verification_lean_diff_ledger_tx__97c8d372_u_kf2543429__nm_init) }

fn k_strata_verification_lean_diff_ledger_tx__97c8d372_u_kfb30f669__nm_init() -> Arc<String> {
return Arc::new(String::from(" "));
}

pub fn k_strata_verification_lean_diff_ledger_tx__97c8d372_u_kfb30f669() -> Arc<String> { __nm_konst(13044628334139489863u64, "k_strata_verification_lean_diff_ledger_tx__97c8d372_u_kfb30f669", k_strata_verification_lean_diff_ledger_tx__97c8d372_u_kfb30f669__nm_init) }

pub fn k_strata_verification_lean_diff_ledger_tx__97c8d372_u_l_6(mut cp_7: Arc<Vec<Arc<String>>>, mut cp_147: u8, mut a0: Big) -> Arc<String> {
let mut t_8: Big;
let mut x_9: Arc<String>;
let mut x_10: Big;
let mut t_11: Big;
let mut t_12: Arc<Vec<Big>>;
let mut t_13: Tstd_Tuple2_809a89e4;
let mut t_14: Tstd_Tuple2_809a89e4;
let mut t_16: u64;
let mut t_17: u64;
let mut t_30: Big;
let mut t_31: Big;
let mut t_32: u64;
let mut t_33: Arc<String>;
let mut x_34: Arc<Vec<Arc<String>>>;
let mut t_35: Big;
let mut t_36: Big;
let mut t_37: u8;
let mut r_105: Tstd_Option_fe180200;
let mut x_106: Tstd_Option_fe180200;
let mut r_145: Arc<String>;
let mut x_146: Arc<String>;
let mut t_148: Big;
let mut t_149: u8;
let mut t_150: u8;
let mut r_151: Arc<String>;
t_8 = __nm_bofu((((cp_7.len() as u64)) as u128));
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_ble(t_8, a0.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_tx_repeat", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_9 = {cp_7}[__nm_ix(((__nm_btos(a0.clone())) as u64))].clone();
x_10 = __nm_bofu(((__nm_sblen(&*{x_9.clone()})) as u128));
t_11 = Big::S(0i64);
t_12 = k_std_array_range_b5e8a0dd_u(t_11, x_10.clone());
t_13 = k_strata_verification_lean_diff_ledger_tx__97c8d372_u_kbbf1d6f9();
t_14 = t_13;
t_16 = 0u64;
t_17 = (t_12.len() as u64);
'l_L_18: loop {
__nm_tick("strata.verification.lean_diff.ledger_tx_repeat");
let mut t_15: Big;
let mut t_19: Big;
let mut t_20: u8;
let mut t_21: u8;
let mut r_29: Tstd_Tuple2_809a89e4;
if ((((t_16) >= (t_17)) as u8)) != 0 {
break 'l_L_18;
} else {
}
t_15 = t_12[__nm_ix(t_16)].clone();
t_19 = __nm_bofu(((__nm_sblen(&*{x_9.clone()})) as u128));
if (((__nm_blt(t_15.clone(), Big::S(0i64))) | (__nm_ble(t_19, t_15.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_tx_repeat", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_20 = __nm_sbat(&*{x_9.clone()}, ((__nm_btos(t_15.clone())) as u64));
t_21 = (((t_20) == (32u8)) as u8);
if (t_21) != 0 {
r_29 = k_strata_verification_lean_diff_ledger_tx__97c8d372_u_l_6_o0(t_15, t_14, x_9.clone());
} else {
r_29 = t_14;
}
t_14 = r_29;
t_16 = (t_16).wrapping_add(1u64);
}
t_30 = __nm_bsub(x_10, t_14.f_1.clone());
t_31 = __nm_bofu(((__nm_sblen(&*{x_9.clone()})) as u128));
if (((__nm_blt(t_14.f_1.clone(), Big::S(0i64))) | (((__nm_blt(t_30.clone(), Big::S(0i64))) | (((__nm_blt(t_31.clone(), t_14.f_1.clone())) | (__nm_blt(__nm_bsub(t_31.clone(), t_14.f_1.clone()), t_30.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_tx_repeat", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_32 = (((__nm_btos(t_14.f_1.clone())) as u64)).wrapping_add(((__nm_btos(t_30.clone())) as u64));
if ((((((__nm_sbound(&*{x_9.clone()}, ((__nm_btos(t_14.f_1.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_9.clone()}, t_32)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_tx_repeat", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_33 = __nm_sslice(&*{x_9.clone()}, ((__nm_btos(t_14.f_1)) as u64), ((__nm_btos(t_30)) as u64));
x_34 = { let mut __t = t_14.f_0; let __v = t_33; __nm_push("strata.verification.lean_diff.ledger_tx_repeat", &mut __t, __v); __t };
t_35 = Big::S(2i64);
t_36 = __nm_bofu((((x_34.len() as u64)) as u128));
t_37 = __nm_blt(t_35, t_36);
if (t_37) != 0 {
r_105 = k_strata_verification_lean_diff_ledger_tx__97c8d372_u_l_6_o1(x_34.clone());
} else {
r_105 = k_strata_verification_lean_diff_ledger_tx__97c8d372_u_k006eac91();
}
x_106 = r_105;
{ let __nm_s = x_106;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fe180200::C0 => {
r_145 = x_9.clone();
}
__nm_Tstd_Option_fe180200::C1(__f0) => {
let mut v_107: Big;
v_107 = __f0;
r_145 = k_strata_verification_lean_diff_ledger_tx__97c8d372_u_l_6_o2(a0.clone(), v_107, x_34);
}
_ => {
__nm_trap();
}
}
}
x_146 = r_145;
t_148 = Big::S(1i64);
t_149 = __nm_blt(t_148, a0);
t_150 = ((cp_147) | (t_149));
if (t_150) != 0 {
r_151 = x_9;
} else {
r_151 = x_146;
}
return r_151;
}

pub fn k_strata_verification_lean_diff_ledger_tx__97c8d372_u_l_6_o0(mut t_15: Big, mut t_14: Tstd_Tuple2_809a89e4, mut x_9: Arc<String>) -> Tstd_Tuple2_809a89e4 {
let mut t_22: Big;
let mut t_23: Big;
let mut t_24: u64;
let mut t_25: Arc<String>;
let mut t_26: Arc<Vec<Arc<String>>>;
let mut t_27: Big;
let mut t_28: Big;
let mut r_29: Tstd_Tuple2_809a89e4;
t_22 = __nm_bsub(t_15.clone(), t_14.f_1.clone());
t_23 = __nm_bofu(((__nm_sblen(&*{x_9.clone()})) as u128));
if (((__nm_blt(t_14.f_1.clone(), Big::S(0i64))) | (((__nm_blt(t_22.clone(), Big::S(0i64))) | (((__nm_blt(t_23.clone(), t_14.f_1.clone())) | (__nm_blt(__nm_bsub(t_23.clone(), t_14.f_1.clone()), t_22.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_tx_repeat", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_24 = (((__nm_btos(t_14.f_1.clone())) as u64)).wrapping_add(((__nm_btos(t_22.clone())) as u64));
if ((((((__nm_sbound(&*{x_9.clone()}, ((__nm_btos(t_14.f_1.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_9.clone()}, t_24)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_tx_repeat", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_25 = __nm_sslice(&*{x_9}, ((__nm_btos(t_14.f_1)) as u64), ((__nm_btos(t_22)) as u64));
t_26 = { let mut __t = t_14.f_0; let __v = t_25; __nm_push("strata.verification.lean_diff.ledger_tx_repeat", &mut __t, __v); __t };
t_27 = Big::S(1i64);
t_28 = __nm_badd(t_15, t_27);
r_29 = Tstd_Tuple2_809a89e4 { f_0: t_26, f_1: t_28 };
return r_29;
}

pub fn k_strata_verification_lean_diff_ledger_tx__97c8d372_u_l_6_o1(mut x_34: Arc<Vec<Arc<String>>>) -> Tstd_Option_fe180200 {
let mut t_38: Big;
let mut t_39: Big;
let mut t_40: Arc<String>;
let mut t_41: Big;
let mut t_42: Big;
let mut x_43: u8;
let mut r_103: Tstd_Option_fe180200;
let mut x_104: Tstd_Option_fe180200;
let mut r_105: Tstd_Option_fe180200;
t_38 = Big::S(2i64);
t_39 = __nm_bofu((((x_34.len() as u64)) as u128));
if (((__nm_blt(t_38.clone(), Big::S(0i64))) | (__nm_ble(t_39, t_38.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_tx_repeat", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_40 = x_34[__nm_ix(((__nm_btos(t_38)) as u64))].clone();
t_41 = __nm_bofu(((__nm_sblen(&*{t_40})) as u128));
t_42 = Big::S(0i64);
x_43 = __nm_beq(t_41, t_42);
if (x_43) != 0 {
r_103 = k_strata_verification_lean_diff_ledger_tx__97c8d372_u_k006eac91();
} else {
let mut t_44: Big;
let mut t_45: Big;
let mut t_46: Arc<String>;
let mut x_47: Big;
let mut t_48: Big;
let mut t_49: Big;
let mut t_50: Arc<String>;
let mut t_51: Big;
let mut t_52: Big;
let mut x_53: u8;
let mut x_54: u8;
let mut x_55: u8;
let mut t_56: u8;
let mut r_57: Big;
let mut x_58: Big;
let mut x_59: u8;
let mut t_60: u8;
let mut r_102: Tstd_Option_fe180200;
t_44 = Big::S(2i64);
t_45 = __nm_bofu((((x_34.len() as u64)) as u128));
if (((__nm_blt(t_44.clone(), Big::S(0i64))) | (__nm_ble(t_45, t_44.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_tx_repeat", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_46 = x_34[__nm_ix(((__nm_btos(t_44)) as u64))].clone();
x_47 = __nm_bofu(((__nm_sblen(&*{t_46})) as u128));
t_48 = Big::S(2i64);
t_49 = __nm_bofu((((x_34.len() as u64)) as u128));
if (((__nm_blt(t_48.clone(), Big::S(0i64))) | (__nm_ble(t_49, t_48.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_tx_repeat", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_50 = x_34[__nm_ix(((__nm_btos(t_48)) as u64))].clone();
t_51 = Big::S(0i64);
t_52 = __nm_bofu(((__nm_sblen(&*{t_50.clone()})) as u128));
if (((__nm_blt(t_51.clone(), Big::S(0i64))) | (__nm_ble(t_52, t_51.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_tx_repeat", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
x_53 = __nm_sbat(&*{t_50}, ((__nm_btos(t_51)) as u64));
x_54 = (((x_53) == (45u8)) as u8);
x_55 = (((x_53) == (43u8)) as u8);
t_56 = ((x_54) | (x_55));
if (t_56) != 0 {
r_57 = Big::S(1i64);
} else {
r_57 = Big::S(0i64);
}
x_58 = r_57;
x_59 = __nm_blt(x_58.clone(), x_47.clone());
t_60 = ((x_59) ^ (1u8));
if (t_60) != 0 {
r_102 = k_strata_verification_lean_diff_ledger_tx__97c8d372_u_k006eac91();
} else {
let mut t_61: Arc<Vec<Big>>;
let mut t_62: Big;
let mut t_63: Tstd_Tuple2_1cc43dc5;
let mut t_64: Tstd_Tuple2_1cc43dc5;
let mut t_66: u64;
let mut t_67: u64;
let mut r_101: Tstd_Option_fe180200;
t_61 = k_std_array_range_b5e8a0dd_u(x_58, x_47);
t_62 = Big::S(0i64);
t_63 = Tstd_Tuple2_1cc43dc5 { f_0: 1u8, f_1: t_62 };
t_64 = t_63;
t_66 = 0u64;
t_67 = (t_61.len() as u64);
'l_L_68: loop {
__nm_tick("strata.verification.lean_diff.ledger_tx_repeat");
let mut t_65: Big;
let mut t_69: Big;
let mut t_70: Big;
let mut t_71: Arc<String>;
let mut t_72: Big;
let mut t_73: u8;
let mut t_74: Big;
let mut t_75: Big;
let mut x_76: Big;
let mut t_77: Big;
let mut t_78: u8;
let mut t_79: u8;
let mut t_80: Big;
let mut t_81: u8;
let mut t_82: u8;
let mut t_83: u8;
let mut t_84: u8;
let mut t_85: Big;
let mut t_86: Big;
let mut t_87: Big;
if ((((t_66) >= (t_67)) as u8)) != 0 {
break 'l_L_68;
} else {
}
t_65 = t_61[__nm_ix(t_66)].clone();
t_69 = Big::S(2i64);
t_70 = __nm_bofu((((x_34.len() as u64)) as u128));
if (((__nm_blt(t_69.clone(), Big::S(0i64))) | (__nm_ble(t_70, t_69.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_tx_repeat", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_71 = x_34[__nm_ix(((__nm_btos(t_69)) as u64))].clone();
t_72 = __nm_bofu(((__nm_sblen(&*{t_71.clone()})) as u128));
if (((__nm_blt(t_65.clone(), Big::S(0i64))) | (__nm_ble(t_72, t_65.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_tx_repeat", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_73 = __nm_sbat(&*{t_71}, ((__nm_btos(t_65)) as u64));
t_74 = __nm_bofu(((t_73) as u128));
t_75 = Big::S(48i64);
x_76 = __nm_bsub(t_74, t_75);
t_77 = Big::S(0i64);
t_78 = __nm_blt(x_76.clone(), t_77);
t_79 = ((t_78) ^ (1u8));
t_80 = Big::S(9i64);
t_81 = __nm_blt(t_80, x_76.clone());
t_82 = ((t_81) ^ (1u8));
t_83 = ((t_79) & (t_82));
t_84 = ((t_64.f_0) & (t_83));
t_85 = Big::S(10i64);
t_86 = __nm_bmul(t_64.f_1, t_85);
t_87 = __nm_badd(t_86, x_76);
t_64 = Tstd_Tuple2_1cc43dc5 { f_0: t_84, f_1: t_87 };
t_66 = (t_66).wrapping_add(1u64);
}
if (t_64.f_0) != 0 {
let mut r_88: Big;
let mut x_89: Big;
let mut r_90: Big;
let mut t_91: Big;
let mut t_92: u8;
let mut t_93: u8;
let mut t_94: Big;
let mut r_95: Big;
let mut t_96: u8;
let mut t_97: u8;
let mut t_98: u8;
let mut r_100: Tstd_Option_fe180200;
if (x_54) != 0 {
r_88 = __nm_bneg(t_64.f_1.clone());
} else {
r_88 = t_64.f_1.clone();
}
x_89 = r_88;
if (x_54) != 0 {
r_90 = __nm_bneg(t_64.f_1.clone());
} else {
r_90 = t_64.f_1.clone();
}
t_91 = k_strata_verification_lean_diff_ledger_tx__97c8d372_u_k45aae3f9();
t_92 = __nm_blt(r_90, t_91);
t_93 = ((t_92) ^ (1u8));
t_94 = Big::S(9223372036854775807i64);
if (x_54) != 0 {
r_95 = __nm_bneg(t_64.f_1.clone());
} else {
r_95 = t_64.f_1.clone();
}
t_96 = __nm_blt(t_94, r_95);
t_97 = ((t_96) ^ (1u8));
t_98 = ((t_93) & (t_97));
if (t_98) != 0 {
let mut r_99: Big;
if (x_54) != 0 {
r_99 = __nm_bneg(t_64.f_1);
} else {
r_99 = t_64.f_1;
}
r_100 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C1(r_99)) };
} else {
r_100 = k_strata_verification_lean_diff_ledger_tx__97c8d372_u_k006eac91();
}
r_101 = r_100;
} else {
r_101 = k_strata_verification_lean_diff_ledger_tx__97c8d372_u_k006eac91();
}
r_102 = r_101;
}
r_103 = r_102;
}
x_104 = r_103;
r_105 = x_104;
return r_105;
}

pub fn k_strata_verification_lean_diff_ledger_tx__97c8d372_u_l_6_o2(mut a0: Big, mut v_107: Big, mut x_34: Arc<Vec<Arc<String>>>) -> Arc<String> {
let mut t_108: Big;
let mut t_109: u8;
let mut r_112: Big;
let mut x_113: Big;
let mut t_114: Big;
let mut t_115: u8;
let mut t_116: u8;
let mut t_117: Big;
let mut t_118: u8;
let mut t_119: u8;
let mut t_120: u8;
let mut r_144: Arc<String>;
let mut r_145: Arc<String>;
t_108 = Big::S(0i64);
t_109 = __nm_beq(a0.clone(), t_108);
if (t_109) != 0 {
let mut t_110: Big;
t_110 = Big::S(1i64);
r_112 = __nm_badd(v_107, t_110);
} else {
let mut t_111: Big;
t_111 = Big::S(1i64);
r_112 = __nm_bsub(v_107, t_111);
}
x_113 = r_112;
t_114 = k_strata_verification_lean_diff_ledger_tx__97c8d372_u_k45aae3f9();
t_115 = __nm_blt(x_113.clone(), t_114);
t_116 = ((t_115) ^ (1u8));
t_117 = Big::S(9223372036854775807i64);
t_118 = __nm_blt(t_117, x_113.clone());
t_119 = ((t_118) ^ (1u8));
t_120 = ((t_116) & (t_119));
if (t_120) != 0 {
let mut t_121: Big;
let mut t_122: Arc<String>;
let mut t_123: Big;
let mut t_124: Arc<Vec<Arc<String>>>;
let mut t_125: Tstd_Option_ac72a09a;
let mut t_126: Tstd_Option_ac72a09a;
let mut t_128: u64;
let mut t_129: u64;
let mut r_137: Arc<String>;
let mut x_138: Arc<String>;
t_121 = Big::S(2i64);
t_122 = __nm_bdec(x_113);
t_123 = __nm_bofu((((x_34.len() as u64)) as u128));
if (((__nm_blt(t_121.clone(), Big::S(0i64))) | (__nm_ble(t_123, t_121.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.ledger_tx_repeat", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_124 = { let mut __t = x_34; let __i = __nm_ix(((__nm_btos(t_121)) as u64)); let __v = t_122; __nm_set("strata.verification.lean_diff.ledger_tx_repeat", &mut __t, __i, __v); __t };
t_125 = k_strata_verification_lean_diff_ledger_tx__97c8d372_u_k645f3ff2();
t_126 = t_125;
t_128 = 0u64;
t_129 = (t_124.len() as u64);
'l_L_130: loop {
__nm_tick("strata.verification.lean_diff.ledger_tx_repeat");
let mut t_127: Arc<String>;
let mut r_135: Tstd_Option_ac72a09a;
if ((((t_128) >= (t_129)) as u8)) != 0 {
break 'l_L_130;
} else {
}
t_127 = t_124[__nm_ix(t_128)].clone();
{ let __nm_s = t_126;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_135 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_127)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_131: Arc<String>;
let mut t_132: Arc<String>;
let mut t_133: Arc<String>;
let mut t_134: Arc<String>;
v_131 = __f0;
t_132 = k_strata_verification_lean_diff_ledger_tx__97c8d372_u_kfb30f669();
t_133 = __nm_cat(v_131, &*{t_132});
t_134 = __nm_cat(t_133, &*{t_127});
r_135 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_134)) };
}
_ => {
__nm_trap();
}
}
}
t_126 = r_135;
t_128 = (t_128).wrapping_add(1u64);
}
{ let __nm_s = t_126;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_137 = k_strata_verification_lean_diff_ledger_tx__97c8d372_u_kf2543429();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_136: Arc<String>;
v_136 = __f0;
r_137 = v_136;
}
_ => {
__nm_trap();
}
}
}
x_138 = r_137;
r_144 = x_138;
} else {
let mut t_139: Big;
let mut t_140: u8;
let mut r_143: Arc<String>;
t_139 = Big::S(0i64);
t_140 = __nm_beq(a0, t_139);
if (t_140) != 0 {
let mut r_141: Arc<String>;
__nm_fail("strata.verification.lean_diff.ledger_tx_repeat", &*{Arc::new(String::from("attempt to add with overflow"))});
r_143 = r_141;
} else {
let mut r_142: Arc<String>;
__nm_fail("strata.verification.lean_diff.ledger_tx_repeat", &*{Arc::new(String::from("attempt to subtract with overflow"))});
r_143 = r_142;
}
r_144 = r_143;
}
r_145 = r_144;
return r_145;
}

pub fn k_strata_verification_lean_diff_read_calle_caf3b7f9_u(mut a0: Tstrata_verification_lean_diff_Lcg, mut a1: u64) -> Tstd_Tuple2_3af57891 {
let mut t_0: Tstd_Tuple2_7557765a;
let mut t_1: u8;
let mut r_35: Tstrata_verification_lean_diff_Caller;
t_0 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(a0, 20u64);
t_1 = (((t_0.f_0.clone()) == (0u64)) as u8);
if (t_1) != 0 {
r_35 = k_strata_verification_lean_diff_read_calle_caf3b7f9_u_ke279e185();
} else {
let mut t_2: u8;
let mut t_3: u8;
let mut t_4: u8;
let mut t_5: u8;
let mut t_6: u8;
let mut r_34: Tstrata_verification_lean_diff_Caller;
t_2 = (((t_0.f_0.clone()) < (1u64)) as u8);
t_3 = ((t_2) ^ (1u8));
t_4 = (((2u64) < (t_0.f_0.clone())) as u8);
t_5 = ((t_4) ^ (1u8));
t_6 = ((t_3) & (t_5));
if (t_6) != 0 {
r_34 = k_strata_verification_lean_diff_read_calle_caf3b7f9_u_k658bc4e8();
} else {
let mut t_7: u8;
let mut r_33: Tstrata_verification_lean_diff_Caller;
t_7 = (((t_0.f_0.clone()) == (3u64)) as u8);
if (t_7) != 0 {
r_33 = k_strata_verification_lean_diff_read_calle_caf3b7f9_u_ke60e00e9();
} else {
let mut t_8: u8;
let mut r_32: Tstrata_verification_lean_diff_Caller;
t_8 = (((t_0.f_0.clone()) == (4u64)) as u8);
if (t_8) != 0 {
let mut t_9: u8;
let mut r_10: u64;
t_9 = (((a1) == (100u64)) as u8);
if (t_9) != 0 {
r_10 = 201u64;
} else {
r_10 = 101u64;
}
r_32 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(r_10)) };
} else {
let mut t_11: u8;
let mut t_12: u8;
let mut t_13: u8;
let mut t_14: u8;
let mut t_15: u8;
let mut r_31: Tstrata_verification_lean_diff_Caller;
t_11 = (((t_0.f_0.clone()) < (5u64)) as u8);
t_12 = ((t_11) ^ (1u8));
t_13 = (((7u64) < (t_0.f_0.clone())) as u8);
t_14 = ((t_13) ^ (1u8));
t_15 = ((t_12) & (t_14));
if (t_15) != 0 {
r_31 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(a1)) };
} else {
let mut t_16: u8;
let mut t_17: u8;
let mut t_18: u8;
let mut t_19: u8;
let mut t_20: u8;
let mut r_30: Tstrata_verification_lean_diff_Caller;
t_16 = (((t_0.f_0.clone()) < (8u64)) as u8);
t_17 = ((t_16) ^ (1u8));
t_18 = (((10u64) < (t_0.f_0.clone())) as u8);
t_19 = ((t_18) ^ (1u8));
t_20 = ((t_17) & (t_19));
if (t_20) != 0 {
let mut t_21: u64;
t_21 = (a1).wrapping_add(1u64);
r_30 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(t_21)) };
} else {
let mut t_22: u8;
let mut t_23: u8;
let mut t_24: u8;
let mut t_25: u8;
let mut t_26: u8;
let mut r_29: Tstrata_verification_lean_diff_Caller;
t_22 = (((t_0.f_0.clone()) < (11u64)) as u8);
t_23 = ((t_22) ^ (1u8));
t_24 = (((15u64) < (t_0.f_0)) as u8);
t_25 = ((t_24) ^ (1u8));
t_26 = ((t_23) & (t_25));
if (t_26) != 0 {
let mut t_27: u64;
t_27 = (a1).wrapping_add(2u64);
r_29 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(t_27)) };
} else {
let mut t_28: u64;
t_28 = (a1).wrapping_add(3u64);
r_29 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(t_28)) };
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
return Tstd_Tuple2_3af57891 { f_0: r_35, f_1: t_0.f_1 };
}

fn k_strata_verification_lean_diff_read_calle_caf3b7f9_u_k658bc4e8__nm_init() -> Tstrata_verification_lean_diff_Caller {
return Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C2) };
}

pub fn k_strata_verification_lean_diff_read_calle_caf3b7f9_u_k658bc4e8() -> Tstrata_verification_lean_diff_Caller { __nm_konst(18023537871380688852u64, "k_strata_verification_lean_diff_read_calle_caf3b7f9_u_k658bc4e8", k_strata_verification_lean_diff_read_calle_caf3b7f9_u_k658bc4e8__nm_init) }

fn k_strata_verification_lean_diff_read_calle_caf3b7f9_u_ke279e185__nm_init() -> Tstrata_verification_lean_diff_Caller {
return Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C1) };
}

pub fn k_strata_verification_lean_diff_read_calle_caf3b7f9_u_ke279e185() -> Tstrata_verification_lean_diff_Caller { __nm_konst(5740878964557432250u64, "k_strata_verification_lean_diff_read_calle_caf3b7f9_u_ke279e185", k_strata_verification_lean_diff_read_calle_caf3b7f9_u_ke279e185__nm_init) }

fn k_strata_verification_lean_diff_read_calle_caf3b7f9_u_ke60e00e9__nm_init() -> Tstrata_verification_lean_diff_Caller {
return Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(999u64)) };
}

pub fn k_strata_verification_lean_diff_read_calle_caf3b7f9_u_ke60e00e9() -> Tstrata_verification_lean_diff_Caller { __nm_konst(16345835318951460803u64, "k_strata_verification_lean_diff_read_calle_caf3b7f9_u_ke60e00e9", k_strata_verification_lean_diff_read_calle_caf3b7f9_u_ke60e00e9__nm_init) }

pub fn k_strata_verification_lean_diff_search_op_493b7ed4(mut a0: Tstrata_verification_lean_diff_Lcg) -> Tstd_Tuple2_152e8e6e {
let mut t_0: Tstd_Tuple2_7557765a;
let mut t_1: u8;
let mut r_8: u64;
let mut x_9: u64;
let mut t_10: u64;
let mut t_11: Tstd_Tuple2_3af57891;
let mut t_12: Tstd_Tuple2_7557765a;
let mut t_13: u8;
let mut r_20: Arc<String>;
let mut x_21: Arc<String>;
let mut t_22: Tstd_Tuple2_7557765a;
let mut t_23: u8;
let mut r_57: Tstd_Tuple2_5718d8bf;
let mut t_58: Tstd_Tuple2_7557765a;
let mut t_59: u8;
let mut r_79: Tstd_Tuple2_5718d8bf;
let mut t_80: Tstrata_verification_lean_diff_OpKind;
let mut t_81: Tstd_Option_dc91a3d8;
let mut t_82: Tstrata_verification_lean_diff_Op;
t_0 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(a0, 12u64);
t_1 = (((t_0.f_0.clone()) == (0u64)) as u8);
if (t_1) != 0 {
r_8 = 3u64;
} else {
let mut t_2: u8;
let mut t_3: u8;
let mut t_4: u8;
let mut t_5: u8;
let mut t_6: u8;
let mut r_7: u64;
t_2 = (((t_0.f_0.clone()) < (1u64)) as u8);
t_3 = ((t_2) ^ (1u8));
t_4 = (((2u64) < (t_0.f_0)) as u8);
t_5 = ((t_4) ^ (1u8));
t_6 = ((t_3) & (t_5));
if (t_6) != 0 {
r_7 = 2u64;
} else {
r_7 = 1u64;
}
r_8 = r_7;
}
x_9 = r_8;
t_10 = k_strata_verification_lean_diff_home_of_1aea1bc5(x_9);
t_11 = k_strata_verification_lean_diff_read_calle_caf3b7f9_u(t_0.f_1, t_10);
t_12 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_11.f_1, 8u64);
t_13 = (((t_12.f_0.clone()) == (0u64)) as u8);
if (t_13) != 0 {
r_20 = k_strata_verification_lean_diff_search_op_493b7ed4_k3ad912fd();
} else {
let mut t_14: u8;
let mut r_19: Arc<String>;
t_14 = (((t_12.f_0.clone()) == (1u64)) as u8);
if (t_14) != 0 {
r_19 = k_strata_verification_lean_diff_search_op_493b7ed4_k2993e0eb();
} else {
let mut t_15: u8;
let mut r_18: Arc<String>;
t_15 = (((t_12.f_0.clone()) == (2u64)) as u8);
if (t_15) != 0 {
r_18 = k_strata_verification_lean_diff_search_op_493b7ed4_k20c25c83();
} else {
let mut t_16: u8;
let mut r_17: Arc<String>;
t_16 = (((t_12.f_0) == (3u64)) as u8);
if (t_16) != 0 {
r_17 = k_strata_verification_lean_diff_search_op_493b7ed4_k36f3a990();
} else {
r_17 = k_strata_verification_lean_diff_search_op_493b7ed4_k499714a8();
}
r_18 = r_17;
}
r_19 = r_18;
}
r_20 = r_19;
}
x_21 = r_20;
t_22 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_12.f_1, 12u64);
t_23 = (((t_22.f_0.clone()) == (0u64)) as u8);
if (t_23) != 0 {
let mut t_24: Arc<Vec<Arc<String>>>;
t_24 = k_strata_verification_lean_diff_search_op_493b7ed4_k92399492();
r_57 = Tstd_Tuple2_5718d8bf { f_0: t_24, f_1: t_22.f_1 };
} else {
let mut t_25: u8;
let mut r_56: Tstd_Tuple2_5718d8bf;
t_25 = (((t_22.f_0.clone()) == (1u64)) as u8);
if (t_25) != 0 {
let mut t_26: Arc<Vec<Arc<String>>>;
t_26 = k_strata_verification_lean_diff_search_op_493b7ed4_k6fb3135f();
r_56 = Tstd_Tuple2_5718d8bf { f_0: t_26, f_1: t_22.f_1 };
} else {
let mut t_27: u8;
let mut r_55: Tstd_Tuple2_5718d8bf;
t_27 = (((t_22.f_0) == (2u64)) as u8);
if (t_27) != 0 {
let mut t_28: Arc<Vec<Arc<String>>>;
let mut t_29: Big;
let mut t_30: Big;
let mut t_31: Arc<Vec<Big>>;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
let mut t_35: u64;
let mut t_36: u64;
let mut t_39: Arc<Vec<Arc<String>>>;
t_28 = k_strata_verification_lean_diff_search_op_493b7ed4_k92399492();
t_29 = Big::S(0i64);
t_30 = Big::S(201i64);
t_31 = k_std_array_range_b5e8a0dd_u(t_29, t_30);
t_32 = k_strata_verification_lean_diff_search_op_493b7ed4_k1a4fbbb1();
t_33 = t_32;
t_35 = 0u64;
t_36 = (t_31.len() as u64);
'l_L_37: loop {
__nm_tick("strata.verification.lean_diff.search_op");
let mut t_34: Big;
let mut t_38: Arc<String>;
if ((((t_35) >= (t_36)) as u8)) != 0 {
break 'l_L_37;
} else {
}
t_34 = t_31[__nm_ix(t_35)].clone();
t_38 = k_strata_verification_lean_diff_search_op_493b7ed4_kdbe62d95();
t_33 = __nm_cat(t_33, &*{t_38});
t_35 = (t_35).wrapping_add(1u64);
}
t_39 = { let mut __t = t_28; let __v = t_33; __nm_push("strata.verification.lean_diff.search_op", &mut __t, __v); __t };
r_55 = Tstd_Tuple2_5718d8bf { f_0: t_39, f_1: t_22.f_1 };
} else {
let mut t_40: Tstd_Tuple2_7557765a;
let mut x_41: Arc<Vec<Arc<String>>>;
let mut t_42: Big;
let mut t_43: u64;
let mut t_44: Big;
let mut t_45: Arc<Vec<Big>>;
let mut t_46: Tstd_Tuple2_15f49440;
let mut t_47: Tstd_Tuple2_15f49440;
let mut t_49: u64;
let mut t_50: u64;
t_40 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_22.f_1, 2u64);
x_41 = k_strata_verification_lean_diff_search_op_493b7ed4_k92399492();
t_42 = Big::S(0i64);
t_43 = (1u64).wrapping_add(t_40.f_0);
t_44 = __nm_bofu(((t_43) as u128));
t_45 = k_std_array_range_b5e8a0dd_u(t_42, t_44);
t_46 = Tstd_Tuple2_15f49440 { f_0: t_40.f_1, f_1: x_41 };
t_47 = t_46;
t_49 = 0u64;
t_50 = (t_45.len() as u64);
'l_L_51: loop {
__nm_tick("strata.verification.lean_diff.search_op");
let mut t_48: Big;
let mut t_52: Arc<Vec<Arc<String>>>;
let mut t_53: Tstd_Tuple2_6bb4b856;
let mut x_54: Arc<Vec<Arc<String>>>;
if ((((t_49) >= (t_50)) as u8)) != 0 {
break 'l_L_51;
} else {
}
t_48 = t_45[__nm_ix(t_49)].clone();
t_52 = k_strata_verification_lean_diff_search_op_493b7ed4_kfcc125cb();
t_53 = k_strata_verification_lean_diff_Lcg_pick_01f2e795_u(t_47.f_0, t_52);
x_54 = { let mut __t = t_47.f_1; let __v = t_53.f_0; __nm_push("strata.verification.lean_diff.search_op", &mut __t, __v); __t };
t_47 = Tstd_Tuple2_15f49440 { f_0: t_53.f_1, f_1: x_54 };
t_49 = (t_49).wrapping_add(1u64);
}
r_55 = Tstd_Tuple2_5718d8bf { f_0: t_47.f_1, f_1: t_47.f_0 };
}
r_56 = r_55;
}
r_57 = r_56;
}
t_58 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(r_57.f_1, 10u64);
t_59 = (((t_58.f_0.clone()) == (0u64)) as u8);
if (t_59) != 0 {
let mut t_60: Arc<Vec<Arc<String>>>;
t_60 = k_strata_verification_lean_diff_search_op_493b7ed4_k920703bf();
r_79 = Tstd_Tuple2_5718d8bf { f_0: t_60, f_1: t_58.f_1 };
} else {
let mut t_61: u8;
let mut r_78: Tstd_Tuple2_5718d8bf;
t_61 = (((t_58.f_0.clone()) == (1u64)) as u8);
if (t_61) != 0 {
let mut t_62: Arc<Vec<Arc<String>>>;
t_62 = k_strata_verification_lean_diff_search_op_493b7ed4_k9f66d3ec();
r_78 = Tstd_Tuple2_5718d8bf { f_0: t_62, f_1: t_58.f_1 };
} else {
let mut t_63: u8;
let mut t_64: u8;
let mut t_65: u8;
let mut t_66: u8;
let mut t_67: u8;
let mut r_77: Tstd_Tuple2_5718d8bf;
t_63 = (((t_58.f_0.clone()) < (2u64)) as u8);
t_64 = ((t_63) ^ (1u8));
t_65 = (((5u64) < (t_58.f_0)) as u8);
t_66 = ((t_65) ^ (1u8));
t_67 = ((t_64) & (t_66));
if (t_67) != 0 {
let mut t_68: Tstd_Tuple2_7557765a;
let mut t_69: Arc<Vec<Arc<String>>>;
let mut t_70: Arc<String>;
let mut t_71: u64;
let mut t_72: Big;
let mut t_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Arc<Vec<Arc<String>>>;
t_68 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_58.f_1, 3u64);
t_69 = k_strata_verification_lean_diff_search_op_493b7ed4_k92399492();
t_70 = k_strata_verification_lean_diff_search_op_493b7ed4_k458e3571();
t_71 = (1u64).wrapping_add(t_68.f_0);
t_72 = __nm_bofu(((t_71) as u128));
t_73 = __nm_bdec(t_72);
t_74 = __nm_cat(t_70, &*{t_73});
t_75 = { let mut __t = t_69; let __v = t_74; __nm_push("strata.verification.lean_diff.search_op", &mut __t, __v); __t };
r_77 = Tstd_Tuple2_5718d8bf { f_0: t_75, f_1: t_68.f_1 };
} else {
let mut t_76: Arc<Vec<Arc<String>>>;
t_76 = k_strata_verification_lean_diff_search_op_493b7ed4_k92399492();
r_77 = Tstd_Tuple2_5718d8bf { f_0: t_76, f_1: t_58.f_1 };
}
r_78 = r_77;
}
r_79 = r_78;
}
t_80 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C21(x_21, r_57.f_0, r_79.f_0)) };
t_81 = k_strata_verification_lean_diff_search_op_493b7ed4_ka6dbd43d();
t_82 = Tstrata_verification_lean_diff_Op { f_0: x_9, f_1: t_11.f_0, f_2: 1u64, f_3: t_80, f_4: t_81 };
return Tstd_Tuple2_152e8e6e { f_0: t_82, f_1: r_79.f_1 };
}

fn k_strata_verification_lean_diff_search_op_493b7ed4_k1a4fbbb1__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_verification_lean_diff_search_op_493b7ed4_k1a4fbbb1() -> Arc<String> { __nm_konst(17540876805750464800u64, "k_strata_verification_lean_diff_search_op_493b7ed4_k1a4fbbb1", k_strata_verification_lean_diff_search_op_493b7ed4_k1a4fbbb1__nm_init) }

fn k_strata_verification_lean_diff_search_op_493b7ed4_k20c25c83__nm_init() -> Arc<String> {
return Arc::new(String::from("2"));
}

pub fn k_strata_verification_lean_diff_search_op_493b7ed4_k20c25c83() -> Arc<String> { __nm_konst(1352729922084192609u64, "k_strata_verification_lean_diff_search_op_493b7ed4_k20c25c83", k_strata_verification_lean_diff_search_op_493b7ed4_k20c25c83__nm_init) }

fn k_strata_verification_lean_diff_search_op_493b7ed4_k2993e0eb__nm_init() -> Arc<String> {
return Arc::new(String::from("9"));
}

pub fn k_strata_verification_lean_diff_search_op_493b7ed4_k2993e0eb() -> Arc<String> { __nm_konst(2943368520429617316u64, "k_strata_verification_lean_diff_search_op_493b7ed4_k2993e0eb", k_strata_verification_lean_diff_search_op_493b7ed4_k2993e0eb__nm_init) }

fn k_strata_verification_lean_diff_search_op_493b7ed4_k36f3a990__nm_init() -> Arc<String> {
return Arc::new(String::from("4"));
}

pub fn k_strata_verification_lean_diff_search_op_493b7ed4_k36f3a990() -> Arc<String> { __nm_konst(9696904247365057808u64, "k_strata_verification_lean_diff_search_op_493b7ed4_k36f3a990", k_strata_verification_lean_diff_search_op_493b7ed4_k36f3a990__nm_init) }

fn k_strata_verification_lean_diff_search_op_493b7ed4_k3ad912fd__nm_init() -> Arc<String> {
return Arc::new(String::from("*"));
}

pub fn k_strata_verification_lean_diff_search_op_493b7ed4_k3ad912fd() -> Arc<String> { __nm_konst(14492467729369012003u64, "k_strata_verification_lean_diff_search_op_493b7ed4_k3ad912fd", k_strata_verification_lean_diff_search_op_493b7ed4_k3ad912fd__nm_init) }

fn k_strata_verification_lean_diff_search_op_493b7ed4_k458e3571__nm_init() -> Arc<String> {
return Arc::new(String::from("page="));
}

pub fn k_strata_verification_lean_diff_search_op_493b7ed4_k458e3571() -> Arc<String> { __nm_konst(17746697761080318984u64, "k_strata_verification_lean_diff_search_op_493b7ed4_k458e3571", k_strata_verification_lean_diff_search_op_493b7ed4_k458e3571__nm_init) }

fn k_strata_verification_lean_diff_search_op_493b7ed4_k499714a8__nm_init() -> Arc<String> {
return Arc::new(String::from("1"));
}

pub fn k_strata_verification_lean_diff_search_op_493b7ed4_k499714a8() -> Arc<String> { __nm_konst(8580994097962952188u64, "k_strata_verification_lean_diff_search_op_493b7ed4_k499714a8", k_strata_verification_lean_diff_search_op_493b7ed4_k499714a8__nm_init) }

fn k_strata_verification_lean_diff_search_op_493b7ed4_k6fb3135f__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_2: Arc<Vec<Arc<String>>>;
let mut t_3: Arc<Vec<Arc<String>>>;
let mut t_4: Arc<Vec<Arc<String>>>;
let mut t_5: Arc<Vec<Arc<String>>>;
let mut t_6: Arc<Vec<Arc<String>>>;
let mut t_7: Arc<Vec<Arc<String>>>;
let mut t_8: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("a")); __nm_push("strata.verification.lean_diff.search_op", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("b")); __nm_push("strata.verification.lean_diff.search_op", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = Arc::new(String::from("c")); __nm_push("strata.verification.lean_diff.search_op", &mut __t, __v); __t };
t_4 = { let mut __t = t_3; let __v = Arc::new(String::from("d")); __nm_push("strata.verification.lean_diff.search_op", &mut __t, __v); __t };
t_5 = { let mut __t = t_4; let __v = Arc::new(String::from("e")); __nm_push("strata.verification.lean_diff.search_op", &mut __t, __v); __t };
t_6 = { let mut __t = t_5; let __v = Arc::new(String::from("f")); __nm_push("strata.verification.lean_diff.search_op", &mut __t, __v); __t };
t_7 = { let mut __t = t_6; let __v = Arc::new(String::from("g")); __nm_push("strata.verification.lean_diff.search_op", &mut __t, __v); __t };
t_8 = { let mut __t = t_7; let __v = Arc::new(String::from("h")); __nm_push("strata.verification.lean_diff.search_op", &mut __t, __v); __t };
return { let mut __t = t_8; let __v = Arc::new(String::from("i")); __nm_push("strata.verification.lean_diff.search_op", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_diff_search_op_493b7ed4_k6fb3135f() -> Arc<Vec<Arc<String>>> { __nm_konst(14658901835463785994u64, "k_strata_verification_lean_diff_search_op_493b7ed4_k6fb3135f", k_strata_verification_lean_diff_search_op_493b7ed4_k6fb3135f__nm_init) }

fn k_strata_verification_lean_diff_search_op_493b7ed4_k920703bf__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = Arc::new(String::from("page=0")); __nm_push("strata.verification.lean_diff.search_op", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_diff_search_op_493b7ed4_k920703bf() -> Arc<Vec<Arc<String>>> { __nm_konst(8497352061537467381u64, "k_strata_verification_lean_diff_search_op_493b7ed4_k920703bf", k_strata_verification_lean_diff_search_op_493b7ed4_k920703bf__nm_init) }

fn k_strata_verification_lean_diff_search_op_493b7ed4_k92399492__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_verification_lean_diff_search_op_493b7ed4_k92399492() -> Arc<Vec<Arc<String>>> { __nm_konst(14285133478423842062u64, "k_strata_verification_lean_diff_search_op_493b7ed4_k92399492", k_strata_verification_lean_diff_search_op_493b7ed4_k92399492__nm_init) }

fn k_strata_verification_lean_diff_search_op_493b7ed4_k9f66d3ec__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = Arc::new(String::from("page=201")); __nm_push("strata.verification.lean_diff.search_op", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_diff_search_op_493b7ed4_k9f66d3ec() -> Arc<Vec<Arc<String>>> { __nm_konst(1950648292484288147u64, "k_strata_verification_lean_diff_search_op_493b7ed4_k9f66d3ec", k_strata_verification_lean_diff_search_op_493b7ed4_k9f66d3ec__nm_init) }

fn k_strata_verification_lean_diff_search_op_493b7ed4_ka6dbd43d__nm_init() -> Tstd_Option_dc91a3d8 {
return Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
}

pub fn k_strata_verification_lean_diff_search_op_493b7ed4_ka6dbd43d() -> Tstd_Option_dc91a3d8 { __nm_konst(4059498857844681011u64, "k_strata_verification_lean_diff_search_op_493b7ed4_ka6dbd43d", k_strata_verification_lean_diff_search_op_493b7ed4_ka6dbd43d__nm_init) }

fn k_strata_verification_lean_diff_search_op_493b7ed4_kdbe62d95__nm_init() -> Arc<String> {
return Arc::new(String::from("a"));
}

pub fn k_strata_verification_lean_diff_search_op_493b7ed4_kdbe62d95() -> Arc<String> { __nm_konst(6376548201023707060u64, "k_strata_verification_lean_diff_search_op_493b7ed4_kdbe62d95", k_strata_verification_lean_diff_search_op_493b7ed4_kdbe62d95__nm_init) }

fn k_strata_verification_lean_diff_search_op_493b7ed4_kfcc125cb__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_2: Arc<Vec<Arc<String>>>;
let mut t_3: Arc<Vec<Arc<String>>>;
let mut t_4: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("oak")); __nm_push("strata.verification.lean_diff.search_op", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("ash")); __nm_push("strata.verification.lean_diff.search_op", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = Arc::new(String::from("elm")); __nm_push("strata.verification.lean_diff.search_op", &mut __t, __v); __t };
t_4 = { let mut __t = t_3; let __v = Arc::new(String::from("fir")); __nm_push("strata.verification.lean_diff.search_op", &mut __t, __v); __t };
return { let mut __t = t_4; let __v = Arc::new(String::from("yew")); __nm_push("strata.verification.lean_diff.search_op", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_diff_search_op_493b7ed4_kfcc125cb() -> Arc<Vec<Arc<String>>> { __nm_konst(1135112117114084379u64, "k_strata_verification_lean_diff_search_op_493b7ed4_kfcc125cb", k_strata_verification_lean_diff_search_op_493b7ed4_kfcc125cb__nm_init) }

pub fn k_strata_verification_lean_diff_setting_le_7cb6d118(mut a0: Tstrata_verification_lean_diff_Lcg) -> Tstd_Tuple2_6bb4b856 {
let mut t_0: Tstd_Tuple2_7557765a;
let mut t_1: u8;
let mut r_14: Arc<String>;
t_0 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(a0, 10u64);
t_1 = (((t_0.f_0.clone()) == (0u64)) as u8);
if (t_1) != 0 {
r_14 = k_strata_verification_lean_diff_setting_le_7cb6d118_k5d8546de();
} else {
let mut t_2: u8;
let mut t_3: u8;
let mut t_4: u8;
let mut t_5: u8;
let mut t_6: u8;
let mut r_13: Arc<String>;
t_2 = (((t_0.f_0.clone()) < (1u64)) as u8);
t_3 = ((t_2) ^ (1u8));
t_4 = (((3u64) < (t_0.f_0.clone())) as u8);
t_5 = ((t_4) ^ (1u8));
t_6 = ((t_3) & (t_5));
if (t_6) != 0 {
r_13 = k_strata_verification_lean_diff_setting_le_7cb6d118_k5117ad0a();
} else {
let mut t_7: u8;
let mut t_8: u8;
let mut t_9: u8;
let mut t_10: u8;
let mut t_11: u8;
let mut r_12: Arc<String>;
t_7 = (((t_0.f_0.clone()) < (4u64)) as u8);
t_8 = ((t_7) ^ (1u8));
t_9 = (((6u64) < (t_0.f_0)) as u8);
t_10 = ((t_9) ^ (1u8));
t_11 = ((t_8) & (t_10));
if (t_11) != 0 {
r_12 = k_strata_verification_lean_diff_setting_le_7cb6d118_kf9c648f0();
} else {
r_12 = k_strata_verification_lean_diff_setting_le_7cb6d118_k3a040459();
}
r_13 = r_12;
}
r_14 = r_13;
}
return Tstd_Tuple2_6bb4b856 { f_0: r_14, f_1: t_0.f_1 };
}

fn k_strata_verification_lean_diff_setting_le_7cb6d118_k3a040459__nm_init() -> Arc<String> {
return Arc::new(String::from("person"));
}

pub fn k_strata_verification_lean_diff_setting_le_7cb6d118_k3a040459() -> Arc<String> { __nm_konst(14872006239019409700u64, "k_strata_verification_lean_diff_setting_le_7cb6d118_k3a040459", k_strata_verification_lean_diff_setting_le_7cb6d118_k3a040459__nm_init) }

fn k_strata_verification_lean_diff_setting_le_7cb6d118_k5117ad0a__nm_init() -> Arc<String> {
return Arc::new(String::from("tenant"));
}

pub fn k_strata_verification_lean_diff_setting_le_7cb6d118_k5117ad0a() -> Arc<String> { __nm_konst(5127346034776522761u64, "k_strata_verification_lean_diff_setting_le_7cb6d118_k5117ad0a", k_strata_verification_lean_diff_setting_le_7cb6d118_k5117ad0a__nm_init) }

fn k_strata_verification_lean_diff_setting_le_7cb6d118_k5d8546de__nm_init() -> Arc<String> {
return Arc::new(String::from("platform"));
}

pub fn k_strata_verification_lean_diff_setting_le_7cb6d118_k5d8546de() -> Arc<String> { __nm_konst(11921210325882839061u64, "k_strata_verification_lean_diff_setting_le_7cb6d118_k5d8546de", k_strata_verification_lean_diff_setting_le_7cb6d118_k5d8546de__nm_init) }

fn k_strata_verification_lean_diff_setting_le_7cb6d118_kf9c648f0__nm_init() -> Arc<String> {
return Arc::new(String::from("team"));
}

pub fn k_strata_verification_lean_diff_setting_le_7cb6d118_kf9c648f0() -> Arc<String> { __nm_konst(18281488614302783078u64, "k_strata_verification_lean_diff_setting_le_7cb6d118_kf9c648f0", k_strata_verification_lean_diff_setting_le_7cb6d118_kf9c648f0__nm_init) }

pub fn k_strata_verification_lean_diff_setting_na_981cad64(mut a0: Tstrata_verification_lean_diff_Lcg) -> Tstd_Tuple2_6bb4b856 {
let mut t_0: Tstd_Tuple2_7557765a;
let mut t_1: u8;
let mut r_28: Arc<String>;
t_0 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(a0, 14u64);
t_1 = (((t_0.f_0.clone()) == (0u64)) as u8);
if (t_1) != 0 {
r_28 = k_strata_verification_lean_diff_setting_na_981cad64_k52bfdcaa();
} else {
let mut t_2: u8;
let mut t_3: u8;
let mut t_4: u8;
let mut t_5: u8;
let mut t_6: u8;
let mut r_27: Arc<String>;
t_2 = (((t_0.f_0.clone()) < (1u64)) as u8);
t_3 = ((t_2) ^ (1u8));
t_4 = (((2u64) < (t_0.f_0.clone())) as u8);
t_5 = ((t_4) ^ (1u8));
t_6 = ((t_3) & (t_5));
if (t_6) != 0 {
r_27 = k_strata_verification_lean_diff_setting_na_981cad64_k17f43405();
} else {
let mut t_7: u8;
let mut t_8: u8;
let mut t_9: u8;
let mut t_10: u8;
let mut t_11: u8;
let mut r_26: Arc<String>;
t_7 = (((t_0.f_0.clone()) < (3u64)) as u8);
t_8 = ((t_7) ^ (1u8));
t_9 = (((4u64) < (t_0.f_0.clone())) as u8);
t_10 = ((t_9) ^ (1u8));
t_11 = ((t_8) & (t_10));
if (t_11) != 0 {
r_26 = k_strata_verification_lean_diff_setting_na_981cad64_k1aac43e5();
} else {
let mut t_12: u8;
let mut t_13: u8;
let mut t_14: u8;
let mut t_15: u8;
let mut t_16: u8;
let mut r_25: Arc<String>;
t_12 = (((t_0.f_0.clone()) < (5u64)) as u8);
t_13 = ((t_12) ^ (1u8));
t_14 = (((6u64) < (t_0.f_0.clone())) as u8);
t_15 = ((t_14) ^ (1u8));
t_16 = ((t_13) & (t_15));
if (t_16) != 0 {
r_25 = k_strata_verification_lean_diff_setting_na_981cad64_k405ec0d1();
} else {
let mut t_17: u8;
let mut r_24: Arc<String>;
t_17 = (((t_0.f_0.clone()) == (7u64)) as u8);
if (t_17) != 0 {
r_24 = k_strata_verification_lean_diff_setting_na_981cad64_k11eb849d();
} else {
let mut t_18: u8;
let mut t_19: u8;
let mut t_20: u8;
let mut t_21: u8;
let mut t_22: u8;
let mut r_23: Arc<String>;
t_18 = (((t_0.f_0.clone()) < (8u64)) as u8);
t_19 = ((t_18) ^ (1u8));
t_20 = (((9u64) < (t_0.f_0)) as u8);
t_21 = ((t_20) ^ (1u8));
t_22 = ((t_19) & (t_21));
if (t_22) != 0 {
r_23 = k_strata_verification_lean_diff_setting_na_981cad64_keb83a1af();
} else {
r_23 = k_strata_verification_lean_diff_setting_na_981cad64_k1250615d();
}
r_24 = r_23;
}
r_25 = r_24;
}
r_26 = r_25;
}
r_27 = r_26;
}
r_28 = r_27;
}
return Tstd_Tuple2_6bb4b856 { f_0: r_28, f_1: t_0.f_1 };
}

fn k_strata_verification_lean_diff_setting_na_981cad64_k11eb849d__nm_init() -> Arc<String> {
return Arc::new(String::from("banner"));
}

pub fn k_strata_verification_lean_diff_setting_na_981cad64_k11eb849d() -> Arc<String> { __nm_konst(6282343292083334262u64, "k_strata_verification_lean_diff_setting_na_981cad64_k11eb849d", k_strata_verification_lean_diff_setting_na_981cad64_k11eb849d__nm_init) }

fn k_strata_verification_lean_diff_setting_na_981cad64_k1250615d__nm_init() -> Arc<String> {
return Arc::new(String::from("member_names"));
}

pub fn k_strata_verification_lean_diff_setting_na_981cad64_k1250615d() -> Arc<String> { __nm_konst(8636512992479345054u64, "k_strata_verification_lean_diff_setting_na_981cad64_k1250615d", k_strata_verification_lean_diff_setting_na_981cad64_k1250615d__nm_init) }

fn k_strata_verification_lean_diff_setting_na_981cad64_k17f43405__nm_init() -> Arc<String> {
return Arc::new(String::from("notify"));
}

pub fn k_strata_verification_lean_diff_setting_na_981cad64_k17f43405() -> Arc<String> { __nm_konst(1491207226769160665u64, "k_strata_verification_lean_diff_setting_na_981cad64_k17f43405", k_strata_verification_lean_diff_setting_na_981cad64_k17f43405__nm_init) }

fn k_strata_verification_lean_diff_setting_na_981cad64_k1aac43e5__nm_init() -> Arc<String> {
return Arc::new(String::from("density"));
}

pub fn k_strata_verification_lean_diff_setting_na_981cad64_k1aac43e5() -> Arc<String> { __nm_konst(13595922712257813180u64, "k_strata_verification_lean_diff_setting_na_981cad64_k1aac43e5", k_strata_verification_lean_diff_setting_na_981cad64_k1aac43e5__nm_init) }

fn k_strata_verification_lean_diff_setting_na_981cad64_k405ec0d1__nm_init() -> Arc<String> {
return Arc::new(String::from("label"));
}

pub fn k_strata_verification_lean_diff_setting_na_981cad64_k405ec0d1() -> Arc<String> { __nm_konst(10413506653215663143u64, "k_strata_verification_lean_diff_setting_na_981cad64_k405ec0d1", k_strata_verification_lean_diff_setting_na_981cad64_k405ec0d1__nm_init) }

fn k_strata_verification_lean_diff_setting_na_981cad64_k52bfdcaa__nm_init() -> Arc<String> {
return Arc::new(String::from("nope"));
}

pub fn k_strata_verification_lean_diff_setting_na_981cad64_k52bfdcaa() -> Arc<String> { __nm_konst(10779976350063847013u64, "k_strata_verification_lean_diff_setting_na_981cad64_k52bfdcaa", k_strata_verification_lean_diff_setting_na_981cad64_k52bfdcaa__nm_init) }

fn k_strata_verification_lean_diff_setting_na_981cad64_keb83a1af__nm_init() -> Arc<String> {
return Arc::new(String::from("mode"));
}

pub fn k_strata_verification_lean_diff_setting_na_981cad64_keb83a1af() -> Arc<String> { __nm_konst(10644000373893748386u64, "k_strata_verification_lean_diff_setting_na_981cad64_keb83a1af", k_strata_verification_lean_diff_setting_na_981cad64_keb83a1af__nm_init) }

pub fn k_strata_verification_lean_diff_setting_re_f523a221(mut a0: Tstrata_verification_lean_diff_Lcg) -> Tstd_Tuple2_152e8e6e {
let mut t_0: Tstd_Tuple2_7557765a;
let mut t_1: u8;
let mut r_8: u64;
let mut x_9: u64;
let mut t_10: u64;
let mut t_11: Tstd_Tuple2_3af57891;
let mut t_12: Tstd_Tuple2_6bb4b856;
let mut t_13: Tstrata_verification_lean_diff_OpKind;
let mut t_14: Tstd_Option_dc91a3d8;
let mut t_15: Tstrata_verification_lean_diff_Op;
t_0 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(a0, 12u64);
t_1 = (((t_0.f_0.clone()) == (0u64)) as u8);
if (t_1) != 0 {
r_8 = 3u64;
} else {
let mut t_2: u8;
let mut t_3: u8;
let mut t_4: u8;
let mut t_5: u8;
let mut t_6: u8;
let mut r_7: u64;
t_2 = (((t_0.f_0.clone()) < (1u64)) as u8);
t_3 = ((t_2) ^ (1u8));
t_4 = (((2u64) < (t_0.f_0)) as u8);
t_5 = ((t_4) ^ (1u8));
t_6 = ((t_3) & (t_5));
if (t_6) != 0 {
r_7 = 2u64;
} else {
r_7 = 1u64;
}
r_8 = r_7;
}
x_9 = r_8;
t_10 = k_strata_verification_lean_diff_home_of_1aea1bc5(x_9);
t_11 = k_strata_verification_lean_diff_read_calle_caf3b7f9_u(t_0.f_1, t_10);
t_12 = k_strata_verification_lean_diff_setting_na_981cad64(t_11.f_1);
t_13 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C24(t_12.f_0)) };
t_14 = k_strata_verification_lean_diff_setting_re_f523a221_k87b97fec();
t_15 = Tstrata_verification_lean_diff_Op { f_0: x_9, f_1: t_11.f_0, f_2: 1u64, f_3: t_13, f_4: t_14 };
return Tstd_Tuple2_152e8e6e { f_0: t_15, f_1: t_12.f_1 };
}

fn k_strata_verification_lean_diff_setting_re_f523a221_k87b97fec__nm_init() -> Tstd_Option_dc91a3d8 {
return Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
}

pub fn k_strata_verification_lean_diff_setting_re_f523a221_k87b97fec() -> Tstd_Option_dc91a3d8 { __nm_konst(15720966163025325245u64, "k_strata_verification_lean_diff_setting_re_f523a221_k87b97fec", k_strata_verification_lean_diff_setting_re_f523a221_k87b97fec__nm_init) }

pub fn k_strata_verification_lean_diff_setting_su_ea41d46a_u(mut a0: Arc<String>, mut a1: Tstd_Option_dc91a3d8, mut a2: Tstrata_verification_lean_diff_Caller) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: u8;
let mut r_15: Arc<String>;
t_0 = k_strata_verification_lean_diff_setting_su_ea41d46a_u_k7cdca0b5();
t_1 = __nm_seq(&*{a0.clone()}, &*{t_0});
if (t_1) != 0 {
r_15 = k_strata_verification_lean_diff_setting_su_ea41d46a_u_k7cdca0b5();
} else {
let mut t_2: Arc<String>;
let mut t_3: u8;
let mut r_14: Arc<String>;
t_2 = k_strata_verification_lean_diff_setting_su_ea41d46a_u_k0a35246e();
t_3 = __nm_seq(&*{a0.clone()}, &*{t_2});
if (t_3) != 0 {
let mut t_4: Arc<String>;
let mut r_6: u64;
let mut t_7: Big;
let mut t_8: Arc<String>;
t_4 = k_strata_verification_lean_diff_setting_su_ea41d46a_u_k0a35246e();
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_6 = 0u64;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
let mut v_5: u64;
v_5 = __f0;
r_6 = v_5;
}
_ => {
__nm_trap();
}
}
}
t_7 = __nm_bofu(((r_6) as u128));
t_8 = __nm_bdec(t_7);
r_14 = __nm_cat(t_4, &*{t_8});
} else {
let mut t_9: Arc<String>;
let mut t_10: u8;
let mut r_13: Arc<String>;
t_9 = k_strata_verification_lean_diff_setting_su_ea41d46a_u_ke4655bf2();
t_10 = __nm_seq(&*{a0}, &*{t_9});
if (t_10) != 0 {
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
t_11 = k_strata_verification_lean_diff_setting_su_ea41d46a_u_k4ff7ec98();
t_12 = k_strata_verification_lean_diff_Caller_tok_21d737e6(a2);
r_13 = __nm_cat(t_11, &*{t_12});
} else {
r_13 = k_strata_verification_lean_diff_setting_su_ea41d46a_u_kb523947a();
}
r_14 = r_13;
}
r_15 = r_14;
}
return r_15;
}

fn k_strata_verification_lean_diff_setting_su_ea41d46a_u_k0a35246e__nm_init() -> Arc<String> {
return Arc::new(String::from("team"));
}

pub fn k_strata_verification_lean_diff_setting_su_ea41d46a_u_k0a35246e() -> Arc<String> { __nm_konst(8538749999006804535u64, "k_strata_verification_lean_diff_setting_su_ea41d46a_u_k0a35246e", k_strata_verification_lean_diff_setting_su_ea41d46a_u_k0a35246e__nm_init) }

fn k_strata_verification_lean_diff_setting_su_ea41d46a_u_k4ff7ec98__nm_init() -> Arc<String> {
return Arc::new(String::from("p"));
}

pub fn k_strata_verification_lean_diff_setting_su_ea41d46a_u_k4ff7ec98() -> Arc<String> { __nm_konst(17949198991342698800u64, "k_strata_verification_lean_diff_setting_su_ea41d46a_u_k4ff7ec98", k_strata_verification_lean_diff_setting_su_ea41d46a_u_k4ff7ec98__nm_init) }

fn k_strata_verification_lean_diff_setting_su_ea41d46a_u_k7cdca0b5__nm_init() -> Arc<String> {
return Arc::new(String::from("tenant"));
}

pub fn k_strata_verification_lean_diff_setting_su_ea41d46a_u_k7cdca0b5() -> Arc<String> { __nm_konst(13717784694951303845u64, "k_strata_verification_lean_diff_setting_su_ea41d46a_u_k7cdca0b5", k_strata_verification_lean_diff_setting_su_ea41d46a_u_k7cdca0b5__nm_init) }

fn k_strata_verification_lean_diff_setting_su_ea41d46a_u_kb523947a__nm_init() -> Arc<String> {
return Arc::new(String::from("platform"));
}

pub fn k_strata_verification_lean_diff_setting_su_ea41d46a_u_kb523947a() -> Arc<String> { __nm_konst(17813660751737635909u64, "k_strata_verification_lean_diff_setting_su_ea41d46a_u_kb523947a", k_strata_verification_lean_diff_setting_su_ea41d46a_u_kb523947a__nm_init) }

fn k_strata_verification_lean_diff_setting_su_ea41d46a_u_ke4655bf2__nm_init() -> Arc<String> {
return Arc::new(String::from("person"));
}

pub fn k_strata_verification_lean_diff_setting_su_ea41d46a_u_ke4655bf2() -> Arc<String> { __nm_konst(12058809929293401350u64, "k_strata_verification_lean_diff_setting_su_ea41d46a_u_ke4655bf2", k_strata_verification_lean_diff_setting_su_ea41d46a_u_ke4655bf2__nm_init) }

pub fn k_strata_verification_lean_diff_setting_te_aecb54c5(mut a0: Tstrata_verification_lean_diff_Lcg) -> Tstd_Tuple2_5c82f32a {
let mut t_0: Tstd_Tuple2_7557765a;
let mut t_1: u8;
let mut r_2: u64;
let mut x_3: u64;
let mut x_4: u64;
let mut t_5: Tstd_Tuple2_7557765a;
let mut x_6: u64;
let mut t_7: Tstd_Tuple2_7557765a;
let mut x_8: u64;
let mut t_9: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_10: Tstrata_verification_lean_diff_Caller;
let mut t_11: Arc<String>;
let mut t_12: Tstrata_verification_lean_diff_OpKind;
let mut t_13: Tstd_Option_dc91a3d8;
let mut t_14: Tstrata_verification_lean_diff_Op;
let mut t_15: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_16: Tstrata_verification_lean_diff_Caller;
let mut t_17: Tstrata_verification_lean_diff_OpKind;
let mut t_18: Tstd_Option_dc91a3d8;
let mut t_19: Tstrata_verification_lean_diff_Op;
let mut t_20: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
t_0 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(a0, 4u64);
t_1 = (((t_0.f_0) == (0u64)) as u8);
if (t_1) != 0 {
r_2 = 2u64;
} else {
r_2 = 1u64;
}
x_3 = r_2;
x_4 = k_strata_verification_lean_diff_home_of_1aea1bc5(x_3);
t_5 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_0.f_1, 2u64);
x_6 = (1u64).wrapping_add(t_5.f_0);
t_7 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_5.f_1, 4u64);
x_8 = (x_4).wrapping_add(t_7.f_0);
t_9 = k_strata_verification_lean_diff_setting_te_aecb54c5_k71fbe0c7();
t_10 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(x_4)) };
t_11 = k_strata_verification_lean_diff_setting_te_aecb54c5_k7ad59a01();
t_12 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C10(x_6, t_11)) };
t_13 = k_strata_verification_lean_diff_setting_te_aecb54c5_kac89247b();
t_14 = Tstrata_verification_lean_diff_Op { f_0: x_3, f_1: t_10, f_2: 1u64, f_3: t_12, f_4: t_13 };
t_15 = { let mut __t = t_9; let __v = t_14; __nm_push("strata.verification.lean_diff.setting_team_setup", &mut __t, __v); __t };
t_16 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(x_4)) };
t_17 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C13(x_6, x_8)) };
t_18 = k_strata_verification_lean_diff_setting_te_aecb54c5_kac89247b();
t_19 = Tstrata_verification_lean_diff_Op { f_0: x_3, f_1: t_16, f_2: 1u64, f_3: t_17, f_4: t_18 };
t_20 = { let mut __t = t_15; let __v = t_19; __nm_push("strata.verification.lean_diff.setting_team_setup", &mut __t, __v); __t };
return Tstd_Tuple2_5c82f32a { f_0: t_20, f_1: t_7.f_1 };
}

fn k_strata_verification_lean_diff_setting_te_aecb54c5_k71fbe0c7__nm_init() -> Arc<Vec<Tstrata_verification_lean_diff_Op>> {
return Arc::new(Vec::<Tstrata_verification_lean_diff_Op>::new());
}

pub fn k_strata_verification_lean_diff_setting_te_aecb54c5_k71fbe0c7() -> Arc<Vec<Tstrata_verification_lean_diff_Op>> { __nm_konst(2624155033595372784u64, "k_strata_verification_lean_diff_setting_te_aecb54c5_k71fbe0c7", k_strata_verification_lean_diff_setting_te_aecb54c5_k71fbe0c7__nm_init) }

fn k_strata_verification_lean_diff_setting_te_aecb54c5_k7ad59a01__nm_init() -> Arc<String> {
return Arc::new(String::from("s:ops"));
}

pub fn k_strata_verification_lean_diff_setting_te_aecb54c5_k7ad59a01() -> Arc<String> { __nm_konst(11160163818553245149u64, "k_strata_verification_lean_diff_setting_te_aecb54c5_k7ad59a01", k_strata_verification_lean_diff_setting_te_aecb54c5_k7ad59a01__nm_init) }

fn k_strata_verification_lean_diff_setting_te_aecb54c5_kac89247b__nm_init() -> Tstd_Option_dc91a3d8 {
return Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
}

pub fn k_strata_verification_lean_diff_setting_te_aecb54c5_kac89247b() -> Tstd_Option_dc91a3d8 { __nm_konst(4342269481582425776u64, "k_strata_verification_lean_diff_setting_te_aecb54c5_kac89247b", k_strata_verification_lean_diff_setting_te_aecb54c5_kac89247b__nm_init) }

pub fn k_strata_verification_lean_diff_setting_va_e6767d51_u(mut a0: Tstrata_verification_lean_diff_Lcg, mut a1: Arc<String>) -> Tstd_Tuple2_b507a8db {
let mut t_0: Tstd_Tuple2_7557765a;
let mut t_1: u8;
let mut r_38: Tstd_Tuple2_b507a8db;
t_0 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(a0, 5u64);
t_1 = (((t_0.f_0) == (0u64)) as u8);
if (t_1) != 0 {
let mut t_2: Tstd_Option_ac72a09a;
t_2 = k_strata_verification_lean_diff_setting_va_e6767d51_u_kf83e74d6();
r_38 = Tstd_Tuple2_b507a8db { f_0: t_2, f_1: t_0.f_1 };
} else {
let mut t_3: Tstd_Tuple2_7557765a;
let mut t_4: u8;
let mut r_37: Tstd_Tuple2_b507a8db;
t_3 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_0.f_1, 12u64);
t_4 = (((t_3.f_0) == (0u64)) as u8);
if (t_4) != 0 {
let mut t_5: Tstd_Option_ac72a09a;
t_5 = k_strata_verification_lean_diff_setting_va_e6767d51_u_kc528ab60();
r_37 = Tstd_Tuple2_b507a8db { f_0: t_5, f_1: t_3.f_1 };
} else {
let mut t_6: Tstd_Tuple2_7557765a;
let mut t_7: u8;
let mut r_36: Tstd_Tuple2_b507a8db;
t_6 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_3.f_1, 10u64);
t_7 = (((t_6.f_0) == (0u64)) as u8);
if (t_7) != 0 {
let mut t_8: Arc<String>;
let mut t_9: u8;
let mut r_13: Arc<String>;
let mut t_14: Tstd_Option_ac72a09a;
t_8 = k_strata_verification_lean_diff_setting_va_e6767d51_u_kf6f084d8();
t_9 = __nm_seq(&*{a1.clone()}, &*{t_8});
if (t_9) != 0 {
r_13 = k_strata_verification_lean_diff_setting_va_e6767d51_u_k4f2893bc();
} else {
let mut t_10: Arc<String>;
let mut t_11: u8;
let mut r_12: Arc<String>;
t_10 = k_strata_verification_lean_diff_setting_va_e6767d51_u_kd368c210();
t_11 = __nm_seq(&*{a1}, &*{t_10});
if (t_11) != 0 {
r_12 = k_strata_verification_lean_diff_setting_va_e6767d51_u_kce84727a();
} else {
r_12 = k_strata_verification_lean_diff_setting_va_e6767d51_u_k3dd63a60();
}
r_13 = r_12;
}
t_14 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(r_13)) };
r_36 = Tstd_Tuple2_b507a8db { f_0: t_14, f_1: t_6.f_1 };
} else {
let mut t_15: Arc<String>;
let mut t_16: u8;
let mut r_32: Arc<Vec<Arc<String>>>;
let mut x_33: Arc<Vec<Arc<String>>>;
let mut t_34: Tstd_Tuple2_6bb4b856;
let mut t_35: Tstd_Option_ac72a09a;
t_15 = k_strata_verification_lean_diff_setting_va_e6767d51_u_kf6f084d8();
t_16 = __nm_seq(&*{a1.clone()}, &*{t_15});
if (t_16) != 0 {
r_32 = k_strata_verification_lean_diff_setting_va_e6767d51_u_k64db891e();
} else {
let mut t_17: Arc<String>;
let mut t_18: u8;
let mut r_31: Arc<Vec<Arc<String>>>;
t_17 = k_strata_verification_lean_diff_setting_va_e6767d51_u_kd368c210();
t_18 = __nm_seq(&*{a1.clone()}, &*{t_17});
if (t_18) != 0 {
r_31 = k_strata_verification_lean_diff_setting_va_e6767d51_u_k34ffd597();
} else {
let mut t_19: Arc<String>;
let mut t_20: u8;
let mut r_30: Arc<Vec<Arc<String>>>;
t_19 = k_strata_verification_lean_diff_setting_va_e6767d51_u_k9c53a3b5();
t_20 = __nm_seq(&*{a1.clone()}, &*{t_19});
if (t_20) != 0 {
r_30 = k_strata_verification_lean_diff_setting_va_e6767d51_u_ka2a0c52a();
} else {
let mut t_21: Arc<String>;
let mut t_22: u8;
let mut r_29: Arc<Vec<Arc<String>>>;
t_21 = k_strata_verification_lean_diff_setting_va_e6767d51_u_k5e70e621();
t_22 = __nm_seq(&*{a1.clone()}, &*{t_21});
if (t_22) != 0 {
r_29 = k_strata_verification_lean_diff_setting_va_e6767d51_u_kd2e1a732();
} else {
let mut t_23: Arc<String>;
let mut t_24: u8;
let mut r_28: Arc<Vec<Arc<String>>>;
t_23 = k_strata_verification_lean_diff_setting_va_e6767d51_u_k8337a9a4();
t_24 = __nm_seq(&*{a1.clone()}, &*{t_23});
if (t_24) != 0 {
r_28 = k_strata_verification_lean_diff_setting_va_e6767d51_u_ka0ec624e();
} else {
let mut t_25: Arc<String>;
let mut t_26: u8;
let mut r_27: Arc<Vec<Arc<String>>>;
t_25 = k_strata_verification_lean_diff_setting_va_e6767d51_u_kdf070e82();
t_26 = __nm_seq(&*{a1}, &*{t_25});
if (t_26) != 0 {
r_27 = k_strata_verification_lean_diff_setting_va_e6767d51_u_k16750691();
} else {
r_27 = k_strata_verification_lean_diff_setting_va_e6767d51_u_k3b4ce807();
}
r_28 = r_27;
}
r_29 = r_28;
}
r_30 = r_29;
}
r_31 = r_30;
}
r_32 = r_31;
}
x_33 = r_32;
t_34 = k_strata_verification_lean_diff_Lcg_pick_01f2e795_u(t_6.f_1, x_33);
t_35 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_34.f_0)) };
r_36 = Tstd_Tuple2_b507a8db { f_0: t_35, f_1: t_34.f_1 };
}
r_37 = r_36;
}
r_38 = r_37;
}
return r_38;
}

fn k_strata_verification_lean_diff_setting_va_e6767d51_u_k16750691__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_2: Arc<Vec<Arc<String>>>;
let mut t_3: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("s:members")); __nm_push("strata.verification.lean_diff.setting_value", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("s:everyone")); __nm_push("strata.verification.lean_diff.setting_value", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = Arc::new(String::from("s:nobody")); __nm_push("strata.verification.lean_diff.setting_value", &mut __t, __v); __t };
return { let mut __t = t_3; let __v = Arc::new(String::from("s:anyone")); __nm_push("strata.verification.lean_diff.setting_value", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_diff_setting_va_e6767d51_u_k16750691() -> Arc<Vec<Arc<String>>> { __nm_konst(15130258643051214373u64, "k_strata_verification_lean_diff_setting_va_e6767d51_u_k16750691", k_strata_verification_lean_diff_setting_va_e6767d51_u_k16750691__nm_init) }

fn k_strata_verification_lean_diff_setting_va_e6767d51_u_k34ffd597__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_2: Arc<Vec<Arc<String>>>;
let mut t_3: Arc<Vec<Arc<String>>>;
let mut t_4: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("i:0")); __nm_push("strata.verification.lean_diff.setting_value", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("i:3")); __nm_push("strata.verification.lean_diff.setting_value", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = Arc::new(String::from("i:9")); __nm_push("strata.verification.lean_diff.setting_value", &mut __t, __v); __t };
t_4 = { let mut __t = t_3; let __v = Arc::new(String::from("i:10")); __nm_push("strata.verification.lean_diff.setting_value", &mut __t, __v); __t };
return { let mut __t = t_4; let __v = Arc::new(String::from("i:-1")); __nm_push("strata.verification.lean_diff.setting_value", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_diff_setting_va_e6767d51_u_k34ffd597() -> Arc<Vec<Arc<String>>> { __nm_konst(8730299810541828974u64, "k_strata_verification_lean_diff_setting_va_e6767d51_u_k34ffd597", k_strata_verification_lean_diff_setting_va_e6767d51_u_k34ffd597__nm_init) }

fn k_strata_verification_lean_diff_setting_va_e6767d51_u_k3b4ce807__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_2: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("s:x")); __nm_push("strata.verification.lean_diff.setting_value", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("i:1")); __nm_push("strata.verification.lean_diff.setting_value", &mut __t, __v); __t };
return { let mut __t = t_2; let __v = Arc::new(String::from("b:1")); __nm_push("strata.verification.lean_diff.setting_value", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_diff_setting_va_e6767d51_u_k3b4ce807() -> Arc<Vec<Arc<String>>> { __nm_konst(13560727003722093281u64, "k_strata_verification_lean_diff_setting_va_e6767d51_u_k3b4ce807", k_strata_verification_lean_diff_setting_va_e6767d51_u_k3b4ce807__nm_init) }

fn k_strata_verification_lean_diff_setting_va_e6767d51_u_k3dd63a60__nm_init() -> Arc<String> {
return Arc::new(String::from("i:1"));
}

pub fn k_strata_verification_lean_diff_setting_va_e6767d51_u_k3dd63a60() -> Arc<String> { __nm_konst(8355490662047412075u64, "k_strata_verification_lean_diff_setting_va_e6767d51_u_k3dd63a60", k_strata_verification_lean_diff_setting_va_e6767d51_u_k3dd63a60__nm_init) }

fn k_strata_verification_lean_diff_setting_va_e6767d51_u_k4f2893bc__nm_init() -> Arc<String> {
return Arc::new(String::from("s:x"));
}

pub fn k_strata_verification_lean_diff_setting_va_e6767d51_u_k4f2893bc() -> Arc<String> { __nm_konst(2390453233687212473u64, "k_strata_verification_lean_diff_setting_va_e6767d51_u_k4f2893bc", k_strata_verification_lean_diff_setting_va_e6767d51_u_k4f2893bc__nm_init) }

fn k_strata_verification_lean_diff_setting_va_e6767d51_u_k5e70e621__nm_init() -> Arc<String> {
return Arc::new(String::from("banner"));
}

pub fn k_strata_verification_lean_diff_setting_va_e6767d51_u_k5e70e621() -> Arc<String> { __nm_konst(6500752320580347377u64, "k_strata_verification_lean_diff_setting_va_e6767d51_u_k5e70e621", k_strata_verification_lean_diff_setting_va_e6767d51_u_k5e70e621__nm_init) }

fn k_strata_verification_lean_diff_setting_va_e6767d51_u_k64db891e__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("b:0")); __nm_push("strata.verification.lean_diff.setting_value", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = Arc::new(String::from("b:1")); __nm_push("strata.verification.lean_diff.setting_value", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_diff_setting_va_e6767d51_u_k64db891e() -> Arc<Vec<Arc<String>>> { __nm_konst(736027615424195560u64, "k_strata_verification_lean_diff_setting_va_e6767d51_u_k64db891e", k_strata_verification_lean_diff_setting_va_e6767d51_u_k64db891e__nm_init) }

fn k_strata_verification_lean_diff_setting_va_e6767d51_u_k8337a9a4__nm_init() -> Arc<String> {
return Arc::new(String::from("mode"));
}

pub fn k_strata_verification_lean_diff_setting_va_e6767d51_u_k8337a9a4() -> Arc<String> { __nm_konst(10833602044240451683u64, "k_strata_verification_lean_diff_setting_va_e6767d51_u_k8337a9a4", k_strata_verification_lean_diff_setting_va_e6767d51_u_k8337a9a4__nm_init) }

fn k_strata_verification_lean_diff_setting_va_e6767d51_u_k9c53a3b5__nm_init() -> Arc<String> {
return Arc::new(String::from("label"));
}

pub fn k_strata_verification_lean_diff_setting_va_e6767d51_u_k9c53a3b5() -> Arc<String> { __nm_konst(15779669271227226916u64, "k_strata_verification_lean_diff_setting_va_e6767d51_u_k9c53a3b5", k_strata_verification_lean_diff_setting_va_e6767d51_u_k9c53a3b5__nm_init) }

fn k_strata_verification_lean_diff_setting_va_e6767d51_u_ka0ec624e__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_2: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("s:plain")); __nm_push("strata.verification.lean_diff.setting_value", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("s:bold")); __nm_push("strata.verification.lean_diff.setting_value", &mut __t, __v); __t };
return { let mut __t = t_2; let __v = Arc::new(String::from("s:italic")); __nm_push("strata.verification.lean_diff.setting_value", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_diff_setting_va_e6767d51_u_ka0ec624e() -> Arc<Vec<Arc<String>>> { __nm_konst(7089962663397466930u64, "k_strata_verification_lean_diff_setting_va_e6767d51_u_ka0ec624e", k_strata_verification_lean_diff_setting_va_e6767d51_u_ka0ec624e__nm_init) }

fn k_strata_verification_lean_diff_setting_va_e6767d51_u_ka2a0c52a__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("s:x")); __nm_push("strata.verification.lean_diff.setting_value", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = Arc::new(String::from("s:a_b")); __nm_push("strata.verification.lean_diff.setting_value", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_diff_setting_va_e6767d51_u_ka2a0c52a() -> Arc<Vec<Arc<String>>> { __nm_konst(2025687625442406371u64, "k_strata_verification_lean_diff_setting_va_e6767d51_u_ka2a0c52a", k_strata_verification_lean_diff_setting_va_e6767d51_u_ka2a0c52a__nm_init) }

fn k_strata_verification_lean_diff_setting_va_e6767d51_u_kc528ab60__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::new(String::from("n")))) };
}

pub fn k_strata_verification_lean_diff_setting_va_e6767d51_u_kc528ab60() -> Tstd_Option_ac72a09a { __nm_konst(11005278543771670813u64, "k_strata_verification_lean_diff_setting_va_e6767d51_u_kc528ab60", k_strata_verification_lean_diff_setting_va_e6767d51_u_kc528ab60__nm_init) }

fn k_strata_verification_lean_diff_setting_va_e6767d51_u_kce84727a__nm_init() -> Arc<String> {
return Arc::new(String::from("s:3"));
}

pub fn k_strata_verification_lean_diff_setting_va_e6767d51_u_kce84727a() -> Arc<String> { __nm_konst(17239160564221542265u64, "k_strata_verification_lean_diff_setting_va_e6767d51_u_kce84727a", k_strata_verification_lean_diff_setting_va_e6767d51_u_kce84727a__nm_init) }

fn k_strata_verification_lean_diff_setting_va_e6767d51_u_kd2e1a732__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("s:hi")); __nm_push("strata.verification.lean_diff.setting_value", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = Arc::new(String::from("s:none")); __nm_push("strata.verification.lean_diff.setting_value", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_diff_setting_va_e6767d51_u_kd2e1a732() -> Arc<Vec<Arc<String>>> { __nm_konst(6759690556735859812u64, "k_strata_verification_lean_diff_setting_va_e6767d51_u_kd2e1a732", k_strata_verification_lean_diff_setting_va_e6767d51_u_kd2e1a732__nm_init) }

fn k_strata_verification_lean_diff_setting_va_e6767d51_u_kd368c210__nm_init() -> Arc<String> {
return Arc::new(String::from("density"));
}

pub fn k_strata_verification_lean_diff_setting_va_e6767d51_u_kd368c210() -> Arc<String> { __nm_konst(644660361643604271u64, "k_strata_verification_lean_diff_setting_va_e6767d51_u_kd368c210", k_strata_verification_lean_diff_setting_va_e6767d51_u_kd368c210__nm_init) }

fn k_strata_verification_lean_diff_setting_va_e6767d51_u_kdf070e82__nm_init() -> Arc<String> {
return Arc::new(String::from("member_names"));
}

pub fn k_strata_verification_lean_diff_setting_va_e6767d51_u_kdf070e82() -> Arc<String> { __nm_konst(3461399270636428265u64, "k_strata_verification_lean_diff_setting_va_e6767d51_u_kdf070e82", k_strata_verification_lean_diff_setting_va_e6767d51_u_kdf070e82__nm_init) }

fn k_strata_verification_lean_diff_setting_va_e6767d51_u_kf6f084d8__nm_init() -> Arc<String> {
return Arc::new(String::from("notify"));
}

pub fn k_strata_verification_lean_diff_setting_va_e6767d51_u_kf6f084d8() -> Arc<String> { __nm_konst(12716469681491212079u64, "k_strata_verification_lean_diff_setting_va_e6767d51_u_kf6f084d8", k_strata_verification_lean_diff_setting_va_e6767d51_u_kf6f084d8__nm_init) }

fn k_strata_verification_lean_diff_setting_va_e6767d51_u_kf83e74d6__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_verification_lean_diff_setting_va_e6767d51_u_kf83e74d6() -> Tstd_Option_ac72a09a { __nm_konst(6162325393915501748u64, "k_strata_verification_lean_diff_setting_va_e6767d51_u_kf83e74d6", k_strata_verification_lean_diff_setting_va_e6767d51_u_kf83e74d6__nm_init) }

pub fn k_strata_verification_lean_diff_setting_wr_067246fb_u(mut a0: Tstrata_verification_lean_diff_Lcg, mut a1: Tstrata_verification_lean_diff_SettingGuess) -> Tstd_Tuple3_b877ac5d {
let mut t_0: Tstd_Tuple2_7557765a;
let mut t_1: u8;
let mut r_8: u64;
let mut x_9: u64;
let mut x_10: u64;
let mut t_11: Tstd_Tuple2_7557765a;
let mut t_12: u8;
let mut r_46: Tstrata_verification_lean_diff_Caller;
let mut x_47: Tstrata_verification_lean_diff_Caller;
let mut t_48: Tstd_Tuple2_6bb4b856;
let mut t_49: Tstd_Tuple2_6bb4b856;
let mut t_50: Arc<String>;
let mut t_51: u8;
let mut r_67: Tstd_Tuple2_cfa18f76;
let mut t_68: Big;
let mut t_69: Arc<String>;
let mut t_70: Arc<String>;
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Arc<String>;
let mut x_76: Arc<String>;
let mut t_77: Tstd_Tuple2_7557765a;
let mut t_78: u8;
let mut r_82: Tstd_Tuple2_7557765a;
let mut t_83: Tstd_Tuple2_b507a8db;
let mut t_84: Big;
let mut t_85: Arc<String>;
let mut t_86: Arc<String>;
let mut t_87: Arc<String>;
let mut x_88: Arc<String>;
let mut t_89: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_90: u64;
let mut x_91: u64;
let mut t_92: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_93: Tstd_Map_035f244f;
let mut r_95: u8;
let mut x_96: u8;
let mut r_99: Tstd_Map_035f244f;
let mut x_100: Tstd_Map_035f244f;
let mut x_101: Tstrata_verification_lean_diff_SettingGuess;
let mut t_102: Tstrata_verification_lean_diff_OpKind;
let mut t_103: Tstd_Option_dc91a3d8;
let mut t_104: Tstrata_verification_lean_diff_Op;
t_0 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(a0, 12u64);
t_1 = (((t_0.f_0.clone()) == (0u64)) as u8);
if (t_1) != 0 {
r_8 = 3u64;
} else {
let mut t_2: u8;
let mut t_3: u8;
let mut t_4: u8;
let mut t_5: u8;
let mut t_6: u8;
let mut r_7: u64;
t_2 = (((t_0.f_0.clone()) < (1u64)) as u8);
t_3 = ((t_2) ^ (1u8));
t_4 = (((2u64) < (t_0.f_0)) as u8);
t_5 = ((t_4) ^ (1u8));
t_6 = ((t_3) & (t_5));
if (t_6) != 0 {
r_7 = 2u64;
} else {
r_7 = 1u64;
}
r_8 = r_7;
}
x_9 = r_8;
x_10 = k_strata_verification_lean_diff_home_of_1aea1bc5(x_9);
t_11 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_0.f_1, 20u64);
t_12 = (((t_11.f_0.clone()) == (0u64)) as u8);
if (t_12) != 0 {
r_46 = k_strata_verification_lean_diff_setting_wr_067246fb_u_k7e045d87();
} else {
r_46 = k_strata_verification_lean_diff_setting_wr_067246fb_u_o0(t_11.clone(), x_10);
}
x_47 = r_46;
t_48 = k_strata_verification_lean_diff_setting_na_981cad64(t_11.f_1);
t_49 = k_strata_verification_lean_diff_setting_le_7cb6d118(t_48.f_1);
t_50 = k_strata_verification_lean_diff_setting_wr_067246fb_u_k8ca06ed6();
t_51 = __nm_seq(&*{t_49.f_0.clone()}, &*{t_50});
if (t_51) != 0 {
let mut t_52: Tstd_Tuple2_7557765a;
let mut t_53: u8;
let mut t_54: u8;
let mut r_59: Tstd_Tuple2_cfa18f76;
t_52 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_49.f_1, 10u64);
t_53 = (((t_52.f_0) == (0u64)) as u8);
t_54 = ((t_53) ^ (1u8));
if (t_54) != 0 {
let mut t_55: Tstd_Tuple2_7557765a;
let mut t_56: u64;
let mut t_57: Tstd_Option_dc91a3d8;
t_55 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_52.f_1, 3u64);
t_56 = (1u64).wrapping_add(t_55.f_0);
t_57 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(t_56)) };
r_59 = Tstd_Tuple2_cfa18f76 { f_0: t_57, f_1: t_55.f_1 };
} else {
let mut t_58: Tstd_Option_dc91a3d8;
t_58 = k_strata_verification_lean_diff_setting_wr_067246fb_u_kf0083b3e();
r_59 = Tstd_Tuple2_cfa18f76 { f_0: t_58, f_1: t_52.f_1 };
}
r_67 = Tstd_Tuple2_cfa18f76 { f_0: r_59.f_0, f_1: r_59.f_1 };
} else {
let mut t_60: Tstd_Tuple2_7557765a;
let mut t_61: u8;
let mut r_66: Tstd_Tuple2_cfa18f76;
t_60 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_49.f_1, 8u64);
t_61 = (((t_60.f_0) == (0u64)) as u8);
if (t_61) != 0 {
let mut t_62: Tstd_Tuple2_7557765a;
let mut t_63: u64;
let mut t_64: Tstd_Option_dc91a3d8;
t_62 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_60.f_1, 3u64);
t_63 = (1u64).wrapping_add(t_62.f_0);
t_64 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(t_63)) };
r_66 = Tstd_Tuple2_cfa18f76 { f_0: t_64, f_1: t_62.f_1 };
} else {
let mut t_65: Tstd_Option_dc91a3d8;
t_65 = k_strata_verification_lean_diff_setting_wr_067246fb_u_kf0083b3e();
r_66 = Tstd_Tuple2_cfa18f76 { f_0: t_65, f_1: t_60.f_1 };
}
r_67 = Tstd_Tuple2_cfa18f76 { f_0: r_66.f_0, f_1: r_66.f_1 };
}
t_68 = __nm_bofu(((x_9) as u128));
t_69 = __nm_bdec(t_68);
t_70 = k_strata_verification_lean_diff_setting_wr_067246fb_u_k1f41c79a();
t_71 = __nm_cat(t_69, &*{t_70});
t_72 = __nm_cat(t_71, &*{t_48.f_0.clone()});
t_73 = k_strata_verification_lean_diff_setting_wr_067246fb_u_k1f41c79a();
t_74 = __nm_cat(t_72, &*{t_73});
t_75 = k_strata_verification_lean_diff_setting_su_ea41d46a_u(t_49.f_0.clone(), r_67.f_0.clone(), x_47.clone());
x_76 = __nm_cat(t_74, &*{t_75});
t_77 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(r_67.f_1, 6u64);
t_78 = (((t_77.f_0) == (0u64)) as u8);
if (t_78) != 0 {
let mut t_79: Tstd_Tuple2_7557765a;
t_79 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_77.f_1, 4u64);
r_82 = Tstd_Tuple2_7557765a { f_0: t_79.f_0, f_1: t_79.f_1 };
} else {
let mut t_80: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_81: u64;
t_80 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_81 = k_std_map_get_or_49313b25_u(t_80, a1.f_0.clone(), x_76.clone(), 0u64);
r_82 = Tstd_Tuple2_7557765a { f_0: t_81, f_1: t_77.f_1 };
}
t_83 = k_strata_verification_lean_diff_setting_va_e6767d51_u(r_82.f_1, t_48.f_0.clone());
t_84 = __nm_bofu(((x_9) as u128));
t_85 = __nm_bdec(t_84);
t_86 = k_strata_verification_lean_diff_setting_wr_067246fb_u_k1f41c79a();
t_87 = __nm_cat(t_85, &*{t_86});
x_88 = __nm_cat(t_87, &*{t_48.f_0.clone()});
t_89 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_90 = k_std_map_get_or_49313b25_u(t_89, a1.f_1.clone(), x_88.clone(), 0u64);
x_91 = (x_90).wrapping_add(1u64);
t_92 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_93 = k_std_map_insert_3344fe7b_u(t_92, a1.f_1, x_88, x_91);
{ let __nm_s = t_83.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_95 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_95 = 1u8;
}
_ => {
__nm_trap();
}
}
}
x_96 = r_95;
if (x_96) != 0 {
let mut t_97: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
t_97 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
r_99 = k_std_map_insert_3344fe7b_u(t_97, a1.f_0, x_76, x_91);
} else {
let mut t_98: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
t_98 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
r_99 = k_std_map_remove_33491e74_u(t_98, a1.f_0, x_76);
}
x_100 = r_99;
x_101 = Tstrata_verification_lean_diff_SettingGuess { f_0: x_100, f_1: x_93 };
t_102 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C23(t_48.f_0, t_49.f_0, r_67.f_0, r_82.f_0, t_83.f_0)) };
t_103 = k_strata_verification_lean_diff_setting_wr_067246fb_u_kf0083b3e();
t_104 = Tstrata_verification_lean_diff_Op { f_0: x_9, f_1: x_47, f_2: 1u64, f_3: t_102, f_4: t_103 };
return Tstd_Tuple3_b877ac5d { f_0: t_104, f_1: t_83.f_1, f_2: x_101 };
}

fn k_strata_verification_lean_diff_setting_wr_067246fb_u_k1f41c79a__nm_init() -> Arc<String> {
return Arc::new(String::from("/"));
}

pub fn k_strata_verification_lean_diff_setting_wr_067246fb_u_k1f41c79a() -> Arc<String> { __nm_konst(10644202799778775446u64, "k_strata_verification_lean_diff_setting_wr_067246fb_u_k1f41c79a", k_strata_verification_lean_diff_setting_wr_067246fb_u_k1f41c79a__nm_init) }

fn k_strata_verification_lean_diff_setting_wr_067246fb_u_k5a60a347__nm_init() -> Tstrata_verification_lean_diff_Caller {
return Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C2) };
}

pub fn k_strata_verification_lean_diff_setting_wr_067246fb_u_k5a60a347() -> Tstrata_verification_lean_diff_Caller { __nm_konst(12697148106808459358u64, "k_strata_verification_lean_diff_setting_wr_067246fb_u_k5a60a347", k_strata_verification_lean_diff_setting_wr_067246fb_u_k5a60a347__nm_init) }

fn k_strata_verification_lean_diff_setting_wr_067246fb_u_k7e045d87__nm_init() -> Tstrata_verification_lean_diff_Caller {
return Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C1) };
}

pub fn k_strata_verification_lean_diff_setting_wr_067246fb_u_k7e045d87() -> Tstrata_verification_lean_diff_Caller { __nm_konst(13116396487939681800u64, "k_strata_verification_lean_diff_setting_wr_067246fb_u_k7e045d87", k_strata_verification_lean_diff_setting_wr_067246fb_u_k7e045d87__nm_init) }

fn k_strata_verification_lean_diff_setting_wr_067246fb_u_k8ca06ed6__nm_init() -> Arc<String> {
return Arc::new(String::from("team"));
}

pub fn k_strata_verification_lean_diff_setting_wr_067246fb_u_k8ca06ed6() -> Arc<String> { __nm_konst(10996323602821276630u64, "k_strata_verification_lean_diff_setting_wr_067246fb_u_k8ca06ed6", k_strata_verification_lean_diff_setting_wr_067246fb_u_k8ca06ed6__nm_init) }

fn k_strata_verification_lean_diff_setting_wr_067246fb_u_kcdb86a65__nm_init() -> Tstrata_verification_lean_diff_Caller {
return Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(999u64)) };
}

pub fn k_strata_verification_lean_diff_setting_wr_067246fb_u_kcdb86a65() -> Tstrata_verification_lean_diff_Caller { __nm_konst(8828816422746452336u64, "k_strata_verification_lean_diff_setting_wr_067246fb_u_kcdb86a65", k_strata_verification_lean_diff_setting_wr_067246fb_u_kcdb86a65__nm_init) }

fn k_strata_verification_lean_diff_setting_wr_067246fb_u_kf0083b3e__nm_init() -> Tstd_Option_dc91a3d8 {
return Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
}

pub fn k_strata_verification_lean_diff_setting_wr_067246fb_u_kf0083b3e() -> Tstd_Option_dc91a3d8 { __nm_konst(3222093444923662792u64, "k_strata_verification_lean_diff_setting_wr_067246fb_u_kf0083b3e", k_strata_verification_lean_diff_setting_wr_067246fb_u_kf0083b3e__nm_init) }

pub fn k_strata_verification_lean_diff_setting_wr_067246fb_u_o0(mut t_11: Tstd_Tuple2_7557765a, mut x_10: u64) -> Tstrata_verification_lean_diff_Caller {
let mut t_13: u8;
let mut t_14: u8;
let mut t_15: u8;
let mut t_16: u8;
let mut t_17: u8;
let mut r_45: Tstrata_verification_lean_diff_Caller;
let mut r_46: Tstrata_verification_lean_diff_Caller;
t_13 = (((t_11.f_0.clone()) < (1u64)) as u8);
t_14 = ((t_13) ^ (1u8));
t_15 = (((2u64) < (t_11.f_0.clone())) as u8);
t_16 = ((t_15) ^ (1u8));
t_17 = ((t_14) & (t_16));
if (t_17) != 0 {
r_45 = k_strata_verification_lean_diff_setting_wr_067246fb_u_k5a60a347();
} else {
let mut t_18: u8;
let mut r_44: Tstrata_verification_lean_diff_Caller;
t_18 = (((t_11.f_0.clone()) == (3u64)) as u8);
if (t_18) != 0 {
r_44 = k_strata_verification_lean_diff_setting_wr_067246fb_u_kcdb86a65();
} else {
let mut t_19: u8;
let mut r_43: Tstrata_verification_lean_diff_Caller;
t_19 = (((t_11.f_0.clone()) == (4u64)) as u8);
if (t_19) != 0 {
let mut t_20: u8;
let mut r_21: u64;
t_20 = (((x_10) == (100u64)) as u8);
if (t_20) != 0 {
r_21 = 201u64;
} else {
r_21 = 101u64;
}
r_43 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(r_21)) };
} else {
let mut t_22: u8;
let mut t_23: u8;
let mut t_24: u8;
let mut t_25: u8;
let mut t_26: u8;
let mut r_42: Tstrata_verification_lean_diff_Caller;
t_22 = (((t_11.f_0.clone()) < (5u64)) as u8);
t_23 = ((t_22) ^ (1u8));
t_24 = (((9u64) < (t_11.f_0.clone())) as u8);
t_25 = ((t_24) ^ (1u8));
t_26 = ((t_23) & (t_25));
if (t_26) != 0 {
r_42 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(x_10)) };
} else {
let mut t_27: u8;
let mut t_28: u8;
let mut t_29: u8;
let mut t_30: u8;
let mut t_31: u8;
let mut r_41: Tstrata_verification_lean_diff_Caller;
t_27 = (((t_11.f_0.clone()) < (10u64)) as u8);
t_28 = ((t_27) ^ (1u8));
t_29 = (((13u64) < (t_11.f_0.clone())) as u8);
t_30 = ((t_29) ^ (1u8));
t_31 = ((t_28) & (t_30));
if (t_31) != 0 {
let mut t_32: u64;
t_32 = (x_10).wrapping_add(1u64);
r_41 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(t_32)) };
} else {
let mut t_33: u8;
let mut t_34: u8;
let mut t_35: u8;
let mut t_36: u8;
let mut t_37: u8;
let mut r_40: Tstrata_verification_lean_diff_Caller;
t_33 = (((t_11.f_0.clone()) < (14u64)) as u8);
t_34 = ((t_33) ^ (1u8));
t_35 = (((16u64) < (t_11.f_0)) as u8);
t_36 = ((t_35) ^ (1u8));
t_37 = ((t_34) & (t_36));
if (t_37) != 0 {
let mut t_38: u64;
t_38 = (x_10).wrapping_add(2u64);
r_40 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(t_38)) };
} else {
let mut t_39: u64;
t_39 = (x_10).wrapping_add(3u64);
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
return r_46;
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61(mut a0: u64) -> Arc<dyn Fn(Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_verification_lean_diff_Op>>| -> Arc<Vec<Tstrata_verification_lean_diff_Op>> { k_strata_verification_lean_diff_with_curso_cd68cd61_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>>>) };
}

fn k_strata_verification_lean_diff_with_curso_cd68cd61_k0846983b__nm_init() -> Arc<String> {
return Arc::new(String::from("q_range"));
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_k0846983b() -> Arc<String> { __nm_konst(17639220940169816753u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_k0846983b", k_strata_verification_lean_diff_with_curso_cd68cd61_k0846983b__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_k0e6ea7a8__nm_init() -> Arc<String> {
return Arc::new(String::from("cursor=next"));
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_k0e6ea7a8() -> Arc<String> { __nm_konst(5538444654613777757u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_k0e6ea7a8", k_strata_verification_lean_diff_with_curso_cd68cd61_k0e6ea7a8__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_k251cc943__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_k251cc943() -> Arc<Vec<Arc<String>>> { __nm_konst(15528988400104432429u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_k251cc943", k_strata_verification_lean_diff_with_curso_cd68cd61_k251cc943__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_k3e2b4303__nm_init() -> Arc<Vec<Tstd_Tuple2_c305c835>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_c305c835>>;
let mut t_1: Tstd_Tuple2_c305c835;
t_0 = Arc::new(Vec::<Tstd_Tuple2_c305c835>::new());
t_1 = Tstd_Tuple2_c305c835 { f_0: 2u64, f_1: Arc::new(String::from("n")) };
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_k3e2b4303() -> Arc<Vec<Tstd_Tuple2_c305c835>> { __nm_konst(3595036293181270537u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_k3e2b4303", k_strata_verification_lean_diff_with_curso_cd68cd61_k3e2b4303__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_k4e232def__nm_init() -> Arc<String> {
return Arc::new(String::from("q_in_rank"));
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_k4e232def() -> Arc<String> { __nm_konst(11353511255976321400u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_k4e232def", k_strata_verification_lean_diff_with_curso_cd68cd61_k4e232def__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_k5062ef3f__nm_init() -> Arc<String> {
return Arc::new(String::from("s:"));
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_k5062ef3f() -> Arc<String> { __nm_konst(298781967864370929u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_k5062ef3f", k_strata_verification_lean_diff_with_curso_cd68cd61_k5062ef3f__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_k54e1e461__nm_init() -> Arc<String> {
return Arc::new(String::from("q_in_pair"));
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_k54e1e461() -> Arc<String> { __nm_konst(6753928783898613760u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_k54e1e461", k_strata_verification_lean_diff_with_curso_cd68cd61_k54e1e461__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_k561ab4d5__nm_init() -> Arc<String> {
return Arc::new(String::from("hi=i:"));
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_k561ab4d5() -> Arc<String> { __nm_konst(16823512607708697559u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_k561ab4d5", k_strata_verification_lean_diff_with_curso_cd68cd61_k561ab4d5__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_k65b08ebe__nm_init() -> Tstd_Option_dc91a3d8 {
return Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_k65b08ebe() -> Tstd_Option_dc91a3d8 { __nm_konst(7907203725270106715u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_k65b08ebe", k_strata_verification_lean_diff_with_curso_cd68cd61_k65b08ebe__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_k6cea6eed__nm_init() -> Arc<String> {
return Arc::new(String::from(":"));
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_k6cea6eed() -> Arc<String> { __nm_konst(14007438890720463727u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_k6cea6eed", k_strata_verification_lean_diff_with_curso_cd68cd61_k6cea6eed__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_k738fb4e6__nm_init() -> Arc<String> {
return Arc::new(String::from("ranks=l:i:"));
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_k738fb4e6() -> Arc<String> { __nm_konst(16015338804613783206u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_k738fb4e6", k_strata_verification_lean_diff_with_curso_cd68cd61_k738fb4e6__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_ka58f46fb__nm_init() -> Arc<Vec<Tstrata_verification_lean_diff_Op>> {
return Arc::new(Vec::<Tstrata_verification_lean_diff_Op>::new());
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_ka58f46fb() -> Arc<Vec<Tstrata_verification_lean_diff_Op>> { __nm_konst(3320274052560983148u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_ka58f46fb", k_strata_verification_lean_diff_with_curso_cd68cd61_ka58f46fb__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_kac747b47__nm_init() -> Arc<String> {
return Arc::new(String::from("lo=i:"));
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_kac747b47() -> Arc<String> { __nm_konst(1374588811964542370u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_kac747b47", k_strata_verification_lean_diff_with_curso_cd68cd61_kac747b47__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_kb4449615__nm_init() -> Arc<String> {
return Arc::new(String::from("name="));
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_kb4449615() -> Arc<String> { __nm_konst(13329591319928342942u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_kb4449615", k_strata_verification_lean_diff_with_curso_cd68cd61_kb4449615__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_kb7dae45b__nm_init() -> Tstrata_verification_lean_diff_Caller {
return Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(100u64)) };
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_kb7dae45b() -> Tstrata_verification_lean_diff_Caller { __nm_konst(859686694974022760u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_kb7dae45b", k_strata_verification_lean_diff_with_curso_cd68cd61_kb7dae45b__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_kbbb2d9b8__nm_init() -> Arc<Vec<Tstd_Tuple2_c305c835>> {
return Arc::new(Vec::<Tstd_Tuple2_c305c835>::new());
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_kbbb2d9b8() -> Arc<Vec<Tstd_Tuple2_c305c835>> { __nm_konst(16617406639805828903u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_kbbb2d9b8", k_strata_verification_lean_diff_with_curso_cd68cd61_kbbb2d9b8__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_kbc446d63__nm_init() -> Arc<String> {
return Arc::new(String::from("q_inp"));
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_kbc446d63() -> Arc<String> { __nm_konst(4828601111149828418u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_kbc446d63", k_strata_verification_lean_diff_with_curso_cd68cd61_kbc446d63__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_kc20a0aa3__nm_init() -> Arc<String> {
return Arc::new(String::from("q_high"));
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_kc20a0aa3() -> Arc<String> { __nm_konst(16678158786265524833u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_kc20a0aa3", k_strata_verification_lean_diff_with_curso_cd68cd61_kc20a0aa3__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_kc367af4f__nm_init() -> Arc<String> {
return Arc::new(String::from("names=l:"));
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_kc367af4f() -> Arc<String> { __nm_konst(10434420435771289989u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_kc367af4f", k_strata_verification_lean_diff_with_curso_cd68cd61_kc367af4f__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_kc934dcd9__nm_init() -> Arc<String> {
return Arc::new(String::from("3=b:1"));
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_kc934dcd9() -> Arc<String> { __nm_konst(4239694570524580364u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_kc934dcd9", k_strata_verification_lean_diff_with_curso_cd68cd61_kc934dcd9__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_kca64e8c1__nm_init() -> Arc<String> {
return Arc::new(String::from("q_in_pair_desc"));
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_kca64e8c1() -> Arc<String> { __nm_konst(5937913357792286850u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_kca64e8c1", k_strata_verification_lean_diff_with_curso_cd68cd61_kca64e8c1__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_kca83a414__nm_init() -> Arc<Vec<i64>> {
let mut t_0: Arc<Vec<i64>>;
let mut t_1: Big;
let mut t_2: Big;
let mut t_3: i64;
let mut t_4: Arc<Vec<i64>>;
let mut t_5: Big;
let mut t_6: i64;
t_0 = Arc::new(Vec::<i64>::new());
t_1 = __nm_blit("9223372036854775808");
t_2 = __nm_bneg(t_1);
if (((__nm_blt(t_2.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_2.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_3 = ((__nm_btos(t_2)) as i64);
t_4 = { let mut __t = t_0; let __v = t_3; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_5 = Big::S(9223372036854775807i64);
if (((__nm_blt(t_5.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_5.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_6 = ((__nm_btos(t_5)) as i64);
return { let mut __t = t_4; let __v = t_6; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_kca83a414() -> Arc<Vec<i64>> { __nm_konst(16051879258465209319u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_kca83a414", k_strata_verification_lean_diff_with_curso_cd68cd61_kca83a414__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_kcae7510b__nm_init() -> Arc<String> {
return Arc::new(String::from("2=seq:"));
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_kcae7510b() -> Arc<String> { __nm_konst(1007834535369611359u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_kcae7510b", k_strata_verification_lean_diff_with_curso_cd68cd61_kcae7510b__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_kcca6e4c3__nm_init() -> Arc<String> {
return Arc::new(String::from("1="));
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_kcca6e4c3() -> Arc<String> { __nm_konst(6339717176947221190u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_kcca6e4c3", k_strata_verification_lean_diff_with_curso_cd68cd61_kcca6e4c3__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_kd8b57df9__nm_init() -> Arc<String> {
return Arc::new(String::from(",i:"));
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_kd8b57df9() -> Arc<String> { __nm_konst(5919875712260191347u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_kd8b57df9", k_strata_verification_lean_diff_with_curso_cd68cd61_kd8b57df9__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_ke1e2f288__nm_init() -> Arc<String> {
return Arc::new(String::from("i:"));
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_ke1e2f288() -> Arc<String> { __nm_konst(18051755844068530498u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_ke1e2f288", k_strata_verification_lean_diff_with_curso_cd68cd61_ke1e2f288__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_ke4c3c480__nm_init() -> Arc<String> {
return Arc::new(String::from("q_pair"));
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_ke4c3c480() -> Arc<String> { __nm_konst(12736536749990529180u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_ke4c3c480", k_strata_verification_lean_diff_with_curso_cd68cd61_ke4c3c480__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_kf128f05d__nm_init() -> Arc<String> {
return Arc::new(String::from(",s:"));
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_kf128f05d() -> Arc<String> { __nm_konst(9463382730631740042u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_kf128f05d", k_strata_verification_lean_diff_with_curso_cd68cd61_kf128f05d__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_kf40f555e__nm_init() -> Arc<String> {
return Arc::new(String::from("q_name"));
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_kf40f555e() -> Arc<String> { __nm_konst(10761636793276990932u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_kf40f555e", k_strata_verification_lean_diff_with_curso_cd68cd61_kf40f555e__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_kf545dfed__nm_init() -> Arc<String> {
return Arc::new(String::from("page="));
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_kf545dfed() -> Arc<String> { __nm_konst(12176041791946537670u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_kf545dfed", k_strata_verification_lean_diff_with_curso_cd68cd61_kf545dfed__nm_init) }

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_l_0(mut cp_1: u64, mut a0: Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>> {
let mut t_2: u64;
let mut x_3: Tstrata_verification_lean_diff_Lcg;
let mut t_4: Tstd_Tuple2_7557765a;
let mut t_5: u8;
let mut r_284: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
t_2 = ((cp_1) ^ (7166760222146584429u64));
x_3 = Tstrata_verification_lean_diff_Lcg { f_0: t_2 };
t_4 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(x_3, 4u64);
t_5 = (((t_4.f_0.clone()) == (0u64)) as u8);
if (t_5) != 0 {
r_284 = a0;
} else {
r_284 = k_strata_verification_lean_diff_with_curso_cd68cd61_l_0_o0(t_4, a0);
}
return r_284;
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_l_0_o0(mut t_4: Tstd_Tuple2_7557765a, mut a0: Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>> {
let mut t_6: Tstd_Tuple2_7557765a;
let mut t_7: u8;
let mut r_13: Tstd_Tuple2_6bb4b856;
let mut t_14: Tstd_Tuple2_7557765a;
let mut t_15: u8;
let mut r_20: Tstd_Tuple2_7557765a;
let mut t_21: Tstd_Tuple2_7557765a;
let mut x_22: i64;
let mut t_23: Tstd_Tuple2_7557765a;
let mut t_24: u8;
let mut r_28: i64;
let mut x_29: i64;
let mut x_30: i64;
let mut t_31: Big;
let mut t_32: i64;
let mut t_33: u8;
let mut r_37: i64;
let mut x_38: i64;
let mut t_39: Big;
let mut t_40: i64;
let mut t_41: u8;
let mut r_45: i64;
let mut x_46: i64;
let mut t_47: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_48: Tstrata_verification_lean_diff_Caller;
let mut t_49: Arc<Vec<Arc<String>>>;
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
let mut t_52: Arc<Vec<Arc<String>>>;
let mut t_53: Arc<String>;
let mut t_54: Big;
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
let mut t_59: Big;
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Arc<Vec<Arc<String>>>;
let mut t_63: Arc<String>;
let mut t_64: Arc<Vec<Arc<String>>>;
let mut t_65: Tstrata_verification_lean_diff_OpKind;
let mut t_66: Tstd_Option_dc91a3d8;
let mut t_67: Tstrata_verification_lean_diff_Op;
let mut x_68: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_69: Tstd_Tuple2_7557765a;
let mut t_70: u8;
let mut r_165: Tstd_Tuple3_8d4b9b2a;
let mut t_166: Tstd_Tuple2_7557765a;
let mut t_167: Arc<String>;
let mut t_168: u8;
let mut r_179: u64;
let mut t_180: Big;
let mut t_181: Arc<String>;
let mut t_182: Arc<String>;
let mut x_183: Arc<Vec<Arc<String>>>;
let mut t_184: Tstd_Tuple2_7557765a;
let mut t_185: Big;
let mut t_186: u64;
let mut t_187: Big;
let mut t_188: Arc<Vec<Big>>;
let mut t_189: Tstd_Tuple2_47d8a419;
let mut t_190: Tstd_Tuple2_47d8a419;
let mut t_192: u64;
let mut t_193: u64;
let mut x_267: Big;
let mut t_268: Big;
let mut x_269: Big;
let mut t_270: Big;
let mut t_271: Big;
let mut t_272: u64;
let mut t_273: Tstd_Tuple2_7557765a;
let mut t_274: Big;
let mut x_275: Big;
let mut t_276: Big;
let mut t_277: Big;
let mut t_278: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_279: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_280: Big;
let mut t_281: Big;
let mut t_282: Big;
let mut t_283: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut r_284: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
t_6 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_4.f_1, 4u64);
t_7 = (((t_6.f_0.clone()) == (0u64)) as u8);
if (t_7) != 0 {
r_13 = k_strata_verification_lean_diff_with_curso_cd68cd61_l_0_o4(t_6);
} else {
r_13 = k_strata_verification_lean_diff_with_curso_cd68cd61_l_0_o5(t_6);
}
t_14 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(r_13.f_1.clone(), 8u64);
t_15 = (((t_14.f_0.clone()) == (0u64)) as u8);
if (t_15) != 0 {
r_20 = k_strata_verification_lean_diff_with_curso_cd68cd61_l_0_o6(t_14);
} else {
r_20 = k_strata_verification_lean_diff_with_curso_cd68cd61_l_0_o7(t_14);
}
t_21 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(r_20.f_1.clone(), 10u64);
x_22 = ((t_21.f_0) as i64);
t_23 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_21.f_1, 2u64);
t_24 = (((t_23.f_0) == (0u64)) as u8);
if (t_24) != 0 {
let mut t_25: Big;
t_25 = Big::S(1i64);
if (((__nm_blt(t_25.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_25.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
r_28 = ((__nm_btos(t_25)) as i64);
} else {
let mut t_26: Big;
let mut t_27: Big;
t_26 = Big::S(1i64);
t_27 = __nm_bneg(t_26);
if (((__nm_blt(t_27.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_27.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
r_28 = ((__nm_btos(t_27)) as i64);
}
x_29 = r_28;
x_30 = ((r_20.f_0.clone()) as i64);
t_31 = Big::S(1i64);
if (((__nm_blt(t_31.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_31.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_32 = ((__nm_btos(t_31)) as i64);
t_33 = (((x_29) == (t_32)) as u8);
if (t_33) != 0 {
r_37 = x_22;
} else {
r_37 = k_strata_verification_lean_diff_with_curso_cd68cd61_l_0_o8(x_22, x_30);
}
x_38 = r_37;
t_39 = Big::S(1i64);
if (((__nm_blt(t_39.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_39.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_40 = ((__nm_btos(t_39)) as i64);
t_41 = (((x_29) == (t_40)) as u8);
if (t_41) != 0 {
r_45 = k_strata_verification_lean_diff_with_curso_cd68cd61_l_0_o9(x_22, x_30);
} else {
r_45 = x_22;
}
x_46 = r_45;
t_47 = k_strata_verification_lean_diff_with_curso_cd68cd61_ka58f46fb();
t_48 = k_strata_verification_lean_diff_with_curso_cd68cd61_kb7dae45b();
t_49 = k_strata_verification_lean_diff_with_curso_cd68cd61_k251cc943();
t_50 = k_strata_verification_lean_diff_with_curso_cd68cd61_kcca6e4c3();
t_51 = __nm_cat(t_50, &*{r_13.f_0.clone()});
t_52 = { let mut __t = t_49; let __v = t_51; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_53 = k_strata_verification_lean_diff_with_curso_cd68cd61_kcae7510b();
t_54 = __nm_bofs(((x_22) as i128));
t_55 = __nm_bdec(t_54);
t_56 = __nm_cat(t_53, &*{t_55});
t_57 = k_strata_verification_lean_diff_with_curso_cd68cd61_k6cea6eed();
t_58 = __nm_cat(t_56, &*{t_57});
t_59 = __nm_bofs(((x_29) as i128));
t_60 = __nm_bdec(t_59);
t_61 = __nm_cat(t_58, &*{t_60});
t_62 = { let mut __t = t_52; let __v = t_61; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_63 = k_strata_verification_lean_diff_with_curso_cd68cd61_kc934dcd9();
t_64 = { let mut __t = t_62; let __v = t_63; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_65 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C32(r_20.f_0.clone(), t_64)) };
t_66 = k_strata_verification_lean_diff_with_curso_cd68cd61_k65b08ebe();
t_67 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_48, f_2: 1u64, f_3: t_65, f_4: t_66 };
x_68 = { let mut __t = t_47; let __v = t_67; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_69 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_23.f_1, 8u64);
t_70 = (((t_69.f_0.clone()) == (6u64)) as u8);
if (t_70) != 0 {
r_165 = k_strata_verification_lean_diff_with_curso_cd68cd61_l_0_o10(r_13, t_69);
} else {
r_165 = k_strata_verification_lean_diff_with_curso_cd68cd61_l_0_o1(t_69, r_13, x_38, x_46, r_20.clone());
}
t_166 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(r_165.f_2, 5u64);
t_167 = k_strata_verification_lean_diff_with_curso_cd68cd61_kf545dfed();
t_168 = (((t_166.f_0.clone()) == (0u64)) as u8);
if (t_168) != 0 {
r_179 = 1u64;
} else {
r_179 = k_strata_verification_lean_diff_with_curso_cd68cd61_l_0_o2(t_166.clone());
}
t_180 = __nm_bofu(((r_179) as u128));
t_181 = __nm_bdec(t_180);
t_182 = __nm_cat(t_167, &*{t_181});
x_183 = { let mut __t = r_165.f_1; let __v = t_182; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_184 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_166.f_1, 6u64);
t_185 = Big::S(0i64);
t_186 = (3u64).wrapping_add(t_184.f_0);
t_187 = __nm_bofu(((t_186) as u128));
t_188 = k_std_array_range_b5e8a0dd_u(t_185, t_187);
t_189 = Tstd_Tuple2_47d8a419 { f_0: t_184.f_1, f_1: x_68 };
t_190 = t_189;
t_192 = 0u64;
t_193 = (t_188.len() as u64);
'l_L_194: loop {
__nm_tick("strata.verification.lean_diff.with_cursor_moves");
let mut t_191: Big;
let mut t_195: Big;
let mut t_196: u8;
let mut r_261: Tstd_Tuple3_b18943ad;
let mut t_262: Tstrata_verification_lean_diff_Caller;
let mut t_263: Tstrata_verification_lean_diff_OpKind;
let mut t_264: Tstd_Option_dc91a3d8;
let mut t_265: Tstrata_verification_lean_diff_Op;
let mut x_266: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
if ((((t_192) >= (t_193)) as u8)) != 0 {
break 'l_L_194;
} else {
}
t_191 = t_188[__nm_ix(t_192)].clone();
t_195 = Big::S(0i64);
t_196 = __nm_blt(t_195, t_191);
if (t_196) != 0 {
r_261 = k_strata_verification_lean_diff_with_curso_cd68cd61_l_0_o3(t_190, r_20.clone(), x_38, x_183.clone());
} else {
r_261 = Tstd_Tuple3_b18943ad { f_0: x_183.clone(), f_1: t_190.f_0, f_2: t_190.f_1 };
}
t_262 = k_strata_verification_lean_diff_with_curso_cd68cd61_kb7dae45b();
t_263 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C20(r_165.f_0.clone(), r_261.f_0)) };
t_264 = k_strata_verification_lean_diff_with_curso_cd68cd61_k65b08ebe();
t_265 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_262, f_2: 1u64, f_3: t_263, f_4: t_264 };
x_266 = { let mut __t = r_261.f_2; let __v = t_265; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_190 = Tstd_Tuple2_47d8a419 { f_0: r_261.f_1, f_1: x_266 };
t_192 = (t_192).wrapping_add(1u64);
}
x_267 = __nm_bofu((((a0.len() as u64)) as u128));
t_268 = Big::S(2i64);
if (__nm_beq(t_268.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_269 = __nm_bediv(x_267, t_268);
t_270 = Big::S(1i64);
t_271 = __nm_badd(x_269.clone(), t_270);
if (((__nm_blt(t_271.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_271.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_272 = ((__nm_btos(t_271)) as u64);
t_273 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_190.f_0, t_272);
t_274 = __nm_bofu(((t_273.f_0) as u128));
x_275 = __nm_badd(x_269, t_274);
t_276 = Big::S(0i64);
t_277 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_276.clone(), Big::S(0i64))) | (((__nm_blt(x_275.clone(), Big::S(0i64))) | (((__nm_blt(t_277.clone(), t_276.clone())) | (__nm_blt(__nm_bsub(t_277.clone(), t_276.clone()), x_275.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_278 = __nm_arr_slice("strata.verification.lean_diff.with_cursor_moves", a0.clone(), ((__nm_btos(t_276)) as u64), ((__nm_btos(x_275.clone())) as u64));
t_279 = k_std_array_concat_f8f7cdcc_u(t_278, t_190.f_1);
t_280 = __nm_bofu((((a0.len() as u64)) as u128));
t_281 = __nm_bsub(t_280, x_275.clone());
t_282 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(x_275.clone(), Big::S(0i64))) | (((__nm_blt(t_281.clone(), Big::S(0i64))) | (((__nm_blt(t_282.clone(), x_275.clone())) | (__nm_blt(__nm_bsub(t_282.clone(), x_275.clone()), t_281.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_283 = __nm_arr_slice("strata.verification.lean_diff.with_cursor_moves", a0, ((__nm_btos(x_275)) as u64), ((__nm_btos(t_281)) as u64));
r_284 = k_std_array_concat_f8f7cdcc_u(t_279, t_283);
return r_284;
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_l_0_o1(mut t_69: Tstd_Tuple2_7557765a, mut r_13: Tstd_Tuple2_6bb4b856, mut x_38: i64, mut x_46: i64, mut r_20: Tstd_Tuple2_7557765a) -> Tstd_Tuple3_8d4b9b2a {
let mut t_76: u8;
let mut r_164: Tstd_Tuple3_8d4b9b2a;
let mut r_165: Tstd_Tuple3_8d4b9b2a;
t_76 = (((t_69.f_0.clone()) == (7u64)) as u8);
if (t_76) != 0 {
let mut t_77: Tstd_Tuple2_6bb4b856;
let mut t_78: Arc<String>;
let mut t_79: Arc<Vec<Arc<String>>>;
let mut t_80: Arc<String>;
let mut t_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut t_84: Arc<String>;
let mut t_85: Arc<Vec<Arc<String>>>;
t_77 = k_strata_verification_lean_diff_word_3de29cea(t_69.f_1);
t_78 = k_strata_verification_lean_diff_with_curso_cd68cd61_kbc446d63();
t_79 = k_strata_verification_lean_diff_with_curso_cd68cd61_k251cc943();
t_80 = k_strata_verification_lean_diff_with_curso_cd68cd61_kc367af4f();
t_81 = __nm_cat(t_80, &*{r_13.f_0});
t_82 = k_strata_verification_lean_diff_with_curso_cd68cd61_kf128f05d();
t_83 = __nm_cat(t_81, &*{t_82});
t_84 = __nm_cat(t_83, &*{t_77.f_0});
t_85 = { let mut __t = t_79; let __v = t_84; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
r_164 = Tstd_Tuple3_8d4b9b2a { f_0: t_78, f_1: t_85, f_2: t_77.f_1 };
} else {
let mut t_86: u8;
let mut r_163: Tstd_Tuple3_8d4b9b2a;
t_86 = (((t_69.f_0.clone()) == (0u64)) as u8);
if (t_86) != 0 {
let mut t_87: Tstd_Tuple2_7557765a;
let mut t_88: Tstd_Tuple2_7557765a;
let mut t_89: Arc<String>;
let mut t_90: Arc<Vec<Arc<String>>>;
let mut t_91: Arc<String>;
let mut t_92: i64;
let mut t_93: i64;
let mut t_94: Big;
let mut t_95: i64;
let mut t_96: i64;
let mut t_97: Big;
let mut t_98: Arc<String>;
let mut t_99: Arc<String>;
let mut t_100: Arc<Vec<Arc<String>>>;
let mut t_101: Arc<String>;
let mut t_102: i64;
let mut t_103: i64;
let mut t_104: Big;
let mut t_105: i64;
let mut t_106: i64;
let mut t_107: Big;
let mut t_108: Arc<String>;
let mut t_109: Arc<String>;
let mut t_110: Arc<Vec<Arc<String>>>;
t_87 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_69.f_1, 3u64);
t_88 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_87.f_1, 3u64);
t_89 = k_strata_verification_lean_diff_with_curso_cd68cd61_k0846983b();
t_90 = k_strata_verification_lean_diff_with_curso_cd68cd61_k251cc943();
t_91 = k_strata_verification_lean_diff_with_curso_cd68cd61_kac747b47();
t_92 = ((t_87.f_0) as i64);
t_93 = (x_38).wrapping_add(t_92);
t_94 = Big::S(1i64);
if (((__nm_blt(t_94.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_94.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_95 = ((__nm_btos(t_94)) as i64);
t_96 = (t_93).wrapping_sub(t_95);
t_97 = __nm_bofs(((t_96) as i128));
t_98 = __nm_bdec(t_97);
t_99 = __nm_cat(t_91, &*{t_98});
t_100 = { let mut __t = t_90; let __v = t_99; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_101 = k_strata_verification_lean_diff_with_curso_cd68cd61_k561ab4d5();
t_102 = ((t_88.f_0) as i64);
t_103 = (x_46).wrapping_add(t_102);
t_104 = Big::S(1i64);
if (((__nm_blt(t_104.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_104.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_105 = ((__nm_btos(t_104)) as i64);
t_106 = (t_103).wrapping_sub(t_105);
t_107 = __nm_bofs(((t_106) as i128));
t_108 = __nm_bdec(t_107);
t_109 = __nm_cat(t_101, &*{t_108});
t_110 = { let mut __t = t_100; let __v = t_109; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
r_163 = Tstd_Tuple3_8d4b9b2a { f_0: t_89, f_1: t_110, f_2: t_88.f_1 };
} else {
let mut t_111: u8;
let mut r_162: Tstd_Tuple3_8d4b9b2a;
t_111 = (((t_69.f_0.clone()) == (1u64)) as u8);
if (t_111) != 0 {
let mut t_112: Arc<String>;
let mut t_113: Arc<Vec<Arc<String>>>;
t_112 = k_strata_verification_lean_diff_with_curso_cd68cd61_kc20a0aa3();
t_113 = k_strata_verification_lean_diff_with_curso_cd68cd61_k251cc943();
r_162 = Tstd_Tuple3_8d4b9b2a { f_0: t_112, f_1: t_113, f_2: t_69.f_1 };
} else {
let mut t_114: u8;
let mut r_161: Tstd_Tuple3_8d4b9b2a;
t_114 = (((t_69.f_0.clone()) == (2u64)) as u8);
if (t_114) != 0 {
let mut t_115: Arc<String>;
let mut t_116: Arc<Vec<Arc<String>>>;
let mut t_117: Arc<String>;
let mut t_118: Arc<String>;
let mut t_119: Arc<Vec<Arc<String>>>;
t_115 = k_strata_verification_lean_diff_with_curso_cd68cd61_ke4c3c480();
t_116 = k_strata_verification_lean_diff_with_curso_cd68cd61_k251cc943();
t_117 = k_strata_verification_lean_diff_with_curso_cd68cd61_kb4449615();
t_118 = __nm_cat(t_117, &*{r_13.f_0});
t_119 = { let mut __t = t_116; let __v = t_118; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
r_161 = Tstd_Tuple3_8d4b9b2a { f_0: t_115, f_1: t_119, f_2: t_69.f_1 };
} else {
let mut t_120: u8;
let mut r_160: Tstd_Tuple3_8d4b9b2a;
t_120 = (((t_69.f_0.clone()) == (3u64)) as u8);
if (t_120) != 0 {
let mut t_121: Tstd_Tuple2_6bb4b856;
let mut t_122: Arc<String>;
let mut t_123: Arc<Vec<Arc<String>>>;
let mut t_124: Arc<String>;
let mut t_125: Arc<String>;
let mut t_126: Arc<String>;
let mut t_127: Arc<String>;
let mut t_128: Arc<String>;
let mut t_129: Arc<Vec<Arc<String>>>;
t_121 = k_strata_verification_lean_diff_word_3de29cea(t_69.f_1);
t_122 = k_strata_verification_lean_diff_with_curso_cd68cd61_k54e1e461();
t_123 = k_strata_verification_lean_diff_with_curso_cd68cd61_k251cc943();
t_124 = k_strata_verification_lean_diff_with_curso_cd68cd61_kc367af4f();
t_125 = __nm_cat(t_124, &*{r_13.f_0});
t_126 = k_strata_verification_lean_diff_with_curso_cd68cd61_kf128f05d();
t_127 = __nm_cat(t_125, &*{t_126});
t_128 = __nm_cat(t_127, &*{t_121.f_0});
t_129 = { let mut __t = t_123; let __v = t_128; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
r_160 = Tstd_Tuple3_8d4b9b2a { f_0: t_122, f_1: t_129, f_2: t_121.f_1 };
} else {
let mut t_130: u8;
let mut r_159: Tstd_Tuple3_8d4b9b2a;
t_130 = (((t_69.f_0) == (4u64)) as u8);
if (t_130) != 0 {
let mut t_131: Arc<String>;
let mut t_132: Arc<Vec<Arc<String>>>;
let mut t_133: Arc<String>;
let mut t_134: Arc<String>;
let mut t_135: Arc<Vec<Arc<String>>>;
t_131 = k_strata_verification_lean_diff_with_curso_cd68cd61_kca64e8c1();
t_132 = k_strata_verification_lean_diff_with_curso_cd68cd61_k251cc943();
t_133 = k_strata_verification_lean_diff_with_curso_cd68cd61_kc367af4f();
t_134 = __nm_cat(t_133, &*{r_13.f_0});
t_135 = { let mut __t = t_132; let __v = t_134; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
r_159 = Tstd_Tuple3_8d4b9b2a { f_0: t_131, f_1: t_135, f_2: t_69.f_1 };
} else {
let mut t_136: Tstd_Tuple2_7557765a;
let mut t_137: Tstd_Tuple2_7557765a;
let mut t_138: Arc<String>;
let mut t_139: Arc<Vec<Arc<String>>>;
let mut t_140: Arc<String>;
let mut t_141: i64;
let mut t_142: i64;
let mut t_143: Big;
let mut t_144: Arc<String>;
let mut t_145: Arc<String>;
let mut t_146: Arc<String>;
let mut t_147: Arc<String>;
let mut t_148: i64;
let mut t_149: i64;
let mut t_150: Big;
let mut t_151: Arc<String>;
let mut t_152: Arc<String>;
let mut t_153: Arc<String>;
let mut t_154: Arc<String>;
let mut t_155: Big;
let mut t_156: Arc<String>;
let mut t_157: Arc<String>;
let mut t_158: Arc<Vec<Arc<String>>>;
t_136 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_69.f_1, r_20.f_0.clone());
t_137 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_136.f_1, r_20.f_0);
t_138 = k_strata_verification_lean_diff_with_curso_cd68cd61_k4e232def();
t_139 = k_strata_verification_lean_diff_with_curso_cd68cd61_k251cc943();
t_140 = k_strata_verification_lean_diff_with_curso_cd68cd61_k738fb4e6();
t_141 = ((t_136.f_0) as i64);
t_142 = (x_38).wrapping_add(t_141);
t_143 = __nm_bofs(((t_142) as i128));
t_144 = __nm_bdec(t_143);
t_145 = __nm_cat(t_140, &*{t_144});
t_146 = k_strata_verification_lean_diff_with_curso_cd68cd61_kd8b57df9();
t_147 = __nm_cat(t_145, &*{t_146});
t_148 = ((t_137.f_0) as i64);
t_149 = (x_38).wrapping_add(t_148);
t_150 = __nm_bofs(((t_149) as i128));
t_151 = __nm_bdec(t_150);
t_152 = __nm_cat(t_147, &*{t_151});
t_153 = k_strata_verification_lean_diff_with_curso_cd68cd61_kd8b57df9();
t_154 = __nm_cat(t_152, &*{t_153});
t_155 = __nm_bofs(((x_46) as i128));
t_156 = __nm_bdec(t_155);
t_157 = __nm_cat(t_154, &*{t_156});
t_158 = { let mut __t = t_139; let __v = t_157; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
r_159 = Tstd_Tuple3_8d4b9b2a { f_0: t_138, f_1: t_158, f_2: t_137.f_1 };
}
r_160 = r_159;
}
r_161 = r_160;
}
r_162 = r_161;
}
r_163 = r_162;
}
r_164 = r_163;
}
r_165 = r_164;
return r_165;
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_l_0_o10(mut r_13: Tstd_Tuple2_6bb4b856, mut t_69: Tstd_Tuple2_7557765a) -> Tstd_Tuple3_8d4b9b2a {
let mut t_71: Arc<String>;
let mut t_72: Arc<Vec<Arc<String>>>;
let mut t_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Arc<Vec<Arc<String>>>;
let mut r_165: Tstd_Tuple3_8d4b9b2a;
t_71 = k_strata_verification_lean_diff_with_curso_cd68cd61_kf40f555e();
t_72 = k_strata_verification_lean_diff_with_curso_cd68cd61_k251cc943();
t_73 = k_strata_verification_lean_diff_with_curso_cd68cd61_kb4449615();
t_74 = __nm_cat(t_73, &*{r_13.f_0});
t_75 = { let mut __t = t_72; let __v = t_74; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
r_165 = Tstd_Tuple3_8d4b9b2a { f_0: t_71, f_1: t_75, f_2: t_69.f_1 };
return r_165;
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_l_0_o2(mut t_166: Tstd_Tuple2_7557765a) -> u64 {
let mut t_169: u8;
let mut r_178: u64;
let mut r_179: u64;
t_169 = (((t_166.f_0.clone()) == (1u64)) as u8);
if (t_169) != 0 {
r_178 = 2u64;
} else {
let mut t_170: u8;
let mut t_171: u8;
let mut t_172: u8;
let mut t_173: u8;
let mut t_174: u8;
let mut r_177: u64;
t_170 = (((t_166.f_0.clone()) < (2u64)) as u8);
t_171 = ((t_170) ^ (1u8));
t_172 = (((3u64) < (t_166.f_0.clone())) as u8);
t_173 = ((t_172) ^ (1u8));
t_174 = ((t_171) & (t_173));
if (t_174) != 0 {
r_177 = 3u64;
} else {
let mut t_175: u8;
let mut r_176: u64;
t_175 = (((t_166.f_0) == (4u64)) as u8);
if (t_175) != 0 {
r_176 = 50u64;
} else {
r_176 = 50u64;
}
r_177 = r_176;
}
r_178 = r_177;
}
r_179 = r_178;
return r_179;
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_l_0_o3(mut t_190: Tstd_Tuple2_47d8a419, mut r_20: Tstd_Tuple2_7557765a, mut x_38: i64, mut x_183: Arc<Vec<Arc<String>>>) -> Tstd_Tuple3_b18943ad {
let mut t_197: Tstd_Tuple2_7557765a;
let mut t_198: u8;
let mut t_199: u8;
let mut r_258: Tstd_Tuple2_47d8a419;
let mut t_259: Arc<String>;
let mut t_260: Arc<Vec<Arc<String>>>;
let mut r_261: Tstd_Tuple3_b18943ad;
t_197 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_190.f_0, 4u64);
t_198 = (((t_197.f_0) == (0u64)) as u8);
t_199 = ((t_198) ^ (1u8));
if (t_199) != 0 {
let mut t_200: Tstd_Tuple2_7557765a;
let mut t_201: u8;
let mut r_253: Tstd_Tuple2_45ef2c52;
let mut t_254: Tstrata_verification_lean_diff_Caller;
let mut t_255: Tstd_Option_dc91a3d8;
let mut t_256: Tstrata_verification_lean_diff_Op;
let mut x_257: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
t_200 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_197.f_1, 10u64);
t_201 = (((t_200.f_0.clone()) == (0u64)) as u8);
if (t_201) != 0 {
let mut t_202: u64;
let mut t_203: Tstd_Option_dc91a3d8;
let mut t_204: Tstrata_verification_lean_diff_OpKind;
t_202 = k_strata_verification_lean_diff_CURSOR_REC_9cf6d679(0u8);
t_203 = k_strata_verification_lean_diff_with_curso_cd68cd61_k65b08ebe();
t_204 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C3(t_202, t_203)) };
r_253 = Tstd_Tuple2_45ef2c52 { f_0: t_204, f_1: t_200.f_1 };
} else {
let mut t_205: u8;
let mut r_252: Tstd_Tuple2_45ef2c52;
t_205 = (((t_200.f_0.clone()) == (1u64)) as u8);
if (t_205) != 0 {
let mut t_206: Tstd_Tuple2_6bb4b856;
let mut t_207: u64;
let mut t_208: Tstd_Option_dc91a3d8;
let mut t_209: Arc<Vec<Tstd_Tuple2_c305c835>>;
let mut t_210: Arc<String>;
let mut t_211: Arc<String>;
let mut t_212: Tstd_Tuple2_c305c835;
let mut t_213: Arc<Vec<Tstd_Tuple2_c305c835>>;
let mut t_214: Tstrata_verification_lean_diff_OpKind;
t_206 = k_strata_verification_lean_diff_word_3de29cea(t_200.f_1);
t_207 = k_strata_verification_lean_diff_CURSOR_REC_9cf6d679(0u8);
t_208 = k_strata_verification_lean_diff_with_curso_cd68cd61_k65b08ebe();
t_209 = k_strata_verification_lean_diff_with_curso_cd68cd61_kbbb2d9b8();
t_210 = k_strata_verification_lean_diff_with_curso_cd68cd61_k5062ef3f();
t_211 = __nm_cat(t_210, &*{t_206.f_0});
t_212 = Tstd_Tuple2_c305c835 { f_0: 1u64, f_1: t_211 };
t_213 = { let mut __t = t_209; let __v = t_212; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_214 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C2(t_207, t_208, t_213)) };
r_252 = Tstd_Tuple2_45ef2c52 { f_0: t_214, f_1: t_206.f_1 };
} else {
let mut t_215: u8;
let mut r_251: Tstd_Tuple2_45ef2c52;
t_215 = (((t_200.f_0.clone()) == (2u64)) as u8);
if (t_215) != 0 {
let mut t_216: u64;
let mut t_217: Tstd_Option_dc91a3d8;
let mut t_218: Arc<Vec<Tstd_Tuple2_c305c835>>;
let mut t_219: Tstrata_verification_lean_diff_OpKind;
t_216 = k_strata_verification_lean_diff_CURSOR_REC_9cf6d679(0u8);
t_217 = k_strata_verification_lean_diff_with_curso_cd68cd61_k65b08ebe();
t_218 = k_strata_verification_lean_diff_with_curso_cd68cd61_k3e2b4303();
t_219 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C2(t_216, t_217, t_218)) };
r_251 = Tstd_Tuple2_45ef2c52 { f_0: t_219, f_1: t_200.f_1 };
} else {
let mut t_220: u8;
let mut r_250: Tstd_Tuple2_45ef2c52;
t_220 = (((t_200.f_0) == (3u64)) as u8);
if (t_220) != 0 {
let mut t_221: Arc<Vec<i64>>;
let mut t_222: Tstd_Tuple2_96f9e85c;
let mut t_223: u64;
let mut t_224: Tstd_Option_dc91a3d8;
let mut t_225: Arc<Vec<Tstd_Tuple2_c305c835>>;
let mut t_226: Arc<String>;
let mut t_227: Big;
let mut t_228: Arc<String>;
let mut t_229: Arc<String>;
let mut t_230: Tstd_Tuple2_c305c835;
let mut t_231: Arc<Vec<Tstd_Tuple2_c305c835>>;
let mut t_232: Tstrata_verification_lean_diff_OpKind;
t_221 = k_strata_verification_lean_diff_with_curso_cd68cd61_kca83a414();
t_222 = k_strata_verification_lean_diff_Lcg_pick_878a840c_u(t_200.f_1, t_221);
t_223 = k_strata_verification_lean_diff_CURSOR_REC_9cf6d679(0u8);
t_224 = k_strata_verification_lean_diff_with_curso_cd68cd61_k65b08ebe();
t_225 = k_strata_verification_lean_diff_with_curso_cd68cd61_kbbb2d9b8();
t_226 = k_strata_verification_lean_diff_with_curso_cd68cd61_ke1e2f288();
t_227 = __nm_bofs(((t_222.f_0) as i128));
t_228 = __nm_bdec(t_227);
t_229 = __nm_cat(t_226, &*{t_228});
t_230 = Tstd_Tuple2_c305c835 { f_0: 2u64, f_1: t_229 };
t_231 = { let mut __t = t_225; let __v = t_230; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_232 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C2(t_223, t_224, t_231)) };
r_250 = Tstd_Tuple2_45ef2c52 { f_0: t_232, f_1: t_222.f_1 };
} else {
let mut t_233: u64;
let mut t_234: Tstd_Tuple2_7557765a;
let mut t_235: u64;
let mut t_236: Tstd_Option_dc91a3d8;
let mut t_237: Arc<Vec<Tstd_Tuple2_c305c835>>;
let mut t_238: Arc<String>;
let mut t_239: i64;
let mut t_240: i64;
let mut t_241: Big;
let mut t_242: i64;
let mut t_243: i64;
let mut t_244: Big;
let mut t_245: Arc<String>;
let mut t_246: Arc<String>;
let mut t_247: Tstd_Tuple2_c305c835;
let mut t_248: Arc<Vec<Tstd_Tuple2_c305c835>>;
let mut t_249: Tstrata_verification_lean_diff_OpKind;
t_233 = (r_20.f_0).wrapping_add(6u64);
t_234 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_200.f_1, t_233);
t_235 = k_strata_verification_lean_diff_CURSOR_REC_9cf6d679(0u8);
t_236 = k_strata_verification_lean_diff_with_curso_cd68cd61_k65b08ebe();
t_237 = k_strata_verification_lean_diff_with_curso_cd68cd61_kbbb2d9b8();
t_238 = k_strata_verification_lean_diff_with_curso_cd68cd61_ke1e2f288();
t_239 = ((t_234.f_0) as i64);
t_240 = (x_38).wrapping_add(t_239);
t_241 = Big::S(3i64);
if (((__nm_blt(t_241.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_241.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_242 = ((__nm_btos(t_241)) as i64);
t_243 = (t_240).wrapping_sub(t_242);
t_244 = __nm_bofs(((t_243) as i128));
t_245 = __nm_bdec(t_244);
t_246 = __nm_cat(t_238, &*{t_245});
t_247 = Tstd_Tuple2_c305c835 { f_0: 2u64, f_1: t_246 };
t_248 = { let mut __t = t_237; let __v = t_247; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_249 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C2(t_235, t_236, t_248)) };
r_250 = Tstd_Tuple2_45ef2c52 { f_0: t_249, f_1: t_234.f_1 };
}
r_251 = r_250;
}
r_252 = r_251;
}
r_253 = r_252;
}
t_254 = k_strata_verification_lean_diff_with_curso_cd68cd61_kb7dae45b();
t_255 = k_strata_verification_lean_diff_with_curso_cd68cd61_k65b08ebe();
t_256 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_254, f_2: 1u64, f_3: r_253.f_0, f_4: t_255 };
x_257 = { let mut __t = t_190.f_1; let __v = t_256; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
r_258 = Tstd_Tuple2_47d8a419 { f_0: r_253.f_1, f_1: x_257 };
} else {
r_258 = Tstd_Tuple2_47d8a419 { f_0: t_197.f_1, f_1: t_190.f_1 };
}
t_259 = k_strata_verification_lean_diff_with_curso_cd68cd61_k0e6ea7a8();
t_260 = { let mut __t = x_183; let __v = t_259; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
r_261 = Tstd_Tuple3_b18943ad { f_0: t_260, f_1: r_258.f_0, f_2: r_258.f_1 };
return r_261;
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_l_0_o4(mut t_6: Tstd_Tuple2_7557765a) -> Tstd_Tuple2_6bb4b856 {
let mut t_8: Arc<Vec<Arc<String>>>;
let mut t_9: Tstd_Tuple2_6bb4b856;
let mut r_13: Tstd_Tuple2_6bb4b856;
t_8 = k_strata_verification_lean_diff_LONG_NAMES_6bd9b0f0(0u8);
t_9 = k_strata_verification_lean_diff_Lcg_pick_01f2e795_u(t_6.f_1, t_8);
r_13 = Tstd_Tuple2_6bb4b856 { f_0: t_9.f_0, f_1: t_9.f_1 };
return r_13;
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_l_0_o5(mut t_6: Tstd_Tuple2_7557765a) -> Tstd_Tuple2_6bb4b856 {
let mut t_10: Tstd_Tuple2_6bb4b856;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut r_13: Tstd_Tuple2_6bb4b856;
t_10 = k_strata_verification_lean_diff_word_3de29cea(t_6.f_1);
t_11 = k_strata_verification_lean_diff_with_curso_cd68cd61_k5062ef3f();
t_12 = __nm_cat(t_11, &*{t_10.f_0});
r_13 = Tstd_Tuple2_6bb4b856 { f_0: t_12, f_1: t_10.f_1 };
return r_13;
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_l_0_o6(mut t_14: Tstd_Tuple2_7557765a) -> Tstd_Tuple2_7557765a {
let mut t_16: Tstd_Tuple2_7557765a;
let mut t_17: u64;
let mut r_20: Tstd_Tuple2_7557765a;
t_16 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_14.f_1, 3u64);
t_17 = (199u64).wrapping_add(t_16.f_0);
r_20 = Tstd_Tuple2_7557765a { f_0: t_17, f_1: t_16.f_1 };
return r_20;
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_l_0_o7(mut t_14: Tstd_Tuple2_7557765a) -> Tstd_Tuple2_7557765a {
let mut t_18: Tstd_Tuple2_7557765a;
let mut t_19: u64;
let mut r_20: Tstd_Tuple2_7557765a;
t_18 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_14.f_1, 30u64);
t_19 = (4u64).wrapping_add(t_18.f_0);
r_20 = Tstd_Tuple2_7557765a { f_0: t_19, f_1: t_18.f_1 };
return r_20;
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_l_0_o8(mut x_22: i64, mut x_30: i64) -> i64 {
let mut t_34: i64;
let mut t_35: Big;
let mut t_36: i64;
let mut r_37: i64;
t_34 = (x_22).wrapping_sub(x_30);
t_35 = Big::S(1i64);
if (((__nm_blt(t_35.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_35.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_36 = ((__nm_btos(t_35)) as i64);
r_37 = (t_34).wrapping_add(t_36);
return r_37;
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_l_0_o9(mut x_22: i64, mut x_30: i64) -> i64 {
let mut t_42: i64;
let mut t_43: Big;
let mut t_44: i64;
let mut r_45: i64;
t_42 = (x_22).wrapping_add(x_30);
t_43 = Big::S(1i64);
if (((__nm_blt(t_43.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_43.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_44 = ((__nm_btos(t_43)) as i64);
r_45 = (t_42).wrapping_sub(t_44);
return r_45;
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_u(mut a0: u64, mut a1: Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>> {
let mut t_0: u64;
let mut x_1: Tstrata_verification_lean_diff_Lcg;
let mut t_2: Tstd_Tuple2_7557765a;
let mut t_3: u8;
let mut r_282: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
t_0 = ((a0) ^ (7166760222146584429u64));
x_1 = Tstrata_verification_lean_diff_Lcg { f_0: t_0 };
t_2 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(x_1, 4u64);
t_3 = (((t_2.f_0.clone()) == (0u64)) as u8);
if (t_3) != 0 {
r_282 = a1;
} else {
r_282 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_o0(t_2, a1);
}
return r_282;
}

fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_k061c1ffb__nm_init() -> Arc<String> {
return Arc::new(String::from("q_in_pair_desc"));
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_k061c1ffb() -> Arc<String> { __nm_konst(331898317288716233u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_u_k061c1ffb", k_strata_verification_lean_diff_with_curso_cd68cd61_u_k061c1ffb__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_k11e5ed6b__nm_init() -> Arc<String> {
return Arc::new(String::from("s:"));
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_k11e5ed6b() -> Arc<String> { __nm_konst(17721751029136198831u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_u_k11e5ed6b", k_strata_verification_lean_diff_with_curso_cd68cd61_u_k11e5ed6b__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_k1440689f__nm_init() -> Arc<String> {
return Arc::new(String::from("q_name"));
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_k1440689f() -> Arc<String> { __nm_konst(1881945991295780973u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_u_k1440689f", k_strata_verification_lean_diff_with_curso_cd68cd61_u_k1440689f__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_k2011d908__nm_init() -> Tstd_Option_dc91a3d8 {
return Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_k2011d908() -> Tstd_Option_dc91a3d8 { __nm_konst(17476878734272645194u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_u_k2011d908", k_strata_verification_lean_diff_with_curso_cd68cd61_u_k2011d908__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_k29271e22__nm_init() -> Arc<String> {
return Arc::new(String::from("q_inp"));
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_k29271e22() -> Arc<String> { __nm_konst(15180395797834186840u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_u_k29271e22", k_strata_verification_lean_diff_with_curso_cd68cd61_u_k29271e22__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_k2cb7e7c8__nm_init() -> Arc<String> {
return Arc::new(String::from(",i:"));
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_k2cb7e7c8() -> Arc<String> { __nm_konst(4811450469203091808u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_u_k2cb7e7c8", k_strata_verification_lean_diff_with_curso_cd68cd61_u_k2cb7e7c8__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_k2ccaf90a__nm_init() -> Arc<String> {
return Arc::new(String::from("q_high"));
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_k2ccaf90a() -> Arc<String> { __nm_konst(11608910790510616922u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_u_k2ccaf90a", k_strata_verification_lean_diff_with_curso_cd68cd61_u_k2ccaf90a__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_k3972de04__nm_init() -> Arc<String> {
return Arc::new(String::from("q_pair"));
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_k3972de04() -> Arc<String> { __nm_konst(12466976463565302790u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_u_k3972de04", k_strata_verification_lean_diff_with_curso_cd68cd61_u_k3972de04__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_k3ed384c3__nm_init() -> Arc<String> {
return Arc::new(String::from("i:"));
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_k3ed384c3() -> Arc<String> { __nm_konst(10933380471552959358u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_u_k3ed384c3", k_strata_verification_lean_diff_with_curso_cd68cd61_u_k3ed384c3__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_k57740383__nm_init() -> Arc<String> {
return Arc::new(String::from("q_in_pair"));
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_k57740383() -> Arc<String> { __nm_konst(783994705389235131u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_u_k57740383", k_strata_verification_lean_diff_with_curso_cd68cd61_u_k57740383__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_k609f80bf__nm_init() -> Arc<String> {
return Arc::new(String::from("name="));
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_k609f80bf() -> Arc<String> { __nm_konst(14511672007708061279u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_u_k609f80bf", k_strata_verification_lean_diff_with_curso_cd68cd61_u_k609f80bf__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_k64654029__nm_init() -> Arc<String> {
return Arc::new(String::from("q_range"));
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_k64654029() -> Arc<String> { __nm_konst(13528036548883690021u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_u_k64654029", k_strata_verification_lean_diff_with_curso_cd68cd61_u_k64654029__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_k6eb44167__nm_init() -> Tstrata_verification_lean_diff_Caller {
return Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(100u64)) };
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_k6eb44167() -> Tstrata_verification_lean_diff_Caller { __nm_konst(9703131220859750190u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_u_k6eb44167", k_strata_verification_lean_diff_with_curso_cd68cd61_u_k6eb44167__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_k71d58026__nm_init() -> Arc<Vec<i64>> {
let mut t_0: Arc<Vec<i64>>;
let mut t_1: Big;
let mut t_2: Big;
let mut t_3: i64;
let mut t_4: Arc<Vec<i64>>;
let mut t_5: Big;
let mut t_6: i64;
t_0 = Arc::new(Vec::<i64>::new());
t_1 = __nm_blit("9223372036854775808");
t_2 = __nm_bneg(t_1);
if (((__nm_blt(t_2.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_2.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_3 = ((__nm_btos(t_2)) as i64);
t_4 = { let mut __t = t_0; let __v = t_3; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_5 = Big::S(9223372036854775807i64);
if (((__nm_blt(t_5.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_5.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_6 = ((__nm_btos(t_5)) as i64);
return { let mut __t = t_4; let __v = t_6; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_k71d58026() -> Arc<Vec<i64>> { __nm_konst(13973265681729406736u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_u_k71d58026", k_strata_verification_lean_diff_with_curso_cd68cd61_u_k71d58026__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_k7a2121df__nm_init() -> Arc<String> {
return Arc::new(String::from("q_in_rank"));
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_k7a2121df() -> Arc<String> { __nm_konst(3683176741472898416u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_u_k7a2121df", k_strata_verification_lean_diff_with_curso_cd68cd61_u_k7a2121df__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_k7f568a89__nm_init() -> Arc<String> {
return Arc::new(String::from("ranks=l:i:"));
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_k7f568a89() -> Arc<String> { __nm_konst(10103099653744703350u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_u_k7f568a89", k_strata_verification_lean_diff_with_curso_cd68cd61_u_k7f568a89__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_k8742991d__nm_init() -> Arc<String> {
return Arc::new(String::from("hi=i:"));
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_k8742991d() -> Arc<String> { __nm_konst(18279174012872834888u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_u_k8742991d", k_strata_verification_lean_diff_with_curso_cd68cd61_u_k8742991d__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_k8cc416c5__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_k8cc416c5() -> Arc<Vec<Arc<String>>> { __nm_konst(7759900608715077762u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_u_k8cc416c5", k_strata_verification_lean_diff_with_curso_cd68cd61_u_k8cc416c5__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_k924f019c__nm_init() -> Arc<String> {
return Arc::new(String::from("2=seq:"));
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_k924f019c() -> Arc<String> { __nm_konst(10851909434970966209u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_u_k924f019c", k_strata_verification_lean_diff_with_curso_cd68cd61_u_k924f019c__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_k9d9c7cd4__nm_init() -> Arc<String> {
return Arc::new(String::from("3=b:1"));
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_k9d9c7cd4() -> Arc<String> { __nm_konst(17871517918599189405u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_u_k9d9c7cd4", k_strata_verification_lean_diff_with_curso_cd68cd61_u_k9d9c7cd4__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_ka93394cf__nm_init() -> Arc<String> {
return Arc::new(String::from("cursor=next"));
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_ka93394cf() -> Arc<String> { __nm_konst(14603736114901885282u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_u_ka93394cf", k_strata_verification_lean_diff_with_curso_cd68cd61_u_ka93394cf__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_kb0f2dd81__nm_init() -> Arc<Vec<Tstrata_verification_lean_diff_Op>> {
return Arc::new(Vec::<Tstrata_verification_lean_diff_Op>::new());
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_kb0f2dd81() -> Arc<Vec<Tstrata_verification_lean_diff_Op>> { __nm_konst(8798821128312227625u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_u_kb0f2dd81", k_strata_verification_lean_diff_with_curso_cd68cd61_u_kb0f2dd81__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_kbb1ee8ff__nm_init() -> Arc<Vec<Tstd_Tuple2_c305c835>> {
return Arc::new(Vec::<Tstd_Tuple2_c305c835>::new());
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_kbb1ee8ff() -> Arc<Vec<Tstd_Tuple2_c305c835>> { __nm_konst(8889487763623951341u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_u_kbb1ee8ff", k_strata_verification_lean_diff_with_curso_cd68cd61_u_kbb1ee8ff__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_kd40db374__nm_init() -> Arc<String> {
return Arc::new(String::from("lo=i:"));
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_kd40db374() -> Arc<String> { __nm_konst(12425639818495917427u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_u_kd40db374", k_strata_verification_lean_diff_with_curso_cd68cd61_u_kd40db374__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_kd68bcea9__nm_init() -> Arc<String> {
return Arc::new(String::from("1="));
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_kd68bcea9() -> Arc<String> { __nm_konst(11712619038443677319u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_u_kd68bcea9", k_strata_verification_lean_diff_with_curso_cd68cd61_u_kd68bcea9__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_kd82547a0__nm_init() -> Arc<String> {
return Arc::new(String::from("names=l:"));
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_kd82547a0() -> Arc<String> { __nm_konst(10374927848108893600u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_u_kd82547a0", k_strata_verification_lean_diff_with_curso_cd68cd61_u_kd82547a0__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_kdb59b38c__nm_init() -> Arc<Vec<Tstd_Tuple2_c305c835>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_c305c835>>;
let mut t_1: Tstd_Tuple2_c305c835;
t_0 = Arc::new(Vec::<Tstd_Tuple2_c305c835>::new());
t_1 = Tstd_Tuple2_c305c835 { f_0: 2u64, f_1: Arc::new(String::from("n")) };
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_kdb59b38c() -> Arc<Vec<Tstd_Tuple2_c305c835>> { __nm_konst(5106719449207381962u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_u_kdb59b38c", k_strata_verification_lean_diff_with_curso_cd68cd61_u_kdb59b38c__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_kef9abf92__nm_init() -> Arc<String> {
return Arc::new(String::from("page="));
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_kef9abf92() -> Arc<String> { __nm_konst(14944481622903854255u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_u_kef9abf92", k_strata_verification_lean_diff_with_curso_cd68cd61_u_kef9abf92__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_kf21445de__nm_init() -> Arc<String> {
return Arc::new(String::from(",s:"));
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_kf21445de() -> Arc<String> { __nm_konst(13280717483513139223u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_u_kf21445de", k_strata_verification_lean_diff_with_curso_cd68cd61_u_kf21445de__nm_init) }

fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_kfbc2d591__nm_init() -> Arc<String> {
return Arc::new(String::from(":"));
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_kfbc2d591() -> Arc<String> { __nm_konst(9961750866345232803u64, "k_strata_verification_lean_diff_with_curso_cd68cd61_u_kfbc2d591", k_strata_verification_lean_diff_with_curso_cd68cd61_u_kfbc2d591__nm_init) }

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_o0(mut t_2: Tstd_Tuple2_7557765a, mut a1: Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>> {
let mut t_4: Tstd_Tuple2_7557765a;
let mut t_5: u8;
let mut r_11: Tstd_Tuple2_6bb4b856;
let mut t_12: Tstd_Tuple2_7557765a;
let mut t_13: u8;
let mut r_18: Tstd_Tuple2_7557765a;
let mut t_19: Tstd_Tuple2_7557765a;
let mut x_20: i64;
let mut t_21: Tstd_Tuple2_7557765a;
let mut t_22: u8;
let mut r_26: i64;
let mut x_27: i64;
let mut x_28: i64;
let mut t_29: Big;
let mut t_30: i64;
let mut t_31: u8;
let mut r_35: i64;
let mut x_36: i64;
let mut t_37: Big;
let mut t_38: i64;
let mut t_39: u8;
let mut r_43: i64;
let mut x_44: i64;
let mut t_45: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_46: Tstrata_verification_lean_diff_Caller;
let mut t_47: Arc<Vec<Arc<String>>>;
let mut t_48: Arc<String>;
let mut t_49: Arc<String>;
let mut t_50: Arc<Vec<Arc<String>>>;
let mut t_51: Arc<String>;
let mut t_52: Big;
let mut t_53: Arc<String>;
let mut t_54: Arc<String>;
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
let mut t_57: Big;
let mut t_58: Arc<String>;
let mut t_59: Arc<String>;
let mut t_60: Arc<Vec<Arc<String>>>;
let mut t_61: Arc<String>;
let mut t_62: Arc<Vec<Arc<String>>>;
let mut t_63: Tstrata_verification_lean_diff_OpKind;
let mut t_64: Tstd_Option_dc91a3d8;
let mut t_65: Tstrata_verification_lean_diff_Op;
let mut x_66: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_67: Tstd_Tuple2_7557765a;
let mut t_68: u8;
let mut r_163: Tstd_Tuple3_8d4b9b2a;
let mut t_164: Tstd_Tuple2_7557765a;
let mut t_165: Arc<String>;
let mut t_166: u8;
let mut r_177: u64;
let mut t_178: Big;
let mut t_179: Arc<String>;
let mut t_180: Arc<String>;
let mut x_181: Arc<Vec<Arc<String>>>;
let mut t_182: Tstd_Tuple2_7557765a;
let mut t_183: Big;
let mut t_184: u64;
let mut t_185: Big;
let mut t_186: Arc<Vec<Big>>;
let mut t_187: Tstd_Tuple2_47d8a419;
let mut t_188: Tstd_Tuple2_47d8a419;
let mut t_190: u64;
let mut t_191: u64;
let mut x_265: Big;
let mut t_266: Big;
let mut x_267: Big;
let mut t_268: Big;
let mut t_269: Big;
let mut t_270: u64;
let mut t_271: Tstd_Tuple2_7557765a;
let mut t_272: Big;
let mut x_273: Big;
let mut t_274: Big;
let mut t_275: Big;
let mut t_276: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_277: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_278: Big;
let mut t_279: Big;
let mut t_280: Big;
let mut t_281: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut r_282: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
t_4 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_2.f_1, 4u64);
t_5 = (((t_4.f_0.clone()) == (0u64)) as u8);
if (t_5) != 0 {
r_11 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_o4(t_4);
} else {
r_11 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_o5(t_4);
}
t_12 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(r_11.f_1.clone(), 8u64);
t_13 = (((t_12.f_0.clone()) == (0u64)) as u8);
if (t_13) != 0 {
r_18 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_o6(t_12);
} else {
r_18 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_o7(t_12);
}
t_19 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(r_18.f_1.clone(), 10u64);
x_20 = ((t_19.f_0) as i64);
t_21 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_19.f_1, 2u64);
t_22 = (((t_21.f_0) == (0u64)) as u8);
if (t_22) != 0 {
let mut t_23: Big;
t_23 = Big::S(1i64);
if (((__nm_blt(t_23.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_23.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
r_26 = ((__nm_btos(t_23)) as i64);
} else {
let mut t_24: Big;
let mut t_25: Big;
t_24 = Big::S(1i64);
t_25 = __nm_bneg(t_24);
if (((__nm_blt(t_25.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_25.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
r_26 = ((__nm_btos(t_25)) as i64);
}
x_27 = r_26;
x_28 = ((r_18.f_0.clone()) as i64);
t_29 = Big::S(1i64);
if (((__nm_blt(t_29.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_29.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_30 = ((__nm_btos(t_29)) as i64);
t_31 = (((x_27) == (t_30)) as u8);
if (t_31) != 0 {
r_35 = x_20;
} else {
r_35 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_o8(x_20, x_28);
}
x_36 = r_35;
t_37 = Big::S(1i64);
if (((__nm_blt(t_37.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_37.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_38 = ((__nm_btos(t_37)) as i64);
t_39 = (((x_27) == (t_38)) as u8);
if (t_39) != 0 {
r_43 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_o9(x_20, x_28);
} else {
r_43 = x_20;
}
x_44 = r_43;
t_45 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_kb0f2dd81();
t_46 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_k6eb44167();
t_47 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_k8cc416c5();
t_48 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_kd68bcea9();
t_49 = __nm_cat(t_48, &*{r_11.f_0.clone()});
t_50 = { let mut __t = t_47; let __v = t_49; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_51 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_k924f019c();
t_52 = __nm_bofs(((x_20) as i128));
t_53 = __nm_bdec(t_52);
t_54 = __nm_cat(t_51, &*{t_53});
t_55 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_kfbc2d591();
t_56 = __nm_cat(t_54, &*{t_55});
t_57 = __nm_bofs(((x_27) as i128));
t_58 = __nm_bdec(t_57);
t_59 = __nm_cat(t_56, &*{t_58});
t_60 = { let mut __t = t_50; let __v = t_59; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_61 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_k9d9c7cd4();
t_62 = { let mut __t = t_60; let __v = t_61; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_63 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C32(r_18.f_0.clone(), t_62)) };
t_64 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_k2011d908();
t_65 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_46, f_2: 1u64, f_3: t_63, f_4: t_64 };
x_66 = { let mut __t = t_45; let __v = t_65; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_67 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_21.f_1, 8u64);
t_68 = (((t_67.f_0.clone()) == (6u64)) as u8);
if (t_68) != 0 {
r_163 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_o10(r_11, t_67);
} else {
r_163 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_o1(t_67, r_11, x_36, x_44, r_18.clone());
}
t_164 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(r_163.f_2, 5u64);
t_165 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_kef9abf92();
t_166 = (((t_164.f_0.clone()) == (0u64)) as u8);
if (t_166) != 0 {
r_177 = 1u64;
} else {
r_177 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_o2(t_164.clone());
}
t_178 = __nm_bofu(((r_177) as u128));
t_179 = __nm_bdec(t_178);
t_180 = __nm_cat(t_165, &*{t_179});
x_181 = { let mut __t = r_163.f_1; let __v = t_180; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_182 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_164.f_1, 6u64);
t_183 = Big::S(0i64);
t_184 = (3u64).wrapping_add(t_182.f_0);
t_185 = __nm_bofu(((t_184) as u128));
t_186 = k_std_array_range_b5e8a0dd_u(t_183, t_185);
t_187 = Tstd_Tuple2_47d8a419 { f_0: t_182.f_1, f_1: x_66 };
t_188 = t_187;
t_190 = 0u64;
t_191 = (t_186.len() as u64);
'l_L_192: loop {
__nm_tick("strata.verification.lean_diff.with_cursor_moves");
let mut t_189: Big;
let mut t_193: Big;
let mut t_194: u8;
let mut r_259: Tstd_Tuple3_b18943ad;
let mut t_260: Tstrata_verification_lean_diff_Caller;
let mut t_261: Tstrata_verification_lean_diff_OpKind;
let mut t_262: Tstd_Option_dc91a3d8;
let mut t_263: Tstrata_verification_lean_diff_Op;
let mut x_264: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
if ((((t_190) >= (t_191)) as u8)) != 0 {
break 'l_L_192;
} else {
}
t_189 = t_186[__nm_ix(t_190)].clone();
t_193 = Big::S(0i64);
t_194 = __nm_blt(t_193, t_189);
if (t_194) != 0 {
r_259 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_o3(t_188, r_18.clone(), x_36, x_181.clone());
} else {
r_259 = Tstd_Tuple3_b18943ad { f_0: x_181.clone(), f_1: t_188.f_0, f_2: t_188.f_1 };
}
t_260 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_k6eb44167();
t_261 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C20(r_163.f_0.clone(), r_259.f_0)) };
t_262 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_k2011d908();
t_263 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_260, f_2: 1u64, f_3: t_261, f_4: t_262 };
x_264 = { let mut __t = r_259.f_2; let __v = t_263; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_188 = Tstd_Tuple2_47d8a419 { f_0: r_259.f_1, f_1: x_264 };
t_190 = (t_190).wrapping_add(1u64);
}
x_265 = __nm_bofu((((a1.len() as u64)) as u128));
t_266 = Big::S(2i64);
if (__nm_beq(t_266.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_267 = __nm_bediv(x_265, t_266);
t_268 = Big::S(1i64);
t_269 = __nm_badd(x_267.clone(), t_268);
if (((__nm_blt(t_269.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_269.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_270 = ((__nm_btos(t_269)) as u64);
t_271 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_188.f_0, t_270);
t_272 = __nm_bofu(((t_271.f_0) as u128));
x_273 = __nm_badd(x_267, t_272);
t_274 = Big::S(0i64);
t_275 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_274.clone(), Big::S(0i64))) | (((__nm_blt(x_273.clone(), Big::S(0i64))) | (((__nm_blt(t_275.clone(), t_274.clone())) | (__nm_blt(__nm_bsub(t_275.clone(), t_274.clone()), x_273.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_276 = __nm_arr_slice("strata.verification.lean_diff.with_cursor_moves", a1.clone(), ((__nm_btos(t_274)) as u64), ((__nm_btos(x_273.clone())) as u64));
t_277 = k_std_array_concat_f8f7cdcc_u(t_276, t_188.f_1);
t_278 = __nm_bofu((((a1.len() as u64)) as u128));
t_279 = __nm_bsub(t_278, x_273.clone());
t_280 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(x_273.clone(), Big::S(0i64))) | (((__nm_blt(t_279.clone(), Big::S(0i64))) | (((__nm_blt(t_280.clone(), x_273.clone())) | (__nm_blt(__nm_bsub(t_280.clone(), x_273.clone()), t_279.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_281 = __nm_arr_slice("strata.verification.lean_diff.with_cursor_moves", a1, ((__nm_btos(x_273)) as u64), ((__nm_btos(t_279)) as u64));
r_282 = k_std_array_concat_f8f7cdcc_u(t_277, t_281);
return r_282;
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_o1(mut t_67: Tstd_Tuple2_7557765a, mut r_11: Tstd_Tuple2_6bb4b856, mut x_36: i64, mut x_44: i64, mut r_18: Tstd_Tuple2_7557765a) -> Tstd_Tuple3_8d4b9b2a {
let mut t_74: u8;
let mut r_162: Tstd_Tuple3_8d4b9b2a;
let mut r_163: Tstd_Tuple3_8d4b9b2a;
t_74 = (((t_67.f_0.clone()) == (7u64)) as u8);
if (t_74) != 0 {
let mut t_75: Tstd_Tuple2_6bb4b856;
let mut t_76: Arc<String>;
let mut t_77: Arc<Vec<Arc<String>>>;
let mut t_78: Arc<String>;
let mut t_79: Arc<String>;
let mut t_80: Arc<String>;
let mut t_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Arc<Vec<Arc<String>>>;
t_75 = k_strata_verification_lean_diff_word_3de29cea(t_67.f_1);
t_76 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_k29271e22();
t_77 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_k8cc416c5();
t_78 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_kd82547a0();
t_79 = __nm_cat(t_78, &*{r_11.f_0});
t_80 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_kf21445de();
t_81 = __nm_cat(t_79, &*{t_80});
t_82 = __nm_cat(t_81, &*{t_75.f_0});
t_83 = { let mut __t = t_77; let __v = t_82; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
r_162 = Tstd_Tuple3_8d4b9b2a { f_0: t_76, f_1: t_83, f_2: t_75.f_1 };
} else {
let mut t_84: u8;
let mut r_161: Tstd_Tuple3_8d4b9b2a;
t_84 = (((t_67.f_0.clone()) == (0u64)) as u8);
if (t_84) != 0 {
let mut t_85: Tstd_Tuple2_7557765a;
let mut t_86: Tstd_Tuple2_7557765a;
let mut t_87: Arc<String>;
let mut t_88: Arc<Vec<Arc<String>>>;
let mut t_89: Arc<String>;
let mut t_90: i64;
let mut t_91: i64;
let mut t_92: Big;
let mut t_93: i64;
let mut t_94: i64;
let mut t_95: Big;
let mut t_96: Arc<String>;
let mut t_97: Arc<String>;
let mut t_98: Arc<Vec<Arc<String>>>;
let mut t_99: Arc<String>;
let mut t_100: i64;
let mut t_101: i64;
let mut t_102: Big;
let mut t_103: i64;
let mut t_104: i64;
let mut t_105: Big;
let mut t_106: Arc<String>;
let mut t_107: Arc<String>;
let mut t_108: Arc<Vec<Arc<String>>>;
t_85 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_67.f_1, 3u64);
t_86 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_85.f_1, 3u64);
t_87 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_k64654029();
t_88 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_k8cc416c5();
t_89 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_kd40db374();
t_90 = ((t_85.f_0) as i64);
t_91 = (x_36).wrapping_add(t_90);
t_92 = Big::S(1i64);
if (((__nm_blt(t_92.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_92.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_93 = ((__nm_btos(t_92)) as i64);
t_94 = (t_91).wrapping_sub(t_93);
t_95 = __nm_bofs(((t_94) as i128));
t_96 = __nm_bdec(t_95);
t_97 = __nm_cat(t_89, &*{t_96});
t_98 = { let mut __t = t_88; let __v = t_97; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_99 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_k8742991d();
t_100 = ((t_86.f_0) as i64);
t_101 = (x_44).wrapping_add(t_100);
t_102 = Big::S(1i64);
if (((__nm_blt(t_102.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_102.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_103 = ((__nm_btos(t_102)) as i64);
t_104 = (t_101).wrapping_sub(t_103);
t_105 = __nm_bofs(((t_104) as i128));
t_106 = __nm_bdec(t_105);
t_107 = __nm_cat(t_99, &*{t_106});
t_108 = { let mut __t = t_98; let __v = t_107; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
r_161 = Tstd_Tuple3_8d4b9b2a { f_0: t_87, f_1: t_108, f_2: t_86.f_1 };
} else {
let mut t_109: u8;
let mut r_160: Tstd_Tuple3_8d4b9b2a;
t_109 = (((t_67.f_0.clone()) == (1u64)) as u8);
if (t_109) != 0 {
let mut t_110: Arc<String>;
let mut t_111: Arc<Vec<Arc<String>>>;
t_110 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_k2ccaf90a();
t_111 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_k8cc416c5();
r_160 = Tstd_Tuple3_8d4b9b2a { f_0: t_110, f_1: t_111, f_2: t_67.f_1 };
} else {
let mut t_112: u8;
let mut r_159: Tstd_Tuple3_8d4b9b2a;
t_112 = (((t_67.f_0.clone()) == (2u64)) as u8);
if (t_112) != 0 {
let mut t_113: Arc<String>;
let mut t_114: Arc<Vec<Arc<String>>>;
let mut t_115: Arc<String>;
let mut t_116: Arc<String>;
let mut t_117: Arc<Vec<Arc<String>>>;
t_113 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_k3972de04();
t_114 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_k8cc416c5();
t_115 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_k609f80bf();
t_116 = __nm_cat(t_115, &*{r_11.f_0});
t_117 = { let mut __t = t_114; let __v = t_116; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
r_159 = Tstd_Tuple3_8d4b9b2a { f_0: t_113, f_1: t_117, f_2: t_67.f_1 };
} else {
let mut t_118: u8;
let mut r_158: Tstd_Tuple3_8d4b9b2a;
t_118 = (((t_67.f_0.clone()) == (3u64)) as u8);
if (t_118) != 0 {
let mut t_119: Tstd_Tuple2_6bb4b856;
let mut t_120: Arc<String>;
let mut t_121: Arc<Vec<Arc<String>>>;
let mut t_122: Arc<String>;
let mut t_123: Arc<String>;
let mut t_124: Arc<String>;
let mut t_125: Arc<String>;
let mut t_126: Arc<String>;
let mut t_127: Arc<Vec<Arc<String>>>;
t_119 = k_strata_verification_lean_diff_word_3de29cea(t_67.f_1);
t_120 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_k57740383();
t_121 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_k8cc416c5();
t_122 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_kd82547a0();
t_123 = __nm_cat(t_122, &*{r_11.f_0});
t_124 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_kf21445de();
t_125 = __nm_cat(t_123, &*{t_124});
t_126 = __nm_cat(t_125, &*{t_119.f_0});
t_127 = { let mut __t = t_121; let __v = t_126; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
r_158 = Tstd_Tuple3_8d4b9b2a { f_0: t_120, f_1: t_127, f_2: t_119.f_1 };
} else {
let mut t_128: u8;
let mut r_157: Tstd_Tuple3_8d4b9b2a;
t_128 = (((t_67.f_0) == (4u64)) as u8);
if (t_128) != 0 {
let mut t_129: Arc<String>;
let mut t_130: Arc<Vec<Arc<String>>>;
let mut t_131: Arc<String>;
let mut t_132: Arc<String>;
let mut t_133: Arc<Vec<Arc<String>>>;
t_129 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_k061c1ffb();
t_130 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_k8cc416c5();
t_131 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_kd82547a0();
t_132 = __nm_cat(t_131, &*{r_11.f_0});
t_133 = { let mut __t = t_130; let __v = t_132; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
r_157 = Tstd_Tuple3_8d4b9b2a { f_0: t_129, f_1: t_133, f_2: t_67.f_1 };
} else {
let mut t_134: Tstd_Tuple2_7557765a;
let mut t_135: Tstd_Tuple2_7557765a;
let mut t_136: Arc<String>;
let mut t_137: Arc<Vec<Arc<String>>>;
let mut t_138: Arc<String>;
let mut t_139: i64;
let mut t_140: i64;
let mut t_141: Big;
let mut t_142: Arc<String>;
let mut t_143: Arc<String>;
let mut t_144: Arc<String>;
let mut t_145: Arc<String>;
let mut t_146: i64;
let mut t_147: i64;
let mut t_148: Big;
let mut t_149: Arc<String>;
let mut t_150: Arc<String>;
let mut t_151: Arc<String>;
let mut t_152: Arc<String>;
let mut t_153: Big;
let mut t_154: Arc<String>;
let mut t_155: Arc<String>;
let mut t_156: Arc<Vec<Arc<String>>>;
t_134 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_67.f_1, r_18.f_0.clone());
t_135 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_134.f_1, r_18.f_0);
t_136 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_k7a2121df();
t_137 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_k8cc416c5();
t_138 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_k7f568a89();
t_139 = ((t_134.f_0) as i64);
t_140 = (x_36).wrapping_add(t_139);
t_141 = __nm_bofs(((t_140) as i128));
t_142 = __nm_bdec(t_141);
t_143 = __nm_cat(t_138, &*{t_142});
t_144 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_k2cb7e7c8();
t_145 = __nm_cat(t_143, &*{t_144});
t_146 = ((t_135.f_0) as i64);
t_147 = (x_36).wrapping_add(t_146);
t_148 = __nm_bofs(((t_147) as i128));
t_149 = __nm_bdec(t_148);
t_150 = __nm_cat(t_145, &*{t_149});
t_151 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_k2cb7e7c8();
t_152 = __nm_cat(t_150, &*{t_151});
t_153 = __nm_bofs(((x_44) as i128));
t_154 = __nm_bdec(t_153);
t_155 = __nm_cat(t_152, &*{t_154});
t_156 = { let mut __t = t_137; let __v = t_155; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
r_157 = Tstd_Tuple3_8d4b9b2a { f_0: t_136, f_1: t_156, f_2: t_135.f_1 };
}
r_158 = r_157;
}
r_159 = r_158;
}
r_160 = r_159;
}
r_161 = r_160;
}
r_162 = r_161;
}
r_163 = r_162;
return r_163;
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_o10(mut r_11: Tstd_Tuple2_6bb4b856, mut t_67: Tstd_Tuple2_7557765a) -> Tstd_Tuple3_8d4b9b2a {
let mut t_69: Arc<String>;
let mut t_70: Arc<Vec<Arc<String>>>;
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Arc<Vec<Arc<String>>>;
let mut r_163: Tstd_Tuple3_8d4b9b2a;
t_69 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_k1440689f();
t_70 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_k8cc416c5();
t_71 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_k609f80bf();
t_72 = __nm_cat(t_71, &*{r_11.f_0});
t_73 = { let mut __t = t_70; let __v = t_72; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
r_163 = Tstd_Tuple3_8d4b9b2a { f_0: t_69, f_1: t_73, f_2: t_67.f_1 };
return r_163;
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_o2(mut t_164: Tstd_Tuple2_7557765a) -> u64 {
let mut t_167: u8;
let mut r_176: u64;
let mut r_177: u64;
t_167 = (((t_164.f_0.clone()) == (1u64)) as u8);
if (t_167) != 0 {
r_176 = 2u64;
} else {
let mut t_168: u8;
let mut t_169: u8;
let mut t_170: u8;
let mut t_171: u8;
let mut t_172: u8;
let mut r_175: u64;
t_168 = (((t_164.f_0.clone()) < (2u64)) as u8);
t_169 = ((t_168) ^ (1u8));
t_170 = (((3u64) < (t_164.f_0.clone())) as u8);
t_171 = ((t_170) ^ (1u8));
t_172 = ((t_169) & (t_171));
if (t_172) != 0 {
r_175 = 3u64;
} else {
let mut t_173: u8;
let mut r_174: u64;
t_173 = (((t_164.f_0) == (4u64)) as u8);
if (t_173) != 0 {
r_174 = 50u64;
} else {
r_174 = 50u64;
}
r_175 = r_174;
}
r_176 = r_175;
}
r_177 = r_176;
return r_177;
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_o3(mut t_188: Tstd_Tuple2_47d8a419, mut r_18: Tstd_Tuple2_7557765a, mut x_36: i64, mut x_181: Arc<Vec<Arc<String>>>) -> Tstd_Tuple3_b18943ad {
let mut t_195: Tstd_Tuple2_7557765a;
let mut t_196: u8;
let mut t_197: u8;
let mut r_256: Tstd_Tuple2_47d8a419;
let mut t_257: Arc<String>;
let mut t_258: Arc<Vec<Arc<String>>>;
let mut r_259: Tstd_Tuple3_b18943ad;
t_195 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_188.f_0, 4u64);
t_196 = (((t_195.f_0) == (0u64)) as u8);
t_197 = ((t_196) ^ (1u8));
if (t_197) != 0 {
let mut t_198: Tstd_Tuple2_7557765a;
let mut t_199: u8;
let mut r_251: Tstd_Tuple2_45ef2c52;
let mut t_252: Tstrata_verification_lean_diff_Caller;
let mut t_253: Tstd_Option_dc91a3d8;
let mut t_254: Tstrata_verification_lean_diff_Op;
let mut x_255: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
t_198 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_195.f_1, 10u64);
t_199 = (((t_198.f_0.clone()) == (0u64)) as u8);
if (t_199) != 0 {
let mut t_200: u64;
let mut t_201: Tstd_Option_dc91a3d8;
let mut t_202: Tstrata_verification_lean_diff_OpKind;
t_200 = k_strata_verification_lean_diff_CURSOR_REC_9cf6d679(0u8);
t_201 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_k2011d908();
t_202 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C3(t_200, t_201)) };
r_251 = Tstd_Tuple2_45ef2c52 { f_0: t_202, f_1: t_198.f_1 };
} else {
let mut t_203: u8;
let mut r_250: Tstd_Tuple2_45ef2c52;
t_203 = (((t_198.f_0.clone()) == (1u64)) as u8);
if (t_203) != 0 {
let mut t_204: Tstd_Tuple2_6bb4b856;
let mut t_205: u64;
let mut t_206: Tstd_Option_dc91a3d8;
let mut t_207: Arc<Vec<Tstd_Tuple2_c305c835>>;
let mut t_208: Arc<String>;
let mut t_209: Arc<String>;
let mut t_210: Tstd_Tuple2_c305c835;
let mut t_211: Arc<Vec<Tstd_Tuple2_c305c835>>;
let mut t_212: Tstrata_verification_lean_diff_OpKind;
t_204 = k_strata_verification_lean_diff_word_3de29cea(t_198.f_1);
t_205 = k_strata_verification_lean_diff_CURSOR_REC_9cf6d679(0u8);
t_206 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_k2011d908();
t_207 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_kbb1ee8ff();
t_208 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_k11e5ed6b();
t_209 = __nm_cat(t_208, &*{t_204.f_0});
t_210 = Tstd_Tuple2_c305c835 { f_0: 1u64, f_1: t_209 };
t_211 = { let mut __t = t_207; let __v = t_210; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_212 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C2(t_205, t_206, t_211)) };
r_250 = Tstd_Tuple2_45ef2c52 { f_0: t_212, f_1: t_204.f_1 };
} else {
let mut t_213: u8;
let mut r_249: Tstd_Tuple2_45ef2c52;
t_213 = (((t_198.f_0.clone()) == (2u64)) as u8);
if (t_213) != 0 {
let mut t_214: u64;
let mut t_215: Tstd_Option_dc91a3d8;
let mut t_216: Arc<Vec<Tstd_Tuple2_c305c835>>;
let mut t_217: Tstrata_verification_lean_diff_OpKind;
t_214 = k_strata_verification_lean_diff_CURSOR_REC_9cf6d679(0u8);
t_215 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_k2011d908();
t_216 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_kdb59b38c();
t_217 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C2(t_214, t_215, t_216)) };
r_249 = Tstd_Tuple2_45ef2c52 { f_0: t_217, f_1: t_198.f_1 };
} else {
let mut t_218: u8;
let mut r_248: Tstd_Tuple2_45ef2c52;
t_218 = (((t_198.f_0) == (3u64)) as u8);
if (t_218) != 0 {
let mut t_219: Arc<Vec<i64>>;
let mut t_220: Tstd_Tuple2_96f9e85c;
let mut t_221: u64;
let mut t_222: Tstd_Option_dc91a3d8;
let mut t_223: Arc<Vec<Tstd_Tuple2_c305c835>>;
let mut t_224: Arc<String>;
let mut t_225: Big;
let mut t_226: Arc<String>;
let mut t_227: Arc<String>;
let mut t_228: Tstd_Tuple2_c305c835;
let mut t_229: Arc<Vec<Tstd_Tuple2_c305c835>>;
let mut t_230: Tstrata_verification_lean_diff_OpKind;
t_219 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_k71d58026();
t_220 = k_strata_verification_lean_diff_Lcg_pick_878a840c_u(t_198.f_1, t_219);
t_221 = k_strata_verification_lean_diff_CURSOR_REC_9cf6d679(0u8);
t_222 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_k2011d908();
t_223 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_kbb1ee8ff();
t_224 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_k3ed384c3();
t_225 = __nm_bofs(((t_220.f_0) as i128));
t_226 = __nm_bdec(t_225);
t_227 = __nm_cat(t_224, &*{t_226});
t_228 = Tstd_Tuple2_c305c835 { f_0: 2u64, f_1: t_227 };
t_229 = { let mut __t = t_223; let __v = t_228; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_230 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C2(t_221, t_222, t_229)) };
r_248 = Tstd_Tuple2_45ef2c52 { f_0: t_230, f_1: t_220.f_1 };
} else {
let mut t_231: u64;
let mut t_232: Tstd_Tuple2_7557765a;
let mut t_233: u64;
let mut t_234: Tstd_Option_dc91a3d8;
let mut t_235: Arc<Vec<Tstd_Tuple2_c305c835>>;
let mut t_236: Arc<String>;
let mut t_237: i64;
let mut t_238: i64;
let mut t_239: Big;
let mut t_240: i64;
let mut t_241: i64;
let mut t_242: Big;
let mut t_243: Arc<String>;
let mut t_244: Arc<String>;
let mut t_245: Tstd_Tuple2_c305c835;
let mut t_246: Arc<Vec<Tstd_Tuple2_c305c835>>;
let mut t_247: Tstrata_verification_lean_diff_OpKind;
t_231 = (r_18.f_0).wrapping_add(6u64);
t_232 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_198.f_1, t_231);
t_233 = k_strata_verification_lean_diff_CURSOR_REC_9cf6d679(0u8);
t_234 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_k2011d908();
t_235 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_kbb1ee8ff();
t_236 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_k3ed384c3();
t_237 = ((t_232.f_0) as i64);
t_238 = (x_36).wrapping_add(t_237);
t_239 = Big::S(3i64);
if (((__nm_blt(t_239.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_239.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_240 = ((__nm_btos(t_239)) as i64);
t_241 = (t_238).wrapping_sub(t_240);
t_242 = __nm_bofs(((t_241) as i128));
t_243 = __nm_bdec(t_242);
t_244 = __nm_cat(t_236, &*{t_243});
t_245 = Tstd_Tuple2_c305c835 { f_0: 2u64, f_1: t_244 };
t_246 = { let mut __t = t_235; let __v = t_245; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
t_247 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C2(t_233, t_234, t_246)) };
r_248 = Tstd_Tuple2_45ef2c52 { f_0: t_247, f_1: t_232.f_1 };
}
r_249 = r_248;
}
r_250 = r_249;
}
r_251 = r_250;
}
t_252 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_k6eb44167();
t_253 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_k2011d908();
t_254 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_252, f_2: 1u64, f_3: r_251.f_0, f_4: t_253 };
x_255 = { let mut __t = t_188.f_1; let __v = t_254; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
r_256 = Tstd_Tuple2_47d8a419 { f_0: r_251.f_1, f_1: x_255 };
} else {
r_256 = Tstd_Tuple2_47d8a419 { f_0: t_195.f_1, f_1: t_188.f_1 };
}
t_257 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_ka93394cf();
t_258 = { let mut __t = x_181; let __v = t_257; __nm_push("strata.verification.lean_diff.with_cursor_moves", &mut __t, __v); __t };
r_259 = Tstd_Tuple3_b18943ad { f_0: t_258, f_1: r_256.f_0, f_2: r_256.f_1 };
return r_259;
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_o4(mut t_4: Tstd_Tuple2_7557765a) -> Tstd_Tuple2_6bb4b856 {
let mut t_6: Arc<Vec<Arc<String>>>;
let mut t_7: Tstd_Tuple2_6bb4b856;
let mut r_11: Tstd_Tuple2_6bb4b856;
t_6 = k_strata_verification_lean_diff_LONG_NAMES_6bd9b0f0(0u8);
t_7 = k_strata_verification_lean_diff_Lcg_pick_01f2e795_u(t_4.f_1, t_6);
r_11 = Tstd_Tuple2_6bb4b856 { f_0: t_7.f_0, f_1: t_7.f_1 };
return r_11;
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_o5(mut t_4: Tstd_Tuple2_7557765a) -> Tstd_Tuple2_6bb4b856 {
let mut t_8: Tstd_Tuple2_6bb4b856;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut r_11: Tstd_Tuple2_6bb4b856;
t_8 = k_strata_verification_lean_diff_word_3de29cea(t_4.f_1);
t_9 = k_strata_verification_lean_diff_with_curso_cd68cd61_u_k11e5ed6b();
t_10 = __nm_cat(t_9, &*{t_8.f_0});
r_11 = Tstd_Tuple2_6bb4b856 { f_0: t_10, f_1: t_8.f_1 };
return r_11;
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_o6(mut t_12: Tstd_Tuple2_7557765a) -> Tstd_Tuple2_7557765a {
let mut t_14: Tstd_Tuple2_7557765a;
let mut t_15: u64;
let mut r_18: Tstd_Tuple2_7557765a;
t_14 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_12.f_1, 3u64);
t_15 = (199u64).wrapping_add(t_14.f_0);
r_18 = Tstd_Tuple2_7557765a { f_0: t_15, f_1: t_14.f_1 };
return r_18;
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_o7(mut t_12: Tstd_Tuple2_7557765a) -> Tstd_Tuple2_7557765a {
let mut t_16: Tstd_Tuple2_7557765a;
let mut t_17: u64;
let mut r_18: Tstd_Tuple2_7557765a;
t_16 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_12.f_1, 30u64);
t_17 = (4u64).wrapping_add(t_16.f_0);
r_18 = Tstd_Tuple2_7557765a { f_0: t_17, f_1: t_16.f_1 };
return r_18;
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_o8(mut x_20: i64, mut x_28: i64) -> i64 {
let mut t_32: i64;
let mut t_33: Big;
let mut t_34: i64;
let mut r_35: i64;
t_32 = (x_20).wrapping_sub(x_28);
t_33 = Big::S(1i64);
if (((__nm_blt(t_33.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_33.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_34 = ((__nm_btos(t_33)) as i64);
r_35 = (t_32).wrapping_add(t_34);
return r_35;
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_u_o9(mut x_20: i64, mut x_28: i64) -> i64 {
let mut t_40: i64;
let mut t_41: Big;
let mut t_42: i64;
let mut r_43: i64;
t_40 = (x_20).wrapping_add(x_28);
t_41 = Big::S(1i64);
if (((__nm_blt(t_41.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_41.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_cursor_moves", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_42 = ((__nm_btos(t_41)) as i64);
r_43 = (t_40).wrapping_sub(t_42);
return r_43;
}

pub fn k_strata_verification_lean_diff_with_ledge_dbd5a2f3_u(mut a0: u64, mut a1: Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>> {
let mut t_0: u64;
let mut x_1: Tstrata_verification_lean_diff_Lcg;
let mut t_2: Tstd_Tuple2_7557765a;
let mut t_3: Big;
let mut t_4: u64;
let mut t_5: Big;
let mut t_6: Arc<Vec<Big>>;
let mut t_7: Tstd_Tuple2_47d8a419;
let mut t_8: Tstd_Tuple2_47d8a419;
let mut t_10: u64;
let mut t_11: u64;
t_0 = ((a0) ^ (7810759523990372371u64));
x_1 = Tstrata_verification_lean_diff_Lcg { f_0: t_0 };
t_2 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(x_1, 8u64);
t_3 = Big::S(0i64);
t_4 = (4u64).wrapping_add(t_2.f_0);
t_5 = __nm_bofu(((t_4) as u128));
t_6 = k_std_array_range_b5e8a0dd_u(t_3, t_5);
t_7 = Tstd_Tuple2_47d8a419 { f_0: t_2.f_1, f_1: a1 };
t_8 = t_7;
t_10 = 0u64;
t_11 = (t_6.len() as u64);
'l_L_12: loop {
__nm_tick("strata.verification.lean_diff.with_ledger");
let mut t_9: Big;
let mut x_13: Big;
let mut t_14: Big;
let mut x_15: Big;
let mut t_16: Big;
let mut t_17: Big;
let mut t_18: Big;
let mut t_19: u64;
let mut t_20: Tstd_Tuple2_7557765a;
let mut t_21: Big;
let mut x_22: Big;
let mut t_23: Tstd_Tuple2_7557765a;
let mut t_24: u8;
let mut t_25: u8;
let mut t_26: u8;
let mut t_27: u8;
let mut t_28: u8;
let mut r_45: Tstd_Tuple2_152e8e6e;
let mut t_46: Tstrata_verification_lean_diff_OpKind;
let mut r_166: Tstd_Tuple2_d20bcab1;
let mut x_167: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut r_171: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut x_172: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = t_6[__nm_ix(t_10)].clone();
x_13 = __nm_bofu((((t_8.f_1.len() as u64)) as u128));
t_14 = Big::S(3i64);
if (__nm_beq(t_14.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.verification.lean_diff.with_ledger", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_15 = __nm_bediv(x_13.clone(), t_14);
t_16 = __nm_bsub(x_13, x_15.clone());
t_17 = Big::S(1i64);
t_18 = __nm_badd(t_16, t_17);
if (((__nm_blt(t_18.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_18.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_ledger", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_19 = ((__nm_btos(t_18)) as u64);
t_20 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_8.f_0, t_19);
t_21 = __nm_bofu(((t_20.f_0) as u128));
x_22 = __nm_badd(x_15, t_21);
t_23 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_20.f_1, 20u64);
t_24 = { let _ = t_23.f_0.clone(); 0u8 };
t_25 = ((t_24) ^ (1u8));
t_26 = (((8u64) < (t_23.f_0.clone())) as u8);
t_27 = ((t_26) ^ (1u8));
t_28 = ((t_25) & (t_27));
if (t_28) != 0 {
let mut t_29: Tstd_Tuple2_152e8e6e;
t_29 = k_strata_verification_lean_diff_ledger_pos_af308a1f(t_23.f_1);
r_45 = Tstd_Tuple2_152e8e6e { f_0: t_29.f_0, f_1: t_29.f_1 };
} else {
let mut t_30: u8;
let mut t_31: u8;
let mut t_32: u8;
let mut t_33: u8;
let mut t_34: u8;
let mut r_44: Tstd_Tuple2_152e8e6e;
t_30 = (((t_23.f_0.clone()) < (9u64)) as u8);
t_31 = ((t_30) ^ (1u8));
t_32 = (((11u64) < (t_23.f_0.clone())) as u8);
t_33 = ((t_32) ^ (1u8));
t_34 = ((t_31) & (t_33));
if (t_34) != 0 {
let mut t_35: Tstd_Tuple2_152e8e6e;
t_35 = k_strata_verification_lean_diff_ledger_tx__7e1e810d(t_23.f_1);
r_44 = Tstd_Tuple2_152e8e6e { f_0: t_35.f_0, f_1: t_35.f_1 };
} else {
let mut t_36: u8;
let mut t_37: u8;
let mut t_38: u8;
let mut t_39: u8;
let mut t_40: u8;
let mut r_43: Tstd_Tuple2_152e8e6e;
t_36 = (((t_23.f_0.clone()) < (12u64)) as u8);
t_37 = ((t_36) ^ (1u8));
t_38 = (((14u64) < (t_23.f_0)) as u8);
t_39 = ((t_38) ^ (1u8));
t_40 = ((t_37) & (t_39));
if (t_40) != 0 {
let mut t_41: Tstd_Tuple2_152e8e6e;
t_41 = k_strata_verification_lean_diff_ledger_exp_6ead885e(t_23.f_1);
r_43 = Tstd_Tuple2_152e8e6e { f_0: t_41.f_0, f_1: t_41.f_1 };
} else {
let mut t_42: Tstd_Tuple2_152e8e6e;
t_42 = k_strata_verification_lean_diff_ledger_rea_cb1e53dc(t_23.f_1);
r_43 = Tstd_Tuple2_152e8e6e { f_0: t_42.f_0, f_1: t_42.f_1 };
}
r_44 = r_43;
}
r_45 = r_44;
}
t_46 = r_45.f_0.f_3.clone();
{ let __nm_s = t_46;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_verification_lean_diff_OpKind::C25(__f0, __f1) => {
let mut v_128: i64;
let mut v_129: Arc<Vec<Arc<String>>>;
let mut t_130: Tstd_Tuple2_7557765a;
let mut t_131: u8;
let mut r_135: Tstd_Tuple2_d20bcab1;
v_128 = __f0;
v_129 = __f1;
t_130 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(r_45.f_1, 3u64);
t_131 = (((t_130.f_0) == (0u64)) as u8);
if (t_131) != 0 {
let mut t_132: Tstd_Tuple2_152e8e6e;
let mut t_133: Tstd_Option_83a0f4f1;
t_132 = k_strata_verification_lean_diff_ledger_rep_51e6493a_u(t_130.f_1, r_45.f_0.clone(), v_128, v_129);
t_133 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C1(t_132.f_0)) };
r_135 = Tstd_Tuple2_d20bcab1 { f_0: t_133, f_1: t_132.f_1 };
} else {
let mut t_134: Tstd_Option_83a0f4f1;
t_134 = k_strata_verification_lean_diff_with_ledge_dbd5a2f3_u_kc666ebe7();
r_135 = Tstd_Tuple2_d20bcab1 { f_0: t_134, f_1: t_130.f_1 };
}
r_166 = Tstd_Tuple2_d20bcab1 { f_0: r_135.f_0, f_1: r_135.f_1 };
}
__nm_Tstrata_verification_lean_diff_OpKind::C27(__f0, __f1, __f2) => {
let mut v_140: i64;
let mut v_141: Arc<String>;
let mut v_142: Arc<Vec<Arc<String>>>;
let mut t_143: Tstd_Tuple2_7557765a;
let mut t_144: u8;
let mut r_148: Tstd_Tuple2_d20bcab1;
v_140 = __f0;
v_141 = __f1;
v_142 = __f2;
t_143 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(r_45.f_1, 3u64);
t_144 = (((t_143.f_0) == (0u64)) as u8);
if (t_144) != 0 {
let mut t_145: Tstd_Tuple2_152e8e6e;
let mut t_146: Tstd_Option_83a0f4f1;
t_145 = k_strata_verification_lean_diff_ledger_tx__97c8d372_u(t_143.f_1, r_45.f_0.clone(), v_140, v_141, v_142);
t_146 = Tstd_Option_83a0f4f1 { v: Arc::new(__nm_Tstd_Option_83a0f4f1::C1(t_145.f_0)) };
r_148 = Tstd_Tuple2_d20bcab1 { f_0: t_146, f_1: t_145.f_1 };
} else {
let mut t_147: Tstd_Option_83a0f4f1;
t_147 = k_strata_verification_lean_diff_with_ledge_dbd5a2f3_u_kc666ebe7();
r_148 = Tstd_Tuple2_d20bcab1 { f_0: t_147, f_1: t_143.f_1 };
}
r_166 = Tstd_Tuple2_d20bcab1 { f_0: r_148.f_0, f_1: r_148.f_1 };
}
_ => {
let mut t_48: Tstd_Option_83a0f4f1;
t_48 = k_strata_verification_lean_diff_with_ledge_dbd5a2f3_u_kc666ebe7();
r_166 = Tstd_Tuple2_d20bcab1 { f_0: t_48, f_1: r_45.f_1 };
}
}
}
x_167 = k_std_array_insert_at_9eeecb22_u(t_8.f_1, x_22.clone(), r_45.f_0);
{ let __nm_s = r_166.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_83a0f4f1::C0 => {
r_171 = x_167;
}
__nm_Tstd_Option_83a0f4f1::C1(__f0) => {
let mut v_168: Tstrata_verification_lean_diff_Op;
let mut t_169: Big;
let mut t_170: Big;
v_168 = __f0;
t_169 = Big::S(1i64);
t_170 = __nm_badd(x_22, t_169);
r_171 = k_std_array_insert_at_9eeecb22_u(x_167, t_170, v_168);
}
_ => {
__nm_trap();
}
}
}
x_172 = r_171;
t_8 = Tstd_Tuple2_47d8a419 { f_0: r_166.f_1, f_1: x_172 };
t_10 = (t_10).wrapping_add(1u64);
}
return t_8.f_1;
}

pub fn k_strata_verification_lean_diff_with_mine__92a42215(mut a0: u64) -> Arc<dyn Fn(Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_verification_lean_diff_Op>>| -> Arc<Vec<Tstrata_verification_lean_diff_Op>> { k_strata_verification_lean_diff_with_mine__92a42215_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>>>) };
}

fn k_strata_verification_lean_diff_with_mine__92a42215_k0119ccce__nm_init() -> Arc<String> {
return Arc::new(String::from("i:"));
}

pub fn k_strata_verification_lean_diff_with_mine__92a42215_k0119ccce() -> Arc<String> { __nm_konst(9645365165026699936u64, "k_strata_verification_lean_diff_with_mine__92a42215_k0119ccce", k_strata_verification_lean_diff_with_mine__92a42215_k0119ccce__nm_init) }

fn k_strata_verification_lean_diff_with_mine__92a42215_k1c50f55c__nm_init() -> Arc<String> {
return Arc::new(String::from("q_mine_agg"));
}

pub fn k_strata_verification_lean_diff_with_mine__92a42215_k1c50f55c() -> Arc<String> { __nm_konst(16924931033587894338u64, "k_strata_verification_lean_diff_with_mine__92a42215_k1c50f55c", k_strata_verification_lean_diff_with_mine__92a42215_k1c50f55c__nm_init) }

fn k_strata_verification_lean_diff_with_mine__92a42215_k2bd45e5e__nm_init() -> Arc<Vec<Tstd_Tuple2_c305c835>> {
return Arc::new(Vec::<Tstd_Tuple2_c305c835>::new());
}

pub fn k_strata_verification_lean_diff_with_mine__92a42215_k2bd45e5e() -> Arc<Vec<Tstd_Tuple2_c305c835>> { __nm_konst(17738169332431883671u64, "k_strata_verification_lean_diff_with_mine__92a42215_k2bd45e5e", k_strata_verification_lean_diff_with_mine__92a42215_k2bd45e5e__nm_init) }

fn k_strata_verification_lean_diff_with_mine__92a42215_k56481b4b__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = Arc::new(String::from("filter.3=b:1")); __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_diff_with_mine__92a42215_k56481b4b() -> Arc<Vec<Arc<String>>> { __nm_konst(12206268245992187982u64, "k_strata_verification_lean_diff_with_mine__92a42215_k56481b4b", k_strata_verification_lean_diff_with_mine__92a42215_k56481b4b__nm_init) }

fn k_strata_verification_lean_diff_with_mine__92a42215_k6810907c__nm_init() -> Tstd_Tuple2_c305c835 {
return Tstd_Tuple2_c305c835 { f_0: 3u64, f_1: Arc::new(String::from("b:1")) };
}

pub fn k_strata_verification_lean_diff_with_mine__92a42215_k6810907c() -> Tstd_Tuple2_c305c835 { __nm_konst(3702765129934850670u64, "k_strata_verification_lean_diff_with_mine__92a42215_k6810907c", k_strata_verification_lean_diff_with_mine__92a42215_k6810907c__nm_init) }

fn k_strata_verification_lean_diff_with_mine__92a42215_k761da9ce__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_2: Arc<Vec<Arc<String>>>;
let mut t_3: Arc<Vec<Arc<String>>>;
let mut t_4: Arc<Vec<Arc<String>>>;
let mut t_5: Arc<Vec<Arc<String>>>;
let mut t_6: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("count")); __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("bounded_count")); __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = Arc::new(String::from("sum_rank")); __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_4 = { let mut __t = t_3; let __v = Arc::new(String::from("min_rank")); __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_5 = { let mut __t = t_4; let __v = Arc::new(String::from("max_rank")); __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_6 = { let mut __t = t_5; let __v = Arc::new(String::from("top_rank")); __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
return { let mut __t = t_6; let __v = Arc::new(String::from("count_by_flag")); __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_diff_with_mine__92a42215_k761da9ce() -> Arc<Vec<Arc<String>>> { __nm_konst(12061154150065549315u64, "k_strata_verification_lean_diff_with_mine__92a42215_k761da9ce", k_strata_verification_lean_diff_with_mine__92a42215_k761da9ce__nm_init) }

fn k_strata_verification_lean_diff_with_mine__92a42215_k8ecf618c__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_verification_lean_diff_with_mine__92a42215_k8ecf618c() -> Arc<Vec<Arc<String>>> { __nm_konst(17266993193275953963u64, "k_strata_verification_lean_diff_with_mine__92a42215_k8ecf618c", k_strata_verification_lean_diff_with_mine__92a42215_k8ecf618c__nm_init) }

fn k_strata_verification_lean_diff_with_mine__92a42215_kbe80c259__nm_init() -> Arc<Vec<Tstrata_verification_lean_diff_Op>> {
let mut t_0: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_1: Tstrata_verification_lean_diff_Caller;
let mut t_2: Tstd_Option_dc91a3d8;
let mut t_3: Arc<Vec<Arc<String>>>;
let mut t_4: Arc<Vec<Arc<String>>>;
let mut t_5: Tstrata_verification_lean_diff_OpKind;
let mut t_6: Tstd_Option_dc91a3d8;
let mut t_7: Tstrata_verification_lean_diff_Op;
t_0 = Arc::new(Vec::<Tstrata_verification_lean_diff_Op>::new());
t_1 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(100u64)) };
t_2 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_3 = Arc::new(Vec::<Arc<String>>::new());
t_4 = { let mut __t = t_3; let __v = Arc::new(String::from("define-query q_mine_agg")); __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_5 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C18(t_2, 1u8, t_4)) };
t_6 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_7 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_1, f_2: 1u64, f_3: t_5, f_4: t_6 };
return { let mut __t = t_0; let __v = t_7; __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_diff_with_mine__92a42215_kbe80c259() -> Arc<Vec<Tstrata_verification_lean_diff_Op>> { __nm_konst(46850053248973460u64, "k_strata_verification_lean_diff_with_mine__92a42215_kbe80c259", k_strata_verification_lean_diff_with_mine__92a42215_kbe80c259__nm_init) }

fn k_strata_verification_lean_diff_with_mine__92a42215_ke7116b72__nm_init() -> Arc<String> {
return Arc::new(String::from("s:"));
}

pub fn k_strata_verification_lean_diff_with_mine__92a42215_ke7116b72() -> Arc<String> { __nm_konst(13023339739496547290u64, "k_strata_verification_lean_diff_with_mine__92a42215_ke7116b72", k_strata_verification_lean_diff_with_mine__92a42215_ke7116b72__nm_init) }

fn k_strata_verification_lean_diff_with_mine__92a42215_kf8d3c567__nm_init() -> Tstd_Option_dc91a3d8 {
return Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
}

pub fn k_strata_verification_lean_diff_with_mine__92a42215_kf8d3c567() -> Tstd_Option_dc91a3d8 { __nm_konst(17544143334088783892u64, "k_strata_verification_lean_diff_with_mine__92a42215_kf8d3c567", k_strata_verification_lean_diff_with_mine__92a42215_kf8d3c567__nm_init) }

pub fn k_strata_verification_lean_diff_with_mine__92a42215_l_0(mut cp_1: u64, mut a0: Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>> {
let mut t_2: u64;
let mut x_3: Tstrata_verification_lean_diff_Lcg;
let mut t_4: Tstd_Tuple2_7557765a;
let mut t_5: u8;
let mut r_73: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
t_2 = ((cp_1) ^ (7883954004359735143u64));
x_3 = Tstrata_verification_lean_diff_Lcg { f_0: t_2 };
t_4 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(x_3, 3u64);
t_5 = (((t_4.f_0) == (0u64)) as u8);
if (t_5) != 0 {
r_73 = a0;
} else {
let mut x_6: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_7: Tstd_Tuple2_7557765a;
let mut t_8: Big;
let mut t_9: u64;
let mut t_10: Big;
let mut t_11: Arc<Vec<Big>>;
let mut t_12: Tstd_Tuple2_47d8a419;
let mut t_13: Tstd_Tuple2_47d8a419;
let mut t_15: u64;
let mut t_16: u64;
let mut x_56: Big;
let mut t_57: Big;
let mut x_58: Big;
let mut t_59: Big;
let mut t_60: Big;
let mut t_61: u64;
let mut t_62: Tstd_Tuple2_7557765a;
let mut t_63: Big;
let mut x_64: Big;
let mut t_65: Big;
let mut t_66: Big;
let mut t_67: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_68: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_69: Big;
let mut t_70: Big;
let mut t_71: Big;
let mut t_72: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
x_6 = k_strata_verification_lean_diff_with_mine__92a42215_kbe80c259();
t_7 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_4.f_1, 5u64);
t_8 = Big::S(0i64);
t_9 = (2u64).wrapping_add(t_7.f_0);
t_10 = __nm_bofu(((t_9) as u128));
t_11 = k_std_array_range_b5e8a0dd_u(t_8, t_10);
t_12 = Tstd_Tuple2_47d8a419 { f_0: t_7.f_1, f_1: x_6 };
t_13 = t_12;
t_15 = 0u64;
t_16 = (t_11.len() as u64);
'l_L_17: loop {
__nm_tick("strata.verification.lean_diff.with_mine_aggregates");
let mut t_14: Big;
let mut t_18: Arc<Vec<Arc<String>>>;
let mut t_19: Tstd_Tuple2_6bb4b856;
let mut t_20: Tstd_Tuple2_7557765a;
let mut t_21: u8;
let mut r_24: Tstd_Tuple2_5718d8bf;
let mut t_25: Tstd_Tuple2_3af57891;
let mut t_26: Arc<String>;
let mut t_27: Tstrata_verification_lean_diff_OpKind;
let mut t_28: Tstd_Option_dc91a3d8;
let mut t_29: Tstrata_verification_lean_diff_Op;
let mut x_30: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_31: Tstd_Tuple2_7557765a;
let mut t_32: u8;
let mut r_55: Tstd_Tuple2_47d8a419;
if ((((t_15) >= (t_16)) as u8)) != 0 {
break 'l_L_17;
} else {
}
t_14 = t_11[__nm_ix(t_15)].clone();
t_18 = k_strata_verification_lean_diff_with_mine__92a42215_k761da9ce();
t_19 = k_strata_verification_lean_diff_Lcg_pick_01f2e795_u(t_13.f_0, t_18);
t_20 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_19.f_1, 4u64);
t_21 = (((t_20.f_0) == (0u64)) as u8);
if (t_21) != 0 {
let mut t_22: Arc<Vec<Arc<String>>>;
t_22 = k_strata_verification_lean_diff_with_mine__92a42215_k56481b4b();
r_24 = Tstd_Tuple2_5718d8bf { f_0: t_22, f_1: t_20.f_1 };
} else {
let mut t_23: Arc<Vec<Arc<String>>>;
t_23 = k_strata_verification_lean_diff_with_mine__92a42215_k8ecf618c();
r_24 = Tstd_Tuple2_5718d8bf { f_0: t_23, f_1: t_20.f_1 };
}
t_25 = k_strata_verification_lean_diff_read_calle_caf3b7f9_u(r_24.f_1, 100u64);
t_26 = k_strata_verification_lean_diff_with_mine__92a42215_k1c50f55c();
t_27 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C22(t_26, t_19.f_0, r_24.f_0)) };
t_28 = k_strata_verification_lean_diff_with_mine__92a42215_kf8d3c567();
t_29 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_25.f_0, f_2: 1u64, f_3: t_27, f_4: t_28 };
x_30 = { let mut __t = t_13.f_1; let __v = t_29; __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_31 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_25.f_1, 3u64);
t_32 = (((t_31.f_0) == (0u64)) as u8);
if (t_32) != 0 {
let mut t_33: Tstd_Tuple2_7557765a;
let mut t_34: Tstd_Tuple2_6bb4b856;
let mut t_35: Tstd_Tuple2_7557765a;
let mut t_36: u64;
let mut t_37: Tstrata_verification_lean_diff_Caller;
let mut t_38: Arc<Vec<Tstd_Tuple2_c305c835>>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Tstd_Tuple2_c305c835;
let mut t_42: Arc<Vec<Tstd_Tuple2_c305c835>>;
let mut t_43: Arc<String>;
let mut t_44: Big;
let mut t_45: Arc<String>;
let mut t_46: Arc<String>;
let mut t_47: Tstd_Tuple2_c305c835;
let mut t_48: Arc<Vec<Tstd_Tuple2_c305c835>>;
let mut t_49: Tstd_Tuple2_c305c835;
let mut t_50: Arc<Vec<Tstd_Tuple2_c305c835>>;
let mut t_51: Tstrata_verification_lean_diff_OpKind;
let mut t_52: Tstd_Option_dc91a3d8;
let mut t_53: Tstrata_verification_lean_diff_Op;
let mut x_54: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
t_33 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_31.f_1, 3u64);
t_34 = k_strata_verification_lean_diff_word_3de29cea(t_33.f_1);
t_35 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_34.f_1, 9u64);
t_36 = (100u64).wrapping_add(t_33.f_0);
t_37 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(t_36)) };
t_38 = k_strata_verification_lean_diff_with_mine__92a42215_k2bd45e5e();
t_39 = k_strata_verification_lean_diff_with_mine__92a42215_ke7116b72();
t_40 = __nm_cat(t_39, &*{t_34.f_0});
t_41 = Tstd_Tuple2_c305c835 { f_0: 1u64, f_1: t_40 };
t_42 = { let mut __t = t_38; let __v = t_41; __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_43 = k_strata_verification_lean_diff_with_mine__92a42215_k0119ccce();
t_44 = __nm_bofu(((t_35.f_0) as u128));
t_45 = __nm_bdec(t_44);
t_46 = __nm_cat(t_43, &*{t_45});
t_47 = Tstd_Tuple2_c305c835 { f_0: 2u64, f_1: t_46 };
t_48 = { let mut __t = t_42; let __v = t_47; __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_49 = k_strata_verification_lean_diff_with_mine__92a42215_k6810907c();
t_50 = { let mut __t = t_48; let __v = t_49; __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_51 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C0(t_50)) };
t_52 = k_strata_verification_lean_diff_with_mine__92a42215_kf8d3c567();
t_53 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_37, f_2: 1u64, f_3: t_51, f_4: t_52 };
x_54 = { let mut __t = x_30; let __v = t_53; __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
r_55 = Tstd_Tuple2_47d8a419 { f_0: t_35.f_1, f_1: x_54 };
} else {
r_55 = Tstd_Tuple2_47d8a419 { f_0: t_31.f_1, f_1: x_30 };
}
t_13 = Tstd_Tuple2_47d8a419 { f_0: r_55.f_0, f_1: r_55.f_1 };
t_15 = (t_15).wrapping_add(1u64);
}
x_56 = __nm_bofu((((a0.len() as u64)) as u128));
t_57 = Big::S(2i64);
if (__nm_beq(t_57.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.verification.lean_diff.with_mine_aggregates", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_58 = __nm_bediv(x_56, t_57);
t_59 = Big::S(1i64);
t_60 = __nm_badd(x_58.clone(), t_59);
if (((__nm_blt(t_60.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_60.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_mine_aggregates", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_61 = ((__nm_btos(t_60)) as u64);
t_62 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_13.f_0, t_61);
t_63 = __nm_bofu(((t_62.f_0) as u128));
x_64 = __nm_badd(x_58, t_63);
t_65 = Big::S(0i64);
t_66 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_65.clone(), Big::S(0i64))) | (((__nm_blt(x_64.clone(), Big::S(0i64))) | (((__nm_blt(t_66.clone(), t_65.clone())) | (__nm_blt(__nm_bsub(t_66.clone(), t_65.clone()), x_64.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.with_mine_aggregates", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_67 = __nm_arr_slice("strata.verification.lean_diff.with_mine_aggregates", a0.clone(), ((__nm_btos(t_65)) as u64), ((__nm_btos(x_64.clone())) as u64));
t_68 = k_std_array_concat_f8f7cdcc_u(t_67, t_13.f_1);
t_69 = __nm_bofu((((a0.len() as u64)) as u128));
t_70 = __nm_bsub(t_69, x_64.clone());
t_71 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(x_64.clone(), Big::S(0i64))) | (((__nm_blt(t_70.clone(), Big::S(0i64))) | (((__nm_blt(t_71.clone(), x_64.clone())) | (__nm_blt(__nm_bsub(t_71.clone(), x_64.clone()), t_70.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.with_mine_aggregates", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_72 = __nm_arr_slice("strata.verification.lean_diff.with_mine_aggregates", a0, ((__nm_btos(x_64)) as u64), ((__nm_btos(t_70)) as u64));
r_73 = k_std_array_concat_f8f7cdcc_u(t_68, t_72);
}
return r_73;
}

pub fn k_strata_verification_lean_diff_with_mine__92a42215_u(mut a0: u64, mut a1: Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>> {
let mut t_0: u64;
let mut x_1: Tstrata_verification_lean_diff_Lcg;
let mut t_2: Tstd_Tuple2_7557765a;
let mut t_3: u8;
let mut r_71: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
t_0 = ((a0) ^ (7883954004359735143u64));
x_1 = Tstrata_verification_lean_diff_Lcg { f_0: t_0 };
t_2 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(x_1, 3u64);
t_3 = (((t_2.f_0) == (0u64)) as u8);
if (t_3) != 0 {
r_71 = a1;
} else {
let mut x_4: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_5: Tstd_Tuple2_7557765a;
let mut t_6: Big;
let mut t_7: u64;
let mut t_8: Big;
let mut t_9: Arc<Vec<Big>>;
let mut t_10: Tstd_Tuple2_47d8a419;
let mut t_11: Tstd_Tuple2_47d8a419;
let mut t_13: u64;
let mut t_14: u64;
let mut x_54: Big;
let mut t_55: Big;
let mut x_56: Big;
let mut t_57: Big;
let mut t_58: Big;
let mut t_59: u64;
let mut t_60: Tstd_Tuple2_7557765a;
let mut t_61: Big;
let mut x_62: Big;
let mut t_63: Big;
let mut t_64: Big;
let mut t_65: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_66: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_67: Big;
let mut t_68: Big;
let mut t_69: Big;
let mut t_70: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
x_4 = k_strata_verification_lean_diff_with_mine__92a42215_u_kda16594f();
t_5 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_2.f_1, 5u64);
t_6 = Big::S(0i64);
t_7 = (2u64).wrapping_add(t_5.f_0);
t_8 = __nm_bofu(((t_7) as u128));
t_9 = k_std_array_range_b5e8a0dd_u(t_6, t_8);
t_10 = Tstd_Tuple2_47d8a419 { f_0: t_5.f_1, f_1: x_4 };
t_11 = t_10;
t_13 = 0u64;
t_14 = (t_9.len() as u64);
'l_L_15: loop {
__nm_tick("strata.verification.lean_diff.with_mine_aggregates");
let mut t_12: Big;
let mut t_16: Arc<Vec<Arc<String>>>;
let mut t_17: Tstd_Tuple2_6bb4b856;
let mut t_18: Tstd_Tuple2_7557765a;
let mut t_19: u8;
let mut r_22: Tstd_Tuple2_5718d8bf;
let mut t_23: Tstd_Tuple2_3af57891;
let mut t_24: Arc<String>;
let mut t_25: Tstrata_verification_lean_diff_OpKind;
let mut t_26: Tstd_Option_dc91a3d8;
let mut t_27: Tstrata_verification_lean_diff_Op;
let mut x_28: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_29: Tstd_Tuple2_7557765a;
let mut t_30: u8;
let mut r_53: Tstd_Tuple2_47d8a419;
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
t_12 = t_9[__nm_ix(t_13)].clone();
t_16 = k_strata_verification_lean_diff_with_mine__92a42215_u_kc3ed5981();
t_17 = k_strata_verification_lean_diff_Lcg_pick_01f2e795_u(t_11.f_0, t_16);
t_18 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_17.f_1, 4u64);
t_19 = (((t_18.f_0) == (0u64)) as u8);
if (t_19) != 0 {
let mut t_20: Arc<Vec<Arc<String>>>;
t_20 = k_strata_verification_lean_diff_with_mine__92a42215_u_k77f9f353();
r_22 = Tstd_Tuple2_5718d8bf { f_0: t_20, f_1: t_18.f_1 };
} else {
let mut t_21: Arc<Vec<Arc<String>>>;
t_21 = k_strata_verification_lean_diff_with_mine__92a42215_u_kb3b8cdc6();
r_22 = Tstd_Tuple2_5718d8bf { f_0: t_21, f_1: t_18.f_1 };
}
t_23 = k_strata_verification_lean_diff_read_calle_caf3b7f9_u(r_22.f_1, 100u64);
t_24 = k_strata_verification_lean_diff_with_mine__92a42215_u_kc39bbabc();
t_25 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C22(t_24, t_17.f_0, r_22.f_0)) };
t_26 = k_strata_verification_lean_diff_with_mine__92a42215_u_k94a2c6d1();
t_27 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_23.f_0, f_2: 1u64, f_3: t_25, f_4: t_26 };
x_28 = { let mut __t = t_11.f_1; let __v = t_27; __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_29 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_23.f_1, 3u64);
t_30 = (((t_29.f_0) == (0u64)) as u8);
if (t_30) != 0 {
let mut t_31: Tstd_Tuple2_7557765a;
let mut t_32: Tstd_Tuple2_6bb4b856;
let mut t_33: Tstd_Tuple2_7557765a;
let mut t_34: u64;
let mut t_35: Tstrata_verification_lean_diff_Caller;
let mut t_36: Arc<Vec<Tstd_Tuple2_c305c835>>;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Tstd_Tuple2_c305c835;
let mut t_40: Arc<Vec<Tstd_Tuple2_c305c835>>;
let mut t_41: Arc<String>;
let mut t_42: Big;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
let mut t_45: Tstd_Tuple2_c305c835;
let mut t_46: Arc<Vec<Tstd_Tuple2_c305c835>>;
let mut t_47: Tstd_Tuple2_c305c835;
let mut t_48: Arc<Vec<Tstd_Tuple2_c305c835>>;
let mut t_49: Tstrata_verification_lean_diff_OpKind;
let mut t_50: Tstd_Option_dc91a3d8;
let mut t_51: Tstrata_verification_lean_diff_Op;
let mut x_52: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
t_31 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_29.f_1, 3u64);
t_32 = k_strata_verification_lean_diff_word_3de29cea(t_31.f_1);
t_33 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_32.f_1, 9u64);
t_34 = (100u64).wrapping_add(t_31.f_0);
t_35 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(t_34)) };
t_36 = k_strata_verification_lean_diff_with_mine__92a42215_u_kde241c52();
t_37 = k_strata_verification_lean_diff_with_mine__92a42215_u_kfb6905d4();
t_38 = __nm_cat(t_37, &*{t_32.f_0});
t_39 = Tstd_Tuple2_c305c835 { f_0: 1u64, f_1: t_38 };
t_40 = { let mut __t = t_36; let __v = t_39; __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_41 = k_strata_verification_lean_diff_with_mine__92a42215_u_k63b6edd7();
t_42 = __nm_bofu(((t_33.f_0) as u128));
t_43 = __nm_bdec(t_42);
t_44 = __nm_cat(t_41, &*{t_43});
t_45 = Tstd_Tuple2_c305c835 { f_0: 2u64, f_1: t_44 };
t_46 = { let mut __t = t_40; let __v = t_45; __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_47 = k_strata_verification_lean_diff_with_mine__92a42215_u_k05fd9035();
t_48 = { let mut __t = t_46; let __v = t_47; __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_49 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C0(t_48)) };
t_50 = k_strata_verification_lean_diff_with_mine__92a42215_u_k94a2c6d1();
t_51 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_35, f_2: 1u64, f_3: t_49, f_4: t_50 };
x_52 = { let mut __t = x_28; let __v = t_51; __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
r_53 = Tstd_Tuple2_47d8a419 { f_0: t_33.f_1, f_1: x_52 };
} else {
r_53 = Tstd_Tuple2_47d8a419 { f_0: t_29.f_1, f_1: x_28 };
}
t_11 = Tstd_Tuple2_47d8a419 { f_0: r_53.f_0, f_1: r_53.f_1 };
t_13 = (t_13).wrapping_add(1u64);
}
x_54 = __nm_bofu((((a1.len() as u64)) as u128));
t_55 = Big::S(2i64);
if (__nm_beq(t_55.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.verification.lean_diff.with_mine_aggregates", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_56 = __nm_bediv(x_54, t_55);
t_57 = Big::S(1i64);
t_58 = __nm_badd(x_56.clone(), t_57);
if (((__nm_blt(t_58.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_58.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_mine_aggregates", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_59 = ((__nm_btos(t_58)) as u64);
t_60 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_11.f_0, t_59);
t_61 = __nm_bofu(((t_60.f_0) as u128));
x_62 = __nm_badd(x_56, t_61);
t_63 = Big::S(0i64);
t_64 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_63.clone(), Big::S(0i64))) | (((__nm_blt(x_62.clone(), Big::S(0i64))) | (((__nm_blt(t_64.clone(), t_63.clone())) | (__nm_blt(__nm_bsub(t_64.clone(), t_63.clone()), x_62.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.with_mine_aggregates", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_65 = __nm_arr_slice("strata.verification.lean_diff.with_mine_aggregates", a1.clone(), ((__nm_btos(t_63)) as u64), ((__nm_btos(x_62.clone())) as u64));
t_66 = k_std_array_concat_f8f7cdcc_u(t_65, t_11.f_1);
t_67 = __nm_bofu((((a1.len() as u64)) as u128));
t_68 = __nm_bsub(t_67, x_62.clone());
t_69 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(x_62.clone(), Big::S(0i64))) | (((__nm_blt(t_68.clone(), Big::S(0i64))) | (((__nm_blt(t_69.clone(), x_62.clone())) | (__nm_blt(__nm_bsub(t_69.clone(), x_62.clone()), t_68.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.with_mine_aggregates", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_70 = __nm_arr_slice("strata.verification.lean_diff.with_mine_aggregates", a1, ((__nm_btos(x_62)) as u64), ((__nm_btos(t_68)) as u64));
r_71 = k_std_array_concat_f8f7cdcc_u(t_66, t_70);
}
return r_71;
}

fn k_strata_verification_lean_diff_with_mine__92a42215_u_k05fd9035__nm_init() -> Tstd_Tuple2_c305c835 {
return Tstd_Tuple2_c305c835 { f_0: 3u64, f_1: Arc::new(String::from("b:1")) };
}

pub fn k_strata_verification_lean_diff_with_mine__92a42215_u_k05fd9035() -> Tstd_Tuple2_c305c835 { __nm_konst(8502610402946195057u64, "k_strata_verification_lean_diff_with_mine__92a42215_u_k05fd9035", k_strata_verification_lean_diff_with_mine__92a42215_u_k05fd9035__nm_init) }

fn k_strata_verification_lean_diff_with_mine__92a42215_u_k63b6edd7__nm_init() -> Arc<String> {
return Arc::new(String::from("i:"));
}

pub fn k_strata_verification_lean_diff_with_mine__92a42215_u_k63b6edd7() -> Arc<String> { __nm_konst(7437267125173767801u64, "k_strata_verification_lean_diff_with_mine__92a42215_u_k63b6edd7", k_strata_verification_lean_diff_with_mine__92a42215_u_k63b6edd7__nm_init) }

fn k_strata_verification_lean_diff_with_mine__92a42215_u_k77f9f353__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = Arc::new(String::from("filter.3=b:1")); __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_diff_with_mine__92a42215_u_k77f9f353() -> Arc<Vec<Arc<String>>> { __nm_konst(1902332977852659166u64, "k_strata_verification_lean_diff_with_mine__92a42215_u_k77f9f353", k_strata_verification_lean_diff_with_mine__92a42215_u_k77f9f353__nm_init) }

fn k_strata_verification_lean_diff_with_mine__92a42215_u_k94a2c6d1__nm_init() -> Tstd_Option_dc91a3d8 {
return Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
}

pub fn k_strata_verification_lean_diff_with_mine__92a42215_u_k94a2c6d1() -> Tstd_Option_dc91a3d8 { __nm_konst(3093053646539779432u64, "k_strata_verification_lean_diff_with_mine__92a42215_u_k94a2c6d1", k_strata_verification_lean_diff_with_mine__92a42215_u_k94a2c6d1__nm_init) }

fn k_strata_verification_lean_diff_with_mine__92a42215_u_kb3b8cdc6__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_verification_lean_diff_with_mine__92a42215_u_kb3b8cdc6() -> Arc<Vec<Arc<String>>> { __nm_konst(6806347716590081249u64, "k_strata_verification_lean_diff_with_mine__92a42215_u_kb3b8cdc6", k_strata_verification_lean_diff_with_mine__92a42215_u_kb3b8cdc6__nm_init) }

fn k_strata_verification_lean_diff_with_mine__92a42215_u_kc39bbabc__nm_init() -> Arc<String> {
return Arc::new(String::from("q_mine_agg"));
}

pub fn k_strata_verification_lean_diff_with_mine__92a42215_u_kc39bbabc() -> Arc<String> { __nm_konst(12230032486424186448u64, "k_strata_verification_lean_diff_with_mine__92a42215_u_kc39bbabc", k_strata_verification_lean_diff_with_mine__92a42215_u_kc39bbabc__nm_init) }

fn k_strata_verification_lean_diff_with_mine__92a42215_u_kc3ed5981__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_2: Arc<Vec<Arc<String>>>;
let mut t_3: Arc<Vec<Arc<String>>>;
let mut t_4: Arc<Vec<Arc<String>>>;
let mut t_5: Arc<Vec<Arc<String>>>;
let mut t_6: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("count")); __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("bounded_count")); __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = Arc::new(String::from("sum_rank")); __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_4 = { let mut __t = t_3; let __v = Arc::new(String::from("min_rank")); __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_5 = { let mut __t = t_4; let __v = Arc::new(String::from("max_rank")); __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_6 = { let mut __t = t_5; let __v = Arc::new(String::from("top_rank")); __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
return { let mut __t = t_6; let __v = Arc::new(String::from("count_by_flag")); __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_diff_with_mine__92a42215_u_kc3ed5981() -> Arc<Vec<Arc<String>>> { __nm_konst(5932563743133508215u64, "k_strata_verification_lean_diff_with_mine__92a42215_u_kc3ed5981", k_strata_verification_lean_diff_with_mine__92a42215_u_kc3ed5981__nm_init) }

fn k_strata_verification_lean_diff_with_mine__92a42215_u_kda16594f__nm_init() -> Arc<Vec<Tstrata_verification_lean_diff_Op>> {
let mut t_0: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_1: Tstrata_verification_lean_diff_Caller;
let mut t_2: Tstd_Option_dc91a3d8;
let mut t_3: Arc<Vec<Arc<String>>>;
let mut t_4: Arc<Vec<Arc<String>>>;
let mut t_5: Tstrata_verification_lean_diff_OpKind;
let mut t_6: Tstd_Option_dc91a3d8;
let mut t_7: Tstrata_verification_lean_diff_Op;
t_0 = Arc::new(Vec::<Tstrata_verification_lean_diff_Op>::new());
t_1 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(100u64)) };
t_2 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_3 = Arc::new(Vec::<Arc<String>>::new());
t_4 = { let mut __t = t_3; let __v = Arc::new(String::from("define-query q_mine_agg")); __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_5 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C18(t_2, 1u8, t_4)) };
t_6 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_7 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_1, f_2: 1u64, f_3: t_5, f_4: t_6 };
return { let mut __t = t_0; let __v = t_7; __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_diff_with_mine__92a42215_u_kda16594f() -> Arc<Vec<Tstrata_verification_lean_diff_Op>> { __nm_konst(884965820819086900u64, "k_strata_verification_lean_diff_with_mine__92a42215_u_kda16594f", k_strata_verification_lean_diff_with_mine__92a42215_u_kda16594f__nm_init) }

fn k_strata_verification_lean_diff_with_mine__92a42215_u_kde241c52__nm_init() -> Arc<Vec<Tstd_Tuple2_c305c835>> {
return Arc::new(Vec::<Tstd_Tuple2_c305c835>::new());
}

pub fn k_strata_verification_lean_diff_with_mine__92a42215_u_kde241c52() -> Arc<Vec<Tstd_Tuple2_c305c835>> { __nm_konst(2245930855427289277u64, "k_strata_verification_lean_diff_with_mine__92a42215_u_kde241c52", k_strata_verification_lean_diff_with_mine__92a42215_u_kde241c52__nm_init) }

fn k_strata_verification_lean_diff_with_mine__92a42215_u_kfb6905d4__nm_init() -> Arc<String> {
return Arc::new(String::from("s:"));
}

pub fn k_strata_verification_lean_diff_with_mine__92a42215_u_kfb6905d4() -> Arc<String> { __nm_konst(5124678284998588474u64, "k_strata_verification_lean_diff_with_mine__92a42215_u_kfb6905d4", k_strata_verification_lean_diff_with_mine__92a42215_u_kfb6905d4__nm_init) }

pub fn k_strata_verification_lean_diff_with_queri_ed2aa1ac_u(mut a0: u64, mut a1: Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>> {
let mut t_0: u64;
let mut x_1: Tstrata_verification_lean_diff_Lcg;
let mut t_2: Big;
let mut t_3: Big;
let mut t_4: Arc<Vec<Big>>;
let mut t_5: Tstrata_verification_lean_diff_Lcg;
let mut t_7: u64;
let mut t_8: u64;
let mut x_11: Tstrata_verification_lean_diff_Lcg;
let mut t_12: Tstd_Tuple2_7557765a;
let mut t_13: Big;
let mut t_14: u64;
let mut t_15: Big;
let mut t_16: Arc<Vec<Big>>;
let mut t_17: Tstd_Tuple2_47d8a419;
let mut t_18: Tstd_Tuple2_47d8a419;
let mut t_20: u64;
let mut t_21: u64;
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
let mut t_6: Big;
let mut t_10: Tstd_Tuple2_7557765a;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_4[__nm_ix(t_7)].clone();
t_10 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_5, 2u64);
t_5 = t_10.f_1;
t_7 = (t_7).wrapping_add(1u64);
}
x_11 = t_5;
t_12 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(x_11, 6u64);
t_13 = Big::S(0i64);
t_14 = (3u64).wrapping_add(t_12.f_0);
t_15 = __nm_bofu(((t_14) as u128));
t_16 = k_std_array_range_b5e8a0dd_u(t_13, t_15);
t_17 = Tstd_Tuple2_47d8a419 { f_0: t_12.f_1, f_1: a1 };
t_18 = t_17;
t_20 = 0u64;
t_21 = (t_16.len() as u64);
'l_L_22: loop {
__nm_tick("strata.verification.lean_diff.with_queries");
let mut t_19: Big;
let mut x_23: Big;
let mut t_24: Big;
let mut x_25: Big;
let mut t_26: Big;
let mut t_27: Big;
let mut t_28: Big;
let mut t_29: u64;
let mut t_30: Tstd_Tuple2_7557765a;
let mut t_31: Big;
let mut x_32: Big;
let mut t_33: Tstd_Tuple2_7557765a;
let mut t_34: u8;
let mut r_37: Tstd_Tuple2_152e8e6e;
let mut x_38: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
if ((((t_20) >= (t_21)) as u8)) != 0 {
break 'l_L_22;
} else {
}
t_19 = t_16[__nm_ix(t_20)].clone();
x_23 = __nm_bofu((((t_18.f_1.len() as u64)) as u128));
t_24 = Big::S(3i64);
if (__nm_beq(t_24.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.verification.lean_diff.with_queries", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_25 = __nm_bediv(x_23.clone(), t_24);
t_26 = __nm_bsub(x_23, x_25.clone());
t_27 = Big::S(1i64);
t_28 = __nm_badd(t_26, t_27);
if (((__nm_blt(t_28.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_28.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_queries", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_29 = ((__nm_btos(t_28)) as u64);
t_30 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_18.f_0, t_29);
t_31 = __nm_bofu(((t_30.f_0) as u128));
x_32 = __nm_badd(x_25, t_31);
t_33 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_30.f_1, 2u64);
t_34 = (((t_33.f_0) == (0u64)) as u8);
if (t_34) != 0 {
let mut t_35: Tstd_Tuple2_152e8e6e;
t_35 = k_strata_verification_lean_diff_search_op_493b7ed4(t_33.f_1);
r_37 = Tstd_Tuple2_152e8e6e { f_0: t_35.f_0, f_1: t_35.f_1 };
} else {
let mut t_36: Tstd_Tuple2_152e8e6e;
t_36 = k_strata_verification_lean_diff_aggregate__828bafd3(t_33.f_1);
r_37 = Tstd_Tuple2_152e8e6e { f_0: t_36.f_0, f_1: t_36.f_1 };
}
x_38 = k_std_array_insert_at_9eeecb22_u(t_18.f_1, x_32, r_37.f_0);
t_18 = Tstd_Tuple2_47d8a419 { f_0: r_37.f_1, f_1: x_38 };
t_20 = (t_20).wrapping_add(1u64);
}
return t_18.f_1;
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5(mut a0: u64) -> Arc<dyn Fn(Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_verification_lean_diff_Op>>| -> Arc<Vec<Tstrata_verification_lean_diff_Op>> { k_strata_verification_lean_diff_with_query_63b756a5_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>>>) };
}

fn k_strata_verification_lean_diff_with_query_63b756a5_k0f2897d5__nm_init() -> Arc<String> {
return Arc::new(String::from("n"));
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_k0f2897d5() -> Arc<String> { __nm_konst(9924831300177362320u64, "k_strata_verification_lean_diff_with_query_63b756a5_k0f2897d5", k_strata_verification_lean_diff_with_query_63b756a5_k0f2897d5__nm_init) }

fn k_strata_verification_lean_diff_with_query_63b756a5_k1fa6cae2__nm_init() -> Arc<String> {
return Arc::new(String::from("remove-query "));
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_k1fa6cae2() -> Arc<String> { __nm_konst(403407472983790914u64, "k_strata_verification_lean_diff_with_query_63b756a5_k1fa6cae2", k_strata_verification_lean_diff_with_query_63b756a5_k1fa6cae2__nm_init) }

fn k_strata_verification_lean_diff_with_query_63b756a5_k258f3992__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_k258f3992() -> Arc<Vec<Arc<String>>> { __nm_konst(14304082084947984202u64, "k_strata_verification_lean_diff_with_query_63b756a5_k258f3992", k_strata_verification_lean_diff_with_query_63b756a5_k258f3992__nm_init) }

fn k_strata_verification_lean_diff_with_query_63b756a5_k267f8a2d__nm_init() -> Arc<Vec<Tstd_Tuple2_c305c835>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_c305c835>>;
let mut t_1: Tstd_Tuple2_c305c835;
t_0 = Arc::new(Vec::<Tstd_Tuple2_c305c835>::new());
t_1 = Tstd_Tuple2_c305c835 { f_0: 2u64, f_1: Arc::new(String::from("i:3")) };
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_k267f8a2d() -> Arc<Vec<Tstd_Tuple2_c305c835>> { __nm_konst(5365472878094842824u64, "k_strata_verification_lean_diff_with_query_63b756a5_k267f8a2d", k_strata_verification_lean_diff_with_query_63b756a5_k267f8a2d__nm_init) }

fn k_strata_verification_lean_diff_with_query_63b756a5_k44b07a33__nm_init() -> Tstd_Option_dc91a3d8 {
return Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_k44b07a33() -> Tstd_Option_dc91a3d8 { __nm_konst(12918541239084576407u64, "k_strata_verification_lean_diff_with_query_63b756a5_k44b07a33", k_strata_verification_lean_diff_with_query_63b756a5_k44b07a33__nm_init) }

fn k_strata_verification_lean_diff_with_query_63b756a5_k4caf8ebb__nm_init() -> Arc<String> {
return Arc::new(String::from("q_in_pair"));
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_k4caf8ebb() -> Arc<String> { __nm_konst(12772099229741631030u64, "k_strata_verification_lean_diff_with_query_63b756a5_k4caf8ebb", k_strata_verification_lean_diff_with_query_63b756a5_k4caf8ebb__nm_init) }

fn k_strata_verification_lean_diff_with_query_63b756a5_k4f2f9a1c__nm_init() -> Arc<String> {
return Arc::new(String::from(",s:"));
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_k4f2f9a1c() -> Arc<String> { __nm_konst(2613686658696298048u64, "k_strata_verification_lean_diff_with_query_63b756a5_k4f2f9a1c", k_strata_verification_lean_diff_with_query_63b756a5_k4f2f9a1c__nm_init) }

fn k_strata_verification_lean_diff_with_query_63b756a5_k629ea8d2__nm_init() -> Arc<String> {
return Arc::new(String::from("i:"));
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_k629ea8d2() -> Arc<String> { __nm_konst(15057192247373019266u64, "k_strata_verification_lean_diff_with_query_63b756a5_k629ea8d2", k_strata_verification_lean_diff_with_query_63b756a5_k629ea8d2__nm_init) }

fn k_strata_verification_lean_diff_with_query_63b756a5_k753cbf4a__nm_init() -> Arc<String> {
return Arc::new(String::from("q_in_pair_desc"));
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_k753cbf4a() -> Arc<String> { __nm_konst(3037312548401402591u64, "k_strata_verification_lean_diff_with_query_63b756a5_k753cbf4a", k_strata_verification_lean_diff_with_query_63b756a5_k753cbf4a__nm_init) }

fn k_strata_verification_lean_diff_with_query_63b756a5_k7989fe46__nm_init() -> Arc<String> {
return Arc::new(String::from("cursor=next"));
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_k7989fe46() -> Arc<String> { __nm_konst(17164178066992765493u64, "k_strata_verification_lean_diff_with_query_63b756a5_k7989fe46", k_strata_verification_lean_diff_with_query_63b756a5_k7989fe46__nm_init) }

fn k_strata_verification_lean_diff_with_query_63b756a5_k7ddf49d2__nm_init() -> Arc<String> {
return Arc::new(String::from("q_pair"));
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_k7ddf49d2() -> Arc<String> { __nm_konst(5060441909478402720u64, "k_strata_verification_lean_diff_with_query_63b756a5_k7ddf49d2", k_strata_verification_lean_diff_with_query_63b756a5_k7ddf49d2__nm_init) }

fn k_strata_verification_lean_diff_with_query_63b756a5_k8527fae0__nm_init() -> Arc<String> {
return Arc::new(String::from("name=s:"));
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_k8527fae0() -> Arc<String> { __nm_konst(18360547243424330124u64, "k_strata_verification_lean_diff_with_query_63b756a5_k8527fae0", k_strata_verification_lean_diff_with_query_63b756a5_k8527fae0__nm_init) }

fn k_strata_verification_lean_diff_with_query_63b756a5_kbb7e6b42__nm_init() -> Arc<String> {
return Arc::new(String::from("names=l:s:"));
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_kbb7e6b42() -> Arc<String> { __nm_konst(357514738489071050u64, "k_strata_verification_lean_diff_with_query_63b756a5_kbb7e6b42", k_strata_verification_lean_diff_with_query_63b756a5_kbb7e6b42__nm_init) }

fn k_strata_verification_lean_diff_with_query_63b756a5_kc0521785__nm_init() -> Arc<Vec<Tstrata_verification_lean_diff_Op>> {
return Arc::new(Vec::<Tstrata_verification_lean_diff_Op>::new());
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_kc0521785() -> Arc<Vec<Tstrata_verification_lean_diff_Op>> { __nm_konst(13620928740836417935u64, "k_strata_verification_lean_diff_with_query_63b756a5_kc0521785", k_strata_verification_lean_diff_with_query_63b756a5_kc0521785__nm_init) }

fn k_strata_verification_lean_diff_with_query_63b756a5_kc65ce8f5__nm_init() -> Arc<String> {
return Arc::new(String::from("s:"));
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_kc65ce8f5() -> Arc<String> { __nm_konst(1799308076095081890u64, "k_strata_verification_lean_diff_with_query_63b756a5_kc65ce8f5", k_strata_verification_lean_diff_with_query_63b756a5_kc65ce8f5__nm_init) }

fn k_strata_verification_lean_diff_with_query_63b756a5_kd4fb1501__nm_init() -> Arc<String> {
return Arc::new(String::from("page="));
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_kd4fb1501() -> Arc<String> { __nm_konst(4736190390714213084u64, "k_strata_verification_lean_diff_with_query_63b756a5_kd4fb1501", k_strata_verification_lean_diff_with_query_63b756a5_kd4fb1501__nm_init) }

fn k_strata_verification_lean_diff_with_query_63b756a5_kdd77b460__nm_init() -> Arc<Vec<Tstd_Tuple2_c305c835>> {
return Arc::new(Vec::<Tstd_Tuple2_c305c835>::new());
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_kdd77b460() -> Arc<Vec<Tstd_Tuple2_c305c835>> { __nm_konst(7512202815609616149u64, "k_strata_verification_lean_diff_with_query_63b756a5_kdd77b460", k_strata_verification_lean_diff_with_query_63b756a5_kdd77b460__nm_init) }

fn k_strata_verification_lean_diff_with_query_63b756a5_kf252dddc__nm_init() -> Tstrata_verification_lean_diff_Caller {
return Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(100u64)) };
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_kf252dddc() -> Tstrata_verification_lean_diff_Caller { __nm_konst(12943521437546505971u64, "k_strata_verification_lean_diff_with_query_63b756a5_kf252dddc", k_strata_verification_lean_diff_with_query_63b756a5_kf252dddc__nm_init) }

fn k_strata_verification_lean_diff_with_query_63b756a5_kf443fa12__nm_init() -> Arc<String> {
return Arc::new(String::from("define-query "));
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_kf443fa12() -> Arc<String> { __nm_konst(12210718070218767407u64, "k_strata_verification_lean_diff_with_query_63b756a5_kf443fa12", k_strata_verification_lean_diff_with_query_63b756a5_kf443fa12__nm_init) }

pub fn k_strata_verification_lean_diff_with_query_63b756a5_l_0(mut cp_1: u64, mut a0: Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>> {
let mut t_2: u64;
let mut x_3: Tstrata_verification_lean_diff_Lcg;
let mut t_4: Tstd_Tuple2_7557765a;
let mut t_5: u8;
let mut t_6: u8;
let mut r_187: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
t_2 = ((cp_1) ^ (8175552240897975398u64));
x_3 = Tstrata_verification_lean_diff_Lcg { f_0: t_2 };
t_4 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(x_3, 3u64);
t_5 = (((t_4.f_0.clone()) == (0u64)) as u8);
t_6 = ((t_5) ^ (1u8));
if (t_6) != 0 {
r_187 = a0;
} else {
r_187 = k_strata_verification_lean_diff_with_query_63b756a5_l_0_o0(t_4, a0);
}
return r_187;
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_l_0_o0(mut t_4: Tstd_Tuple2_7557765a, mut a0: Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>> {
let mut t_7: Tstd_Tuple2_7557765a;
let mut t_8: u8;
let mut t_9: u8;
let mut r_15: Tstd_Tuple2_5718d8bf;
let mut x_16: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_17: Tstrata_verification_lean_diff_Caller;
let mut t_18: Tstd_Option_dc91a3d8;
let mut t_21: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_22: Arc<Vec<Arc<String>>>;
let mut t_23: u64;
let mut t_24: u64;
let mut t_26: Tstrata_verification_lean_diff_OpKind;
let mut t_27: Tstd_Option_dc91a3d8;
let mut t_28: Tstrata_verification_lean_diff_Op;
let mut x_29: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_30: Tstd_Tuple2_6bb4b856;
let mut t_31: Tstrata_verification_lean_diff_Caller;
let mut t_32: Big;
let mut t_33: Big;
let mut t_34: u8;
let mut r_38: Arc<String>;
let mut t_39: Arc<Vec<Arc<String>>>;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: Arc<Vec<Arc<String>>>;
let mut t_43: Tstrata_verification_lean_diff_OpKind;
let mut t_44: Tstd_Option_dc91a3d8;
let mut t_45: Tstrata_verification_lean_diff_Op;
let mut x_46: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_47: Tstd_Tuple2_6bb4b856;
let mut t_48: Tstd_Tuple2_7557765a;
let mut t_49: Big;
let mut t_50: u64;
let mut t_51: Big;
let mut t_52: Arc<Vec<Big>>;
let mut t_53: Tstd_Tuple2_47d8a419;
let mut t_54: Tstd_Tuple2_47d8a419;
let mut t_56: u64;
let mut t_57: u64;
let mut t_80: Tstd_Tuple2_7557765a;
let mut t_81: u8;
let mut r_91: Tstd_Tuple2_47d8a419;
let mut t_92: Tstrata_verification_lean_diff_Caller;
let mut t_93: Tstd_Option_dc91a3d8;
let mut t_96: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_97: Arc<Vec<Arc<String>>>;
let mut t_98: u64;
let mut t_99: u64;
let mut t_101: Tstrata_verification_lean_diff_OpKind;
let mut t_102: Tstd_Option_dc91a3d8;
let mut t_103: Tstrata_verification_lean_diff_Op;
let mut x_104: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_107: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_108: u8;
let mut r_127: Tstd_Tuple3_544b0e92;
let mut t_128: Tstd_Tuple2_7557765a;
let mut t_129: Big;
let mut t_130: u64;
let mut t_131: Big;
let mut t_132: Arc<Vec<Big>>;
let mut t_133: Tstd_Tuple2_47d8a419;
let mut t_134: Tstd_Tuple2_47d8a419;
let mut t_136: u64;
let mut t_137: u64;
let mut t_165: Tstrata_verification_lean_diff_Caller;
let mut t_166: Tstrata_verification_lean_diff_OpKind;
let mut t_167: Tstd_Option_dc91a3d8;
let mut t_168: Tstrata_verification_lean_diff_Op;
let mut x_169: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut x_170: Big;
let mut t_171: Big;
let mut x_172: Big;
let mut t_173: Big;
let mut t_174: Big;
let mut t_175: u64;
let mut t_176: Tstd_Tuple2_7557765a;
let mut t_177: Big;
let mut x_178: Big;
let mut t_179: Big;
let mut t_180: Big;
let mut t_181: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_182: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_183: Big;
let mut t_184: Big;
let mut t_185: Big;
let mut t_186: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut r_187: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
t_7 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_4.f_1, 3u64);
t_8 = (((t_7.f_0.clone()) == (0u64)) as u8);
t_9 = ((t_8) ^ (1u8));
if (t_9) != 0 {
let mut t_10: Arc<Vec<Arc<String>>>;
t_10 = k_strata_verification_lean_diff_PAIR_QUERI_5b8554fc(0u8);
r_15 = Tstd_Tuple2_5718d8bf { f_0: t_10, f_1: t_7.f_1 };
} else {
r_15 = k_strata_verification_lean_diff_with_query_63b756a5_l_0_o2(t_7);
}
x_16 = k_strata_verification_lean_diff_with_query_63b756a5_kc0521785();
t_17 = k_strata_verification_lean_diff_with_query_63b756a5_kf252dddc();
t_18 = k_strata_verification_lean_diff_with_query_63b756a5_k44b07a33();
t_21 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_verification_lean_diff_with_query_63b756a5_l_19(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_22 = Arc::new(Vec::<Arc<String>>::new());
t_23 = 0u64;
t_24 = (r_15.f_0.len() as u64);
'l_L_25: loop {
__nm_tick("strata.verification.lean_diff.with_query_changes");
if ((((t_23) >= (t_24)) as u8)) != 0 {
break 'l_L_25;
} else {
}
{ let __v = (&*(t_21.clone()))(r_15.f_0[__nm_ix(t_23)].clone()); __nm_push("strata.verification.lean_diff.with_query_changes", &mut t_22, __v); }
t_23 = (t_23).wrapping_add(1u64);
}
t_26 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C18(t_18, 1u8, t_22)) };
t_27 = k_strata_verification_lean_diff_with_query_63b756a5_k44b07a33();
t_28 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_17, f_2: 1u64, f_3: t_26, f_4: t_27 };
x_29 = { let mut __t = x_16; let __v = t_28; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_30 = k_strata_verification_lean_diff_word_3de29cea(r_15.f_1.clone());
t_31 = k_strata_verification_lean_diff_with_query_63b756a5_kf252dddc();
t_32 = Big::S(0i64);
t_33 = __nm_bofu((((r_15.f_0.len() as u64)) as u128));
t_34 = __nm_blt(t_32, t_33);
if (t_34) != 0 {
r_38 = k_strata_verification_lean_diff_with_query_63b756a5_l_0_o3(r_15.clone());
} else {
let mut r_37: Arc<String>;
__nm_fail("strata.verification.lean_diff.with_query_changes", &*{Arc::new(String::from("index out of bounds"))});
r_38 = r_37;
}
t_39 = k_strata_verification_lean_diff_with_query_63b756a5_k258f3992();
t_40 = k_strata_verification_lean_diff_with_query_63b756a5_k8527fae0();
t_41 = __nm_cat(t_40, &*{t_30.f_0});
t_42 = { let mut __t = t_39; let __v = t_41; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_43 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C20(r_38, t_42)) };
t_44 = k_strata_verification_lean_diff_with_query_63b756a5_k44b07a33();
t_45 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_31, f_2: 1u64, f_3: t_43, f_4: t_44 };
x_46 = { let mut __t = x_29; let __v = t_45; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_47 = k_strata_verification_lean_diff_word_3de29cea(t_30.f_1);
t_48 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_47.f_1.clone(), 4u64);
t_49 = Big::S(0i64);
t_50 = (1u64).wrapping_add(t_48.f_0);
t_51 = __nm_bofu(((t_50) as u128));
t_52 = k_std_array_range_b5e8a0dd_u(t_49, t_51);
t_53 = Tstd_Tuple2_47d8a419 { f_0: t_48.f_1, f_1: x_46 };
t_54 = t_53;
t_56 = 0u64;
t_57 = (t_52.len() as u64);
'l_L_58: loop {
__nm_tick("strata.verification.lean_diff.with_query_changes");
let mut t_55: Big;
let mut t_59: Tstd_Tuple2_7557765a;
let mut t_60: u8;
let mut r_67: Tstd_Tuple2_6bb4b856;
let mut t_68: Tstrata_verification_lean_diff_Caller;
let mut t_69: Arc<Vec<Tstd_Tuple2_c305c835>>;
let mut t_70: Arc<String>;
let mut t_71: Arc<String>;
let mut t_72: Tstd_Tuple2_c305c835;
let mut t_73: Arc<Vec<Tstd_Tuple2_c305c835>>;
let mut t_74: Tstd_Tuple2_c305c835;
let mut t_75: Arc<Vec<Tstd_Tuple2_c305c835>>;
let mut t_76: Tstrata_verification_lean_diff_OpKind;
let mut t_77: Tstd_Option_dc91a3d8;
let mut t_78: Tstrata_verification_lean_diff_Op;
let mut x_79: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
if ((((t_56) >= (t_57)) as u8)) != 0 {
break 'l_L_58;
} else {
}
t_55 = t_52[__nm_ix(t_56)].clone();
t_59 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_54.f_0, 5u64);
t_60 = (((t_59.f_0.clone()) == (0u64)) as u8);
if (t_60) != 0 {
let mut t_61: Arc<String>;
t_61 = k_strata_verification_lean_diff_with_query_63b756a5_k0f2897d5();
r_67 = Tstd_Tuple2_6bb4b856 { f_0: t_61, f_1: t_59.f_1 };
} else {
r_67 = k_strata_verification_lean_diff_with_query_63b756a5_l_0_o4(t_59);
}
t_68 = k_strata_verification_lean_diff_with_query_63b756a5_kf252dddc();
t_69 = k_strata_verification_lean_diff_with_query_63b756a5_kdd77b460();
t_70 = k_strata_verification_lean_diff_with_query_63b756a5_kc65ce8f5();
t_71 = __nm_cat(t_70, &*{t_47.f_0.clone()});
t_72 = Tstd_Tuple2_c305c835 { f_0: 1u64, f_1: t_71 };
t_73 = { let mut __t = t_69; let __v = t_72; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_74 = Tstd_Tuple2_c305c835 { f_0: 2u64, f_1: r_67.f_0 };
t_75 = { let mut __t = t_73; let __v = t_74; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_76 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C0(t_75)) };
t_77 = k_strata_verification_lean_diff_with_query_63b756a5_k44b07a33();
t_78 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_68, f_2: 1u64, f_3: t_76, f_4: t_77 };
x_79 = { let mut __t = t_54.f_1; let __v = t_78; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_54 = Tstd_Tuple2_47d8a419 { f_0: r_67.f_1, f_1: x_79 };
t_56 = (t_56).wrapping_add(1u64);
}
t_80 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_54.f_0.clone(), 2u64);
t_81 = (((t_80.f_0.clone()) == (0u64)) as u8);
if (t_81) != 0 {
r_91 = k_strata_verification_lean_diff_with_query_63b756a5_l_0_o5(t_80, t_54);
} else {
r_91 = Tstd_Tuple2_47d8a419 { f_0: t_80.f_1, f_1: t_54.f_1 };
}
t_92 = k_strata_verification_lean_diff_with_query_63b756a5_kf252dddc();
t_93 = k_strata_verification_lean_diff_with_query_63b756a5_k44b07a33();
t_96 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_verification_lean_diff_with_query_63b756a5_l_94(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_97 = Arc::new(Vec::<Arc<String>>::new());
t_98 = 0u64;
t_99 = (r_15.f_0.len() as u64);
'l_L_100: loop {
__nm_tick("strata.verification.lean_diff.with_query_changes");
if ((((t_98) >= (t_99)) as u8)) != 0 {
break 'l_L_100;
} else {
}
{ let __v = (&*(t_96.clone()))(r_15.f_0[__nm_ix(t_98)].clone()); __nm_push("strata.verification.lean_diff.with_query_changes", &mut t_97, __v); }
t_98 = (t_98).wrapping_add(1u64);
}
t_101 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C18(t_93, 1u8, t_97)) };
t_102 = k_strata_verification_lean_diff_with_query_63b756a5_k44b07a33();
t_103 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_92, f_2: 1u64, f_3: t_101, f_4: t_102 };
x_104 = { let mut __t = r_91.f_1.clone(); let __v = t_103; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_107 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_verification_lean_diff_with_query_63b756a5_l_105(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_108 = k_std_array_any_2cbde623_u(t_107, r_15.f_0.clone());
if (t_108) != 0 {
r_127 = k_strata_verification_lean_diff_with_query_63b756a5_l_0_o6(t_47, r_91);
} else {
r_127 = k_strata_verification_lean_diff_with_query_63b756a5_l_0_o1(r_15, r_91, t_47);
}
t_128 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(r_127.f_2.clone(), 3u64);
t_129 = Big::S(0i64);
t_130 = (2u64).wrapping_add(t_128.f_0);
t_131 = __nm_bofu(((t_130) as u128));
t_132 = k_std_array_range_b5e8a0dd_u(t_129, t_131);
t_133 = Tstd_Tuple2_47d8a419 { f_0: t_128.f_1, f_1: x_104 };
t_134 = t_133;
t_136 = 0u64;
t_137 = (t_132.len() as u64);
'l_L_138: loop {
__nm_tick("strata.verification.lean_diff.with_query_changes");
let mut t_135: Big;
let mut t_139: Tstd_Tuple2_7557765a;
let mut t_140: Big;
let mut t_141: u8;
let mut r_158: Arc<Vec<Arc<String>>>;
let mut x_159: Arc<Vec<Arc<String>>>;
let mut t_160: Tstrata_verification_lean_diff_Caller;
let mut t_161: Tstrata_verification_lean_diff_OpKind;
let mut t_162: Tstd_Option_dc91a3d8;
let mut t_163: Tstrata_verification_lean_diff_Op;
let mut x_164: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
if ((((t_136) >= (t_137)) as u8)) != 0 {
break 'l_L_138;
} else {
}
t_135 = t_132[__nm_ix(t_136)].clone();
t_139 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_134.f_0, 3u64);
t_140 = Big::S(0i64);
t_141 = __nm_blt(t_140, t_135);
if (t_141) != 0 {
r_158 = k_strata_verification_lean_diff_with_query_63b756a5_l_0_o7(r_127.clone(), t_139.clone());
} else {
r_158 = k_strata_verification_lean_diff_with_query_63b756a5_l_0_o8(r_127.clone(), t_139.clone());
}
x_159 = r_158;
t_160 = k_strata_verification_lean_diff_with_query_63b756a5_kf252dddc();
t_161 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C20(r_127.f_0.clone(), x_159)) };
t_162 = k_strata_verification_lean_diff_with_query_63b756a5_k44b07a33();
t_163 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_160, f_2: 1u64, f_3: t_161, f_4: t_162 };
x_164 = { let mut __t = t_134.f_1; let __v = t_163; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_134 = Tstd_Tuple2_47d8a419 { f_0: t_139.f_1, f_1: x_164 };
t_136 = (t_136).wrapping_add(1u64);
}
t_165 = k_strata_verification_lean_diff_with_query_63b756a5_kf252dddc();
t_166 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C31(r_127.f_0)) };
t_167 = k_strata_verification_lean_diff_with_query_63b756a5_k44b07a33();
t_168 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_165, f_2: 1u64, f_3: t_166, f_4: t_167 };
x_169 = { let mut __t = t_134.f_1; let __v = t_168; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
x_170 = __nm_bofu((((a0.len() as u64)) as u128));
t_171 = Big::S(2i64);
if (__nm_beq(t_171.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.verification.lean_diff.with_query_changes", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_172 = __nm_bediv(x_170, t_171);
t_173 = Big::S(1i64);
t_174 = __nm_badd(x_172.clone(), t_173);
if (((__nm_blt(t_174.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_174.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_query_changes", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_175 = ((__nm_btos(t_174)) as u64);
t_176 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_134.f_0, t_175);
t_177 = __nm_bofu(((t_176.f_0) as u128));
x_178 = __nm_badd(x_172, t_177);
t_179 = Big::S(0i64);
t_180 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_179.clone(), Big::S(0i64))) | (((__nm_blt(x_178.clone(), Big::S(0i64))) | (((__nm_blt(t_180.clone(), t_179.clone())) | (__nm_blt(__nm_bsub(t_180.clone(), t_179.clone()), x_178.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.with_query_changes", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_181 = __nm_arr_slice("strata.verification.lean_diff.with_query_changes", a0.clone(), ((__nm_btos(t_179)) as u64), ((__nm_btos(x_178.clone())) as u64));
t_182 = k_std_array_concat_f8f7cdcc_u(t_181, x_169);
t_183 = __nm_bofu((((a0.len() as u64)) as u128));
t_184 = __nm_bsub(t_183, x_178.clone());
t_185 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(x_178.clone(), Big::S(0i64))) | (((__nm_blt(t_184.clone(), Big::S(0i64))) | (((__nm_blt(t_185.clone(), x_178.clone())) | (__nm_blt(__nm_bsub(t_185.clone(), x_178.clone()), t_184.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.with_query_changes", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_186 = __nm_arr_slice("strata.verification.lean_diff.with_query_changes", a0, ((__nm_btos(x_178)) as u64), ((__nm_btos(t_184)) as u64));
r_187 = k_std_array_concat_f8f7cdcc_u(t_182, t_186);
return r_187;
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_l_0_o1(mut r_15: Tstd_Tuple2_5718d8bf, mut r_91: Tstd_Tuple2_47d8a419, mut t_47: Tstd_Tuple2_6bb4b856) -> Tstd_Tuple3_544b0e92 {
let mut t_114: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_115: u8;
let mut r_126: Tstd_Tuple3_544b0e92;
let mut r_127: Tstd_Tuple3_544b0e92;
t_114 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_verification_lean_diff_with_query_63b756a5_l_112(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_115 = k_std_array_any_2cbde623_u(t_114, r_15.f_0);
if (t_115) != 0 {
let mut t_116: Tstd_Tuple2_6bb4b856;
let mut t_117: Arc<String>;
let mut t_118: Arc<String>;
let mut t_119: Arc<String>;
let mut t_120: Arc<String>;
let mut t_121: Arc<String>;
let mut t_122: Arc<String>;
t_116 = k_strata_verification_lean_diff_word_3de29cea(r_91.f_0);
t_117 = k_strata_verification_lean_diff_with_query_63b756a5_k4caf8ebb();
t_118 = k_strata_verification_lean_diff_with_query_63b756a5_kbb7e6b42();
t_119 = __nm_cat(t_118, &*{t_47.f_0});
t_120 = k_strata_verification_lean_diff_with_query_63b756a5_k4f2f9a1c();
t_121 = __nm_cat(t_119, &*{t_120});
t_122 = __nm_cat(t_121, &*{t_116.f_0});
r_126 = Tstd_Tuple3_544b0e92 { f_0: t_117, f_1: t_122, f_2: t_116.f_1 };
} else {
let mut t_123: Arc<String>;
let mut t_124: Arc<String>;
let mut t_125: Arc<String>;
t_123 = k_strata_verification_lean_diff_with_query_63b756a5_k753cbf4a();
t_124 = k_strata_verification_lean_diff_with_query_63b756a5_kbb7e6b42();
t_125 = __nm_cat(t_124, &*{t_47.f_0});
r_126 = Tstd_Tuple3_544b0e92 { f_0: t_123, f_1: t_125, f_2: r_91.f_0 };
}
r_127 = r_126;
return r_127;
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_l_0_o2(mut t_7: Tstd_Tuple2_7557765a) -> Tstd_Tuple2_5718d8bf {
let mut t_11: Arc<Vec<Arc<String>>>;
let mut t_12: Tstd_Tuple2_6bb4b856;
let mut t_13: Arc<Vec<Arc<String>>>;
let mut t_14: Arc<Vec<Arc<String>>>;
let mut r_15: Tstd_Tuple2_5718d8bf;
t_11 = k_strata_verification_lean_diff_PAIR_QUERI_5b8554fc(0u8);
t_12 = k_strata_verification_lean_diff_Lcg_pick_01f2e795_u(t_7.f_1, t_11);
t_13 = k_strata_verification_lean_diff_with_query_63b756a5_k258f3992();
t_14 = { let mut __t = t_13; let __v = t_12.f_0; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
r_15 = Tstd_Tuple2_5718d8bf { f_0: t_14, f_1: t_12.f_1 };
return r_15;
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_l_0_o3(mut r_15: Tstd_Tuple2_5718d8bf) -> Arc<String> {
let mut t_35: Big;
let mut t_36: Big;
let mut r_38: Arc<String>;
t_35 = Big::S(0i64);
t_36 = __nm_bofu((((r_15.f_0.len() as u64)) as u128));
if (((__nm_blt(t_35.clone(), Big::S(0i64))) | (__nm_ble(t_36, t_35.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_query_changes", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_38 = {r_15.f_0}[__nm_ix(((__nm_btos(t_35)) as u64))].clone();
return r_38;
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_l_0_o4(mut t_59: Tstd_Tuple2_7557765a) -> Tstd_Tuple2_6bb4b856 {
let mut t_62: Tstd_Tuple2_7557765a;
let mut t_63: Arc<String>;
let mut t_64: Big;
let mut t_65: Arc<String>;
let mut t_66: Arc<String>;
let mut r_67: Tstd_Tuple2_6bb4b856;
t_62 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_59.f_1, 8u64);
t_63 = k_strata_verification_lean_diff_with_query_63b756a5_k629ea8d2();
t_64 = __nm_bofu(((t_62.f_0) as u128));
t_65 = __nm_bdec(t_64);
t_66 = __nm_cat(t_63, &*{t_65});
r_67 = Tstd_Tuple2_6bb4b856 { f_0: t_66, f_1: t_62.f_1 };
return r_67;
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_l_0_o5(mut t_80: Tstd_Tuple2_7557765a, mut t_54: Tstd_Tuple2_47d8a419) -> Tstd_Tuple2_47d8a419 {
let mut t_82: Tstd_Tuple2_7557765a;
let mut t_83: Tstrata_verification_lean_diff_Caller;
let mut t_84: u64;
let mut t_85: Tstd_Option_dc91a3d8;
let mut t_86: Arc<Vec<Tstd_Tuple2_c305c835>>;
let mut t_87: Tstrata_verification_lean_diff_OpKind;
let mut t_88: Tstd_Option_dc91a3d8;
let mut t_89: Tstrata_verification_lean_diff_Op;
let mut x_90: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut r_91: Tstd_Tuple2_47d8a419;
t_82 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_80.f_1, 8u64);
t_83 = k_strata_verification_lean_diff_with_query_63b756a5_kf252dddc();
t_84 = (1u64).wrapping_add(t_82.f_0);
t_85 = k_strata_verification_lean_diff_with_query_63b756a5_k44b07a33();
t_86 = k_strata_verification_lean_diff_with_query_63b756a5_k267f8a2d();
t_87 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C2(t_84, t_85, t_86)) };
t_88 = k_strata_verification_lean_diff_with_query_63b756a5_k44b07a33();
t_89 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_83, f_2: 1u64, f_3: t_87, f_4: t_88 };
x_90 = { let mut __t = t_54.f_1; let __v = t_89; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
r_91 = Tstd_Tuple2_47d8a419 { f_0: t_82.f_1, f_1: x_90 };
return r_91;
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_l_0_o6(mut t_47: Tstd_Tuple2_6bb4b856, mut r_91: Tstd_Tuple2_47d8a419) -> Tstd_Tuple3_544b0e92 {
let mut t_109: Arc<String>;
let mut t_110: Arc<String>;
let mut t_111: Arc<String>;
let mut r_127: Tstd_Tuple3_544b0e92;
t_109 = k_strata_verification_lean_diff_with_query_63b756a5_k7ddf49d2();
t_110 = k_strata_verification_lean_diff_with_query_63b756a5_k8527fae0();
t_111 = __nm_cat(t_110, &*{t_47.f_0});
r_127 = Tstd_Tuple3_544b0e92 { f_0: t_109, f_1: t_111, f_2: r_91.f_0 };
return r_127;
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_l_0_o7(mut r_127: Tstd_Tuple3_544b0e92, mut t_139: Tstd_Tuple2_7557765a) -> Arc<Vec<Arc<String>>> {
let mut t_142: Arc<Vec<Arc<String>>>;
let mut t_143: Arc<Vec<Arc<String>>>;
let mut t_144: Arc<String>;
let mut t_145: u64;
let mut t_146: Big;
let mut t_147: Arc<String>;
let mut t_148: Arc<String>;
let mut t_149: Arc<Vec<Arc<String>>>;
let mut t_150: Arc<String>;
let mut r_158: Arc<Vec<Arc<String>>>;
t_142 = k_strata_verification_lean_diff_with_query_63b756a5_k258f3992();
t_143 = { let mut __t = t_142; let __v = r_127.f_1; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_144 = k_strata_verification_lean_diff_with_query_63b756a5_kd4fb1501();
t_145 = (1u64).wrapping_add(t_139.f_0);
t_146 = __nm_bofu(((t_145) as u128));
t_147 = __nm_bdec(t_146);
t_148 = __nm_cat(t_144, &*{t_147});
t_149 = { let mut __t = t_143; let __v = t_148; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_150 = k_strata_verification_lean_diff_with_query_63b756a5_k7989fe46();
r_158 = { let mut __t = t_149; let __v = t_150; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
return r_158;
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_l_0_o8(mut r_127: Tstd_Tuple3_544b0e92, mut t_139: Tstd_Tuple2_7557765a) -> Arc<Vec<Arc<String>>> {
let mut t_151: Arc<Vec<Arc<String>>>;
let mut t_152: Arc<Vec<Arc<String>>>;
let mut t_153: Arc<String>;
let mut t_154: u64;
let mut t_155: Big;
let mut t_156: Arc<String>;
let mut t_157: Arc<String>;
let mut r_158: Arc<Vec<Arc<String>>>;
t_151 = k_strata_verification_lean_diff_with_query_63b756a5_k258f3992();
t_152 = { let mut __t = t_151; let __v = r_127.f_1; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_153 = k_strata_verification_lean_diff_with_query_63b756a5_kd4fb1501();
t_154 = (1u64).wrapping_add(t_139.f_0);
t_155 = __nm_bofu(((t_154) as u128));
t_156 = __nm_bdec(t_155);
t_157 = __nm_cat(t_153, &*{t_156});
r_158 = { let mut __t = t_152; let __v = t_157; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
return r_158;
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_l_105(mut a0: Arc<String>) -> u8 {
let mut t_106: Arc<String>;
t_106 = k_strata_verification_lean_diff_with_query_63b756a5_k7ddf49d2();
return __nm_seq(&*{a0}, &*{t_106});
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_l_112(mut a0: Arc<String>) -> u8 {
let mut t_113: Arc<String>;
t_113 = k_strata_verification_lean_diff_with_query_63b756a5_k4caf8ebb();
return __nm_seq(&*{a0}, &*{t_113});
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_l_19(mut a0: Arc<String>) -> Arc<String> {
let mut t_20: Arc<String>;
t_20 = k_strata_verification_lean_diff_with_query_63b756a5_k1fa6cae2();
return __nm_cat(t_20, &*{a0});
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_l_94(mut a0: Arc<String>) -> Arc<String> {
let mut t_95: Arc<String>;
t_95 = k_strata_verification_lean_diff_with_query_63b756a5_kf443fa12();
return __nm_cat(t_95, &*{a0});
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u(mut a0: u64, mut a1: Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>> {
let mut t_0: u64;
let mut x_1: Tstrata_verification_lean_diff_Lcg;
let mut t_2: Tstd_Tuple2_7557765a;
let mut t_3: u8;
let mut t_4: u8;
let mut r_185: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
t_0 = ((a0) ^ (8175552240897975398u64));
x_1 = Tstrata_verification_lean_diff_Lcg { f_0: t_0 };
t_2 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(x_1, 3u64);
t_3 = (((t_2.f_0.clone()) == (0u64)) as u8);
t_4 = ((t_3) ^ (1u8));
if (t_4) != 0 {
r_185 = a1;
} else {
r_185 = k_strata_verification_lean_diff_with_query_63b756a5_u_o0(t_2, a1);
}
return r_185;
}

fn k_strata_verification_lean_diff_with_query_63b756a5_u_k00d73c7c__nm_init() -> Arc<String> {
return Arc::new(String::from("name=s:"));
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_k00d73c7c() -> Arc<String> { __nm_konst(12576815425826188023u64, "k_strata_verification_lean_diff_with_query_63b756a5_u_k00d73c7c", k_strata_verification_lean_diff_with_query_63b756a5_u_k00d73c7c__nm_init) }

fn k_strata_verification_lean_diff_with_query_63b756a5_u_k0a5af84f__nm_init() -> Arc<String> {
return Arc::new(String::from("q_in_pair"));
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_k0a5af84f() -> Arc<String> { __nm_konst(3292682720337380196u64, "k_strata_verification_lean_diff_with_query_63b756a5_u_k0a5af84f", k_strata_verification_lean_diff_with_query_63b756a5_u_k0a5af84f__nm_init) }

fn k_strata_verification_lean_diff_with_query_63b756a5_u_k1300a399__nm_init() -> Arc<String> {
return Arc::new(String::from("remove-query "));
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_k1300a399() -> Arc<String> { __nm_konst(15493836815176942515u64, "k_strata_verification_lean_diff_with_query_63b756a5_u_k1300a399", k_strata_verification_lean_diff_with_query_63b756a5_u_k1300a399__nm_init) }

fn k_strata_verification_lean_diff_with_query_63b756a5_u_k1536e0eb__nm_init() -> Arc<String> {
return Arc::new(String::from("s:"));
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_k1536e0eb() -> Arc<String> { __nm_konst(6129115404092389531u64, "k_strata_verification_lean_diff_with_query_63b756a5_u_k1536e0eb", k_strata_verification_lean_diff_with_query_63b756a5_u_k1536e0eb__nm_init) }

fn k_strata_verification_lean_diff_with_query_63b756a5_u_k1c8705c3__nm_init() -> Arc<String> {
return Arc::new(String::from("names=l:s:"));
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_k1c8705c3() -> Arc<String> { __nm_konst(13020505900734830526u64, "k_strata_verification_lean_diff_with_query_63b756a5_u_k1c8705c3", k_strata_verification_lean_diff_with_query_63b756a5_u_k1c8705c3__nm_init) }

fn k_strata_verification_lean_diff_with_query_63b756a5_u_k2f139073__nm_init() -> Arc<String> {
return Arc::new(String::from("q_pair"));
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_k2f139073() -> Arc<String> { __nm_konst(160826499786868561u64, "k_strata_verification_lean_diff_with_query_63b756a5_u_k2f139073", k_strata_verification_lean_diff_with_query_63b756a5_u_k2f139073__nm_init) }

fn k_strata_verification_lean_diff_with_query_63b756a5_u_k4db7fda8__nm_init() -> Arc<String> {
return Arc::new(String::from(",s:"));
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_k4db7fda8() -> Arc<String> { __nm_konst(9047306888357288981u64, "k_strata_verification_lean_diff_with_query_63b756a5_u_k4db7fda8", k_strata_verification_lean_diff_with_query_63b756a5_u_k4db7fda8__nm_init) }

fn k_strata_verification_lean_diff_with_query_63b756a5_u_k5ade8e93__nm_init() -> Arc<Vec<Tstrata_verification_lean_diff_Op>> {
return Arc::new(Vec::<Tstrata_verification_lean_diff_Op>::new());
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_k5ade8e93() -> Arc<Vec<Tstrata_verification_lean_diff_Op>> { __nm_konst(15296291982966095750u64, "k_strata_verification_lean_diff_with_query_63b756a5_u_k5ade8e93", k_strata_verification_lean_diff_with_query_63b756a5_u_k5ade8e93__nm_init) }

fn k_strata_verification_lean_diff_with_query_63b756a5_u_k6244d487__nm_init() -> Arc<String> {
return Arc::new(String::from("n"));
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_k6244d487() -> Arc<String> { __nm_konst(15112862502206639635u64, "k_strata_verification_lean_diff_with_query_63b756a5_u_k6244d487", k_strata_verification_lean_diff_with_query_63b756a5_u_k6244d487__nm_init) }

fn k_strata_verification_lean_diff_with_query_63b756a5_u_k6d396a67__nm_init() -> Arc<String> {
return Arc::new(String::from("cursor=next"));
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_k6d396a67() -> Arc<String> { __nm_konst(2128893856003287975u64, "k_strata_verification_lean_diff_with_query_63b756a5_u_k6d396a67", k_strata_verification_lean_diff_with_query_63b756a5_u_k6d396a67__nm_init) }

fn k_strata_verification_lean_diff_with_query_63b756a5_u_k6dc83f9f__nm_init() -> Tstd_Option_dc91a3d8 {
return Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_k6dc83f9f() -> Tstd_Option_dc91a3d8 { __nm_konst(7807737336034205909u64, "k_strata_verification_lean_diff_with_query_63b756a5_u_k6dc83f9f", k_strata_verification_lean_diff_with_query_63b756a5_u_k6dc83f9f__nm_init) }

fn k_strata_verification_lean_diff_with_query_63b756a5_u_k79e6058b__nm_init() -> Tstrata_verification_lean_diff_Caller {
return Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(100u64)) };
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_k79e6058b() -> Tstrata_verification_lean_diff_Caller { __nm_konst(10062596485275549315u64, "k_strata_verification_lean_diff_with_query_63b756a5_u_k79e6058b", k_strata_verification_lean_diff_with_query_63b756a5_u_k79e6058b__nm_init) }

fn k_strata_verification_lean_diff_with_query_63b756a5_u_k911bd5cf__nm_init() -> Arc<Vec<Tstd_Tuple2_c305c835>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_c305c835>>;
let mut t_1: Tstd_Tuple2_c305c835;
t_0 = Arc::new(Vec::<Tstd_Tuple2_c305c835>::new());
t_1 = Tstd_Tuple2_c305c835 { f_0: 2u64, f_1: Arc::new(String::from("i:3")) };
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_k911bd5cf() -> Arc<Vec<Tstd_Tuple2_c305c835>> { __nm_konst(10703453754198988815u64, "k_strata_verification_lean_diff_with_query_63b756a5_u_k911bd5cf", k_strata_verification_lean_diff_with_query_63b756a5_u_k911bd5cf__nm_init) }

fn k_strata_verification_lean_diff_with_query_63b756a5_u_k98d5a32f__nm_init() -> Arc<String> {
return Arc::new(String::from("page="));
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_k98d5a32f() -> Arc<String> { __nm_konst(5985069917759529897u64, "k_strata_verification_lean_diff_with_query_63b756a5_u_k98d5a32f", k_strata_verification_lean_diff_with_query_63b756a5_u_k98d5a32f__nm_init) }

fn k_strata_verification_lean_diff_with_query_63b756a5_u_ka1a205c1__nm_init() -> Arc<String> {
return Arc::new(String::from("i:"));
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_ka1a205c1() -> Arc<String> { __nm_konst(9554189274387761401u64, "k_strata_verification_lean_diff_with_query_63b756a5_u_ka1a205c1", k_strata_verification_lean_diff_with_query_63b756a5_u_ka1a205c1__nm_init) }

fn k_strata_verification_lean_diff_with_query_63b756a5_u_ka1cdc121__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_ka1cdc121() -> Arc<Vec<Arc<String>>> { __nm_konst(16838389814335635354u64, "k_strata_verification_lean_diff_with_query_63b756a5_u_ka1cdc121", k_strata_verification_lean_diff_with_query_63b756a5_u_ka1cdc121__nm_init) }

fn k_strata_verification_lean_diff_with_query_63b756a5_u_kc5ffb5a9__nm_init() -> Arc<String> {
return Arc::new(String::from("define-query "));
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_kc5ffb5a9() -> Arc<String> { __nm_konst(8145759002245546596u64, "k_strata_verification_lean_diff_with_query_63b756a5_u_kc5ffb5a9", k_strata_verification_lean_diff_with_query_63b756a5_u_kc5ffb5a9__nm_init) }

fn k_strata_verification_lean_diff_with_query_63b756a5_u_kca5d4a28__nm_init() -> Arc<Vec<Tstd_Tuple2_c305c835>> {
return Arc::new(Vec::<Tstd_Tuple2_c305c835>::new());
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_kca5d4a28() -> Arc<Vec<Tstd_Tuple2_c305c835>> { __nm_konst(10940920597766140893u64, "k_strata_verification_lean_diff_with_query_63b756a5_u_kca5d4a28", k_strata_verification_lean_diff_with_query_63b756a5_u_kca5d4a28__nm_init) }

fn k_strata_verification_lean_diff_with_query_63b756a5_u_kd81026da__nm_init() -> Arc<String> {
return Arc::new(String::from("q_in_pair_desc"));
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_kd81026da() -> Arc<String> { __nm_konst(13250242560171897028u64, "k_strata_verification_lean_diff_with_query_63b756a5_u_kd81026da", k_strata_verification_lean_diff_with_query_63b756a5_u_kd81026da__nm_init) }

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_l_103(mut a0: Arc<String>) -> u8 {
let mut t_104: Arc<String>;
t_104 = k_strata_verification_lean_diff_with_query_63b756a5_u_k2f139073();
return __nm_seq(&*{a0}, &*{t_104});
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_l_110(mut a0: Arc<String>) -> u8 {
let mut t_111: Arc<String>;
t_111 = k_strata_verification_lean_diff_with_query_63b756a5_u_k0a5af84f();
return __nm_seq(&*{a0}, &*{t_111});
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_l_17(mut a0: Arc<String>) -> Arc<String> {
let mut t_18: Arc<String>;
t_18 = k_strata_verification_lean_diff_with_query_63b756a5_u_k1300a399();
return __nm_cat(t_18, &*{a0});
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_l_92(mut a0: Arc<String>) -> Arc<String> {
let mut t_93: Arc<String>;
t_93 = k_strata_verification_lean_diff_with_query_63b756a5_u_kc5ffb5a9();
return __nm_cat(t_93, &*{a0});
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_o0(mut t_2: Tstd_Tuple2_7557765a, mut a1: Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>> {
let mut t_5: Tstd_Tuple2_7557765a;
let mut t_6: u8;
let mut t_7: u8;
let mut r_13: Tstd_Tuple2_5718d8bf;
let mut x_14: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_15: Tstrata_verification_lean_diff_Caller;
let mut t_16: Tstd_Option_dc91a3d8;
let mut t_19: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_20: Arc<Vec<Arc<String>>>;
let mut t_21: u64;
let mut t_22: u64;
let mut t_24: Tstrata_verification_lean_diff_OpKind;
let mut t_25: Tstd_Option_dc91a3d8;
let mut t_26: Tstrata_verification_lean_diff_Op;
let mut x_27: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_28: Tstd_Tuple2_6bb4b856;
let mut t_29: Tstrata_verification_lean_diff_Caller;
let mut t_30: Big;
let mut t_31: Big;
let mut t_32: u8;
let mut r_36: Arc<String>;
let mut t_37: Arc<Vec<Arc<String>>>;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Arc<Vec<Arc<String>>>;
let mut t_41: Tstrata_verification_lean_diff_OpKind;
let mut t_42: Tstd_Option_dc91a3d8;
let mut t_43: Tstrata_verification_lean_diff_Op;
let mut x_44: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_45: Tstd_Tuple2_6bb4b856;
let mut t_46: Tstd_Tuple2_7557765a;
let mut t_47: Big;
let mut t_48: u64;
let mut t_49: Big;
let mut t_50: Arc<Vec<Big>>;
let mut t_51: Tstd_Tuple2_47d8a419;
let mut t_52: Tstd_Tuple2_47d8a419;
let mut t_54: u64;
let mut t_55: u64;
let mut t_78: Tstd_Tuple2_7557765a;
let mut t_79: u8;
let mut r_89: Tstd_Tuple2_47d8a419;
let mut t_90: Tstrata_verification_lean_diff_Caller;
let mut t_91: Tstd_Option_dc91a3d8;
let mut t_94: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_95: Arc<Vec<Arc<String>>>;
let mut t_96: u64;
let mut t_97: u64;
let mut t_99: Tstrata_verification_lean_diff_OpKind;
let mut t_100: Tstd_Option_dc91a3d8;
let mut t_101: Tstrata_verification_lean_diff_Op;
let mut x_102: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_105: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_106: u8;
let mut r_125: Tstd_Tuple3_544b0e92;
let mut t_126: Tstd_Tuple2_7557765a;
let mut t_127: Big;
let mut t_128: u64;
let mut t_129: Big;
let mut t_130: Arc<Vec<Big>>;
let mut t_131: Tstd_Tuple2_47d8a419;
let mut t_132: Tstd_Tuple2_47d8a419;
let mut t_134: u64;
let mut t_135: u64;
let mut t_163: Tstrata_verification_lean_diff_Caller;
let mut t_164: Tstrata_verification_lean_diff_OpKind;
let mut t_165: Tstd_Option_dc91a3d8;
let mut t_166: Tstrata_verification_lean_diff_Op;
let mut x_167: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut x_168: Big;
let mut t_169: Big;
let mut x_170: Big;
let mut t_171: Big;
let mut t_172: Big;
let mut t_173: u64;
let mut t_174: Tstd_Tuple2_7557765a;
let mut t_175: Big;
let mut x_176: Big;
let mut t_177: Big;
let mut t_178: Big;
let mut t_179: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_180: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_181: Big;
let mut t_182: Big;
let mut t_183: Big;
let mut t_184: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut r_185: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
t_5 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_2.f_1, 3u64);
t_6 = (((t_5.f_0.clone()) == (0u64)) as u8);
t_7 = ((t_6) ^ (1u8));
if (t_7) != 0 {
let mut t_8: Arc<Vec<Arc<String>>>;
t_8 = k_strata_verification_lean_diff_PAIR_QUERI_5b8554fc(0u8);
r_13 = Tstd_Tuple2_5718d8bf { f_0: t_8, f_1: t_5.f_1 };
} else {
r_13 = k_strata_verification_lean_diff_with_query_63b756a5_u_o2(t_5);
}
x_14 = k_strata_verification_lean_diff_with_query_63b756a5_u_k5ade8e93();
t_15 = k_strata_verification_lean_diff_with_query_63b756a5_u_k79e6058b();
t_16 = k_strata_verification_lean_diff_with_query_63b756a5_u_k6dc83f9f();
t_19 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_verification_lean_diff_with_query_63b756a5_u_l_17(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_20 = Arc::new(Vec::<Arc<String>>::new());
t_21 = 0u64;
t_22 = (r_13.f_0.len() as u64);
'l_L_23: loop {
__nm_tick("strata.verification.lean_diff.with_query_changes");
if ((((t_21) >= (t_22)) as u8)) != 0 {
break 'l_L_23;
} else {
}
{ let __v = (&*(t_19.clone()))(r_13.f_0[__nm_ix(t_21)].clone()); __nm_push("strata.verification.lean_diff.with_query_changes", &mut t_20, __v); }
t_21 = (t_21).wrapping_add(1u64);
}
t_24 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C18(t_16, 1u8, t_20)) };
t_25 = k_strata_verification_lean_diff_with_query_63b756a5_u_k6dc83f9f();
t_26 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_15, f_2: 1u64, f_3: t_24, f_4: t_25 };
x_27 = { let mut __t = x_14; let __v = t_26; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_28 = k_strata_verification_lean_diff_word_3de29cea(r_13.f_1.clone());
t_29 = k_strata_verification_lean_diff_with_query_63b756a5_u_k79e6058b();
t_30 = Big::S(0i64);
t_31 = __nm_bofu((((r_13.f_0.len() as u64)) as u128));
t_32 = __nm_blt(t_30, t_31);
if (t_32) != 0 {
r_36 = k_strata_verification_lean_diff_with_query_63b756a5_u_o3(r_13.clone());
} else {
let mut r_35: Arc<String>;
__nm_fail("strata.verification.lean_diff.with_query_changes", &*{Arc::new(String::from("index out of bounds"))});
r_36 = r_35;
}
t_37 = k_strata_verification_lean_diff_with_query_63b756a5_u_ka1cdc121();
t_38 = k_strata_verification_lean_diff_with_query_63b756a5_u_k00d73c7c();
t_39 = __nm_cat(t_38, &*{t_28.f_0});
t_40 = { let mut __t = t_37; let __v = t_39; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_41 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C20(r_36, t_40)) };
t_42 = k_strata_verification_lean_diff_with_query_63b756a5_u_k6dc83f9f();
t_43 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_29, f_2: 1u64, f_3: t_41, f_4: t_42 };
x_44 = { let mut __t = x_27; let __v = t_43; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_45 = k_strata_verification_lean_diff_word_3de29cea(t_28.f_1);
t_46 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_45.f_1.clone(), 4u64);
t_47 = Big::S(0i64);
t_48 = (1u64).wrapping_add(t_46.f_0);
t_49 = __nm_bofu(((t_48) as u128));
t_50 = k_std_array_range_b5e8a0dd_u(t_47, t_49);
t_51 = Tstd_Tuple2_47d8a419 { f_0: t_46.f_1, f_1: x_44 };
t_52 = t_51;
t_54 = 0u64;
t_55 = (t_50.len() as u64);
'l_L_56: loop {
__nm_tick("strata.verification.lean_diff.with_query_changes");
let mut t_53: Big;
let mut t_57: Tstd_Tuple2_7557765a;
let mut t_58: u8;
let mut r_65: Tstd_Tuple2_6bb4b856;
let mut t_66: Tstrata_verification_lean_diff_Caller;
let mut t_67: Arc<Vec<Tstd_Tuple2_c305c835>>;
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
let mut t_70: Tstd_Tuple2_c305c835;
let mut t_71: Arc<Vec<Tstd_Tuple2_c305c835>>;
let mut t_72: Tstd_Tuple2_c305c835;
let mut t_73: Arc<Vec<Tstd_Tuple2_c305c835>>;
let mut t_74: Tstrata_verification_lean_diff_OpKind;
let mut t_75: Tstd_Option_dc91a3d8;
let mut t_76: Tstrata_verification_lean_diff_Op;
let mut x_77: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
if ((((t_54) >= (t_55)) as u8)) != 0 {
break 'l_L_56;
} else {
}
t_53 = t_50[__nm_ix(t_54)].clone();
t_57 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_52.f_0, 5u64);
t_58 = (((t_57.f_0.clone()) == (0u64)) as u8);
if (t_58) != 0 {
let mut t_59: Arc<String>;
t_59 = k_strata_verification_lean_diff_with_query_63b756a5_u_k6244d487();
r_65 = Tstd_Tuple2_6bb4b856 { f_0: t_59, f_1: t_57.f_1 };
} else {
r_65 = k_strata_verification_lean_diff_with_query_63b756a5_u_o4(t_57);
}
t_66 = k_strata_verification_lean_diff_with_query_63b756a5_u_k79e6058b();
t_67 = k_strata_verification_lean_diff_with_query_63b756a5_u_kca5d4a28();
t_68 = k_strata_verification_lean_diff_with_query_63b756a5_u_k1536e0eb();
t_69 = __nm_cat(t_68, &*{t_45.f_0.clone()});
t_70 = Tstd_Tuple2_c305c835 { f_0: 1u64, f_1: t_69 };
t_71 = { let mut __t = t_67; let __v = t_70; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_72 = Tstd_Tuple2_c305c835 { f_0: 2u64, f_1: r_65.f_0 };
t_73 = { let mut __t = t_71; let __v = t_72; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_74 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C0(t_73)) };
t_75 = k_strata_verification_lean_diff_with_query_63b756a5_u_k6dc83f9f();
t_76 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_66, f_2: 1u64, f_3: t_74, f_4: t_75 };
x_77 = { let mut __t = t_52.f_1; let __v = t_76; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_52 = Tstd_Tuple2_47d8a419 { f_0: r_65.f_1, f_1: x_77 };
t_54 = (t_54).wrapping_add(1u64);
}
t_78 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_52.f_0.clone(), 2u64);
t_79 = (((t_78.f_0.clone()) == (0u64)) as u8);
if (t_79) != 0 {
r_89 = k_strata_verification_lean_diff_with_query_63b756a5_u_o5(t_78, t_52);
} else {
r_89 = Tstd_Tuple2_47d8a419 { f_0: t_78.f_1, f_1: t_52.f_1 };
}
t_90 = k_strata_verification_lean_diff_with_query_63b756a5_u_k79e6058b();
t_91 = k_strata_verification_lean_diff_with_query_63b756a5_u_k6dc83f9f();
t_94 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_verification_lean_diff_with_query_63b756a5_u_l_92(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_95 = Arc::new(Vec::<Arc<String>>::new());
t_96 = 0u64;
t_97 = (r_13.f_0.len() as u64);
'l_L_98: loop {
__nm_tick("strata.verification.lean_diff.with_query_changes");
if ((((t_96) >= (t_97)) as u8)) != 0 {
break 'l_L_98;
} else {
}
{ let __v = (&*(t_94.clone()))(r_13.f_0[__nm_ix(t_96)].clone()); __nm_push("strata.verification.lean_diff.with_query_changes", &mut t_95, __v); }
t_96 = (t_96).wrapping_add(1u64);
}
t_99 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C18(t_91, 1u8, t_95)) };
t_100 = k_strata_verification_lean_diff_with_query_63b756a5_u_k6dc83f9f();
t_101 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_90, f_2: 1u64, f_3: t_99, f_4: t_100 };
x_102 = { let mut __t = r_89.f_1.clone(); let __v = t_101; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_105 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_verification_lean_diff_with_query_63b756a5_u_l_103(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_106 = k_std_array_any_2cbde623_u(t_105, r_13.f_0.clone());
if (t_106) != 0 {
r_125 = k_strata_verification_lean_diff_with_query_63b756a5_u_o6(t_45, r_89);
} else {
r_125 = k_strata_verification_lean_diff_with_query_63b756a5_u_o1(r_13, r_89, t_45);
}
t_126 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(r_125.f_2.clone(), 3u64);
t_127 = Big::S(0i64);
t_128 = (2u64).wrapping_add(t_126.f_0);
t_129 = __nm_bofu(((t_128) as u128));
t_130 = k_std_array_range_b5e8a0dd_u(t_127, t_129);
t_131 = Tstd_Tuple2_47d8a419 { f_0: t_126.f_1, f_1: x_102 };
t_132 = t_131;
t_134 = 0u64;
t_135 = (t_130.len() as u64);
'l_L_136: loop {
__nm_tick("strata.verification.lean_diff.with_query_changes");
let mut t_133: Big;
let mut t_137: Tstd_Tuple2_7557765a;
let mut t_138: Big;
let mut t_139: u8;
let mut r_156: Arc<Vec<Arc<String>>>;
let mut x_157: Arc<Vec<Arc<String>>>;
let mut t_158: Tstrata_verification_lean_diff_Caller;
let mut t_159: Tstrata_verification_lean_diff_OpKind;
let mut t_160: Tstd_Option_dc91a3d8;
let mut t_161: Tstrata_verification_lean_diff_Op;
let mut x_162: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
if ((((t_134) >= (t_135)) as u8)) != 0 {
break 'l_L_136;
} else {
}
t_133 = t_130[__nm_ix(t_134)].clone();
t_137 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_132.f_0, 3u64);
t_138 = Big::S(0i64);
t_139 = __nm_blt(t_138, t_133);
if (t_139) != 0 {
r_156 = k_strata_verification_lean_diff_with_query_63b756a5_u_o7(r_125.clone(), t_137.clone());
} else {
r_156 = k_strata_verification_lean_diff_with_query_63b756a5_u_o8(r_125.clone(), t_137.clone());
}
x_157 = r_156;
t_158 = k_strata_verification_lean_diff_with_query_63b756a5_u_k79e6058b();
t_159 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C20(r_125.f_0.clone(), x_157)) };
t_160 = k_strata_verification_lean_diff_with_query_63b756a5_u_k6dc83f9f();
t_161 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_158, f_2: 1u64, f_3: t_159, f_4: t_160 };
x_162 = { let mut __t = t_132.f_1; let __v = t_161; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_132 = Tstd_Tuple2_47d8a419 { f_0: t_137.f_1, f_1: x_162 };
t_134 = (t_134).wrapping_add(1u64);
}
t_163 = k_strata_verification_lean_diff_with_query_63b756a5_u_k79e6058b();
t_164 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C31(r_125.f_0)) };
t_165 = k_strata_verification_lean_diff_with_query_63b756a5_u_k6dc83f9f();
t_166 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_163, f_2: 1u64, f_3: t_164, f_4: t_165 };
x_167 = { let mut __t = t_132.f_1; let __v = t_166; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
x_168 = __nm_bofu((((a1.len() as u64)) as u128));
t_169 = Big::S(2i64);
if (__nm_beq(t_169.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.verification.lean_diff.with_query_changes", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_170 = __nm_bediv(x_168, t_169);
t_171 = Big::S(1i64);
t_172 = __nm_badd(x_170.clone(), t_171);
if (((__nm_blt(t_172.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_172.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_query_changes", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_173 = ((__nm_btos(t_172)) as u64);
t_174 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_132.f_0, t_173);
t_175 = __nm_bofu(((t_174.f_0) as u128));
x_176 = __nm_badd(x_170, t_175);
t_177 = Big::S(0i64);
t_178 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_177.clone(), Big::S(0i64))) | (((__nm_blt(x_176.clone(), Big::S(0i64))) | (((__nm_blt(t_178.clone(), t_177.clone())) | (__nm_blt(__nm_bsub(t_178.clone(), t_177.clone()), x_176.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.with_query_changes", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_179 = __nm_arr_slice("strata.verification.lean_diff.with_query_changes", a1.clone(), ((__nm_btos(t_177)) as u64), ((__nm_btos(x_176.clone())) as u64));
t_180 = k_std_array_concat_f8f7cdcc_u(t_179, x_167);
t_181 = __nm_bofu((((a1.len() as u64)) as u128));
t_182 = __nm_bsub(t_181, x_176.clone());
t_183 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(x_176.clone(), Big::S(0i64))) | (((__nm_blt(t_182.clone(), Big::S(0i64))) | (((__nm_blt(t_183.clone(), x_176.clone())) | (__nm_blt(__nm_bsub(t_183.clone(), x_176.clone()), t_182.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.with_query_changes", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_184 = __nm_arr_slice("strata.verification.lean_diff.with_query_changes", a1, ((__nm_btos(x_176)) as u64), ((__nm_btos(t_182)) as u64));
r_185 = k_std_array_concat_f8f7cdcc_u(t_180, t_184);
return r_185;
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_o1(mut r_13: Tstd_Tuple2_5718d8bf, mut r_89: Tstd_Tuple2_47d8a419, mut t_45: Tstd_Tuple2_6bb4b856) -> Tstd_Tuple3_544b0e92 {
let mut t_112: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_113: u8;
let mut r_124: Tstd_Tuple3_544b0e92;
let mut r_125: Tstd_Tuple3_544b0e92;
t_112 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_verification_lean_diff_with_query_63b756a5_u_l_110(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_113 = k_std_array_any_2cbde623_u(t_112, r_13.f_0);
if (t_113) != 0 {
let mut t_114: Tstd_Tuple2_6bb4b856;
let mut t_115: Arc<String>;
let mut t_116: Arc<String>;
let mut t_117: Arc<String>;
let mut t_118: Arc<String>;
let mut t_119: Arc<String>;
let mut t_120: Arc<String>;
t_114 = k_strata_verification_lean_diff_word_3de29cea(r_89.f_0);
t_115 = k_strata_verification_lean_diff_with_query_63b756a5_u_k0a5af84f();
t_116 = k_strata_verification_lean_diff_with_query_63b756a5_u_k1c8705c3();
t_117 = __nm_cat(t_116, &*{t_45.f_0});
t_118 = k_strata_verification_lean_diff_with_query_63b756a5_u_k4db7fda8();
t_119 = __nm_cat(t_117, &*{t_118});
t_120 = __nm_cat(t_119, &*{t_114.f_0});
r_124 = Tstd_Tuple3_544b0e92 { f_0: t_115, f_1: t_120, f_2: t_114.f_1 };
} else {
let mut t_121: Arc<String>;
let mut t_122: Arc<String>;
let mut t_123: Arc<String>;
t_121 = k_strata_verification_lean_diff_with_query_63b756a5_u_kd81026da();
t_122 = k_strata_verification_lean_diff_with_query_63b756a5_u_k1c8705c3();
t_123 = __nm_cat(t_122, &*{t_45.f_0});
r_124 = Tstd_Tuple3_544b0e92 { f_0: t_121, f_1: t_123, f_2: r_89.f_0 };
}
r_125 = r_124;
return r_125;
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_o2(mut t_5: Tstd_Tuple2_7557765a) -> Tstd_Tuple2_5718d8bf {
let mut t_9: Arc<Vec<Arc<String>>>;
let mut t_10: Tstd_Tuple2_6bb4b856;
let mut t_11: Arc<Vec<Arc<String>>>;
let mut t_12: Arc<Vec<Arc<String>>>;
let mut r_13: Tstd_Tuple2_5718d8bf;
t_9 = k_strata_verification_lean_diff_PAIR_QUERI_5b8554fc(0u8);
t_10 = k_strata_verification_lean_diff_Lcg_pick_01f2e795_u(t_5.f_1, t_9);
t_11 = k_strata_verification_lean_diff_with_query_63b756a5_u_ka1cdc121();
t_12 = { let mut __t = t_11; let __v = t_10.f_0; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
r_13 = Tstd_Tuple2_5718d8bf { f_0: t_12, f_1: t_10.f_1 };
return r_13;
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_o3(mut r_13: Tstd_Tuple2_5718d8bf) -> Arc<String> {
let mut t_33: Big;
let mut t_34: Big;
let mut r_36: Arc<String>;
t_33 = Big::S(0i64);
t_34 = __nm_bofu((((r_13.f_0.len() as u64)) as u128));
if (((__nm_blt(t_33.clone(), Big::S(0i64))) | (__nm_ble(t_34, t_33.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_query_changes", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_36 = {r_13.f_0}[__nm_ix(((__nm_btos(t_33)) as u64))].clone();
return r_36;
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_o4(mut t_57: Tstd_Tuple2_7557765a) -> Tstd_Tuple2_6bb4b856 {
let mut t_60: Tstd_Tuple2_7557765a;
let mut t_61: Arc<String>;
let mut t_62: Big;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut r_65: Tstd_Tuple2_6bb4b856;
t_60 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_57.f_1, 8u64);
t_61 = k_strata_verification_lean_diff_with_query_63b756a5_u_ka1a205c1();
t_62 = __nm_bofu(((t_60.f_0) as u128));
t_63 = __nm_bdec(t_62);
t_64 = __nm_cat(t_61, &*{t_63});
r_65 = Tstd_Tuple2_6bb4b856 { f_0: t_64, f_1: t_60.f_1 };
return r_65;
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_o5(mut t_78: Tstd_Tuple2_7557765a, mut t_52: Tstd_Tuple2_47d8a419) -> Tstd_Tuple2_47d8a419 {
let mut t_80: Tstd_Tuple2_7557765a;
let mut t_81: Tstrata_verification_lean_diff_Caller;
let mut t_82: u64;
let mut t_83: Tstd_Option_dc91a3d8;
let mut t_84: Arc<Vec<Tstd_Tuple2_c305c835>>;
let mut t_85: Tstrata_verification_lean_diff_OpKind;
let mut t_86: Tstd_Option_dc91a3d8;
let mut t_87: Tstrata_verification_lean_diff_Op;
let mut x_88: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut r_89: Tstd_Tuple2_47d8a419;
t_80 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_78.f_1, 8u64);
t_81 = k_strata_verification_lean_diff_with_query_63b756a5_u_k79e6058b();
t_82 = (1u64).wrapping_add(t_80.f_0);
t_83 = k_strata_verification_lean_diff_with_query_63b756a5_u_k6dc83f9f();
t_84 = k_strata_verification_lean_diff_with_query_63b756a5_u_k911bd5cf();
t_85 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C2(t_82, t_83, t_84)) };
t_86 = k_strata_verification_lean_diff_with_query_63b756a5_u_k6dc83f9f();
t_87 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_81, f_2: 1u64, f_3: t_85, f_4: t_86 };
x_88 = { let mut __t = t_52.f_1; let __v = t_87; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
r_89 = Tstd_Tuple2_47d8a419 { f_0: t_80.f_1, f_1: x_88 };
return r_89;
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_o6(mut t_45: Tstd_Tuple2_6bb4b856, mut r_89: Tstd_Tuple2_47d8a419) -> Tstd_Tuple3_544b0e92 {
let mut t_107: Arc<String>;
let mut t_108: Arc<String>;
let mut t_109: Arc<String>;
let mut r_125: Tstd_Tuple3_544b0e92;
t_107 = k_strata_verification_lean_diff_with_query_63b756a5_u_k2f139073();
t_108 = k_strata_verification_lean_diff_with_query_63b756a5_u_k00d73c7c();
t_109 = __nm_cat(t_108, &*{t_45.f_0});
r_125 = Tstd_Tuple3_544b0e92 { f_0: t_107, f_1: t_109, f_2: r_89.f_0 };
return r_125;
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_o7(mut r_125: Tstd_Tuple3_544b0e92, mut t_137: Tstd_Tuple2_7557765a) -> Arc<Vec<Arc<String>>> {
let mut t_140: Arc<Vec<Arc<String>>>;
let mut t_141: Arc<Vec<Arc<String>>>;
let mut t_142: Arc<String>;
let mut t_143: u64;
let mut t_144: Big;
let mut t_145: Arc<String>;
let mut t_146: Arc<String>;
let mut t_147: Arc<Vec<Arc<String>>>;
let mut t_148: Arc<String>;
let mut r_156: Arc<Vec<Arc<String>>>;
t_140 = k_strata_verification_lean_diff_with_query_63b756a5_u_ka1cdc121();
t_141 = { let mut __t = t_140; let __v = r_125.f_1; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_142 = k_strata_verification_lean_diff_with_query_63b756a5_u_k98d5a32f();
t_143 = (1u64).wrapping_add(t_137.f_0);
t_144 = __nm_bofu(((t_143) as u128));
t_145 = __nm_bdec(t_144);
t_146 = __nm_cat(t_142, &*{t_145});
t_147 = { let mut __t = t_141; let __v = t_146; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_148 = k_strata_verification_lean_diff_with_query_63b756a5_u_k6d396a67();
r_156 = { let mut __t = t_147; let __v = t_148; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
return r_156;
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_o8(mut r_125: Tstd_Tuple3_544b0e92, mut t_137: Tstd_Tuple2_7557765a) -> Arc<Vec<Arc<String>>> {
let mut t_149: Arc<Vec<Arc<String>>>;
let mut t_150: Arc<Vec<Arc<String>>>;
let mut t_151: Arc<String>;
let mut t_152: u64;
let mut t_153: Big;
let mut t_154: Arc<String>;
let mut t_155: Arc<String>;
let mut r_156: Arc<Vec<Arc<String>>>;
t_149 = k_strata_verification_lean_diff_with_query_63b756a5_u_ka1cdc121();
t_150 = { let mut __t = t_149; let __v = r_125.f_1; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_151 = k_strata_verification_lean_diff_with_query_63b756a5_u_k98d5a32f();
t_152 = (1u64).wrapping_add(t_137.f_0);
t_153 = __nm_bofu(((t_152) as u128));
t_154 = __nm_bdec(t_153);
t_155 = __nm_cat(t_151, &*{t_154});
r_156 = { let mut __t = t_150; let __v = t_155; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
return r_156;
}

pub fn k_strata_verification_lean_diff_with_setti_2e3dd960_u(mut a0: u64, mut a1: Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>> {
let mut t_0: u64;
let mut x_1: Tstrata_verification_lean_diff_Lcg;
let mut t_2: Big;
let mut t_3: Big;
let mut t_4: Arc<Vec<Big>>;
let mut t_5: Tstrata_verification_lean_diff_Lcg;
let mut t_7: u64;
let mut t_8: u64;
let mut x_11: Tstrata_verification_lean_diff_Lcg;
let mut t_12: Tstd_Tuple2_7557765a;
let mut t_13: u8;
let mut r_37: Tstd_Tuple2_47d8a419;
let mut t_38: Tstd_Map_035f244f;
let mut t_39: Tstd_Map_035f244f;
let mut x_40: Tstrata_verification_lean_diff_SettingGuess;
let mut t_41: Tstd_Tuple2_7557765a;
let mut t_42: Big;
let mut t_43: u64;
let mut t_44: Big;
let mut t_45: Arc<Vec<Big>>;
let mut t_46: Tstd_Tuple3_9474a0b9;
let mut t_47: Tstd_Tuple3_9474a0b9;
let mut t_49: u64;
let mut t_50: u64;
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
let mut t_6: Big;
let mut t_10: Tstd_Tuple2_7557765a;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_4[__nm_ix(t_7)].clone();
t_10 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_5, 2u64);
t_5 = t_10.f_1;
t_7 = (t_7).wrapping_add(1u64);
}
x_11 = t_5;
t_12 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(x_11, 2u64);
t_13 = (((t_12.f_0) == (0u64)) as u8);
if (t_13) != 0 {
let mut x_14: Big;
let mut t_15: Big;
let mut t_16: Big;
let mut t_17: Big;
let mut t_18: Big;
let mut t_19: u64;
let mut t_20: Tstd_Tuple2_7557765a;
let mut x_21: Big;
let mut t_22: Tstd_Tuple2_5c82f32a;
let mut x_23: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_24: Big;
let mut t_25: Big;
let mut t_26: Arc<Vec<Big>>;
let mut t_27: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_29: u64;
let mut t_30: u64;
let mut x_36: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
x_14 = __nm_bofu((((a1.len() as u64)) as u128));
t_15 = Big::S(3i64);
if (__nm_beq(t_15.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.verification.lean_diff.with_settings", &*{Arc::new(String::from("division by zero"))});
} else {
}
t_16 = __nm_bediv(x_14, t_15);
t_17 = Big::S(1i64);
t_18 = __nm_badd(t_16, t_17);
if (((__nm_blt(t_18.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_18.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_settings", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_19 = ((__nm_btos(t_18)) as u64);
t_20 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_12.f_1, t_19);
x_21 = __nm_bofu(((t_20.f_0) as u128));
t_22 = k_strata_verification_lean_diff_setting_te_aecb54c5(t_20.f_1);
x_23 = t_22.f_0;
t_24 = Big::S(0i64);
t_25 = __nm_bofu((((x_23.len() as u64)) as u128));
t_26 = k_std_array_range_b5e8a0dd_u(t_24, t_25);
t_27 = a1;
t_29 = 0u64;
t_30 = (t_26.len() as u64);
'l_L_31: loop {
__nm_tick("strata.verification.lean_diff.with_settings");
let mut t_28: Big;
let mut t_32: Big;
let mut t_33: Big;
let mut t_34: Tstrata_verification_lean_diff_Op;
let mut x_35: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
if ((((t_29) >= (t_30)) as u8)) != 0 {
break 'l_L_31;
} else {
}
t_28 = t_26[__nm_ix(t_29)].clone();
t_32 = __nm_badd(x_21.clone(), t_28.clone());
t_33 = __nm_bofu((((x_23.len() as u64)) as u128));
if (((__nm_blt(t_28.clone(), Big::S(0i64))) | (__nm_ble(t_33, t_28.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_settings", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_34 = x_23[__nm_ix(((__nm_btos(t_28)) as u64))].clone();
x_35 = k_std_array_insert_at_9eeecb22_u(t_27, t_32, t_34);
t_27 = x_35;
t_29 = (t_29).wrapping_add(1u64);
}
x_36 = t_27;
r_37 = Tstd_Tuple2_47d8a419 { f_0: t_22.f_1, f_1: x_36 };
} else {
r_37 = Tstd_Tuple2_47d8a419 { f_0: t_12.f_1, f_1: a1 };
}
t_38 = k_std_map_empty_0d60471a();
t_39 = k_std_map_empty_0d60471a();
x_40 = Tstrata_verification_lean_diff_SettingGuess { f_0: t_38, f_1: t_39 };
t_41 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(r_37.f_0, 8u64);
t_42 = Big::S(0i64);
t_43 = (4u64).wrapping_add(t_41.f_0);
t_44 = __nm_bofu(((t_43) as u128));
t_45 = k_std_array_range_b5e8a0dd_u(t_42, t_44);
t_46 = Tstd_Tuple3_9474a0b9 { f_0: t_41.f_1, f_1: x_40, f_2: r_37.f_1 };
t_47 = t_46;
t_49 = 0u64;
t_50 = (t_45.len() as u64);
'l_L_51: loop {
__nm_tick("strata.verification.lean_diff.with_settings");
let mut t_48: Big;
let mut x_52: Big;
let mut t_53: Big;
let mut x_54: Big;
let mut t_55: Big;
let mut t_56: Big;
let mut t_57: Big;
let mut t_58: u64;
let mut t_59: Tstd_Tuple2_7557765a;
let mut t_60: Big;
let mut x_61: Big;
let mut t_62: Tstd_Tuple2_7557765a;
let mut t_63: u8;
let mut r_66: Tstd_Tuple3_b877ac5d;
let mut x_67: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
if ((((t_49) >= (t_50)) as u8)) != 0 {
break 'l_L_51;
} else {
}
t_48 = t_45[__nm_ix(t_49)].clone();
x_52 = __nm_bofu((((t_47.f_2.len() as u64)) as u128));
t_53 = Big::S(3i64);
if (__nm_beq(t_53.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.verification.lean_diff.with_settings", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_54 = __nm_bediv(x_52.clone(), t_53);
t_55 = __nm_bsub(x_52, x_54.clone());
t_56 = Big::S(1i64);
t_57 = __nm_badd(t_55, t_56);
if (((__nm_blt(t_57.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_57.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_settings", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_58 = ((__nm_btos(t_57)) as u64);
t_59 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_47.f_0, t_58);
t_60 = __nm_bofu(((t_59.f_0) as u128));
x_61 = __nm_badd(x_54, t_60);
t_62 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_59.f_1, 4u64);
t_63 = (((t_62.f_0) == (0u64)) as u8);
if (t_63) != 0 {
let mut t_64: Tstd_Tuple2_152e8e6e;
t_64 = k_strata_verification_lean_diff_setting_re_f523a221(t_62.f_1);
r_66 = Tstd_Tuple3_b877ac5d { f_0: t_64.f_0, f_1: t_64.f_1, f_2: t_47.f_1 };
} else {
let mut t_65: Tstd_Tuple3_b877ac5d;
t_65 = k_strata_verification_lean_diff_setting_wr_067246fb_u(t_62.f_1, t_47.f_1);
r_66 = Tstd_Tuple3_b877ac5d { f_0: t_65.f_0, f_1: t_65.f_1, f_2: t_65.f_2 };
}
x_67 = k_std_array_insert_at_9eeecb22_u(t_47.f_2, x_61, r_66.f_0);
t_47 = Tstd_Tuple3_9474a0b9 { f_0: r_66.f_1, f_1: r_66.f_2, f_2: x_67 };
t_49 = (t_49).wrapping_add(1u64);
}
return t_47.f_2;
}

