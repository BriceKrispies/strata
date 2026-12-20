#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;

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

