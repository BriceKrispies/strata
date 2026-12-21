#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmv_rt::*;

#[derive(Clone)]
pub enum __nm_Tstrata_verification_evidence_Class {
C0,
C1,
C2,
C3,
C4,
}
#[derive(Clone)]
pub struct Tstrata_verification_evidence_Class { pub v: Arc<__nm_Tstrata_verification_evidence_Class> }

impl Tstrata_verification_evidence_Class {
#[inline(never)]
pub fn __nm_zero() -> Self { __nm_cde8ab0f93bc2ac16() }
}

pub fn k_strata_verification_evidence_Class_label_60a24960(mut a0: Tstrata_verification_evidence_Class) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_verification_evidence_Class::C0 => {
r_0 = __nm_t5c81a56b668c53c7();
}
__nm_Tstrata_verification_evidence_Class::C1 => {
r_0 = __nm_tbf1eb2dbb3fb73d7();
}
__nm_Tstrata_verification_evidence_Class::C2 => {
r_0 = __nm_t2a231c763a23f996();
}
__nm_Tstrata_verification_evidence_Class::C3 => {
r_0 = __nm_tc9e089bc67815e58();
}
__nm_Tstrata_verification_evidence_Class::C4 => {
r_0 = __nm_t5800078f4de07e73();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_verification_evidence_Class_meani_b5900982(mut a0: Tstrata_verification_evidence_Class) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_verification_evidence_Class::C0 => {
r_0 = __nm_t1452b7582480c3d4();
}
__nm_Tstrata_verification_evidence_Class::C1 => {
r_0 = __nm_t5f464fea0a275b28();
}
__nm_Tstrata_verification_evidence_Class::C2 => {
r_0 = __nm_t2898e4073d084867();
}
__nm_Tstrata_verification_evidence_Class::C3 => {
r_0 = __nm_t0e854b5b020e82a3();
}
__nm_Tstrata_verification_evidence_Class::C4 => {
r_0 = __nm_ta7daae609a0b0bff();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

struct __nm_Ks {
__nm_cde8ab0f93bc2ac16: std::cell::RefCell<Option<Tstrata_verification_evidence_Class>>,
__nm_t0e854b5b020e82a3: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1452b7582480c3d4: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2898e4073d084867: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2a231c763a23f996: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5800078f4de07e73: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5c81a56b668c53c7: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5f464fea0a275b28: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta7daae609a0b0bff: std::cell::RefCell<Option<Arc<String>>>,
__nm_tbf1eb2dbb3fb73d7: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc9e089bc67815e58: std::cell::RefCell<Option<Arc<String>>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_cde8ab0f93bc2ac16: std::cell::RefCell::new(None), __nm_t0e854b5b020e82a3: std::cell::RefCell::new(None), __nm_t1452b7582480c3d4: std::cell::RefCell::new(None), __nm_t2898e4073d084867: std::cell::RefCell::new(None), __nm_t2a231c763a23f996: std::cell::RefCell::new(None), __nm_t5800078f4de07e73: std::cell::RefCell::new(None), __nm_t5c81a56b668c53c7: std::cell::RefCell::new(None), __nm_t5f464fea0a275b28: std::cell::RefCell::new(None), __nm_ta7daae609a0b0bff: std::cell::RefCell::new(None), __nm_tbf1eb2dbb3fb73d7: std::cell::RefCell::new(None), __nm_tc9e089bc67815e58: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_cde8ab0f93bc2ac16() -> Tstrata_verification_evidence_Class { __NM_KS.with(|k| __nm_kget(&k.__nm_cde8ab0f93bc2ac16, || Tstrata_verification_evidence_Class { v: Arc::new(__nm_Tstrata_verification_evidence_Class::C0) })) }
#[inline]
fn __nm_t0e854b5b020e82a3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0e854b5b020e82a3, || Arc::new(String::from("Counted over operations generated from a seed. Real traffic will differ; no confidence is attached.")))) }
#[inline]
fn __nm_t1452b7582480c3d4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1452b7582480c3d4, || Arc::new(String::from("Machine-checked in Lean 4 for the abstract model in lean/Strata. It holds for the Rust kernel only as far as the correspondence tests and review support.")))) }
#[inline]
fn __nm_t2898e4073d084867() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2898e4073d084867, || Arc::new(String::from("Computed without running the future: it lists everything that could be affected, and may list things that never will be.")))) }
#[inline]
fn __nm_t2a231c763a23f996() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2a231c763a23f996, || Arc::new(String::from("Sound approximation")))) }
#[inline]
fn __nm_t5800078f4de07e73() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5800078f4de07e73, || Arc::new(String::from("Unknown or not modelled")))) }
#[inline]
fn __nm_t5c81a56b668c53c7() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5c81a56b668c53c7, || Arc::new(String::from("Proven for the abstract model")))) }
#[inline]
fn __nm_t5f464fea0a275b28() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5f464fea0a275b28, || Arc::new(String::from("The production kernel was run on exactly these inputs and this is what it did. Running it again gives the same trace hash.")))) }
#[inline]
fn __nm_ta7daae609a0b0bff() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta7daae609a0b0bff, || Arc::new(String::from("Outside what the simulator models. No claim is made either way.")))) }
#[inline]
fn __nm_tbf1eb2dbb3fb73d7() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tbf1eb2dbb3fb73d7, || Arc::new(String::from("Reproduced by execution")))) }
#[inline]
fn __nm_tc9e089bc67815e58() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc9e089bc67815e58, || Arc::new(String::from("Estimated from a sample")))) }

