#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;
use nmkp_std::*;
use nmkp_std_set::*;

pub fn k_std_cmp_bool_a94df41e(mut a0: u8) -> Arc<dyn Fn(u8) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: u8| -> Tstd_Ordering { k_std_cmp_bool_a94df41e_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(u8) -> Tstd_Ordering>) };
}

pub fn k_std_cmp_bool_a94df41e_l_0(mut cp_1: u8, mut a0: u8) -> Tstd_Ordering {
let mut t_2: u8 = 0u8;
let mut r_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut r_5: u8 = 0u8;
let mut r_6: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_7: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = ((cp_1) ^ (1u8));
if (t_2) != 0 {
r_3 = a0;
} else {
r_3 = 0u8;
}
if (r_3) != 0 {
r_7 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
} else {
t_4 = ((a0) ^ (1u8));
if (t_4) != 0 {
r_5 = cp_1;
} else {
r_5 = 0u8;
}
if (r_5) != 0 {
r_6 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
} else {
r_6 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
r_7 = r_6;
}
return r_7;
}

pub fn k_std_cmp_bool_a94df41e_u(mut a0: u8, mut a1: u8) -> Tstd_Ordering {
let mut t_0: u8 = 0u8;
let mut r_1: u8 = 0u8;
let mut t_2: u8 = 0u8;
let mut r_3: u8 = 0u8;
let mut r_4: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_5: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_0 = ((a0) ^ (1u8));
if (t_0) != 0 {
r_1 = a1;
} else {
r_1 = 0u8;
}
if (r_1) != 0 {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
} else {
t_2 = ((a1) ^ (1u8));
if (t_2) != 0 {
r_3 = a0;
} else {
r_3 = 0u8;
}
if (r_3) != 0 {
r_4 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
} else {
r_4 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
r_5 = r_4;
}
return r_5;
}

pub fn k_std_cmp_i64_bee64939_u(mut a0: i64, mut a1: i64) -> Tstd_Ordering {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut r_2: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_3: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_0 = (((a0) < (a1)) as u8);
if (t_0) != 0 {
r_3 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
} else {
t_1 = (((a1) < (a0)) as u8);
if (t_1) != 0 {
r_2 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
} else {
r_2 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
r_3 = r_2;
}
return r_3;
}

pub fn k_std_cmp_str_ffdd67d4(mut a0: Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<str>| -> Tstd_Ordering { k_std_cmp_str_ffdd67d4_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>) };
}

pub fn k_std_cmp_str_ffdd67d4_l_0(mut cp_1: Arc<str>, mut a0: Arc<str>) -> Tstd_Ordering {
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut r_4: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_5: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = __nm_slt(&*(cp_1.clone()), &*(a0.clone()));
if (t_2) != 0 {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
} else {
t_3 = __nm_slt(&*(a0), &*(cp_1));
if (t_3) != 0 {
r_4 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
} else {
r_4 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
r_5 = r_4;
}
return r_5;
}

pub fn k_std_cmp_str_ffdd67d4_u(mut a0: Arc<str>, mut a1: Arc<str>) -> Tstd_Ordering {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut r_2: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_3: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_0 = __nm_slt(&*(a0.clone()), &*(a1.clone()));
if (t_0) != 0 {
r_3 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
} else {
t_1 = __nm_slt(&*(a1), &*(a0));
if (t_1) != 0 {
r_2 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
} else {
r_2 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
r_3 = r_2;
}
return r_3;
}

pub fn k_std_cmp_u32_05485ef5_u(mut a0: u32, mut a1: u32) -> Tstd_Ordering {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut r_2: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_3: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_0 = (((a0) < (a1)) as u8);
if (t_0) != 0 {
r_3 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
} else {
t_1 = (((a1) < (a0)) as u8);
if (t_1) != 0 {
r_2 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
} else {
r_2 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
r_3 = r_2;
}
return r_3;
}

pub fn k_std_cmp_u64_e16f91d7(mut a0: u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: u64| -> Tstd_Ordering { k_std_cmp_u64_e16f91d7_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(u64) -> Tstd_Ordering>) };
}

pub fn k_std_cmp_u64_e16f91d7_l_0(mut cp_1: u64, mut a0: u64) -> Tstd_Ordering {
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut r_4: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_5: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = (((cp_1) < (a0)) as u8);
if (t_2) != 0 {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
} else {
t_3 = (((a0) < (cp_1)) as u8);
if (t_3) != 0 {
r_4 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
} else {
r_4 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
r_5 = r_4;
}
return r_5;
}

pub fn k_std_cmp_u64_e16f91d7_u(mut a0: u64, mut a1: u64) -> Tstd_Ordering {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut r_2: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_3: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_0 = (((a0) < (a1)) as u8);
if (t_0) != 0 {
r_3 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
} else {
t_1 = (((a1) < (a0)) as u8);
if (t_1) != 0 {
r_2 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
} else {
r_2 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
r_3 = r_2;
}
return r_3;
}

pub fn k_std_cmp_u8_a8bc51a4(mut a0: u8) -> Arc<dyn Fn(u8) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: u8| -> Tstd_Ordering { k_std_cmp_u8_a8bc51a4_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(u8) -> Tstd_Ordering>) };
}

pub fn k_std_cmp_u8_a8bc51a4_l_0(mut cp_1: u8, mut a0: u8) -> Tstd_Ordering {
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut r_4: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_5: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = (((cp_1) < (a0)) as u8);
if (t_2) != 0 {
r_5 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
} else {
t_3 = (((a0) < (cp_1)) as u8);
if (t_3) != 0 {
r_4 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
} else {
r_4 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
r_5 = r_4;
}
return r_5;
}

