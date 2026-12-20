#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_cmp::*;
use nmk_std_eq::*;
use nmk_std_set::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;

pub fn k_strata_kernel_intent_Check_fail_a37ca752_u(mut a0: Arc<str>, mut a1: Arc<str>) -> Tstrata_types_Check {
return Tstrata_types_Check { f_0: a0, f_1: 0u8, f_2: a1 };
}

pub fn k_strata_kernel_intent_Check_pass_7f0fbc71_u(mut a0: Arc<str>, mut a1: Arc<str>) -> Tstrata_types_Check {
return Tstrata_types_Check { f_0: a0, f_1: 1u8, f_2: a1 };
}

pub fn k_strata_kernel_intent_DomainError_new_996df661_u(mut a0: Tstrata_types_ErrorKind, mut a1: Arc<str>) -> Tstrata_types_DomainError {
let mut t_0: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_1: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_1 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
return Tstrata_types_DomainError { f_0: a0, f_1: a1, f_2: t_0, f_3: t_1 };
}

pub fn k_strata_kernel_intent_DomainError_with_f1ef788b_u(mut a0: Tstrata_types_DomainError, mut a1: Arc<Vec<Tstrata_types_Check>>) -> Tstrata_types_DomainError {
return Tstrata_types_DomainError { f_2: a1, ..a0 };
}

