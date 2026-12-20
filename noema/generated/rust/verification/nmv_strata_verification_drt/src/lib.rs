#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmv_rt::*;

#[derive(Clone)]
pub struct Tstrata_verification_drt_Case {
pub f_0: Arc<str>,
pub f_1: Arc<Vec<Arc<str>>>,
}

impl Tstrata_verification_drt_Case {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_verification_drt_Case { f_0: Arc::<str>::from(""), f_1: Arc::new(Vec::new()) } }
}

pub fn k_strata_verification_drt_render_cases_852b2b2e(mut a0: Arc<Vec<Tstrata_verification_drt_Case>>) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_verification_drt_Case = Tstrata_verification_drt_Case::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut x_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut x_16: Arc<str> = Arc::<str>::from("");
t_0 = Arc::<str>::from("");
t_2 = 0u64;
t_3 = (a0.len() as u64);
'l_L_4: loop {
__nm_tick("strata.verification.drt.render_cases");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a0[__nm_ix(t_2)].clone();
t_5 = __nm_cat(&*(t_0), &*(Arc::<str>::from("scenario ")));
t_6 = t_1.f_0.clone();
t_7 = __nm_cat(&*(t_5), &*(t_6));
x_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from("\u{a}")));
t_9 = t_1.f_1.clone();
t_10 = x_8;
t_12 = 0u64;
t_13 = (t_9.len() as u64);
'l_L_14: loop {
__nm_tick("strata.verification.drt.render_cases");
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = t_9[__nm_ix(t_12)].clone();
t_15 = __nm_cat(&*(t_10), &*(t_11));
t_10 = __nm_cat(&*(t_15), &*(Arc::<str>::from("\u{a}")));
t_12 = (t_12).wrapping_add(1u64);
}
x_16 = t_10;
t_0 = __nm_cat(&*(x_16), &*(Arc::<str>::from("end\u{a}")));
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

