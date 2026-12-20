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

pub fn k_strata_verification_evidence_Class_label_60a24960(mut a0: Tstrata_verification_evidence_Class) -> Arc<String> {
let mut r_0: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_verification_evidence_Class::C0 => {
r_0 = k_strata_verification_evidence_Class_label_60a24960_kd5174632();
}
__nm_Tstrata_verification_evidence_Class::C1 => {
r_0 = k_strata_verification_evidence_Class_label_60a24960_k2c1f0419();
}
__nm_Tstrata_verification_evidence_Class::C2 => {
r_0 = k_strata_verification_evidence_Class_label_60a24960_k5531eab1();
}
__nm_Tstrata_verification_evidence_Class::C3 => {
r_0 = k_strata_verification_evidence_Class_label_60a24960_k327ccf6b();
}
__nm_Tstrata_verification_evidence_Class::C4 => {
r_0 = k_strata_verification_evidence_Class_label_60a24960_kb5cc7b08();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_verification_evidence_Class_label_60a24960_k2c1f0419__nm_init() -> Arc<String> {
return Arc::new(String::from("Reproduced by execution"));
}

pub fn k_strata_verification_evidence_Class_label_60a24960_k2c1f0419() -> Arc<String> { __nm_konst(9214555117760878132u64, "k_strata_verification_evidence_Class_label_60a24960_k2c1f0419", k_strata_verification_evidence_Class_label_60a24960_k2c1f0419__nm_init) }

fn k_strata_verification_evidence_Class_label_60a24960_k327ccf6b__nm_init() -> Arc<String> {
return Arc::new(String::from("Estimated from a sample"));
}

pub fn k_strata_verification_evidence_Class_label_60a24960_k327ccf6b() -> Arc<String> { __nm_konst(5269162188624609552u64, "k_strata_verification_evidence_Class_label_60a24960_k327ccf6b", k_strata_verification_evidence_Class_label_60a24960_k327ccf6b__nm_init) }

fn k_strata_verification_evidence_Class_label_60a24960_k5531eab1__nm_init() -> Arc<String> {
return Arc::new(String::from("Sound approximation"));
}

pub fn k_strata_verification_evidence_Class_label_60a24960_k5531eab1() -> Arc<String> { __nm_konst(9702770984162341262u64, "k_strata_verification_evidence_Class_label_60a24960_k5531eab1", k_strata_verification_evidence_Class_label_60a24960_k5531eab1__nm_init) }

fn k_strata_verification_evidence_Class_label_60a24960_kb5cc7b08__nm_init() -> Arc<String> {
return Arc::new(String::from("Unknown or not modelled"));
}

pub fn k_strata_verification_evidence_Class_label_60a24960_kb5cc7b08() -> Arc<String> { __nm_konst(8017539221844064597u64, "k_strata_verification_evidence_Class_label_60a24960_kb5cc7b08", k_strata_verification_evidence_Class_label_60a24960_kb5cc7b08__nm_init) }

fn k_strata_verification_evidence_Class_label_60a24960_kd5174632__nm_init() -> Arc<String> {
return Arc::new(String::from("Proven for the abstract model"));
}

pub fn k_strata_verification_evidence_Class_label_60a24960_kd5174632() -> Arc<String> { __nm_konst(5228057357296352033u64, "k_strata_verification_evidence_Class_label_60a24960_kd5174632", k_strata_verification_evidence_Class_label_60a24960_kd5174632__nm_init) }

pub fn k_strata_verification_evidence_Class_meani_b5900982(mut a0: Tstrata_verification_evidence_Class) -> Arc<String> {
let mut r_0: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_verification_evidence_Class::C0 => {
r_0 = k_strata_verification_evidence_Class_meani_b5900982_kd057444d();
}
__nm_Tstrata_verification_evidence_Class::C1 => {
r_0 = k_strata_verification_evidence_Class_meani_b5900982_k7a44e43a();
}
__nm_Tstrata_verification_evidence_Class::C2 => {
r_0 = k_strata_verification_evidence_Class_meani_b5900982_k19f2c8fd();
}
__nm_Tstrata_verification_evidence_Class::C3 => {
r_0 = k_strata_verification_evidence_Class_meani_b5900982_kb021179e();
}
__nm_Tstrata_verification_evidence_Class::C4 => {
r_0 = k_strata_verification_evidence_Class_meani_b5900982_k1a93a113();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_verification_evidence_Class_meani_b5900982_k19f2c8fd__nm_init() -> Arc<String> {
return Arc::new(String::from("Computed without running the future: it lists everything that could be affected, and may list things that never will be."));
}

pub fn k_strata_verification_evidence_Class_meani_b5900982_k19f2c8fd() -> Arc<String> { __nm_konst(11416604053915306173u64, "k_strata_verification_evidence_Class_meani_b5900982_k19f2c8fd", k_strata_verification_evidence_Class_meani_b5900982_k19f2c8fd__nm_init) }

fn k_strata_verification_evidence_Class_meani_b5900982_k1a93a113__nm_init() -> Arc<String> {
return Arc::new(String::from("Outside what the simulator models. No claim is made either way."));
}

pub fn k_strata_verification_evidence_Class_meani_b5900982_k1a93a113() -> Arc<String> { __nm_konst(11647313747546298448u64, "k_strata_verification_evidence_Class_meani_b5900982_k1a93a113", k_strata_verification_evidence_Class_meani_b5900982_k1a93a113__nm_init) }

fn k_strata_verification_evidence_Class_meani_b5900982_k7a44e43a__nm_init() -> Arc<String> {
return Arc::new(String::from("The production kernel was run on exactly these inputs and this is what it did. Running it again gives the same trace hash."));
}

pub fn k_strata_verification_evidence_Class_meani_b5900982_k7a44e43a() -> Arc<String> { __nm_konst(7982687343042070821u64, "k_strata_verification_evidence_Class_meani_b5900982_k7a44e43a", k_strata_verification_evidence_Class_meani_b5900982_k7a44e43a__nm_init) }

fn k_strata_verification_evidence_Class_meani_b5900982_kb021179e__nm_init() -> Arc<String> {
return Arc::new(String::from("Counted over operations generated from a seed. Real traffic will differ; no confidence is attached."));
}

pub fn k_strata_verification_evidence_Class_meani_b5900982_kb021179e() -> Arc<String> { __nm_konst(4806877752369057518u64, "k_strata_verification_evidence_Class_meani_b5900982_kb021179e", k_strata_verification_evidence_Class_meani_b5900982_kb021179e__nm_init) }

fn k_strata_verification_evidence_Class_meani_b5900982_kd057444d__nm_init() -> Arc<String> {
return Arc::new(String::from("Machine-checked in Lean 4 for the abstract model in lean/Strata. It holds for the Rust kernel only as far as the correspondence tests and review support."));
}

pub fn k_strata_verification_evidence_Class_meani_b5900982_kd057444d() -> Arc<String> { __nm_konst(12033864774911524469u64, "k_strata_verification_evidence_Class_meani_b5900982_kd057444d", k_strata_verification_evidence_Class_meani_b5900982_kd057444d__nm_init) }

