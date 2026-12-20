#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;
use nmkp_std::*;
use nmkp_std_array::*;
use nmkp_std_char::*;
use nmkp_std_cmp::*;
use nmkp_std_eq::*;
use nmkp_std_set::*;
use nmkp_std_str_cyc_1::*;
use nmkp_std_utf8::*;
use nmkp_strata_kernel_json::*;
use nmkp_strata_types::*;

pub fn k_strata_kernel_limits_MAX_AGGREGATE_GROUP_1960602f(mut a0: u8) -> Big {
return Big::S(1000i64);
}

pub fn k_strata_kernel_limits_MAX_ANCESTOR_HOPS_4f3bc53f(mut a0: u8) -> u32 {
return 32u32;
}

pub fn k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(mut a0: u8) -> u32 {
return 10000u32;
}

pub fn k_strata_kernel_limits_encoded_len_e589fe17(mut a0: Tstrata_types_Value) -> Big {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = k_strata_kernel_json_str_types_Value_7f808bc4(a0);
return __nm_bofu(((__nm_sblen(&*(t_0))) as u128));
}

