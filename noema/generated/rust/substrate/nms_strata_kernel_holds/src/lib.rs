#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;

pub fn k_strata_kernel_holds_HOLDS_DEFINE_1028fd36(mut a0: u8) -> Arc<String> {
return __nm_tfde5da11521ca5f4();
}

struct __nm_Ks {
__nm_tfde5da11521ca5f4: std::cell::RefCell<Option<Arc<String>>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_tfde5da11521ca5f4: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_tfde5da11521ca5f4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tfde5da11521ca5f4, || Arc::new(String::from("holds-define")))) }

