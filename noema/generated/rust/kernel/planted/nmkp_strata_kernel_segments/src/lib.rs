#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;

pub fn k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8(mut a0: u8) -> Arc<String> {
return __nm_tae585d326d10e59e();
}

struct __nm_Ks {
__nm_tae585d326d10e59e: std::cell::RefCell<Option<Arc<String>>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_tae585d326d10e59e: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_tae585d326d10e59e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tae585d326d10e59e, || Arc::new(String::from("segments-define")))) }

