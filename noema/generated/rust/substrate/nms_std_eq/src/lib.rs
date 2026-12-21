#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;

pub fn k_std_eq_bool_1051e979_u(mut a0: u8, mut a1: u8) -> u8 {
return (((a0) == (a1)) as u8);
}

pub fn k_std_eq_i64_efb48aa2_u(mut a0: i64, mut a1: i64) -> u8 {
return (((a0) == (a1)) as u8);
}

pub fn k_std_eq_str_3d2bf7a2_u(mut a0: Arc<String>, mut a1: Arc<String>) -> u8 {
return __nm_seq(&*{a0}, &*{a1});
}

pub fn k_std_eq_u64_3c6fe15f_u(mut a0: u64, mut a1: u64) -> u8 {
return (((a0) == (a1)) as u8);
}

