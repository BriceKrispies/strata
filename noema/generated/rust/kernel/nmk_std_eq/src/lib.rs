#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;

pub fn k_std_eq_bool_1051e979(mut a0: u8) -> Arc<dyn Fn(u8) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: u8| -> u8 { k_std_eq_bool_1051e979_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(u8) -> u8>) };
}

pub fn k_std_eq_bool_1051e979_l_0(mut cp_1: u8, mut a0: u8) -> u8 {
return k_std_eq_bool_1051e979_u(cp_1, a0);
}

pub fn k_std_eq_bool_1051e979_u(mut a0: u8, mut a1: u8) -> u8 {
return (((a0) == (a1)) as u8);
}

pub fn k_std_eq_i64_efb48aa2(mut a0: i64) -> Arc<dyn Fn(i64) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: i64| -> u8 { k_std_eq_i64_efb48aa2_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(i64) -> u8>) };
}

pub fn k_std_eq_i64_efb48aa2_l_0(mut cp_1: i64, mut a0: i64) -> u8 {
return k_std_eq_i64_efb48aa2_u(cp_1, a0);
}

pub fn k_std_eq_i64_efb48aa2_u(mut a0: i64, mut a1: i64) -> u8 {
return (((a0) == (a1)) as u8);
}

pub fn k_std_eq_int_724c01e3_u(mut a0: Big, mut a1: Big) -> u8 {
return __nm_beq(a0, a1);
}

pub fn k_std_eq_str_3d2bf7a2(mut a0: Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> u8 { k_std_eq_str_3d2bf7a2_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
}

pub fn k_std_eq_str_3d2bf7a2_l_0(mut cp_1: Arc<String>, mut a0: Arc<String>) -> u8 {
return k_std_eq_str_3d2bf7a2_u(cp_1, a0);
}

pub fn k_std_eq_str_3d2bf7a2_u(mut a0: Arc<String>, mut a1: Arc<String>) -> u8 {
return __nm_seq(&*{a0}, &*{a1});
}

pub fn k_std_eq_u32_707facfb(mut a0: u32) -> Arc<dyn Fn(u32) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: u32| -> u8 { k_std_eq_u32_707facfb_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(u32) -> u8>) };
}

pub fn k_std_eq_u32_707facfb_l_0(mut cp_1: u32, mut a0: u32) -> u8 {
return k_std_eq_u32_707facfb_u(cp_1, a0);
}

pub fn k_std_eq_u32_707facfb_u(mut a0: u32, mut a1: u32) -> u8 {
return (((a0) == (a1)) as u8);
}

pub fn k_std_eq_u64_3c6fe15f(mut a0: u64) -> Arc<dyn Fn(u64) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: u64| -> u8 { k_std_eq_u64_3c6fe15f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(u64) -> u8>) };
}

pub fn k_std_eq_u64_3c6fe15f_l_0(mut cp_1: u64, mut a0: u64) -> u8 {
return k_std_eq_u64_3c6fe15f_u(cp_1, a0);
}

pub fn k_std_eq_u64_3c6fe15f_u(mut a0: u64, mut a1: u64) -> u8 {
return (((a0) == (a1)) as u8);
}

