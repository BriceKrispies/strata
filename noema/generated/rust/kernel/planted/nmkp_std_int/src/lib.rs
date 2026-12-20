#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;

pub fn k_std_int_abs_033b994f(mut a0: Big) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut r_2: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_blt(a0.clone(), t_0);
if (t_1) != 0 {
r_2 = __nm_bneg(a0);
} else {
r_2 = a0;
}
return r_2;
}

pub fn k_std_int_clamp_4947f762_u(mut a0: Big, mut a1: Big, mut a2: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut r_2: Big = Big::default();
let mut r_3: Big = Big::default();
t_0 = __nm_blt(a0.clone(), a1.clone());
if (t_0) != 0 {
r_3 = a1;
} else {
t_1 = __nm_blt(a2.clone(), a0.clone());
if (t_1) != 0 {
r_2 = a2;
} else {
r_2 = a0;
}
r_3 = r_2;
}
return r_3;
}

pub fn k_std_int_div_euclid_e279a2e8_u(mut a0: Big, mut a1: Big) -> Big {
if (__nm_beq(a1.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.int.div_euclid", &*{Arc::new(String::from("division by zero"))});
} else {
}
return __nm_bediv(a0, a1);
}

pub fn k_std_int_div_trunc_aa261f63_u(mut a0: Big, mut a1: Big) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut r_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: u8 = 0u8;
let mut r_8: Big = Big::default();
let mut x_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: u8 = 0u8;
let mut t_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut t_14: u8 = 0u8;
let mut r_15: Big = Big::default();
let mut r_16: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_beq(a1.clone(), t_0);
if (t_1) != 0 {
t_2 = Big::S(1i64);
if (__nm_beq(a1.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.int.div_trunc", &*{Arc::new(String::from("division by zero"))});
} else {
}
r_16 = __nm_bediv(t_2, a1);
} else {
t_3 = Big::S(0i64);
t_4 = __nm_blt(a0.clone(), t_3);
if (t_4) != 0 {
r_5 = __nm_bneg(a0.clone());
} else {
r_5 = a0.clone();
}
t_6 = Big::S(0i64);
t_7 = __nm_blt(a1.clone(), t_6);
if (t_7) != 0 {
r_8 = __nm_bneg(a1.clone());
} else {
r_8 = a1.clone();
}
if (__nm_beq(r_8.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.int.div_trunc", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_9 = __nm_bediv(r_5, r_8);
t_10 = Big::S(0i64);
t_11 = __nm_blt(a0, t_10);
t_12 = Big::S(0i64);
t_13 = __nm_blt(a1, t_12);
t_14 = (((t_11) == (t_13)) as u8);
if (t_14) != 0 {
r_15 = x_9;
} else {
r_15 = __nm_bneg(x_9);
}
r_16 = r_15;
}
return r_16;
}

pub fn k_std_int_max_e3d80f03_u(mut a0: Big, mut a1: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut r_1: Big = Big::default();
t_0 = __nm_ble(a1.clone(), a0.clone());
if (t_0) != 0 {
r_1 = a0;
} else {
r_1 = a1;
}
return r_1;
}

pub fn k_std_int_min_dc475d91_u(mut a0: Big, mut a1: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut r_1: Big = Big::default();
t_0 = __nm_ble(a0.clone(), a1.clone());
if (t_0) != 0 {
r_1 = a0;
} else {
r_1 = a1;
}
return r_1;
}

pub fn k_std_int_pow2_817abaa9(mut a0: Big) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut r_4: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_blt(a0.clone(), t_0);
if (t_1) != 0 {
r_4 = Big::S(0i64);
} else {
t_2 = Big::S(1i64);
t_3 = Big::S(2i64);
r_4 = k_std_int_pow_go_36eadf15_u(a0, t_2, t_3);
}
return r_4;
}

pub fn k_std_int_pow_4110ee14_u(mut a0: Big, mut a1: Big) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut t_2: Big = Big::default();
let mut r_3: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_blt(a1.clone(), t_0);
if (t_1) != 0 {
r_3 = Big::S(0i64);
} else {
t_2 = Big::S(1i64);
r_3 = k_std_int_pow_go_36eadf15_u(a1, t_2, a0);
}
return r_3;
}

pub fn k_std_int_pow_go_36eadf15_u(mut a0: Big, mut a1: Big, mut a2: Big) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: u8 = 0u8;
let mut r_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut r_10: Big = Big::default();
let mut tcp_a0: Big = Big::default();
let mut tcp_a1: Big = Big::default();
let mut tcp_a2: Big = Big::default();
'l_tail: loop {
__nm_tick("std.int.pow_go");
t_0 = Big::S(0i64);
t_1 = __nm_ble(a0.clone(), t_0);
if (t_1) != 0 {
r_10 = a1;
} else {
t_2 = Big::S(2i64);
if (__nm_beq(t_2.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.int.pow_go", &*{Arc::new(String::from("division by zero"))});
} else {
}
t_3 = __nm_bediv(a0.clone(), t_2);
t_4 = Big::S(2i64);
if (__nm_beq(t_4.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.int.pow_go", &*{Arc::new(String::from("division by zero"))});
} else {
}
t_5 = __nm_bemod(a0, t_4);
t_6 = Big::S(0i64);
t_7 = __nm_beq(t_5, t_6);
if (t_7) != 0 {
r_8 = a1;
} else {
r_8 = __nm_bmul(a1, a2.clone());
}
t_9 = __nm_bmul(a2.clone(), a2.clone());
tcp_a0 = t_3;
tcp_a1 = r_8;
tcp_a2 = t_9;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
return r_10;
}
}

pub fn k_std_int_rem_euclid_cb15806e_u(mut a0: Big, mut a1: Big) -> Big {
if (__nm_beq(a1.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.int.rem_euclid", &*{Arc::new(String::from("division by zero"))});
} else {
}
return __nm_bemod(a0, a1);
}

