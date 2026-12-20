#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmp_rt::*;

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
r_12 = k_std_array_range_b5e8a0dd_u_k4a77f26e();
} else {
if (__nm_blt(x_0.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.array.range", &*{Arc::new(String::from("array: negative length"))});
} else {
}
if (__nm_blt(Big::S(1073741824i64), x_0.clone())) != 0 {
__nm_fail("std.array.range", &*{Arc::new(String::from("alloc.size"))});
} else {
}
t_3 = __nm_arr_make("std.array.range", ((__nm_btos(x_0)) as u64), 0u8);
t_4 = k_std_array_range_b5e8a0dd_u_k4a77f26e();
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

fn k_std_array_range_b5e8a0dd_u_k4a77f26e__nm_init() -> Arc<Vec<Big>> {
return Arc::new(Vec::<Big>::new());
}

pub fn k_std_array_range_b5e8a0dd_u_k4a77f26e() -> Arc<Vec<Big>> { __nm_konst(17327428293228462651u64, "k_std_array_range_b5e8a0dd_u_k4a77f26e", k_std_array_range_b5e8a0dd_u_k4a77f26e__nm_init) }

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
r_8 = k_std_array_tabulate_bd59c5d5_u_kc07c7b96();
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

fn k_std_array_tabulate_bd59c5d5_u_kc07c7b96__nm_init() -> Arc<Vec<u8>> {
return Arc::new(Vec::<u8>::new());
}

pub fn k_std_array_tabulate_bd59c5d5_u_kc07c7b96() -> Arc<Vec<u8>> { __nm_konst(15956653816210833617u64, "k_std_array_tabulate_bd59c5d5_u_kc07c7b96", k_std_array_tabulate_bd59c5d5_u_kc07c7b96__nm_init) }

pub fn k_std_char_code_b1b749bb(mut a0: u32) -> Big {
return __nm_bofu(((a0) as u128));
}

pub fn k_std_char_is_ascii_alnum_1395ebdd(mut a0: u32) -> u8 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut r_4: u8 = 0u8;
let mut t_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut t_7: Big = Big::default();
let mut r_8: u8 = 0u8;
let mut t_9: Big = Big::default();
let mut t_10: u8 = 0u8;
let mut t_11: Big = Big::default();
let mut r_12: u8 = 0u8;
let mut r_13: u8 = 0u8;
let mut r_14: u8 = 0u8;
x_0 = __nm_bofu(((a0) as u128));
t_1 = Big::S(48i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = Big::S(57i64);
r_4 = __nm_ble(x_0.clone(), t_3);
} else {
r_4 = 0u8;
}
if (r_4) != 0 {
r_14 = 1u8;
} else {
t_5 = Big::S(65i64);
t_6 = __nm_ble(t_5, x_0.clone());
if (t_6) != 0 {
t_7 = Big::S(90i64);
r_8 = __nm_ble(x_0.clone(), t_7);
} else {
r_8 = 0u8;
}
if (r_8) != 0 {
r_13 = 1u8;
} else {
t_9 = Big::S(97i64);
t_10 = __nm_ble(t_9, x_0.clone());
if (t_10) != 0 {
t_11 = Big::S(122i64);
r_12 = __nm_ble(x_0, t_11);
} else {
r_12 = 0u8;
}
r_13 = r_12;
}
r_14 = r_13;
}
return r_14;
}

pub fn k_std_str_all_chars_2cab6ee1_u(mut a0: Arc<String>, mut a1: Arc<dyn Fn(u32) -> u8>) -> u8 {
let mut t_0: Big = Big::default();
t_0 = Big::S(0i64);
return k_std_str_all_chars_go_133a2c7f_u(a0, a1, t_0);
}

pub fn k_std_str_all_chars_go_133a2c7f_u(mut a0: Arc<String>, mut a1: Arc<dyn Fn(u32) -> u8>, mut a2: Big) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut t_2: u32 = 0u32;
let mut t_3: u8 = 0u8;
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut r_6: u8 = 0u8;
let mut r_7: u8 = 0u8;
let mut tcp_a0: Arc<String> = Arc::new(String::new());
let mut tcp_a1: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut tcp_a2: Big = Big::default();
'l_tail: loop {
__nm_tick("std.str.all_chars_go");
t_0 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_1 = __nm_ble(t_0, a2.clone());
if (t_1) != 0 {
r_7 = 1u8;
} else {
t_2 = k_std_str_char_at_1cb2f1fd_u(a0.clone(), a2.clone());
t_3 = (&*(a1.clone()))(t_2);
if (t_3) != 0 {
t_4 = k_std_utf8_width_51d15399_u(a0.clone(), a2.clone());
t_5 = __nm_badd(a2, t_4);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
} else {
r_6 = 0u8;
}
r_7 = r_6;
}
return r_7;
}
}

pub fn k_std_str_bytes_33c0a508(mut a0: Arc<String>) -> Arc<Vec<u8>> {
let mut t_0: Big = Big::default();
let mut t_4: Arc<dyn Fn(Big) -> u8> = (Arc::new(|_p0: Big| -> u8 { __nm_trap() }) as Arc<dyn Fn(Big) -> u8>);
t_0 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_4 = { let __c0 = a0; (Arc::new(move |_a0: Big| -> u8 { k_std_str_bytes_33c0a508_l_1(__c0.clone(), _a0) }) as Arc<dyn Fn(Big) -> u8>) };
return k_std_array_tabulate_bd59c5d5_u(t_0, t_4);
}

pub fn k_std_str_bytes_33c0a508_l_1(mut cp_2: Arc<String>, mut a0: Big) -> u8 {
let mut t_3: Big = Big::default();
t_3 = __nm_bofu(((__nm_sblen(&*{cp_2.clone()})) as u128));
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_ble(t_3, a0.clone())))) != 0 {
__nm_fail("std.str.bytes", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
return __nm_sbat(&*{cp_2}, ((__nm_btos(a0)) as u64));
}

pub fn k_std_str_char_at_1cb2f1fd_u(mut a0: Arc<String>, mut a1: Big) -> u32 {
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut x_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut t_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: u8 = 0u8;
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: u8 = 0u8;
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut t_23: Big = Big::default();
let mut t_24: Big = Big::default();
let mut t_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut t_27: u8 = 0u8;
let mut t_28: Big = Big::default();
let mut t_29: Big = Big::default();
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut t_32: Big = Big::default();
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut t_36: Big = Big::default();
let mut t_37: u8 = 0u8;
let mut t_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: Big = Big::default();
let mut t_44: Big = Big::default();
let mut t_45: Big = Big::default();
let mut t_46: Big = Big::default();
let mut t_47: Big = Big::default();
let mut t_48: u8 = 0u8;
let mut t_49: Big = Big::default();
let mut t_50: Big = Big::default();
let mut t_51: Big = Big::default();
let mut t_52: Big = Big::default();
let mut t_53: Big = Big::default();
let mut t_54: Big = Big::default();
let mut t_55: Big = Big::default();
let mut t_56: Big = Big::default();
let mut t_57: Big = Big::default();
let mut t_58: u8 = 0u8;
let mut t_59: Big = Big::default();
let mut t_60: Big = Big::default();
let mut t_61: Big = Big::default();
let mut t_62: Big = Big::default();
let mut t_63: Big = Big::default();
let mut t_64: Big = Big::default();
let mut t_65: Big = Big::default();
let mut t_66: Big = Big::default();
let mut t_67: Big = Big::default();
let mut t_68: u8 = 0u8;
let mut t_69: Big = Big::default();
let mut t_70: Big = Big::default();
let mut t_71: Big = Big::default();
let mut r_72: Big = Big::default();
let mut r_73: Big = Big::default();
let mut r_74: Big = Big::default();
let mut x_75: Big = Big::default();
let mut t_76: u32 = 0u32;
t_0 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_0, a1.clone())))) != 0 {
__nm_fail("std.str.char_at", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_1 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(a1.clone())) as u64));
x_2 = __nm_bofu(((t_1) as u128));
t_3 = Big::S(128i64);
t_4 = __nm_blt(x_2.clone(), t_3);
if (t_4) != 0 {
r_74 = x_2;
} else {
t_5 = Big::S(224i64);
t_6 = __nm_blt(x_2.clone(), t_5);
if (t_6) != 0 {
t_7 = Big::S(192i64);
t_8 = __nm_bsub(x_2, t_7);
t_9 = Big::S(64i64);
t_10 = __nm_bmul(t_8, t_9);
t_11 = Big::S(1i64);
t_12 = __nm_badd(a1, t_11);
t_13 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_12.clone(), Big::S(0i64))) | (__nm_ble(t_13, t_12.clone())))) != 0 {
__nm_fail("std.str.char_at", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_14 = __nm_sbat(&*{a0}, ((__nm_btos(t_12)) as u64));
t_15 = __nm_bofu(((t_14) as u128));
t_16 = Big::S(128i64);
t_17 = __nm_bsub(t_15, t_16);
r_73 = __nm_badd(t_10, t_17);
} else {
t_18 = Big::S(240i64);
t_19 = __nm_blt(x_2.clone(), t_18);
if (t_19) != 0 {
t_20 = Big::S(224i64);
t_21 = __nm_bsub(x_2, t_20);
t_22 = Big::S(4096i64);
t_23 = __nm_bmul(t_21, t_22);
t_24 = Big::S(1i64);
t_25 = __nm_badd(a1.clone(), t_24);
t_26 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_25.clone(), Big::S(0i64))) | (__nm_ble(t_26, t_25.clone())))) != 0 {
__nm_fail("std.str.char_at", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_27 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_25)) as u64));
t_28 = __nm_bofu(((t_27) as u128));
t_29 = Big::S(128i64);
t_30 = __nm_bsub(t_28, t_29);
t_31 = Big::S(64i64);
t_32 = __nm_bmul(t_30, t_31);
t_33 = __nm_badd(t_23, t_32);
t_34 = Big::S(2i64);
t_35 = __nm_badd(a1, t_34);
t_36 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_35.clone(), Big::S(0i64))) | (__nm_ble(t_36, t_35.clone())))) != 0 {
__nm_fail("std.str.char_at", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_37 = __nm_sbat(&*{a0}, ((__nm_btos(t_35)) as u64));
t_38 = __nm_bofu(((t_37) as u128));
t_39 = Big::S(128i64);
t_40 = __nm_bsub(t_38, t_39);
r_72 = __nm_badd(t_33, t_40);
} else {
t_41 = Big::S(240i64);
t_42 = __nm_bsub(x_2, t_41);
t_43 = Big::S(262144i64);
t_44 = __nm_bmul(t_42, t_43);
t_45 = Big::S(1i64);
t_46 = __nm_badd(a1.clone(), t_45);
t_47 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_46.clone(), Big::S(0i64))) | (__nm_ble(t_47, t_46.clone())))) != 0 {
__nm_fail("std.str.char_at", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_48 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_46)) as u64));
t_49 = __nm_bofu(((t_48) as u128));
t_50 = Big::S(128i64);
t_51 = __nm_bsub(t_49, t_50);
t_52 = Big::S(4096i64);
t_53 = __nm_bmul(t_51, t_52);
t_54 = __nm_badd(t_44, t_53);
t_55 = Big::S(2i64);
t_56 = __nm_badd(a1.clone(), t_55);
t_57 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_56.clone(), Big::S(0i64))) | (__nm_ble(t_57, t_56.clone())))) != 0 {
__nm_fail("std.str.char_at", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_58 = __nm_sbat(&*{a0.clone()}, ((__nm_btos(t_56)) as u64));
t_59 = __nm_bofu(((t_58) as u128));
t_60 = Big::S(128i64);
t_61 = __nm_bsub(t_59, t_60);
t_62 = Big::S(64i64);
t_63 = __nm_bmul(t_61, t_62);
t_64 = __nm_badd(t_54, t_63);
t_65 = Big::S(3i64);
t_66 = __nm_badd(a1, t_65);
t_67 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_66.clone(), Big::S(0i64))) | (__nm_ble(t_67, t_66.clone())))) != 0 {
__nm_fail("std.str.char_at", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_68 = __nm_sbat(&*{a0}, ((__nm_btos(t_66)) as u64));
t_69 = __nm_bofu(((t_68) as u128));
t_70 = Big::S(128i64);
t_71 = __nm_bsub(t_69, t_70);
r_72 = __nm_badd(t_64, t_71);
}
r_73 = r_72;
}
r_74 = r_73;
}
x_75 = r_74;
if (((__nm_blt(x_75.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), x_75.clone())))) != 0 {
__nm_fail("std.str.char_at", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_76 = ((__nm_btos(x_75)) as u32);
if ((((((t_76) >= (55296u32)) as u8)) & ((((((t_76) <= (57343u32)) as u8)) | ((((t_76) > (1114111u32)) as u8)))))) != 0 {
__nm_fail("std.str.char_at", &*{Arc::new(String::from("char: not a Unicode scalar value"))});
} else {
}
return t_76;
}

pub fn k_std_utf8_width_51d15399_u(mut a0: Arc<String>, mut a1: Big) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut x_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut t_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut t_7: Big = Big::default();
let mut t_8: u8 = 0u8;
let mut r_9: Big = Big::default();
let mut r_10: Big = Big::default();
let mut r_11: Big = Big::default();
t_0 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_0, a1.clone())))) != 0 {
__nm_fail("std.utf8.width", &*{Arc::new(String::from("str.byteAt: index out of range"))});
} else {
}
t_1 = __nm_sbat(&*{a0}, ((__nm_btos(a1)) as u64));
x_2 = __nm_bofu(((t_1) as u128));
t_3 = Big::S(128i64);
t_4 = __nm_blt(x_2.clone(), t_3);
if (t_4) != 0 {
r_11 = Big::S(1i64);
} else {
t_5 = Big::S(224i64);
t_6 = __nm_blt(x_2.clone(), t_5);
if (t_6) != 0 {
r_10 = Big::S(2i64);
} else {
t_7 = Big::S(240i64);
t_8 = __nm_blt(x_2, t_7);
if (t_8) != 0 {
r_9 = Big::S(3i64);
} else {
r_9 = Big::S(4i64);
}
r_10 = r_9;
}
r_11 = r_10;
}
return r_11;
}

