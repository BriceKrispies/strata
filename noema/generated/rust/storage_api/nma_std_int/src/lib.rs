#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nma_rt::*;

pub fn k_std_int_div_euclid_e279a2e8_u(mut a0: Big, mut a1: Big) -> Big {
if (__nm_beq(a1.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.int.div_euclid", &*(Arc::<str>::from("division by zero")));
} else {
}
return __nm_bediv(a0, a1);
}

pub fn k_std_int_div_floor_d732bf73_u(mut a0: Big, mut a1: Big) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut t_2: Big = Big::default();
let mut x_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: u8 = 0u8;
let mut r_9: u8 = 0u8;
let mut t_10: Big = Big::default();
let mut r_11: Big = Big::default();
let mut r_12: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_beq(a1.clone(), t_0);
if (t_1) != 0 {
t_2 = Big::S(1i64);
if (__nm_beq(a1.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.int.div_floor", &*(Arc::<str>::from("division by zero")));
} else {
}
r_12 = __nm_bediv(t_2, a1);
} else {
if (__nm_beq(a1.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.int.div_floor", &*(Arc::<str>::from("division by zero")));
} else {
}
x_3 = __nm_bediv(a0.clone(), a1.clone());
t_4 = Big::S(0i64);
t_5 = __nm_blt(a1.clone(), t_4);
if (t_5) != 0 {
if (__nm_beq(a1.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.int.div_floor", &*(Arc::<str>::from("division by zero")));
} else {
}
t_6 = __nm_bemod(a0, a1);
t_7 = Big::S(0i64);
t_8 = __nm_beq(t_6, t_7);
r_9 = ((t_8) ^ (1u8));
} else {
r_9 = 0u8;
}
if (r_9) != 0 {
t_10 = Big::S(1i64);
r_11 = __nm_bsub(x_3, t_10);
} else {
r_11 = x_3;
}
r_12 = r_11;
}
return r_12;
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

pub fn k_std_int_mod_floor_9270e5cf_u(mut a0: Big, mut a1: Big) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: u8 = 0u8;
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut r_5: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_beq(a1.clone(), t_0);
if (t_1) != 0 {
t_2 = Big::S(1i64);
if (__nm_beq(a1.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.int.mod_floor", &*(Arc::<str>::from("division by zero")));
} else {
}
r_5 = __nm_bediv(t_2, a1);
} else {
t_3 = k_std_int_div_floor_d732bf73_u(a0.clone(), a1.clone());
t_4 = __nm_bmul(a1, t_3);
r_5 = __nm_bsub(a0, t_4);
}
return r_5;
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
__nm_fail("std.int.pow_go", &*(Arc::<str>::from("division by zero")));
} else {
}
t_3 = __nm_bediv(a0.clone(), t_2);
t_4 = Big::S(2i64);
if (__nm_beq(t_4.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.int.pow_go", &*(Arc::<str>::from("division by zero")));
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
__nm_fail("std.int.rem_euclid", &*(Arc::<str>::from("division by zero")));
} else {
}
return __nm_bemod(a0, a1);
}

