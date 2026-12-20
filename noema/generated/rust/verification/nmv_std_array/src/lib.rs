#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmv_rt::*;
use nmv_std::*;
use nmv_std_set::*;

pub fn k_std_array_all_12daa9cd_u(mut a0: Arc<dyn Fn(Big) -> u8>, mut a1: Arc<Vec<Big>>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
let mut r_5: u8 = 0u8;
t_0 = 1u8;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.all");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
if (t_0) != 0 {
r_5 = (&*(a0.clone()))(t_1);
} else {
r_5 = 0u8;
}
t_0 = r_5;
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_all_2c953a97_u(mut a0: Arc<dyn Fn(u8) -> u8>, mut a1: Arc<Vec<u8>>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
let mut r_5: u8 = 0u8;
t_0 = 1u8;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.all");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
if (t_0) != 0 {
r_5 = (&*(a0.clone()))(t_1);
} else {
r_5 = 0u8;
}
t_0 = r_5;
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_all_819d2fdd_u(mut a0: Arc<dyn Fn(Arc<Vec<u32>>) -> u8>, mut a1: Arc<Vec<Arc<Vec<u32>>>>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
let mut r_5: u8 = 0u8;
t_0 = 1u8;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.all");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
if (t_0) != 0 {
r_5 = (&*(a0.clone()))(t_1);
} else {
r_5 = 0u8;
}
t_0 = r_5;
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_all_bb915751_u(mut a0: Arc<dyn Fn(Arc<str>) -> u8>, mut a1: Arc<Vec<Arc<str>>>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
let mut r_5: u8 = 0u8;
t_0 = 1u8;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.all");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
if (t_0) != 0 {
r_5 = (&*(a0.clone()))(t_1);
} else {
r_5 = 0u8;
}
t_0 = r_5;
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_any_2cbde623_u(mut a0: Arc<dyn Fn(Arc<str>) -> u8>, mut a1: Arc<Vec<Arc<str>>>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
let mut r_5: u8 = 0u8;
t_0 = 0u8;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.any");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
if (t_0) != 0 {
r_5 = 1u8;
} else {
r_5 = (&*(a0.clone()))(t_1);
}
t_0 = r_5;
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_any_43979236_u(mut a0: Arc<dyn Fn(u64) -> u8>, mut a1: Arc<Vec<u64>>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: u64 = 0u64;
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
let mut r_5: u8 = 0u8;
t_0 = 0u8;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.any");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
if (t_0) != 0 {
r_5 = 1u8;
} else {
r_5 = (&*(a0.clone()))(t_1);
}
t_0 = r_5;
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_any_c5927897_u(mut a0: Arc<dyn Fn(Big) -> u8>, mut a1: Arc<Vec<Big>>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
let mut r_5: u8 = 0u8;
t_0 = 0u8;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.any");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
if (t_0) != 0 {
r_5 = 1u8;
} else {
r_5 = (&*(a0.clone()))(t_1);
}
t_0 = r_5;
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_concat_2da9cacc_u(mut a0: Arc<Vec<Arc<str>>>, mut a1: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut t_0: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_concat_6d99f8a9_u(mut a0: Arc<Vec<Big>>, mut a1: Arc<Vec<Big>>) -> Arc<Vec<Big>> {
let mut t_0: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_1: Big = Big::default();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_concat_83910b24_u(mut a0: Arc<Vec<u8>>, mut a1: Arc<Vec<u8>>) -> Arc<Vec<u8>> {
let mut t_0: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_1: u8 = 0u8;
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_filter_f106dbf4_u(mut a0: Arc<dyn Fn(Arc<str>) -> u8>, mut a1: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut t_0: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: u8 = 0u8;
let mut r_7: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<str>>::new());
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("std.array.filter");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
t_6 = (&*(a0.clone()))(t_2.clone());
if (t_6) != 0 {
r_7 = { let mut __t = t_1; let __v = t_2; __nm_push("std.array.filter", &mut __t, __v); __t };
} else {
r_7 = t_1;
}
t_1 = r_7;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_std_array_insert_at_7a5a6311_u(mut a0: Arc<Vec<Arc<str>>>, mut a1: Big, mut a2: Arc<str>) -> Arc<Vec<Arc<str>>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_2da9cacc_u(t_3, t_7);
}

pub fn k_std_array_merge_7013c3e8_u(mut a0: Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>, mut a1: Arc<Vec<u64>>, mut a2: Arc<Vec<u64>>) -> Arc<Vec<u64>> {
let mut x_0: Big = Big::default();
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_5: Big = Big::default();
let mut t_6: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_7: Tstd_Tuple2_eb4ecaf9 = Tstd_Tuple2_eb4ecaf9::__nm_zero();
let mut t_8: Tstd_Tuple2_eb4ecaf9 = Tstd_Tuple2_eb4ecaf9::__nm_zero();
let mut t_9: Big = Big::default();
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut t_13: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut x_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut t_19: Big = Big::default();
let mut t_20: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_21: Big = Big::default();
let mut t_22: u64 = 0u64;
let mut t_23: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_24: u8 = 0u8;
let mut t_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut t_28: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_29: Big = Big::default();
let mut t_30: Big = Big::default();
let mut t_31: u64 = 0u64;
let mut t_32: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_33: Big = Big::default();
let mut t_34: u64 = 0u64;
let mut t_35: Arc<dyn Fn(u64) -> Tstd_Ordering> = (Arc::new(|_p0: u64| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(u64) -> Tstd_Ordering>);
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut t_38: u64 = 0u64;
let mut t_39: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_40: Big = Big::default();
let mut t_41: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_42: Big = Big::default();
let mut t_43: u64 = 0u64;
let mut t_44: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_45: Big = Big::default();
let mut t_46: Big = Big::default();
let mut t_47: Big = Big::default();
let mut t_48: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_49: Big = Big::default();
let mut t_50: Big = Big::default();
let mut t_51: u64 = 0u64;
let mut t_52: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_53: Big = Big::default();
let mut t_54: Big = Big::default();
let mut t_55: Big = Big::default();
let mut t_56: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_57: Big = Big::default();
let mut t_58: Big = Big::default();
let mut t_59: u64 = 0u64;
let mut t_60: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut r_61: Tstd_Tuple2_eb4ecaf9 = Tstd_Tuple2_eb4ecaf9::__nm_zero();
let mut r_62: Tstd_Tuple2_eb4ecaf9 = Tstd_Tuple2_eb4ecaf9::__nm_zero();
let mut r_63: Tstd_Tuple2_eb4ecaf9 = Tstd_Tuple2_eb4ecaf9::__nm_zero();
x_0 = __nm_bofu((((a1.len() as u64)) as u128));
x_1 = __nm_bofu((((a2.len() as u64)) as u128));
t_2 = Big::S(0i64);
t_3 = __nm_badd(x_0.clone(), x_1.clone());
t_4 = k_std_array_range_b5e8a0dd_u(t_2, t_3);
t_5 = Big::S(0i64);
t_6 = Arc::new(Vec::<u64>::new());
t_7 = Tstd_Tuple2_eb4ecaf9 { f_0: t_5, f_1: t_6 };
t_8 = t_7;
t_10 = 0u64;
t_11 = (t_4.len() as u64);
'l_L_12: loop {
__nm_tick("std.array.merge");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = t_4[__nm_ix(t_10)].clone();
t_13 = t_8.f_1.clone();
t_14 = __nm_bofu((((t_13.len() as u64)) as u128));
t_15 = t_8.f_0.clone();
x_16 = __nm_bsub(t_14, t_15);
t_17 = t_8.f_0.clone();
t_18 = __nm_ble(x_0.clone(), t_17);
if (t_18) != 0 {
t_19 = t_8.f_0.clone();
t_20 = t_8.f_1.clone();
t_21 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_16.clone(), Big::S(0i64))) | (__nm_ble(t_21, x_16.clone())))) != 0 {
__nm_fail("std.array.merge", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_22 = a2[__nm_ix(((__nm_btos(x_16)) as u64))].clone();
t_23 = { let mut __t = t_20; let __v = t_22; __nm_push("std.array.merge", &mut __t, __v); __t };
r_63 = Tstd_Tuple2_eb4ecaf9 { f_0: t_19, f_1: t_23 };
} else {
t_24 = __nm_ble(x_1.clone(), x_16.clone());
if (t_24) != 0 {
t_25 = t_8.f_0.clone();
t_26 = Big::S(1i64);
t_27 = __nm_badd(t_25, t_26);
t_28 = t_8.f_1.clone();
t_29 = t_8.f_0.clone();
t_30 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_29.clone(), Big::S(0i64))) | (__nm_ble(t_30, t_29.clone())))) != 0 {
__nm_fail("std.array.merge", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_31 = a1[__nm_ix(((__nm_btos(t_29)) as u64))].clone();
t_32 = { let mut __t = t_28; let __v = t_31; __nm_push("std.array.merge", &mut __t, __v); __t };
r_62 = Tstd_Tuple2_eb4ecaf9 { f_0: t_27, f_1: t_32 };
} else {
t_33 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_16.clone(), Big::S(0i64))) | (__nm_ble(t_33, x_16.clone())))) != 0 {
__nm_fail("std.array.merge", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_34 = a2[__nm_ix(((__nm_btos(x_16.clone())) as u64))].clone();
t_35 = (&*(a0.clone()))(t_34);
t_36 = t_8.f_0.clone();
t_37 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_36.clone(), Big::S(0i64))) | (__nm_ble(t_37, t_36.clone())))) != 0 {
__nm_fail("std.array.merge", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_38 = a1[__nm_ix(((__nm_btos(t_36)) as u64))].clone();
t_39 = (&*(t_35))(t_38);
{ let __nm_s = t_39;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
t_40 = t_8.f_0.clone();
t_41 = t_8.f_1.clone();
t_42 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_16.clone(), Big::S(0i64))) | (__nm_ble(t_42, x_16.clone())))) != 0 {
__nm_fail("std.array.merge", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_43 = a2[__nm_ix(((__nm_btos(x_16)) as u64))].clone();
t_44 = { let mut __t = t_41; let __v = t_43; __nm_push("std.array.merge", &mut __t, __v); __t };
r_61 = Tstd_Tuple2_eb4ecaf9 { f_0: t_40, f_1: t_44 };
}
__nm_Tstd_Ordering::C1 => {
t_45 = t_8.f_0.clone();
t_46 = Big::S(1i64);
t_47 = __nm_badd(t_45, t_46);
t_48 = t_8.f_1.clone();
t_49 = t_8.f_0.clone();
t_50 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_49.clone(), Big::S(0i64))) | (__nm_ble(t_50, t_49.clone())))) != 0 {
__nm_fail("std.array.merge", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_51 = a1[__nm_ix(((__nm_btos(t_49)) as u64))].clone();
t_52 = { let mut __t = t_48; let __v = t_51; __nm_push("std.array.merge", &mut __t, __v); __t };
r_61 = Tstd_Tuple2_eb4ecaf9 { f_0: t_47, f_1: t_52 };
}
__nm_Tstd_Ordering::C2 => {
t_53 = t_8.f_0.clone();
t_54 = Big::S(1i64);
t_55 = __nm_badd(t_53, t_54);
t_56 = t_8.f_1.clone();
t_57 = t_8.f_0.clone();
t_58 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_57.clone(), Big::S(0i64))) | (__nm_ble(t_58, t_57.clone())))) != 0 {
__nm_fail("std.array.merge", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_59 = a1[__nm_ix(((__nm_btos(t_57)) as u64))].clone();
t_60 = { let mut __t = t_56; let __v = t_59; __nm_push("std.array.merge", &mut __t, __v); __t };
r_61 = Tstd_Tuple2_eb4ecaf9 { f_0: t_55, f_1: t_60 };
}
_ => {
__nm_trap();
}
}
}
r_62 = r_61;
}
r_63 = r_62;
}
t_8 = r_63;
t_10 = (t_10).wrapping_add(1u64);
}
return t_8.f_1.clone();
}

pub fn k_std_array_merge_8304c778_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_c305c835) -> Arc<dyn Fn(Tstd_Tuple2_c305c835) -> Tstd_Ordering>>, mut a1: Arc<Vec<Tstd_Tuple2_c305c835>>, mut a2: Arc<Vec<Tstd_Tuple2_c305c835>>) -> Arc<Vec<Tstd_Tuple2_c305c835>> {
let mut x_0: Big = Big::default();
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_5: Big = Big::default();
let mut t_6: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_7: Tstd_Tuple2_99d4e43b = Tstd_Tuple2_99d4e43b::__nm_zero();
let mut t_8: Tstd_Tuple2_99d4e43b = Tstd_Tuple2_99d4e43b::__nm_zero();
let mut t_9: Big = Big::default();
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut t_13: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut x_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut t_19: Big = Big::default();
let mut t_20: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_21: Big = Big::default();
let mut t_22: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_23: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_24: u8 = 0u8;
let mut t_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut t_28: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_29: Big = Big::default();
let mut t_30: Big = Big::default();
let mut t_31: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_32: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_33: Big = Big::default();
let mut t_34: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_35: Arc<dyn Fn(Tstd_Tuple2_c305c835) -> Tstd_Ordering> = (Arc::new(|_p0: Tstd_Tuple2_c305c835| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_c305c835) -> Tstd_Ordering>);
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut t_38: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_39: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_40: Big = Big::default();
let mut t_41: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_42: Big = Big::default();
let mut t_43: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_44: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_45: Big = Big::default();
let mut t_46: Big = Big::default();
let mut t_47: Big = Big::default();
let mut t_48: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_49: Big = Big::default();
let mut t_50: Big = Big::default();
let mut t_51: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_52: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_53: Big = Big::default();
let mut t_54: Big = Big::default();
let mut t_55: Big = Big::default();
let mut t_56: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_57: Big = Big::default();
let mut t_58: Big = Big::default();
let mut t_59: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_60: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut r_61: Tstd_Tuple2_99d4e43b = Tstd_Tuple2_99d4e43b::__nm_zero();
let mut r_62: Tstd_Tuple2_99d4e43b = Tstd_Tuple2_99d4e43b::__nm_zero();
let mut r_63: Tstd_Tuple2_99d4e43b = Tstd_Tuple2_99d4e43b::__nm_zero();
x_0 = __nm_bofu((((a1.len() as u64)) as u128));
x_1 = __nm_bofu((((a2.len() as u64)) as u128));
t_2 = Big::S(0i64);
t_3 = __nm_badd(x_0.clone(), x_1.clone());
t_4 = k_std_array_range_b5e8a0dd_u(t_2, t_3);
t_5 = Big::S(0i64);
t_6 = Arc::new(Vec::<Tstd_Tuple2_c305c835>::new());
t_7 = Tstd_Tuple2_99d4e43b { f_0: t_5, f_1: t_6 };
t_8 = t_7;
t_10 = 0u64;
t_11 = (t_4.len() as u64);
'l_L_12: loop {
__nm_tick("std.array.merge");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = t_4[__nm_ix(t_10)].clone();
t_13 = t_8.f_1.clone();
t_14 = __nm_bofu((((t_13.len() as u64)) as u128));
t_15 = t_8.f_0.clone();
x_16 = __nm_bsub(t_14, t_15);
t_17 = t_8.f_0.clone();
t_18 = __nm_ble(x_0.clone(), t_17);
if (t_18) != 0 {
t_19 = t_8.f_0.clone();
t_20 = t_8.f_1.clone();
t_21 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_16.clone(), Big::S(0i64))) | (__nm_ble(t_21, x_16.clone())))) != 0 {
__nm_fail("std.array.merge", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_22 = a2[__nm_ix(((__nm_btos(x_16)) as u64))].clone();
t_23 = { let mut __t = t_20; let __v = t_22; __nm_push("std.array.merge", &mut __t, __v); __t };
r_63 = Tstd_Tuple2_99d4e43b { f_0: t_19, f_1: t_23 };
} else {
t_24 = __nm_ble(x_1.clone(), x_16.clone());
if (t_24) != 0 {
t_25 = t_8.f_0.clone();
t_26 = Big::S(1i64);
t_27 = __nm_badd(t_25, t_26);
t_28 = t_8.f_1.clone();
t_29 = t_8.f_0.clone();
t_30 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_29.clone(), Big::S(0i64))) | (__nm_ble(t_30, t_29.clone())))) != 0 {
__nm_fail("std.array.merge", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_31 = a1[__nm_ix(((__nm_btos(t_29)) as u64))].clone();
t_32 = { let mut __t = t_28; let __v = t_31; __nm_push("std.array.merge", &mut __t, __v); __t };
r_62 = Tstd_Tuple2_99d4e43b { f_0: t_27, f_1: t_32 };
} else {
t_33 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_16.clone(), Big::S(0i64))) | (__nm_ble(t_33, x_16.clone())))) != 0 {
__nm_fail("std.array.merge", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_34 = a2[__nm_ix(((__nm_btos(x_16.clone())) as u64))].clone();
t_35 = (&*(a0.clone()))(t_34);
t_36 = t_8.f_0.clone();
t_37 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_36.clone(), Big::S(0i64))) | (__nm_ble(t_37, t_36.clone())))) != 0 {
__nm_fail("std.array.merge", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_38 = a1[__nm_ix(((__nm_btos(t_36)) as u64))].clone();
t_39 = (&*(t_35))(t_38);
{ let __nm_s = t_39;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
t_40 = t_8.f_0.clone();
t_41 = t_8.f_1.clone();
t_42 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_16.clone(), Big::S(0i64))) | (__nm_ble(t_42, x_16.clone())))) != 0 {
__nm_fail("std.array.merge", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_43 = a2[__nm_ix(((__nm_btos(x_16)) as u64))].clone();
t_44 = { let mut __t = t_41; let __v = t_43; __nm_push("std.array.merge", &mut __t, __v); __t };
r_61 = Tstd_Tuple2_99d4e43b { f_0: t_40, f_1: t_44 };
}
__nm_Tstd_Ordering::C1 => {
t_45 = t_8.f_0.clone();
t_46 = Big::S(1i64);
t_47 = __nm_badd(t_45, t_46);
t_48 = t_8.f_1.clone();
t_49 = t_8.f_0.clone();
t_50 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_49.clone(), Big::S(0i64))) | (__nm_ble(t_50, t_49.clone())))) != 0 {
__nm_fail("std.array.merge", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_51 = a1[__nm_ix(((__nm_btos(t_49)) as u64))].clone();
t_52 = { let mut __t = t_48; let __v = t_51; __nm_push("std.array.merge", &mut __t, __v); __t };
r_61 = Tstd_Tuple2_99d4e43b { f_0: t_47, f_1: t_52 };
}
__nm_Tstd_Ordering::C2 => {
t_53 = t_8.f_0.clone();
t_54 = Big::S(1i64);
t_55 = __nm_badd(t_53, t_54);
t_56 = t_8.f_1.clone();
t_57 = t_8.f_0.clone();
t_58 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_57.clone(), Big::S(0i64))) | (__nm_ble(t_58, t_57.clone())))) != 0 {
__nm_fail("std.array.merge", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_59 = a1[__nm_ix(((__nm_btos(t_57)) as u64))].clone();
t_60 = { let mut __t = t_56; let __v = t_59; __nm_push("std.array.merge", &mut __t, __v); __t };
r_61 = Tstd_Tuple2_99d4e43b { f_0: t_55, f_1: t_60 };
}
_ => {
__nm_trap();
}
}
}
r_62 = r_61;
}
r_63 = r_62;
}
t_8 = r_63;
t_10 = (t_10).wrapping_add(1u64);
}
return t_8.f_1.clone();
}

pub fn k_std_array_range_b5e8a0dd_u(mut a0: Big, mut a1: Big) -> Arc<Vec<Big>> {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_6: u8 = 0u8;
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut r_12: Arc<Vec<Big>> = Arc::new(Vec::new());
x_0 = __nm_bsub(a1, a0.clone());
t_1 = Big::S(0i64);
t_2 = __nm_ble(x_0.clone(), t_1);
if (t_2) != 0 {
r_12 = Arc::new(Vec::<Big>::new());
} else {
if (__nm_blt(x_0.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.array.range", &*(Arc::<str>::from("array: negative length")));
} else {
}
if (__nm_blt(Big::S(1073741824i64), x_0.clone())) != 0 {
__nm_fail("std.array.range", &*(Arc::<str>::from("alloc.size")));
} else {
}
t_3 = __nm_arr_make("std.array.range", ((__nm_btos(x_0)) as u64), 0u8);
t_4 = Arc::new(Vec::<Big>::new());
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_3.len() as u64);
'l_L_9: loop {
__nm_tick("std.array.range");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_3[__nm_ix(t_7)].clone();
t_10 = __nm_bofu((((t_5.len() as u64)) as u128));
t_11 = __nm_badd(a0.clone(), t_10);
{ let __v = t_11; __nm_push("std.array.range", &mut t_5, __v); }
t_7 = (t_7).wrapping_add(1u64);
}
r_12 = t_5;
}
return r_12;
}

pub fn k_std_array_remove_at_8a91e0cd_u(mut a0: Arc<Vec<Arc<str>>>, mut a1: Big) -> Arc<Vec<Arc<str>>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.remove_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = Big::S(1i64);
t_4 = __nm_badd(a1.clone(), t_3);
t_5 = __nm_bofu((((a0.len() as u64)) as u128));
t_6 = __nm_bsub(t_5, a1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), t_4.clone())) | (__nm_blt(__nm_bsub(t_9.clone(), t_4.clone()), t_8.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_10 = __nm_arr_slice("std.array.remove_at", a0, ((__nm_btos(t_4)) as u64), ((__nm_btos(t_8)) as u64));
return k_std_array_concat_2da9cacc_u(t_2, t_10);
}

pub fn k_std_array_sort_812ba335_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_c305c835) -> Arc<dyn Fn(Tstd_Tuple2_c305c835) -> Tstd_Ordering>>, mut a1: Arc<Vec<Tstd_Tuple2_c305c835>>) -> Arc<Vec<Tstd_Tuple2_c305c835>> {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut x_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
let mut r_13: Arc<Vec<Tstd_Tuple2_c305c835>> = Arc::new(Vec::new());
x_0 = __nm_bofu((((a1.len() as u64)) as u128));
t_1 = Big::S(1i64);
t_2 = __nm_ble(x_0.clone(), t_1);
if (t_2) != 0 {
r_13 = a1;
} else {
t_3 = Big::S(2i64);
if (__nm_beq(t_3.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.array.sort", &*(Arc::<str>::from("division by zero")));
} else {
}
x_4 = __nm_bediv(x_0.clone(), t_3);
t_5 = Big::S(0i64);
t_6 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(x_4.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), t_5.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), t_5.clone()), x_4.clone())))))))) != 0 {
__nm_fail("std.array.sort", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = __nm_arr_slice("std.array.sort", a1.clone(), ((__nm_btos(t_5)) as u64), ((__nm_btos(x_4.clone())) as u64));
t_8 = k_std_array_sort_812ba335_u(a0.clone(), t_7);
t_9 = __nm_bsub(x_0, x_4.clone());
t_10 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(x_4.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), Big::S(0i64))) | (((__nm_blt(t_10.clone(), x_4.clone())) | (__nm_blt(__nm_bsub(t_10.clone(), x_4.clone()), t_9.clone())))))))) != 0 {
__nm_fail("std.array.sort", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_11 = __nm_arr_slice("std.array.sort", a1, ((__nm_btos(x_4)) as u64), ((__nm_btos(t_9)) as u64));
t_12 = k_std_array_sort_812ba335_u(a0.clone(), t_11);
r_13 = k_std_array_merge_8304c778_u(a0, t_8, t_12);
}
return r_13;
}

pub fn k_std_array_sort_e4fbcee1_u(mut a0: Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>, mut a1: Arc<Vec<u64>>) -> Arc<Vec<u64>> {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut x_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<u64>> = Arc::new(Vec::new());
let mut r_13: Arc<Vec<u64>> = Arc::new(Vec::new());
x_0 = __nm_bofu((((a1.len() as u64)) as u128));
t_1 = Big::S(1i64);
t_2 = __nm_ble(x_0.clone(), t_1);
if (t_2) != 0 {
r_13 = a1;
} else {
t_3 = Big::S(2i64);
if (__nm_beq(t_3.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.array.sort", &*(Arc::<str>::from("division by zero")));
} else {
}
x_4 = __nm_bediv(x_0.clone(), t_3);
t_5 = Big::S(0i64);
t_6 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(x_4.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), t_5.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), t_5.clone()), x_4.clone())))))))) != 0 {
__nm_fail("std.array.sort", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = __nm_arr_slice("std.array.sort", a1.clone(), ((__nm_btos(t_5)) as u64), ((__nm_btos(x_4.clone())) as u64));
t_8 = k_std_array_sort_e4fbcee1_u(a0.clone(), t_7);
t_9 = __nm_bsub(x_0, x_4.clone());
t_10 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(x_4.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), Big::S(0i64))) | (((__nm_blt(t_10.clone(), x_4.clone())) | (__nm_blt(__nm_bsub(t_10.clone(), x_4.clone()), t_9.clone())))))))) != 0 {
__nm_fail("std.array.sort", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_11 = __nm_arr_slice("std.array.sort", a1, ((__nm_btos(x_4)) as u64), ((__nm_btos(t_9)) as u64));
t_12 = k_std_array_sort_e4fbcee1_u(a0.clone(), t_11);
r_13 = k_std_array_merge_7013c3e8_u(a0, t_8, t_12);
}
return r_13;
}

pub fn k_std_array_tabulate_29d1614a_u(mut a0: Big, mut a1: Arc<dyn Fn(Big) -> Big>) -> Arc<Vec<Big>> {
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut t_2: Big = Big::default();
let mut t_3: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut r_8: Arc<Vec<Big>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_blt(a0.clone(), t_0);
if (t_1) != 0 {
r_8 = Arc::new(Vec::<Big>::new());
} else {
t_2 = Big::S(0i64);
t_3 = k_std_array_range_b5e8a0dd_u(t_2, a0);
t_4 = Arc::new(Vec::<Big>::new());
t_5 = 0u64;
t_6 = (t_3.len() as u64);
'l_L_7: loop {
__nm_tick("std.array.tabulate");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
{ let __v = (&*(a1.clone()))(t_3[__nm_ix(t_5)].clone()); __nm_push("std.array.tabulate", &mut t_4, __v); }
t_5 = (t_5).wrapping_add(1u64);
}
r_8 = t_4;
}
return r_8;
}

pub fn k_std_array_tabulate_359b5a43_u(mut a0: Big, mut a1: Arc<dyn Fn(Big) -> Arc<str>>) -> Arc<Vec<Arc<str>>> {
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut t_2: Big = Big::default();
let mut t_3: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut r_8: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_blt(a0.clone(), t_0);
if (t_1) != 0 {
r_8 = Arc::new(Vec::<Arc<str>>::new());
} else {
t_2 = Big::S(0i64);
t_3 = k_std_array_range_b5e8a0dd_u(t_2, a0);
t_4 = Arc::new(Vec::<Arc<str>>::new());
t_5 = 0u64;
t_6 = (t_3.len() as u64);
'l_L_7: loop {
__nm_tick("std.array.tabulate");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
{ let __v = (&*(a1.clone()))(t_3[__nm_ix(t_5)].clone()); __nm_push("std.array.tabulate", &mut t_4, __v); }
t_5 = (t_5).wrapping_add(1u64);
}
r_8 = t_4;
}
return r_8;
}

pub fn k_std_array_tabulate_bd59c5d5_u(mut a0: Big, mut a1: Arc<dyn Fn(Big) -> u8>) -> Arc<Vec<u8>> {
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut t_2: Big = Big::default();
let mut t_3: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut r_8: Arc<Vec<u8>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_blt(a0.clone(), t_0);
if (t_1) != 0 {
r_8 = Arc::new(Vec::<u8>::new());
} else {
t_2 = Big::S(0i64);
t_3 = k_std_array_range_b5e8a0dd_u(t_2, a0);
t_4 = Arc::new(Vec::<u8>::new());
t_5 = 0u64;
t_6 = (t_3.len() as u64);
'l_L_7: loop {
__nm_tick("std.array.tabulate");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
{ let __v = (&*(a1.clone()))(t_3[__nm_ix(t_5)].clone()); __nm_push("std.array.tabulate", &mut t_4, __v); }
t_5 = (t_5).wrapping_add(1u64);
}
r_8 = t_4;
}
return r_8;
}

pub fn k_std_array_tabulate_c22c5a41_u(mut a0: Big, mut a1: Arc<dyn Fn(Big) -> u32>) -> Arc<Vec<u32>> {
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut t_2: Big = Big::default();
let mut t_3: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut r_8: Arc<Vec<u32>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_blt(a0.clone(), t_0);
if (t_1) != 0 {
r_8 = Arc::new(Vec::<u32>::new());
} else {
t_2 = Big::S(0i64);
t_3 = k_std_array_range_b5e8a0dd_u(t_2, a0);
t_4 = Arc::new(Vec::<u32>::new());
t_5 = 0u64;
t_6 = (t_3.len() as u64);
'l_L_7: loop {
__nm_tick("std.array.tabulate");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
{ let __v = (&*(a1.clone()))(t_3[__nm_ix(t_5)].clone()); __nm_push("std.array.tabulate", &mut t_4, __v); }
t_5 = (t_5).wrapping_add(1u64);
}
r_8 = t_4;
}
return r_8;
}

pub fn k_std_set_insert_9d1a40e7_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>, mut a1: Tstd_Set_284063f7, mut a2: Arc<str>) -> Tstd_Set_284063f7 {
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_2: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_11: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_std_set_insert_9d1a40e7_u_l_0(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_2 = k_std_set_elements_d9bfcab4(a1.clone());
x_3 = k_std_array_bsearch_0979e8d9_u(a0, t_1, t_2, a2.clone());
t_4 = Big::S(0i64);
t_5 = __nm_ble(t_4, x_3.clone());
if (t_5) != 0 {
r_11 = a1;
} else {
t_6 = k_std_set_elements_d9bfcab4(a1);
t_7 = __nm_bneg(x_3);
t_8 = Big::S(1i64);
t_9 = __nm_bsub(t_7, t_8);
t_10 = k_std_array_insert_at_7a5a6311_u(t_6, t_9, a2);
r_11 = Tstd_Set_284063f7 { f_0: t_10 };
}
return r_11;
}

pub fn k_std_set_of_array_7ceb5b19_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>, mut a1: Arc<Vec<Arc<str>>>) -> Tstd_Set_284063f7 {
let mut t_0: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_1: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
t_0 = k_std_set_empty_f00da84b();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("std.set.of_array");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
t_1 = k_std_set_insert_9d1a40e7_u(a0.clone(), t_1, t_2);
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_std_set_union_d531662b_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>, mut a1: Tstd_Set_284063f7, mut a2: Tstd_Set_284063f7) -> Tstd_Set_284063f7 {
let mut t_0: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
t_0 = k_std_set_elements_d9bfcab4(a2);
t_1 = a1;
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("std.set.union");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = t_0[__nm_ix(t_3)].clone();
t_1 = k_std_set_insert_9d1a40e7_u(a0.clone(), t_1, t_2);
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

