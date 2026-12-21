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
use nmv_std_crypto::*;
use nmv_std_eq::*;
use nmv_std_int::*;
use nmv_std_set::*;
use nmv_std_utf8::*;
use nmv_strata_types_1::*;
use nmv_strata_types_2::*;

pub fn k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8(mut a0: u8) -> Arc<String> {
return __nm_tae585d326d10e59e();
}

pub fn k_strata_kernel_segments_derive_segment_id_5a47b808_u(mut a0: Tstrata_types_TenantId, mut a1: Tstrata_types_SegmentKey) -> Tstrata_types_SegmentId {
let mut t_0: Arc<Vec<Big>>;
let mut x_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<Vec<u8>>;
let mut x_7: Arc<Vec<u8>>;
let mut t_8: Big;
let mut t_21: Arc<dyn Fn(Big) -> u8>;
let mut x_22: Arc<Vec<u8>>;
let mut t_23: Arc<Vec<Big>>;
let mut t_24: Arc<Vec<Big>>;
let mut t_26: u64;
let mut t_27: u64;
let mut x_48: Arc<Vec<Big>>;
let mut x_49: Arc<String>;
let mut t_50: Big;
let mut t_51: Big;
let mut t_52: Big;
let mut t_53: u64;
let mut t_54: Arc<String>;
let mut t_55: Arc<String>;
let mut t_56: Big;
let mut t_57: Big;
let mut t_58: Big;
let mut t_59: u64;
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
let mut t_63: Big;
let mut t_64: Big;
let mut t_65: Big;
let mut t_66: u64;
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
let mut t_70: Big;
let mut t_71: Big;
let mut t_72: Big;
let mut t_73: u64;
let mut t_74: Arc<String>;
let mut t_75: Arc<String>;
let mut t_76: Arc<String>;
let mut t_77: Big;
let mut t_78: Big;
let mut t_79: Big;
let mut t_80: u64;
let mut t_81: Arc<String>;
let mut x_82: Arc<String>;
let mut t_83: Tstrata_types_Uuid;
t_0 = k_strata_kernel_segments_derive_segment_id_5a47b808_u_k85908dc7();
x_1 = k_std_unicode_encode_7dd1ca56(t_0);
t_2 = __nm_cat(__nm_tf04213134e2030ff(), &*{x_1.clone()});
t_3 = __nm_cat(t_2, &*{a0.f_0});
t_4 = __nm_cat(t_3, &*{x_1});
t_5 = __nm_cat(t_4, &*{a1.f_0});
t_6 = k_std_str_bytes_33c0a508(t_5);
x_7 = k_std_crypto_sha256_49443120(t_6);
t_8 = Big::S(16i64);
t_21 = { let __c0 = x_7; (Arc::new(move |_a0: Big| -> u8 { k_strata_kernel_segments_derive_segment_id_5a47b808_u_l_9(__c0.clone(), _a0) }) as Arc<dyn Fn(Big) -> u8>) };
x_22 = k_std_array_tabulate_bd59c5d5_u(t_8, t_21);
t_23 = k_strata_kernel_segments_derive_segment_id_5a47b808_u_k11219ea5();
t_24 = t_23;
t_26 = 0u64;
t_27 = (x_22.len() as u64);
'l_L_28: loop {
__nm_tick("strata.kernel.segments.derive_segment_id");
let mut t_25: u8;
let mut t_29: Big;
let mut t_30: u8;
let mut t_31: u8;
let mut x_32: Big;
let mut t_33: u8;
let mut x_34: Big;
let mut t_35: Big;
let mut t_36: u8;
let mut r_39: Big;
let mut x_40: Big;
let mut t_41: Big;
let mut t_42: u8;
let mut r_45: Big;
let mut x_46: Big;
let mut t_47: Arc<Vec<Big>>;
if ((((t_26) >= (t_27)) as u8)) != 0 {
break 'l_L_28;
} else {
}
t_25 = x_22[__nm_ix(t_26)].clone();
t_29 = Big::S(4i64);
if (((__nm_blt(t_29.clone(), Big::S(0i64))) | (__nm_blt(Big::S(255i64), t_29.clone())))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{"u8 out of range"});
} else {
}
t_30 = ((__nm_btos(t_29)) as u8);
if ((((t_30) >= (8u8)) as u8)) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{"shift amount out of range"});
} else {
}
t_31 = (t_25).wrapping_shr((t_30) as u32);
x_32 = __nm_bofu(((t_31) as u128));
t_33 = ((t_25) & (15u8));
x_34 = __nm_bofu(((t_33) as u128));
t_35 = Big::S(10i64);
t_36 = __nm_blt(x_32.clone(), t_35);
if (t_36) != 0 {
let mut t_37: Big;
t_37 = Big::S(48i64);
r_39 = __nm_badd(x_32, t_37);
} else {
let mut t_38: Big;
t_38 = Big::S(87i64);
r_39 = __nm_badd(x_32, t_38);
}
x_40 = r_39;
t_41 = Big::S(10i64);
t_42 = __nm_blt(x_34.clone(), t_41);
if (t_42) != 0 {
let mut t_43: Big;
t_43 = Big::S(48i64);
r_45 = __nm_badd(x_34, t_43);
} else {
let mut t_44: Big;
t_44 = Big::S(87i64);
r_45 = __nm_badd(x_34, t_44);
}
x_46 = r_45;
t_47 = { let mut __t = t_24; let __v = x_40; __nm_push("strata.kernel.segments.derive_segment_id", &mut __t, __v); __t };
t_24 = { let mut __t = t_47; let __v = x_46; __nm_push("strata.kernel.segments.derive_segment_id", &mut __t, __v); __t };
t_26 = (t_26).wrapping_add(1u64);
}
x_48 = t_24;
x_49 = k_std_unicode_encode_7dd1ca56(x_48);
t_50 = Big::S(0i64);
t_51 = Big::S(8i64);
t_52 = __nm_bofu(((__nm_sblen(&*{x_49.clone()})) as u128));
if (((__nm_blt(t_50.clone(), Big::S(0i64))) | (((__nm_blt(t_51.clone(), Big::S(0i64))) | (((__nm_blt(t_52.clone(), t_50.clone())) | (__nm_blt(__nm_bsub(t_52.clone(), t_50.clone()), t_51.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{"str.slice: range out of bounds"});
} else {
}
t_53 = (((__nm_btos(t_50.clone())) as u64)).wrapping_add(((__nm_btos(t_51.clone())) as u64));
if ((((((__nm_sbound(&*{x_49.clone()}, ((__nm_btos(t_50.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_49.clone()}, t_53)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{"str.slice: not on character boundaries"});
} else {
}
t_54 = __nm_sslice(&*{x_49.clone()}, ((__nm_btos(t_50)) as u64), ((__nm_btos(t_51)) as u64));
t_55 = __nm_cat(t_54, &*{"-"});
t_56 = Big::S(8i64);
t_57 = Big::S(4i64);
t_58 = __nm_bofu(((__nm_sblen(&*{x_49.clone()})) as u128));
if (((__nm_blt(t_56.clone(), Big::S(0i64))) | (((__nm_blt(t_57.clone(), Big::S(0i64))) | (((__nm_blt(t_58.clone(), t_56.clone())) | (__nm_blt(__nm_bsub(t_58.clone(), t_56.clone()), t_57.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{"str.slice: range out of bounds"});
} else {
}
t_59 = (((__nm_btos(t_56.clone())) as u64)).wrapping_add(((__nm_btos(t_57.clone())) as u64));
if ((((((__nm_sbound(&*{x_49.clone()}, ((__nm_btos(t_56.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_49.clone()}, t_59)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{"str.slice: not on character boundaries"});
} else {
}
t_60 = __nm_sslice(&*{x_49.clone()}, ((__nm_btos(t_56)) as u64), ((__nm_btos(t_57)) as u64));
t_61 = __nm_cat(t_55, &*{t_60});
t_62 = __nm_cat(t_61, &*{"-"});
t_63 = Big::S(12i64);
t_64 = Big::S(4i64);
t_65 = __nm_bofu(((__nm_sblen(&*{x_49.clone()})) as u128));
if (((__nm_blt(t_63.clone(), Big::S(0i64))) | (((__nm_blt(t_64.clone(), Big::S(0i64))) | (((__nm_blt(t_65.clone(), t_63.clone())) | (__nm_blt(__nm_bsub(t_65.clone(), t_63.clone()), t_64.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{"str.slice: range out of bounds"});
} else {
}
t_66 = (((__nm_btos(t_63.clone())) as u64)).wrapping_add(((__nm_btos(t_64.clone())) as u64));
if ((((((__nm_sbound(&*{x_49.clone()}, ((__nm_btos(t_63.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_49.clone()}, t_66)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{"str.slice: not on character boundaries"});
} else {
}
t_67 = __nm_sslice(&*{x_49.clone()}, ((__nm_btos(t_63)) as u64), ((__nm_btos(t_64)) as u64));
t_68 = __nm_cat(t_62, &*{t_67});
t_69 = __nm_cat(t_68, &*{"-"});
t_70 = Big::S(16i64);
t_71 = Big::S(4i64);
t_72 = __nm_bofu(((__nm_sblen(&*{x_49.clone()})) as u128));
if (((__nm_blt(t_70.clone(), Big::S(0i64))) | (((__nm_blt(t_71.clone(), Big::S(0i64))) | (((__nm_blt(t_72.clone(), t_70.clone())) | (__nm_blt(__nm_bsub(t_72.clone(), t_70.clone()), t_71.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{"str.slice: range out of bounds"});
} else {
}
t_73 = (((__nm_btos(t_70.clone())) as u64)).wrapping_add(((__nm_btos(t_71.clone())) as u64));
if ((((((__nm_sbound(&*{x_49.clone()}, ((__nm_btos(t_70.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_49.clone()}, t_73)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{"str.slice: not on character boundaries"});
} else {
}
t_74 = __nm_sslice(&*{x_49.clone()}, ((__nm_btos(t_70)) as u64), ((__nm_btos(t_71)) as u64));
t_75 = __nm_cat(t_69, &*{t_74});
t_76 = __nm_cat(t_75, &*{"-"});
t_77 = Big::S(20i64);
t_78 = Big::S(12i64);
t_79 = __nm_bofu(((__nm_sblen(&*{x_49.clone()})) as u128));
if (((__nm_blt(t_77.clone(), Big::S(0i64))) | (((__nm_blt(t_78.clone(), Big::S(0i64))) | (((__nm_blt(t_79.clone(), t_77.clone())) | (__nm_blt(__nm_bsub(t_79.clone(), t_77.clone()), t_78.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{"str.slice: range out of bounds"});
} else {
}
t_80 = (((__nm_btos(t_77.clone())) as u64)).wrapping_add(((__nm_btos(t_78.clone())) as u64));
if ((((((__nm_sbound(&*{x_49.clone()}, ((__nm_btos(t_77.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_49.clone()}, t_80)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{"str.slice: not on character boundaries"});
} else {
}
t_81 = __nm_sslice(&*{x_49}, ((__nm_btos(t_77)) as u64), ((__nm_btos(t_78)) as u64));
x_82 = __nm_cat(t_76, &*{t_81});
t_83 = Tstrata_types_Uuid { f_0: x_82 };
return Tstrata_types_SegmentId { f_0: t_83 };
}

fn k_strata_kernel_segments_derive_segment_id_5a47b808_u_k11219ea5__nm_init() -> Arc<Vec<Big>> {
return Arc::new(Vec::<Big>::new());
}

pub fn k_strata_kernel_segments_derive_segment_id_5a47b808_u_k11219ea5() -> Arc<Vec<Big>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_derive_segment_id_5a47b808_u_k11219ea5, k_strata_kernel_segments_derive_segment_id_5a47b808_u_k11219ea5__nm_init)) }

fn k_strata_kernel_segments_derive_segment_id_5a47b808_u_k85908dc7__nm_init() -> Arc<Vec<Big>> {
let mut t_0: Arc<Vec<Big>>;
let mut t_1: Big;
t_0 = Arc::new(Vec::<Big>::new());
t_1 = Big::S(0i64);
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.segments.derive_segment_id", &mut __t, __v); __t };
}

pub fn k_strata_kernel_segments_derive_segment_id_5a47b808_u_k85908dc7() -> Arc<Vec<Big>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_derive_segment_id_5a47b808_u_k85908dc7, k_strata_kernel_segments_derive_segment_id_5a47b808_u_k85908dc7__nm_init)) }

pub fn k_strata_kernel_segments_derive_segment_id_5a47b808_u_l_9(mut cp_10: Arc<Vec<u8>>, mut a0: Big) -> u8 {
let mut t_11: Big;
let mut x_12: u8;
let mut t_13: Big;
let mut t_14: u8;
let mut r_20: u8;
t_11 = __nm_bofu((((cp_10.len() as u64)) as u128));
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_ble(t_11, a0.clone())))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{"array: out of bounds"});
} else {
}
x_12 = {cp_10}[__nm_ix(((__nm_btos(a0.clone())) as u64))].clone();
t_13 = Big::S(6i64);
t_14 = __nm_beq(a0.clone(), t_13);
if (t_14) != 0 {
let mut t_15: u8;
t_15 = ((x_12) & (15u8));
r_20 = ((t_15) | (128u8));
} else {
let mut t_16: Big;
let mut t_17: u8;
let mut r_19: u8;
t_16 = Big::S(8i64);
t_17 = __nm_beq(a0, t_16);
if (t_17) != 0 {
let mut t_18: u8;
t_18 = ((x_12) & (63u8));
r_19 = ((t_18) | (128u8));
} else {
r_19 = x_12;
}
r_20 = r_19;
}
return r_20;
}

struct __nm_Ks {
__nm_tae585d326d10e59e: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf04213134e2030ff: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_segments_derive_segment_id_5a47b808_u_k11219ea5: std::cell::RefCell<Option<Arc<Vec<Big>>>>,
k_strata_kernel_segments_derive_segment_id_5a47b808_u_k85908dc7: std::cell::RefCell<Option<Arc<Vec<Big>>>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_tae585d326d10e59e: std::cell::RefCell::new(None), __nm_tf04213134e2030ff: std::cell::RefCell::new(None), k_strata_kernel_segments_derive_segment_id_5a47b808_u_k11219ea5: std::cell::RefCell::new(None), k_strata_kernel_segments_derive_segment_id_5a47b808_u_k85908dc7: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_tae585d326d10e59e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tae585d326d10e59e, || Arc::new(String::from("segments-define")))) }
#[inline]
fn __nm_tf04213134e2030ff() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf04213134e2030ff, || Arc::new(String::from("strata-segment")))) }

