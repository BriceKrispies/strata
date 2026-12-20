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

pub fn k_strata_verification_evidence_Class_label_60a24960(mut a0: Tstrata_verification_evidence_Class) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_verification_evidence_Class::C0 => {
r_0 = Arc::<str>::from("Proven for the abstract model");
}
__nm_Tstrata_verification_evidence_Class::C1 => {
r_0 = Arc::<str>::from("Reproduced by execution");
}
__nm_Tstrata_verification_evidence_Class::C2 => {
r_0 = Arc::<str>::from("Sound approximation");
}
__nm_Tstrata_verification_evidence_Class::C3 => {
r_0 = Arc::<str>::from("Estimated from a sample");
}
__nm_Tstrata_verification_evidence_Class::C4 => {
r_0 = Arc::<str>::from("Unknown or not modelled");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_verification_evidence_Class_meani_b5900982(mut a0: Tstrata_verification_evidence_Class) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_verification_evidence_Class::C0 => {
r_0 = Arc::<str>::from("Machine-checked in Lean 4 for the abstract model in lean/Strata. It holds for the Rust kernel only as far as the correspondence tests and review support.");
}
__nm_Tstrata_verification_evidence_Class::C1 => {
r_0 = Arc::<str>::from("The production kernel was run on exactly these inputs and this is what it did. Running it again gives the same trace hash.");
}
__nm_Tstrata_verification_evidence_Class::C2 => {
r_0 = Arc::<str>::from("Computed without running the future: it lists everything that could be affected, and may list things that never will be.");
}
__nm_Tstrata_verification_evidence_Class::C3 => {
r_0 = Arc::<str>::from("Counted over operations generated from a seed. Real traffic will differ; no confidence is attached.");
}
__nm_Tstrata_verification_evidence_Class::C4 => {
r_0 = Arc::<str>::from("Outside what the simulator models. No claim is made either way.");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

