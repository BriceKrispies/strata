#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_set::*;
use nmk_std_str_cyc_1::*;
use nmk_std_str_cyc_3::*;
use nmk_std_utf8::*;

pub fn k_std_str_all_chars_2cab6ee1_u(mut a0: Arc<str>, mut a1: Arc<dyn Fn(u32) -> u8>) -> u8 {
let mut t_0: Big = Big::default();
t_0 = Big::S(0i64);
return k_std_str_all_chars_go_133a2c7f_u(a0, a1, t_0);
}

pub fn k_std_str_all_chars_go_133a2c7f_u(mut a0: Arc<str>, mut a1: Arc<dyn Fn(u32) -> u8>, mut a2: Big) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut t_2: u32 = 0u32;
let mut t_3: u8 = 0u8;
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut r_6: u8 = 0u8;
let mut r_7: u8 = 0u8;
let mut tcp_a0: Arc<str> = Arc::<str>::from("");
let mut tcp_a1: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut tcp_a2: Big = Big::default();
'l_tail: loop {
__nm_tick("std.str.all_chars_go");
t_0 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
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

pub fn k_std_str_char_len_96e96389(mut a0: Arc<str>) -> Big {
return __nm_bofu(((__nm_slen(&*(a0))) as u128));
}

pub fn k_std_str_char_offset_f3d50c40_u(mut a0: Arc<str>, mut a1: Big, mut a2: Big) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut t_2: Big = Big::default();
let mut r_3: u8 = 0u8;
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut r_8: Big = Big::default();
let mut tcp_a0: Arc<str> = Arc::<str>::from("");
let mut tcp_a1: Big = Big::default();
let mut tcp_a2: Big = Big::default();
'l_tail: loop {
__nm_tick("std.str.char_offset");
t_0 = Big::S(0i64);
t_1 = __nm_ble(a2.clone(), t_0);
if (t_1) != 0 {
r_3 = 1u8;
} else {
t_2 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
r_3 = __nm_ble(t_2, a1.clone());
}
if (r_3) != 0 {
r_8 = a1;
} else {
t_4 = k_std_utf8_width_51d15399_u(a0.clone(), a1.clone());
t_5 = __nm_badd(a1, t_4);
t_6 = Big::S(1i64);
t_7 = __nm_bsub(a2, t_6);
tcp_a0 = a0;
tcp_a1 = t_5;
tcp_a2 = t_7;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
return r_8;
}
}

pub fn k_std_str_contains_d3ca5232_u(mut a0: Arc<str>, mut a1: Arc<str>) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = k_std_str_find_f01bda8b_u(a0, a1);
return __nm_ble(t_0, t_1);
}

pub fn k_std_str_find_f01bda8b_u(mut a0: Arc<str>, mut a1: Arc<str>) -> Big {
let mut t_12: Arc<dyn Fn(Big) -> Big> = (Arc::new(|_p0: Big| -> Big { __nm_trap() }) as Arc<dyn Fn(Big) -> Big>);
let mut t_13: Big = Big::default();
t_12 = { let __c0 = a0; let __c1 = a1; (Arc::new(move |_a0: Big| -> Big { k_std_str_find_f01bda8b_u_l_0(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Big) -> Big>) };
t_13 = Big::S(0i64);
return (&*(t_12))(t_13);
}

pub fn k_std_str_find_f01bda8b_u_l_0(mut cp_1: Arc<str>, mut cp_3: Arc<str>, mut a0: Big) -> Big {
let mut t_2: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut t_7: u8 = 0u8;
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut r_10: Big = Big::default();
let mut r_11: Big = Big::default();
let mut slf: Arc<dyn Fn(Big) -> Big> = (Arc::new(|_p0: Big| -> Big { __nm_trap() }) as Arc<dyn Fn(Big) -> Big>);
slf = { let __c0 = cp_1.clone(); let __c1 = cp_3.clone(); (Arc::new(move |_a0: Big| -> Big { k_std_str_find_f01bda8b_u_l_0(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Big) -> Big>) };
t_2 = __nm_bofu(((__nm_sblen(&*(cp_1.clone()))) as u128));
t_4 = __nm_bofu(((__nm_sblen(&*(cp_3.clone()))) as u128));
t_5 = __nm_bsub(t_2, t_4);
t_6 = __nm_blt(t_5, a0.clone());
if (t_6) != 0 {
r_11 = Big::S(-1i64);
} else {
t_7 = k_std_str_match_at_25fbe145_u(cp_1, cp_3, a0.clone());
if (t_7) != 0 {
r_10 = a0;
} else {
t_8 = Big::S(1i64);
t_9 = __nm_badd(a0, t_8);
r_10 = (&*(slf))(t_9);
}
r_11 = r_10;
}
return r_11;
}

pub fn k_std_str_grapheme_count_2b5b6d92(mut a0: Arc<str>) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = Big::S(0i64);
t_2 = Big::S(0i64);
t_3 = Big::S(0i64);
t_4 = Big::S(0i64);
t_5 = Big::S(0i64);
t_6 = Big::S(0i64);
return k_std_str_grapheme_count_go_aac50be1_u(a0, t_0, t_1, t_2, t_3, t_4, t_5, t_6);
}

pub fn k_std_str_grapheme_count_go_aac50be1_u(mut a0: Arc<str>, mut a1: Big, mut a2: Big, mut a3: Big, mut a4: Big, mut a5: Big, mut a6: Big, mut a7: Big) -> Big {
let mut x_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut r_4: Big = Big::default();
let mut t_5: u32 = 0u32;
let mut t_6: Big = Big::default();
let mut x_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: u8 = 0u8;
let mut r_10: u8 = 0u8;
let mut x_11: u8 = 0u8;
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut t_19: Big = Big::default();
let mut r_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut t_23: Big = Big::default();
let mut t_24: u8 = 0u8;
let mut t_25: Big = Big::default();
let mut t_26: u8 = 0u8;
let mut t_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut t_29: Big = Big::default();
let mut r_30: u8 = 0u8;
let mut t_31: Big = Big::default();
let mut t_32: u8 = 0u8;
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut r_36: u8 = 0u8;
let mut r_37: Big = Big::default();
let mut r_38: Big = Big::default();
let mut r_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut x_43: Big = Big::default();
let mut t_44: Big = Big::default();
let mut t_45: u8 = 0u8;
let mut t_46: Big = Big::default();
let mut t_47: u8 = 0u8;
let mut t_48: Big = Big::default();
let mut r_49: u8 = 0u8;
let mut r_50: Big = Big::default();
let mut r_51: Big = Big::default();
let mut t_52: Big = Big::default();
let mut r_53: Big = Big::default();
let mut r_54: Big = Big::default();
let mut tcp_a0: Arc<str> = Arc::<str>::from("");
let mut tcp_a1: Big = Big::default();
let mut tcp_a2: Big = Big::default();
let mut tcp_a3: Big = Big::default();
let mut tcp_a4: Big = Big::default();
let mut tcp_a5: Big = Big::default();
let mut tcp_a6: Big = Big::default();
let mut tcp_a7: Big = Big::default();
'l_tail: loop {
__nm_tick("std.str.grapheme_count_go");
x_0 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
t_1 = __nm_ble(x_0.clone(), a1.clone());
if (t_1) != 0 {
t_2 = __nm_blt(a2, x_0);
if (t_2) != 0 {
t_3 = Big::S(1i64);
r_4 = __nm_badd(a7, t_3);
} else {
r_4 = a7;
}
r_54 = r_4;
} else {
t_5 = k_std_str_char_at_1cb2f1fd_u(a0.clone(), a1.clone());
t_6 = __nm_bofu(((t_5) as u128));
x_7 = k_std_unicode_grapheme_class_d7fadfc9(t_6);
t_8 = Big::S(0i64);
t_9 = __nm_blt(t_8, a1.clone());
if (t_9) != 0 {
r_10 = k_std_unicode_grapheme_break_86125aed_u(a3, x_7.clone(), a4.clone(), a5.clone(), a6.clone());
} else {
r_10 = 0u8;
}
x_11 = r_10;
t_12 = k_std_utf8_width_51d15399_u(a0.clone(), a1.clone());
t_13 = __nm_badd(a1.clone(), t_12);
if (x_11) != 0 {
r_14 = a1;
} else {
r_14 = a2;
}
t_15 = Big::S(16i64);
if (__nm_beq(t_15.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.str.grapheme_count_go", &*(Arc::<str>::from("division by zero")));
} else {
}
t_16 = __nm_bemod(x_7.clone(), t_15);
t_17 = Big::S(6i64);
t_18 = __nm_beq(t_16, t_17);
if (t_18) != 0 {
t_19 = Big::S(1i64);
r_20 = __nm_bsub(t_19, a4);
} else {
r_20 = Big::S(0i64);
}
t_21 = Big::S(64i64);
if (__nm_beq(t_21.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.str.grapheme_count_go", &*(Arc::<str>::from("division by zero")));
} else {
}
t_22 = __nm_bediv(x_7.clone(), t_21);
t_23 = Big::S(1i64);
t_24 = __nm_beq(t_22, t_23);
if (t_24) != 0 {
r_39 = Big::S(1i64);
} else {
t_25 = Big::S(1i64);
t_26 = __nm_beq(a5.clone(), t_25);
if (t_26) != 0 {
t_27 = Big::S(16i64);
if (__nm_beq(t_27.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.str.grapheme_count_go", &*(Arc::<str>::from("division by zero")));
} else {
}
t_28 = __nm_bemod(x_7.clone(), t_27);
t_29 = Big::S(4i64);
r_30 = __nm_beq(t_28, t_29);
} else {
r_30 = 0u8;
}
if (r_30) != 0 {
r_38 = Big::S(1i64);
} else {
t_31 = Big::S(1i64);
t_32 = __nm_beq(a5, t_31);
if (t_32) != 0 {
t_33 = Big::S(16i64);
if (__nm_beq(t_33.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.str.grapheme_count_go", &*(Arc::<str>::from("division by zero")));
} else {
}
t_34 = __nm_bemod(x_7.clone(), t_33);
t_35 = Big::S(5i64);
r_36 = __nm_beq(t_34, t_35);
} else {
r_36 = 0u8;
}
if (r_36) != 0 {
r_37 = Big::S(2i64);
} else {
r_37 = Big::S(0i64);
}
r_38 = r_37;
}
r_39 = r_38;
}
t_40 = Big::S(16i64);
if (__nm_beq(t_40.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.str.grapheme_count_go", &*(Arc::<str>::from("division by zero")));
} else {
}
t_41 = __nm_bediv(x_7.clone(), t_40);
t_42 = Big::S(4i64);
if (__nm_beq(t_42.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.str.grapheme_count_go", &*(Arc::<str>::from("division by zero")));
} else {
}
x_43 = __nm_bemod(t_41, t_42);
t_44 = Big::S(3i64);
t_45 = __nm_beq(x_43.clone(), t_44);
if (t_45) != 0 {
r_51 = Big::S(2i64);
} else {
t_46 = Big::S(2i64);
t_47 = __nm_beq(a6, t_46);
if (t_47) != 0 {
t_48 = Big::S(2i64);
r_49 = __nm_beq(x_43, t_48);
} else {
r_49 = 0u8;
}
if (r_49) != 0 {
r_50 = Big::S(2i64);
} else {
r_50 = Big::S(0i64);
}
r_51 = r_50;
}
if (x_11) != 0 {
t_52 = Big::S(1i64);
r_53 = __nm_badd(a7, t_52);
} else {
r_53 = a7;
}
tcp_a0 = a0;
tcp_a1 = t_13;
tcp_a2 = r_14;
tcp_a3 = x_7;
tcp_a4 = r_20;
tcp_a5 = r_39;
tcp_a6 = r_51;
tcp_a7 = r_53;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
a6 = tcp_a6;
a7 = tcp_a7;
continue 'l_tail;
}
return r_54;
}
}

pub fn k_std_str_graphemes_7bbe3377(mut a0: Arc<str>) -> Arc<Vec<Arc<str>>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = Big::S(0i64);
t_2 = Big::S(0i64);
t_3 = Big::S(0i64);
t_4 = Big::S(0i64);
t_5 = Big::S(0i64);
t_6 = Arc::new(Vec::<Arc<str>>::new());
return k_std_str_graphemes_go_ec4c1bc9_u(a0, t_0, t_1, t_2, t_3, t_4, t_5, t_6);
}

pub fn k_std_str_graphemes_go_ec4c1bc9_u(mut a0: Arc<str>, mut a1: Big, mut a2: Big, mut a3: Big, mut a4: Big, mut a5: Big, mut a6: Big, mut a7: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut x_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u64 = 0u64;
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut r_7: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_8: u32 = 0u32;
let mut t_9: Big = Big::default();
let mut x_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: u8 = 0u8;
let mut r_13: u8 = 0u8;
let mut x_14: u8 = 0u8;
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut r_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: u8 = 0u8;
let mut t_22: Big = Big::default();
let mut r_23: Big = Big::default();
let mut t_24: Big = Big::default();
let mut t_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut t_27: u8 = 0u8;
let mut t_28: Big = Big::default();
let mut t_29: u8 = 0u8;
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut t_32: Big = Big::default();
let mut r_33: u8 = 0u8;
let mut t_34: Big = Big::default();
let mut t_35: u8 = 0u8;
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut r_39: u8 = 0u8;
let mut r_40: Big = Big::default();
let mut r_41: Big = Big::default();
let mut r_42: Big = Big::default();
let mut t_43: Big = Big::default();
let mut t_44: Big = Big::default();
let mut t_45: Big = Big::default();
let mut x_46: Big = Big::default();
let mut t_47: Big = Big::default();
let mut t_48: u8 = 0u8;
let mut t_49: Big = Big::default();
let mut t_50: u8 = 0u8;
let mut t_51: Big = Big::default();
let mut r_52: u8 = 0u8;
let mut r_53: Big = Big::default();
let mut r_54: Big = Big::default();
let mut t_55: Big = Big::default();
let mut t_56: Big = Big::default();
let mut t_57: u64 = 0u64;
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut r_59: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_60: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut tcp_a0: Arc<str> = Arc::<str>::from("");
let mut tcp_a1: Big = Big::default();
let mut tcp_a2: Big = Big::default();
let mut tcp_a3: Big = Big::default();
let mut tcp_a4: Big = Big::default();
let mut tcp_a5: Big = Big::default();
let mut tcp_a6: Big = Big::default();
let mut tcp_a7: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
'l_tail: loop {
__nm_tick("std.str.graphemes_go");
x_0 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
t_1 = __nm_ble(x_0.clone(), a1.clone());
if (t_1) != 0 {
t_2 = __nm_blt(a2.clone(), x_0.clone());
if (t_2) != 0 {
t_3 = __nm_bsub(x_0, a2.clone());
t_4 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
if (((__nm_blt(a2.clone(), Big::S(0i64))) | (((__nm_blt(t_3.clone(), Big::S(0i64))) | (((__nm_blt(t_4.clone(), a2.clone())) | (__nm_blt(__nm_bsub(t_4.clone(), a2.clone()), t_3.clone())))))))) != 0 {
__nm_fail("std.str.graphemes_go", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_5 = (((__nm_btos(a2.clone())) as u64)).wrapping_add(((__nm_btos(t_3.clone())) as u64));
if ((((((__nm_sbound(&*(a0.clone()), ((__nm_btos(a2.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(a0.clone()), t_5)) == (0u8)) as u8)))) != 0 {
__nm_fail("std.str.graphemes_go", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_6 = __nm_sslice(&*(a0), ((__nm_btos(a2)) as u64), ((__nm_btos(t_3)) as u64));
r_7 = { let mut __t = a7; let __v = t_6; __nm_push("std.str.graphemes_go", &mut __t, __v); __t };
} else {
r_7 = a7;
}
r_60 = r_7;
} else {
t_8 = k_std_str_char_at_1cb2f1fd_u(a0.clone(), a1.clone());
t_9 = __nm_bofu(((t_8) as u128));
x_10 = k_std_unicode_grapheme_class_d7fadfc9(t_9);
t_11 = Big::S(0i64);
t_12 = __nm_blt(t_11, a1.clone());
if (t_12) != 0 {
r_13 = k_std_unicode_grapheme_break_86125aed_u(a3, x_10.clone(), a4.clone(), a5.clone(), a6.clone());
} else {
r_13 = 0u8;
}
x_14 = r_13;
t_15 = k_std_utf8_width_51d15399_u(a0.clone(), a1.clone());
t_16 = __nm_badd(a1.clone(), t_15);
if (x_14) != 0 {
r_17 = a1.clone();
} else {
r_17 = a2.clone();
}
t_18 = Big::S(16i64);
if (__nm_beq(t_18.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.str.graphemes_go", &*(Arc::<str>::from("division by zero")));
} else {
}
t_19 = __nm_bemod(x_10.clone(), t_18);
t_20 = Big::S(6i64);
t_21 = __nm_beq(t_19, t_20);
if (t_21) != 0 {
t_22 = Big::S(1i64);
r_23 = __nm_bsub(t_22, a4);
} else {
r_23 = Big::S(0i64);
}
t_24 = Big::S(64i64);
if (__nm_beq(t_24.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.str.graphemes_go", &*(Arc::<str>::from("division by zero")));
} else {
}
t_25 = __nm_bediv(x_10.clone(), t_24);
t_26 = Big::S(1i64);
t_27 = __nm_beq(t_25, t_26);
if (t_27) != 0 {
r_42 = Big::S(1i64);
} else {
t_28 = Big::S(1i64);
t_29 = __nm_beq(a5.clone(), t_28);
if (t_29) != 0 {
t_30 = Big::S(16i64);
if (__nm_beq(t_30.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.str.graphemes_go", &*(Arc::<str>::from("division by zero")));
} else {
}
t_31 = __nm_bemod(x_10.clone(), t_30);
t_32 = Big::S(4i64);
r_33 = __nm_beq(t_31, t_32);
} else {
r_33 = 0u8;
}
if (r_33) != 0 {
r_41 = Big::S(1i64);
} else {
t_34 = Big::S(1i64);
t_35 = __nm_beq(a5, t_34);
if (t_35) != 0 {
t_36 = Big::S(16i64);
if (__nm_beq(t_36.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.str.graphemes_go", &*(Arc::<str>::from("division by zero")));
} else {
}
t_37 = __nm_bemod(x_10.clone(), t_36);
t_38 = Big::S(5i64);
r_39 = __nm_beq(t_37, t_38);
} else {
r_39 = 0u8;
}
if (r_39) != 0 {
r_40 = Big::S(2i64);
} else {
r_40 = Big::S(0i64);
}
r_41 = r_40;
}
r_42 = r_41;
}
t_43 = Big::S(16i64);
if (__nm_beq(t_43.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.str.graphemes_go", &*(Arc::<str>::from("division by zero")));
} else {
}
t_44 = __nm_bediv(x_10.clone(), t_43);
t_45 = Big::S(4i64);
if (__nm_beq(t_45.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.str.graphemes_go", &*(Arc::<str>::from("division by zero")));
} else {
}
x_46 = __nm_bemod(t_44, t_45);
t_47 = Big::S(3i64);
t_48 = __nm_beq(x_46.clone(), t_47);
if (t_48) != 0 {
r_54 = Big::S(2i64);
} else {
t_49 = Big::S(2i64);
t_50 = __nm_beq(a6, t_49);
if (t_50) != 0 {
t_51 = Big::S(2i64);
r_52 = __nm_beq(x_46, t_51);
} else {
r_52 = 0u8;
}
if (r_52) != 0 {
r_53 = Big::S(2i64);
} else {
r_53 = Big::S(0i64);
}
r_54 = r_53;
}
if (x_14) != 0 {
t_55 = __nm_bsub(a1, a2.clone());
t_56 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
if (((__nm_blt(a2.clone(), Big::S(0i64))) | (((__nm_blt(t_55.clone(), Big::S(0i64))) | (((__nm_blt(t_56.clone(), a2.clone())) | (__nm_blt(__nm_bsub(t_56.clone(), a2.clone()), t_55.clone())))))))) != 0 {
__nm_fail("std.str.graphemes_go", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_57 = (((__nm_btos(a2.clone())) as u64)).wrapping_add(((__nm_btos(t_55.clone())) as u64));
if ((((((__nm_sbound(&*(a0.clone()), ((__nm_btos(a2.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(a0.clone()), t_57)) == (0u8)) as u8)))) != 0 {
__nm_fail("std.str.graphemes_go", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_58 = __nm_sslice(&*(a0.clone()), ((__nm_btos(a2)) as u64), ((__nm_btos(t_55)) as u64));
r_59 = { let mut __t = a7; let __v = t_58; __nm_push("std.str.graphemes_go", &mut __t, __v); __t };
} else {
r_59 = a7;
}
tcp_a0 = a0;
tcp_a1 = t_16;
tcp_a2 = r_17;
tcp_a3 = x_10;
tcp_a4 = r_23;
tcp_a5 = r_42;
tcp_a6 = r_54;
tcp_a7 = r_59;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
a6 = tcp_a6;
a7 = tcp_a7;
continue 'l_tail;
}
return r_60;
}
}

pub fn k_std_str_prefix_chars_8554a0ae_u(mut a0: Arc<str>, mut a1: Big) -> Arc<str> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: u64 = 0u64;
t_0 = Big::S(0i64);
t_1 = Big::S(0i64);
t_2 = k_std_str_char_offset_f3d50c40_u(a0.clone(), t_1, a1);
t_3 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(t_2.clone(), Big::S(0i64))) | (((__nm_blt(t_3.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_3.clone(), t_0.clone()), t_2.clone())))))))) != 0 {
__nm_fail("std.str.prefix_chars", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_4 = (((__nm_btos(t_0.clone())) as u64)).wrapping_add(((__nm_btos(t_2.clone())) as u64));
if ((((((__nm_sbound(&*(a0.clone()), ((__nm_btos(t_0.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(a0.clone()), t_4)) == (0u8)) as u8)))) != 0 {
__nm_fail("std.str.prefix_chars", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
return __nm_sslice(&*(a0), ((__nm_btos(t_0)) as u64), ((__nm_btos(t_2)) as u64));
}

pub fn k_std_unicode_grapheme_break_86125aed_u(mut a0: Big, mut a1: Big, mut a2: Big, mut a3: Big, mut a4: Big) -> u8 {
let mut t_0: Big = Big::default();
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut x_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Big = Big::default();
let mut r_7: u8 = 0u8;
let mut t_8: Big = Big::default();
let mut t_9: u8 = 0u8;
let mut t_10: Big = Big::default();
let mut r_11: u8 = 0u8;
let mut t_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut t_14: Big = Big::default();
let mut r_15: u8 = 0u8;
let mut t_16: Big = Big::default();
let mut t_17: u8 = 0u8;
let mut t_18: Big = Big::default();
let mut t_19: u8 = 0u8;
let mut t_20: Big = Big::default();
let mut t_21: u8 = 0u8;
let mut t_22: Big = Big::default();
let mut t_23: u8 = 0u8;
let mut t_24: Big = Big::default();
let mut t_25: u8 = 0u8;
let mut r_26: u8 = 0u8;
let mut r_27: u8 = 0u8;
let mut r_28: u8 = 0u8;
let mut r_29: u8 = 0u8;
let mut r_30: u8 = 0u8;
let mut t_31: Big = Big::default();
let mut t_32: u8 = 0u8;
let mut t_33: Big = Big::default();
let mut t_34: u8 = 0u8;
let mut r_35: u8 = 0u8;
let mut r_36: u8 = 0u8;
let mut t_37: Big = Big::default();
let mut t_38: u8 = 0u8;
let mut t_39: Big = Big::default();
let mut t_40: u8 = 0u8;
let mut r_41: u8 = 0u8;
let mut r_42: u8 = 0u8;
let mut r_43: u8 = 0u8;
let mut t_44: Big = Big::default();
let mut t_45: u8 = 0u8;
let mut t_46: Big = Big::default();
let mut t_47: u8 = 0u8;
let mut r_48: u8 = 0u8;
let mut r_49: u8 = 0u8;
let mut t_50: Big = Big::default();
let mut r_51: u8 = 0u8;
let mut t_52: Big = Big::default();
let mut t_53: u8 = 0u8;
let mut t_54: Big = Big::default();
let mut t_55: u8 = 0u8;
let mut r_56: u8 = 0u8;
let mut r_57: u8 = 0u8;
let mut t_58: Big = Big::default();
let mut t_59: u8 = 0u8;
let mut t_60: Big = Big::default();
let mut t_61: u8 = 0u8;
let mut t_62: Big = Big::default();
let mut t_63: u8 = 0u8;
let mut t_64: Big = Big::default();
let mut t_65: Big = Big::default();
let mut t_66: Big = Big::default();
let mut t_67: Big = Big::default();
let mut t_68: Big = Big::default();
let mut r_69: u8 = 0u8;
let mut t_70: Big = Big::default();
let mut t_71: u8 = 0u8;
let mut t_72: Big = Big::default();
let mut t_73: Big = Big::default();
let mut t_74: Big = Big::default();
let mut r_75: u8 = 0u8;
let mut t_76: Big = Big::default();
let mut t_77: u8 = 0u8;
let mut t_78: Big = Big::default();
let mut t_79: u8 = 0u8;
let mut t_80: Big = Big::default();
let mut r_81: u8 = 0u8;
let mut r_82: u8 = 0u8;
let mut r_83: u8 = 0u8;
let mut r_84: u8 = 0u8;
let mut r_85: u8 = 0u8;
let mut r_86: u8 = 0u8;
let mut r_87: u8 = 0u8;
let mut r_88: u8 = 0u8;
let mut r_89: u8 = 0u8;
let mut r_90: u8 = 0u8;
let mut r_91: u8 = 0u8;
let mut r_92: u8 = 0u8;
let mut r_93: u8 = 0u8;
let mut r_94: u8 = 0u8;
t_0 = Big::S(16i64);
if (__nm_beq(t_0.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.unicode.grapheme_break", &*(Arc::<str>::from("division by zero")));
} else {
}
x_1 = __nm_bemod(a0, t_0);
t_2 = Big::S(16i64);
if (__nm_beq(t_2.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.unicode.grapheme_break", &*(Arc::<str>::from("division by zero")));
} else {
}
x_3 = __nm_bemod(a1.clone(), t_2);
t_4 = Big::S(1i64);
t_5 = __nm_beq(x_1.clone(), t_4);
if (t_5) != 0 {
t_6 = Big::S(2i64);
r_7 = __nm_beq(x_3.clone(), t_6);
} else {
r_7 = 0u8;
}
if (r_7) != 0 {
r_94 = 0u8;
} else {
t_8 = Big::S(1i64);
t_9 = __nm_ble(t_8, x_1.clone());
if (t_9) != 0 {
t_10 = Big::S(3i64);
r_11 = __nm_ble(x_1.clone(), t_10);
} else {
r_11 = 0u8;
}
if (r_11) != 0 {
r_93 = 1u8;
} else {
t_12 = Big::S(1i64);
t_13 = __nm_ble(t_12, x_3.clone());
if (t_13) != 0 {
t_14 = Big::S(3i64);
r_15 = __nm_ble(x_3.clone(), t_14);
} else {
r_15 = 0u8;
}
if (r_15) != 0 {
r_92 = 1u8;
} else {
t_16 = Big::S(9i64);
t_17 = __nm_beq(x_1.clone(), t_16);
if (t_17) != 0 {
t_18 = Big::S(9i64);
t_19 = __nm_beq(x_3.clone(), t_18);
if (t_19) != 0 {
r_29 = 1u8;
} else {
t_20 = Big::S(10i64);
t_21 = __nm_beq(x_3.clone(), t_20);
if (t_21) != 0 {
r_28 = 1u8;
} else {
t_22 = Big::S(12i64);
t_23 = __nm_beq(x_3.clone(), t_22);
if (t_23) != 0 {
r_27 = 1u8;
} else {
t_24 = Big::S(13i64);
t_25 = __nm_beq(x_3.clone(), t_24);
if (t_25) != 0 {
r_26 = 1u8;
} else {
r_26 = 0u8;
}
r_27 = r_26;
}
r_28 = r_27;
}
r_29 = r_28;
}
r_30 = r_29;
} else {
r_30 = 0u8;
}
if (r_30) != 0 {
r_91 = 0u8;
} else {
t_31 = Big::S(10i64);
t_32 = __nm_beq(x_1.clone(), t_31);
if (t_32) != 0 {
r_36 = 1u8;
} else {
t_33 = Big::S(12i64);
t_34 = __nm_beq(x_1.clone(), t_33);
if (t_34) != 0 {
r_35 = 1u8;
} else {
r_35 = 0u8;
}
r_36 = r_35;
}
if (r_36) != 0 {
t_37 = Big::S(10i64);
t_38 = __nm_beq(x_3.clone(), t_37);
if (t_38) != 0 {
r_42 = 1u8;
} else {
t_39 = Big::S(11i64);
t_40 = __nm_beq(x_3.clone(), t_39);
if (t_40) != 0 {
r_41 = 1u8;
} else {
r_41 = 0u8;
}
r_42 = r_41;
}
r_43 = r_42;
} else {
r_43 = 0u8;
}
if (r_43) != 0 {
r_90 = 0u8;
} else {
t_44 = Big::S(11i64);
t_45 = __nm_beq(x_1.clone(), t_44);
if (t_45) != 0 {
r_49 = 1u8;
} else {
t_46 = Big::S(13i64);
t_47 = __nm_beq(x_1.clone(), t_46);
if (t_47) != 0 {
r_48 = 1u8;
} else {
r_48 = 0u8;
}
r_49 = r_48;
}
if (r_49) != 0 {
t_50 = Big::S(11i64);
r_51 = __nm_beq(x_3.clone(), t_50);
} else {
r_51 = 0u8;
}
if (r_51) != 0 {
r_89 = 0u8;
} else {
t_52 = Big::S(4i64);
t_53 = __nm_beq(x_3.clone(), t_52);
if (t_53) != 0 {
r_57 = 1u8;
} else {
t_54 = Big::S(5i64);
t_55 = __nm_beq(x_3.clone(), t_54);
if (t_55) != 0 {
r_56 = 1u8;
} else {
r_56 = 0u8;
}
r_57 = r_56;
}
if (r_57) != 0 {
r_88 = 0u8;
} else {
t_58 = Big::S(8i64);
t_59 = __nm_beq(x_3.clone(), t_58);
if (t_59) != 0 {
r_87 = 0u8;
} else {
t_60 = Big::S(7i64);
t_61 = __nm_beq(x_1.clone(), t_60);
if (t_61) != 0 {
r_86 = 0u8;
} else {
t_62 = Big::S(2i64);
t_63 = __nm_beq(a4, t_62);
if (t_63) != 0 {
t_64 = Big::S(16i64);
if (__nm_beq(t_64.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.unicode.grapheme_break", &*(Arc::<str>::from("division by zero")));
} else {
}
t_65 = __nm_bediv(a1.clone(), t_64);
t_66 = Big::S(4i64);
if (__nm_beq(t_66.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.unicode.grapheme_break", &*(Arc::<str>::from("division by zero")));
} else {
}
t_67 = __nm_bemod(t_65, t_66);
t_68 = Big::S(1i64);
r_69 = __nm_beq(t_67, t_68);
} else {
r_69 = 0u8;
}
if (r_69) != 0 {
r_85 = 0u8;
} else {
t_70 = Big::S(2i64);
t_71 = __nm_beq(a3, t_70);
if (t_71) != 0 {
t_72 = Big::S(64i64);
if (__nm_beq(t_72.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.unicode.grapheme_break", &*(Arc::<str>::from("division by zero")));
} else {
}
t_73 = __nm_bediv(a1, t_72);
t_74 = Big::S(1i64);
r_75 = __nm_beq(t_73, t_74);
} else {
r_75 = 0u8;
}
if (r_75) != 0 {
r_84 = 0u8;
} else {
t_76 = Big::S(6i64);
t_77 = __nm_beq(x_1, t_76);
if (t_77) != 0 {
t_78 = Big::S(6i64);
t_79 = __nm_beq(x_3, t_78);
if (t_79) != 0 {
t_80 = Big::S(1i64);
r_81 = __nm_beq(a2, t_80);
} else {
r_81 = 0u8;
}
r_82 = r_81;
} else {
r_82 = 0u8;
}
if (r_82) != 0 {
r_83 = 0u8;
} else {
r_83 = 1u8;
}
r_84 = r_83;
}
r_85 = r_84;
}
r_86 = r_85;
}
r_87 = r_86;
}
r_88 = r_87;
}
r_89 = r_88;
}
r_90 = r_89;
}
r_91 = r_90;
}
r_92 = r_91;
}
r_93 = r_92;
}
r_94 = r_93;
}
return r_94;
}

