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
use nmv_std_int::*;
use nmv_std_set::*;
use nmv_std_utf8::*;
use nmv_strata_types_1::*;
use nmv_strata_types_2::*;
use nmv_strata_types_3::*;

pub fn k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8(mut a0: u8) -> Arc<String> {
return k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8_k0744676b();
}

fn k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8_k0744676b__nm_init() -> Arc<String> {
return Arc::new(String::from("segments-define"));
}

pub fn k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8_k0744676b() -> Arc<String> { __nm_konst(1834742089638710807u64, "k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8_k0744676b", k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8_k0744676b__nm_init) }

pub fn k_strata_kernel_segments_derive_segment_id_5a47b808_u(mut a0: Tstrata_types_TenantId, mut a1: Tstrata_types_SegmentKey) -> Tstrata_types_SegmentId {
let mut t_0: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut x_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut x_8: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_9: Big = Big::default();
let mut t_22: Arc<dyn Fn(Big) -> u8> = (Arc::new(|_p0: Big| -> u8 { __nm_trap() }) as Arc<dyn Fn(Big) -> u8>);
let mut x_23: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_24: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_25: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_26: u8 = 0u8;
let mut t_27: u64 = 0u64;
let mut t_28: u64 = 0u64;
let mut t_30: Big = Big::default();
let mut t_31: u8 = 0u8;
let mut t_32: u8 = 0u8;
let mut x_33: Big = Big::default();
let mut t_34: u8 = 0u8;
let mut x_35: Big = Big::default();
let mut t_36: Big = Big::default();
let mut t_37: u8 = 0u8;
let mut t_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut r_40: Big = Big::default();
let mut x_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: u8 = 0u8;
let mut t_44: Big = Big::default();
let mut t_45: Big = Big::default();
let mut r_46: Big = Big::default();
let mut x_47: Big = Big::default();
let mut t_48: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut x_49: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut x_50: Arc<String> = Arc::new(String::new());
let mut t_51: Big = Big::default();
let mut t_52: Big = Big::default();
let mut t_53: Big = Big::default();
let mut t_54: u64 = 0u64;
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Big = Big::default();
let mut t_59: Big = Big::default();
let mut t_60: Big = Big::default();
let mut t_61: u64 = 0u64;
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Big = Big::default();
let mut t_67: Big = Big::default();
let mut t_68: Big = Big::default();
let mut t_69: u64 = 0u64;
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: Big = Big::default();
let mut t_75: Big = Big::default();
let mut t_76: Big = Big::default();
let mut t_77: u64 = 0u64;
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Big = Big::default();
let mut t_83: Big = Big::default();
let mut t_84: Big = Big::default();
let mut t_85: u64 = 0u64;
let mut t_86: Arc<String> = Arc::new(String::new());
let mut x_87: Arc<String> = Arc::new(String::new());
let mut t_88: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
t_0 = k_strata_kernel_segments_derive_segment_id_5a47b808_u_k85908dc7();
x_1 = k_std_unicode_encode_7dd1ca56(t_0);
t_2 = k_strata_kernel_segments_derive_segment_id_5a47b808_u_keb7a34b1();
t_3 = __nm_cat(t_2, &*{x_1.clone()});
t_4 = __nm_cat(t_3, &*{a0.f_0});
t_5 = __nm_cat(t_4, &*{x_1});
t_6 = __nm_cat(t_5, &*{a1.f_0});
t_7 = k_std_str_bytes_33c0a508(t_6);
x_8 = k_std_crypto_sha256_49443120(t_7);
t_9 = Big::S(16i64);
t_22 = { let __c0 = x_8; (Arc::new(move |_a0: Big| -> u8 { k_strata_kernel_segments_derive_segment_id_5a47b808_u_l_10(__c0.clone(), _a0) }) as Arc<dyn Fn(Big) -> u8>) };
x_23 = k_std_array_tabulate_bd59c5d5_u(t_9, t_22);
t_24 = k_strata_kernel_segments_derive_segment_id_5a47b808_u_k11219ea5();
t_25 = t_24;
t_27 = 0u64;
t_28 = (x_23.len() as u64);
'l_L_29: loop {
__nm_tick("strata.kernel.segments.derive_segment_id");
if ((((t_27) >= (t_28)) as u8)) != 0 {
break 'l_L_29;
} else {
}
t_26 = x_23[__nm_ix(t_27)].clone();
t_30 = Big::S(4i64);
if (((__nm_blt(t_30.clone(), Big::S(0i64))) | (__nm_blt(Big::S(255i64), t_30.clone())))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{Arc::new(String::from("u8 out of range"))});
} else {
}
t_31 = ((__nm_btos(t_30)) as u8);
if ((((t_31) >= (8u8)) as u8)) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
t_32 = (t_26).wrapping_shr((t_31) as u32);
x_33 = __nm_bofu(((t_32) as u128));
t_34 = ((t_26) & (15u8));
x_35 = __nm_bofu(((t_34) as u128));
t_36 = Big::S(10i64);
t_37 = __nm_blt(x_33.clone(), t_36);
if (t_37) != 0 {
t_38 = Big::S(48i64);
r_40 = __nm_badd(x_33, t_38);
} else {
t_39 = Big::S(87i64);
r_40 = __nm_badd(x_33, t_39);
}
x_41 = r_40;
t_42 = Big::S(10i64);
t_43 = __nm_blt(x_35.clone(), t_42);
if (t_43) != 0 {
t_44 = Big::S(48i64);
r_46 = __nm_badd(x_35, t_44);
} else {
t_45 = Big::S(87i64);
r_46 = __nm_badd(x_35, t_45);
}
x_47 = r_46;
t_48 = { let mut __t = t_25; let __v = x_41; __nm_push("strata.kernel.segments.derive_segment_id", &mut __t, __v); __t };
t_25 = { let mut __t = t_48; let __v = x_47; __nm_push("strata.kernel.segments.derive_segment_id", &mut __t, __v); __t };
t_27 = (t_27).wrapping_add(1u64);
}
x_49 = t_25;
x_50 = k_std_unicode_encode_7dd1ca56(x_49);
t_51 = Big::S(0i64);
t_52 = Big::S(8i64);
t_53 = __nm_bofu(((__nm_sblen(&*{x_50.clone()})) as u128));
if (((__nm_blt(t_51.clone(), Big::S(0i64))) | (((__nm_blt(t_52.clone(), Big::S(0i64))) | (((__nm_blt(t_53.clone(), t_51.clone())) | (__nm_blt(__nm_bsub(t_53.clone(), t_51.clone()), t_52.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_54 = (((__nm_btos(t_51.clone())) as u64)).wrapping_add(((__nm_btos(t_52.clone())) as u64));
if ((((((__nm_sbound(&*{x_50.clone()}, ((__nm_btos(t_51.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_50.clone()}, t_54)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_55 = __nm_sslice(&*{x_50.clone()}, ((__nm_btos(t_51)) as u64), ((__nm_btos(t_52)) as u64));
t_56 = k_strata_kernel_segments_derive_segment_id_5a47b808_u_k9073b813();
t_57 = __nm_cat(t_55, &*{t_56});
t_58 = Big::S(8i64);
t_59 = Big::S(4i64);
t_60 = __nm_bofu(((__nm_sblen(&*{x_50.clone()})) as u128));
if (((__nm_blt(t_58.clone(), Big::S(0i64))) | (((__nm_blt(t_59.clone(), Big::S(0i64))) | (((__nm_blt(t_60.clone(), t_58.clone())) | (__nm_blt(__nm_bsub(t_60.clone(), t_58.clone()), t_59.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_61 = (((__nm_btos(t_58.clone())) as u64)).wrapping_add(((__nm_btos(t_59.clone())) as u64));
if ((((((__nm_sbound(&*{x_50.clone()}, ((__nm_btos(t_58.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_50.clone()}, t_61)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_62 = __nm_sslice(&*{x_50.clone()}, ((__nm_btos(t_58)) as u64), ((__nm_btos(t_59)) as u64));
t_63 = __nm_cat(t_57, &*{t_62});
t_64 = k_strata_kernel_segments_derive_segment_id_5a47b808_u_k9073b813();
t_65 = __nm_cat(t_63, &*{t_64});
t_66 = Big::S(12i64);
t_67 = Big::S(4i64);
t_68 = __nm_bofu(((__nm_sblen(&*{x_50.clone()})) as u128));
if (((__nm_blt(t_66.clone(), Big::S(0i64))) | (((__nm_blt(t_67.clone(), Big::S(0i64))) | (((__nm_blt(t_68.clone(), t_66.clone())) | (__nm_blt(__nm_bsub(t_68.clone(), t_66.clone()), t_67.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_69 = (((__nm_btos(t_66.clone())) as u64)).wrapping_add(((__nm_btos(t_67.clone())) as u64));
if ((((((__nm_sbound(&*{x_50.clone()}, ((__nm_btos(t_66.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_50.clone()}, t_69)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_70 = __nm_sslice(&*{x_50.clone()}, ((__nm_btos(t_66)) as u64), ((__nm_btos(t_67)) as u64));
t_71 = __nm_cat(t_65, &*{t_70});
t_72 = k_strata_kernel_segments_derive_segment_id_5a47b808_u_k9073b813();
t_73 = __nm_cat(t_71, &*{t_72});
t_74 = Big::S(16i64);
t_75 = Big::S(4i64);
t_76 = __nm_bofu(((__nm_sblen(&*{x_50.clone()})) as u128));
if (((__nm_blt(t_74.clone(), Big::S(0i64))) | (((__nm_blt(t_75.clone(), Big::S(0i64))) | (((__nm_blt(t_76.clone(), t_74.clone())) | (__nm_blt(__nm_bsub(t_76.clone(), t_74.clone()), t_75.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_77 = (((__nm_btos(t_74.clone())) as u64)).wrapping_add(((__nm_btos(t_75.clone())) as u64));
if ((((((__nm_sbound(&*{x_50.clone()}, ((__nm_btos(t_74.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_50.clone()}, t_77)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_78 = __nm_sslice(&*{x_50.clone()}, ((__nm_btos(t_74)) as u64), ((__nm_btos(t_75)) as u64));
t_79 = __nm_cat(t_73, &*{t_78});
t_80 = k_strata_kernel_segments_derive_segment_id_5a47b808_u_k9073b813();
t_81 = __nm_cat(t_79, &*{t_80});
t_82 = Big::S(20i64);
t_83 = Big::S(12i64);
t_84 = __nm_bofu(((__nm_sblen(&*{x_50.clone()})) as u128));
if (((__nm_blt(t_82.clone(), Big::S(0i64))) | (((__nm_blt(t_83.clone(), Big::S(0i64))) | (((__nm_blt(t_84.clone(), t_82.clone())) | (__nm_blt(__nm_bsub(t_84.clone(), t_82.clone()), t_83.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_85 = (((__nm_btos(t_82.clone())) as u64)).wrapping_add(((__nm_btos(t_83.clone())) as u64));
if ((((((__nm_sbound(&*{x_50.clone()}, ((__nm_btos(t_82.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_50.clone()}, t_85)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_86 = __nm_sslice(&*{x_50}, ((__nm_btos(t_82)) as u64), ((__nm_btos(t_83)) as u64));
x_87 = __nm_cat(t_81, &*{t_86});
t_88 = Tstrata_types_Uuid { f_0: x_87 };
return Tstrata_types_SegmentId { f_0: t_88 };
}

fn k_strata_kernel_segments_derive_segment_id_5a47b808_u_k11219ea5__nm_init() -> Arc<Vec<Big>> {
return Arc::new(Vec::<Big>::new());
}

pub fn k_strata_kernel_segments_derive_segment_id_5a47b808_u_k11219ea5() -> Arc<Vec<Big>> { __nm_konst(12034231223227334228u64, "k_strata_kernel_segments_derive_segment_id_5a47b808_u_k11219ea5", k_strata_kernel_segments_derive_segment_id_5a47b808_u_k11219ea5__nm_init) }

fn k_strata_kernel_segments_derive_segment_id_5a47b808_u_k85908dc7__nm_init() -> Arc<Vec<Big>> {
let mut t_0: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_1: Big = Big::default();
t_0 = Arc::new(Vec::<Big>::new());
t_1 = Big::S(0i64);
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.segments.derive_segment_id", &mut __t, __v); __t };
}

pub fn k_strata_kernel_segments_derive_segment_id_5a47b808_u_k85908dc7() -> Arc<Vec<Big>> { __nm_konst(1844158088374338995u64, "k_strata_kernel_segments_derive_segment_id_5a47b808_u_k85908dc7", k_strata_kernel_segments_derive_segment_id_5a47b808_u_k85908dc7__nm_init) }

fn k_strata_kernel_segments_derive_segment_id_5a47b808_u_k9073b813__nm_init() -> Arc<String> {
return Arc::new(String::from("-"));
}

pub fn k_strata_kernel_segments_derive_segment_id_5a47b808_u_k9073b813() -> Arc<String> { __nm_konst(8917416489068499226u64, "k_strata_kernel_segments_derive_segment_id_5a47b808_u_k9073b813", k_strata_kernel_segments_derive_segment_id_5a47b808_u_k9073b813__nm_init) }

fn k_strata_kernel_segments_derive_segment_id_5a47b808_u_keb7a34b1__nm_init() -> Arc<String> {
return Arc::new(String::from("strata-segment"));
}

pub fn k_strata_kernel_segments_derive_segment_id_5a47b808_u_keb7a34b1() -> Arc<String> { __nm_konst(5009972354155808085u64, "k_strata_kernel_segments_derive_segment_id_5a47b808_u_keb7a34b1", k_strata_kernel_segments_derive_segment_id_5a47b808_u_keb7a34b1__nm_init) }

pub fn k_strata_kernel_segments_derive_segment_id_5a47b808_u_l_10(mut cp_11: Arc<Vec<u8>>, mut a0: Big) -> u8 {
let mut t_12: Big = Big::default();
let mut x_13: u8 = 0u8;
let mut t_14: Big = Big::default();
let mut t_15: u8 = 0u8;
let mut t_16: u8 = 0u8;
let mut t_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut t_19: u8 = 0u8;
let mut r_20: u8 = 0u8;
let mut r_21: u8 = 0u8;
t_12 = __nm_bofu((((cp_11.len() as u64)) as u128));
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_ble(t_12, a0.clone())))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_13 = {cp_11}[__nm_ix(((__nm_btos(a0.clone())) as u64))].clone();
t_14 = Big::S(6i64);
t_15 = __nm_beq(a0.clone(), t_14);
if (t_15) != 0 {
t_16 = ((x_13) & (15u8));
r_21 = ((t_16) | (128u8));
} else {
t_17 = Big::S(8i64);
t_18 = __nm_beq(a0, t_17);
if (t_18) != 0 {
t_19 = ((x_13) & (63u8));
r_20 = ((t_19) | (128u8));
} else {
r_20 = x_13;
}
r_21 = r_20;
}
return r_21;
}

