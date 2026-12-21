#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmv_rt::*;
use nmv_std::*;
use nmv_std_array::*;
use nmv_std_char_cyc_1::*;
use nmv_std_char_cyc_2::*;
use nmv_std_char_cyc_3::*;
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

pub fn k_strata_verification_lean_diff_PAIR_QUERI_5b8554fc(mut a0: u8) -> Arc<Vec<Arc<String>>> {
return k_strata_verification_lean_diff_PAIR_QUERI_5b8554fc_k2331f4db();
}

fn k_strata_verification_lean_diff_PAIR_QUERI_5b8554fc_k2331f4db__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_2: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = __nm_tc63e88ae08a9c426(); __nm_push("strata.verification.lean_diff.PAIR_QUERIES", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = __nm_t36f37641e708b880(); __nm_push("strata.verification.lean_diff.PAIR_QUERIES", &mut __t, __v); __t };
return { let mut __t = t_2; let __v = __nm_tb5586069e069a165(); __nm_push("strata.verification.lean_diff.PAIR_QUERIES", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_diff_PAIR_QUERI_5b8554fc_k2331f4db() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_diff_PAIR_QUERI_5b8554fc_k2331f4db, k_strata_verification_lean_diff_PAIR_QUERI_5b8554fc_k2331f4db__nm_init)) }

pub fn k_strata_verification_lean_diff_generate_s_366b9318(mut a0: u64) -> Arc<Vec<Tstrata_verification_lean_diff_Op>> {
let mut t_0: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_1: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_2: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
t_0 = k_strata_verification_lean_diff_generate_r_2e4fd7f1(a0);
t_1 = k_strata_verification_lean_diff_with_query_63b756a5_u(a0, t_0);
t_2 = k_strata_verification_lean_diff_with_curso_cd68cd61_u(a0, t_1);
return k_strata_verification_lean_diff_with_mine__92a42215_u(a0, t_2);
}

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4(mut a0: Arc<String>) -> Tstrata_types_Result_e190b6db {
let mut x_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_197: Tstrata_types_Result_e190b6db;
x_0 = k_std_str_find_f01bda8b_u(a0.clone(), __nm_t95894f935b85852a());
t_1 = Big::S(0i64);
t_2 = __nm_blt(x_0.clone(), t_1);
if (t_2) != 0 {
r_197 = k_strata_verification_lean_diff_lean_inten_63c335e4_k1ee948a1();
} else {
r_197 = k_strata_verification_lean_diff_lean_inten_63c335e4_o0(a0, x_0);
}
return r_197;
}

fn k_strata_verification_lean_diff_lean_inten_63c335e4_k049665ff__nm_init() -> Tstd_Tuple2_df812b3d {
return Tstd_Tuple2_df812b3d { f_0: __nm_t3776096e9733584b(), f_1: 1u8 };
}

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4_k049665ff() -> Tstd_Tuple2_df812b3d { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_diff_lean_inten_63c335e4_k049665ff, k_strata_verification_lean_diff_lean_inten_63c335e4_k049665ff__nm_init)) }

fn k_strata_verification_lean_diff_lean_inten_63c335e4_k1ede2448__nm_init() -> Tstrata_types_Result_e190b6db {
return Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(__nm_t0b87c58f31d0a4e3())) };
}

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4_k1ede2448() -> Tstrata_types_Result_e190b6db { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_diff_lean_inten_63c335e4_k1ede2448, k_strata_verification_lean_diff_lean_inten_63c335e4_k1ede2448__nm_init)) }

fn k_strata_verification_lean_diff_lean_inten_63c335e4_k1ee948a1__nm_init() -> Tstrata_types_Result_e190b6db {
return Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(__nm_te0d4cce36e9b9b3f())) };
}

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4_k1ee948a1() -> Tstrata_types_Result_e190b6db { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_diff_lean_inten_63c335e4_k1ee948a1, k_strata_verification_lean_diff_lean_inten_63c335e4_k1ee948a1__nm_init)) }

fn k_strata_verification_lean_diff_lean_inten_63c335e4_k70b7f7cd__nm_init() -> Tstd_Tuple2_c0727e14 {
let mut t_0: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
return Tstd_Tuple2_c0727e14 { f_0: t_0, f_1: __nm_t3776096e9733584b() };
}

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4_k70b7f7cd() -> Tstd_Tuple2_c0727e14 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_diff_lean_inten_63c335e4_k70b7f7cd, k_strata_verification_lean_diff_lean_inten_63c335e4_k70b7f7cd__nm_init)) }

fn k_strata_verification_lean_diff_lean_inten_63c335e4_k72deb7e7__nm_init() -> Tstd_Tuple3_d1261013 {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Tstd_Option_ac72a09a;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = __nm_ce976b50b3a22bcf2();
return Tstd_Tuple3_d1261013 { f_0: t_0, f_1: 0u8, f_2: t_1 };
}

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4_k72deb7e7() -> Tstd_Tuple3_d1261013 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_diff_lean_inten_63c335e4_k72deb7e7, k_strata_verification_lean_diff_lean_inten_63c335e4_k72deb7e7__nm_init)) }

fn k_strata_verification_lean_diff_lean_inten_63c335e4_k93951ad3__nm_init() -> Tstrata_types_Result_e190b6db {
return Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(__nm_t73911ad8ece7ed68())) };
}

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4_k93951ad3() -> Tstrata_types_Result_e190b6db { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_diff_lean_inten_63c335e4_k93951ad3, k_strata_verification_lean_diff_lean_inten_63c335e4_k93951ad3__nm_init)) }

fn k_strata_verification_lean_diff_lean_inten_63c335e4_ka6e84f7c__nm_init() -> Arc<Vec<Big>> {
return Arc::new(Vec::<Big>::new());
}

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4_ka6e84f7c() -> Arc<Vec<Big>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_diff_lean_inten_63c335e4_ka6e84f7c, k_strata_verification_lean_diff_lean_inten_63c335e4_ka6e84f7c__nm_init)) }

fn k_strata_verification_lean_diff_lean_inten_63c335e4_ka78f00c9__nm_init() -> Tstd_Tuple2_c93ae201 {
return Tstd_Tuple2_c93ae201 { f_0: __nm_t3776096e9733584b(), f_1: __nm_t3776096e9733584b() };
}

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4_ka78f00c9() -> Tstd_Tuple2_c93ae201 { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_diff_lean_inten_63c335e4_ka78f00c9, k_strata_verification_lean_diff_lean_inten_63c335e4_ka78f00c9__nm_init)) }

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4_l_175(mut cp_176: Arc<String>, mut a0: Arc<String>) -> u8 {
return __nm_seq(&*{a0}, &*{cp_176});
}

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4_o0(mut a0: Arc<String>, mut x_0: Big) -> Tstrata_types_Result_e190b6db {
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: u64;
let mut x_7: Arc<String>;
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_196: Tstrata_types_Result_e190b6db;
let mut r_197: Tstrata_types_Result_e190b6db;
t_3 = __nm_bofu(((__nm_sblen(&*{a0.as_str()})) as u128));
t_4 = __nm_bsub(t_3, x_0.clone());
t_5 = __nm_bofu(((__nm_sblen(&*{a0.as_str()})) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), x_0.clone())) | (__nm_blt(__nm_bsub(t_5.clone(), x_0.clone()), t_4.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*{"str.slice: range out of bounds"});
} else {
}
t_6 = (((__nm_btos(x_0.clone())) as u64)).wrapping_add(((__nm_btos(t_4.clone())) as u64));
if ((((((__nm_sbound(&*{a0.as_str()}, ((__nm_btos(x_0.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.as_str()}, t_6)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*{"str.slice: not on character boundaries"});
} else {
}
x_7 = __nm_sslice(&*{a0}, ((__nm_btos(x_0)) as u64), ((__nm_btos(t_4)) as u64));
x_8 = k_std_str_find_f01bda8b_u(x_7.clone(), __nm_t962954e22e43437a());
t_9 = Big::S(0i64);
t_10 = __nm_blt(x_8.clone(), t_9);
if (t_10) != 0 {
r_196 = k_strata_verification_lean_diff_lean_inten_63c335e4_k1ede2448();
} else {
r_196 = k_strata_verification_lean_diff_lean_inten_63c335e4_o1(x_7, x_8);
}
r_197 = r_196;
return r_197;
}

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4_o1(mut x_7: Arc<String>, mut x_8: Big) -> Tstrata_types_Result_e190b6db {
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: Big;
let mut t_14: u64;
let mut x_15: Arc<String>;
let mut x_16: Arc<Vec<u32>>;
let mut t_17: Tstd_Tuple2_c0727e14;
let mut t_18: Tstd_Tuple2_c0727e14;
let mut t_20: u64;
let mut t_21: u64;
let mut x_42: Tstd_Tuple2_c0727e14;
let mut t_43: Big;
let mut t_44: Big;
let mut t_45: u8;
let mut r_46: Arc<Vec<Arc<String>>>;
let mut x_47: Arc<Vec<Arc<String>>>;
let mut x_48: Big;
let mut t_49: Big;
let mut t_50: Big;
let mut t_51: Big;
let mut t_52: Big;
let mut t_53: Arc<Vec<Arc<String>>>;
let mut t_54: Tstd_Tuple3_d1261013;
let mut t_55: Tstd_Tuple3_d1261013;
let mut t_57: u64;
let mut t_58: u64;
let mut x_189: Tstd_Tuple3_d1261013;
let mut r_195: Tstrata_types_Result_e190b6db;
let mut r_196: Tstrata_types_Result_e190b6db;
t_11 = __nm_bofu(((__nm_sblen(&*{x_7.as_str()})) as u128));
t_12 = __nm_bsub(t_11, x_8.clone());
t_13 = __nm_bofu(((__nm_sblen(&*{x_7.as_str()})) as u128));
if (((__nm_blt(x_8.clone(), Big::S(0i64))) | (((__nm_blt(t_12.clone(), Big::S(0i64))) | (((__nm_blt(t_13.clone(), x_8.clone())) | (__nm_blt(__nm_bsub(t_13.clone(), x_8.clone()), t_12.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*{"str.slice: range out of bounds"});
} else {
}
t_14 = (((__nm_btos(x_8.clone())) as u64)).wrapping_add(((__nm_btos(t_12.clone())) as u64));
if ((((((__nm_sbound(&*{x_7.as_str()}, ((__nm_btos(x_8.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_7.as_str()}, t_14)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*{"str.slice: not on character boundaries"});
} else {
}
x_15 = __nm_sslice(&*{x_7}, ((__nm_btos(x_8)) as u64), ((__nm_btos(t_12)) as u64));
x_16 = k_std_str_chars_34ebed42(x_15);
t_17 = k_strata_verification_lean_diff_lean_inten_63c335e4_k70b7f7cd();
t_18 = t_17;
t_20 = 0u64;
t_21 = (x_16.len() as u64);
'l_L_22: loop {
__nm_tick("strata.verification.lean_diff.lean_intents");
let mut t_19: u32;
let mut t_23: u8;
let mut r_41: Tstd_Tuple2_c0727e14;
if ((((t_20) >= (t_21)) as u8)) != 0 {
break 'l_L_22;
} else {
}
t_19 = x_16[__nm_ix(t_20)].clone();
t_23 = (((t_19) == (10u32)) as u8);
if (t_23) != 0 {
r_41 = k_strata_verification_lean_diff_lean_inten_63c335e4_o2(t_18);
} else {
let mut t_36: Arc<Vec<Big>>;
let mut t_37: Big;
let mut t_38: Arc<Vec<Big>>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
t_36 = k_strata_verification_lean_diff_lean_inten_63c335e4_ka6e84f7c();
t_37 = k_std_char_code_b1b749bb(t_19);
t_38 = { let mut __t = t_36; let __v = t_37; __nm_push("strata.verification.lean_diff.lean_intents", &mut __t, __v); __t };
t_39 = k_std_unicode_encode_7dd1ca56(t_38);
t_40 = __nm_cat(t_18.f_1, &*{t_39});
r_41 = Tstd_Tuple2_c0727e14 { f_0: t_18.f_0, f_1: t_40 };
}
t_18 = r_41;
t_20 = (t_20).wrapping_add(1u64);
}
x_42 = t_18;
t_43 = Big::S(0i64);
t_44 = __nm_bofu(((__nm_sblen(&*{x_42.f_1.as_str()})) as u128));
t_45 = __nm_blt(t_43, t_44);
if (t_45) != 0 {
r_46 = { let mut __t = x_42.f_0; let __v = x_42.f_1; __nm_push("strata.verification.lean_diff.lean_intents", &mut __t, __v); __t };
} else {
r_46 = x_42.f_0;
}
x_47 = r_46;
x_48 = __nm_bofu((((x_47.len() as u64)) as u128));
t_49 = Big::S(1i64);
t_50 = Big::S(1i64);
t_51 = __nm_bsub(x_48, t_50);
t_52 = __nm_bofu((((x_47.len() as u64)) as u128));
if (((__nm_blt(t_49.clone(), Big::S(0i64))) | (((__nm_blt(t_51.clone(), Big::S(0i64))) | (((__nm_blt(t_52.clone(), t_49.clone())) | (__nm_blt(__nm_bsub(t_52.clone(), t_49.clone()), t_51.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*{"array: out of bounds"});
} else {
}
t_53 = __nm_arr_slice("strata.verification.lean_diff.lean_intents", x_47, ((__nm_btos(t_49)) as u64), ((__nm_btos(t_51)) as u64));
t_54 = k_strata_verification_lean_diff_lean_inten_63c335e4_k72deb7e7();
t_55 = t_54;
t_57 = 0u64;
t_58 = (t_53.len() as u64);
'l_L_59: loop {
__nm_tick("strata.verification.lean_diff.lean_intents");
let mut t_56: Arc<String>;
let mut r_61: u8;
let mut t_62: u8;
let mut r_188: Tstd_Tuple3_d1261013;
if ((((t_57) >= (t_58)) as u8)) != 0 {
break 'l_L_59;
} else {
}
t_56 = t_53[__nm_ix(t_57)].clone();
{ let __nm_s = t_55.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_61 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_61 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_62 = ((t_55.f_1.clone()) | (r_61));
if (t_62) != 0 {
r_188 = Tstd_Tuple3_d1261013 { f_0: t_55.f_0, f_1: t_55.f_1, f_2: t_55.f_2 };
} else {
r_188 = k_strata_verification_lean_diff_lean_inten_63c335e4_o3(t_56, t_55);
}
t_55 = r_188;
t_57 = (t_57).wrapping_add(1u64);
}
x_189 = t_55;
{ let __nm_s = x_189.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_190: Big;
let mut t_191: Big;
let mut t_192: u8;
let mut r_193: Tstrata_types_Result_e190b6db;
t_190 = Big::S(0i64);
t_191 = __nm_bofu((((x_189.f_0.len() as u64)) as u128));
t_192 = __nm_blt(t_190, t_191);
if (t_192) != 0 {
r_193 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C0(x_189.f_0)) };
} else {
r_193 = k_strata_verification_lean_diff_lean_inten_63c335e4_k93951ad3();
}
r_195 = r_193;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_194: Arc<String>;
v_194 = __f0;
r_195 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(v_194)) };
}
_ => {
__nm_trap();
}
}
}
r_196 = r_195;
return r_196;
}

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4_o2(mut t_18: Tstd_Tuple2_c0727e14) -> Tstd_Tuple2_c0727e14 {
let mut x_24: Big;
let mut t_25: Big;
let mut t_26: u8;
let mut r_34: Arc<String>;
let mut t_35: Arc<Vec<Arc<String>>>;
let mut r_41: Tstd_Tuple2_c0727e14;
x_24 = __nm_bofu(((__nm_sblen(&*{t_18.f_1.as_str()})) as u128));
t_25 = Big::S(0i64);
t_26 = __nm_blt(t_25, x_24.clone());
if (t_26) != 0 {
let mut t_27: u8;
let mut r_33: Arc<String>;
t_27 = k_std_str_ends_with_8b272ed6_u(t_18.f_1.clone(), __nm_ta3f27f105bc81e10());
if (t_27) != 0 {
let mut t_28: Big;
let mut t_29: Big;
let mut t_30: Big;
let mut t_31: Big;
let mut t_32: u64;
t_28 = Big::S(0i64);
t_29 = Big::S(1i64);
t_30 = __nm_bsub(x_24, t_29);
t_31 = __nm_bofu(((__nm_sblen(&*{t_18.f_1.as_str()})) as u128));
if (((__nm_blt(t_28.clone(), Big::S(0i64))) | (((__nm_blt(t_30.clone(), Big::S(0i64))) | (((__nm_blt(t_31.clone(), t_28.clone())) | (__nm_blt(__nm_bsub(t_31.clone(), t_28.clone()), t_30.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*{"str.slice: range out of bounds"});
} else {
}
t_32 = (((__nm_btos(t_28.clone())) as u64)).wrapping_add(((__nm_btos(t_30.clone())) as u64));
if ((((((__nm_sbound(&*{t_18.f_1.as_str()}, ((__nm_btos(t_28.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_18.f_1.as_str()}, t_32)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*{"str.slice: not on character boundaries"});
} else {
}
r_33 = __nm_sslice(&*{t_18.f_1}, ((__nm_btos(t_28)) as u64), ((__nm_btos(t_30)) as u64));
} else {
r_33 = t_18.f_1;
}
r_34 = r_33;
} else {
r_34 = t_18.f_1;
}
t_35 = { let mut __t = t_18.f_0; let __v = r_34; __nm_push("strata.verification.lean_diff.lean_intents", &mut __t, __v); __t };
r_41 = Tstd_Tuple2_c0727e14 { f_0: t_35, f_1: __nm_t3776096e9733584b() };
return r_41;
}

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4_o3(mut t_56: Arc<String>, mut t_55: Tstd_Tuple3_d1261013) -> Tstd_Tuple3_d1261013 {
let mut t_63: Arc<Vec<u32>>;
let mut t_64: Tstd_Tuple2_df812b3d;
let mut t_65: Tstd_Tuple2_df812b3d;
let mut t_67: u64;
let mut t_68: u64;
let mut t_78: Arc<Vec<u32>>;
let mut t_79: Tstd_Tuple2_c93ae201;
let mut t_80: Tstd_Tuple2_c93ae201;
let mut t_82: u64;
let mut t_83: u64;
let mut x_98: Arc<String>;
let mut t_99: u8;
let mut r_187: Tstd_Tuple3_d1261013;
let mut r_188: Tstd_Tuple3_d1261013;
t_63 = k_std_str_chars_34ebed42(t_56);
t_64 = k_strata_verification_lean_diff_lean_inten_63c335e4_k049665ff();
t_65 = t_64;
t_67 = 0u64;
t_68 = (t_63.len() as u64);
'l_L_69: loop {
__nm_tick("strata.verification.lean_diff.lean_intents");
let mut t_66: u32;
let mut t_70: u8;
let mut t_71: u8;
let mut r_77: Tstd_Tuple2_df812b3d;
if ((((t_67) >= (t_68)) as u8)) != 0 {
break 'l_L_69;
} else {
}
t_66 = t_63[__nm_ix(t_67)].clone();
t_70 = k_std_char_is_whitespace_b1bb973e(t_66);
t_71 = ((t_65.f_1) & (t_70));
if (t_71) != 0 {
r_77 = Tstd_Tuple2_df812b3d { f_0: t_65.f_0, f_1: 1u8 };
} else {
let mut t_72: Arc<Vec<Big>>;
let mut t_73: Big;
let mut t_74: Arc<Vec<Big>>;
let mut t_75: Arc<String>;
let mut t_76: Arc<String>;
t_72 = k_strata_verification_lean_diff_lean_inten_63c335e4_ka6e84f7c();
t_73 = k_std_char_code_b1b749bb(t_66);
t_74 = { let mut __t = t_72; let __v = t_73; __nm_push("strata.verification.lean_diff.lean_intents", &mut __t, __v); __t };
t_75 = k_std_unicode_encode_7dd1ca56(t_74);
t_76 = __nm_cat(t_65.f_0, &*{t_75});
r_77 = Tstd_Tuple2_df812b3d { f_0: t_76, f_1: 0u8 };
}
t_65 = r_77;
t_67 = (t_67).wrapping_add(1u64);
}
t_78 = k_std_str_chars_34ebed42(t_65.f_0);
t_79 = k_strata_verification_lean_diff_lean_inten_63c335e4_ka78f00c9();
t_80 = t_79;
t_82 = 0u64;
t_83 = (t_78.len() as u64);
'l_L_84: loop {
__nm_tick("strata.verification.lean_diff.lean_intents");
let mut t_81: u32;
let mut t_85: u8;
let mut r_97: Tstd_Tuple2_c93ae201;
if ((((t_82) >= (t_83)) as u8)) != 0 {
break 'l_L_84;
} else {
}
t_81 = t_78[__nm_ix(t_82)].clone();
t_85 = k_std_char_is_whitespace_b1bb973e(t_81);
if (t_85) != 0 {
let mut t_86: Arc<Vec<Big>>;
let mut t_87: Big;
let mut t_88: Arc<Vec<Big>>;
let mut t_89: Arc<String>;
let mut t_90: Arc<String>;
t_86 = k_strata_verification_lean_diff_lean_inten_63c335e4_ka6e84f7c();
t_87 = k_std_char_code_b1b749bb(t_81);
t_88 = { let mut __t = t_86; let __v = t_87; __nm_push("strata.verification.lean_diff.lean_intents", &mut __t, __v); __t };
t_89 = k_std_unicode_encode_7dd1ca56(t_88);
t_90 = __nm_cat(t_80.f_1, &*{t_89});
r_97 = Tstd_Tuple2_c93ae201 { f_0: t_80.f_0, f_1: t_90 };
} else {
let mut t_91: Arc<String>;
let mut t_92: Arc<Vec<Big>>;
let mut t_93: Big;
let mut t_94: Arc<Vec<Big>>;
let mut t_95: Arc<String>;
let mut t_96: Arc<String>;
t_91 = __nm_cat(t_80.f_0, &*{t_80.f_1});
t_92 = k_strata_verification_lean_diff_lean_inten_63c335e4_ka6e84f7c();
t_93 = k_std_char_code_b1b749bb(t_81);
t_94 = { let mut __t = t_92; let __v = t_93; __nm_push("strata.verification.lean_diff.lean_intents", &mut __t, __v); __t };
t_95 = k_std_unicode_encode_7dd1ca56(t_94);
t_96 = __nm_cat(t_91, &*{t_95});
r_97 = Tstd_Tuple2_c93ae201 { f_0: t_96, f_1: __nm_t3776096e9733584b() };
}
t_80 = r_97;
t_82 = (t_82).wrapping_add(1u64);
}
x_98 = t_80.f_0;
t_99 = k_std_str_starts_with_27c40306_u(x_98.clone(), __nm_tbf6e4ddcec3b2d10());
if (t_99) != 0 {
let mut t_100: Tstd_Option_ac72a09a;
t_100 = __nm_ce976b50b3a22bcf2();
r_187 = Tstd_Tuple3_d1261013 { f_0: t_55.f_0, f_1: 1u8, f_2: t_100 };
} else {
r_187 = k_strata_verification_lean_diff_lean_inten_63c335e4_o4(x_98, t_55);
}
r_188 = r_187;
return r_188;
}

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4_o4(mut x_98: Arc<String>, mut t_55: Tstd_Tuple3_d1261013) -> Tstd_Tuple3_d1261013 {
let mut t_101: u8;
let mut r_109: Tstd_Option_ac72a09a;
let mut r_186: Tstd_Tuple3_d1261013;
let mut r_187: Tstd_Tuple3_d1261013;
t_101 = k_std_str_starts_with_27c40306_u(x_98.clone(), __nm_t36bb1db124ed52b3());
if (t_101) != 0 {
r_109 = k_strata_verification_lean_diff_lean_inten_63c335e4_o5(x_98.clone());
} else {
r_109 = __nm_ce976b50b3a22bcf2();
}
{ let __nm_s = r_109;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_110: Tstd_Option_ac72a09a;
t_110 = __nm_ce976b50b3a22bcf2();
r_186 = Tstd_Tuple3_d1261013 { f_0: t_55.f_0, f_1: t_55.f_1, f_2: t_110 };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_111: Arc<String>;
v_111 = __f0;
r_186 = k_strata_verification_lean_diff_lean_inten_63c335e4_o6(v_111, t_55, x_98);
}
_ => {
__nm_trap();
}
}
}
r_187 = r_186;
return r_187;
}

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4_o5(mut x_98: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_102: Big;
let mut t_103: Big;
let mut t_104: Big;
let mut t_105: Big;
let mut t_106: Big;
let mut t_107: u64;
let mut t_108: Arc<String>;
let mut r_109: Tstd_Option_ac72a09a;
t_102 = Big::S(1i64);
t_103 = __nm_bofu(((__nm_sblen(&*{x_98.as_str()})) as u128));
t_104 = Big::S(1i64);
t_105 = __nm_bsub(t_103, t_104);
t_106 = __nm_bofu(((__nm_sblen(&*{x_98.as_str()})) as u128));
if (((__nm_blt(t_102.clone(), Big::S(0i64))) | (((__nm_blt(t_105.clone(), Big::S(0i64))) | (((__nm_blt(t_106.clone(), t_102.clone())) | (__nm_blt(__nm_bsub(t_106.clone(), t_102.clone()), t_105.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*{"str.slice: range out of bounds"});
} else {
}
t_107 = (((__nm_btos(t_102.clone())) as u64)).wrapping_add(((__nm_btos(t_105.clone())) as u64));
if ((((((__nm_sbound(&*{x_98.as_str()}, ((__nm_btos(t_102.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_98.as_str()}, t_107)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*{"str.slice: not on character boundaries"});
} else {
}
t_108 = __nm_sslice(&*{x_98}, ((__nm_btos(t_102)) as u64), ((__nm_btos(t_105)) as u64));
r_109 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_108)) };
return r_109;
}

pub fn k_strata_verification_lean_diff_lean_inten_63c335e4_o6(mut v_111: Arc<String>, mut t_55: Tstd_Tuple3_d1261013, mut x_98: Arc<String>) -> Tstd_Tuple3_d1261013 {
let mut t_112: Arc<Vec<u32>>;
let mut t_113: Tstd_Tuple2_df812b3d;
let mut t_114: Tstd_Tuple2_df812b3d;
let mut t_116: u64;
let mut t_117: u64;
let mut x_127: Arc<String>;
let mut t_128: u8;
let mut r_185: Tstd_Tuple3_d1261013;
let mut r_186: Tstd_Tuple3_d1261013;
t_112 = k_std_str_chars_34ebed42(v_111);
t_113 = k_strata_verification_lean_diff_lean_inten_63c335e4_k049665ff();
t_114 = t_113;
t_116 = 0u64;
t_117 = (t_112.len() as u64);
'l_L_118: loop {
__nm_tick("strata.verification.lean_diff.lean_intents");
let mut t_115: u32;
let mut t_119: u8;
let mut t_120: u8;
let mut r_126: Tstd_Tuple2_df812b3d;
if ((((t_116) >= (t_117)) as u8)) != 0 {
break 'l_L_118;
} else {
}
t_115 = t_112[__nm_ix(t_116)].clone();
t_119 = k_std_char_is_whitespace_b1bb973e(t_115);
t_120 = ((t_114.f_1) & (t_119));
if (t_120) != 0 {
r_126 = Tstd_Tuple2_df812b3d { f_0: t_114.f_0, f_1: 1u8 };
} else {
let mut t_121: Arc<Vec<Big>>;
let mut t_122: Big;
let mut t_123: Arc<Vec<Big>>;
let mut t_124: Arc<String>;
let mut t_125: Arc<String>;
t_121 = k_strata_verification_lean_diff_lean_inten_63c335e4_ka6e84f7c();
t_122 = k_std_char_code_b1b749bb(t_115);
t_123 = { let mut __t = t_121; let __v = t_122; __nm_push("strata.verification.lean_diff.lean_intents", &mut __t, __v); __t };
t_124 = k_std_unicode_encode_7dd1ca56(t_123);
t_125 = __nm_cat(t_114.f_0, &*{t_124});
r_126 = Tstd_Tuple2_df812b3d { f_0: t_125, f_1: 0u8 };
}
t_114 = r_126;
t_116 = (t_116).wrapping_add(1u64);
}
x_127 = t_114.f_0;
t_128 = k_std_str_starts_with_27c40306_u(x_127.clone(), __nm_td7c36502e97d5e8c());
if (t_128) != 0 {
let mut t_129: Tstd_Option_ac72a09a;
t_129 = __nm_ce976b50b3a22bcf2();
r_185 = Tstd_Tuple3_d1261013 { f_0: t_55.f_0, f_1: 1u8, f_2: t_129 };
} else {
let mut t_130: u8;
let mut r_138: Tstd_Option_ac72a09a;
let mut r_140: Arc<String>;
let mut x_141: Arc<String>;
let mut t_142: u8;
let mut r_150: Tstd_Option_ac72a09a;
let mut r_184: Tstd_Tuple3_d1261013;
t_130 = k_std_str_starts_with_27c40306_u(x_127.clone(), __nm_t1cbe2c3134e0ac8e());
if (t_130) != 0 {
let mut t_131: Big;
let mut t_132: Big;
let mut t_133: Big;
let mut t_134: Big;
let mut t_135: Big;
let mut t_136: u64;
let mut t_137: Arc<String>;
t_131 = Big::S(1i64);
t_132 = __nm_bofu(((__nm_sblen(&*{x_127.as_str()})) as u128));
t_133 = Big::S(1i64);
t_134 = __nm_bsub(t_132, t_133);
t_135 = __nm_bofu(((__nm_sblen(&*{x_127.as_str()})) as u128));
if (((__nm_blt(t_131.clone(), Big::S(0i64))) | (((__nm_blt(t_134.clone(), Big::S(0i64))) | (((__nm_blt(t_135.clone(), t_131.clone())) | (__nm_blt(__nm_bsub(t_135.clone(), t_131.clone()), t_134.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*{"str.slice: range out of bounds"});
} else {
}
t_136 = (((__nm_btos(t_131.clone())) as u64)).wrapping_add(((__nm_btos(t_134.clone())) as u64));
if ((((((__nm_sbound(&*{x_127.as_str()}, ((__nm_btos(t_131.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_127.as_str()}, t_136)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*{"str.slice: not on character boundaries"});
} else {
}
t_137 = __nm_sslice(&*{x_127.as_str()}, ((__nm_btos(t_131)) as u64), ((__nm_btos(t_134)) as u64));
r_138 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_137)) };
} else {
r_138 = __nm_ce976b50b3a22bcf2();
}
{ let __nm_s = r_138;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_140 = x_127;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_139: Arc<String>;
v_139 = __f0;
r_140 = v_139;
}
_ => {
__nm_trap();
}
}
}
x_141 = r_140;
t_142 = k_std_str_starts_with_27c40306_u(x_141.clone(), __nm_t342967f5872e9640());
if (t_142) != 0 {
let mut t_143: Big;
let mut t_144: Big;
let mut t_145: Big;
let mut t_146: Big;
let mut t_147: Big;
let mut t_148: u64;
let mut t_149: Arc<String>;
t_143 = Big::S(1i64);
t_144 = __nm_bofu(((__nm_sblen(&*{x_141.as_str()})) as u128));
t_145 = Big::S(1i64);
t_146 = __nm_bsub(t_144, t_145);
t_147 = __nm_bofu(((__nm_sblen(&*{x_141.as_str()})) as u128));
if (((__nm_blt(t_143.clone(), Big::S(0i64))) | (((__nm_blt(t_146.clone(), Big::S(0i64))) | (((__nm_blt(t_147.clone(), t_143.clone())) | (__nm_blt(__nm_bsub(t_147.clone(), t_143.clone()), t_146.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*{"str.slice: range out of bounds"});
} else {
}
t_148 = (((__nm_btos(t_143.clone())) as u64)).wrapping_add(((__nm_btos(t_146.clone())) as u64));
if ((((((__nm_sbound(&*{x_141.as_str()}, ((__nm_btos(t_143.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_141.as_str()}, t_148)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*{"str.slice: not on character boundaries"});
} else {
}
t_149 = __nm_sslice(&*{x_141}, ((__nm_btos(t_143)) as u64), ((__nm_btos(t_146)) as u64));
r_150 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_149)) };
} else {
r_150 = __nm_ce976b50b3a22bcf2();
}
{ let __nm_s = r_150;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_151: Arc<String>;
let mut t_152: Tstd_Option_ac72a09a;
t_151 = __nm_cat(__nm_t6f27319779f91648(), &*{x_98});
t_152 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_151)) };
r_184 = Tstd_Tuple3_d1261013 { f_0: t_55.f_0, f_1: t_55.f_1, f_2: t_152 };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_153: Arc<String>;
let mut x_154: Big;
let mut t_155: Big;
let mut t_156: u8;
let mut r_171: Tstd_Option_28373926;
let mut r_183: Tstd_Tuple3_d1261013;
v_153 = __f0;
x_154 = k_std_str_find_f01bda8b_u(v_153.clone(), __nm_t342967f5872e9640());
t_155 = Big::S(0i64);
t_156 = __nm_blt(x_154.clone(), t_155);
if (t_156) != 0 {
r_171 = __nm_c144fb41293019ffb();
} else {
let mut t_157: Big;
let mut t_158: Big;
let mut t_159: u64;
let mut t_160: Arc<String>;
let mut t_161: Big;
let mut t_162: Big;
let mut t_163: Big;
let mut t_164: Big;
let mut t_165: Big;
let mut t_166: Big;
let mut t_167: Big;
let mut t_168: u64;
let mut t_169: Arc<String>;
let mut t_170: Tstd_Tuple2_c93ae201;
t_157 = Big::S(0i64);
t_158 = __nm_bofu(((__nm_sblen(&*{v_153.as_str()})) as u128));
if (((__nm_blt(t_157.clone(), Big::S(0i64))) | (((__nm_blt(x_154.clone(), Big::S(0i64))) | (((__nm_blt(t_158.clone(), t_157.clone())) | (__nm_blt(__nm_bsub(t_158.clone(), t_157.clone()), x_154.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*{"str.slice: range out of bounds"});
} else {
}
t_159 = (((__nm_btos(t_157.clone())) as u64)).wrapping_add(((__nm_btos(x_154.clone())) as u64));
if ((((((__nm_sbound(&*{v_153.as_str()}, ((__nm_btos(t_157.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{v_153.as_str()}, t_159)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*{"str.slice: not on character boundaries"});
} else {
}
t_160 = __nm_sslice(&*{v_153.as_str()}, ((__nm_btos(t_157)) as u64), ((__nm_btos(x_154.clone())) as u64));
t_161 = Big::S(1i64);
t_162 = __nm_badd(x_154.clone(), t_161);
t_163 = __nm_bofu(((__nm_sblen(&*{v_153.as_str()})) as u128));
t_164 = Big::S(1i64);
t_165 = __nm_badd(x_154, t_164);
t_166 = __nm_bsub(t_163, t_165);
t_167 = __nm_bofu(((__nm_sblen(&*{v_153.as_str()})) as u128));
if (((__nm_blt(t_162.clone(), Big::S(0i64))) | (((__nm_blt(t_166.clone(), Big::S(0i64))) | (((__nm_blt(t_167.clone(), t_162.clone())) | (__nm_blt(__nm_bsub(t_167.clone(), t_162.clone()), t_166.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*{"str.slice: range out of bounds"});
} else {
}
t_168 = (((__nm_btos(t_162.clone())) as u64)).wrapping_add(((__nm_btos(t_166.clone())) as u64));
if ((((((__nm_sbound(&*{v_153.as_str()}, ((__nm_btos(t_162.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{v_153.as_str()}, t_168)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.verification.lean_diff.lean_intents", &*{"str.slice: not on character boundaries"});
} else {
}
t_169 = __nm_sslice(&*{v_153}, ((__nm_btos(t_162)) as u64), ((__nm_btos(t_166)) as u64));
t_170 = Tstd_Tuple2_c93ae201 { f_0: t_160, f_1: t_169 };
r_171 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_170)) };
}
{ let __nm_s = r_171;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut t_172: Arc<String>;
let mut t_173: Tstd_Option_ac72a09a;
t_172 = __nm_cat(__nm_t6f27319779f91648(), &*{x_98});
t_173 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_172)) };
r_183 = Tstd_Tuple3_d1261013 { f_0: t_55.f_0, f_1: t_55.f_1, f_2: t_173 };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_174: Tstd_Tuple2_c93ae201;
let mut t_177: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_178: u8;
let mut r_182: Tstd_Tuple3_d1261013;
v_174 = __f0;
t_177 = { let __c0 = v_174.f_0.clone(); (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_verification_lean_diff_lean_inten_63c335e4_l_175(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_178 = k_std_array_any_2cbde623_u(t_177, t_55.f_0.clone());
if (t_178) != 0 {
let mut t_179: Tstd_Option_ac72a09a;
t_179 = __nm_ce976b50b3a22bcf2();
r_182 = Tstd_Tuple3_d1261013 { f_0: t_55.f_0, f_1: t_55.f_1, f_2: t_179 };
} else {
let mut t_180: Arc<Vec<Arc<String>>>;
let mut t_181: Tstd_Option_ac72a09a;
t_180 = { let mut __t = t_55.f_0; let __v = v_174.f_0; __nm_push("strata.verification.lean_diff.lean_intents", &mut __t, __v); __t };
t_181 = __nm_ce976b50b3a22bcf2();
r_182 = Tstd_Tuple3_d1261013 { f_0: t_180, f_1: t_55.f_1, f_2: t_181 };
}
r_183 = r_182;
}
_ => {
__nm_trap();
}
}
}
r_184 = r_183;
}
_ => {
__nm_trap();
}
}
}
r_185 = r_184;
}
r_186 = r_185;
return r_186;
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61(mut a0: u64) -> Arc<dyn Fn(Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_verification_lean_diff_Op>>| -> Arc<Vec<Tstrata_verification_lean_diff_Op>> { k_strata_verification_lean_diff_with_curso_cd68cd61_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>>>) };
}

pub fn k_strata_verification_lean_diff_with_curso_cd68cd61_l_0(mut cp_1: u64, mut a0: Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>> {
return k_strata_verification_lean_diff_with_curso_cd68cd61_u(cp_1, a0);
}

pub fn k_strata_verification_lean_diff_with_mine__92a42215(mut a0: u64) -> Arc<dyn Fn(Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_verification_lean_diff_Op>>| -> Arc<Vec<Tstrata_verification_lean_diff_Op>> { k_strata_verification_lean_diff_with_mine__92a42215_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>>>) };
}

pub fn k_strata_verification_lean_diff_with_mine__92a42215_l_0(mut cp_1: u64, mut a0: Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>> {
return k_strata_verification_lean_diff_with_mine__92a42215_u(cp_1, a0);
}

pub fn k_strata_verification_lean_diff_with_mine__92a42215_u(mut a0: u64, mut a1: Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>> {
let mut t_0: u64;
let mut x_1: Tstrata_verification_lean_diff_Lcg;
let mut t_2: Tstd_Tuple2_7557765a;
let mut t_3: u8;
let mut r_68: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
t_0 = ((a0) ^ (7883954004359735143u64));
x_1 = Tstrata_verification_lean_diff_Lcg { f_0: t_0 };
t_2 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(x_1, 3u64);
t_3 = (((t_2.f_0) == (0u64)) as u8);
if (t_3) != 0 {
r_68 = a1;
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
let mut x_51: Big;
let mut t_52: Big;
let mut x_53: Big;
let mut t_54: Big;
let mut t_55: Big;
let mut t_56: u64;
let mut t_57: Tstd_Tuple2_7557765a;
let mut t_58: Big;
let mut x_59: Big;
let mut t_60: Big;
let mut t_61: Big;
let mut t_62: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_63: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_64: Big;
let mut t_65: Big;
let mut t_66: Big;
let mut t_67: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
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
let mut t_24: Tstrata_verification_lean_diff_OpKind;
let mut t_25: Tstd_Option_dc91a3d8;
let mut t_26: Tstrata_verification_lean_diff_Op;
let mut x_27: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_28: Tstd_Tuple2_7557765a;
let mut t_29: u8;
let mut r_50: Tstd_Tuple2_47d8a419;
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
t_24 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C22(__nm_t6df77f0f44f5aea4(), t_17.f_0, r_22.f_0)) };
t_25 = __nm_c80391f55008301ea();
t_26 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_23.f_0, f_2: 1u64, f_3: t_24, f_4: t_25 };
x_27 = { let mut __t = t_11.f_1; let __v = t_26; __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_28 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_23.f_1, 3u64);
t_29 = (((t_28.f_0) == (0u64)) as u8);
if (t_29) != 0 {
let mut t_30: Tstd_Tuple2_7557765a;
let mut t_31: Tstd_Tuple2_6bb4b856;
let mut t_32: Tstd_Tuple2_7557765a;
let mut t_33: u64;
let mut t_34: Tstrata_verification_lean_diff_Caller;
let mut t_35: Arc<Vec<Tstd_Tuple2_c305c835>>;
let mut t_36: Arc<String>;
let mut t_37: Tstd_Tuple2_c305c835;
let mut t_38: Arc<Vec<Tstd_Tuple2_c305c835>>;
let mut t_39: Big;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: Tstd_Tuple2_c305c835;
let mut t_43: Arc<Vec<Tstd_Tuple2_c305c835>>;
let mut t_44: Tstd_Tuple2_c305c835;
let mut t_45: Arc<Vec<Tstd_Tuple2_c305c835>>;
let mut t_46: Tstrata_verification_lean_diff_OpKind;
let mut t_47: Tstd_Option_dc91a3d8;
let mut t_48: Tstrata_verification_lean_diff_Op;
let mut x_49: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
t_30 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_28.f_1, 3u64);
t_31 = k_strata_verification_lean_diff_word_3de29cea(t_30.f_1);
t_32 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_31.f_1, 9u64);
t_33 = (100u64).wrapping_add(t_30.f_0);
t_34 = Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(t_33)) };
t_35 = k_strata_verification_lean_diff_with_mine__92a42215_u_kde241c52();
t_36 = __nm_cat(__nm_t7758d07ebeaabd8f(), &*{t_31.f_0});
t_37 = Tstd_Tuple2_c305c835 { f_0: 1u64, f_1: t_36 };
t_38 = { let mut __t = t_35; let __v = t_37; __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_39 = __nm_bofu(((t_32.f_0) as u128));
t_40 = __nm_bdec(t_39);
t_41 = __nm_cat(__nm_t9a42244ea1bed26b(), &*{t_40});
t_42 = Tstd_Tuple2_c305c835 { f_0: 2u64, f_1: t_41 };
t_43 = { let mut __t = t_38; let __v = t_42; __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_44 = k_strata_verification_lean_diff_with_mine__92a42215_u_k05fd9035();
t_45 = { let mut __t = t_43; let __v = t_44; __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
t_46 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C0(t_45)) };
t_47 = __nm_c80391f55008301ea();
t_48 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_34, f_2: 1u64, f_3: t_46, f_4: t_47 };
x_49 = { let mut __t = x_27; let __v = t_48; __nm_push("strata.verification.lean_diff.with_mine_aggregates", &mut __t, __v); __t };
r_50 = Tstd_Tuple2_47d8a419 { f_0: t_32.f_1, f_1: x_49 };
} else {
r_50 = Tstd_Tuple2_47d8a419 { f_0: t_28.f_1, f_1: x_27 };
}
t_11 = Tstd_Tuple2_47d8a419 { f_0: r_50.f_0, f_1: r_50.f_1 };
t_13 = (t_13).wrapping_add(1u64);
}
x_51 = __nm_bofu((((a1.len() as u64)) as u128));
t_52 = Big::S(2i64);
if (__nm_beq(t_52.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.verification.lean_diff.with_mine_aggregates", &*{"division by zero"});
} else {
}
x_53 = __nm_bediv(x_51, t_52);
t_54 = Big::S(1i64);
t_55 = __nm_badd(x_53.clone(), t_54);
if (((__nm_blt(t_55.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_55.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_mine_aggregates", &*{"u64 out of range"});
} else {
}
t_56 = ((__nm_btos(t_55)) as u64);
t_57 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_11.f_0, t_56);
t_58 = __nm_bofu(((t_57.f_0) as u128));
x_59 = __nm_badd(x_53, t_58);
t_60 = Big::S(0i64);
t_61 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_60.clone(), Big::S(0i64))) | (((__nm_blt(x_59.clone(), Big::S(0i64))) | (((__nm_blt(t_61.clone(), t_60.clone())) | (__nm_blt(__nm_bsub(t_61.clone(), t_60.clone()), x_59.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.with_mine_aggregates", &*{"array: out of bounds"});
} else {
}
t_62 = __nm_arr_slice("strata.verification.lean_diff.with_mine_aggregates", a1.clone(), ((__nm_btos(t_60)) as u64), ((__nm_btos(x_59.clone())) as u64));
t_63 = k_std_array_concat_f8f7cdcc_u(t_62, t_11.f_1);
t_64 = __nm_bofu((((a1.len() as u64)) as u128));
t_65 = __nm_bsub(t_64, x_59.clone());
t_66 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(x_59.clone(), Big::S(0i64))) | (((__nm_blt(t_65.clone(), Big::S(0i64))) | (((__nm_blt(t_66.clone(), x_59.clone())) | (__nm_blt(__nm_bsub(t_66.clone(), x_59.clone()), t_65.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.with_mine_aggregates", &*{"array: out of bounds"});
} else {
}
t_67 = __nm_arr_slice("strata.verification.lean_diff.with_mine_aggregates", a1, ((__nm_btos(x_59)) as u64), ((__nm_btos(t_65)) as u64));
r_68 = k_std_array_concat_f8f7cdcc_u(t_63, t_67);
}
return r_68;
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5(mut a0: u64) -> Arc<dyn Fn(Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_verification_lean_diff_Op>>| -> Arc<Vec<Tstrata_verification_lean_diff_Op>> { k_strata_verification_lean_diff_with_query_63b756a5_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>>>) };
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_l_0(mut cp_1: u64, mut a0: Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>> {
return k_strata_verification_lean_diff_with_query_63b756a5_u(cp_1, a0);
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u(mut a0: u64, mut a1: Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>> {
let mut t_0: u64;
let mut x_1: Tstrata_verification_lean_diff_Lcg;
let mut t_2: Tstd_Tuple2_7557765a;
let mut t_3: u8;
let mut t_4: u8;
let mut r_167: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
t_0 = ((a0) ^ (8175552240897975398u64));
x_1 = Tstrata_verification_lean_diff_Lcg { f_0: t_0 };
t_2 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(x_1, 3u64);
t_3 = (((t_2.f_0.clone()) == (0u64)) as u8);
t_4 = ((t_3) ^ (1u8));
if (t_4) != 0 {
r_167 = a1;
} else {
r_167 = k_strata_verification_lean_diff_with_query_63b756a5_u_o0(t_2, a1);
}
return r_167;
}

fn k_strata_verification_lean_diff_with_query_63b756a5_u_k5ade8e93__nm_init() -> Arc<Vec<Tstrata_verification_lean_diff_Op>> {
return Arc::new(Vec::<Tstrata_verification_lean_diff_Op>::new());
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_k5ade8e93() -> Arc<Vec<Tstrata_verification_lean_diff_Op>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_diff_with_query_63b756a5_u_k5ade8e93, k_strata_verification_lean_diff_with_query_63b756a5_u_k5ade8e93__nm_init)) }

fn k_strata_verification_lean_diff_with_query_63b756a5_u_k79e6058b__nm_init() -> Tstrata_verification_lean_diff_Caller {
return Tstrata_verification_lean_diff_Caller { v: Arc::new(__nm_Tstrata_verification_lean_diff_Caller::C0(100u64)) };
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_k79e6058b() -> Tstrata_verification_lean_diff_Caller { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_diff_with_query_63b756a5_u_k79e6058b, k_strata_verification_lean_diff_with_query_63b756a5_u_k79e6058b__nm_init)) }

fn k_strata_verification_lean_diff_with_query_63b756a5_u_k911bd5cf__nm_init() -> Arc<Vec<Tstd_Tuple2_c305c835>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_c305c835>>;
let mut t_1: Tstd_Tuple2_c305c835;
t_0 = Arc::new(Vec::<Tstd_Tuple2_c305c835>::new());
t_1 = Tstd_Tuple2_c305c835 { f_0: 2u64, f_1: __nm_tdc3353b94535f6e6() };
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_k911bd5cf() -> Arc<Vec<Tstd_Tuple2_c305c835>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_diff_with_query_63b756a5_u_k911bd5cf, k_strata_verification_lean_diff_with_query_63b756a5_u_k911bd5cf__nm_init)) }

fn k_strata_verification_lean_diff_with_query_63b756a5_u_ka1cdc121__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_ka1cdc121() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_diff_with_query_63b756a5_u_ka1cdc121, k_strata_verification_lean_diff_with_query_63b756a5_u_ka1cdc121__nm_init)) }

fn k_strata_verification_lean_diff_with_query_63b756a5_u_kca5d4a28__nm_init() -> Arc<Vec<Tstd_Tuple2_c305c835>> {
return Arc::new(Vec::<Tstd_Tuple2_c305c835>::new());
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_kca5d4a28() -> Arc<Vec<Tstd_Tuple2_c305c835>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_verification_lean_diff_with_query_63b756a5_u_kca5d4a28, k_strata_verification_lean_diff_with_query_63b756a5_u_kca5d4a28__nm_init)) }

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_l_101(mut a0: Arc<String>) -> u8 {
return __nm_seq(&*{a0}, &*{"q_in_pair"});
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_l_17(mut a0: Arc<String>) -> Arc<String> {
return __nm_cat(__nm_t6c25b618c250ce0e(), &*{a0});
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_l_87(mut a0: Arc<String>) -> Arc<String> {
return __nm_cat(__nm_t3fecb6526c5db289(), &*{a0});
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_l_97(mut a0: Arc<String>) -> u8 {
return __nm_seq(&*{a0}, &*{"q_pair"});
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_o0(mut t_2: Tstd_Tuple2_7557765a, mut a1: Arc<Vec<Tstrata_verification_lean_diff_Op>>) -> Arc<Vec<Tstrata_verification_lean_diff_Op>> {
let mut t_5: Tstd_Tuple2_7557765a;
let mut t_6: u8;
let mut t_7: u8;
let mut r_13: Tstd_Tuple2_5718d8bf;
let mut x_14: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_15: Tstrata_verification_lean_diff_Caller;
let mut t_16: Tstd_Option_dc91a3d8;
let mut t_18: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_19: Arc<Vec<Arc<String>>>;
let mut t_20: u64;
let mut t_21: u64;
let mut t_23: Tstrata_verification_lean_diff_OpKind;
let mut t_24: Tstd_Option_dc91a3d8;
let mut t_25: Tstrata_verification_lean_diff_Op;
let mut x_26: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_27: Tstd_Tuple2_6bb4b856;
let mut t_28: Tstrata_verification_lean_diff_Caller;
let mut t_29: Big;
let mut t_30: Big;
let mut t_31: u8;
let mut r_35: Arc<String>;
let mut t_36: Arc<Vec<Arc<String>>>;
let mut t_37: Arc<String>;
let mut t_38: Arc<Vec<Arc<String>>>;
let mut t_39: Tstrata_verification_lean_diff_OpKind;
let mut t_40: Tstd_Option_dc91a3d8;
let mut t_41: Tstrata_verification_lean_diff_Op;
let mut x_42: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_43: Tstd_Tuple2_6bb4b856;
let mut t_44: Tstd_Tuple2_7557765a;
let mut t_45: Big;
let mut t_46: u64;
let mut t_47: Big;
let mut t_48: Arc<Vec<Big>>;
let mut t_49: Tstd_Tuple2_47d8a419;
let mut t_50: Tstd_Tuple2_47d8a419;
let mut t_52: u64;
let mut t_53: u64;
let mut t_73: Tstd_Tuple2_7557765a;
let mut t_74: u8;
let mut r_84: Tstd_Tuple2_47d8a419;
let mut t_85: Tstrata_verification_lean_diff_Caller;
let mut t_86: Tstd_Option_dc91a3d8;
let mut t_88: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_89: Arc<Vec<Arc<String>>>;
let mut t_90: u64;
let mut t_91: u64;
let mut t_93: Tstrata_verification_lean_diff_OpKind;
let mut t_94: Tstd_Option_dc91a3d8;
let mut t_95: Tstrata_verification_lean_diff_Op;
let mut x_96: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_98: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_99: u8;
let mut r_110: Tstd_Tuple3_544b0e92;
let mut t_111: Tstd_Tuple2_7557765a;
let mut t_112: Big;
let mut t_113: u64;
let mut t_114: Big;
let mut t_115: Arc<Vec<Big>>;
let mut t_116: Tstd_Tuple2_47d8a419;
let mut t_117: Tstd_Tuple2_47d8a419;
let mut t_119: u64;
let mut t_120: u64;
let mut t_145: Tstrata_verification_lean_diff_Caller;
let mut t_146: Tstrata_verification_lean_diff_OpKind;
let mut t_147: Tstd_Option_dc91a3d8;
let mut t_148: Tstrata_verification_lean_diff_Op;
let mut x_149: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut x_150: Big;
let mut t_151: Big;
let mut x_152: Big;
let mut t_153: Big;
let mut t_154: Big;
let mut t_155: u64;
let mut t_156: Tstd_Tuple2_7557765a;
let mut t_157: Big;
let mut x_158: Big;
let mut t_159: Big;
let mut t_160: Big;
let mut t_161: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_162: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut t_163: Big;
let mut t_164: Big;
let mut t_165: Big;
let mut t_166: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut r_167: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
t_5 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_2.f_1, 3u64);
t_6 = (((t_5.f_0.clone()) == (0u64)) as u8);
t_7 = ((t_6) ^ (1u8));
if (t_7) != 0 {
let mut t_8: Arc<Vec<Arc<String>>>;
t_8 = k_strata_verification_lean_diff_PAIR_QUERI_5b8554fc(0u8);
r_13 = Tstd_Tuple2_5718d8bf { f_0: t_8, f_1: t_5.f_1 };
} else {
r_13 = k_strata_verification_lean_diff_with_query_63b756a5_u_o1(t_5);
}
x_14 = k_strata_verification_lean_diff_with_query_63b756a5_u_k5ade8e93();
t_15 = k_strata_verification_lean_diff_with_query_63b756a5_u_k79e6058b();
t_16 = __nm_c80391f55008301ea();
t_18 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_verification_lean_diff_with_query_63b756a5_u_l_17(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_19 = Arc::new(Vec::<Arc<String>>::new());
t_20 = 0u64;
t_21 = (r_13.f_0.len() as u64);
'l_L_22: loop {
__nm_tick("strata.verification.lean_diff.with_query_changes");
if ((((t_20) >= (t_21)) as u8)) != 0 {
break 'l_L_22;
} else {
}
{ let __v = (&*(t_18.clone()))(r_13.f_0[__nm_ix(t_20)].clone()); __nm_push("strata.verification.lean_diff.with_query_changes", &mut t_19, __v); }
t_20 = (t_20).wrapping_add(1u64);
}
t_23 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C18(t_16, 1u8, t_19)) };
t_24 = __nm_c80391f55008301ea();
t_25 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_15, f_2: 1u64, f_3: t_23, f_4: t_24 };
x_26 = { let mut __t = x_14; let __v = t_25; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_27 = k_strata_verification_lean_diff_word_3de29cea(r_13.f_1.clone());
t_28 = k_strata_verification_lean_diff_with_query_63b756a5_u_k79e6058b();
t_29 = Big::S(0i64);
t_30 = __nm_bofu((((r_13.f_0.len() as u64)) as u128));
t_31 = __nm_blt(t_29, t_30);
if (t_31) != 0 {
r_35 = k_strata_verification_lean_diff_with_query_63b756a5_u_o2(r_13.clone());
} else {
let mut r_34: Arc<String>;
__nm_fail("strata.verification.lean_diff.with_query_changes", &*{"index out of bounds"});
r_35 = r_34;
}
t_36 = k_strata_verification_lean_diff_with_query_63b756a5_u_ka1cdc121();
t_37 = __nm_cat(__nm_t7ce41a16c4109507(), &*{t_27.f_0});
t_38 = { let mut __t = t_36; let __v = t_37; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_39 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C20(r_35, t_38)) };
t_40 = __nm_c80391f55008301ea();
t_41 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_28, f_2: 1u64, f_3: t_39, f_4: t_40 };
x_42 = { let mut __t = x_26; let __v = t_41; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_43 = k_strata_verification_lean_diff_word_3de29cea(t_27.f_1);
t_44 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_43.f_1.clone(), 4u64);
t_45 = Big::S(0i64);
t_46 = (1u64).wrapping_add(t_44.f_0);
t_47 = __nm_bofu(((t_46) as u128));
t_48 = k_std_array_range_b5e8a0dd_u(t_45, t_47);
t_49 = Tstd_Tuple2_47d8a419 { f_0: t_44.f_1, f_1: x_42 };
t_50 = t_49;
t_52 = 0u64;
t_53 = (t_48.len() as u64);
'l_L_54: loop {
__nm_tick("strata.verification.lean_diff.with_query_changes");
let mut t_51: Big;
let mut t_55: Tstd_Tuple2_7557765a;
let mut t_56: u8;
let mut r_61: Tstd_Tuple2_6bb4b856;
let mut t_62: Tstrata_verification_lean_diff_Caller;
let mut t_63: Arc<Vec<Tstd_Tuple2_c305c835>>;
let mut t_64: Arc<String>;
let mut t_65: Tstd_Tuple2_c305c835;
let mut t_66: Arc<Vec<Tstd_Tuple2_c305c835>>;
let mut t_67: Tstd_Tuple2_c305c835;
let mut t_68: Arc<Vec<Tstd_Tuple2_c305c835>>;
let mut t_69: Tstrata_verification_lean_diff_OpKind;
let mut t_70: Tstd_Option_dc91a3d8;
let mut t_71: Tstrata_verification_lean_diff_Op;
let mut x_72: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
if ((((t_52) >= (t_53)) as u8)) != 0 {
break 'l_L_54;
} else {
}
t_51 = t_48[__nm_ix(t_52)].clone();
t_55 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_50.f_0, 5u64);
t_56 = (((t_55.f_0.clone()) == (0u64)) as u8);
if (t_56) != 0 {
r_61 = Tstd_Tuple2_6bb4b856 { f_0: __nm_t6ddbb70841566b0d(), f_1: t_55.f_1 };
} else {
r_61 = k_strata_verification_lean_diff_with_query_63b756a5_u_o3(t_55);
}
t_62 = k_strata_verification_lean_diff_with_query_63b756a5_u_k79e6058b();
t_63 = k_strata_verification_lean_diff_with_query_63b756a5_u_kca5d4a28();
t_64 = __nm_cat(__nm_t7758d07ebeaabd8f(), &*{t_43.f_0.as_str()});
t_65 = Tstd_Tuple2_c305c835 { f_0: 1u64, f_1: t_64 };
t_66 = { let mut __t = t_63; let __v = t_65; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_67 = Tstd_Tuple2_c305c835 { f_0: 2u64, f_1: r_61.f_0 };
t_68 = { let mut __t = t_66; let __v = t_67; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_69 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C0(t_68)) };
t_70 = __nm_c80391f55008301ea();
t_71 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_62, f_2: 1u64, f_3: t_69, f_4: t_70 };
x_72 = { let mut __t = t_50.f_1; let __v = t_71; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_50 = Tstd_Tuple2_47d8a419 { f_0: r_61.f_1, f_1: x_72 };
t_52 = (t_52).wrapping_add(1u64);
}
t_73 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_50.f_0.clone(), 2u64);
t_74 = (((t_73.f_0.clone()) == (0u64)) as u8);
if (t_74) != 0 {
r_84 = k_strata_verification_lean_diff_with_query_63b756a5_u_o4(t_73, t_50);
} else {
r_84 = Tstd_Tuple2_47d8a419 { f_0: t_73.f_1, f_1: t_50.f_1 };
}
t_85 = k_strata_verification_lean_diff_with_query_63b756a5_u_k79e6058b();
t_86 = __nm_c80391f55008301ea();
t_88 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_verification_lean_diff_with_query_63b756a5_u_l_87(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_89 = Arc::new(Vec::<Arc<String>>::new());
t_90 = 0u64;
t_91 = (r_13.f_0.len() as u64);
'l_L_92: loop {
__nm_tick("strata.verification.lean_diff.with_query_changes");
if ((((t_90) >= (t_91)) as u8)) != 0 {
break 'l_L_92;
} else {
}
{ let __v = (&*(t_88.clone()))(r_13.f_0[__nm_ix(t_90)].clone()); __nm_push("strata.verification.lean_diff.with_query_changes", &mut t_89, __v); }
t_90 = (t_90).wrapping_add(1u64);
}
t_93 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C18(t_86, 1u8, t_89)) };
t_94 = __nm_c80391f55008301ea();
t_95 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_85, f_2: 1u64, f_3: t_93, f_4: t_94 };
x_96 = { let mut __t = r_84.f_1.clone(); let __v = t_95; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_98 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_verification_lean_diff_with_query_63b756a5_u_l_97(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_99 = k_std_array_any_2cbde623_u(t_98, r_13.f_0.clone());
if (t_99) != 0 {
let mut t_100: Arc<String>;
t_100 = __nm_cat(__nm_t7ce41a16c4109507(), &*{t_43.f_0});
r_110 = Tstd_Tuple3_544b0e92 { f_0: __nm_tc63e88ae08a9c426(), f_1: t_100, f_2: r_84.f_0 };
} else {
r_110 = k_strata_verification_lean_diff_with_query_63b756a5_u_o5(r_13, r_84, t_43);
}
t_111 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(r_110.f_2.clone(), 3u64);
t_112 = Big::S(0i64);
t_113 = (2u64).wrapping_add(t_111.f_0);
t_114 = __nm_bofu(((t_113) as u128));
t_115 = k_std_array_range_b5e8a0dd_u(t_112, t_114);
t_116 = Tstd_Tuple2_47d8a419 { f_0: t_111.f_1, f_1: x_96 };
t_117 = t_116;
t_119 = 0u64;
t_120 = (t_115.len() as u64);
'l_L_121: loop {
__nm_tick("strata.verification.lean_diff.with_query_changes");
let mut t_118: Big;
let mut t_122: Tstd_Tuple2_7557765a;
let mut t_123: Big;
let mut t_124: u8;
let mut r_138: Arc<Vec<Arc<String>>>;
let mut x_139: Arc<Vec<Arc<String>>>;
let mut t_140: Tstrata_verification_lean_diff_Caller;
let mut t_141: Tstrata_verification_lean_diff_OpKind;
let mut t_142: Tstd_Option_dc91a3d8;
let mut t_143: Tstrata_verification_lean_diff_Op;
let mut x_144: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
if ((((t_119) >= (t_120)) as u8)) != 0 {
break 'l_L_121;
} else {
}
t_118 = t_115[__nm_ix(t_119)].clone();
t_122 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_117.f_0, 3u64);
t_123 = Big::S(0i64);
t_124 = __nm_blt(t_123, t_118);
if (t_124) != 0 {
r_138 = k_strata_verification_lean_diff_with_query_63b756a5_u_o6(r_110.clone(), t_122.clone());
} else {
r_138 = k_strata_verification_lean_diff_with_query_63b756a5_u_o7(r_110.clone(), t_122.clone());
}
x_139 = r_138;
t_140 = k_strata_verification_lean_diff_with_query_63b756a5_u_k79e6058b();
t_141 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C20(r_110.f_0.clone(), x_139)) };
t_142 = __nm_c80391f55008301ea();
t_143 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_140, f_2: 1u64, f_3: t_141, f_4: t_142 };
x_144 = { let mut __t = t_117.f_1; let __v = t_143; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_117 = Tstd_Tuple2_47d8a419 { f_0: t_122.f_1, f_1: x_144 };
t_119 = (t_119).wrapping_add(1u64);
}
t_145 = k_strata_verification_lean_diff_with_query_63b756a5_u_k79e6058b();
t_146 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C31(r_110.f_0)) };
t_147 = __nm_c80391f55008301ea();
t_148 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_145, f_2: 1u64, f_3: t_146, f_4: t_147 };
x_149 = { let mut __t = t_117.f_1; let __v = t_148; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
x_150 = __nm_bofu((((a1.len() as u64)) as u128));
t_151 = Big::S(2i64);
if (__nm_beq(t_151.clone(), Big::S(0i64))) != 0 {
__nm_fail("strata.verification.lean_diff.with_query_changes", &*{"division by zero"});
} else {
}
x_152 = __nm_bediv(x_150, t_151);
t_153 = Big::S(1i64);
t_154 = __nm_badd(x_152.clone(), t_153);
if (((__nm_blt(t_154.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_154.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_query_changes", &*{"u64 out of range"});
} else {
}
t_155 = ((__nm_btos(t_154)) as u64);
t_156 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_117.f_0, t_155);
t_157 = __nm_bofu(((t_156.f_0) as u128));
x_158 = __nm_badd(x_152, t_157);
t_159 = Big::S(0i64);
t_160 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_159.clone(), Big::S(0i64))) | (((__nm_blt(x_158.clone(), Big::S(0i64))) | (((__nm_blt(t_160.clone(), t_159.clone())) | (__nm_blt(__nm_bsub(t_160.clone(), t_159.clone()), x_158.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.with_query_changes", &*{"array: out of bounds"});
} else {
}
t_161 = __nm_arr_slice("strata.verification.lean_diff.with_query_changes", a1.clone(), ((__nm_btos(t_159)) as u64), ((__nm_btos(x_158.clone())) as u64));
t_162 = k_std_array_concat_f8f7cdcc_u(t_161, x_149);
t_163 = __nm_bofu((((a1.len() as u64)) as u128));
t_164 = __nm_bsub(t_163, x_158.clone());
t_165 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(x_158.clone(), Big::S(0i64))) | (((__nm_blt(t_164.clone(), Big::S(0i64))) | (((__nm_blt(t_165.clone(), x_158.clone())) | (__nm_blt(__nm_bsub(t_165.clone(), x_158.clone()), t_164.clone())))))))) != 0 {
__nm_fail("strata.verification.lean_diff.with_query_changes", &*{"array: out of bounds"});
} else {
}
t_166 = __nm_arr_slice("strata.verification.lean_diff.with_query_changes", a1, ((__nm_btos(x_158)) as u64), ((__nm_btos(t_164)) as u64));
r_167 = k_std_array_concat_f8f7cdcc_u(t_162, t_166);
return r_167;
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_o1(mut t_5: Tstd_Tuple2_7557765a) -> Tstd_Tuple2_5718d8bf {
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

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_o2(mut r_13: Tstd_Tuple2_5718d8bf) -> Arc<String> {
let mut t_32: Big;
let mut t_33: Big;
let mut r_35: Arc<String>;
t_32 = Big::S(0i64);
t_33 = __nm_bofu((((r_13.f_0.len() as u64)) as u128));
if (((__nm_blt(t_32.clone(), Big::S(0i64))) | (__nm_ble(t_33, t_32.clone())))) != 0 {
__nm_fail("strata.verification.lean_diff.with_query_changes", &*{"array: out of bounds"});
} else {
}
r_35 = {r_13.f_0}[__nm_ix(((__nm_btos(t_32)) as u64))].clone();
return r_35;
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_o3(mut t_55: Tstd_Tuple2_7557765a) -> Tstd_Tuple2_6bb4b856 {
let mut t_57: Tstd_Tuple2_7557765a;
let mut t_58: Big;
let mut t_59: Arc<String>;
let mut t_60: Arc<String>;
let mut r_61: Tstd_Tuple2_6bb4b856;
t_57 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_55.f_1, 8u64);
t_58 = __nm_bofu(((t_57.f_0) as u128));
t_59 = __nm_bdec(t_58);
t_60 = __nm_cat(__nm_t9a42244ea1bed26b(), &*{t_59});
r_61 = Tstd_Tuple2_6bb4b856 { f_0: t_60, f_1: t_57.f_1 };
return r_61;
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_o4(mut t_73: Tstd_Tuple2_7557765a, mut t_50: Tstd_Tuple2_47d8a419) -> Tstd_Tuple2_47d8a419 {
let mut t_75: Tstd_Tuple2_7557765a;
let mut t_76: Tstrata_verification_lean_diff_Caller;
let mut t_77: u64;
let mut t_78: Tstd_Option_dc91a3d8;
let mut t_79: Arc<Vec<Tstd_Tuple2_c305c835>>;
let mut t_80: Tstrata_verification_lean_diff_OpKind;
let mut t_81: Tstd_Option_dc91a3d8;
let mut t_82: Tstrata_verification_lean_diff_Op;
let mut x_83: Arc<Vec<Tstrata_verification_lean_diff_Op>>;
let mut r_84: Tstd_Tuple2_47d8a419;
t_75 = k_strata_verification_lean_diff_Lcg_below_783ac64c_u(t_73.f_1, 8u64);
t_76 = k_strata_verification_lean_diff_with_query_63b756a5_u_k79e6058b();
t_77 = (1u64).wrapping_add(t_75.f_0);
t_78 = __nm_c80391f55008301ea();
t_79 = k_strata_verification_lean_diff_with_query_63b756a5_u_k911bd5cf();
t_80 = Tstrata_verification_lean_diff_OpKind { v: Arc::new(__nm_Tstrata_verification_lean_diff_OpKind::C2(t_77, t_78, t_79)) };
t_81 = __nm_c80391f55008301ea();
t_82 = Tstrata_verification_lean_diff_Op { f_0: 1u64, f_1: t_76, f_2: 1u64, f_3: t_80, f_4: t_81 };
x_83 = { let mut __t = t_50.f_1; let __v = t_82; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
r_84 = Tstd_Tuple2_47d8a419 { f_0: t_75.f_1, f_1: x_83 };
return r_84;
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_o5(mut r_13: Tstd_Tuple2_5718d8bf, mut r_84: Tstd_Tuple2_47d8a419, mut t_43: Tstd_Tuple2_6bb4b856) -> Tstd_Tuple3_544b0e92 {
let mut t_102: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_103: u8;
let mut r_109: Tstd_Tuple3_544b0e92;
let mut r_110: Tstd_Tuple3_544b0e92;
t_102 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_verification_lean_diff_with_query_63b756a5_u_l_101(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_103 = k_std_array_any_2cbde623_u(t_102, r_13.f_0);
if (t_103) != 0 {
let mut t_104: Tstd_Tuple2_6bb4b856;
let mut t_105: Arc<String>;
let mut t_106: Arc<String>;
let mut t_107: Arc<String>;
t_104 = k_strata_verification_lean_diff_word_3de29cea(r_84.f_0);
t_105 = __nm_cat(__nm_te13ce6cca7799c56(), &*{t_43.f_0});
t_106 = __nm_cat(t_105, &*{",s:"});
t_107 = __nm_cat(t_106, &*{t_104.f_0});
r_109 = Tstd_Tuple3_544b0e92 { f_0: __nm_t36f37641e708b880(), f_1: t_107, f_2: t_104.f_1 };
} else {
let mut t_108: Arc<String>;
t_108 = __nm_cat(__nm_te13ce6cca7799c56(), &*{t_43.f_0});
r_109 = Tstd_Tuple3_544b0e92 { f_0: __nm_tb5586069e069a165(), f_1: t_108, f_2: r_84.f_0 };
}
r_110 = r_109;
return r_110;
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_o6(mut r_110: Tstd_Tuple3_544b0e92, mut t_122: Tstd_Tuple2_7557765a) -> Arc<Vec<Arc<String>>> {
let mut t_125: Arc<Vec<Arc<String>>>;
let mut t_126: Arc<Vec<Arc<String>>>;
let mut t_127: u64;
let mut t_128: Big;
let mut t_129: Arc<String>;
let mut t_130: Arc<String>;
let mut t_131: Arc<Vec<Arc<String>>>;
let mut r_138: Arc<Vec<Arc<String>>>;
t_125 = k_strata_verification_lean_diff_with_query_63b756a5_u_ka1cdc121();
t_126 = { let mut __t = t_125; let __v = r_110.f_1; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_127 = (1u64).wrapping_add(t_122.f_0);
t_128 = __nm_bofu(((t_127) as u128));
t_129 = __nm_bdec(t_128);
t_130 = __nm_cat(__nm_tef0935412cdf1c36(), &*{t_129});
t_131 = { let mut __t = t_126; let __v = t_130; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
r_138 = { let mut __t = t_131; let __v = __nm_t95082bb4bf1215c0(); __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
return r_138;
}

pub fn k_strata_verification_lean_diff_with_query_63b756a5_u_o7(mut r_110: Tstd_Tuple3_544b0e92, mut t_122: Tstd_Tuple2_7557765a) -> Arc<Vec<Arc<String>>> {
let mut t_132: Arc<Vec<Arc<String>>>;
let mut t_133: Arc<Vec<Arc<String>>>;
let mut t_134: u64;
let mut t_135: Big;
let mut t_136: Arc<String>;
let mut t_137: Arc<String>;
let mut r_138: Arc<Vec<Arc<String>>>;
t_132 = k_strata_verification_lean_diff_with_query_63b756a5_u_ka1cdc121();
t_133 = { let mut __t = t_132; let __v = r_110.f_1; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
t_134 = (1u64).wrapping_add(t_122.f_0);
t_135 = __nm_bofu(((t_134) as u128));
t_136 = __nm_bdec(t_135);
t_137 = __nm_cat(__nm_tef0935412cdf1c36(), &*{t_136});
r_138 = { let mut __t = t_133; let __v = t_137; __nm_push("strata.verification.lean_diff.with_query_changes", &mut __t, __v); __t };
return r_138;
}

struct __nm_Ks {
__nm_c144fb41293019ffb: std::cell::RefCell<Option<Tstd_Option_28373926>>,
__nm_c80391f55008301ea: std::cell::RefCell<Option<Tstd_Option_dc91a3d8>>,
__nm_ce976b50b3a22bcf2: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
__nm_t0b87c58f31d0a4e3: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1cbe2c3134e0ac8e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t342967f5872e9640: std::cell::RefCell<Option<Arc<String>>>,
__nm_t36bb1db124ed52b3: std::cell::RefCell<Option<Arc<String>>>,
__nm_t36f37641e708b880: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3776096e9733584b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3fecb6526c5db289: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6c25b618c250ce0e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6ddbb70841566b0d: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6df77f0f44f5aea4: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6f27319779f91648: std::cell::RefCell<Option<Arc<String>>>,
__nm_t73911ad8ece7ed68: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7758d07ebeaabd8f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7ce41a16c4109507: std::cell::RefCell<Option<Arc<String>>>,
__nm_t95082bb4bf1215c0: std::cell::RefCell<Option<Arc<String>>>,
__nm_t95894f935b85852a: std::cell::RefCell<Option<Arc<String>>>,
__nm_t962954e22e43437a: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9a42244ea1bed26b: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta3f27f105bc81e10: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb5586069e069a165: std::cell::RefCell<Option<Arc<String>>>,
__nm_tbf6e4ddcec3b2d10: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc63e88ae08a9c426: std::cell::RefCell<Option<Arc<String>>>,
__nm_td7c36502e97d5e8c: std::cell::RefCell<Option<Arc<String>>>,
__nm_tdc3353b94535f6e6: std::cell::RefCell<Option<Arc<String>>>,
__nm_te0d4cce36e9b9b3f: std::cell::RefCell<Option<Arc<String>>>,
__nm_te13ce6cca7799c56: std::cell::RefCell<Option<Arc<String>>>,
__nm_tef0935412cdf1c36: std::cell::RefCell<Option<Arc<String>>>,
k_strata_verification_lean_diff_PAIR_QUERI_5b8554fc_k2331f4db: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_verification_lean_diff_lean_inten_63c335e4_k049665ff: std::cell::RefCell<Option<Tstd_Tuple2_df812b3d>>,
k_strata_verification_lean_diff_lean_inten_63c335e4_k1ede2448: std::cell::RefCell<Option<Tstrata_types_Result_e190b6db>>,
k_strata_verification_lean_diff_lean_inten_63c335e4_k1ee948a1: std::cell::RefCell<Option<Tstrata_types_Result_e190b6db>>,
k_strata_verification_lean_diff_lean_inten_63c335e4_k70b7f7cd: std::cell::RefCell<Option<Tstd_Tuple2_c0727e14>>,
k_strata_verification_lean_diff_lean_inten_63c335e4_k72deb7e7: std::cell::RefCell<Option<Tstd_Tuple3_d1261013>>,
k_strata_verification_lean_diff_lean_inten_63c335e4_k93951ad3: std::cell::RefCell<Option<Tstrata_types_Result_e190b6db>>,
k_strata_verification_lean_diff_lean_inten_63c335e4_ka6e84f7c: std::cell::RefCell<Option<Arc<Vec<Big>>>>,
k_strata_verification_lean_diff_lean_inten_63c335e4_ka78f00c9: std::cell::RefCell<Option<Tstd_Tuple2_c93ae201>>,
k_strata_verification_lean_diff_with_query_63b756a5_u_k5ade8e93: std::cell::RefCell<Option<Arc<Vec<Tstrata_verification_lean_diff_Op>>>>,
k_strata_verification_lean_diff_with_query_63b756a5_u_k79e6058b: std::cell::RefCell<Option<Tstrata_verification_lean_diff_Caller>>,
k_strata_verification_lean_diff_with_query_63b756a5_u_k911bd5cf: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_c305c835>>>>,
k_strata_verification_lean_diff_with_query_63b756a5_u_ka1cdc121: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_verification_lean_diff_with_query_63b756a5_u_kca5d4a28: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_c305c835>>>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_c144fb41293019ffb: std::cell::RefCell::new(None), __nm_c80391f55008301ea: std::cell::RefCell::new(None), __nm_ce976b50b3a22bcf2: std::cell::RefCell::new(None), __nm_t0b87c58f31d0a4e3: std::cell::RefCell::new(None), __nm_t1cbe2c3134e0ac8e: std::cell::RefCell::new(None), __nm_t342967f5872e9640: std::cell::RefCell::new(None), __nm_t36bb1db124ed52b3: std::cell::RefCell::new(None), __nm_t36f37641e708b880: std::cell::RefCell::new(None), __nm_t3776096e9733584b: std::cell::RefCell::new(None), __nm_t3fecb6526c5db289: std::cell::RefCell::new(None), __nm_t6c25b618c250ce0e: std::cell::RefCell::new(None), __nm_t6ddbb70841566b0d: std::cell::RefCell::new(None), __nm_t6df77f0f44f5aea4: std::cell::RefCell::new(None), __nm_t6f27319779f91648: std::cell::RefCell::new(None), __nm_t73911ad8ece7ed68: std::cell::RefCell::new(None), __nm_t7758d07ebeaabd8f: std::cell::RefCell::new(None), __nm_t7ce41a16c4109507: std::cell::RefCell::new(None), __nm_t95082bb4bf1215c0: std::cell::RefCell::new(None), __nm_t95894f935b85852a: std::cell::RefCell::new(None), __nm_t962954e22e43437a: std::cell::RefCell::new(None), __nm_t9a42244ea1bed26b: std::cell::RefCell::new(None), __nm_ta3f27f105bc81e10: std::cell::RefCell::new(None), __nm_tb5586069e069a165: std::cell::RefCell::new(None), __nm_tbf6e4ddcec3b2d10: std::cell::RefCell::new(None), __nm_tc63e88ae08a9c426: std::cell::RefCell::new(None), __nm_td7c36502e97d5e8c: std::cell::RefCell::new(None), __nm_tdc3353b94535f6e6: std::cell::RefCell::new(None), __nm_te0d4cce36e9b9b3f: std::cell::RefCell::new(None), __nm_te13ce6cca7799c56: std::cell::RefCell::new(None), __nm_tef0935412cdf1c36: std::cell::RefCell::new(None), k_strata_verification_lean_diff_PAIR_QUERI_5b8554fc_k2331f4db: std::cell::RefCell::new(None), k_strata_verification_lean_diff_lean_inten_63c335e4_k049665ff: std::cell::RefCell::new(None), k_strata_verification_lean_diff_lean_inten_63c335e4_k1ede2448: std::cell::RefCell::new(None), k_strata_verification_lean_diff_lean_inten_63c335e4_k1ee948a1: std::cell::RefCell::new(None), k_strata_verification_lean_diff_lean_inten_63c335e4_k70b7f7cd: std::cell::RefCell::new(None), k_strata_verification_lean_diff_lean_inten_63c335e4_k72deb7e7: std::cell::RefCell::new(None), k_strata_verification_lean_diff_lean_inten_63c335e4_k93951ad3: std::cell::RefCell::new(None), k_strata_verification_lean_diff_lean_inten_63c335e4_ka6e84f7c: std::cell::RefCell::new(None), k_strata_verification_lean_diff_lean_inten_63c335e4_ka78f00c9: std::cell::RefCell::new(None), k_strata_verification_lean_diff_with_query_63b756a5_u_k5ade8e93: std::cell::RefCell::new(None), k_strata_verification_lean_diff_with_query_63b756a5_u_k79e6058b: std::cell::RefCell::new(None), k_strata_verification_lean_diff_with_query_63b756a5_u_k911bd5cf: std::cell::RefCell::new(None), k_strata_verification_lean_diff_with_query_63b756a5_u_ka1cdc121: std::cell::RefCell::new(None), k_strata_verification_lean_diff_with_query_63b756a5_u_kca5d4a28: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_c144fb41293019ffb() -> Tstd_Option_28373926 { __NM_KS.with(|k| __nm_kget(&k.__nm_c144fb41293019ffb, || Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) })) }
#[inline]
fn __nm_c80391f55008301ea() -> Tstd_Option_dc91a3d8 { __NM_KS.with(|k| __nm_kget(&k.__nm_c80391f55008301ea, || Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) })) }
#[inline]
fn __nm_ce976b50b3a22bcf2() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.__nm_ce976b50b3a22bcf2, || Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) })) }
#[inline]
fn __nm_t0b87c58f31d0a4e3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0b87c58f31d0a4e3, || Arc::new(String::from("parseOp has no `match rest with`")))) }
#[inline]
fn __nm_t1cbe2c3134e0ac8e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1cbe2c3134e0ac8e, || Arc::new(String::from("[")))) }
#[inline]
fn __nm_t342967f5872e9640() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t342967f5872e9640, || Arc::new(String::from("\"")))) }
#[inline]
fn __nm_t36bb1db124ed52b3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t36bb1db124ed52b3, || Arc::new(String::from("|")))) }
#[inline]
fn __nm_t36f37641e708b880() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t36f37641e708b880, || Arc::new(String::from("q_in_pair")))) }
#[inline]
fn __nm_t3776096e9733584b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3776096e9733584b, || Arc::new(String::from("")))) }
#[inline]
fn __nm_t3fecb6526c5db289() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3fecb6526c5db289, || Arc::new(String::from("define-query ")))) }
#[inline]
fn __nm_t6c25b618c250ce0e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6c25b618c250ce0e, || Arc::new(String::from("remove-query ")))) }
#[inline]
fn __nm_t6ddbb70841566b0d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6ddbb70841566b0d, || Arc::new(String::from("n")))) }
#[inline]
fn __nm_t6df77f0f44f5aea4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6df77f0f44f5aea4, || Arc::new(String::from("q_mine_agg")))) }
#[inline]
fn __nm_t6f27319779f91648() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6f27319779f91648, || Arc::new(String::from("cannot read the intent of this parseOp arm: ")))) }
#[inline]
fn __nm_t73911ad8ece7ed68() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t73911ad8ece7ed68, || Arc::new(String::from("no intent arms found in parseOp")))) }
#[inline]
fn __nm_t7758d07ebeaabd8f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7758d07ebeaabd8f, || Arc::new(String::from("s:")))) }
#[inline]
fn __nm_t7ce41a16c4109507() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7ce41a16c4109507, || Arc::new(String::from("name=s:")))) }
#[inline]
fn __nm_t95082bb4bf1215c0() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t95082bb4bf1215c0, || Arc::new(String::from("cursor=next")))) }
#[inline]
fn __nm_t95894f935b85852a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t95894f935b85852a, || Arc::new(String::from("def parseOp")))) }
#[inline]
fn __nm_t962954e22e43437a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t962954e22e43437a, || Arc::new(String::from("match rest with")))) }
#[inline]
fn __nm_t9a42244ea1bed26b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9a42244ea1bed26b, || Arc::new(String::from("i:")))) }
#[inline]
fn __nm_ta3f27f105bc81e10() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta3f27f105bc81e10, || Arc::new(String::from("\u{d}")))) }
#[inline]
fn __nm_tb5586069e069a165() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb5586069e069a165, || Arc::new(String::from("q_in_pair_desc")))) }
#[inline]
fn __nm_tbf6e4ddcec3b2d10() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tbf6e4ddcec3b2d10, || Arc::new(String::from("def ")))) }
#[inline]
fn __nm_tc63e88ae08a9c426() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc63e88ae08a9c426, || Arc::new(String::from("q_pair")))) }
#[inline]
fn __nm_td7c36502e97d5e8c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td7c36502e97d5e8c, || Arc::new(String::from("_")))) }
#[inline]
fn __nm_tdc3353b94535f6e6() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tdc3353b94535f6e6, || Arc::new(String::from("i:3")))) }
#[inline]
fn __nm_te0d4cce36e9b9b3f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te0d4cce36e9b9b3f, || Arc::new(String::from("Main.lean has no parseOp")))) }
#[inline]
fn __nm_te13ce6cca7799c56() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te13ce6cca7799c56, || Arc::new(String::from("names=l:s:")))) }
#[inline]
fn __nm_tef0935412cdf1c36() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tef0935412cdf1c36, || Arc::new(String::from("page=")))) }

