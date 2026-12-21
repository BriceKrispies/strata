#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
use nms_strata_kernel_json::*;
use nms_strata_types_1::*;
use nms_strata_types_2::*;

pub fn k_strata_kernel_json_types_ArithOp_14a2a37e(mut a0: Tstrata_types_ArithOp) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ArithOp::C0 => {
r_0 = k_strata_kernel_json_types_ArithOp_14a2a37e_k7d274f72();
}
__nm_Tstrata_types_ArithOp::C1 => {
r_0 = k_strata_kernel_json_types_ArithOp_14a2a37e_k3246b134();
}
__nm_Tstrata_types_ArithOp::C2 => {
r_0 = k_strata_kernel_json_types_ArithOp_14a2a37e_k0049d59c();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_json_types_ArithOp_14a2a37e_k0049d59c__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("Mul")))) };
}

pub fn k_strata_kernel_json_types_ArithOp_14a2a37e_k0049d59c() -> Tstrata_types_Json { __nm_konst(7725871771938719734u64, "k_strata_kernel_json_types_ArithOp_14a2a37e_k0049d59c", k_strata_kernel_json_types_ArithOp_14a2a37e_k0049d59c__nm_init) }

fn k_strata_kernel_json_types_ArithOp_14a2a37e_k3246b134__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("Sub")))) };
}

pub fn k_strata_kernel_json_types_ArithOp_14a2a37e_k3246b134() -> Tstrata_types_Json { __nm_konst(15001235620661355015u64, "k_strata_kernel_json_types_ArithOp_14a2a37e_k3246b134", k_strata_kernel_json_types_ArithOp_14a2a37e_k3246b134__nm_init) }

fn k_strata_kernel_json_types_ArithOp_14a2a37e_k7d274f72__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("Add")))) };
}

pub fn k_strata_kernel_json_types_ArithOp_14a2a37e_k7d274f72() -> Tstrata_types_Json { __nm_konst(10876919509632647369u64, "k_strata_kernel_json_types_ArithOp_14a2a37e_k7d274f72", k_strata_kernel_json_types_ArithOp_14a2a37e_k7d274f72__nm_init) }

pub fn k_strata_kernel_json_types_CmpOp_88f73682(mut a0: Tstrata_types_CmpOp) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_CmpOp::C0 => {
r_0 = k_strata_kernel_json_types_CmpOp_88f73682_k9cac7619();
}
__nm_Tstrata_types_CmpOp::C1 => {
r_0 = k_strata_kernel_json_types_CmpOp_88f73682_k8f134f14();
}
__nm_Tstrata_types_CmpOp::C2 => {
r_0 = k_strata_kernel_json_types_CmpOp_88f73682_kb01c8ee1();
}
__nm_Tstrata_types_CmpOp::C3 => {
r_0 = k_strata_kernel_json_types_CmpOp_88f73682_k05f42610();
}
__nm_Tstrata_types_CmpOp::C4 => {
r_0 = k_strata_kernel_json_types_CmpOp_88f73682_k603071b9();
}
__nm_Tstrata_types_CmpOp::C5 => {
r_0 = k_strata_kernel_json_types_CmpOp_88f73682_k172ad345();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_json_types_CmpOp_88f73682_k05f42610__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("Le")))) };
}

pub fn k_strata_kernel_json_types_CmpOp_88f73682_k05f42610() -> Tstrata_types_Json { __nm_konst(3942428127495953882u64, "k_strata_kernel_json_types_CmpOp_88f73682_k05f42610", k_strata_kernel_json_types_CmpOp_88f73682_k05f42610__nm_init) }

fn k_strata_kernel_json_types_CmpOp_88f73682_k172ad345__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("Ge")))) };
}

pub fn k_strata_kernel_json_types_CmpOp_88f73682_k172ad345() -> Tstrata_types_Json { __nm_konst(16986213907423767468u64, "k_strata_kernel_json_types_CmpOp_88f73682_k172ad345", k_strata_kernel_json_types_CmpOp_88f73682_k172ad345__nm_init) }

fn k_strata_kernel_json_types_CmpOp_88f73682_k603071b9__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("Gt")))) };
}

pub fn k_strata_kernel_json_types_CmpOp_88f73682_k603071b9() -> Tstrata_types_Json { __nm_konst(3408752214327514838u64, "k_strata_kernel_json_types_CmpOp_88f73682_k603071b9", k_strata_kernel_json_types_CmpOp_88f73682_k603071b9__nm_init) }

fn k_strata_kernel_json_types_CmpOp_88f73682_k8f134f14__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("Ne")))) };
}

pub fn k_strata_kernel_json_types_CmpOp_88f73682_k8f134f14() -> Tstrata_types_Json { __nm_konst(9677980579934195319u64, "k_strata_kernel_json_types_CmpOp_88f73682_k8f134f14", k_strata_kernel_json_types_CmpOp_88f73682_k8f134f14__nm_init) }

fn k_strata_kernel_json_types_CmpOp_88f73682_k9cac7619__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("Eq")))) };
}

pub fn k_strata_kernel_json_types_CmpOp_88f73682_k9cac7619() -> Tstrata_types_Json { __nm_konst(16476793132125957089u64, "k_strata_kernel_json_types_CmpOp_88f73682_k9cac7619", k_strata_kernel_json_types_CmpOp_88f73682_k9cac7619__nm_init) }

fn k_strata_kernel_json_types_CmpOp_88f73682_kb01c8ee1__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("Lt")))) };
}

pub fn k_strata_kernel_json_types_CmpOp_88f73682_kb01c8ee1() -> Tstrata_types_Json { __nm_konst(12739325528073118212u64, "k_strata_kernel_json_types_CmpOp_88f73682_kb01c8ee1", k_strata_kernel_json_types_CmpOp_88f73682_kb01c8ee1__nm_init) }

pub fn k_strata_kernel_json_types_DurationUnit_59f13873(mut a0: Tstrata_types_DurationUnit) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DurationUnit::C0 => {
r_0 = k_strata_kernel_json_types_DurationUnit_59f13873_kd5358071();
}
__nm_Tstrata_types_DurationUnit::C1 => {
r_0 = k_strata_kernel_json_types_DurationUnit_59f13873_k38d43dd9();
}
__nm_Tstrata_types_DurationUnit::C2 => {
r_0 = k_strata_kernel_json_types_DurationUnit_59f13873_k2fd02e88();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_json_types_DurationUnit_59f13873_k2fd02e88__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("Minutes")))) };
}

pub fn k_strata_kernel_json_types_DurationUnit_59f13873_k2fd02e88() -> Tstrata_types_Json { __nm_konst(49487444187907238u64, "k_strata_kernel_json_types_DurationUnit_59f13873_k2fd02e88", k_strata_kernel_json_types_DurationUnit_59f13873_k2fd02e88__nm_init) }

fn k_strata_kernel_json_types_DurationUnit_59f13873_k38d43dd9__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("Hours")))) };
}

pub fn k_strata_kernel_json_types_DurationUnit_59f13873_k38d43dd9() -> Tstrata_types_Json { __nm_konst(9533208183219630995u64, "k_strata_kernel_json_types_DurationUnit_59f13873_k38d43dd9", k_strata_kernel_json_types_DurationUnit_59f13873_k38d43dd9__nm_init) }

fn k_strata_kernel_json_types_DurationUnit_59f13873_kd5358071__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("Days")))) };
}

pub fn k_strata_kernel_json_types_DurationUnit_59f13873_kd5358071() -> Tstrata_types_Json { __nm_konst(17632482361423059792u64, "k_strata_kernel_json_types_DurationUnit_59f13873_kd5358071", k_strata_kernel_json_types_DurationUnit_59f13873_kd5358071__nm_init) }

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb(mut a0: Tstrata_types_EntityKind) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_EntityKind::C0 => {
r_0 = k_strata_kernel_json_types_EntityKind_855dc9bb_kb15f3b38();
}
__nm_Tstrata_types_EntityKind::C1 => {
r_0 = k_strata_kernel_json_types_EntityKind_855dc9bb_k0840fddc();
}
__nm_Tstrata_types_EntityKind::C2 => {
r_0 = k_strata_kernel_json_types_EntityKind_855dc9bb_k5d5c98e7();
}
__nm_Tstrata_types_EntityKind::C3 => {
r_0 = k_strata_kernel_json_types_EntityKind_855dc9bb_ka9e7efec();
}
__nm_Tstrata_types_EntityKind::C4 => {
r_0 = k_strata_kernel_json_types_EntityKind_855dc9bb_ke8711736();
}
__nm_Tstrata_types_EntityKind::C5 => {
r_0 = k_strata_kernel_json_types_EntityKind_855dc9bb_k884e402c();
}
__nm_Tstrata_types_EntityKind::C6 => {
r_0 = k_strata_kernel_json_types_EntityKind_855dc9bb_ke0c7e1d9();
}
__nm_Tstrata_types_EntityKind::C7 => {
r_0 = k_strata_kernel_json_types_EntityKind_855dc9bb_kb8c84ffa();
}
__nm_Tstrata_types_EntityKind::C8 => {
r_0 = k_strata_kernel_json_types_EntityKind_855dc9bb_k970c0767();
}
__nm_Tstrata_types_EntityKind::C9 => {
r_0 = k_strata_kernel_json_types_EntityKind_855dc9bb_keba15940();
}
__nm_Tstrata_types_EntityKind::C10 => {
r_0 = k_strata_kernel_json_types_EntityKind_855dc9bb_kb6ea43b7();
}
__nm_Tstrata_types_EntityKind::C11 => {
r_0 = k_strata_kernel_json_types_EntityKind_855dc9bb_k3aaf0763();
}
__nm_Tstrata_types_EntityKind::C12 => {
r_0 = k_strata_kernel_json_types_EntityKind_855dc9bb_k5219931f();
}
__nm_Tstrata_types_EntityKind::C13 => {
r_0 = k_strata_kernel_json_types_EntityKind_855dc9bb_k305e05db();
}
__nm_Tstrata_types_EntityKind::C14 => {
r_0 = k_strata_kernel_json_types_EntityKind_855dc9bb_kfd041081();
}
__nm_Tstrata_types_EntityKind::C15 => {
r_0 = k_strata_kernel_json_types_EntityKind_855dc9bb_k07b22bf1();
}
__nm_Tstrata_types_EntityKind::C16 => {
r_0 = k_strata_kernel_json_types_EntityKind_855dc9bb_k702696e4();
}
__nm_Tstrata_types_EntityKind::C17 => {
r_0 = k_strata_kernel_json_types_EntityKind_855dc9bb_k5f01c1a8();
}
__nm_Tstrata_types_EntityKind::C18 => {
r_0 = k_strata_kernel_json_types_EntityKind_855dc9bb_k43c770bc();
}
__nm_Tstrata_types_EntityKind::C19 => {
r_0 = k_strata_kernel_json_types_EntityKind_855dc9bb_k37b2a990();
}
__nm_Tstrata_types_EntityKind::C20 => {
r_0 = k_strata_kernel_json_types_EntityKind_855dc9bb_k6c928e98();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_json_types_EntityKind_855dc9bb_k07b22bf1__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("trigger")))) };
}

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb_k07b22bf1() -> Tstrata_types_Json { __nm_konst(6832825809948879907u64, "k_strata_kernel_json_types_EntityKind_855dc9bb_k07b22bf1", k_strata_kernel_json_types_EntityKind_855dc9bb_k07b22bf1__nm_init) }

fn k_strata_kernel_json_types_EntityKind_855dc9bb_k0840fddc__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("role")))) };
}

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb_k0840fddc() -> Tstrata_types_Json { __nm_konst(1527471904893506416u64, "k_strata_kernel_json_types_EntityKind_855dc9bb_k0840fddc", k_strata_kernel_json_types_EntityKind_855dc9bb_k0840fddc__nm_init) }

fn k_strata_kernel_json_types_EntityKind_855dc9bb_k305e05db__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("notice-template")))) };
}

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb_k305e05db() -> Tstrata_types_Json { __nm_konst(2712711270994771197u64, "k_strata_kernel_json_types_EntityKind_855dc9bb_k305e05db", k_strata_kernel_json_types_EntityKind_855dc9bb_k305e05db__nm_init) }

fn k_strata_kernel_json_types_EntityKind_855dc9bb_k37b2a990__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("hold-rule")))) };
}

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb_k37b2a990() -> Tstrata_types_Json { __nm_konst(6142132636150577130u64, "k_strata_kernel_json_types_EntityKind_855dc9bb_k37b2a990", k_strata_kernel_json_types_EntityKind_855dc9bb_k37b2a990__nm_init) }

fn k_strata_kernel_json_types_EntityKind_855dc9bb_k3aaf0763__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("ledger-limit")))) };
}

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb_k3aaf0763() -> Tstrata_types_Json { __nm_konst(7140097895932040627u64, "k_strata_kernel_json_types_EntityKind_855dc9bb_k3aaf0763", k_strata_kernel_json_types_EntityKind_855dc9bb_k3aaf0763__nm_init) }

fn k_strata_kernel_json_types_EntityKind_855dc9bb_k43c770bc__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("ui-element")))) };
}

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb_k43c770bc() -> Tstrata_types_Json { __nm_konst(6248126185077931933u64, "k_strata_kernel_json_types_EntityKind_855dc9bb_k43c770bc", k_strata_kernel_json_types_EntityKind_855dc9bb_k43c770bc__nm_init) }

fn k_strata_kernel_json_types_EntityKind_855dc9bb_k5219931f__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("mail-template")))) };
}

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb_k5219931f() -> Tstrata_types_Json { __nm_konst(253598931160031285u64, "k_strata_kernel_json_types_EntityKind_855dc9bb_k5219931f", k_strata_kernel_json_types_EntityKind_855dc9bb_k5219931f__nm_init) }

fn k_strata_kernel_json_types_EntityKind_855dc9bb_k5d5c98e7__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("capability")))) };
}

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb_k5d5c98e7() -> Tstrata_types_Json { __nm_konst(14931886570869422048u64, "k_strata_kernel_json_types_EntityKind_855dc9bb_k5d5c98e7", k_strata_kernel_json_types_EntityKind_855dc9bb_k5d5c98e7__nm_init) }

fn k_strata_kernel_json_types_EntityKind_855dc9bb_k5f01c1a8__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("operation")))) };
}

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb_k5f01c1a8() -> Tstrata_types_Json { __nm_konst(17472086193006502547u64, "k_strata_kernel_json_types_EntityKind_855dc9bb_k5f01c1a8", k_strata_kernel_json_types_EntityKind_855dc9bb_k5f01c1a8__nm_init) }

fn k_strata_kernel_json_types_EntityKind_855dc9bb_k6c928e98__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("separation")))) };
}

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb_k6c928e98() -> Tstrata_types_Json { __nm_konst(14102005346472690003u64, "k_strata_kernel_json_types_EntityKind_855dc9bb_k6c928e98", k_strata_kernel_json_types_EntityKind_855dc9bb_k6c928e98__nm_init) }

fn k_strata_kernel_json_types_EntityKind_855dc9bb_k702696e4__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("automation")))) };
}

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb_k702696e4() -> Tstrata_types_Json { __nm_konst(15023806210011040713u64, "k_strata_kernel_json_types_EntityKind_855dc9bb_k702696e4", k_strata_kernel_json_types_EntityKind_855dc9bb_k702696e4__nm_init) }

fn k_strata_kernel_json_types_EntityKind_855dc9bb_k884e402c__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("query")))) };
}

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb_k884e402c() -> Tstrata_types_Json { __nm_konst(7836581115957808459u64, "k_strata_kernel_json_types_EntityKind_855dc9bb_k884e402c", k_strata_kernel_json_types_EntityKind_855dc9bb_k884e402c__nm_init) }

fn k_strata_kernel_json_types_EntityKind_855dc9bb_k970c0767__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("setting")))) };
}

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb_k970c0767() -> Tstrata_types_Json { __nm_konst(1783761264701572147u64, "k_strata_kernel_json_types_EntityKind_855dc9bb_k970c0767", k_strata_kernel_json_types_EntityKind_855dc9bb_k970c0767__nm_init) }

fn k_strata_kernel_json_types_EntityKind_855dc9bb_ka9e7efec__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("policy")))) };
}

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb_ka9e7efec() -> Tstrata_types_Json { __nm_konst(6657577714015350081u64, "k_strata_kernel_json_types_EntityKind_855dc9bb_ka9e7efec", k_strata_kernel_json_types_EntityKind_855dc9bb_ka9e7efec__nm_init) }

fn k_strata_kernel_json_types_EntityKind_855dc9bb_kb15f3b38__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("object")))) };
}

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb_kb15f3b38() -> Tstrata_types_Json { __nm_konst(1866143561158714301u64, "k_strata_kernel_json_types_EntityKind_855dc9bb_kb15f3b38", k_strata_kernel_json_types_EntityKind_855dc9bb_kb15f3b38__nm_init) }

fn k_strata_kernel_json_types_EntityKind_855dc9bb_kb6ea43b7__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("ledger-pool")))) };
}

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb_kb6ea43b7() -> Tstrata_types_Json { __nm_konst(16146309926865276288u64, "k_strata_kernel_json_types_EntityKind_855dc9bb_kb6ea43b7", k_strata_kernel_json_types_EntityKind_855dc9bb_kb6ea43b7__nm_init) }

fn k_strata_kernel_json_types_EntityKind_855dc9bb_kb8c84ffa__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("segment")))) };
}

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb_kb8c84ffa() -> Tstrata_types_Json { __nm_konst(11002684689843080237u64, "k_strata_kernel_json_types_EntityKind_855dc9bb_kb8c84ffa", k_strata_kernel_json_types_EntityKind_855dc9bb_kb8c84ffa__nm_init) }

fn k_strata_kernel_json_types_EntityKind_855dc9bb_ke0c7e1d9__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("view")))) };
}

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb_ke0c7e1d9() -> Tstrata_types_Json { __nm_konst(18062560636324981976u64, "k_strata_kernel_json_types_EntityKind_855dc9bb_ke0c7e1d9", k_strata_kernel_json_types_EntityKind_855dc9bb_ke0c7e1d9__nm_init) }

fn k_strata_kernel_json_types_EntityKind_855dc9bb_ke8711736__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("workflow")))) };
}

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb_ke8711736() -> Tstrata_types_Json { __nm_konst(6123433692808771002u64, "k_strata_kernel_json_types_EntityKind_855dc9bb_ke8711736", k_strata_kernel_json_types_EntityKind_855dc9bb_ke8711736__nm_init) }

fn k_strata_kernel_json_types_EntityKind_855dc9bb_keba15940__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("ledger-unit")))) };
}

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb_keba15940() -> Tstrata_types_Json { __nm_konst(5370502159944844153u64, "k_strata_kernel_json_types_EntityKind_855dc9bb_keba15940", k_strata_kernel_json_types_EntityKind_855dc9bb_keba15940__nm_init) }

fn k_strata_kernel_json_types_EntityKind_855dc9bb_kfd041081__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("token")))) };
}

pub fn k_strata_kernel_json_types_EntityKind_855dc9bb_kfd041081() -> Tstrata_types_Json { __nm_konst(17774150356757887855u64, "k_strata_kernel_json_types_EntityKind_855dc9bb_kfd041081", k_strata_kernel_json_types_EntityKind_855dc9bb_kfd041081__nm_init) }

pub fn k_strata_kernel_json_types_Expr_91450e05(mut a0: Tstrata_types_Expr) -> Tstrata_types_Json {
let mut r_242: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
let mut v_0: Tstrata_types_Value;
v_0 = __f0;
r_242 = k_strata_kernel_json_types_Expr_91450e05_o5(v_0);
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
let mut v_6: Tstrata_types_Scope;
let mut v_7: Arc<String>;
v_6 = __f0;
v_7 = __f1;
r_242 = k_strata_kernel_json_types_Expr_91450e05_o6(v_6, v_7);
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
let mut v_18: Tstrata_types_Scope;
let mut v_19: Arc<String>;
let mut v_20: Arc<String>;
v_18 = __f0;
v_19 = __f1;
v_20 = __f2;
r_242 = k_strata_kernel_json_types_Expr_91450e05_o0(v_18, v_19, v_20);
}
__nm_Tstrata_types_Expr::C3(__f0) => {
let mut v_33: Arc<String>;
v_33 = __f0;
r_242 = k_strata_kernel_json_types_Expr_91450e05_o7(v_33);
}
__nm_Tstrata_types_Expr::C4 => {
r_242 = k_strata_kernel_json_types_Expr_91450e05_k490051a6();
}
__nm_Tstrata_types_Expr::C5 => {
r_242 = k_strata_kernel_json_types_Expr_91450e05_ke5ed4614();
}
__nm_Tstrata_types_Expr::C6(__f0) => {
let mut v_39: Tstrata_types_RoleId;
v_39 = __f0;
r_242 = k_strata_kernel_json_types_Expr_91450e05_o8(v_39);
}
__nm_Tstrata_types_Expr::C7(__f0) => {
let mut v_45: Tstrata_types_Expr;
v_45 = __f0;
r_242 = k_strata_kernel_json_types_Expr_91450e05_o9(v_45);
}
__nm_Tstrata_types_Expr::C8(__f0) => {
let mut v_51: Arc<Vec<Tstrata_types_Expr>>;
v_51 = __f0;
r_242 = k_strata_kernel_json_types_Expr_91450e05_o10(v_51);
}
__nm_Tstrata_types_Expr::C9(__f0) => {
let mut v_58: Arc<Vec<Tstrata_types_Expr>>;
v_58 = __f0;
r_242 = k_strata_kernel_json_types_Expr_91450e05_o11(v_58);
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
let mut v_65: Tstrata_types_CmpOp;
let mut v_66: Tstrata_types_Expr;
let mut v_67: Tstrata_types_Expr;
v_65 = __f0;
v_66 = __f1;
v_67 = __f2;
r_242 = k_strata_kernel_json_types_Expr_91450e05_o1(v_65, v_66, v_67);
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
let mut v_80: Tstrata_types_Expr;
let mut v_81: Tstrata_types_Expr;
v_80 = __f0;
v_81 = __f1;
r_242 = k_strata_kernel_json_types_Expr_91450e05_o12(v_80, v_81);
}
__nm_Tstrata_types_Expr::C12(__f0) => {
let mut v_92: Tstrata_types_Expr;
v_92 = __f0;
r_242 = k_strata_kernel_json_types_Expr_91450e05_o13(v_92);
}
__nm_Tstrata_types_Expr::C13(__f0) => {
let mut v_98: Tstrata_types_Expr;
v_98 = __f0;
r_242 = k_strata_kernel_json_types_Expr_91450e05_o14(v_98);
}
__nm_Tstrata_types_Expr::C14(__f0) => {
let mut v_104: Tstrata_types_Expr;
v_104 = __f0;
r_242 = k_strata_kernel_json_types_Expr_91450e05_o15(v_104);
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
let mut v_110: Tstrata_types_Expr;
let mut v_111: Tstrata_types_Expr;
v_110 = __f0;
v_111 = __f1;
r_242 = k_strata_kernel_json_types_Expr_91450e05_o16(v_110, v_111);
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
let mut v_122: Tstrata_types_Expr;
let mut v_123: Tstrata_types_Expr;
v_122 = __f0;
v_123 = __f1;
r_242 = k_strata_kernel_json_types_Expr_91450e05_o17(v_122, v_123);
}
__nm_Tstrata_types_Expr::C17(__f0) => {
let mut v_134: Tstrata_types_Expr;
v_134 = __f0;
r_242 = k_strata_kernel_json_types_Expr_91450e05_o18(v_134);
}
__nm_Tstrata_types_Expr::C18(__f0) => {
let mut v_140: Tstrata_types_Expr;
v_140 = __f0;
r_242 = k_strata_kernel_json_types_Expr_91450e05_o19(v_140);
}
__nm_Tstrata_types_Expr::C19(__f0) => {
let mut v_146: Tstrata_types_Expr;
v_146 = __f0;
r_242 = k_strata_kernel_json_types_Expr_91450e05_o20(v_146);
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
let mut v_152: Tstrata_types_Expr;
let mut v_153: Tstrata_types_Expr;
let mut v_154: Tstrata_types_Expr;
let mut v_155: Tstrata_types_Expr;
v_152 = __f0;
v_153 = __f1;
v_154 = __f2;
v_155 = __f3;
r_242 = k_strata_kernel_json_types_Expr_91450e05_o2(v_152, v_153, v_154, v_155);
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
let mut v_170: Tstrata_types_Expr;
let mut v_171: Tstrata_types_Expr;
let mut v_172: Tstrata_types_Expr;
v_170 = __f0;
v_171 = __f1;
v_172 = __f2;
r_242 = k_strata_kernel_json_types_Expr_91450e05_o3(v_170, v_171, v_172);
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
let mut v_185: Tstrata_types_ArithOp;
let mut v_186: Tstrata_types_Expr;
let mut v_187: Tstrata_types_Expr;
v_185 = __f0;
v_186 = __f1;
v_187 = __f2;
r_242 = k_strata_kernel_json_types_Expr_91450e05_o4(v_185, v_186, v_187);
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
let mut v_200: Tstrata_types_Expr;
let mut v_201: Tstrata_types_Expr;
v_200 = __f0;
v_201 = __f1;
r_242 = k_strata_kernel_json_types_Expr_91450e05_o21(v_200, v_201);
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
let mut v_212: Tstrata_types_DurationUnit;
let mut v_213: Tstrata_types_Expr;
v_212 = __f0;
v_213 = __f1;
r_242 = k_strata_kernel_json_types_Expr_91450e05_o22(v_212, v_213);
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
let mut v_224: Tstrata_types_Expr;
let mut v_225: Tstrata_types_Expr;
v_224 = __f0;
v_225 = __f1;
r_242 = k_strata_kernel_json_types_Expr_91450e05_o23(v_224, v_225);
}
__nm_Tstrata_types_Expr::C26(__f0) => {
let mut v_236: Tstrata_types_Expr;
v_236 = __f0;
r_242 = k_strata_kernel_json_types_Expr_91450e05_o24(v_236);
}
_ => {
__nm_trap();
}
}
}
return r_242;
}

fn k_strata_kernel_json_types_Expr_91450e05_k0b02f939__nm_init() -> Arc<String> {
return Arc::new(String::from("Duration"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_k0b02f939() -> Arc<String> { __nm_konst(12592397944489338269u64, "k_strata_kernel_json_types_Expr_91450e05_k0b02f939", k_strata_kernel_json_types_Expr_91450e05_k0b02f939__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_k0c3e1ef2__nm_init() -> Arc<String> {
return Arc::new(String::from("Text"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_k0c3e1ef2() -> Arc<String> { __nm_konst(18246901754992900234u64, "k_strata_kernel_json_types_Expr_91450e05_k0c3e1ef2", k_strata_kernel_json_types_Expr_91450e05_k0c3e1ef2__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_k1d5eedd3__nm_init() -> Arc<String> {
return Arc::new(String::from("Contains"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_k1d5eedd3() -> Arc<String> { __nm_konst(3228865505442231236u64, "k_strata_kernel_json_types_Expr_91450e05_k1d5eedd3", k_strata_kernel_json_types_Expr_91450e05_k1d5eedd3__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_k369993d1__nm_init() -> Arc<String> {
return Arc::new(String::from("IsEmoji"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_k369993d1() -> Arc<String> { __nm_konst(4516325561416333939u64, "k_strata_kernel_json_types_Expr_91450e05_k369993d1", k_strata_kernel_json_types_Expr_91450e05_k369993d1__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_k3c40cd6f__nm_init() -> Arc<String> {
return Arc::new(String::from("Not"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_k3c40cd6f() -> Arc<String> { __nm_konst(4760388509766851336u64, "k_strata_kernel_json_types_Expr_91450e05_k3c40cd6f", k_strata_kernel_json_types_Expr_91450e05_k3c40cd6f__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_k3d17a1d9__nm_init() -> Arc<String> {
return Arc::new(String::from("StartsWith"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_k3d17a1d9() -> Arc<String> { __nm_konst(14838921719085807608u64, "k_strata_kernel_json_types_Expr_91450e05_k3d17a1d9", k_strata_kernel_json_types_Expr_91450e05_k3d17a1d9__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_k45566112__nm_init() -> Arc<String> {
return Arc::new(String::from("IsSlug"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_k45566112() -> Arc<String> { __nm_konst(18242542799520264474u64, "k_strata_kernel_json_types_Expr_91450e05_k45566112", k_strata_kernel_json_types_Expr_91450e05_k45566112__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_k4681ae4b__nm_init() -> Arc<String> {
return Arc::new(String::from("Graphemes"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_k4681ae4b() -> Arc<String> { __nm_konst(5727349688354184022u64, "k_strata_kernel_json_types_Expr_91450e05_k4681ae4b", k_strata_kernel_json_types_Expr_91450e05_k4681ae4b__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_k490051a6__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("Now")))) };
}

pub fn k_strata_kernel_json_types_Expr_91450e05_k490051a6() -> Tstrata_types_Json { __nm_konst(10799406359509469165u64, "k_strata_kernel_json_types_Expr_91450e05_k490051a6", k_strata_kernel_json_types_Expr_91450e05_k490051a6__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_k49087a62__nm_init() -> Arc<String> {
return Arc::new(String::from("And"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_k49087a62() -> Arc<String> { __nm_konst(587817827304380066u64, "k_strata_kernel_json_types_Expr_91450e05_k49087a62", k_strata_kernel_json_types_Expr_91450e05_k49087a62__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_k4c0a48bb__nm_init() -> Arc<String> {
return Arc::new(String::from("IsNull"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_k4c0a48bb() -> Arc<String> { __nm_konst(1584522630883294351u64, "k_strata_kernel_json_types_Expr_91450e05_k4c0a48bb", k_strata_kernel_json_types_Expr_91450e05_k4c0a48bb__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_k6228755f__nm_init() -> Arc<String> {
return Arc::new(String::from("Lower"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_k6228755f() -> Arc<String> { __nm_konst(4903056832298118590u64, "k_strata_kernel_json_types_Expr_91450e05_k6228755f", k_strata_kernel_json_types_Expr_91450e05_k6228755f__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_k65dda3ea__nm_init() -> Arc<String> {
return Arc::new(String::from("In"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_k65dda3ea() -> Arc<String> { __nm_konst(3935179441683756363u64, "k_strata_kernel_json_types_Expr_91450e05_k65dda3ea", k_strata_kernel_json_types_Expr_91450e05_k65dda3ea__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_k6caa6fbc__nm_init() -> Arc<String> {
return Arc::new(String::from("Lit"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_k6caa6fbc() -> Arc<String> { __nm_konst(7230343856205005378u64, "k_strata_kernel_json_types_Expr_91450e05_k6caa6fbc", k_strata_kernel_json_types_Expr_91450e05_k6caa6fbc__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_k72b79056__nm_init() -> Arc<String> {
return Arc::new(String::from("Len"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_k72b79056() -> Arc<String> { __nm_konst(522389381053804665u64, "k_strata_kernel_json_types_Expr_91450e05_k72b79056", k_strata_kernel_json_types_Expr_91450e05_k72b79056__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_k8a0258be__nm_init() -> Arc<String> {
return Arc::new(String::from("MsBetween"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_k8a0258be() -> Arc<String> { __nm_konst(7650508395744784497u64, "k_strata_kernel_json_types_Expr_91450e05_k8a0258be", k_strata_kernel_json_types_Expr_91450e05_k8a0258be__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_k9a4f495c__nm_init() -> Arc<Vec<Tstrata_types_Json>> {
return Arc::new(Vec::<Tstrata_types_Json>::new());
}

pub fn k_strata_kernel_json_types_Expr_91450e05_k9a4f495c() -> Arc<Vec<Tstrata_types_Json>> { __nm_konst(17737887868895741955u64, "k_strata_kernel_json_types_Expr_91450e05_k9a4f495c", k_strata_kernel_json_types_Expr_91450e05_k9a4f495c__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_k9ca6ca7b__nm_init() -> Arc<String> {
return Arc::new(String::from("Cmp"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_k9ca6ca7b() -> Arc<String> { __nm_konst(13501190433493744281u64, "k_strata_kernel_json_types_Expr_91450e05_k9ca6ca7b", k_strata_kernel_json_types_Expr_91450e05_k9ca6ca7b__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_kd1ac5e87__nm_init() -> Arc<String> {
return Arc::new(String::from("Arith"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_kd1ac5e87() -> Arc<String> { __nm_konst(13226991860458434286u64, "k_strata_kernel_json_types_Expr_91450e05_kd1ac5e87", k_strata_kernel_json_types_Expr_91450e05_kd1ac5e87__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_kd3101c5f__nm_init() -> Arc<String> {
return Arc::new(String::from("HasRole"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_kd3101c5f() -> Arc<String> { __nm_konst(4790715178812743867u64, "k_strata_kernel_json_types_Expr_91450e05_kd3101c5f", k_strata_kernel_json_types_Expr_91450e05_kd3101c5f__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_ke2397eda__nm_init() -> Arc<String> {
return Arc::new(String::from("If"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_ke2397eda() -> Arc<String> { __nm_konst(1349657225609060948u64, "k_strata_kernel_json_types_Expr_91450e05_ke2397eda", k_strata_kernel_json_types_Expr_91450e05_ke2397eda__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_ke5ed4614__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("Principal")))) };
}

pub fn k_strata_kernel_json_types_Expr_91450e05_ke5ed4614() -> Tstrata_types_Json { __nm_konst(9656497049374362437u64, "k_strata_kernel_json_types_Expr_91450e05_ke5ed4614", k_strata_kernel_json_types_Expr_91450e05_ke5ed4614__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_ke8538d9f__nm_init() -> Arc<String> {
return Arc::new(String::from("Var"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_ke8538d9f() -> Arc<String> { __nm_konst(9536637838846121870u64, "k_strata_kernel_json_types_Expr_91450e05_ke8538d9f", k_strata_kernel_json_types_Expr_91450e05_ke8538d9f__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_kea4e97a4__nm_init() -> Arc<String> {
return Arc::new(String::from("Param"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_kea4e97a4() -> Arc<String> { __nm_konst(7335993668339511310u64, "k_strata_kernel_json_types_Expr_91450e05_kea4e97a4", k_strata_kernel_json_types_Expr_91450e05_kea4e97a4__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_kecfeb701__nm_init() -> Arc<String> {
return Arc::new(String::from("Through"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_kecfeb701() -> Arc<String> { __nm_konst(7668191430640254469u64, "k_strata_kernel_json_types_Expr_91450e05_kecfeb701", k_strata_kernel_json_types_Expr_91450e05_kecfeb701__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_kee8ad79a__nm_init() -> Arc<String> {
return Arc::new(String::from("AncestorOf"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_kee8ad79a() -> Arc<String> { __nm_konst(14816730956906015710u64, "k_strata_kernel_json_types_Expr_91450e05_kee8ad79a", k_strata_kernel_json_types_Expr_91450e05_kee8ad79a__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_kf8d48e63__nm_init() -> Arc<String> {
return Arc::new(String::from("Or"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_kf8d48e63() -> Arc<String> { __nm_konst(3812554501349270874u64, "k_strata_kernel_json_types_Expr_91450e05_kf8d48e63", k_strata_kernel_json_types_Expr_91450e05_kf8d48e63__nm_init) }

fn k_strata_kernel_json_types_Expr_91450e05_kfff2dfcb__nm_init() -> Arc<String> {
return Arc::new(String::from("Concat"));
}

pub fn k_strata_kernel_json_types_Expr_91450e05_kfff2dfcb() -> Arc<String> { __nm_konst(11094470767197745182u64, "k_strata_kernel_json_types_Expr_91450e05_kfff2dfcb", k_strata_kernel_json_types_Expr_91450e05_kfff2dfcb__nm_init) }

pub fn k_strata_kernel_json_types_Expr_91450e05_o0(mut v_18: Tstrata_types_Scope, mut v_19: Arc<String>, mut v_20: Arc<String>) -> Tstrata_types_Json {
let mut t_21: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_22: Tstd_Map_3e2222ea;
let mut t_23: Arc<String>;
let mut t_24: Arc<Vec<Tstrata_types_Json>>;
let mut t_25: Tstrata_types_Json;
let mut t_26: Arc<Vec<Tstrata_types_Json>>;
let mut t_27: Tstrata_types_Json;
let mut t_28: Arc<Vec<Tstrata_types_Json>>;
let mut t_29: Tstrata_types_Json;
let mut t_30: Arc<Vec<Tstrata_types_Json>>;
let mut t_31: Tstrata_types_Json;
let mut t_32: Tstd_Map_3e2222ea;
let mut r_242: Tstrata_types_Json;
t_21 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_22 = k_std_map_empty_0cbb3f3c();
t_23 = k_strata_kernel_json_types_Expr_91450e05_kecfeb701();
t_24 = k_strata_kernel_json_types_Expr_91450e05_k9a4f495c();
t_25 = k_strata_kernel_json_types_Scope_465ae664(v_18);
t_26 = { let mut __t = t_24; let __v = t_25; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_27 = k_strata_kernel_json_str_a5e0b490(v_19);
t_28 = { let mut __t = t_26; let __v = t_27; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_29 = k_strata_kernel_json_str_a5e0b490(v_20);
t_30 = { let mut __t = t_28; let __v = t_29; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_31 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_30)) };
t_32 = k_std_map_insert_a965dc39_u(t_21, t_22, t_23, t_31);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_32)) };
return r_242;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o1(mut v_65: Tstrata_types_CmpOp, mut v_66: Tstrata_types_Expr, mut v_67: Tstrata_types_Expr) -> Tstrata_types_Json {
let mut t_68: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_69: Tstd_Map_3e2222ea;
let mut t_70: Arc<String>;
let mut t_71: Arc<Vec<Tstrata_types_Json>>;
let mut t_72: Tstrata_types_Json;
let mut t_73: Arc<Vec<Tstrata_types_Json>>;
let mut t_74: Tstrata_types_Json;
let mut t_75: Arc<Vec<Tstrata_types_Json>>;
let mut t_76: Tstrata_types_Json;
let mut t_77: Arc<Vec<Tstrata_types_Json>>;
let mut t_78: Tstrata_types_Json;
let mut t_79: Tstd_Map_3e2222ea;
let mut r_242: Tstrata_types_Json;
t_68 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_69 = k_std_map_empty_0cbb3f3c();
t_70 = k_strata_kernel_json_types_Expr_91450e05_k9ca6ca7b();
t_71 = k_strata_kernel_json_types_Expr_91450e05_k9a4f495c();
t_72 = k_strata_kernel_json_types_CmpOp_88f73682(v_65);
t_73 = { let mut __t = t_71; let __v = t_72; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_74 = k_strata_kernel_json_types_Expr_91450e05(v_66);
t_75 = { let mut __t = t_73; let __v = t_74; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_76 = k_strata_kernel_json_types_Expr_91450e05(v_67);
t_77 = { let mut __t = t_75; let __v = t_76; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_78 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_77)) };
t_79 = k_std_map_insert_a965dc39_u(t_68, t_69, t_70, t_78);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_79)) };
return r_242;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o10(mut v_51: Arc<Vec<Tstrata_types_Expr>>) -> Tstrata_types_Json {
let mut t_52: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_53: Tstd_Map_3e2222ea;
let mut t_54: Arc<String>;
let mut t_55: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>;
let mut t_56: Tstrata_types_Json;
let mut t_57: Tstd_Map_3e2222ea;
let mut r_242: Tstrata_types_Json;
t_52 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_53 = k_std_map_empty_0cbb3f3c();
t_54 = k_strata_kernel_json_types_Expr_91450e05_k49087a62();
t_55 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_56 = k_strata_kernel_json_array_98bedeb1_u(t_55, v_51);
t_57 = k_std_map_insert_a965dc39_u(t_52, t_53, t_54, t_56);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_57)) };
return r_242;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o11(mut v_58: Arc<Vec<Tstrata_types_Expr>>) -> Tstrata_types_Json {
let mut t_59: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_60: Tstd_Map_3e2222ea;
let mut t_61: Arc<String>;
let mut t_62: Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>;
let mut t_63: Tstrata_types_Json;
let mut t_64: Tstd_Map_3e2222ea;
let mut r_242: Tstrata_types_Json;
t_59 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_60 = k_std_map_empty_0cbb3f3c();
t_61 = k_strata_kernel_json_types_Expr_91450e05_kf8d48e63();
t_62 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Json { k_strata_kernel_json_types_Expr_91450e05(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Json>) };
t_63 = k_strata_kernel_json_array_98bedeb1_u(t_62, v_58);
t_64 = k_std_map_insert_a965dc39_u(t_59, t_60, t_61, t_63);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_64)) };
return r_242;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o12(mut v_80: Tstrata_types_Expr, mut v_81: Tstrata_types_Expr) -> Tstrata_types_Json {
let mut t_82: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_83: Tstd_Map_3e2222ea;
let mut t_84: Arc<String>;
let mut t_85: Arc<Vec<Tstrata_types_Json>>;
let mut t_86: Tstrata_types_Json;
let mut t_87: Arc<Vec<Tstrata_types_Json>>;
let mut t_88: Tstrata_types_Json;
let mut t_89: Arc<Vec<Tstrata_types_Json>>;
let mut t_90: Tstrata_types_Json;
let mut t_91: Tstd_Map_3e2222ea;
let mut r_242: Tstrata_types_Json;
t_82 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_83 = k_std_map_empty_0cbb3f3c();
t_84 = k_strata_kernel_json_types_Expr_91450e05_k65dda3ea();
t_85 = k_strata_kernel_json_types_Expr_91450e05_k9a4f495c();
t_86 = k_strata_kernel_json_types_Expr_91450e05(v_80);
t_87 = { let mut __t = t_85; let __v = t_86; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_88 = k_strata_kernel_json_types_Expr_91450e05(v_81);
t_89 = { let mut __t = t_87; let __v = t_88; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_90 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_89)) };
t_91 = k_std_map_insert_a965dc39_u(t_82, t_83, t_84, t_90);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_91)) };
return r_242;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o13(mut v_92: Tstrata_types_Expr) -> Tstrata_types_Json {
let mut t_93: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_94: Tstd_Map_3e2222ea;
let mut t_95: Arc<String>;
let mut t_96: Tstrata_types_Json;
let mut t_97: Tstd_Map_3e2222ea;
let mut r_242: Tstrata_types_Json;
t_93 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_94 = k_std_map_empty_0cbb3f3c();
t_95 = k_strata_kernel_json_types_Expr_91450e05_k4c0a48bb();
t_96 = k_strata_kernel_json_types_Expr_91450e05(v_92);
t_97 = k_std_map_insert_a965dc39_u(t_93, t_94, t_95, t_96);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_97)) };
return r_242;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o14(mut v_98: Tstrata_types_Expr) -> Tstrata_types_Json {
let mut t_99: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_100: Tstd_Map_3e2222ea;
let mut t_101: Arc<String>;
let mut t_102: Tstrata_types_Json;
let mut t_103: Tstd_Map_3e2222ea;
let mut r_242: Tstrata_types_Json;
t_99 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_100 = k_std_map_empty_0cbb3f3c();
t_101 = k_strata_kernel_json_types_Expr_91450e05_k72b79056();
t_102 = k_strata_kernel_json_types_Expr_91450e05(v_98);
t_103 = k_std_map_insert_a965dc39_u(t_99, t_100, t_101, t_102);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_103)) };
return r_242;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o15(mut v_104: Tstrata_types_Expr) -> Tstrata_types_Json {
let mut t_105: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_106: Tstd_Map_3e2222ea;
let mut t_107: Arc<String>;
let mut t_108: Tstrata_types_Json;
let mut t_109: Tstd_Map_3e2222ea;
let mut r_242: Tstrata_types_Json;
t_105 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_106 = k_std_map_empty_0cbb3f3c();
t_107 = k_strata_kernel_json_types_Expr_91450e05_k6228755f();
t_108 = k_strata_kernel_json_types_Expr_91450e05(v_104);
t_109 = k_std_map_insert_a965dc39_u(t_105, t_106, t_107, t_108);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_109)) };
return r_242;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o16(mut v_110: Tstrata_types_Expr, mut v_111: Tstrata_types_Expr) -> Tstrata_types_Json {
let mut t_112: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_113: Tstd_Map_3e2222ea;
let mut t_114: Arc<String>;
let mut t_115: Arc<Vec<Tstrata_types_Json>>;
let mut t_116: Tstrata_types_Json;
let mut t_117: Arc<Vec<Tstrata_types_Json>>;
let mut t_118: Tstrata_types_Json;
let mut t_119: Arc<Vec<Tstrata_types_Json>>;
let mut t_120: Tstrata_types_Json;
let mut t_121: Tstd_Map_3e2222ea;
let mut r_242: Tstrata_types_Json;
t_112 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_113 = k_std_map_empty_0cbb3f3c();
t_114 = k_strata_kernel_json_types_Expr_91450e05_k1d5eedd3();
t_115 = k_strata_kernel_json_types_Expr_91450e05_k9a4f495c();
t_116 = k_strata_kernel_json_types_Expr_91450e05(v_110);
t_117 = { let mut __t = t_115; let __v = t_116; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_118 = k_strata_kernel_json_types_Expr_91450e05(v_111);
t_119 = { let mut __t = t_117; let __v = t_118; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_120 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_119)) };
t_121 = k_std_map_insert_a965dc39_u(t_112, t_113, t_114, t_120);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_121)) };
return r_242;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o17(mut v_122: Tstrata_types_Expr, mut v_123: Tstrata_types_Expr) -> Tstrata_types_Json {
let mut t_124: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_125: Tstd_Map_3e2222ea;
let mut t_126: Arc<String>;
let mut t_127: Arc<Vec<Tstrata_types_Json>>;
let mut t_128: Tstrata_types_Json;
let mut t_129: Arc<Vec<Tstrata_types_Json>>;
let mut t_130: Tstrata_types_Json;
let mut t_131: Arc<Vec<Tstrata_types_Json>>;
let mut t_132: Tstrata_types_Json;
let mut t_133: Tstd_Map_3e2222ea;
let mut r_242: Tstrata_types_Json;
t_124 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_125 = k_std_map_empty_0cbb3f3c();
t_126 = k_strata_kernel_json_types_Expr_91450e05_k3d17a1d9();
t_127 = k_strata_kernel_json_types_Expr_91450e05_k9a4f495c();
t_128 = k_strata_kernel_json_types_Expr_91450e05(v_122);
t_129 = { let mut __t = t_127; let __v = t_128; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_130 = k_strata_kernel_json_types_Expr_91450e05(v_123);
t_131 = { let mut __t = t_129; let __v = t_130; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_132 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_131)) };
t_133 = k_std_map_insert_a965dc39_u(t_124, t_125, t_126, t_132);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_133)) };
return r_242;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o18(mut v_134: Tstrata_types_Expr) -> Tstrata_types_Json {
let mut t_135: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_136: Tstd_Map_3e2222ea;
let mut t_137: Arc<String>;
let mut t_138: Tstrata_types_Json;
let mut t_139: Tstd_Map_3e2222ea;
let mut r_242: Tstrata_types_Json;
t_135 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_136 = k_std_map_empty_0cbb3f3c();
t_137 = k_strata_kernel_json_types_Expr_91450e05_k45566112();
t_138 = k_strata_kernel_json_types_Expr_91450e05(v_134);
t_139 = k_std_map_insert_a965dc39_u(t_135, t_136, t_137, t_138);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_139)) };
return r_242;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o19(mut v_140: Tstrata_types_Expr) -> Tstrata_types_Json {
let mut t_141: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_142: Tstd_Map_3e2222ea;
let mut t_143: Arc<String>;
let mut t_144: Tstrata_types_Json;
let mut t_145: Tstd_Map_3e2222ea;
let mut r_242: Tstrata_types_Json;
t_141 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_142 = k_std_map_empty_0cbb3f3c();
t_143 = k_strata_kernel_json_types_Expr_91450e05_k4681ae4b();
t_144 = k_strata_kernel_json_types_Expr_91450e05(v_140);
t_145 = k_std_map_insert_a965dc39_u(t_141, t_142, t_143, t_144);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_145)) };
return r_242;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o2(mut v_152: Tstrata_types_Expr, mut v_153: Tstrata_types_Expr, mut v_154: Tstrata_types_Expr, mut v_155: Tstrata_types_Expr) -> Tstrata_types_Json {
let mut t_156: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_157: Tstd_Map_3e2222ea;
let mut t_158: Arc<String>;
let mut t_159: Arc<Vec<Tstrata_types_Json>>;
let mut t_160: Tstrata_types_Json;
let mut t_161: Arc<Vec<Tstrata_types_Json>>;
let mut t_162: Tstrata_types_Json;
let mut t_163: Arc<Vec<Tstrata_types_Json>>;
let mut t_164: Tstrata_types_Json;
let mut t_165: Arc<Vec<Tstrata_types_Json>>;
let mut t_166: Tstrata_types_Json;
let mut t_167: Arc<Vec<Tstrata_types_Json>>;
let mut t_168: Tstrata_types_Json;
let mut t_169: Tstd_Map_3e2222ea;
let mut r_242: Tstrata_types_Json;
t_156 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_157 = k_std_map_empty_0cbb3f3c();
t_158 = k_strata_kernel_json_types_Expr_91450e05_kee8ad79a();
t_159 = k_strata_kernel_json_types_Expr_91450e05_k9a4f495c();
t_160 = k_strata_kernel_json_types_Expr_91450e05(v_152);
t_161 = { let mut __t = t_159; let __v = t_160; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_162 = k_strata_kernel_json_types_Expr_91450e05(v_153);
t_163 = { let mut __t = t_161; let __v = t_162; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_164 = k_strata_kernel_json_types_Expr_91450e05(v_154);
t_165 = { let mut __t = t_163; let __v = t_164; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_166 = k_strata_kernel_json_types_Expr_91450e05(v_155);
t_167 = { let mut __t = t_165; let __v = t_166; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_168 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_167)) };
t_169 = k_std_map_insert_a965dc39_u(t_156, t_157, t_158, t_168);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_169)) };
return r_242;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o20(mut v_146: Tstrata_types_Expr) -> Tstrata_types_Json {
let mut t_147: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_148: Tstd_Map_3e2222ea;
let mut t_149: Arc<String>;
let mut t_150: Tstrata_types_Json;
let mut t_151: Tstd_Map_3e2222ea;
let mut r_242: Tstrata_types_Json;
t_147 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_148 = k_std_map_empty_0cbb3f3c();
t_149 = k_strata_kernel_json_types_Expr_91450e05_k369993d1();
t_150 = k_strata_kernel_json_types_Expr_91450e05(v_146);
t_151 = k_std_map_insert_a965dc39_u(t_147, t_148, t_149, t_150);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_151)) };
return r_242;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o21(mut v_200: Tstrata_types_Expr, mut v_201: Tstrata_types_Expr) -> Tstrata_types_Json {
let mut t_202: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_203: Tstd_Map_3e2222ea;
let mut t_204: Arc<String>;
let mut t_205: Arc<Vec<Tstrata_types_Json>>;
let mut t_206: Tstrata_types_Json;
let mut t_207: Arc<Vec<Tstrata_types_Json>>;
let mut t_208: Tstrata_types_Json;
let mut t_209: Arc<Vec<Tstrata_types_Json>>;
let mut t_210: Tstrata_types_Json;
let mut t_211: Tstd_Map_3e2222ea;
let mut r_242: Tstrata_types_Json;
t_202 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_203 = k_std_map_empty_0cbb3f3c();
t_204 = k_strata_kernel_json_types_Expr_91450e05_k8a0258be();
t_205 = k_strata_kernel_json_types_Expr_91450e05_k9a4f495c();
t_206 = k_strata_kernel_json_types_Expr_91450e05(v_200);
t_207 = { let mut __t = t_205; let __v = t_206; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_208 = k_strata_kernel_json_types_Expr_91450e05(v_201);
t_209 = { let mut __t = t_207; let __v = t_208; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_210 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_209)) };
t_211 = k_std_map_insert_a965dc39_u(t_202, t_203, t_204, t_210);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_211)) };
return r_242;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o22(mut v_212: Tstrata_types_DurationUnit, mut v_213: Tstrata_types_Expr) -> Tstrata_types_Json {
let mut t_214: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_215: Tstd_Map_3e2222ea;
let mut t_216: Arc<String>;
let mut t_217: Arc<Vec<Tstrata_types_Json>>;
let mut t_218: Tstrata_types_Json;
let mut t_219: Arc<Vec<Tstrata_types_Json>>;
let mut t_220: Tstrata_types_Json;
let mut t_221: Arc<Vec<Tstrata_types_Json>>;
let mut t_222: Tstrata_types_Json;
let mut t_223: Tstd_Map_3e2222ea;
let mut r_242: Tstrata_types_Json;
t_214 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_215 = k_std_map_empty_0cbb3f3c();
t_216 = k_strata_kernel_json_types_Expr_91450e05_k0b02f939();
t_217 = k_strata_kernel_json_types_Expr_91450e05_k9a4f495c();
t_218 = k_strata_kernel_json_types_DurationUnit_59f13873(v_212);
t_219 = { let mut __t = t_217; let __v = t_218; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_220 = k_strata_kernel_json_types_Expr_91450e05(v_213);
t_221 = { let mut __t = t_219; let __v = t_220; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_222 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_221)) };
t_223 = k_std_map_insert_a965dc39_u(t_214, t_215, t_216, t_222);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_223)) };
return r_242;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o23(mut v_224: Tstrata_types_Expr, mut v_225: Tstrata_types_Expr) -> Tstrata_types_Json {
let mut t_226: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_227: Tstd_Map_3e2222ea;
let mut t_228: Arc<String>;
let mut t_229: Arc<Vec<Tstrata_types_Json>>;
let mut t_230: Tstrata_types_Json;
let mut t_231: Arc<Vec<Tstrata_types_Json>>;
let mut t_232: Tstrata_types_Json;
let mut t_233: Arc<Vec<Tstrata_types_Json>>;
let mut t_234: Tstrata_types_Json;
let mut t_235: Tstd_Map_3e2222ea;
let mut r_242: Tstrata_types_Json;
t_226 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_227 = k_std_map_empty_0cbb3f3c();
t_228 = k_strata_kernel_json_types_Expr_91450e05_kfff2dfcb();
t_229 = k_strata_kernel_json_types_Expr_91450e05_k9a4f495c();
t_230 = k_strata_kernel_json_types_Expr_91450e05(v_224);
t_231 = { let mut __t = t_229; let __v = t_230; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_232 = k_strata_kernel_json_types_Expr_91450e05(v_225);
t_233 = { let mut __t = t_231; let __v = t_232; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_234 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_233)) };
t_235 = k_std_map_insert_a965dc39_u(t_226, t_227, t_228, t_234);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_235)) };
return r_242;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o24(mut v_236: Tstrata_types_Expr) -> Tstrata_types_Json {
let mut t_237: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_238: Tstd_Map_3e2222ea;
let mut t_239: Arc<String>;
let mut t_240: Tstrata_types_Json;
let mut t_241: Tstd_Map_3e2222ea;
let mut r_242: Tstrata_types_Json;
t_237 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_238 = k_std_map_empty_0cbb3f3c();
t_239 = k_strata_kernel_json_types_Expr_91450e05_k0c3e1ef2();
t_240 = k_strata_kernel_json_types_Expr_91450e05(v_236);
t_241 = k_std_map_insert_a965dc39_u(t_237, t_238, t_239, t_240);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_241)) };
return r_242;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o3(mut v_170: Tstrata_types_Expr, mut v_171: Tstrata_types_Expr, mut v_172: Tstrata_types_Expr) -> Tstrata_types_Json {
let mut t_173: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_174: Tstd_Map_3e2222ea;
let mut t_175: Arc<String>;
let mut t_176: Arc<Vec<Tstrata_types_Json>>;
let mut t_177: Tstrata_types_Json;
let mut t_178: Arc<Vec<Tstrata_types_Json>>;
let mut t_179: Tstrata_types_Json;
let mut t_180: Arc<Vec<Tstrata_types_Json>>;
let mut t_181: Tstrata_types_Json;
let mut t_182: Arc<Vec<Tstrata_types_Json>>;
let mut t_183: Tstrata_types_Json;
let mut t_184: Tstd_Map_3e2222ea;
let mut r_242: Tstrata_types_Json;
t_173 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_174 = k_std_map_empty_0cbb3f3c();
t_175 = k_strata_kernel_json_types_Expr_91450e05_ke2397eda();
t_176 = k_strata_kernel_json_types_Expr_91450e05_k9a4f495c();
t_177 = k_strata_kernel_json_types_Expr_91450e05(v_170);
t_178 = { let mut __t = t_176; let __v = t_177; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_179 = k_strata_kernel_json_types_Expr_91450e05(v_171);
t_180 = { let mut __t = t_178; let __v = t_179; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_181 = k_strata_kernel_json_types_Expr_91450e05(v_172);
t_182 = { let mut __t = t_180; let __v = t_181; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_183 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_182)) };
t_184 = k_std_map_insert_a965dc39_u(t_173, t_174, t_175, t_183);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_184)) };
return r_242;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o4(mut v_185: Tstrata_types_ArithOp, mut v_186: Tstrata_types_Expr, mut v_187: Tstrata_types_Expr) -> Tstrata_types_Json {
let mut t_188: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_189: Tstd_Map_3e2222ea;
let mut t_190: Arc<String>;
let mut t_191: Arc<Vec<Tstrata_types_Json>>;
let mut t_192: Tstrata_types_Json;
let mut t_193: Arc<Vec<Tstrata_types_Json>>;
let mut t_194: Tstrata_types_Json;
let mut t_195: Arc<Vec<Tstrata_types_Json>>;
let mut t_196: Tstrata_types_Json;
let mut t_197: Arc<Vec<Tstrata_types_Json>>;
let mut t_198: Tstrata_types_Json;
let mut t_199: Tstd_Map_3e2222ea;
let mut r_242: Tstrata_types_Json;
t_188 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_189 = k_std_map_empty_0cbb3f3c();
t_190 = k_strata_kernel_json_types_Expr_91450e05_kd1ac5e87();
t_191 = k_strata_kernel_json_types_Expr_91450e05_k9a4f495c();
t_192 = k_strata_kernel_json_types_ArithOp_14a2a37e(v_185);
t_193 = { let mut __t = t_191; let __v = t_192; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_194 = k_strata_kernel_json_types_Expr_91450e05(v_186);
t_195 = { let mut __t = t_193; let __v = t_194; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_196 = k_strata_kernel_json_types_Expr_91450e05(v_187);
t_197 = { let mut __t = t_195; let __v = t_196; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_198 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_197)) };
t_199 = k_std_map_insert_a965dc39_u(t_188, t_189, t_190, t_198);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_199)) };
return r_242;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o5(mut v_0: Tstrata_types_Value) -> Tstrata_types_Json {
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Tstd_Map_3e2222ea;
let mut t_3: Arc<String>;
let mut t_4: Tstrata_types_Json;
let mut t_5: Tstd_Map_3e2222ea;
let mut r_242: Tstrata_types_Json;
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_std_map_empty_0cbb3f3c();
t_3 = k_strata_kernel_json_types_Expr_91450e05_k6caa6fbc();
t_4 = k_strata_kernel_json_types_Value_9f8198f0(v_0);
t_5 = k_std_map_insert_a965dc39_u(t_1, t_2, t_3, t_4);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_5)) };
return r_242;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o6(mut v_6: Tstrata_types_Scope, mut v_7: Arc<String>) -> Tstrata_types_Json {
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_9: Tstd_Map_3e2222ea;
let mut t_10: Arc<String>;
let mut t_11: Arc<Vec<Tstrata_types_Json>>;
let mut t_12: Tstrata_types_Json;
let mut t_13: Arc<Vec<Tstrata_types_Json>>;
let mut t_14: Tstrata_types_Json;
let mut t_15: Arc<Vec<Tstrata_types_Json>>;
let mut t_16: Tstrata_types_Json;
let mut t_17: Tstd_Map_3e2222ea;
let mut r_242: Tstrata_types_Json;
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_9 = k_std_map_empty_0cbb3f3c();
t_10 = k_strata_kernel_json_types_Expr_91450e05_ke8538d9f();
t_11 = k_strata_kernel_json_types_Expr_91450e05_k9a4f495c();
t_12 = k_strata_kernel_json_types_Scope_465ae664(v_6);
t_13 = { let mut __t = t_11; let __v = t_12; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_14 = k_strata_kernel_json_str_a5e0b490(v_7);
t_15 = { let mut __t = t_13; let __v = t_14; __nm_push("strata.kernel.json.types.Expr", &mut __t, __v); __t };
t_16 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_15)) };
t_17 = k_std_map_insert_a965dc39_u(t_8, t_9, t_10, t_16);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_17)) };
return r_242;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o7(mut v_33: Arc<String>) -> Tstrata_types_Json {
let mut t_34: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_35: Tstd_Map_3e2222ea;
let mut t_36: Arc<String>;
let mut t_37: Tstrata_types_Json;
let mut t_38: Tstd_Map_3e2222ea;
let mut r_242: Tstrata_types_Json;
t_34 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_35 = k_std_map_empty_0cbb3f3c();
t_36 = k_strata_kernel_json_types_Expr_91450e05_kea4e97a4();
t_37 = k_strata_kernel_json_str_a5e0b490(v_33);
t_38 = k_std_map_insert_a965dc39_u(t_34, t_35, t_36, t_37);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_38)) };
return r_242;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o8(mut v_39: Tstrata_types_RoleId) -> Tstrata_types_Json {
let mut t_40: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_41: Tstd_Map_3e2222ea;
let mut t_42: Arc<String>;
let mut t_43: Tstrata_types_Json;
let mut t_44: Tstd_Map_3e2222ea;
let mut r_242: Tstrata_types_Json;
t_40 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_41 = k_std_map_empty_0cbb3f3c();
t_42 = k_strata_kernel_json_types_Expr_91450e05_kd3101c5f();
t_43 = k_strata_kernel_json_types_RoleId_1a2b3752(v_39);
t_44 = k_std_map_insert_a965dc39_u(t_40, t_41, t_42, t_43);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_44)) };
return r_242;
}

pub fn k_strata_kernel_json_types_Expr_91450e05_o9(mut v_45: Tstrata_types_Expr) -> Tstrata_types_Json {
let mut t_46: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_47: Tstd_Map_3e2222ea;
let mut t_48: Arc<String>;
let mut t_49: Tstrata_types_Json;
let mut t_50: Tstd_Map_3e2222ea;
let mut r_242: Tstrata_types_Json;
t_46 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_47 = k_std_map_empty_0cbb3f3c();
t_48 = k_strata_kernel_json_types_Expr_91450e05_k3c40cd6f();
t_49 = k_strata_kernel_json_types_Expr_91450e05(v_45);
t_50 = k_std_map_insert_a965dc39_u(t_46, t_47, t_48, t_49);
r_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_50)) };
return r_242;
}

pub fn k_strata_kernel_json_types_RecordId_5bd2d2d8(mut a0: Tstrata_types_RecordId) -> Tstrata_types_Json {
return k_strata_kernel_json_u64_08c95e84(a0.f_0);
}

pub fn k_strata_kernel_json_types_RoleId_1a2b3752(mut a0: Tstrata_types_RoleId) -> Tstrata_types_Json {
return k_strata_kernel_json_str_a5e0b490(a0.f_0);
}

pub fn k_strata_kernel_json_types_Scope_465ae664(mut a0: Tstrata_types_Scope) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Scope::C0 => {
r_0 = k_strata_kernel_json_types_Scope_465ae664_k6f8dbd9a();
}
__nm_Tstrata_types_Scope::C1 => {
r_0 = k_strata_kernel_json_types_Scope_465ae664_k27df194d();
}
__nm_Tstrata_types_Scope::C2 => {
r_0 = k_strata_kernel_json_types_Scope_465ae664_k3464b5fe();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_json_types_Scope_465ae664_k27df194d__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("Old")))) };
}

pub fn k_strata_kernel_json_types_Scope_465ae664_k27df194d() -> Tstrata_types_Json { __nm_konst(15024019772620024325u64, "k_strata_kernel_json_types_Scope_465ae664_k27df194d", k_strata_kernel_json_types_Scope_465ae664_k27df194d__nm_init) }

fn k_strata_kernel_json_types_Scope_465ae664_k3464b5fe__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("New")))) };
}

pub fn k_strata_kernel_json_types_Scope_465ae664_k3464b5fe() -> Tstrata_types_Json { __nm_konst(10411178378148341415u64, "k_strata_kernel_json_types_Scope_465ae664_k3464b5fe", k_strata_kernel_json_types_Scope_465ae664_k3464b5fe__nm_init) }

fn k_strata_kernel_json_types_Scope_465ae664_k6f8dbd9a__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("Record")))) };
}

pub fn k_strata_kernel_json_types_Scope_465ae664_k6f8dbd9a() -> Tstrata_types_Json { __nm_konst(14282365217795596491u64, "k_strata_kernel_json_types_Scope_465ae664_k6f8dbd9a", k_strata_kernel_json_types_Scope_465ae664_k6f8dbd9a__nm_init) }

pub fn k_strata_kernel_json_types_TenantOperation_7d0fdbff(mut a0: Tstrata_types_TenantOperationId) -> Tstrata_types_Json {
return k_strata_kernel_json_str_a5e0b490(a0.f_0);
}

pub fn k_strata_kernel_json_types_UiAction_c921e25c(mut a0: Tstrata_types_UiAction) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Arc<String>;
let mut t_3: Tstrata_types_Json;
let mut x_4: Tstd_Map_3e2222ea;
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_6: Arc<String>;
let mut t_7: Tstrata_types_Json;
let mut x_8: Tstd_Map_3e2222ea;
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_10: Arc<String>;
let mut t_11: Tstrata_types_Json;
let mut x_12: Tstd_Map_3e2222ea;
let mut r_17: Tstd_Map_3e2222ea;
let mut x_18: Tstd_Map_3e2222ea;
let mut r_23: Tstd_Map_3e2222ea;
let mut x_24: Tstd_Map_3e2222ea;
let mut t_25: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_26: Arc<String>;
let mut t_27: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_28: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_29: Tstrata_types_Json;
let mut x_30: Tstd_Map_3e2222ea;
let mut r_35: Tstd_Map_3e2222ea;
let mut x_36: Tstd_Map_3e2222ea;
let mut t_37: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_38: Arc<String>;
let mut t_39: Tstrata_types_Json;
let mut x_40: Tstd_Map_3e2222ea;
let mut t_41: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_42: Arc<String>;
let mut t_43: Tstrata_types_Json;
let mut x_44: Tstd_Map_3e2222ea;
let mut r_49: Tstd_Map_3e2222ea;
let mut x_50: Tstd_Map_3e2222ea;
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_UiAction_c921e25c_k179e7700();
t_3 = k_strata_kernel_json_str_a5e0b490(a0.f_0);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_3);
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_UiAction_c921e25c_kceeec073();
t_7 = k_strata_kernel_json_str_a5e0b490(a0.f_1);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, t_6, t_7);
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_10 = k_strata_kernel_json_types_UiAction_c921e25c_k167c918b();
t_11 = k_strata_kernel_json_types_TenantOperation_7d0fdbff(a0.f_2);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, t_10, t_11);
{ let __nm_s = a0.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_17 = x_12;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_13: Arc<String>;
let mut t_14: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_15: Arc<String>;
let mut t_16: Tstrata_types_Json;
v_13 = __f0;
t_14 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_15 = k_strata_kernel_json_types_UiAction_c921e25c_k58db4e25();
t_16 = k_strata_kernel_json_str_a5e0b490(v_13);
r_17 = k_std_map_insert_a965dc39_u(t_14, x_12, t_15, t_16);
}
_ => {
__nm_trap();
}
}
}
x_18 = r_17;
{ let __nm_s = a0.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_23 = x_18;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_19: Arc<String>;
let mut t_20: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_21: Arc<String>;
let mut t_22: Tstrata_types_Json;
v_19 = __f0;
t_20 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_21 = k_strata_kernel_json_types_UiAction_c921e25c_ke0776a8a();
t_22 = k_strata_kernel_json_str_a5e0b490(v_19);
r_23 = k_std_map_insert_a965dc39_u(t_20, x_18, t_21, t_22);
}
_ => {
__nm_trap();
}
}
}
x_24 = r_23;
t_25 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_26 = k_strata_kernel_json_types_UiAction_c921e25c_kca61c903();
t_27 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_28 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_29 = k_strata_kernel_json_map_d0e81648_u(t_27, t_28, a0.f_5);
x_30 = k_std_map_insert_a965dc39_u(t_25, x_24, t_26, t_29);
{ let __nm_s = a0.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_35 = x_30;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_31: Arc<String>;
let mut t_32: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_33: Arc<String>;
let mut t_34: Tstrata_types_Json;
v_31 = __f0;
t_32 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_33 = k_strata_kernel_json_types_UiAction_c921e25c_kc751725b();
t_34 = k_strata_kernel_json_str_a5e0b490(v_31);
r_35 = k_std_map_insert_a965dc39_u(t_32, x_30, t_33, t_34);
}
_ => {
__nm_trap();
}
}
}
x_36 = r_35;
t_37 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_38 = k_strata_kernel_json_types_UiAction_c921e25c_k43fc000b();
t_39 = k_strata_kernel_json_types_UiOutcome_c6855db9(a0.f_7);
x_40 = k_std_map_insert_a965dc39_u(t_37, x_36, t_38, t_39);
t_41 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_42 = k_strata_kernel_json_types_UiAction_c921e25c_k736ffe46();
t_43 = k_strata_kernel_json_types_UiErrorDisplay_97699ecb(a0.f_8);
x_44 = k_std_map_insert_a965dc39_u(t_41, x_40, t_42, t_43);
{ let __nm_s = a0.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3624ff86::C0 => {
r_49 = x_44;
}
__nm_Tstd_Option_3624ff86::C1(__f0) => {
let mut v_45: Tstrata_types_UiWhenRefused;
let mut t_46: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_47: Arc<String>;
let mut t_48: Tstrata_types_Json;
v_45 = __f0;
t_46 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_47 = k_strata_kernel_json_types_UiAction_c921e25c_k57bd7d5f();
t_48 = k_strata_kernel_json_types_UiWhenRefused_851389c3(v_45);
r_49 = k_std_map_insert_a965dc39_u(t_46, x_44, t_47, t_48);
}
_ => {
__nm_trap();
}
}
}
x_50 = r_49;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_50)) };
}

fn k_strata_kernel_json_types_UiAction_c921e25c_k167c918b__nm_init() -> Arc<String> {
return Arc::new(String::from("operation"));
}

pub fn k_strata_kernel_json_types_UiAction_c921e25c_k167c918b() -> Arc<String> { __nm_konst(791136033820077701u64, "k_strata_kernel_json_types_UiAction_c921e25c_k167c918b", k_strata_kernel_json_types_UiAction_c921e25c_k167c918b__nm_init) }

fn k_strata_kernel_json_types_UiAction_c921e25c_k179e7700__nm_init() -> Arc<String> {
return Arc::new(String::from("screen"));
}

pub fn k_strata_kernel_json_types_UiAction_c921e25c_k179e7700() -> Arc<String> { __nm_konst(16739568955672745613u64, "k_strata_kernel_json_types_UiAction_c921e25c_k179e7700", k_strata_kernel_json_types_UiAction_c921e25c_k179e7700__nm_init) }

fn k_strata_kernel_json_types_UiAction_c921e25c_k43fc000b__nm_init() -> Arc<String> {
return Arc::new(String::from("on_success"));
}

pub fn k_strata_kernel_json_types_UiAction_c921e25c_k43fc000b() -> Arc<String> { __nm_konst(11302764775797817736u64, "k_strata_kernel_json_types_UiAction_c921e25c_k43fc000b", k_strata_kernel_json_types_UiAction_c921e25c_k43fc000b__nm_init) }

fn k_strata_kernel_json_types_UiAction_c921e25c_k57bd7d5f__nm_init() -> Arc<String> {
return Arc::new(String::from("when_refused"));
}

pub fn k_strata_kernel_json_types_UiAction_c921e25c_k57bd7d5f() -> Arc<String> { __nm_konst(15433460206152190049u64, "k_strata_kernel_json_types_UiAction_c921e25c_k57bd7d5f", k_strata_kernel_json_types_UiAction_c921e25c_k57bd7d5f__nm_init) }

fn k_strata_kernel_json_types_UiAction_c921e25c_k58db4e25__nm_init() -> Arc<String> {
return Arc::new(String::from("form"));
}

pub fn k_strata_kernel_json_types_UiAction_c921e25c_k58db4e25() -> Arc<String> { __nm_konst(14166531893775699861u64, "k_strata_kernel_json_types_UiAction_c921e25c_k58db4e25", k_strata_kernel_json_types_UiAction_c921e25c_k58db4e25__nm_init) }

fn k_strata_kernel_json_types_UiAction_c921e25c_k736ffe46__nm_init() -> Arc<String> {
return Arc::new(String::from("on_error"));
}

pub fn k_strata_kernel_json_types_UiAction_c921e25c_k736ffe46() -> Arc<String> { __nm_konst(16743133148701834304u64, "k_strata_kernel_json_types_UiAction_c921e25c_k736ffe46", k_strata_kernel_json_types_UiAction_c921e25c_k736ffe46__nm_init) }

fn k_strata_kernel_json_types_UiAction_c921e25c_kc751725b__nm_init() -> Arc<String> {
return Arc::new(String::from("confirm"));
}

pub fn k_strata_kernel_json_types_UiAction_c921e25c_kc751725b() -> Arc<String> { __nm_konst(10464736057423761803u64, "k_strata_kernel_json_types_UiAction_c921e25c_kc751725b", k_strata_kernel_json_types_UiAction_c921e25c_kc751725b__nm_init) }

fn k_strata_kernel_json_types_UiAction_c921e25c_kca61c903__nm_init() -> Arc<String> {
return Arc::new(String::from("arguments"));
}

pub fn k_strata_kernel_json_types_UiAction_c921e25c_kca61c903() -> Arc<String> { __nm_konst(14138148344321835557u64, "k_strata_kernel_json_types_UiAction_c921e25c_kca61c903", k_strata_kernel_json_types_UiAction_c921e25c_kca61c903__nm_init) }

fn k_strata_kernel_json_types_UiAction_c921e25c_kceeec073__nm_init() -> Arc<String> {
return Arc::new(String::from("label"));
}

pub fn k_strata_kernel_json_types_UiAction_c921e25c_kceeec073() -> Arc<String> { __nm_konst(8744263086144803442u64, "k_strata_kernel_json_types_UiAction_c921e25c_kceeec073", k_strata_kernel_json_types_UiAction_c921e25c_kceeec073__nm_init) }

fn k_strata_kernel_json_types_UiAction_c921e25c_ke0776a8a__nm_init() -> Arc<String> {
return Arc::new(String::from("row"));
}

pub fn k_strata_kernel_json_types_UiAction_c921e25c_ke0776a8a() -> Arc<String> { __nm_konst(6321465917398594682u64, "k_strata_kernel_json_types_UiAction_c921e25c_ke0776a8a", k_strata_kernel_json_types_UiAction_c921e25c_ke0776a8a__nm_init) }

pub fn k_strata_kernel_json_types_UiAuth_d0fd9064(mut a0: Tstrata_types_UiAuth) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiAuth::C0 => {
r_0 = k_strata_kernel_json_types_UiAuth_d0fd9064_kd6df26c2();
}
__nm_Tstrata_types_UiAuth::C1 => {
r_0 = k_strata_kernel_json_types_UiAuth_d0fd9064_k1f7d9711();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_json_types_UiAuth_d0fd9064_k1f7d9711__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("session")))) };
}

pub fn k_strata_kernel_json_types_UiAuth_d0fd9064_k1f7d9711() -> Tstrata_types_Json { __nm_konst(13523193669577965953u64, "k_strata_kernel_json_types_UiAuth_d0fd9064_k1f7d9711", k_strata_kernel_json_types_UiAuth_d0fd9064_k1f7d9711__nm_init) }

fn k_strata_kernel_json_types_UiAuth_d0fd9064_kd6df26c2__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("anyone")))) };
}

pub fn k_strata_kernel_json_types_UiAuth_d0fd9064_kd6df26c2() -> Tstrata_types_Json { __nm_konst(17755933785169271766u64, "k_strata_kernel_json_types_UiAuth_d0fd9064_kd6df26c2", k_strata_kernel_json_types_UiAuth_d0fd9064_kd6df26c2__nm_init) }

pub fn k_strata_kernel_json_types_UiControl_f0589c92(mut a0: Tstrata_types_UiControl) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiControl::C0 => {
r_0 = k_strata_kernel_json_types_UiControl_f0589c92_k419f4fd4();
}
__nm_Tstrata_types_UiControl::C1 => {
r_0 = k_strata_kernel_json_types_UiControl_f0589c92_k6c93a46c();
}
__nm_Tstrata_types_UiControl::C2 => {
r_0 = k_strata_kernel_json_types_UiControl_f0589c92_k25127f0b();
}
__nm_Tstrata_types_UiControl::C3 => {
r_0 = k_strata_kernel_json_types_UiControl_f0589c92_k8167af36();
}
__nm_Tstrata_types_UiControl::C4 => {
r_0 = k_strata_kernel_json_types_UiControl_f0589c92_kad465e8d();
}
__nm_Tstrata_types_UiControl::C5 => {
r_0 = k_strata_kernel_json_types_UiControl_f0589c92_k9177bf13();
}
__nm_Tstrata_types_UiControl::C6 => {
r_0 = k_strata_kernel_json_types_UiControl_f0589c92_k31de7829();
}
__nm_Tstrata_types_UiControl::C7 => {
r_0 = k_strata_kernel_json_types_UiControl_f0589c92_kbea10268();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_json_types_UiControl_f0589c92_k25127f0b__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("password")))) };
}

pub fn k_strata_kernel_json_types_UiControl_f0589c92_k25127f0b() -> Tstrata_types_Json { __nm_konst(13425481912841757125u64, "k_strata_kernel_json_types_UiControl_f0589c92_k25127f0b", k_strata_kernel_json_types_UiControl_f0589c92_k25127f0b__nm_init) }

fn k_strata_kernel_json_types_UiControl_f0589c92_k31de7829__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("date")))) };
}

pub fn k_strata_kernel_json_types_UiControl_f0589c92_k31de7829() -> Tstrata_types_Json { __nm_konst(13173956855348565916u64, "k_strata_kernel_json_types_UiControl_f0589c92_k31de7829", k_strata_kernel_json_types_UiControl_f0589c92_k31de7829__nm_init) }

fn k_strata_kernel_json_types_UiControl_f0589c92_k419f4fd4__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("text")))) };
}

pub fn k_strata_kernel_json_types_UiControl_f0589c92_k419f4fd4() -> Tstrata_types_Json { __nm_konst(7879066846948521590u64, "k_strata_kernel_json_types_UiControl_f0589c92_k419f4fd4", k_strata_kernel_json_types_UiControl_f0589c92_k419f4fd4__nm_init) }

fn k_strata_kernel_json_types_UiControl_f0589c92_k6c93a46c__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("textarea")))) };
}

pub fn k_strata_kernel_json_types_UiControl_f0589c92_k6c93a46c() -> Tstrata_types_Json { __nm_konst(3714479677073054495u64, "k_strata_kernel_json_types_UiControl_f0589c92_k6c93a46c", k_strata_kernel_json_types_UiControl_f0589c92_k6c93a46c__nm_init) }

fn k_strata_kernel_json_types_UiControl_f0589c92_k8167af36__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("checkbox")))) };
}

pub fn k_strata_kernel_json_types_UiControl_f0589c92_k8167af36() -> Tstrata_types_Json { __nm_konst(3489253148454261488u64, "k_strata_kernel_json_types_UiControl_f0589c92_k8167af36", k_strata_kernel_json_types_UiControl_f0589c92_k8167af36__nm_init) }

fn k_strata_kernel_json_types_UiControl_f0589c92_k9177bf13__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("radio")))) };
}

pub fn k_strata_kernel_json_types_UiControl_f0589c92_k9177bf13() -> Tstrata_types_Json { __nm_konst(2126548010374621644u64, "k_strata_kernel_json_types_UiControl_f0589c92_k9177bf13", k_strata_kernel_json_types_UiControl_f0589c92_k9177bf13__nm_init) }

fn k_strata_kernel_json_types_UiControl_f0589c92_kad465e8d__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("select")))) };
}

pub fn k_strata_kernel_json_types_UiControl_f0589c92_kad465e8d() -> Tstrata_types_Json { __nm_konst(8085002740726590181u64, "k_strata_kernel_json_types_UiControl_f0589c92_kad465e8d", k_strata_kernel_json_types_UiControl_f0589c92_kad465e8d__nm_init) }

fn k_strata_kernel_json_types_UiControl_f0589c92_kbea10268__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("number")))) };
}

pub fn k_strata_kernel_json_types_UiControl_f0589c92_kbea10268() -> Tstrata_types_Json { __nm_konst(9293230421737995810u64, "k_strata_kernel_json_types_UiControl_f0589c92_kbea10268", k_strata_kernel_json_types_UiControl_f0589c92_kbea10268__nm_init) }

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd(mut a0: Tstrata_types_UiDisplayType) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiDisplayType::C0 => {
r_0 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k6ed90de9();
}
__nm_Tstrata_types_UiDisplayType::C1 => {
r_0 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kc1de29bb();
}
__nm_Tstrata_types_UiDisplayType::C2 => {
r_0 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k37c595b1();
}
__nm_Tstrata_types_UiDisplayType::C3 => {
r_0 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k90b9c49a();
}
__nm_Tstrata_types_UiDisplayType::C4 => {
r_0 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd_ke382b0b6();
}
__nm_Tstrata_types_UiDisplayType::C5 => {
r_0 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kd75036f0();
}
__nm_Tstrata_types_UiDisplayType::C6 => {
r_0 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k27ffbda6();
}
__nm_Tstrata_types_UiDisplayType::C7 => {
r_0 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k4a5cf5f2();
}
__nm_Tstrata_types_UiDisplayType::C8 => {
r_0 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k9d02c3d4();
}
__nm_Tstrata_types_UiDisplayType::C9 => {
r_0 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kcfa002db();
}
__nm_Tstrata_types_UiDisplayType::C10 => {
r_0 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kbadc0bfd();
}
__nm_Tstrata_types_UiDisplayType::C11 => {
r_0 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k9c55d90d();
}
__nm_Tstrata_types_UiDisplayType::C12 => {
r_0 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k6530faf0();
}
__nm_Tstrata_types_UiDisplayType::C13 => {
r_0 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kdfb3a674();
}
__nm_Tstrata_types_UiDisplayType::C14 => {
r_0 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kc01e35a8();
}
__nm_Tstrata_types_UiDisplayType::C15 => {
r_0 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k6b55708b();
}
__nm_Tstrata_types_UiDisplayType::C16 => {
r_0 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd_ka896f413();
}
__nm_Tstrata_types_UiDisplayType::C17 => {
r_0 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kc6d4961d();
}
__nm_Tstrata_types_UiDisplayType::C18 => {
r_0 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k623653c1();
}
__nm_Tstrata_types_UiDisplayType::C19 => {
r_0 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd_ke0f7d55d();
}
__nm_Tstrata_types_UiDisplayType::C20 => {
r_0 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kfa0fe16f();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k27ffbda6__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("number")))) };
}

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k27ffbda6() -> Tstrata_types_Json { __nm_konst(6937499431913429099u64, "k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k27ffbda6", k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k27ffbda6__nm_init) }

fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k37c595b1__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("datetime")))) };
}

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k37c595b1() -> Tstrata_types_Json { __nm_konst(13400261156396190725u64, "k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k37c595b1", k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k37c595b1__nm_init) }

fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k4a5cf5f2__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("money")))) };
}

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k4a5cf5f2() -> Tstrata_types_Json { __nm_konst(7898061756607866527u64, "k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k4a5cf5f2", k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k4a5cf5f2__nm_init) }

fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k623653c1__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("url")))) };
}

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k623653c1() -> Tstrata_types_Json { __nm_konst(17594752699891760631u64, "k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k623653c1", k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k623653c1__nm_init) }

fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k6530faf0__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("person")))) };
}

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k6530faf0() -> Tstrata_types_Json { __nm_konst(12837850020714033325u64, "k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k6530faf0", k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k6530faf0__nm_init) }

fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k6b55708b__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("tags")))) };
}

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k6b55708b() -> Tstrata_types_Json { __nm_konst(8453784466587406465u64, "k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k6b55708b", k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k6b55708b__nm_init) }

fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k6ed90de9__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("text")))) };
}

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k6ed90de9() -> Tstrata_types_Json { __nm_konst(14012251907566757664u64, "k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k6ed90de9", k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k6ed90de9__nm_init) }

fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k90b9c49a__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("date")))) };
}

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k90b9c49a() -> Tstrata_types_Json { __nm_konst(8675174036168171449u64, "k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k90b9c49a", k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k90b9c49a__nm_init) }

fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k9c55d90d__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("choice")))) };
}

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k9c55d90d() -> Tstrata_types_Json { __nm_konst(2504672834815580066u64, "k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k9c55d90d", k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k9c55d90d__nm_init) }

fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k9d02c3d4__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("percent")))) };
}

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k9d02c3d4() -> Tstrata_types_Json { __nm_konst(3652853187073073294u64, "k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k9d02c3d4", k_strata_kernel_json_types_UiDisplayType_d7ad53bd_k9d02c3d4__nm_init) }

fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_ka896f413__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("language")))) };
}

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_ka896f413() -> Tstrata_types_Json { __nm_konst(9426661619770529292u64, "k_strata_kernel_json_types_UiDisplayType_d7ad53bd_ka896f413", k_strata_kernel_json_types_UiDisplayType_d7ad53bd_ka896f413__nm_init) }

fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kbadc0bfd__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("status")))) };
}

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kbadc0bfd() -> Tstrata_types_Json { __nm_konst(2776802508868569705u64, "k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kbadc0bfd", k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kbadc0bfd__nm_init) }

fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kc01e35a8__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("references")))) };
}

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kc01e35a8() -> Tstrata_types_Json { __nm_konst(18375208605935858950u64, "k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kc01e35a8", k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kc01e35a8__nm_init) }

fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kc1de29bb__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("rich-text")))) };
}

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kc1de29bb() -> Tstrata_types_Json { __nm_konst(14996635940947715774u64, "k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kc1de29bb", k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kc1de29bb__nm_init) }

fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kc6d4961d__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("media")))) };
}

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kc6d4961d() -> Tstrata_types_Json { __nm_konst(233661636483841896u64, "k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kc6d4961d", k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kc6d4961d__nm_init) }

fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kcfa002db__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("boolean")))) };
}

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kcfa002db() -> Tstrata_types_Json { __nm_konst(5167264029223504858u64, "k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kcfa002db", k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kcfa002db__nm_init) }

fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kd75036f0__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("count")))) };
}

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kd75036f0() -> Tstrata_types_Json { __nm_konst(12022960058504798140u64, "k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kd75036f0", k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kd75036f0__nm_init) }

fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kdfb3a674__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("reference")))) };
}

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kdfb3a674() -> Tstrata_types_Json { __nm_konst(16430862269671362263u64, "k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kdfb3a674", k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kdfb3a674__nm_init) }

fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_ke0f7d55d__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("email")))) };
}

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_ke0f7d55d() -> Tstrata_types_Json { __nm_konst(109883795622469928u64, "k_strata_kernel_json_types_UiDisplayType_d7ad53bd_ke0f7d55d", k_strata_kernel_json_types_UiDisplayType_d7ad53bd_ke0f7d55d__nm_init) }

fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_ke382b0b6__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("duration")))) };
}

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_ke382b0b6() -> Tstrata_types_Json { __nm_konst(9941332121278144423u64, "k_strata_kernel_json_types_UiDisplayType_d7ad53bd_ke382b0b6", k_strata_kernel_json_types_UiDisplayType_d7ad53bd_ke382b0b6__nm_init) }

fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kfa0fe16f__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("code")))) };
}

pub fn k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kfa0fe16f() -> Tstrata_types_Json { __nm_konst(6143081776084525267u64, "k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kfa0fe16f", k_strata_kernel_json_types_UiDisplayType_d7ad53bd_kfa0fe16f__nm_init) }

pub fn k_strata_kernel_json_types_UiErrorDisplay_97699ecb(mut a0: Tstrata_types_UiErrorDisplay) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiErrorDisplay::C0 => {
r_0 = k_strata_kernel_json_types_UiErrorDisplay_97699ecb_kdc381e58();
}
__nm_Tstrata_types_UiErrorDisplay::C1 => {
r_0 = k_strata_kernel_json_types_UiErrorDisplay_97699ecb_k1c1ef653();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_json_types_UiErrorDisplay_97699ecb_k1c1ef653__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("toast")))) };
}

pub fn k_strata_kernel_json_types_UiErrorDisplay_97699ecb_k1c1ef653() -> Tstrata_types_Json { __nm_konst(6917140633225435116u64, "k_strata_kernel_json_types_UiErrorDisplay_97699ecb_k1c1ef653", k_strata_kernel_json_types_UiErrorDisplay_97699ecb_k1c1ef653__nm_init) }

fn k_strata_kernel_json_types_UiErrorDisplay_97699ecb_kdc381e58__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("inline")))) };
}

pub fn k_strata_kernel_json_types_UiErrorDisplay_97699ecb_kdc381e58() -> Tstrata_types_Json { __nm_konst(8090753508854651806u64, "k_strata_kernel_json_types_UiErrorDisplay_97699ecb_kdc381e58", k_strata_kernel_json_types_UiErrorDisplay_97699ecb_kdc381e58__nm_init) }

pub fn k_strata_kernel_json_types_UiErrorField_e24e87bc(mut a0: Tstrata_types_UiErrorField) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiErrorField::C0 => {
r_0 = k_strata_kernel_json_types_UiErrorField_e24e87bc_k32a73686();
}
__nm_Tstrata_types_UiErrorField::C1 => {
r_0 = k_strata_kernel_json_types_UiErrorField_e24e87bc_kbe521b37();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_json_types_UiErrorField_e24e87bc_k32a73686__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("name")))) };
}

pub fn k_strata_kernel_json_types_UiErrorField_e24e87bc_k32a73686() -> Tstrata_types_Json { __nm_konst(975736496280644848u64, "k_strata_kernel_json_types_UiErrorField_e24e87bc_k32a73686", k_strata_kernel_json_types_UiErrorField_e24e87bc_k32a73686__nm_init) }

fn k_strata_kernel_json_types_UiErrorField_e24e87bc_kbe521b37__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("prefix")))) };
}

pub fn k_strata_kernel_json_types_UiErrorField_e24e87bc_kbe521b37() -> Tstrata_types_Json { __nm_konst(6388049151134934098u64, "k_strata_kernel_json_types_UiErrorField_e24e87bc_kbe521b37", k_strata_kernel_json_types_UiErrorField_e24e87bc_kbe521b37__nm_init) }

pub fn k_strata_kernel_json_types_UiErrorMessage_2d82e2c1(mut a0: Tstrata_types_UiErrorMessage) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Arc<String>;
let mut t_3: Tstrata_types_Json;
let mut x_4: Tstd_Map_3e2222ea;
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_6: Arc<String>;
let mut t_7: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_8: Tstrata_types_Json;
let mut x_9: Tstd_Map_3e2222ea;
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_11: Arc<String>;
let mut t_12: Tstrata_types_Json;
let mut x_13: Tstd_Map_3e2222ea;
let mut r_18: Tstd_Map_3e2222ea;
let mut x_19: Tstd_Map_3e2222ea;
let mut r_24: Tstd_Map_3e2222ea;
let mut x_25: Tstd_Map_3e2222ea;
let mut t_26: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_27: Arc<String>;
let mut t_28: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_29: Tstrata_types_Json;
let mut x_30: Tstd_Map_3e2222ea;
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_k3a723946();
t_3 = k_strata_kernel_json_types_UiErrorOn_42412ff3(a0.f_0);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_3);
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_kf5e308dd();
t_7 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_8 = k_strata_kernel_json_array_fdd6fec1_u(t_7, a0.f_1);
x_9 = k_std_map_insert_a965dc39_u(t_5, x_4, t_6, t_8);
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_ke632d4fa();
t_12 = k_strata_kernel_json_str_a5e0b490(a0.f_2);
x_13 = k_std_map_insert_a965dc39_u(t_10, x_9, t_11, t_12);
{ let __nm_s = a0.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_18 = x_13;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_14: Arc<String>;
let mut t_15: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_16: Arc<String>;
let mut t_17: Tstrata_types_Json;
v_14 = __f0;
t_15 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_16 = k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_k1e847141();
t_17 = k_strata_kernel_json_str_a5e0b490(v_14);
r_18 = k_std_map_insert_a965dc39_u(t_15, x_13, t_16, t_17);
}
_ => {
__nm_trap();
}
}
}
x_19 = r_18;
{ let __nm_s = a0.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d20b2e08::C0 => {
r_24 = x_19;
}
__nm_Tstd_Option_d20b2e08::C1(__f0) => {
let mut v_20: Tstrata_types_UiErrorField;
let mut t_21: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_22: Arc<String>;
let mut t_23: Tstrata_types_Json;
v_20 = __f0;
t_21 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_22 = k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_k99a479a9();
t_23 = k_strata_kernel_json_types_UiErrorField_e24e87bc(v_20);
r_24 = k_std_map_insert_a965dc39_u(t_21, x_19, t_22, t_23);
}
_ => {
__nm_trap();
}
}
}
x_25 = r_24;
t_26 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_27 = k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_kd65d16ef();
t_28 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_29 = k_strata_kernel_json_array_fdd6fec1_u(t_28, a0.f_5);
x_30 = k_std_map_insert_a965dc39_u(t_26, x_25, t_27, t_29);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_30)) };
}

fn k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_k1e847141__nm_init() -> Arc<String> {
return Arc::new(String::from("fallback"));
}

pub fn k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_k1e847141() -> Arc<String> { __nm_konst(5215113974505904369u64, "k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_k1e847141", k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_k1e847141__nm_init) }

fn k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_k3a723946__nm_init() -> Arc<String> {
return Arc::new(String::from("on"));
}

pub fn k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_k3a723946() -> Arc<String> { __nm_konst(8522299102104942712u64, "k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_k3a723946", k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_k3a723946__nm_init) }

fn k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_k99a479a9__nm_init() -> Arc<String> {
return Arc::new(String::from("field"));
}

pub fn k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_k99a479a9() -> Arc<String> { __nm_konst(15693774894540583253u64, "k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_k99a479a9", k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_k99a479a9__nm_init) }

fn k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_kd65d16ef__nm_init() -> Arc<String> {
return Arc::new(String::from("applies_to"));
}

pub fn k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_kd65d16ef() -> Arc<String> { __nm_konst(6184394520655860710u64, "k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_kd65d16ef", k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_kd65d16ef__nm_init) }

fn k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_ke632d4fa__nm_init() -> Arc<String> {
return Arc::new(String::from("text"));
}

pub fn k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_ke632d4fa() -> Arc<String> { __nm_konst(4342806147362962045u64, "k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_ke632d4fa", k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_ke632d4fa__nm_init) }

fn k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_kf5e308dd__nm_init() -> Arc<String> {
return Arc::new(String::from("kinds"));
}

pub fn k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_kf5e308dd() -> Arc<String> { __nm_konst(12866426068735478344u64, "k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_kf5e308dd", k_strata_kernel_json_types_UiErrorMessage_2d82e2c1_kf5e308dd__nm_init) }

pub fn k_strata_kernel_json_types_UiErrorOn_42412ff3(mut a0: Tstrata_types_UiErrorOn) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiErrorOn::C0 => {
r_0 = k_strata_kernel_json_types_UiErrorOn_42412ff3_k6f79cc33();
}
__nm_Tstrata_types_UiErrorOn::C1 => {
r_0 = k_strata_kernel_json_types_UiErrorOn_42412ff3_ka3cd4e0c();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_json_types_UiErrorOn_42412ff3_k6f79cc33__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("check")))) };
}

pub fn k_strata_kernel_json_types_UiErrorOn_42412ff3_k6f79cc33() -> Tstrata_types_Json { __nm_konst(10550384774208410190u64, "k_strata_kernel_json_types_UiErrorOn_42412ff3_k6f79cc33", k_strata_kernel_json_types_UiErrorOn_42412ff3_k6f79cc33__nm_init) }

fn k_strata_kernel_json_types_UiErrorOn_42412ff3_ka3cd4e0c__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("error")))) };
}

pub fn k_strata_kernel_json_types_UiErrorOn_42412ff3_ka3cd4e0c() -> Tstrata_types_Json { __nm_konst(17203441543448464245u64, "k_strata_kernel_json_types_UiErrorOn_42412ff3_ka3cd4e0c", k_strata_kernel_json_types_UiErrorOn_42412ff3_ka3cd4e0c__nm_init) }

pub fn k_strata_kernel_json_types_UiField_0eabdfca(mut a0: Tstrata_types_UiField) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Arc<String>;
let mut t_3: Tstrata_types_Json;
let mut x_4: Tstd_Map_3e2222ea;
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_6: Arc<String>;
let mut t_7: Tstrata_types_Json;
let mut x_8: Tstd_Map_3e2222ea;
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_10: Arc<String>;
let mut t_11: Tstrata_types_Json;
let mut x_12: Tstd_Map_3e2222ea;
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_14: Arc<String>;
let mut t_15: Tstrata_types_Json;
let mut x_16: Tstd_Map_3e2222ea;
let mut r_22: Tstd_Map_3e2222ea;
let mut x_23: Tstd_Map_3e2222ea;
let mut r_28: Tstd_Map_3e2222ea;
let mut x_29: Tstd_Map_3e2222ea;
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_UiField_0eabdfca_k4b2e244e();
t_3 = k_strata_kernel_json_str_a5e0b490(a0.f_0);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_3);
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_UiField_0eabdfca_k531432f7();
t_7 = k_strata_kernel_json_str_a5e0b490(a0.f_1);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, t_6, t_7);
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_10 = k_strata_kernel_json_types_UiField_0eabdfca_k4812b52a();
t_11 = k_strata_kernel_json_str_a5e0b490(a0.f_2);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, t_10, t_11);
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_14 = k_strata_kernel_json_types_UiField_0eabdfca_kb24d6a03();
t_15 = k_strata_kernel_json_types_UiControl_f0589c92(a0.f_3);
x_16 = k_std_map_insert_a965dc39_u(t_13, x_12, t_14, t_15);
{ let __nm_s = a0.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7b468963::C0 => {
r_22 = x_16;
}
__nm_Tstd_Option_7b468963::C1(__f0) => {
let mut v_17: Arc<Vec<Tstrata_types_UiOption>>;
let mut t_18: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_19: Arc<String>;
let mut t_20: Arc<dyn Fn(Tstrata_types_UiOption) -> Tstrata_types_Json>;
let mut t_21: Tstrata_types_Json;
v_17 = __f0;
t_18 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_19 = k_strata_kernel_json_types_UiField_0eabdfca_k920319d3();
t_20 = { (Arc::new(move |_a0: Tstrata_types_UiOption| -> Tstrata_types_Json { k_strata_kernel_json_types_UiOption_bc1df152(_a0) }) as Arc<dyn Fn(Tstrata_types_UiOption) -> Tstrata_types_Json>) };
t_21 = k_strata_kernel_json_array_496eba6b_u(t_20, v_17);
r_22 = k_std_map_insert_a965dc39_u(t_18, x_16, t_19, t_21);
}
_ => {
__nm_trap();
}
}
}
x_23 = r_22;
{ let __nm_s = a0.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_28 = x_23;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
let mut v_24: u8;
let mut t_25: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_26: Arc<String>;
let mut t_27: Tstrata_types_Json;
v_24 = __f0;
t_25 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_26 = k_strata_kernel_json_types_UiField_0eabdfca_k054e8814();
t_27 = k_strata_kernel_json_bool_34b91b0e(v_24);
r_28 = k_std_map_insert_a965dc39_u(t_25, x_23, t_26, t_27);
}
_ => {
__nm_trap();
}
}
}
x_29 = r_28;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_29)) };
}

fn k_strata_kernel_json_types_UiField_0eabdfca_k054e8814__nm_init() -> Arc<String> {
return Arc::new(String::from("trim"));
}

pub fn k_strata_kernel_json_types_UiField_0eabdfca_k054e8814() -> Arc<String> { __nm_konst(2884003182027024471u64, "k_strata_kernel_json_types_UiField_0eabdfca_k054e8814", k_strata_kernel_json_types_UiField_0eabdfca_k054e8814__nm_init) }

fn k_strata_kernel_json_types_UiField_0eabdfca_k4812b52a__nm_init() -> Arc<String> {
return Arc::new(String::from("label"));
}

pub fn k_strata_kernel_json_types_UiField_0eabdfca_k4812b52a() -> Arc<String> { __nm_konst(7420595016445139932u64, "k_strata_kernel_json_types_UiField_0eabdfca_k4812b52a", k_strata_kernel_json_types_UiField_0eabdfca_k4812b52a__nm_init) }

fn k_strata_kernel_json_types_UiField_0eabdfca_k4b2e244e__nm_init() -> Arc<String> {
return Arc::new(String::from("name"));
}

pub fn k_strata_kernel_json_types_UiField_0eabdfca_k4b2e244e() -> Arc<String> { __nm_konst(5205652382390860985u64, "k_strata_kernel_json_types_UiField_0eabdfca_k4b2e244e", k_strata_kernel_json_types_UiField_0eabdfca_k4b2e244e__nm_init) }

fn k_strata_kernel_json_types_UiField_0eabdfca_k531432f7__nm_init() -> Arc<String> {
return Arc::new(String::from("input"));
}

pub fn k_strata_kernel_json_types_UiField_0eabdfca_k531432f7() -> Arc<String> { __nm_konst(17810663149526034612u64, "k_strata_kernel_json_types_UiField_0eabdfca_k531432f7", k_strata_kernel_json_types_UiField_0eabdfca_k531432f7__nm_init) }

fn k_strata_kernel_json_types_UiField_0eabdfca_k920319d3__nm_init() -> Arc<String> {
return Arc::new(String::from("options"));
}

pub fn k_strata_kernel_json_types_UiField_0eabdfca_k920319d3() -> Arc<String> { __nm_konst(13801536151740392460u64, "k_strata_kernel_json_types_UiField_0eabdfca_k920319d3", k_strata_kernel_json_types_UiField_0eabdfca_k920319d3__nm_init) }

fn k_strata_kernel_json_types_UiField_0eabdfca_kb24d6a03__nm_init() -> Arc<String> {
return Arc::new(String::from("control"));
}

pub fn k_strata_kernel_json_types_UiField_0eabdfca_kb24d6a03() -> Arc<String> { __nm_konst(12932946539280918442u64, "k_strata_kernel_json_types_UiField_0eabdfca_kb24d6a03", k_strata_kernel_json_types_UiField_0eabdfca_kb24d6a03__nm_init) }

pub fn k_strata_kernel_json_types_UiForm_3b7013e9(mut a0: Tstrata_types_UiForm) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Arc<String>;
let mut t_3: Tstrata_types_Json;
let mut x_4: Tstd_Map_3e2222ea;
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_6: Arc<String>;
let mut t_7: Tstrata_types_Json;
let mut x_8: Tstd_Map_3e2222ea;
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_10: Arc<String>;
let mut t_11: Arc<dyn Fn(Tstrata_types_UiField) -> Tstrata_types_Json>;
let mut t_12: Tstrata_types_Json;
let mut x_13: Tstd_Map_3e2222ea;
let mut t_14: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_15: Arc<String>;
let mut t_16: Tstrata_types_Json;
let mut x_17: Tstd_Map_3e2222ea;
let mut t_18: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_19: Arc<String>;
let mut t_20: Tstrata_types_Json;
let mut x_21: Tstd_Map_3e2222ea;
let mut t_22: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_23: Arc<String>;
let mut t_24: Tstrata_types_Json;
let mut x_25: Tstd_Map_3e2222ea;
let mut r_32: Tstd_Map_3e2222ea;
let mut x_33: Tstd_Map_3e2222ea;
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_UiForm_3b7013e9_kb49516c5();
t_3 = k_strata_kernel_json_str_a5e0b490(a0.f_0);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_3);
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_UiForm_3b7013e9_k4c440f7c();
t_7 = k_strata_kernel_json_types_TenantOperation_7d0fdbff(a0.f_1);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, t_6, t_7);
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_10 = k_strata_kernel_json_types_UiForm_3b7013e9_k00cdbc38();
t_11 = { (Arc::new(move |_a0: Tstrata_types_UiField| -> Tstrata_types_Json { k_strata_kernel_json_types_UiField_0eabdfca(_a0) }) as Arc<dyn Fn(Tstrata_types_UiField) -> Tstrata_types_Json>) };
t_12 = k_strata_kernel_json_array_592effdc_u(t_11, a0.f_2);
x_13 = k_std_map_insert_a965dc39_u(t_9, x_8, t_10, t_12);
t_14 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_15 = k_strata_kernel_json_types_UiForm_3b7013e9_k49b861a7();
t_16 = k_strata_kernel_json_str_a5e0b490(a0.f_3);
x_17 = k_std_map_insert_a965dc39_u(t_14, x_13, t_15, t_16);
t_18 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_19 = k_strata_kernel_json_types_UiForm_3b7013e9_k210b3823();
t_20 = k_strata_kernel_json_types_UiOutcome_c6855db9(a0.f_4);
x_21 = k_std_map_insert_a965dc39_u(t_18, x_17, t_19, t_20);
t_22 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_23 = k_strata_kernel_json_types_UiForm_3b7013e9_k401b72ac();
t_24 = k_strata_kernel_json_types_UiErrorDisplay_97699ecb(a0.f_5);
x_25 = k_std_map_insert_a965dc39_u(t_22, x_21, t_23, t_24);
{ let __nm_s = a0.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8bca4f8a::C0 => {
r_32 = x_25;
}
__nm_Tstd_Option_8bca4f8a::C1(__f0) => {
let mut v_26: Tstd_Map_f7883c28;
let mut t_27: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_28: Arc<String>;
let mut t_29: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_30: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_31: Tstrata_types_Json;
v_26 = __f0;
t_27 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_28 = k_strata_kernel_json_types_UiForm_3b7013e9_k389c2d3f();
t_29 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_30 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_31 = k_strata_kernel_json_map_d0e81648_u(t_29, t_30, v_26);
r_32 = k_std_map_insert_a965dc39_u(t_27, x_25, t_28, t_31);
}
_ => {
__nm_trap();
}
}
}
x_33 = r_32;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_33)) };
}

fn k_strata_kernel_json_types_UiForm_3b7013e9_k00cdbc38__nm_init() -> Arc<String> {
return Arc::new(String::from("fields"));
}

pub fn k_strata_kernel_json_types_UiForm_3b7013e9_k00cdbc38() -> Arc<String> { __nm_konst(1041765562631515999u64, "k_strata_kernel_json_types_UiForm_3b7013e9_k00cdbc38", k_strata_kernel_json_types_UiForm_3b7013e9_k00cdbc38__nm_init) }

fn k_strata_kernel_json_types_UiForm_3b7013e9_k210b3823__nm_init() -> Arc<String> {
return Arc::new(String::from("on_success"));
}

pub fn k_strata_kernel_json_types_UiForm_3b7013e9_k210b3823() -> Arc<String> { __nm_konst(7455605977552082061u64, "k_strata_kernel_json_types_UiForm_3b7013e9_k210b3823", k_strata_kernel_json_types_UiForm_3b7013e9_k210b3823__nm_init) }

fn k_strata_kernel_json_types_UiForm_3b7013e9_k389c2d3f__nm_init() -> Arc<String> {
return Arc::new(String::from("prefill"));
}

pub fn k_strata_kernel_json_types_UiForm_3b7013e9_k389c2d3f() -> Arc<String> { __nm_konst(3372852350290842877u64, "k_strata_kernel_json_types_UiForm_3b7013e9_k389c2d3f", k_strata_kernel_json_types_UiForm_3b7013e9_k389c2d3f__nm_init) }

fn k_strata_kernel_json_types_UiForm_3b7013e9_k401b72ac__nm_init() -> Arc<String> {
return Arc::new(String::from("on_error"));
}

pub fn k_strata_kernel_json_types_UiForm_3b7013e9_k401b72ac() -> Arc<String> { __nm_konst(9975504108479649359u64, "k_strata_kernel_json_types_UiForm_3b7013e9_k401b72ac", k_strata_kernel_json_types_UiForm_3b7013e9_k401b72ac__nm_init) }

fn k_strata_kernel_json_types_UiForm_3b7013e9_k49b861a7__nm_init() -> Arc<String> {
return Arc::new(String::from("submit_label"));
}

pub fn k_strata_kernel_json_types_UiForm_3b7013e9_k49b861a7() -> Arc<String> { __nm_konst(13876244019563114389u64, "k_strata_kernel_json_types_UiForm_3b7013e9_k49b861a7", k_strata_kernel_json_types_UiForm_3b7013e9_k49b861a7__nm_init) }

fn k_strata_kernel_json_types_UiForm_3b7013e9_k4c440f7c__nm_init() -> Arc<String> {
return Arc::new(String::from("operation"));
}

pub fn k_strata_kernel_json_types_UiForm_3b7013e9_k4c440f7c() -> Arc<String> { __nm_konst(9964872837891480863u64, "k_strata_kernel_json_types_UiForm_3b7013e9_k4c440f7c", k_strata_kernel_json_types_UiForm_3b7013e9_k4c440f7c__nm_init) }

fn k_strata_kernel_json_types_UiForm_3b7013e9_kb49516c5__nm_init() -> Arc<String> {
return Arc::new(String::from("screen"));
}

pub fn k_strata_kernel_json_types_UiForm_3b7013e9_kb49516c5() -> Arc<String> { __nm_konst(10354495005126111311u64, "k_strata_kernel_json_types_UiForm_3b7013e9_kb49516c5", k_strata_kernel_json_types_UiForm_3b7013e9_kb49516c5__nm_init) }

pub fn k_strata_kernel_json_types_UiLiveBinding_0cc94f30(mut a0: Tstrata_types_UiLiveBinding) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Arc<String>;
let mut t_3: Tstrata_types_Json;
let mut x_4: Tstd_Map_3e2222ea;
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_6: Arc<String>;
let mut t_7: Tstrata_types_Json;
let mut x_8: Tstd_Map_3e2222ea;
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_10: Arc<String>;
let mut t_11: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_12: Tstrata_types_Json;
let mut x_13: Tstd_Map_3e2222ea;
let mut t_14: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_15: Arc<String>;
let mut t_16: Tstrata_types_Json;
let mut x_17: Tstd_Map_3e2222ea;
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_UiLiveBinding_0cc94f30_k37eaa205();
t_3 = k_strata_kernel_json_str_a5e0b490(a0.f_0);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_3);
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_UiLiveBinding_0cc94f30_k15cf074c();
t_7 = k_strata_kernel_json_types_UiLiveEvent_413e86fc(a0.f_1);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, t_6, t_7);
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_10 = k_strata_kernel_json_types_UiLiveBinding_0cc94f30_k59c0e980();
t_11 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_12 = k_strata_kernel_json_array_fdd6fec1_u(t_11, a0.f_2);
x_13 = k_std_map_insert_a965dc39_u(t_9, x_8, t_10, t_12);
t_14 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_15 = k_strata_kernel_json_types_UiLiveBinding_0cc94f30_k9f58f064();
t_16 = k_strata_kernel_json_bool_34b91b0e(a0.f_3);
x_17 = k_std_map_insert_a965dc39_u(t_14, x_13, t_15, t_16);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_17)) };
}

fn k_strata_kernel_json_types_UiLiveBinding_0cc94f30_k15cf074c__nm_init() -> Arc<String> {
return Arc::new(String::from("event"));
}

pub fn k_strata_kernel_json_types_UiLiveBinding_0cc94f30_k15cf074c() -> Arc<String> { __nm_konst(7528865688255281220u64, "k_strata_kernel_json_types_UiLiveBinding_0cc94f30_k15cf074c", k_strata_kernel_json_types_UiLiveBinding_0cc94f30_k15cf074c__nm_init) }

fn k_strata_kernel_json_types_UiLiveBinding_0cc94f30_k37eaa205__nm_init() -> Arc<String> {
return Arc::new(String::from("screen"));
}

pub fn k_strata_kernel_json_types_UiLiveBinding_0cc94f30_k37eaa205() -> Arc<String> { __nm_konst(9187403962087384324u64, "k_strata_kernel_json_types_UiLiveBinding_0cc94f30_k37eaa205", k_strata_kernel_json_types_UiLiveBinding_0cc94f30_k37eaa205__nm_init) }

fn k_strata_kernel_json_types_UiLiveBinding_0cc94f30_k59c0e980__nm_init() -> Arc<String> {
return Arc::new(String::from("kinds"));
}

pub fn k_strata_kernel_json_types_UiLiveBinding_0cc94f30_k59c0e980() -> Arc<String> { __nm_konst(11984639820473386513u64, "k_strata_kernel_json_types_UiLiveBinding_0cc94f30_k59c0e980", k_strata_kernel_json_types_UiLiveBinding_0cc94f30_k59c0e980__nm_init) }

fn k_strata_kernel_json_types_UiLiveBinding_0cc94f30_k9f58f064__nm_init() -> Arc<String> {
return Arc::new(String::from("objects"));
}

pub fn k_strata_kernel_json_types_UiLiveBinding_0cc94f30_k9f58f064() -> Arc<String> { __nm_konst(15929132267259999873u64, "k_strata_kernel_json_types_UiLiveBinding_0cc94f30_k9f58f064", k_strata_kernel_json_types_UiLiveBinding_0cc94f30_k9f58f064__nm_init) }

pub fn k_strata_kernel_json_types_UiLiveEvent_413e86fc(mut a0: Tstrata_types_UiLiveEvent) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiLiveEvent::C0 => {
r_0 = k_strata_kernel_json_types_UiLiveEvent_413e86fc_keaf45e52();
}
__nm_Tstrata_types_UiLiveEvent::C1 => {
r_0 = k_strata_kernel_json_types_UiLiveEvent_413e86fc_k6d0ef821();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_json_types_UiLiveEvent_413e86fc_k6d0ef821__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("session-ended")))) };
}

pub fn k_strata_kernel_json_types_UiLiveEvent_413e86fc_k6d0ef821() -> Tstrata_types_Json { __nm_konst(12205679387294957099u64, "k_strata_kernel_json_types_UiLiveEvent_413e86fc_k6d0ef821", k_strata_kernel_json_types_UiLiveEvent_413e86fc_k6d0ef821__nm_init) }

fn k_strata_kernel_json_types_UiLiveEvent_413e86fc_keaf45e52__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("notice")))) };
}

pub fn k_strata_kernel_json_types_UiLiveEvent_413e86fc_keaf45e52() -> Tstrata_types_Json { __nm_konst(3115807566736285065u64, "k_strata_kernel_json_types_UiLiveEvent_413e86fc_keaf45e52", k_strata_kernel_json_types_UiLiveEvent_413e86fc_keaf45e52__nm_init) }

pub fn k_strata_kernel_json_types_UiOption_bc1df152(mut a0: Tstrata_types_UiOption) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Arc<String>;
let mut t_3: Tstrata_types_Json;
let mut x_4: Tstd_Map_3e2222ea;
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_6: Arc<String>;
let mut t_7: Tstrata_types_Json;
let mut x_8: Tstd_Map_3e2222ea;
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_UiOption_bc1df152_k568e602c();
t_3 = k_strata_kernel_json_str_a5e0b490(a0.f_0);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_3);
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_UiOption_bc1df152_ka5b9bdc4();
t_7 = k_strata_kernel_json_str_a5e0b490(a0.f_1);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, t_6, t_7);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_8)) };
}

fn k_strata_kernel_json_types_UiOption_bc1df152_k568e602c__nm_init() -> Arc<String> {
return Arc::new(String::from("value"));
}

pub fn k_strata_kernel_json_types_UiOption_bc1df152_k568e602c() -> Arc<String> { __nm_konst(1385819048866919416u64, "k_strata_kernel_json_types_UiOption_bc1df152_k568e602c", k_strata_kernel_json_types_UiOption_bc1df152_k568e602c__nm_init) }

fn k_strata_kernel_json_types_UiOption_bc1df152_ka5b9bdc4__nm_init() -> Arc<String> {
return Arc::new(String::from("label"));
}

pub fn k_strata_kernel_json_types_UiOption_bc1df152_ka5b9bdc4() -> Arc<String> { __nm_konst(8710003412587912461u64, "k_strata_kernel_json_types_UiOption_bc1df152_ka5b9bdc4", k_strata_kernel_json_types_UiOption_bc1df152_ka5b9bdc4__nm_init) }

pub fn k_strata_kernel_json_types_UiOutcome_c6855db9(mut a0: Tstrata_types_UiOutcome) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea;
let mut r_5: Tstd_Map_3e2222ea;
let mut x_6: Tstd_Map_3e2222ea;
let mut r_11: Tstd_Map_3e2222ea;
let mut x_12: Tstd_Map_3e2222ea;
x_0 = k_std_map_empty_0cbb3f3c();
{ let __nm_s = a0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_5 = x_0;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_1: Arc<String>;
let mut t_2: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_3: Arc<String>;
let mut t_4: Tstrata_types_Json;
v_1 = __f0;
t_2 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_3 = k_strata_kernel_json_types_UiOutcome_c6855db9_k66732d96();
t_4 = k_strata_kernel_json_str_a5e0b490(v_1);
r_5 = k_std_map_insert_a965dc39_u(t_2, x_0, t_3, t_4);
}
_ => {
__nm_trap();
}
}
}
x_6 = r_5;
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_11 = x_6;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_7: Arc<String>;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_9: Arc<String>;
let mut t_10: Tstrata_types_Json;
v_7 = __f0;
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_9 = k_strata_kernel_json_types_UiOutcome_c6855db9_k198890fc();
t_10 = k_strata_kernel_json_str_a5e0b490(v_7);
r_11 = k_std_map_insert_a965dc39_u(t_8, x_6, t_9, t_10);
}
_ => {
__nm_trap();
}
}
}
x_12 = r_11;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_12)) };
}

fn k_strata_kernel_json_types_UiOutcome_c6855db9_k198890fc__nm_init() -> Arc<String> {
return Arc::new(String::from("navigate"));
}

pub fn k_strata_kernel_json_types_UiOutcome_c6855db9_k198890fc() -> Arc<String> { __nm_konst(2301821988349961145u64, "k_strata_kernel_json_types_UiOutcome_c6855db9_k198890fc", k_strata_kernel_json_types_UiOutcome_c6855db9_k198890fc__nm_init) }

fn k_strata_kernel_json_types_UiOutcome_c6855db9_k66732d96__nm_init() -> Arc<String> {
return Arc::new(String::from("toast"));
}

pub fn k_strata_kernel_json_types_UiOutcome_c6855db9_k66732d96() -> Arc<String> { __nm_konst(17421437228171822325u64, "k_strata_kernel_json_types_UiOutcome_c6855db9_k66732d96", k_strata_kernel_json_types_UiOutcome_c6855db9_k66732d96__nm_init) }

pub fn k_strata_kernel_json_types_UiScreenKind_3d2e1db9(mut a0: Tstrata_types_UiScreenKind) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiScreenKind::C0 => {
r_0 = k_strata_kernel_json_types_UiScreenKind_3d2e1db9_k78c1012a();
}
__nm_Tstrata_types_UiScreenKind::C1 => {
r_0 = k_strata_kernel_json_types_UiScreenKind_3d2e1db9_k5af4270e();
}
__nm_Tstrata_types_UiScreenKind::C2 => {
r_0 = k_strata_kernel_json_types_UiScreenKind_3d2e1db9_k72af2e85();
}
__nm_Tstrata_types_UiScreenKind::C3 => {
r_0 = k_strata_kernel_json_types_UiScreenKind_3d2e1db9_k6f9fa88b();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_json_types_UiScreenKind_3d2e1db9_k5af4270e__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("detail")))) };
}

pub fn k_strata_kernel_json_types_UiScreenKind_3d2e1db9_k5af4270e() -> Tstrata_types_Json { __nm_konst(14160699077813948003u64, "k_strata_kernel_json_types_UiScreenKind_3d2e1db9_k5af4270e", k_strata_kernel_json_types_UiScreenKind_3d2e1db9_k5af4270e__nm_init) }

fn k_strata_kernel_json_types_UiScreenKind_3d2e1db9_k6f9fa88b__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("settings")))) };
}

pub fn k_strata_kernel_json_types_UiScreenKind_3d2e1db9_k6f9fa88b() -> Tstrata_types_Json { __nm_konst(2380224521923082611u64, "k_strata_kernel_json_types_UiScreenKind_3d2e1db9_k6f9fa88b", k_strata_kernel_json_types_UiScreenKind_3d2e1db9_k6f9fa88b__nm_init) }

fn k_strata_kernel_json_types_UiScreenKind_3d2e1db9_k72af2e85__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("editor")))) };
}

pub fn k_strata_kernel_json_types_UiScreenKind_3d2e1db9_k72af2e85() -> Tstrata_types_Json { __nm_konst(6855217653859005453u64, "k_strata_kernel_json_types_UiScreenKind_3d2e1db9_k72af2e85", k_strata_kernel_json_types_UiScreenKind_3d2e1db9_k72af2e85__nm_init) }

fn k_strata_kernel_json_types_UiScreenKind_3d2e1db9_k78c1012a__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("list")))) };
}

pub fn k_strata_kernel_json_types_UiScreenKind_3d2e1db9_k78c1012a() -> Tstrata_types_Json { __nm_konst(3307236931825009460u64, "k_strata_kernel_json_types_UiScreenKind_3d2e1db9_k78c1012a", k_strata_kernel_json_types_UiScreenKind_3d2e1db9_k78c1012a__nm_init) }

pub fn k_strata_kernel_json_types_UiScreen_94ceb609(mut a0: Tstrata_types_UiScreen) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Arc<String>;
let mut t_3: Tstrata_types_Json;
let mut x_4: Tstd_Map_3e2222ea;
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_6: Arc<String>;
let mut t_7: Tstrata_types_Json;
let mut x_8: Tstd_Map_3e2222ea;
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_10: Arc<String>;
let mut t_11: Tstrata_types_Json;
let mut x_12: Tstd_Map_3e2222ea;
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_14: Arc<String>;
let mut t_15: Tstrata_types_Json;
let mut x_16: Tstd_Map_3e2222ea;
let mut t_17: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_18: Arc<String>;
let mut t_19: Tstrata_types_Json;
let mut x_20: Tstd_Map_3e2222ea;
let mut t_21: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_22: Arc<String>;
let mut t_23: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_24: Tstrata_types_Json;
let mut x_25: Tstd_Map_3e2222ea;
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_types_UiScreen_94ceb609_kf272e691();
t_3 = k_strata_kernel_json_str_a5e0b490(a0.f_0);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_3);
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_json_types_UiScreen_94ceb609_k18101dc0();
t_7 = k_strata_kernel_json_types_ViewId_5a4298e2(a0.f_1);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, t_6, t_7);
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_10 = k_strata_kernel_json_types_UiScreen_94ceb609_k91a546c3();
t_11 = k_strata_kernel_json_str_a5e0b490(a0.f_2);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, t_10, t_11);
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_14 = k_strata_kernel_json_types_UiScreen_94ceb609_k32f3e8c4();
t_15 = k_strata_kernel_json_types_UiScreenKind_3d2e1db9(a0.f_3);
x_16 = k_std_map_insert_a965dc39_u(t_13, x_12, t_14, t_15);
t_17 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_18 = k_strata_kernel_json_types_UiScreen_94ceb609_kf06f5133();
t_19 = k_strata_kernel_json_types_UiAuth_d0fd9064(a0.f_4);
x_20 = k_std_map_insert_a965dc39_u(t_17, x_16, t_18, t_19);
t_21 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_22 = k_strata_kernel_json_types_UiScreen_94ceb609_ke2045ca4();
t_23 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_24 = k_strata_kernel_json_array_fdd6fec1_u(t_23, a0.f_5);
x_25 = k_std_map_insert_a965dc39_u(t_21, x_20, t_22, t_24);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_25)) };
}

fn k_strata_kernel_json_types_UiScreen_94ceb609_k18101dc0__nm_init() -> Arc<String> {
return Arc::new(String::from("view"));
}

pub fn k_strata_kernel_json_types_UiScreen_94ceb609_k18101dc0() -> Arc<String> { __nm_konst(3541552290089442957u64, "k_strata_kernel_json_types_UiScreen_94ceb609_k18101dc0", k_strata_kernel_json_types_UiScreen_94ceb609_k18101dc0__nm_init) }

fn k_strata_kernel_json_types_UiScreen_94ceb609_k32f3e8c4__nm_init() -> Arc<String> {
return Arc::new(String::from("kind"));
}

pub fn k_strata_kernel_json_types_UiScreen_94ceb609_k32f3e8c4() -> Arc<String> { __nm_konst(920963804466523883u64, "k_strata_kernel_json_types_UiScreen_94ceb609_k32f3e8c4", k_strata_kernel_json_types_UiScreen_94ceb609_k32f3e8c4__nm_init) }

fn k_strata_kernel_json_types_UiScreen_94ceb609_k91a546c3__nm_init() -> Arc<String> {
return Arc::new(String::from("title"));
}

pub fn k_strata_kernel_json_types_UiScreen_94ceb609_k91a546c3() -> Arc<String> { __nm_konst(4704666183538006809u64, "k_strata_kernel_json_types_UiScreen_94ceb609_k91a546c3", k_strata_kernel_json_types_UiScreen_94ceb609_k91a546c3__nm_init) }

fn k_strata_kernel_json_types_UiScreen_94ceb609_ke2045ca4__nm_init() -> Arc<String> {
return Arc::new(String::from("query"));
}

pub fn k_strata_kernel_json_types_UiScreen_94ceb609_ke2045ca4() -> Arc<String> { __nm_konst(8957168491400344165u64, "k_strata_kernel_json_types_UiScreen_94ceb609_ke2045ca4", k_strata_kernel_json_types_UiScreen_94ceb609_ke2045ca4__nm_init) }

fn k_strata_kernel_json_types_UiScreen_94ceb609_kf06f5133__nm_init() -> Arc<String> {
return Arc::new(String::from("auth"));
}

pub fn k_strata_kernel_json_types_UiScreen_94ceb609_kf06f5133() -> Arc<String> { __nm_konst(14262254762784570286u64, "k_strata_kernel_json_types_UiScreen_94ceb609_kf06f5133", k_strata_kernel_json_types_UiScreen_94ceb609_kf06f5133__nm_init) }

fn k_strata_kernel_json_types_UiScreen_94ceb609_kf272e691__nm_init() -> Arc<String> {
return Arc::new(String::from("route"));
}

pub fn k_strata_kernel_json_types_UiScreen_94ceb609_kf272e691() -> Arc<String> { __nm_konst(4649934192698201740u64, "k_strata_kernel_json_types_UiScreen_94ceb609_kf272e691", k_strata_kernel_json_types_UiScreen_94ceb609_kf272e691__nm_init) }

pub fn k_strata_kernel_json_types_UiWhenRefused_851389c3(mut a0: Tstrata_types_UiWhenRefused) -> Tstrata_types_Json {
let mut r_0: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiWhenRefused::C0 => {
r_0 = k_strata_kernel_json_types_UiWhenRefused_851389c3_k214a7cec();
}
__nm_Tstrata_types_UiWhenRefused::C1 => {
r_0 = k_strata_kernel_json_types_UiWhenRefused_851389c3_kcd955aea();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_json_types_UiWhenRefused_851389c3_k214a7cec__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("hide")))) };
}

pub fn k_strata_kernel_json_types_UiWhenRefused_851389c3_k214a7cec() -> Tstrata_types_Json { __nm_konst(10440098621668355414u64, "k_strata_kernel_json_types_UiWhenRefused_851389c3_k214a7cec", k_strata_kernel_json_types_UiWhenRefused_851389c3_k214a7cec__nm_init) }

fn k_strata_kernel_json_types_UiWhenRefused_851389c3_kcd955aea__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("disable")))) };
}

pub fn k_strata_kernel_json_types_UiWhenRefused_851389c3_kcd955aea() -> Tstrata_types_Json { __nm_konst(15061336604163488110u64, "k_strata_kernel_json_types_UiWhenRefused_851389c3_kcd955aea", k_strata_kernel_json_types_UiWhenRefused_851389c3_kcd955aea__nm_init) }

pub fn k_strata_kernel_json_types_Value_9f8198f0(mut a0: Tstrata_types_Value) -> Tstrata_types_Json {
let mut r_37: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_37 = k_strata_kernel_json_types_Value_9f8198f0_kca769f5c();
}
__nm_Tstrata_types_Value::C1(__f0) => {
let mut v_0: u8;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Tstd_Map_3e2222ea;
let mut t_3: Arc<String>;
let mut t_4: Tstrata_types_Json;
let mut t_5: Tstd_Map_3e2222ea;
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_std_map_empty_0cbb3f3c();
t_3 = k_strata_kernel_json_types_Value_9f8198f0_keaf42db6();
t_4 = k_strata_kernel_json_bool_34b91b0e(v_0);
t_5 = k_std_map_insert_a965dc39_u(t_1, t_2, t_3, t_4);
r_37 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_5)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
let mut v_6: i64;
let mut t_7: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_8: Tstd_Map_3e2222ea;
let mut t_9: Arc<String>;
let mut t_10: Tstrata_types_Json;
let mut t_11: Tstd_Map_3e2222ea;
v_6 = __f0;
t_7 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_8 = k_std_map_empty_0cbb3f3c();
t_9 = k_strata_kernel_json_types_Value_9f8198f0_k84cfdbee();
t_10 = k_strata_kernel_json_i64_7274323c(v_6);
t_11 = k_std_map_insert_a965dc39_u(t_7, t_8, t_9, t_10);
r_37 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_11)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_12: Arc<String>;
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_14: Tstd_Map_3e2222ea;
let mut t_15: Arc<String>;
let mut t_16: Tstrata_types_Json;
let mut t_17: Tstd_Map_3e2222ea;
v_12 = __f0;
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_14 = k_std_map_empty_0cbb3f3c();
t_15 = k_strata_kernel_json_types_Value_9f8198f0_kb1d7d1b8();
t_16 = k_strata_kernel_json_str_a5e0b490(v_12);
t_17 = k_std_map_insert_a965dc39_u(t_13, t_14, t_15, t_16);
r_37 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_17)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
let mut v_18: i64;
let mut t_19: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_20: Tstd_Map_3e2222ea;
let mut t_21: Arc<String>;
let mut t_22: Tstrata_types_Json;
let mut t_23: Tstd_Map_3e2222ea;
v_18 = __f0;
t_19 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_20 = k_std_map_empty_0cbb3f3c();
t_21 = k_strata_kernel_json_types_Value_9f8198f0_k08511b51();
t_22 = k_strata_kernel_json_i64_7274323c(v_18);
t_23 = k_std_map_insert_a965dc39_u(t_19, t_20, t_21, t_22);
r_37 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_23)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
let mut v_24: Tstrata_types_RecordId;
let mut t_25: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_26: Tstd_Map_3e2222ea;
let mut t_27: Arc<String>;
let mut t_28: Tstrata_types_Json;
let mut t_29: Tstd_Map_3e2222ea;
v_24 = __f0;
t_25 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_26 = k_std_map_empty_0cbb3f3c();
t_27 = k_strata_kernel_json_types_Value_9f8198f0_k838b62a8();
t_28 = k_strata_kernel_json_types_RecordId_5bd2d2d8(v_24);
t_29 = k_std_map_insert_a965dc39_u(t_25, t_26, t_27, t_28);
r_37 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_29)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
let mut v_30: Arc<Vec<Tstrata_types_Value>>;
let mut t_31: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_32: Tstd_Map_3e2222ea;
let mut t_33: Arc<String>;
let mut t_34: Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>;
let mut t_35: Tstrata_types_Json;
let mut t_36: Tstd_Map_3e2222ea;
v_30 = __f0;
t_31 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_32 = k_std_map_empty_0cbb3f3c();
t_33 = k_strata_kernel_json_types_Value_9f8198f0_k8641b4c6();
t_34 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Tstrata_types_Json { k_strata_kernel_json_types_Value_9f8198f0(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_Json>) };
t_35 = k_strata_kernel_json_array_36516a42_u(t_34, v_30);
t_36 = k_std_map_insert_a965dc39_u(t_31, t_32, t_33, t_35);
r_37 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_36)) };
}
_ => {
__nm_trap();
}
}
}
return r_37;
}

fn k_strata_kernel_json_types_Value_9f8198f0_k08511b51__nm_init() -> Arc<String> {
return Arc::new(String::from("Time"));
}

pub fn k_strata_kernel_json_types_Value_9f8198f0_k08511b51() -> Arc<String> { __nm_konst(17953800033034490373u64, "k_strata_kernel_json_types_Value_9f8198f0_k08511b51", k_strata_kernel_json_types_Value_9f8198f0_k08511b51__nm_init) }

fn k_strata_kernel_json_types_Value_9f8198f0_k838b62a8__nm_init() -> Arc<String> {
return Arc::new(String::from("Ref"));
}

pub fn k_strata_kernel_json_types_Value_9f8198f0_k838b62a8() -> Arc<String> { __nm_konst(13598725164046961887u64, "k_strata_kernel_json_types_Value_9f8198f0_k838b62a8", k_strata_kernel_json_types_Value_9f8198f0_k838b62a8__nm_init) }

fn k_strata_kernel_json_types_Value_9f8198f0_k84cfdbee__nm_init() -> Arc<String> {
return Arc::new(String::from("Int"));
}

pub fn k_strata_kernel_json_types_Value_9f8198f0_k84cfdbee() -> Arc<String> { __nm_konst(17925467756865479120u64, "k_strata_kernel_json_types_Value_9f8198f0_k84cfdbee", k_strata_kernel_json_types_Value_9f8198f0_k84cfdbee__nm_init) }

fn k_strata_kernel_json_types_Value_9f8198f0_k8641b4c6__nm_init() -> Arc<String> {
return Arc::new(String::from("List"));
}

pub fn k_strata_kernel_json_types_Value_9f8198f0_k8641b4c6() -> Arc<String> { __nm_konst(3758182695493537822u64, "k_strata_kernel_json_types_Value_9f8198f0_k8641b4c6", k_strata_kernel_json_types_Value_9f8198f0_k8641b4c6__nm_init) }

fn k_strata_kernel_json_types_Value_9f8198f0_kb1d7d1b8__nm_init() -> Arc<String> {
return Arc::new(String::from("Str"));
}

pub fn k_strata_kernel_json_types_Value_9f8198f0_kb1d7d1b8() -> Arc<String> { __nm_konst(10476637654766495302u64, "k_strata_kernel_json_types_Value_9f8198f0_kb1d7d1b8", k_strata_kernel_json_types_Value_9f8198f0_kb1d7d1b8__nm_init) }

fn k_strata_kernel_json_types_Value_9f8198f0_kca769f5c__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("Null")))) };
}

pub fn k_strata_kernel_json_types_Value_9f8198f0_kca769f5c() -> Tstrata_types_Json { __nm_konst(1498558773688712378u64, "k_strata_kernel_json_types_Value_9f8198f0_kca769f5c", k_strata_kernel_json_types_Value_9f8198f0_kca769f5c__nm_init) }

fn k_strata_kernel_json_types_Value_9f8198f0_keaf42db6__nm_init() -> Arc<String> {
return Arc::new(String::from("Bool"));
}

pub fn k_strata_kernel_json_types_Value_9f8198f0_keaf42db6() -> Arc<String> { __nm_konst(13476082795315104327u64, "k_strata_kernel_json_types_Value_9f8198f0_keaf42db6", k_strata_kernel_json_types_Value_9f8198f0_keaf42db6__nm_init) }

pub fn k_strata_kernel_json_types_ViewId_5a4298e2(mut a0: Tstrata_types_ViewId) -> Tstrata_types_Json {
return k_strata_kernel_json_str_a5e0b490(a0.f_0);
}

