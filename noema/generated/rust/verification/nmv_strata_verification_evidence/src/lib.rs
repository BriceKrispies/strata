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
pub fn __nm_zero() -> Self { Tstrata_verification_evidence_Class { v: Arc::new(__nm_Tstrata_verification_evidence_Class::C0) } }
}

