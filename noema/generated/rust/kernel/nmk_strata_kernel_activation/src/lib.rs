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

pub fn k_strata_kernel_activation_activated_e6d5e91a(mut a0: Tstrata_types_AutomationDef) -> Tstrata_types_AutomationDef {
let mut t_0: Tstrata_types_AutomationState = Tstrata_types_AutomationState::__nm_zero();
let mut t_1: Tstd_Option_7689685b = Tstd_Option_7689685b::__nm_zero();
t_0 = Tstrata_types_AutomationState { v: Arc::new(__nm_Tstrata_types_AutomationState::C1) };
t_1 = Tstd_Option_7689685b { v: Arc::new(__nm_Tstd_Option_7689685b::C1(t_0)) };
return Tstrata_types_AutomationDef { f_9: t_1, ..a0 };
}

