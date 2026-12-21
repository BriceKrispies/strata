#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;
use nmkp_std::*;
use nmkp_std_set::*;

pub fn k_std_array_all_12daa9cd_u(mut a0: Arc<dyn Fn(Big) -> u8>, mut a1: Arc<Vec<Big>>) -> u8 {
let mut t_0: u8;
let mut t_2: u64;
let mut t_3: u64;
t_0 = 1u8;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.all");
let mut t_1: Big;
let mut r_5: u8;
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
let mut t_0: u8;
let mut t_2: u64;
let mut t_3: u64;
t_0 = 1u8;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.all");
let mut t_1: u8;
let mut r_5: u8;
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
let mut t_0: u8;
let mut t_2: u64;
let mut t_3: u64;
t_0 = 1u8;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.all");
let mut t_1: Arc<Vec<u32>>;
let mut r_5: u8;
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

pub fn k_std_array_any_2cbde623_u(mut a0: Arc<dyn Fn(Arc<String>) -> u8>, mut a1: Arc<Vec<Arc<String>>>) -> u8 {
let mut t_0: u8;
let mut t_2: u64;
let mut t_3: u64;
t_0 = 0u8;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.any");
let mut t_1: Arc<String>;
let mut r_5: u8;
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
let mut t_0: u8;
let mut t_2: u64;
let mut t_3: u64;
t_0 = 0u8;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.any");
let mut t_1: Big;
let mut r_5: u8;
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

pub fn k_std_array_concat_2da9cacc_u(mut a0: Arc<Vec<Arc<String>>>, mut a1: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_2: u64;
let mut t_3: u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
let mut t_1: Arc<String>;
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
let mut t_0: Arc<Vec<Big>>;
let mut t_2: u64;
let mut t_3: u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
let mut t_1: Big;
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
let mut t_0: Arc<Vec<u8>>;
let mut t_2: u64;
let mut t_3: u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
let mut t_1: u8;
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

pub fn k_std_array_filter_f106dbf4_u(mut a0: Arc<dyn Fn(Arc<String>) -> u8>, mut a1: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_3: u64;
let mut t_4: u64;
t_0 = k_std_array_filter_f106dbf4_u_k52f893ad();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("std.array.filter");
let mut t_2: Arc<String>;
let mut t_6: u8;
let mut r_7: Arc<Vec<Arc<String>>>;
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

fn k_std_array_filter_f106dbf4_u_k52f893ad__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_std_array_filter_f106dbf4_u_k52f893ad() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_std_array_filter_f106dbf4_u_k52f893ad, k_std_array_filter_f106dbf4_u_k52f893ad__nm_init)) }

pub fn k_std_array_insert_at_68fab886_u(mut a0: Arc<Vec<Big>>, mut a1: Big, mut a2: Big) -> Arc<Vec<Big>> {
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: Arc<Vec<Big>>;
let mut t_3: Arc<Vec<Big>>;
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: Big;
let mut t_7: Arc<Vec<Big>>;
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{"array: out of bounds"});
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{"array: out of bounds"});
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_6d99f8a9_u(t_3, t_7);
}

pub fn k_std_array_insert_at_7a5a6311_u(mut a0: Arc<Vec<Arc<String>>>, mut a1: Big, mut a2: Arc<String>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: Arc<Vec<Arc<String>>>;
let mut t_3: Arc<Vec<Arc<String>>>;
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: Big;
let mut t_7: Arc<Vec<Arc<String>>>;
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{"array: out of bounds"});
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*{"array: out of bounds"});
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_2da9cacc_u(t_3, t_7);
}

pub fn k_std_array_range_b5e8a0dd_u(mut a0: Big, mut a1: Big) -> Arc<Vec<Big>> {
let mut x_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_12: Arc<Vec<Big>>;
x_0 = __nm_bsub(a1, a0.clone());
t_1 = Big::S(0i64);
t_2 = __nm_ble(x_0.clone(), t_1);
if (t_2) != 0 {
r_12 = k_std_array_range_b5e8a0dd_u_k4a77f26e();
} else {
let mut t_3: Arc<Vec<u8>>;
let mut t_4: Arc<Vec<Big>>;
let mut t_5: Arc<Vec<Big>>;
let mut t_7: u64;
let mut t_8: u64;
if (__nm_blt(x_0.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.array.range", &*{"array: negative length"});
} else {
}
if (__nm_blt(Big::S(1073741824i64), x_0.clone())) != 0 {
__nm_fail("std.array.range", &*{"alloc.size"});
} else {
}
t_3 = __nm_arr_make("std.array.range", ((__nm_btos(x_0)) as u64), 0u8);
t_4 = k_std_array_range_b5e8a0dd_u_k4a77f26e();
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_3.len() as u64);
'l_L_9: loop {
__nm_tick("std.array.range");
let mut t_6: u8;
let mut t_10: Big;
let mut t_11: Big;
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

fn k_std_array_range_b5e8a0dd_u_k4a77f26e__nm_init() -> Arc<Vec<Big>> {
return Arc::new(Vec::<Big>::new());
}

pub fn k_std_array_range_b5e8a0dd_u_k4a77f26e() -> Arc<Vec<Big>> { __NM_KS.with(|k| __nm_kget(&k.k_std_array_range_b5e8a0dd_u_k4a77f26e, k_std_array_range_b5e8a0dd_u_k4a77f26e__nm_init)) }

pub fn k_std_array_tabulate_29d1614a_u(mut a0: Big, mut a1: Arc<dyn Fn(Big) -> Big>) -> Arc<Vec<Big>> {
let mut t_0: Big;
let mut t_1: u8;
let mut r_8: Arc<Vec<Big>>;
t_0 = Big::S(0i64);
t_1 = __nm_blt(a0.clone(), t_0);
if (t_1) != 0 {
r_8 = k_std_array_tabulate_29d1614a_u_kd7f070d8();
} else {
let mut t_2: Big;
let mut t_3: Arc<Vec<Big>>;
let mut t_4: Arc<Vec<Big>>;
let mut t_5: u64;
let mut t_6: u64;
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

fn k_std_array_tabulate_29d1614a_u_kd7f070d8__nm_init() -> Arc<Vec<Big>> {
return Arc::new(Vec::<Big>::new());
}

pub fn k_std_array_tabulate_29d1614a_u_kd7f070d8() -> Arc<Vec<Big>> { __NM_KS.with(|k| __nm_kget(&k.k_std_array_tabulate_29d1614a_u_kd7f070d8, k_std_array_tabulate_29d1614a_u_kd7f070d8__nm_init)) }

pub fn k_std_array_tabulate_bd59c5d5_u(mut a0: Big, mut a1: Arc<dyn Fn(Big) -> u8>) -> Arc<Vec<u8>> {
let mut t_0: Big;
let mut t_1: u8;
let mut r_8: Arc<Vec<u8>>;
t_0 = Big::S(0i64);
t_1 = __nm_blt(a0.clone(), t_0);
if (t_1) != 0 {
r_8 = k_std_array_tabulate_bd59c5d5_u_kc07c7b96();
} else {
let mut t_2: Big;
let mut t_3: Arc<Vec<Big>>;
let mut t_4: Arc<Vec<u8>>;
let mut t_5: u64;
let mut t_6: u64;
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

fn k_std_array_tabulate_bd59c5d5_u_kc07c7b96__nm_init() -> Arc<Vec<u8>> {
return Arc::new(Vec::<u8>::new());
}

pub fn k_std_array_tabulate_bd59c5d5_u_kc07c7b96() -> Arc<Vec<u8>> { __NM_KS.with(|k| __nm_kget(&k.k_std_array_tabulate_bd59c5d5_u_kc07c7b96, k_std_array_tabulate_bd59c5d5_u_kc07c7b96__nm_init)) }

pub fn k_std_array_tabulate_c22c5a41_u(mut a0: Big, mut a1: Arc<dyn Fn(Big) -> u32>) -> Arc<Vec<u32>> {
let mut t_0: Big;
let mut t_1: u8;
let mut r_8: Arc<Vec<u32>>;
t_0 = Big::S(0i64);
t_1 = __nm_blt(a0.clone(), t_0);
if (t_1) != 0 {
r_8 = k_std_array_tabulate_c22c5a41_u_k83dbedd1();
} else {
let mut t_2: Big;
let mut t_3: Arc<Vec<Big>>;
let mut t_4: Arc<Vec<u32>>;
let mut t_5: u64;
let mut t_6: u64;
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

fn k_std_array_tabulate_c22c5a41_u_k83dbedd1__nm_init() -> Arc<Vec<u32>> {
return Arc::new(Vec::<u32>::new());
}

pub fn k_std_array_tabulate_c22c5a41_u_k83dbedd1() -> Arc<Vec<u32>> { __NM_KS.with(|k| __nm_kget(&k.k_std_array_tabulate_c22c5a41_u_k83dbedd1, k_std_array_tabulate_c22c5a41_u_k83dbedd1__nm_init)) }

pub fn k_std_set_insert_28153eaf_u(mut a0: Arc<dyn Fn(Big) -> Arc<dyn Fn(Big) -> Tstd_Ordering>>, mut a1: Tstd_Set_faa657b3, mut a2: Big) -> Tstd_Set_faa657b3 {
let mut t_1: Arc<dyn Fn(Big) -> Big>;
let mut t_2: Arc<Vec<Big>>;
let mut x_3: Big;
let mut t_4: Big;
let mut t_5: u8;
let mut r_11: Tstd_Set_faa657b3;
t_1 = { (Arc::new(move |_a0: Big| -> Big { k_std_set_insert_28153eaf_u_l_0(_a0) }) as Arc<dyn Fn(Big) -> Big>) };
t_2 = k_std_set_elements_99646e91(a1.clone());
x_3 = k_std_array_bsearch_85c2e0a5_u(a0, t_1, t_2, a2.clone());
t_4 = Big::S(0i64);
t_5 = __nm_ble(t_4, x_3.clone());
if (t_5) != 0 {
r_11 = a1;
} else {
let mut t_6: Arc<Vec<Big>>;
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: Big;
let mut t_10: Arc<Vec<Big>>;
t_6 = k_std_set_elements_99646e91(a1);
t_7 = __nm_bneg(x_3);
t_8 = Big::S(1i64);
t_9 = __nm_bsub(t_7, t_8);
t_10 = k_std_array_insert_at_68fab886_u(t_6, t_9, a2);
r_11 = Tstd_Set_faa657b3 { f_0: t_10 };
}
return r_11;
}

pub fn k_std_set_insert_9d1a40e7_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Tstd_Set_284063f7, mut a2: Arc<String>) -> Tstd_Set_284063f7 {
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_2: Arc<Vec<Arc<String>>>;
let mut x_3: Big;
let mut t_4: Big;
let mut t_5: u8;
let mut r_11: Tstd_Set_284063f7;
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_std_set_insert_9d1a40e7_u_l_0(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_2 = k_std_set_elements_d9bfcab4(a1.clone());
x_3 = k_std_array_bsearch_0979e8d9_u(a0, t_1, t_2, a2.clone());
t_4 = Big::S(0i64);
t_5 = __nm_ble(t_4, x_3.clone());
if (t_5) != 0 {
r_11 = a1;
} else {
let mut t_6: Arc<Vec<Arc<String>>>;
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: Big;
let mut t_10: Arc<Vec<Arc<String>>>;
t_6 = k_std_set_elements_d9bfcab4(a1);
t_7 = __nm_bneg(x_3);
t_8 = Big::S(1i64);
t_9 = __nm_bsub(t_7, t_8);
t_10 = k_std_array_insert_at_7a5a6311_u(t_6, t_9, a2);
r_11 = Tstd_Set_284063f7 { f_0: t_10 };
}
return r_11;
}

pub fn k_std_set_of_array_7ceb5b19_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Arc<Vec<Arc<String>>>) -> Tstd_Set_284063f7 {
let mut t_0: Tstd_Set_284063f7;
let mut t_1: Tstd_Set_284063f7;
let mut t_3: u64;
let mut t_4: u64;
t_0 = k_std_set_empty_f00da84b();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("std.set.of_array");
let mut t_2: Arc<String>;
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

pub fn k_std_set_union_d531662b_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Tstd_Set_284063f7, mut a2: Tstd_Set_284063f7) -> Tstd_Set_284063f7 {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Tstd_Set_284063f7;
let mut t_3: u64;
let mut t_4: u64;
t_0 = k_std_set_elements_d9bfcab4(a2);
t_1 = a1;
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("std.set.union");
let mut t_2: Arc<String>;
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

struct __nm_Ks {
k_std_array_filter_f106dbf4_u_k52f893ad: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_std_array_range_b5e8a0dd_u_k4a77f26e: std::cell::RefCell<Option<Arc<Vec<Big>>>>,
k_std_array_tabulate_29d1614a_u_kd7f070d8: std::cell::RefCell<Option<Arc<Vec<Big>>>>,
k_std_array_tabulate_bd59c5d5_u_kc07c7b96: std::cell::RefCell<Option<Arc<Vec<u8>>>>,
k_std_array_tabulate_c22c5a41_u_k83dbedd1: std::cell::RefCell<Option<Arc<Vec<u32>>>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { k_std_array_filter_f106dbf4_u_k52f893ad: std::cell::RefCell::new(None), k_std_array_range_b5e8a0dd_u_k4a77f26e: std::cell::RefCell::new(None), k_std_array_tabulate_29d1614a_u_kd7f070d8: std::cell::RefCell::new(None), k_std_array_tabulate_bd59c5d5_u_kc07c7b96: std::cell::RefCell::new(None), k_std_array_tabulate_c22c5a41_u_k83dbedd1: std::cell::RefCell::new(None), } }; }

