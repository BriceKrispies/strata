#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nma_rt::*;
use nma_std::*;
use nma_std_array::*;
use nma_std_char_cyc_1::*;
use nma_std_cmp::*;
use nma_std_eq::*;
use nma_std_f64::*;
use nma_std_int::*;
use nma_std_json::*;
use nma_std_set::*;
use nma_std_utf8::*;
use nma_strata_kernel_json::*;
use nma_strata_kernel_json_str::*;
use nma_strata_types::*;

pub fn k_strata_kernel_limits_DEFAULT_PAGE_SIZE_d3ee833c(mut a0: u8) -> u32 {
return 50u32;
}

pub fn k_strata_kernel_limits_MAX_ANCESTOR_HOPS_4f3bc53f(mut a0: u8) -> u32 {
return 32u32;
}

pub fn k_strata_kernel_limits_MAX_PAGE_SIZE_76b179c8(mut a0: u8) -> u32 {
return 200u32;
}

pub fn k_strata_kernel_limits_MAX_READ_IDS_77935527(mut a0: u8) -> Big {
return Big::S(200i64);
}

pub fn k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(mut a0: u8) -> u32 {
return 10000u32;
}

pub fn k_strata_kernel_limits_MAX_TREE_CHILDREN_e31dfca6(mut a0: u8) -> u32 {
return k_strata_kernel_limits_MAX_PAGE_SIZE_76b179c8(0u8);
}

pub fn k_strata_kernel_limits_MAX_TREE_NODES_e851182a(mut a0: u8) -> Big {
return Big::S(10000i64);
}

pub fn k_strata_kernel_limits_encoded_len_e589fe17(mut a0: Tstrata_types_Value) -> Big {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = k_strata_kernel_json_str_types_Value_7f808bc4(a0);
return __nm_bofu(((__nm_sblen(&*(t_0))) as u128));
}

