#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmp_rt::*;
pub use nmp_std::*;
pub use nmp_strata::*;

pub fn nm_export_api__ErrorCode__status(mut a0: Tstrata_protocol_api_ErrorCode) -> u16 {
return k_strata_protocol_api_ErrorCode_status_27390d7d(a0);
}

pub fn nm_export_api__valid_correlation(mut a0: Arc<String>) -> u8 {
return k_strata_protocol_api_valid_correlation_8bab81c7(a0);
}

pub fn nm_export_api__valid_idempotency_key(mut a0: Arc<String>) -> u8 {
return k_strata_protocol_api_valid_idempotency_ke_a6db8e5e(a0);
}


/// The guards of a root call (WG-6874): the host sets the fuel before each call of the program.
pub use nmp_rt::{__nm_guard_begin, __nm_guard_left, __nm_lazy_sweep};
