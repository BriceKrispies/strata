#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;

pub fn k_strata_kernel_approvals_WORKFLOW_APPROVE_20350363(mut a0: u8) -> Arc<String> {
return __nm_t67f804cd0db91b8d();
}

struct __nm_Ks {
__nm_t67f804cd0db91b8d: std::cell::RefCell<Option<Arc<String>>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_t67f804cd0db91b8d: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_t67f804cd0db91b8d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t67f804cd0db91b8d, || Arc::new(String::from("workflow-approve")))) }

