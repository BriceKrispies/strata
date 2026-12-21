#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
use nms_strata_kernel_debug_cyc::*;
use nms_strata_kernel_json_de::*;
use nms_strata_kernel_json_de_types_1::*;
use nms_strata_kernel_json_de_types_2::*;
use nms_strata_kernel_model::*;
use nms_strata_types_1::*;
use nms_strata_types_2::*;

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_090e02c8 {
let mut r_345: Tstrata_types_Result_090e02c8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_345 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_124: Tstd_Map_3e2222ea;
v_124 = __f0.clone();
r_345 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o5(v_124);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k4af04a01();
r_345 = k_strata_kernel_json_de_invalid_da98bf17_u(a0, t_0);
}
}
}
return r_345;
}

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k0a4fc334__nm_init() -> Tstd_Option_78ae85ed {
return Tstd_Option_78ae85ed { v: Arc::new(__nm_Tstd_Option_78ae85ed::C0) };
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k0a4fc334() -> Tstd_Option_78ae85ed { __nm_konst(4711726286453181507u64, "k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k0a4fc334", k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k0a4fc334__nm_init) }

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k12c8e931__nm_init() -> Arc<String> {
return Arc::new(String::from("group_by_second"));
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k12c8e931() -> Arc<String> { __nm_konst(17809793976976143443u64, "k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k12c8e931", k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k12c8e931__nm_init) }

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k1e7cacef__nm_init() -> Tstrata_types_Result_b92b7ad2 {
return Tstrata_types_Result_b92b7ad2 { v: Arc::new(__nm_Tstrata_types_Result_b92b7ad2::C1(Arc::new(String::from("missing field `id`")))) };
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k1e7cacef() -> Tstrata_types_Result_b92b7ad2 { __nm_konst(5266919407460282448u64, "k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k1e7cacef", k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k1e7cacef__nm_init) }

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k2e85def6__nm_init() -> Arc<String> {
return Arc::new(String::from("maintained"));
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k2e85def6() -> Arc<String> { __nm_konst(244758941783667949u64, "k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k2e85def6", k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k2e85def6__nm_init) }

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k2fb22998__nm_init() -> Tstrata_types_Result_6fef6581 {
let mut t_0: Tstd_Option_d2b846bf;
t_0 = Tstd_Option_d2b846bf { v: Arc::new(__nm_Tstd_Option_d2b846bf::C0) };
return Tstrata_types_Result_6fef6581 { v: Arc::new(__nm_Tstrata_types_Result_6fef6581::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k2fb22998() -> Tstrata_types_Result_6fef6581 { __nm_konst(11378035149026090172u64, "k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k2fb22998", k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k2fb22998__nm_init) }

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k409790ce__nm_init() -> Tstrata_types_Result_d3d5c62b {
return Tstrata_types_Result_d3d5c62b { v: Arc::new(__nm_Tstrata_types_Result_d3d5c62b::C1(Arc::new(String::from("missing field `kind`")))) };
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k409790ce() -> Tstrata_types_Result_d3d5c62b { __nm_konst(4543180460109366782u64, "k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k409790ce", k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k409790ce__nm_init) }

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k40a77388__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k40a77388() -> Arc<String> { __nm_konst(3755618615052697031u64, "k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k40a77388", k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k40a77388__nm_init) }

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k42c6c446__nm_init() -> Arc<String> {
return Arc::new(String::from("kind"));
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k42c6c446() -> Arc<String> { __nm_konst(17578048789623971221u64, "k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k42c6c446", k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k42c6c446__nm_init) }

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k4af04a01__nm_init() -> Arc<String> {
return Arc::new(String::from("struct AggregateDef"));
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k4af04a01() -> Arc<String> { __nm_konst(9504830542396981688u64, "k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k4af04a01", k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k4af04a01__nm_init) }

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k545c9ecc__nm_init() -> Arc<String> {
return Arc::new(String::from("descending"));
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k545c9ecc() -> Arc<String> { __nm_konst(1787781693338983623u64, "k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k545c9ecc", k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k545c9ecc__nm_init) }

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k5a71b1d5__nm_init() -> Tstd_Option_9b2c1158 {
return Tstd_Option_9b2c1158 { v: Arc::new(__nm_Tstd_Option_9b2c1158::C0) };
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k5a71b1d5() -> Tstd_Option_9b2c1158 { __nm_konst(164580755091744028u64, "k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k5a71b1d5", k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k5a71b1d5__nm_init) }

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k5ae61c76__nm_init() -> Tstrata_types_Result_248e2173 {
return Tstrata_types_Result_248e2173 { v: Arc::new(__nm_Tstrata_types_Result_248e2173::C1(Arc::new(String::from("invalid length 7, expected struct AggregateDef with 10 elements")))) };
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k5ae61c76() -> Tstrata_types_Result_248e2173 { __nm_konst(10777183958560408636u64, "k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k5ae61c76", k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k5ae61c76__nm_init) }

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k61ae0e30__nm_init() -> Arc<String> {
return Arc::new(String::from("group_by"));
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k61ae0e30() -> Arc<String> { __nm_konst(15513641921865163729u64, "k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k61ae0e30", k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k61ae0e30__nm_init) }

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k6910f983__nm_init() -> Tstrata_types_Result_cb42b998 {
let mut t_0: Tstd_Option_e029f5cd;
t_0 = Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) };
return Tstrata_types_Result_cb42b998 { v: Arc::new(__nm_Tstrata_types_Result_cb42b998::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k6910f983() -> Tstrata_types_Result_cb42b998 { __nm_konst(11351637144113315823u64, "k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k6910f983", k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k6910f983__nm_init) }

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k7fb83db9__nm_init() -> Arc<String> {
return Arc::new(String::from("field"));
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k7fb83db9() -> Arc<String> { __nm_konst(15216502595325761556u64, "k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k7fb83db9", k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k7fb83db9__nm_init) }

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k823cc687__nm_init() -> Tstd_Option_b1cf306a {
return Tstd_Option_b1cf306a { v: Arc::new(__nm_Tstd_Option_b1cf306a::C0) };
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k823cc687() -> Tstd_Option_b1cf306a { __nm_konst(15145014100959983303u64, "k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k823cc687", k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k823cc687__nm_init) }

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k8400bf03__nm_init() -> Arc<String> {
return Arc::new(String::from("scan_bound"));
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k8400bf03() -> Arc<String> { __nm_konst(10281524747337733742u64, "k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k8400bf03", k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k8400bf03__nm_init) }

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k8561c192__nm_init() -> Arc<String> {
return Arc::new(String::from("bucket"));
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k8561c192() -> Arc<String> { __nm_konst(16850797771542178634u64, "k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k8561c192", k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k8561c192__nm_init) }

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k8593bdf0__nm_init() -> Tstrata_types_Result_af9d5fe1 {
let mut t_0: Tstd_Option_e67dac91;
t_0 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
return Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k8593bdf0() -> Tstrata_types_Result_af9d5fe1 { __nm_konst(17370310329609570887u64, "k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k8593bdf0", k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k8593bdf0__nm_init) }

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k88ce5e02__nm_init() -> Tstrata_types_Result_248e2173 {
return Tstrata_types_Result_248e2173 { v: Arc::new(__nm_Tstrata_types_Result_248e2173::C1(Arc::new(String::from("missing field `scan_bound`")))) };
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k88ce5e02() -> Tstrata_types_Result_248e2173 { __nm_konst(2593540971914646650u64, "k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k88ce5e02", k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k88ce5e02__nm_init) }

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k8c4282a6__nm_init() -> Tstd_Option_cd06b2a2 {
return Tstd_Option_cd06b2a2 { v: Arc::new(__nm_Tstd_Option_cd06b2a2::C0) };
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k8c4282a6() -> Tstd_Option_cd06b2a2 { __nm_konst(14472038125668749529u64, "k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k8c4282a6", k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k8c4282a6__nm_init) }

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k9c72fa5d__nm_init() -> Tstrata_types_Result_b92b7ad2 {
return Tstrata_types_Result_b92b7ad2 { v: Arc::new(__nm_Tstrata_types_Result_b92b7ad2::C1(Arc::new(String::from("invalid length 0, expected struct AggregateDef with 10 elements")))) };
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k9c72fa5d() -> Tstrata_types_Result_b92b7ad2 { __nm_konst(18001666297181167088u64, "k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k9c72fa5d", k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k9c72fa5d__nm_init) }

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kab158075__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kab158075() -> Arc<String> { __nm_konst(11373583759315193079u64, "k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kab158075", k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kab158075__nm_init) }

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kb0832210__nm_init() -> Arc<String> {
return Arc::new(String::from("n"));
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kb0832210() -> Arc<String> { __nm_konst(16962769000136266234u64, "k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kb0832210", k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kb0832210__nm_init) }

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kb194e99c__nm_init() -> Tstd_Option_32fdea85 {
return Tstd_Option_32fdea85 { v: Arc::new(__nm_Tstd_Option_32fdea85::C0) };
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kb194e99c() -> Tstd_Option_32fdea85 { __nm_konst(8141557949049971754u64, "k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kb194e99c", k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kb194e99c__nm_init) }

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kb4d0c1fd__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kb4d0c1fd() -> Tstd_Option_28373926 { __nm_konst(13564802512245953347u64, "k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kb4d0c1fd", k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kb4d0c1fd__nm_init) }

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kb72de8aa__nm_init() -> Tstrata_types_Result_f41683d1 {
return Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C1(Arc::new(String::from("missing field `descending`")))) };
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kb72de8aa() -> Tstrata_types_Result_f41683d1 { __nm_konst(17295490599557088194u64, "k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kb72de8aa", k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kb72de8aa__nm_init) }

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kb9009bdd__nm_init() -> Tstrata_types_Result_a2423d7d {
let mut t_0: Tstd_Option_2ff8609c;
t_0 = Tstd_Option_2ff8609c { v: Arc::new(__nm_Tstd_Option_2ff8609c::C0) };
return Tstrata_types_Result_a2423d7d { v: Arc::new(__nm_Tstrata_types_Result_a2423d7d::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kb9009bdd() -> Tstrata_types_Result_a2423d7d { __nm_konst(17066155910450569186u64, "k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kb9009bdd", k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kb9009bdd__nm_init) }

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kbc56fc39__nm_init() -> Tstd_Option_56bfc1f8 {
return Tstd_Option_56bfc1f8 { v: Arc::new(__nm_Tstd_Option_56bfc1f8::C0) };
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kbc56fc39() -> Tstd_Option_56bfc1f8 { __nm_konst(9274086045839059794u64, "k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kbc56fc39", k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kbc56fc39__nm_init) }

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kc6d1220a__nm_init() -> Arc<String> {
return Arc::new(String::from("id"));
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kc6d1220a() -> Arc<String> { __nm_konst(2130493016782204478u64, "k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kc6d1220a", k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kc6d1220a__nm_init) }

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kc8a98bce__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kc8a98bce() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(8663944094519184483u64, "k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kc8a98bce", k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kc8a98bce__nm_init) }

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kd362a328__nm_init() -> Tstrata_types_Result_f41683d1 {
return Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C1(Arc::new(String::from("invalid length 6, expected struct AggregateDef with 10 elements")))) };
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kd362a328() -> Tstrata_types_Result_f41683d1 { __nm_konst(10021024749678086338u64, "k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kd362a328", k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kd362a328__nm_init) }

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_ke79baf77__nm_init() -> Tstd_Option_78d0d399 {
return Tstd_Option_78d0d399 { v: Arc::new(__nm_Tstd_Option_78d0d399::C0) };
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_ke79baf77() -> Tstd_Option_78d0d399 { __nm_konst(13978267972940100506u64, "k_strata_kernel_json_de_types_AggregateDef_bcf3175e_ke79baf77", k_strata_kernel_json_de_types_AggregateDef_bcf3175e_ke79baf77__nm_init) }

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kf01c1025__nm_init() -> Tstd_Option_18833224 {
return Tstd_Option_18833224 { v: Arc::new(__nm_Tstd_Option_18833224::C0) };
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kf01c1025() -> Tstd_Option_18833224 { __nm_konst(5160513820928969062u64, "k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kf01c1025", k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kf01c1025__nm_init) }

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kf5534fdb__nm_init() -> Tstrata_types_Result_d3d5c62b {
return Tstrata_types_Result_d3d5c62b { v: Arc::new(__nm_Tstrata_types_Result_d3d5c62b::C1(Arc::new(String::from("invalid length 1, expected struct AggregateDef with 10 elements")))) };
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kf5534fdb() -> Tstrata_types_Result_d3d5c62b { __nm_konst(6251648339154672179u64, "k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kf5534fdb", k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kf5534fdb__nm_init) }

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_090e02c8 {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_b92b7ad2;
let mut x_15: Tstrata_types_Result_b92b7ad2;
let mut r_123: Tstrata_types_Result_090e02c8;
let mut r_345: Tstrata_types_Result_090e02c8;
x_8 = __nm_bofu((((v_7.len() as u64)) as u128));
t_9 = Big::S(0i64);
t_10 = __nm_blt(t_9, x_8.clone());
if (t_10) != 0 {
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: Tstrata_types_Json;
t_11 = Big::S(0i64);
t_12 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_11.clone(), Big::S(0i64))) | (__nm_ble(t_12, t_11.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.AggregateDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_types_AggregateId_8cc95ee0(t_13);
} else {
r_14 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k9c72fa5d();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b92b7ad2::C0(__f0) => {
let mut v_16: Tstrata_types_AggregateId;
v_16 = __f0;
r_123 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o1(x_8, v_7, v_16);
}
__nm_Tstrata_types_Result_b92b7ad2::C1(__f0) => {
let mut v_122: Arc<String>;
v_122 = __f0;
r_123 = Tstrata_types_Result_090e02c8 { v: Arc::new(__nm_Tstrata_types_Result_090e02c8::C1(v_122)) };
}
_ => {
__nm_trap();
}
}
}
r_345 = r_123;
return r_345;
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o1(mut x_8: Big, mut v_7: Arc<Vec<Tstrata_types_Json>>, mut v_16: Tstrata_types_AggregateId) -> Tstrata_types_Result_090e02c8 {
let mut t_17: Big;
let mut t_18: u8;
let mut r_22: Tstrata_types_Result_d3d5c62b;
let mut x_23: Tstrata_types_Result_d3d5c62b;
let mut r_121: Tstrata_types_Result_090e02c8;
let mut r_123: Tstrata_types_Result_090e02c8;
t_17 = Big::S(1i64);
t_18 = __nm_blt(t_17, x_8.clone());
if (t_18) != 0 {
let mut t_19: Big;
let mut t_20: Big;
let mut t_21: Tstrata_types_Json;
t_19 = Big::S(1i64);
t_20 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_19.clone(), Big::S(0i64))) | (__nm_ble(t_20, t_19.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.AggregateDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_21 = v_7[__nm_ix(((__nm_btos(t_19)) as u64))].clone();
r_22 = k_strata_kernel_json_de_types_AggregateKin_1ce56349(t_21);
} else {
r_22 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kf5534fdb();
}
x_23 = r_22;
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d3d5c62b::C0(__f0) => {
let mut v_24: Tstrata_types_AggregateKind;
v_24 = __f0;
r_121 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o2(x_8, v_7, v_16, v_24);
}
__nm_Tstrata_types_Result_d3d5c62b::C1(__f0) => {
let mut v_120: Arc<String>;
v_120 = __f0;
r_121 = Tstrata_types_Result_090e02c8 { v: Arc::new(__nm_Tstrata_types_Result_090e02c8::C1(v_120)) };
}
_ => {
__nm_trap();
}
}
}
r_123 = r_121;
return r_123;
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o10(mut v_166: Tstrata_types_Json) -> Tstd_Option_78d0d399 {
let mut t_167: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_248e2173>;
let mut t_168: Tstrata_types_Result_cb42b998;
let mut r_169: Tstd_Option_78d0d399;
t_167 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_248e2173 { k_strata_kernel_json_de_u32_8630af84(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_248e2173>) };
t_168 = k_strata_kernel_json_de_option_8dbdf0f4_u(t_167, v_166);
r_169 = Tstd_Option_78d0d399 { v: Arc::new(__nm_Tstd_Option_78d0d399::C1(t_168)) };
return r_169;
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o11(mut v_188: Tstrata_types_Json) -> Tstd_Option_18833224 {
let mut t_189: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_45844d2c>;
let mut t_190: Tstrata_types_Result_6fef6581;
let mut r_191: Tstd_Option_18833224;
t_189 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_45844d2c { k_strata_kernel_json_de_types_TimeBucket_3c4baba3(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_45844d2c>) };
t_190 = k_strata_kernel_json_de_option_7e289bf7_u(t_189, v_188);
r_191 = Tstd_Option_18833224 { v: Arc::new(__nm_Tstd_Option_18833224::C1(t_190)) };
return r_191;
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o12(mut v_196: Tstrata_types_Json) -> Tstd_Option_78ae85ed {
let mut t_197: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_92771fe4>;
let mut t_198: Tstrata_types_Result_a2423d7d;
let mut r_199: Tstd_Option_78ae85ed;
t_197 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_92771fe4 { k_strata_kernel_json_de_types_SummaryDecl_befe78fd(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_92771fe4>) };
t_198 = k_strata_kernel_json_de_option_f4878172_u(t_197, v_196);
r_199 = Tstd_Option_78ae85ed { v: Arc::new(__nm_Tstd_Option_78ae85ed::C1(t_198)) };
return r_199;
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o13(mut v_202: Tstrata_types_Result_b92b7ad2, mut x_201: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_207: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_208: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_202;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b92b7ad2::C0(__f0) => {
r_207 = x_201;
}
__nm_Tstrata_types_Result_b92b7ad2::C1(__f0) => {
let mut v_204: Arc<String>;
let mut t_205: Arc<String>;
let mut t_206: Tstd_Tuple2_c93ae201;
v_204 = __f0;
t_205 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kc6d1220a();
t_206 = Tstd_Tuple2_c93ae201 { f_0: t_205, f_1: v_204 };
r_207 = { let mut __t = x_201; let __v = t_206; __nm_push("strata.kernel.json.de.types.AggregateDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_208 = r_207;
return r_208;
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o14(mut v_210: Tstrata_types_Result_d3d5c62b, mut x_209: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_215: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_216: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_210;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d3d5c62b::C0(__f0) => {
r_215 = x_209;
}
__nm_Tstrata_types_Result_d3d5c62b::C1(__f0) => {
let mut v_212: Arc<String>;
let mut t_213: Arc<String>;
let mut t_214: Tstd_Tuple2_c93ae201;
v_212 = __f0;
t_213 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k42c6c446();
t_214 = Tstd_Tuple2_c93ae201 { f_0: t_213, f_1: v_212 };
r_215 = { let mut __t = x_209; let __v = t_214; __nm_push("strata.kernel.json.de.types.AggregateDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_216 = r_215;
return r_216;
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o15(mut v_218: Tstrata_types_Result_af9d5fe1, mut x_217: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_223: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_224: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_218;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
r_223 = x_217;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_220: Arc<String>;
let mut t_221: Arc<String>;
let mut t_222: Tstd_Tuple2_c93ae201;
v_220 = __f0;
t_221 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k7fb83db9();
t_222 = Tstd_Tuple2_c93ae201 { f_0: t_221, f_1: v_220 };
r_223 = { let mut __t = x_217; let __v = t_222; __nm_push("strata.kernel.json.de.types.AggregateDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_224 = r_223;
return r_224;
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o16(mut v_226: Tstrata_types_Result_af9d5fe1, mut x_225: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_231: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_232: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_226;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
r_231 = x_225;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_228: Arc<String>;
let mut t_229: Arc<String>;
let mut t_230: Tstd_Tuple2_c93ae201;
v_228 = __f0;
t_229 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k61ae0e30();
t_230 = Tstd_Tuple2_c93ae201 { f_0: t_229, f_1: v_228 };
r_231 = { let mut __t = x_225; let __v = t_230; __nm_push("strata.kernel.json.de.types.AggregateDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_232 = r_231;
return r_232;
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o17(mut v_234: Tstrata_types_Result_af9d5fe1, mut x_233: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_239: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_240: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_234;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
r_239 = x_233;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_236: Arc<String>;
let mut t_237: Arc<String>;
let mut t_238: Tstd_Tuple2_c93ae201;
v_236 = __f0;
t_237 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k12c8e931();
t_238 = Tstd_Tuple2_c93ae201 { f_0: t_237, f_1: v_236 };
r_239 = { let mut __t = x_233; let __v = t_238; __nm_push("strata.kernel.json.de.types.AggregateDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_240 = r_239;
return r_240;
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o18(mut v_242: Tstrata_types_Result_cb42b998, mut x_241: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_247: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_248: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_242;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cb42b998::C0(__f0) => {
r_247 = x_241;
}
__nm_Tstrata_types_Result_cb42b998::C1(__f0) => {
let mut v_244: Arc<String>;
let mut t_245: Arc<String>;
let mut t_246: Tstd_Tuple2_c93ae201;
v_244 = __f0;
t_245 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kb0832210();
t_246 = Tstd_Tuple2_c93ae201 { f_0: t_245, f_1: v_244 };
r_247 = { let mut __t = x_241; let __v = t_246; __nm_push("strata.kernel.json.de.types.AggregateDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_248 = r_247;
return r_248;
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o19(mut v_250: Tstrata_types_Result_f41683d1, mut x_249: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_255: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_256: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_250;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
r_255 = x_249;
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
let mut v_252: Arc<String>;
let mut t_253: Arc<String>;
let mut t_254: Tstd_Tuple2_c93ae201;
v_252 = __f0;
t_253 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k545c9ecc();
t_254 = Tstd_Tuple2_c93ae201 { f_0: t_253, f_1: v_252 };
r_255 = { let mut __t = x_249; let __v = t_254; __nm_push("strata.kernel.json.de.types.AggregateDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_256 = r_255;
return r_256;
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o2(mut x_8: Big, mut v_7: Arc<Vec<Tstrata_types_Json>>, mut v_16: Tstrata_types_AggregateId, mut v_24: Tstrata_types_AggregateKind) -> Tstrata_types_Result_090e02c8 {
let mut t_25: Big;
let mut t_26: u8;
let mut r_31: Tstrata_types_Result_af9d5fe1;
let mut x_32: Tstrata_types_Result_af9d5fe1;
let mut r_119: Tstrata_types_Result_090e02c8;
let mut r_121: Tstrata_types_Result_090e02c8;
t_25 = Big::S(2i64);
t_26 = __nm_blt(t_25, x_8.clone());
if (t_26) != 0 {
let mut t_27: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_28: Big;
let mut t_29: Big;
let mut t_30: Tstrata_types_Json;
t_27 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_28 = Big::S(2i64);
t_29 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_28.clone(), Big::S(0i64))) | (__nm_ble(t_29, t_28.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.AggregateDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_30 = v_7[__nm_ix(((__nm_btos(t_28)) as u64))].clone();
r_31 = k_strata_kernel_json_de_option_4b37a427_u(t_27, t_30);
} else {
r_31 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k8593bdf0();
}
x_32 = r_31;
{ let __nm_s = x_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
let mut v_33: Tstd_Option_e67dac91;
v_33 = __f0;
r_119 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o3(x_8, v_7, v_16, v_24, v_33);
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_118: Arc<String>;
v_118 = __f0;
r_119 = Tstrata_types_Result_090e02c8 { v: Arc::new(__nm_Tstrata_types_Result_090e02c8::C1(v_118)) };
}
_ => {
__nm_trap();
}
}
}
r_121 = r_119;
return r_121;
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o20(mut v_258: Tstrata_types_Result_248e2173, mut x_257: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_263: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_264: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_258;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_248e2173::C0(__f0) => {
r_263 = x_257;
}
__nm_Tstrata_types_Result_248e2173::C1(__f0) => {
let mut v_260: Arc<String>;
let mut t_261: Arc<String>;
let mut t_262: Tstd_Tuple2_c93ae201;
v_260 = __f0;
t_261 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k8400bf03();
t_262 = Tstd_Tuple2_c93ae201 { f_0: t_261, f_1: v_260 };
r_263 = { let mut __t = x_257; let __v = t_262; __nm_push("strata.kernel.json.de.types.AggregateDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_264 = r_263;
return r_264;
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o21(mut v_266: Tstrata_types_Result_6fef6581, mut x_265: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_271: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_272: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_266;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6fef6581::C0(__f0) => {
r_271 = x_265;
}
__nm_Tstrata_types_Result_6fef6581::C1(__f0) => {
let mut v_268: Arc<String>;
let mut t_269: Arc<String>;
let mut t_270: Tstd_Tuple2_c93ae201;
v_268 = __f0;
t_269 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k8561c192();
t_270 = Tstd_Tuple2_c93ae201 { f_0: t_269, f_1: v_268 };
r_271 = { let mut __t = x_265; let __v = t_270; __nm_push("strata.kernel.json.de.types.AggregateDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_272 = r_271;
return r_272;
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o22(mut v_274: Tstrata_types_Result_a2423d7d, mut x_273: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_279: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_280: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_274;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a2423d7d::C0(__f0) => {
r_279 = x_273;
}
__nm_Tstrata_types_Result_a2423d7d::C1(__f0) => {
let mut v_276: Arc<String>;
let mut t_277: Arc<String>;
let mut t_278: Tstd_Tuple2_c93ae201;
v_276 = __f0;
t_277 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k2e85def6();
t_278 = Tstd_Tuple2_c93ae201 { f_0: t_277, f_1: v_276 };
r_279 = { let mut __t = x_273; let __v = t_278; __nm_push("strata.kernel.json.de.types.AggregateDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_280 = r_279;
return r_280;
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o23(mut t_284: Tstd_Tuple2_c93ae201, mut v_288: Tstd_Tuple2_c93ae201, mut t_283: Tstd_Option_28373926) -> Tstd_Option_28373926 {
let mut t_289: u8;
let mut r_290: Tstd_Option_28373926;
let mut r_291: Tstd_Option_28373926;
t_289 = __nm_slt(&*{t_284.f_0.clone()}, &*{v_288.f_0});
if (t_289) != 0 {
r_290 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_284)) };
} else {
r_290 = t_283;
}
r_291 = r_290;
return r_291;
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o3(mut x_8: Big, mut v_7: Arc<Vec<Tstrata_types_Json>>, mut v_16: Tstrata_types_AggregateId, mut v_24: Tstrata_types_AggregateKind, mut v_33: Tstd_Option_e67dac91) -> Tstrata_types_Result_090e02c8 {
let mut t_34: Big;
let mut t_35: u8;
let mut r_40: Tstrata_types_Result_af9d5fe1;
let mut x_41: Tstrata_types_Result_af9d5fe1;
let mut r_117: Tstrata_types_Result_090e02c8;
let mut r_119: Tstrata_types_Result_090e02c8;
t_34 = Big::S(3i64);
t_35 = __nm_blt(t_34, x_8.clone());
if (t_35) != 0 {
let mut t_36: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_37: Big;
let mut t_38: Big;
let mut t_39: Tstrata_types_Json;
t_36 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_37 = Big::S(3i64);
t_38 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_37.clone(), Big::S(0i64))) | (__nm_ble(t_38, t_37.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.AggregateDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_39 = v_7[__nm_ix(((__nm_btos(t_37)) as u64))].clone();
r_40 = k_strata_kernel_json_de_option_4b37a427_u(t_36, t_39);
} else {
r_40 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k8593bdf0();
}
x_41 = r_40;
{ let __nm_s = x_41;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
let mut v_42: Tstd_Option_e67dac91;
v_42 = __f0;
r_117 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o4(x_8, v_7, v_16, v_24, v_33, v_42);
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_116: Arc<String>;
v_116 = __f0;
r_117 = Tstrata_types_Result_090e02c8 { v: Arc::new(__nm_Tstrata_types_Result_090e02c8::C1(v_116)) };
}
_ => {
__nm_trap();
}
}
}
r_119 = r_117;
return r_119;
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o4(mut x_8: Big, mut v_7: Arc<Vec<Tstrata_types_Json>>, mut v_16: Tstrata_types_AggregateId, mut v_24: Tstrata_types_AggregateKind, mut v_33: Tstd_Option_e67dac91, mut v_42: Tstd_Option_e67dac91) -> Tstrata_types_Result_090e02c8 {
let mut t_43: Big;
let mut t_44: u8;
let mut r_49: Tstrata_types_Result_af9d5fe1;
let mut x_50: Tstrata_types_Result_af9d5fe1;
let mut r_115: Tstrata_types_Result_090e02c8;
let mut r_117: Tstrata_types_Result_090e02c8;
t_43 = Big::S(4i64);
t_44 = __nm_blt(t_43, x_8.clone());
if (t_44) != 0 {
let mut t_45: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_46: Big;
let mut t_47: Big;
let mut t_48: Tstrata_types_Json;
t_45 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_46 = Big::S(4i64);
t_47 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_46.clone(), Big::S(0i64))) | (__nm_ble(t_47, t_46.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.AggregateDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_48 = v_7[__nm_ix(((__nm_btos(t_46)) as u64))].clone();
r_49 = k_strata_kernel_json_de_option_4b37a427_u(t_45, t_48);
} else {
r_49 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k8593bdf0();
}
x_50 = r_49;
{ let __nm_s = x_50;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
let mut v_51: Tstd_Option_e67dac91;
let mut t_52: Big;
let mut t_53: u8;
let mut r_58: Tstrata_types_Result_cb42b998;
let mut x_59: Tstrata_types_Result_cb42b998;
let mut r_113: Tstrata_types_Result_090e02c8;
v_51 = __f0;
t_52 = Big::S(5i64);
t_53 = __nm_blt(t_52, x_8.clone());
if (t_53) != 0 {
let mut t_54: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_248e2173>;
let mut t_55: Big;
let mut t_56: Big;
let mut t_57: Tstrata_types_Json;
t_54 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_248e2173 { k_strata_kernel_json_de_u32_8630af84(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_248e2173>) };
t_55 = Big::S(5i64);
t_56 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_55.clone(), Big::S(0i64))) | (__nm_ble(t_56, t_55.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.AggregateDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_57 = v_7[__nm_ix(((__nm_btos(t_55)) as u64))].clone();
r_58 = k_strata_kernel_json_de_option_8dbdf0f4_u(t_54, t_57);
} else {
r_58 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k6910f983();
}
x_59 = r_58;
{ let __nm_s = x_59;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cb42b998::C0(__f0) => {
let mut v_60: Tstd_Option_e029f5cd;
let mut t_61: Big;
let mut t_62: u8;
let mut r_66: Tstrata_types_Result_f41683d1;
let mut x_67: Tstrata_types_Result_f41683d1;
let mut r_111: Tstrata_types_Result_090e02c8;
v_60 = __f0;
t_61 = Big::S(6i64);
t_62 = __nm_blt(t_61, x_8.clone());
if (t_62) != 0 {
let mut t_63: Big;
let mut t_64: Big;
let mut t_65: Tstrata_types_Json;
t_63 = Big::S(6i64);
t_64 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_63.clone(), Big::S(0i64))) | (__nm_ble(t_64, t_63.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.AggregateDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_65 = v_7[__nm_ix(((__nm_btos(t_63)) as u64))].clone();
r_66 = k_strata_kernel_json_de_bool_96e37f39(t_65);
} else {
r_66 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kd362a328();
}
x_67 = r_66;
{ let __nm_s = x_67;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
let mut v_68: u8;
let mut t_69: Big;
let mut t_70: u8;
let mut r_74: Tstrata_types_Result_248e2173;
let mut x_75: Tstrata_types_Result_248e2173;
let mut r_109: Tstrata_types_Result_090e02c8;
v_68 = __f0;
t_69 = Big::S(7i64);
t_70 = __nm_blt(t_69, x_8.clone());
if (t_70) != 0 {
let mut t_71: Big;
let mut t_72: Big;
let mut t_73: Tstrata_types_Json;
t_71 = Big::S(7i64);
t_72 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_71.clone(), Big::S(0i64))) | (__nm_ble(t_72, t_71.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.AggregateDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_73 = v_7[__nm_ix(((__nm_btos(t_71)) as u64))].clone();
r_74 = k_strata_kernel_json_de_u32_8630af84(t_73);
} else {
r_74 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k5ae61c76();
}
x_75 = r_74;
{ let __nm_s = x_75;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_248e2173::C0(__f0) => {
let mut v_76: u32;
let mut t_77: Big;
let mut t_78: u8;
let mut r_83: Tstrata_types_Result_6fef6581;
let mut x_84: Tstrata_types_Result_6fef6581;
let mut r_107: Tstrata_types_Result_090e02c8;
v_76 = __f0;
t_77 = Big::S(8i64);
t_78 = __nm_blt(t_77, x_8.clone());
if (t_78) != 0 {
let mut t_79: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_45844d2c>;
let mut t_80: Big;
let mut t_81: Big;
let mut t_82: Tstrata_types_Json;
t_79 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_45844d2c { k_strata_kernel_json_de_types_TimeBucket_3c4baba3(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_45844d2c>) };
t_80 = Big::S(8i64);
t_81 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_80.clone(), Big::S(0i64))) | (__nm_ble(t_81, t_80.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.AggregateDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_82 = v_7[__nm_ix(((__nm_btos(t_80)) as u64))].clone();
r_83 = k_strata_kernel_json_de_option_7e289bf7_u(t_79, t_82);
} else {
r_83 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k2fb22998();
}
x_84 = r_83;
{ let __nm_s = x_84;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6fef6581::C0(__f0) => {
let mut v_85: Tstd_Option_d2b846bf;
let mut t_86: Big;
let mut t_87: u8;
let mut r_92: Tstrata_types_Result_a2423d7d;
let mut x_93: Tstrata_types_Result_a2423d7d;
let mut r_105: Tstrata_types_Result_090e02c8;
v_85 = __f0;
t_86 = Big::S(9i64);
t_87 = __nm_blt(t_86, x_8.clone());
if (t_87) != 0 {
let mut t_88: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_92771fe4>;
let mut t_89: Big;
let mut t_90: Big;
let mut t_91: Tstrata_types_Json;
t_88 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_92771fe4 { k_strata_kernel_json_de_types_SummaryDecl_befe78fd(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_92771fe4>) };
t_89 = Big::S(9i64);
t_90 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_89.clone(), Big::S(0i64))) | (__nm_ble(t_90, t_89.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.AggregateDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_91 = {v_7}[__nm_ix(((__nm_btos(t_89)) as u64))].clone();
r_92 = k_strata_kernel_json_de_option_f4878172_u(t_88, t_91);
} else {
r_92 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kb9009bdd();
}
x_93 = r_92;
{ let __nm_s = x_93;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a2423d7d::C0(__f0) => {
let mut v_94: Tstd_Option_2ff8609c;
let mut t_95: Big;
let mut t_96: u8;
let mut r_103: Tstrata_types_Result_090e02c8;
v_94 = __f0;
t_95 = Big::S(10i64);
t_96 = __nm_blt(t_95, x_8.clone());
if (t_96) != 0 {
let mut t_97: Arc<String>;
let mut t_98: Arc<String>;
let mut t_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: Arc<String>;
t_97 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kab158075();
t_98 = __nm_bdec(x_8);
t_99 = __nm_cat(t_97, &*{t_98});
t_100 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k40a77388();
t_101 = __nm_cat(t_99, &*{t_100});
r_103 = Tstrata_types_Result_090e02c8 { v: Arc::new(__nm_Tstrata_types_Result_090e02c8::C1(t_101)) };
} else {
let mut t_102: Tstrata_types_AggregateDef;
t_102 = Tstrata_types_AggregateDef { f_0: v_16, f_1: v_24, f_2: v_33, f_3: v_42, f_4: v_51, f_5: v_60, f_6: v_68, f_7: v_76, f_8: v_85, f_9: v_94 };
r_103 = Tstrata_types_Result_090e02c8 { v: Arc::new(__nm_Tstrata_types_Result_090e02c8::C0(t_102)) };
}
r_105 = r_103;
}
__nm_Tstrata_types_Result_a2423d7d::C1(__f0) => {
let mut v_104: Arc<String>;
v_104 = __f0;
r_105 = Tstrata_types_Result_090e02c8 { v: Arc::new(__nm_Tstrata_types_Result_090e02c8::C1(v_104)) };
}
_ => {
__nm_trap();
}
}
}
r_107 = r_105;
}
__nm_Tstrata_types_Result_6fef6581::C1(__f0) => {
let mut v_106: Arc<String>;
v_106 = __f0;
r_107 = Tstrata_types_Result_090e02c8 { v: Arc::new(__nm_Tstrata_types_Result_090e02c8::C1(v_106)) };
}
_ => {
__nm_trap();
}
}
}
r_109 = r_107;
}
__nm_Tstrata_types_Result_248e2173::C1(__f0) => {
let mut v_108: Arc<String>;
v_108 = __f0;
r_109 = Tstrata_types_Result_090e02c8 { v: Arc::new(__nm_Tstrata_types_Result_090e02c8::C1(v_108)) };
}
_ => {
__nm_trap();
}
}
}
r_111 = r_109;
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
let mut v_110: Arc<String>;
v_110 = __f0;
r_111 = Tstrata_types_Result_090e02c8 { v: Arc::new(__nm_Tstrata_types_Result_090e02c8::C1(v_110)) };
}
_ => {
__nm_trap();
}
}
}
r_113 = r_111;
}
__nm_Tstrata_types_Result_cb42b998::C1(__f0) => {
let mut v_112: Arc<String>;
v_112 = __f0;
r_113 = Tstrata_types_Result_090e02c8 { v: Arc::new(__nm_Tstrata_types_Result_090e02c8::C1(v_112)) };
}
_ => {
__nm_trap();
}
}
}
r_115 = r_113;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_114: Arc<String>;
v_114 = __f0;
r_115 = Tstrata_types_Result_090e02c8 { v: Arc::new(__nm_Tstrata_types_Result_090e02c8::C1(v_114)) };
}
_ => {
__nm_trap();
}
}
}
r_117 = r_115;
return r_117;
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o5(mut v_124: Tstd_Map_3e2222ea) -> Tstrata_types_Result_090e02c8 {
let mut t_125: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_126: Arc<String>;
let mut t_127: Tstd_Option_3ee93bd4;
let mut r_130: Tstd_Option_b1cf306a;
let mut x_131: Tstd_Option_b1cf306a;
let mut t_132: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_133: Arc<String>;
let mut t_134: Tstd_Option_3ee93bd4;
let mut r_137: Tstd_Option_56bfc1f8;
let mut x_138: Tstd_Option_56bfc1f8;
let mut t_139: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_140: Arc<String>;
let mut t_141: Tstd_Option_3ee93bd4;
let mut r_145: Tstd_Option_cd06b2a2;
let mut x_146: Tstd_Option_cd06b2a2;
let mut t_147: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_148: Arc<String>;
let mut t_149: Tstd_Option_3ee93bd4;
let mut r_153: Tstd_Option_cd06b2a2;
let mut x_154: Tstd_Option_cd06b2a2;
let mut t_155: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_156: Arc<String>;
let mut t_157: Tstd_Option_3ee93bd4;
let mut r_161: Tstd_Option_cd06b2a2;
let mut x_162: Tstd_Option_cd06b2a2;
let mut t_163: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_164: Arc<String>;
let mut t_165: Tstd_Option_3ee93bd4;
let mut r_169: Tstd_Option_78d0d399;
let mut x_170: Tstd_Option_78d0d399;
let mut t_171: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_172: Arc<String>;
let mut t_173: Tstd_Option_3ee93bd4;
let mut r_176: Tstd_Option_32fdea85;
let mut x_177: Tstd_Option_32fdea85;
let mut t_178: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_179: Arc<String>;
let mut t_180: Tstd_Option_3ee93bd4;
let mut r_183: Tstd_Option_9b2c1158;
let mut x_184: Tstd_Option_9b2c1158;
let mut t_185: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_186: Arc<String>;
let mut t_187: Tstd_Option_3ee93bd4;
let mut r_191: Tstd_Option_18833224;
let mut x_192: Tstd_Option_18833224;
let mut t_193: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_194: Arc<String>;
let mut t_195: Tstd_Option_3ee93bd4;
let mut r_199: Tstd_Option_78ae85ed;
let mut x_200: Tstd_Option_78ae85ed;
let mut x_201: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_208: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_209: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_216: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_217: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_224: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_225: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_232: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_233: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_240: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_241: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_248: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_249: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_256: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_257: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_264: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_265: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_272: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_273: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_280: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_281: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_282: Tstd_Option_28373926;
let mut t_283: Tstd_Option_28373926;
let mut t_285: u64;
let mut t_286: u64;
let mut r_344: Tstrata_types_Result_090e02c8;
let mut r_345: Tstrata_types_Result_090e02c8;
t_125 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_126 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kc6d1220a();
t_127 = k_std_map_get_a108ffd7_u(t_125, v_124.clone(), t_126);
{ let __nm_s = t_127;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_130 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k823cc687();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_128: Tstrata_types_Json;
let mut t_129: Tstrata_types_Result_b92b7ad2;
v_128 = __f0;
t_129 = k_strata_kernel_json_de_types_AggregateId_8cc95ee0(v_128);
r_130 = Tstd_Option_b1cf306a { v: Arc::new(__nm_Tstd_Option_b1cf306a::C1(t_129)) };
}
_ => {
__nm_trap();
}
}
}
x_131 = r_130;
t_132 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_133 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k42c6c446();
t_134 = k_std_map_get_a108ffd7_u(t_132, v_124.clone(), t_133);
{ let __nm_s = t_134;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_137 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kbc56fc39();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_135: Tstrata_types_Json;
let mut t_136: Tstrata_types_Result_d3d5c62b;
v_135 = __f0;
t_136 = k_strata_kernel_json_de_types_AggregateKin_1ce56349(v_135);
r_137 = Tstd_Option_56bfc1f8 { v: Arc::new(__nm_Tstd_Option_56bfc1f8::C1(t_136)) };
}
_ => {
__nm_trap();
}
}
}
x_138 = r_137;
t_139 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_140 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k7fb83db9();
t_141 = k_std_map_get_a108ffd7_u(t_139, v_124.clone(), t_140);
{ let __nm_s = t_141;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_145 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k8c4282a6();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_142: Tstrata_types_Json;
v_142 = __f0;
r_145 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o7(v_142);
}
_ => {
__nm_trap();
}
}
}
x_146 = r_145;
t_147 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_148 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k61ae0e30();
t_149 = k_std_map_get_a108ffd7_u(t_147, v_124.clone(), t_148);
{ let __nm_s = t_149;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_153 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k8c4282a6();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_150: Tstrata_types_Json;
v_150 = __f0;
r_153 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o8(v_150);
}
_ => {
__nm_trap();
}
}
}
x_154 = r_153;
t_155 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_156 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k12c8e931();
t_157 = k_std_map_get_a108ffd7_u(t_155, v_124.clone(), t_156);
{ let __nm_s = t_157;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_161 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k8c4282a6();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_158: Tstrata_types_Json;
v_158 = __f0;
r_161 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o9(v_158);
}
_ => {
__nm_trap();
}
}
}
x_162 = r_161;
t_163 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_164 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kb0832210();
t_165 = k_std_map_get_a108ffd7_u(t_163, v_124.clone(), t_164);
{ let __nm_s = t_165;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_169 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_ke79baf77();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_166: Tstrata_types_Json;
v_166 = __f0;
r_169 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o10(v_166);
}
_ => {
__nm_trap();
}
}
}
x_170 = r_169;
t_171 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_172 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k545c9ecc();
t_173 = k_std_map_get_a108ffd7_u(t_171, v_124.clone(), t_172);
{ let __nm_s = t_173;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_176 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kb194e99c();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_174: Tstrata_types_Json;
let mut t_175: Tstrata_types_Result_f41683d1;
v_174 = __f0;
t_175 = k_strata_kernel_json_de_bool_96e37f39(v_174);
r_176 = Tstd_Option_32fdea85 { v: Arc::new(__nm_Tstd_Option_32fdea85::C1(t_175)) };
}
_ => {
__nm_trap();
}
}
}
x_177 = r_176;
t_178 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_179 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k8400bf03();
t_180 = k_std_map_get_a108ffd7_u(t_178, v_124.clone(), t_179);
{ let __nm_s = t_180;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_183 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k5a71b1d5();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_181: Tstrata_types_Json;
let mut t_182: Tstrata_types_Result_248e2173;
v_181 = __f0;
t_182 = k_strata_kernel_json_de_u32_8630af84(v_181);
r_183 = Tstd_Option_9b2c1158 { v: Arc::new(__nm_Tstd_Option_9b2c1158::C1(t_182)) };
}
_ => {
__nm_trap();
}
}
}
x_184 = r_183;
t_185 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_186 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k8561c192();
t_187 = k_std_map_get_a108ffd7_u(t_185, v_124.clone(), t_186);
{ let __nm_s = t_187;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_191 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kf01c1025();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_188: Tstrata_types_Json;
v_188 = __f0;
r_191 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o11(v_188);
}
_ => {
__nm_trap();
}
}
}
x_192 = r_191;
t_193 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_194 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k2e85def6();
t_195 = k_std_map_get_a108ffd7_u(t_193, v_124, t_194);
{ let __nm_s = t_195;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_199 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k0a4fc334();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_196: Tstrata_types_Json;
v_196 = __f0;
r_199 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o12(v_196);
}
_ => {
__nm_trap();
}
}
}
x_200 = r_199;
x_201 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kc8a98bce();
{ let __nm_s = x_131.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b1cf306a::C0 => {
r_208 = x_201;
}
__nm_Tstd_Option_b1cf306a::C1(__f0) => {
let mut v_202: Tstrata_types_Result_b92b7ad2;
v_202 = __f0.clone();
r_208 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o13(v_202, x_201);
}
_ => {
__nm_trap();
}
}
}
x_209 = r_208;
{ let __nm_s = x_138.clone();
match &*__nm_s.v {
__nm_Tstd_Option_56bfc1f8::C0 => {
r_216 = x_209;
}
__nm_Tstd_Option_56bfc1f8::C1(__f0) => {
let mut v_210: Tstrata_types_Result_d3d5c62b;
v_210 = __f0.clone();
r_216 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o14(v_210, x_209);
}
_ => {
__nm_trap();
}
}
}
x_217 = r_216;
{ let __nm_s = x_146.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cd06b2a2::C0 => {
r_224 = x_217;
}
__nm_Tstd_Option_cd06b2a2::C1(__f0) => {
let mut v_218: Tstrata_types_Result_af9d5fe1;
v_218 = __f0.clone();
r_224 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o15(v_218, x_217);
}
_ => {
__nm_trap();
}
}
}
x_225 = r_224;
{ let __nm_s = x_154.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cd06b2a2::C0 => {
r_232 = x_225;
}
__nm_Tstd_Option_cd06b2a2::C1(__f0) => {
let mut v_226: Tstrata_types_Result_af9d5fe1;
v_226 = __f0.clone();
r_232 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o16(v_226, x_225);
}
_ => {
__nm_trap();
}
}
}
x_233 = r_232;
{ let __nm_s = x_162.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cd06b2a2::C0 => {
r_240 = x_233;
}
__nm_Tstd_Option_cd06b2a2::C1(__f0) => {
let mut v_234: Tstrata_types_Result_af9d5fe1;
v_234 = __f0.clone();
r_240 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o17(v_234, x_233);
}
_ => {
__nm_trap();
}
}
}
x_241 = r_240;
{ let __nm_s = x_170.clone();
match &*__nm_s.v {
__nm_Tstd_Option_78d0d399::C0 => {
r_248 = x_241;
}
__nm_Tstd_Option_78d0d399::C1(__f0) => {
let mut v_242: Tstrata_types_Result_cb42b998;
v_242 = __f0.clone();
r_248 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o18(v_242, x_241);
}
_ => {
__nm_trap();
}
}
}
x_249 = r_248;
{ let __nm_s = x_177.clone();
match &*__nm_s.v {
__nm_Tstd_Option_32fdea85::C0 => {
r_256 = x_249;
}
__nm_Tstd_Option_32fdea85::C1(__f0) => {
let mut v_250: Tstrata_types_Result_f41683d1;
v_250 = __f0.clone();
r_256 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o19(v_250, x_249);
}
_ => {
__nm_trap();
}
}
}
x_257 = r_256;
{ let __nm_s = x_184.clone();
match &*__nm_s.v {
__nm_Tstd_Option_9b2c1158::C0 => {
r_264 = x_257;
}
__nm_Tstd_Option_9b2c1158::C1(__f0) => {
let mut v_258: Tstrata_types_Result_248e2173;
v_258 = __f0.clone();
r_264 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o20(v_258, x_257);
}
_ => {
__nm_trap();
}
}
}
x_265 = r_264;
{ let __nm_s = x_192.clone();
match &*__nm_s.v {
__nm_Tstd_Option_18833224::C0 => {
r_272 = x_265;
}
__nm_Tstd_Option_18833224::C1(__f0) => {
let mut v_266: Tstrata_types_Result_6fef6581;
v_266 = __f0.clone();
r_272 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o21(v_266, x_265);
}
_ => {
__nm_trap();
}
}
}
x_273 = r_272;
{ let __nm_s = x_200.clone();
match &*__nm_s.v {
__nm_Tstd_Option_78ae85ed::C0 => {
r_280 = x_273;
}
__nm_Tstd_Option_78ae85ed::C1(__f0) => {
let mut v_274: Tstrata_types_Result_a2423d7d;
v_274 = __f0.clone();
r_280 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o22(v_274, x_273);
}
_ => {
__nm_trap();
}
}
}
x_281 = r_280;
t_282 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kb4d0c1fd();
t_283 = t_282;
t_285 = 0u64;
t_286 = (x_281.len() as u64);
'l_L_287: loop {
__nm_tick("strata.kernel.json.de.types.AggregateDef");
let mut t_284: Tstd_Tuple2_c93ae201;
let mut r_291: Tstd_Option_28373926;
if ((((t_285) >= (t_286)) as u8)) != 0 {
break 'l_L_287;
} else {
}
t_284 = x_281[__nm_ix(t_285)].clone();
{ let __nm_s = t_283.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_291 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_284)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_288: Tstd_Tuple2_c93ae201;
v_288 = __f0.clone();
r_291 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o23(t_284, v_288, t_283);
}
_ => {
__nm_trap();
}
}
}
t_283 = r_291;
t_285 = (t_285).wrapping_add(1u64);
}
{ let __nm_s = t_283;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
r_344 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o6(x_131, x_138, x_146, x_154, x_162, x_170, x_177, x_184, x_192, x_200);
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_343: Tstd_Tuple2_c93ae201;
v_343 = __f0;
r_344 = Tstrata_types_Result_090e02c8 { v: Arc::new(__nm_Tstrata_types_Result_090e02c8::C1(v_343.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_345 = r_344;
return r_345;
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o6(mut x_131: Tstd_Option_b1cf306a, mut x_138: Tstd_Option_56bfc1f8, mut x_146: Tstd_Option_cd06b2a2, mut x_154: Tstd_Option_cd06b2a2, mut x_162: Tstd_Option_cd06b2a2, mut x_170: Tstd_Option_78d0d399, mut x_177: Tstd_Option_32fdea85, mut x_184: Tstd_Option_9b2c1158, mut x_192: Tstd_Option_18833224, mut x_200: Tstd_Option_78ae85ed) -> Tstrata_types_Result_090e02c8 {
let mut r_293: Tstrata_types_Result_b92b7ad2;
let mut r_342: Tstrata_types_Result_090e02c8;
let mut r_344: Tstrata_types_Result_090e02c8;
{ let __nm_s = x_131;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b1cf306a::C0 => {
r_293 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k1e7cacef();
}
__nm_Tstd_Option_b1cf306a::C1(__f0) => {
let mut v_292: Tstrata_types_Result_b92b7ad2;
v_292 = __f0;
r_293 = v_292;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_293;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b92b7ad2::C0(__f0) => {
let mut v_294: Tstrata_types_AggregateId;
let mut r_296: Tstrata_types_Result_d3d5c62b;
let mut r_340: Tstrata_types_Result_090e02c8;
v_294 = __f0;
{ let __nm_s = x_138;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_56bfc1f8::C0 => {
r_296 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k409790ce();
}
__nm_Tstd_Option_56bfc1f8::C1(__f0) => {
let mut v_295: Tstrata_types_Result_d3d5c62b;
v_295 = __f0;
r_296 = v_295;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_296;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d3d5c62b::C0(__f0) => {
let mut v_297: Tstrata_types_AggregateKind;
let mut r_299: Tstrata_types_Result_af9d5fe1;
let mut r_338: Tstrata_types_Result_090e02c8;
v_297 = __f0;
{ let __nm_s = x_146;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cd06b2a2::C0 => {
r_299 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k8593bdf0();
}
__nm_Tstd_Option_cd06b2a2::C1(__f0) => {
let mut v_298: Tstrata_types_Result_af9d5fe1;
v_298 = __f0;
r_299 = v_298;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_299;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
let mut v_300: Tstd_Option_e67dac91;
let mut r_302: Tstrata_types_Result_af9d5fe1;
let mut r_336: Tstrata_types_Result_090e02c8;
v_300 = __f0;
{ let __nm_s = x_154;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cd06b2a2::C0 => {
r_302 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k8593bdf0();
}
__nm_Tstd_Option_cd06b2a2::C1(__f0) => {
let mut v_301: Tstrata_types_Result_af9d5fe1;
v_301 = __f0;
r_302 = v_301;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_302;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
let mut v_303: Tstd_Option_e67dac91;
let mut r_305: Tstrata_types_Result_af9d5fe1;
let mut r_334: Tstrata_types_Result_090e02c8;
v_303 = __f0;
{ let __nm_s = x_162;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cd06b2a2::C0 => {
r_305 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k8593bdf0();
}
__nm_Tstd_Option_cd06b2a2::C1(__f0) => {
let mut v_304: Tstrata_types_Result_af9d5fe1;
v_304 = __f0;
r_305 = v_304;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_305;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
let mut v_306: Tstd_Option_e67dac91;
let mut r_308: Tstrata_types_Result_cb42b998;
let mut r_332: Tstrata_types_Result_090e02c8;
v_306 = __f0;
{ let __nm_s = x_170;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_78d0d399::C0 => {
r_308 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k6910f983();
}
__nm_Tstd_Option_78d0d399::C1(__f0) => {
let mut v_307: Tstrata_types_Result_cb42b998;
v_307 = __f0;
r_308 = v_307;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_308;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cb42b998::C0(__f0) => {
let mut v_309: Tstd_Option_e029f5cd;
let mut r_311: Tstrata_types_Result_f41683d1;
let mut r_330: Tstrata_types_Result_090e02c8;
v_309 = __f0;
{ let __nm_s = x_177;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_32fdea85::C0 => {
r_311 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kb72de8aa();
}
__nm_Tstd_Option_32fdea85::C1(__f0) => {
let mut v_310: Tstrata_types_Result_f41683d1;
v_310 = __f0;
r_311 = v_310;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_311;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
let mut v_312: u8;
let mut r_314: Tstrata_types_Result_248e2173;
let mut r_328: Tstrata_types_Result_090e02c8;
v_312 = __f0;
{ let __nm_s = x_184;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9b2c1158::C0 => {
r_314 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k88ce5e02();
}
__nm_Tstd_Option_9b2c1158::C1(__f0) => {
let mut v_313: Tstrata_types_Result_248e2173;
v_313 = __f0;
r_314 = v_313;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_314;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_248e2173::C0(__f0) => {
let mut v_315: u32;
let mut r_317: Tstrata_types_Result_6fef6581;
let mut r_326: Tstrata_types_Result_090e02c8;
v_315 = __f0;
{ let __nm_s = x_192;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_18833224::C0 => {
r_317 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k2fb22998();
}
__nm_Tstd_Option_18833224::C1(__f0) => {
let mut v_316: Tstrata_types_Result_6fef6581;
v_316 = __f0;
r_317 = v_316;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_317;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6fef6581::C0(__f0) => {
let mut v_318: Tstd_Option_d2b846bf;
let mut r_320: Tstrata_types_Result_a2423d7d;
let mut r_324: Tstrata_types_Result_090e02c8;
v_318 = __f0;
{ let __nm_s = x_200;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_78ae85ed::C0 => {
r_320 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kb9009bdd();
}
__nm_Tstd_Option_78ae85ed::C1(__f0) => {
let mut v_319: Tstrata_types_Result_a2423d7d;
v_319 = __f0;
r_320 = v_319;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_320;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a2423d7d::C0(__f0) => {
let mut v_321: Tstd_Option_2ff8609c;
let mut t_322: Tstrata_types_AggregateDef;
v_321 = __f0;
t_322 = Tstrata_types_AggregateDef { f_0: v_294, f_1: v_297, f_2: v_300, f_3: v_303, f_4: v_306, f_5: v_309, f_6: v_312, f_7: v_315, f_8: v_318, f_9: v_321 };
r_324 = Tstrata_types_Result_090e02c8 { v: Arc::new(__nm_Tstrata_types_Result_090e02c8::C0(t_322)) };
}
__nm_Tstrata_types_Result_a2423d7d::C1(__f0) => {
let mut v_323: Arc<String>;
v_323 = __f0;
r_324 = Tstrata_types_Result_090e02c8 { v: Arc::new(__nm_Tstrata_types_Result_090e02c8::C1(v_323)) };
}
_ => {
__nm_trap();
}
}
}
r_326 = r_324;
}
__nm_Tstrata_types_Result_6fef6581::C1(__f0) => {
let mut v_325: Arc<String>;
v_325 = __f0;
r_326 = Tstrata_types_Result_090e02c8 { v: Arc::new(__nm_Tstrata_types_Result_090e02c8::C1(v_325)) };
}
_ => {
__nm_trap();
}
}
}
r_328 = r_326;
}
__nm_Tstrata_types_Result_248e2173::C1(__f0) => {
let mut v_327: Arc<String>;
v_327 = __f0;
r_328 = Tstrata_types_Result_090e02c8 { v: Arc::new(__nm_Tstrata_types_Result_090e02c8::C1(v_327)) };
}
_ => {
__nm_trap();
}
}
}
r_330 = r_328;
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
let mut v_329: Arc<String>;
v_329 = __f0;
r_330 = Tstrata_types_Result_090e02c8 { v: Arc::new(__nm_Tstrata_types_Result_090e02c8::C1(v_329)) };
}
_ => {
__nm_trap();
}
}
}
r_332 = r_330;
}
__nm_Tstrata_types_Result_cb42b998::C1(__f0) => {
let mut v_331: Arc<String>;
v_331 = __f0;
r_332 = Tstrata_types_Result_090e02c8 { v: Arc::new(__nm_Tstrata_types_Result_090e02c8::C1(v_331)) };
}
_ => {
__nm_trap();
}
}
}
r_334 = r_332;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_333: Arc<String>;
v_333 = __f0;
r_334 = Tstrata_types_Result_090e02c8 { v: Arc::new(__nm_Tstrata_types_Result_090e02c8::C1(v_333)) };
}
_ => {
__nm_trap();
}
}
}
r_336 = r_334;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_335: Arc<String>;
v_335 = __f0;
r_336 = Tstrata_types_Result_090e02c8 { v: Arc::new(__nm_Tstrata_types_Result_090e02c8::C1(v_335)) };
}
_ => {
__nm_trap();
}
}
}
r_338 = r_336;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_337: Arc<String>;
v_337 = __f0;
r_338 = Tstrata_types_Result_090e02c8 { v: Arc::new(__nm_Tstrata_types_Result_090e02c8::C1(v_337)) };
}
_ => {
__nm_trap();
}
}
}
r_340 = r_338;
}
__nm_Tstrata_types_Result_d3d5c62b::C1(__f0) => {
let mut v_339: Arc<String>;
v_339 = __f0;
r_340 = Tstrata_types_Result_090e02c8 { v: Arc::new(__nm_Tstrata_types_Result_090e02c8::C1(v_339)) };
}
_ => {
__nm_trap();
}
}
}
r_342 = r_340;
}
__nm_Tstrata_types_Result_b92b7ad2::C1(__f0) => {
let mut v_341: Arc<String>;
v_341 = __f0;
r_342 = Tstrata_types_Result_090e02c8 { v: Arc::new(__nm_Tstrata_types_Result_090e02c8::C1(v_341)) };
}
_ => {
__nm_trap();
}
}
}
r_344 = r_342;
return r_344;
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o7(mut v_142: Tstrata_types_Json) -> Tstd_Option_cd06b2a2 {
let mut t_143: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_144: Tstrata_types_Result_af9d5fe1;
let mut r_145: Tstd_Option_cd06b2a2;
t_143 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_144 = k_strata_kernel_json_de_option_4b37a427_u(t_143, v_142);
r_145 = Tstd_Option_cd06b2a2 { v: Arc::new(__nm_Tstd_Option_cd06b2a2::C1(t_144)) };
return r_145;
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o8(mut v_150: Tstrata_types_Json) -> Tstd_Option_cd06b2a2 {
let mut t_151: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_152: Tstrata_types_Result_af9d5fe1;
let mut r_153: Tstd_Option_cd06b2a2;
t_151 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_152 = k_strata_kernel_json_de_option_4b37a427_u(t_151, v_150);
r_153 = Tstd_Option_cd06b2a2 { v: Arc::new(__nm_Tstd_Option_cd06b2a2::C1(t_152)) };
return r_153;
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o9(mut v_158: Tstrata_types_Json) -> Tstd_Option_cd06b2a2 {
let mut t_159: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_160: Tstrata_types_Result_af9d5fe1;
let mut r_161: Tstd_Option_cd06b2a2;
t_159 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_160 = k_strata_kernel_json_de_option_4b37a427_u(t_159, v_158);
r_161 = Tstd_Option_cd06b2a2 { v: Arc::new(__nm_Tstd_Option_cd06b2a2::C1(t_160)) };
return r_161;
}

pub fn k_strata_kernel_json_de_types_AggregateId_8cc95ee0(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_b92b7ad2 {
let mut t_0: Tstrata_types_Result_bf59562b;
let mut r_14: Tstrata_types_Result_b92b7ad2;
t_0 = k_strata_kernel_json_de_str_172dcb3a(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_1: Arc<String>;
let mut t_2: Tstrata_types_Result_3fb97f13;
let mut r_12: Tstrata_types_Result_b92b7ad2;
v_1 = __f0;
t_2 = k_strata_kernel_model_AggregateId_new_d11471d3(v_1);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3fb97f13::C0(__f0) => {
let mut v_3: Tstrata_types_AggregateId;
v_3 = __f0;
r_12 = Tstrata_types_Result_b92b7ad2 { v: Arc::new(__nm_Tstrata_types_Result_b92b7ad2::C0(v_3)) };
}
__nm_Tstrata_types_Result_3fb97f13::C1(__f0) => {
let mut v_4: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
v_4 = __f0;
t_5 = k_strata_kernel_json_de_types_AggregateId_8cc95ee0_k8f4049ae();
t_6 = __nm_cat(t_5, &*{v_4.f_0});
t_7 = k_strata_kernel_json_de_types_AggregateId_8cc95ee0_k46800ef6();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = __nm_cat(t_8, &*{v_4.f_1});
t_10 = k_strata_kernel_json_de_types_AggregateId_8cc95ee0_kf7257b0f();
t_11 = __nm_cat(t_9, &*{t_10});
r_12 = Tstrata_types_Result_b92b7ad2 { v: Arc::new(__nm_Tstrata_types_Result_b92b7ad2::C1(t_11)) };
}
_ => {
__nm_trap();
}
}
}
r_14 = r_12;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_13: Arc<String>;
v_13 = __f0;
r_14 = Tstrata_types_Result_b92b7ad2 { v: Arc::new(__nm_Tstrata_types_Result_b92b7ad2::C1(v_13)) };
}
_ => {
__nm_trap();
}
}
}
return r_14;
}

fn k_strata_kernel_json_de_types_AggregateId_8cc95ee0_k46800ef6__nm_init() -> Arc<String> {
return Arc::new(String::from(" breaks its "));
}

pub fn k_strata_kernel_json_de_types_AggregateId_8cc95ee0_k46800ef6() -> Arc<String> { __nm_konst(10387132992301183324u64, "k_strata_kernel_json_de_types_AggregateId_8cc95ee0_k46800ef6", k_strata_kernel_json_de_types_AggregateId_8cc95ee0_k46800ef6__nm_init) }

fn k_strata_kernel_json_de_types_AggregateId_8cc95ee0_k8f4049ae__nm_init() -> Arc<String> {
return Arc::new(String::from("a value of type "));
}

pub fn k_strata_kernel_json_de_types_AggregateId_8cc95ee0_k8f4049ae() -> Arc<String> { __nm_konst(4112248855635367457u64, "k_strata_kernel_json_de_types_AggregateId_8cc95ee0_k8f4049ae", k_strata_kernel_json_de_types_AggregateId_8cc95ee0_k8f4049ae__nm_init) }

fn k_strata_kernel_json_de_types_AggregateId_8cc95ee0_kf7257b0f__nm_init() -> Arc<String> {
return Arc::new(String::from(" constraint"));
}

pub fn k_strata_kernel_json_de_types_AggregateId_8cc95ee0_kf7257b0f() -> Arc<String> { __nm_konst(4161152747235368485u64, "k_strata_kernel_json_de_types_AggregateId_8cc95ee0_kf7257b0f", k_strata_kernel_json_de_types_AggregateId_8cc95ee0_kf7257b0f__nm_init) }

pub fn k_strata_kernel_json_de_types_AggregateKin_1ce56349(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_d3d5c62b {
let mut r_128: Tstrata_types_Result_d3d5c62b;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_5: Arc<String>;
let mut x_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: u8;
let mut r_28: Tstrata_types_Result_d3d5c62b;
v_5 = __f0.clone();
x_6 = v_5;
t_7 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_k6e3c211d();
t_8 = __nm_seq(&*{x_6.clone()}, &*{t_7});
if (t_8) != 0 {
r_28 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_k6da8b5a0();
} else {
let mut t_9: Arc<String>;
let mut t_10: u8;
let mut r_27: Tstrata_types_Result_d3d5c62b;
t_9 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_k1d02de38();
t_10 = __nm_seq(&*{x_6.clone()}, &*{t_9});
if (t_10) != 0 {
r_27 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_k2aad82a1();
} else {
let mut t_11: Arc<String>;
let mut t_12: u8;
let mut r_26: Tstrata_types_Result_d3d5c62b;
t_11 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_k6c684b40();
t_12 = __nm_seq(&*{x_6.clone()}, &*{t_11});
if (t_12) != 0 {
r_26 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_k47cf3c90();
} else {
let mut t_13: Arc<String>;
let mut t_14: u8;
let mut r_25: Tstrata_types_Result_d3d5c62b;
t_13 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_kcfadc42a();
t_14 = __nm_seq(&*{x_6.clone()}, &*{t_13});
if (t_14) != 0 {
r_25 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_k39fe85f7();
} else {
let mut t_15: Arc<String>;
let mut t_16: u8;
let mut r_24: Tstrata_types_Result_d3d5c62b;
t_15 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_k0f543c53();
t_16 = __nm_seq(&*{x_6.clone()}, &*{t_15});
if (t_16) != 0 {
r_24 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_k14466bab();
} else {
let mut t_17: Arc<String>;
let mut t_18: u8;
let mut r_23: Tstrata_types_Result_d3d5c62b;
t_17 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_ke406a719();
t_18 = __nm_seq(&*{x_6.clone()}, &*{t_17});
if (t_18) != 0 {
r_23 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_k1b210aee();
} else {
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
t_19 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_kb15e8e60();
t_20 = __nm_cat(t_19, &*{x_6});
t_21 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_k4e63ed18();
t_22 = __nm_cat(t_20, &*{t_21});
r_23 = Tstrata_types_Result_d3d5c62b { v: Arc::new(__nm_Tstrata_types_Result_d3d5c62b::C1(t_22)) };
}
r_24 = r_23;
}
r_25 = r_24;
}
r_26 = r_25;
}
r_27 = r_26;
}
r_28 = r_27;
}
r_128 = r_28;
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_31: Tstd_Map_3e2222ea;
let mut t_32: Big;
let mut t_33: Big;
let mut t_34: u8;
let mut r_127: Tstrata_types_Result_d3d5c62b;
v_31 = __f0.clone();
t_32 = k_std_map_size_a9803e75(v_31.clone());
t_33 = Big::S(1i64);
t_34 = __nm_beq(t_32, t_33);
if (t_34) != 0 {
let mut t_35: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_36: Big;
let mut t_37: Big;
let mut t_38: Tstd_Tuple2_10f8778a;
let mut t_39: Arc<String>;
let mut t_40: u8;
let mut r_126: Tstrata_types_Result_d3d5c62b;
t_35 = k_std_map_entries_cdcfb600(v_31);
t_36 = Big::S(0i64);
t_37 = __nm_bofu((((t_35.len() as u64)) as u128));
if (((__nm_blt(t_36.clone(), Big::S(0i64))) | (__nm_ble(t_37, t_36.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.AggregateKind", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_38 = {t_35}[__nm_ix(((__nm_btos(t_36)) as u64))].clone();
t_39 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_k6e3c211d();
t_40 = __nm_seq(&*{t_38.f_0.clone()}, &*{t_39});
if (t_40) != 0 {
let mut r_51: Tstrata_types_Result_d3d5c62b;
{ let __nm_s = t_38.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_51 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_k6da8b5a0();
}
_ => {
let mut t_42: Arc<String>;
t_42 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_k4eb68897();
r_51 = k_strata_kernel_json_de_invalid_dcd8944e_u(t_38.f_1, t_42);
}
}
}
r_126 = r_51;
} else {
let mut t_52: Arc<String>;
let mut t_53: u8;
let mut r_125: Tstrata_types_Result_d3d5c62b;
t_52 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_k1d02de38();
t_53 = __nm_seq(&*{t_38.f_0.clone()}, &*{t_52});
if (t_53) != 0 {
let mut r_64: Tstrata_types_Result_d3d5c62b;
{ let __nm_s = t_38.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_64 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_k2aad82a1();
}
_ => {
let mut t_55: Arc<String>;
t_55 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_k4eb68897();
r_64 = k_strata_kernel_json_de_invalid_dcd8944e_u(t_38.f_1, t_55);
}
}
}
r_125 = r_64;
} else {
let mut t_65: Arc<String>;
let mut t_66: u8;
let mut r_124: Tstrata_types_Result_d3d5c62b;
t_65 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_k6c684b40();
t_66 = __nm_seq(&*{t_38.f_0.clone()}, &*{t_65});
if (t_66) != 0 {
let mut r_77: Tstrata_types_Result_d3d5c62b;
{ let __nm_s = t_38.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_77 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_k47cf3c90();
}
_ => {
let mut t_68: Arc<String>;
t_68 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_k4eb68897();
r_77 = k_strata_kernel_json_de_invalid_dcd8944e_u(t_38.f_1, t_68);
}
}
}
r_124 = r_77;
} else {
let mut t_78: Arc<String>;
let mut t_79: u8;
let mut r_123: Tstrata_types_Result_d3d5c62b;
t_78 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_kcfadc42a();
t_79 = __nm_seq(&*{t_38.f_0.clone()}, &*{t_78});
if (t_79) != 0 {
let mut r_90: Tstrata_types_Result_d3d5c62b;
{ let __nm_s = t_38.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_90 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_k39fe85f7();
}
_ => {
let mut t_81: Arc<String>;
t_81 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_k4eb68897();
r_90 = k_strata_kernel_json_de_invalid_dcd8944e_u(t_38.f_1, t_81);
}
}
}
r_123 = r_90;
} else {
let mut t_91: Arc<String>;
let mut t_92: u8;
let mut r_122: Tstrata_types_Result_d3d5c62b;
t_91 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_k0f543c53();
t_92 = __nm_seq(&*{t_38.f_0.clone()}, &*{t_91});
if (t_92) != 0 {
let mut r_103: Tstrata_types_Result_d3d5c62b;
{ let __nm_s = t_38.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_103 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_k14466bab();
}
_ => {
let mut t_94: Arc<String>;
t_94 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_k4eb68897();
r_103 = k_strata_kernel_json_de_invalid_dcd8944e_u(t_38.f_1, t_94);
}
}
}
r_122 = r_103;
} else {
let mut t_104: Arc<String>;
let mut t_105: u8;
let mut r_121: Tstrata_types_Result_d3d5c62b;
t_104 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_ke406a719();
t_105 = __nm_seq(&*{t_38.f_0.clone()}, &*{t_104});
if (t_105) != 0 {
let mut r_116: Tstrata_types_Result_d3d5c62b;
{ let __nm_s = t_38.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_116 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_k1b210aee();
}
_ => {
let mut t_107: Arc<String>;
t_107 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_k4eb68897();
r_116 = k_strata_kernel_json_de_invalid_dcd8944e_u(t_38.f_1, t_107);
}
}
}
r_121 = r_116;
} else {
let mut t_117: Arc<String>;
let mut t_118: Arc<String>;
let mut t_119: Arc<String>;
let mut t_120: Arc<String>;
t_117 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_kb15e8e60();
t_118 = __nm_cat(t_117, &*{t_38.f_0});
t_119 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_k4e63ed18();
t_120 = __nm_cat(t_118, &*{t_119});
r_121 = Tstrata_types_Result_d3d5c62b { v: Arc::new(__nm_Tstrata_types_Result_d3d5c62b::C1(t_120)) };
}
r_122 = r_121;
}
r_123 = r_122;
}
r_124 = r_123;
}
r_125 = r_124;
}
r_126 = r_125;
}
r_127 = r_126;
} else {
r_127 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_k5627824e();
}
r_128 = r_127;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_kd8a10b41();
r_128 = k_strata_kernel_json_de_invalid_dcd8944e_u(a0, t_0);
}
}
}
return r_128;
}

fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_k0f543c53__nm_init() -> Arc<String> {
return Arc::new(String::from("maximum"));
}

pub fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_k0f543c53() -> Arc<String> { __nm_konst(4296764623150106646u64, "k_strata_kernel_json_de_types_AggregateKin_1ce56349_k0f543c53", k_strata_kernel_json_de_types_AggregateKin_1ce56349_k0f543c53__nm_init) }

fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_k14466bab__nm_init() -> Tstrata_types_Result_d3d5c62b {
let mut t_0: Tstrata_types_AggregateKind;
t_0 = Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C4) };
return Tstrata_types_Result_d3d5c62b { v: Arc::new(__nm_Tstrata_types_Result_d3d5c62b::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_k14466bab() -> Tstrata_types_Result_d3d5c62b { __nm_konst(12487221378071774744u64, "k_strata_kernel_json_de_types_AggregateKin_1ce56349_k14466bab", k_strata_kernel_json_de_types_AggregateKin_1ce56349_k14466bab__nm_init) }

fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_k1b210aee__nm_init() -> Tstrata_types_Result_d3d5c62b {
let mut t_0: Tstrata_types_AggregateKind;
t_0 = Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C5) };
return Tstrata_types_Result_d3d5c62b { v: Arc::new(__nm_Tstrata_types_Result_d3d5c62b::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_k1b210aee() -> Tstrata_types_Result_d3d5c62b { __nm_konst(671584721062910169u64, "k_strata_kernel_json_de_types_AggregateKin_1ce56349_k1b210aee", k_strata_kernel_json_de_types_AggregateKin_1ce56349_k1b210aee__nm_init) }

fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_k1d02de38__nm_init() -> Arc<String> {
return Arc::new(String::from("sum"));
}

pub fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_k1d02de38() -> Arc<String> { __nm_konst(8137151324223745364u64, "k_strata_kernel_json_de_types_AggregateKin_1ce56349_k1d02de38", k_strata_kernel_json_de_types_AggregateKin_1ce56349_k1d02de38__nm_init) }

fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_k2aad82a1__nm_init() -> Tstrata_types_Result_d3d5c62b {
let mut t_0: Tstrata_types_AggregateKind;
t_0 = Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C1) };
return Tstrata_types_Result_d3d5c62b { v: Arc::new(__nm_Tstrata_types_Result_d3d5c62b::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_k2aad82a1() -> Tstrata_types_Result_d3d5c62b { __nm_konst(9406531396363255443u64, "k_strata_kernel_json_de_types_AggregateKin_1ce56349_k2aad82a1", k_strata_kernel_json_de_types_AggregateKin_1ce56349_k2aad82a1__nm_init) }

fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_k39fe85f7__nm_init() -> Tstrata_types_Result_d3d5c62b {
let mut t_0: Tstrata_types_AggregateKind;
t_0 = Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C3) };
return Tstrata_types_Result_d3d5c62b { v: Arc::new(__nm_Tstrata_types_Result_d3d5c62b::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_k39fe85f7() -> Tstrata_types_Result_d3d5c62b { __nm_konst(1260039796849318320u64, "k_strata_kernel_json_de_types_AggregateKin_1ce56349_k39fe85f7", k_strata_kernel_json_de_types_AggregateKin_1ce56349_k39fe85f7__nm_init) }

fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_k47cf3c90__nm_init() -> Tstrata_types_Result_d3d5c62b {
let mut t_0: Tstrata_types_AggregateKind;
t_0 = Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C2) };
return Tstrata_types_Result_d3d5c62b { v: Arc::new(__nm_Tstrata_types_Result_d3d5c62b::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_k47cf3c90() -> Tstrata_types_Result_d3d5c62b { __nm_konst(15332810855313288645u64, "k_strata_kernel_json_de_types_AggregateKin_1ce56349_k47cf3c90", k_strata_kernel_json_de_types_AggregateKin_1ce56349_k47cf3c90__nm_init) }

fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_k4e63ed18__nm_init() -> Arc<String> {
return Arc::new(String::from("`, expected one of `count`, `sum`, `average`, `minimum`, `maximum`, `top`"));
}

pub fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_k4e63ed18() -> Arc<String> { __nm_konst(8867036907592568297u64, "k_strata_kernel_json_de_types_AggregateKin_1ce56349_k4e63ed18", k_strata_kernel_json_de_types_AggregateKin_1ce56349_k4e63ed18__nm_init) }

fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_k4eb68897__nm_init() -> Arc<String> {
return Arc::new(String::from("unit"));
}

pub fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_k4eb68897() -> Arc<String> { __nm_konst(15964726492081998720u64, "k_strata_kernel_json_de_types_AggregateKin_1ce56349_k4eb68897", k_strata_kernel_json_de_types_AggregateKin_1ce56349_k4eb68897__nm_init) }

fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_k5627824e__nm_init() -> Tstrata_types_Result_d3d5c62b {
return Tstrata_types_Result_d3d5c62b { v: Arc::new(__nm_Tstrata_types_Result_d3d5c62b::C1(Arc::new(String::from("invalid value: map, expected map with a single key")))) };
}

pub fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_k5627824e() -> Tstrata_types_Result_d3d5c62b { __nm_konst(7000108542105725882u64, "k_strata_kernel_json_de_types_AggregateKin_1ce56349_k5627824e", k_strata_kernel_json_de_types_AggregateKin_1ce56349_k5627824e__nm_init) }

fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_k6c684b40__nm_init() -> Arc<String> {
return Arc::new(String::from("average"));
}

pub fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_k6c684b40() -> Arc<String> { __nm_konst(14147494279887960870u64, "k_strata_kernel_json_de_types_AggregateKin_1ce56349_k6c684b40", k_strata_kernel_json_de_types_AggregateKin_1ce56349_k6c684b40__nm_init) }

fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_k6da8b5a0__nm_init() -> Tstrata_types_Result_d3d5c62b {
let mut t_0: Tstrata_types_AggregateKind;
t_0 = Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C0) };
return Tstrata_types_Result_d3d5c62b { v: Arc::new(__nm_Tstrata_types_Result_d3d5c62b::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_k6da8b5a0() -> Tstrata_types_Result_d3d5c62b { __nm_konst(5167769643406509667u64, "k_strata_kernel_json_de_types_AggregateKin_1ce56349_k6da8b5a0", k_strata_kernel_json_de_types_AggregateKin_1ce56349_k6da8b5a0__nm_init) }

fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_k6e3c211d__nm_init() -> Arc<String> {
return Arc::new(String::from("count"));
}

pub fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_k6e3c211d() -> Arc<String> { __nm_konst(2666214853895709067u64, "k_strata_kernel_json_de_types_AggregateKin_1ce56349_k6e3c211d", k_strata_kernel_json_de_types_AggregateKin_1ce56349_k6e3c211d__nm_init) }

fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_kb15e8e60__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown variant `"));
}

pub fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_kb15e8e60() -> Arc<String> { __nm_konst(16674110550006802224u64, "k_strata_kernel_json_de_types_AggregateKin_1ce56349_kb15e8e60", k_strata_kernel_json_de_types_AggregateKin_1ce56349_kb15e8e60__nm_init) }

fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_kcfadc42a__nm_init() -> Arc<String> {
return Arc::new(String::from("minimum"));
}

pub fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_kcfadc42a() -> Arc<String> { __nm_konst(241812718957816653u64, "k_strata_kernel_json_de_types_AggregateKin_1ce56349_kcfadc42a", k_strata_kernel_json_de_types_AggregateKin_1ce56349_kcfadc42a__nm_init) }

fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_kd8a10b41__nm_init() -> Arc<String> {
return Arc::new(String::from("string or map"));
}

pub fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_kd8a10b41() -> Arc<String> { __nm_konst(9508514072938196705u64, "k_strata_kernel_json_de_types_AggregateKin_1ce56349_kd8a10b41", k_strata_kernel_json_de_types_AggregateKin_1ce56349_kd8a10b41__nm_init) }

fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_ke406a719__nm_init() -> Arc<String> {
return Arc::new(String::from("top"));
}

pub fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_ke406a719() -> Arc<String> { __nm_konst(15872966734737061657u64, "k_strata_kernel_json_de_types_AggregateKin_1ce56349_ke406a719", k_strata_kernel_json_de_types_AggregateKin_1ce56349_ke406a719__nm_init) }

pub fn k_strata_kernel_json_de_types_ArgSource_05524e0e(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_f510002f {
let mut r_158: Tstrata_types_Result_f510002f;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_5: Arc<String>;
v_5 = __f0.clone();
r_158 = k_strata_kernel_json_de_types_ArgSource_05524e0e_o0(v_5);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_31: Tstd_Map_3e2222ea;
v_31 = __f0.clone();
r_158 = k_strata_kernel_json_de_types_ArgSource_05524e0e_o1(v_31);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_ArgSource_05524e0e_k99d77368();
r_158 = k_strata_kernel_json_de_invalid_aba98743_u(a0, t_0);
}
}
}
return r_158;
}

fn k_strata_kernel_json_de_types_ArgSource_05524e0e_k0b889335__nm_init() -> Tstd_Option_f2e77094 {
return Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C0) };
}

pub fn k_strata_kernel_json_de_types_ArgSource_05524e0e_k0b889335() -> Tstd_Option_f2e77094 { __nm_konst(9282252861953074833u64, "k_strata_kernel_json_de_types_ArgSource_05524e0e_k0b889335", k_strata_kernel_json_de_types_ArgSource_05524e0e_k0b889335__nm_init) }

fn k_strata_kernel_json_de_types_ArgSource_05524e0e_k1affa4f5__nm_init() -> Tstrata_types_Result_f510002f {
return Tstrata_types_Result_f510002f { v: Arc::new(__nm_Tstrata_types_Result_f510002f::C1(Arc::new(String::from("invalid type: unit variant, expected struct variant")))) };
}

pub fn k_strata_kernel_json_de_types_ArgSource_05524e0e_k1affa4f5() -> Tstrata_types_Result_f510002f { __nm_konst(960312750876445106u64, "k_strata_kernel_json_de_types_ArgSource_05524e0e_k1affa4f5", k_strata_kernel_json_de_types_ArgSource_05524e0e_k1affa4f5__nm_init) }

fn k_strata_kernel_json_de_types_ArgSource_05524e0e_k1fe82492__nm_init() -> Arc<String> {
return Arc::new(String::from("Route"));
}

pub fn k_strata_kernel_json_de_types_ArgSource_05524e0e_k1fe82492() -> Arc<String> { __nm_konst(11316225421315562076u64, "k_strata_kernel_json_de_types_ArgSource_05524e0e_k1fe82492", k_strata_kernel_json_de_types_ArgSource_05524e0e_k1fe82492__nm_init) }

fn k_strata_kernel_json_de_types_ArgSource_05524e0e_k3552f4e2__nm_init() -> Arc<String> {
return Arc::new(String::from("Setting"));
}

pub fn k_strata_kernel_json_de_types_ArgSource_05524e0e_k3552f4e2() -> Arc<String> { __nm_konst(5356129984420268347u64, "k_strata_kernel_json_de_types_ArgSource_05524e0e_k3552f4e2", k_strata_kernel_json_de_types_ArgSource_05524e0e_k3552f4e2__nm_init) }

fn k_strata_kernel_json_de_types_ArgSource_05524e0e_k3d08d495__nm_init() -> Arc<String> {
return Arc::new(String::from("Request"));
}

pub fn k_strata_kernel_json_de_types_ArgSource_05524e0e_k3d08d495() -> Arc<String> { __nm_konst(4705471169710099580u64, "k_strata_kernel_json_de_types_ArgSource_05524e0e_k3d08d495", k_strata_kernel_json_de_types_ArgSource_05524e0e_k3d08d495__nm_init) }

fn k_strata_kernel_json_de_types_ArgSource_05524e0e_k3ddb3252__nm_init() -> Tstrata_types_Result_f510002f {
let mut t_0: Tstrata_types_ArgSource;
t_0 = Tstrata_types_ArgSource { v: Arc::new(__nm_Tstrata_types_ArgSource::C5) };
return Tstrata_types_Result_f510002f { v: Arc::new(__nm_Tstrata_types_Result_f510002f::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_ArgSource_05524e0e_k3ddb3252() -> Tstrata_types_Result_f510002f { __nm_konst(14748038908892126608u64, "k_strata_kernel_json_de_types_ArgSource_05524e0e_k3ddb3252", k_strata_kernel_json_de_types_ArgSource_05524e0e_k3ddb3252__nm_init) }

fn k_strata_kernel_json_de_types_ArgSource_05524e0e_k42c60129__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `attribute`")))) };
}

pub fn k_strata_kernel_json_de_types_ArgSource_05524e0e_k42c60129() -> Tstrata_types_Result_bf59562b { __nm_konst(9387731359069147765u64, "k_strata_kernel_json_de_types_ArgSource_05524e0e_k42c60129", k_strata_kernel_json_de_types_ArgSource_05524e0e_k42c60129__nm_init) }

fn k_strata_kernel_json_de_types_ArgSource_05524e0e_k53911e06__nm_init() -> Arc<String> {
return Arc::new(String::from("Section"));
}

pub fn k_strata_kernel_json_de_types_ArgSource_05524e0e_k53911e06() -> Arc<String> { __nm_konst(6593295809843610995u64, "k_strata_kernel_json_de_types_ArgSource_05524e0e_k53911e06", k_strata_kernel_json_de_types_ArgSource_05524e0e_k53911e06__nm_init) }

fn k_strata_kernel_json_de_types_ArgSource_05524e0e_k7ee6cc89__nm_init() -> Arc<String> {
return Arc::new(String::from("attribute"));
}

pub fn k_strata_kernel_json_de_types_ArgSource_05524e0e_k7ee6cc89() -> Arc<String> { __nm_konst(13621214145828125833u64, "k_strata_kernel_json_de_types_ArgSource_05524e0e_k7ee6cc89", k_strata_kernel_json_de_types_ArgSource_05524e0e_k7ee6cc89__nm_init) }

fn k_strata_kernel_json_de_types_ArgSource_05524e0e_k80bf3299__nm_init() -> Arc<String> {
return Arc::new(String::from("Principal"));
}

pub fn k_strata_kernel_json_de_types_ArgSource_05524e0e_k80bf3299() -> Arc<String> { __nm_konst(1636756789118758880u64, "k_strata_kernel_json_de_types_ArgSource_05524e0e_k80bf3299", k_strata_kernel_json_de_types_ArgSource_05524e0e_k80bf3299__nm_init) }

fn k_strata_kernel_json_de_types_ArgSource_05524e0e_k889059e5__nm_init() -> Arc<String> {
return Arc::new(String::from("unit"));
}

pub fn k_strata_kernel_json_de_types_ArgSource_05524e0e_k889059e5() -> Arc<String> { __nm_konst(7480220146916196449u64, "k_strata_kernel_json_de_types_ArgSource_05524e0e_k889059e5", k_strata_kernel_json_de_types_ArgSource_05524e0e_k889059e5__nm_init) }

fn k_strata_kernel_json_de_types_ArgSource_05524e0e_k99d77368__nm_init() -> Arc<String> {
return Arc::new(String::from("string or map"));
}

pub fn k_strata_kernel_json_de_types_ArgSource_05524e0e_k99d77368() -> Arc<String> { __nm_konst(525704925536383245u64, "k_strata_kernel_json_de_types_ArgSource_05524e0e_k99d77368", k_strata_kernel_json_de_types_ArgSource_05524e0e_k99d77368__nm_init) }

fn k_strata_kernel_json_de_types_ArgSource_05524e0e_kb243c227__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_ArgSource_05524e0e_kb243c227() -> Tstd_Option_28373926 { __nm_konst(17121697067992823523u64, "k_strata_kernel_json_de_types_ArgSource_05524e0e_kb243c227", k_strata_kernel_json_de_types_ArgSource_05524e0e_kb243c227__nm_init) }

fn k_strata_kernel_json_de_types_ArgSource_05524e0e_kb5f5c4bf__nm_init() -> Arc<String> {
return Arc::new(String::from("`, expected one of `Route`, `Request`, `Const`, `Section`, `Setting`, `Principal`"));
}

pub fn k_strata_kernel_json_de_types_ArgSource_05524e0e_kb5f5c4bf() -> Arc<String> { __nm_konst(1684880014848259979u64, "k_strata_kernel_json_de_types_ArgSource_05524e0e_kb5f5c4bf", k_strata_kernel_json_de_types_ArgSource_05524e0e_kb5f5c4bf__nm_init) }

fn k_strata_kernel_json_de_types_ArgSource_05524e0e_kc5457b10__nm_init() -> Arc<String> {
return Arc::new(String::from("section"));
}

pub fn k_strata_kernel_json_de_types_ArgSource_05524e0e_kc5457b10() -> Arc<String> { __nm_konst(281871138691061121u64, "k_strata_kernel_json_de_types_ArgSource_05524e0e_kc5457b10", k_strata_kernel_json_de_types_ArgSource_05524e0e_kc5457b10__nm_init) }

fn k_strata_kernel_json_de_types_ArgSource_05524e0e_kcf47057e__nm_init() -> Tstrata_types_Result_f510002f {
return Tstrata_types_Result_f510002f { v: Arc::new(__nm_Tstrata_types_Result_f510002f::C1(Arc::new(String::from("invalid value: map, expected map with a single key")))) };
}

pub fn k_strata_kernel_json_de_types_ArgSource_05524e0e_kcf47057e() -> Tstrata_types_Result_f510002f { __nm_konst(9798760486244398144u64, "k_strata_kernel_json_de_types_ArgSource_05524e0e_kcf47057e", k_strata_kernel_json_de_types_ArgSource_05524e0e_kcf47057e__nm_init) }

fn k_strata_kernel_json_de_types_ArgSource_05524e0e_kd385b110__nm_init() -> Tstrata_types_Result_f510002f {
return Tstrata_types_Result_f510002f { v: Arc::new(__nm_Tstrata_types_Result_f510002f::C1(Arc::new(String::from("invalid type: unit variant, expected newtype variant")))) };
}

pub fn k_strata_kernel_json_de_types_ArgSource_05524e0e_kd385b110() -> Tstrata_types_Result_f510002f { __nm_konst(6543180902004235442u64, "k_strata_kernel_json_de_types_ArgSource_05524e0e_kd385b110", k_strata_kernel_json_de_types_ArgSource_05524e0e_kd385b110__nm_init) }

fn k_strata_kernel_json_de_types_ArgSource_05524e0e_kd4d5eee9__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_ArgSource_05524e0e_kd4d5eee9() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(18391042415831229471u64, "k_strata_kernel_json_de_types_ArgSource_05524e0e_kd4d5eee9", k_strata_kernel_json_de_types_ArgSource_05524e0e_kd4d5eee9__nm_init) }

fn k_strata_kernel_json_de_types_ArgSource_05524e0e_kdb3c2ace__nm_init() -> Arc<String> {
return Arc::new(String::from("struct variant"));
}

pub fn k_strata_kernel_json_de_types_ArgSource_05524e0e_kdb3c2ace() -> Arc<String> { __nm_konst(14908936401967494404u64, "k_strata_kernel_json_de_types_ArgSource_05524e0e_kdb3c2ace", k_strata_kernel_json_de_types_ArgSource_05524e0e_kdb3c2ace__nm_init) }

fn k_strata_kernel_json_de_types_ArgSource_05524e0e_ke7605a47__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `section`")))) };
}

pub fn k_strata_kernel_json_de_types_ArgSource_05524e0e_ke7605a47() -> Tstrata_types_Result_bf59562b { __nm_konst(4037806964176297572u64, "k_strata_kernel_json_de_types_ArgSource_05524e0e_ke7605a47", k_strata_kernel_json_de_types_ArgSource_05524e0e_ke7605a47__nm_init) }

fn k_strata_kernel_json_de_types_ArgSource_05524e0e_kf9d9ff37__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown variant `"));
}

pub fn k_strata_kernel_json_de_types_ArgSource_05524e0e_kf9d9ff37() -> Arc<String> { __nm_konst(5583091563240502051u64, "k_strata_kernel_json_de_types_ArgSource_05524e0e_kf9d9ff37", k_strata_kernel_json_de_types_ArgSource_05524e0e_kf9d9ff37__nm_init) }

fn k_strata_kernel_json_de_types_ArgSource_05524e0e_kfd3b3290__nm_init() -> Arc<String> {
return Arc::new(String::from("Const"));
}

pub fn k_strata_kernel_json_de_types_ArgSource_05524e0e_kfd3b3290() -> Arc<String> { __nm_konst(321880916429568206u64, "k_strata_kernel_json_de_types_ArgSource_05524e0e_kfd3b3290", k_strata_kernel_json_de_types_ArgSource_05524e0e_kfd3b3290__nm_init) }

pub fn k_strata_kernel_json_de_types_ArgSource_05524e0e_o0(mut v_5: Arc<String>) -> Tstrata_types_Result_f510002f {
let mut x_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: u8;
let mut r_28: Tstrata_types_Result_f510002f;
let mut r_158: Tstrata_types_Result_f510002f;
x_6 = v_5;
t_7 = k_strata_kernel_json_de_types_ArgSource_05524e0e_k1fe82492();
t_8 = __nm_seq(&*{x_6.clone()}, &*{t_7});
if (t_8) != 0 {
r_28 = k_strata_kernel_json_de_types_ArgSource_05524e0e_kd385b110();
} else {
let mut t_9: Arc<String>;
let mut t_10: u8;
let mut r_27: Tstrata_types_Result_f510002f;
t_9 = k_strata_kernel_json_de_types_ArgSource_05524e0e_k3d08d495();
t_10 = __nm_seq(&*{x_6.clone()}, &*{t_9});
if (t_10) != 0 {
r_27 = k_strata_kernel_json_de_types_ArgSource_05524e0e_kd385b110();
} else {
let mut t_11: Arc<String>;
let mut t_12: u8;
let mut r_26: Tstrata_types_Result_f510002f;
t_11 = k_strata_kernel_json_de_types_ArgSource_05524e0e_kfd3b3290();
t_12 = __nm_seq(&*{x_6.clone()}, &*{t_11});
if (t_12) != 0 {
r_26 = k_strata_kernel_json_de_types_ArgSource_05524e0e_kd385b110();
} else {
let mut t_13: Arc<String>;
let mut t_14: u8;
let mut r_25: Tstrata_types_Result_f510002f;
t_13 = k_strata_kernel_json_de_types_ArgSource_05524e0e_k53911e06();
t_14 = __nm_seq(&*{x_6.clone()}, &*{t_13});
if (t_14) != 0 {
r_25 = k_strata_kernel_json_de_types_ArgSource_05524e0e_k1affa4f5();
} else {
let mut t_15: Arc<String>;
let mut t_16: u8;
let mut r_24: Tstrata_types_Result_f510002f;
t_15 = k_strata_kernel_json_de_types_ArgSource_05524e0e_k3552f4e2();
t_16 = __nm_seq(&*{x_6.clone()}, &*{t_15});
if (t_16) != 0 {
r_24 = k_strata_kernel_json_de_types_ArgSource_05524e0e_kd385b110();
} else {
let mut t_17: Arc<String>;
let mut t_18: u8;
let mut r_23: Tstrata_types_Result_f510002f;
t_17 = k_strata_kernel_json_de_types_ArgSource_05524e0e_k80bf3299();
t_18 = __nm_seq(&*{x_6.clone()}, &*{t_17});
if (t_18) != 0 {
r_23 = k_strata_kernel_json_de_types_ArgSource_05524e0e_k3ddb3252();
} else {
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
t_19 = k_strata_kernel_json_de_types_ArgSource_05524e0e_kf9d9ff37();
t_20 = __nm_cat(t_19, &*{x_6});
t_21 = k_strata_kernel_json_de_types_ArgSource_05524e0e_kb5f5c4bf();
t_22 = __nm_cat(t_20, &*{t_21});
r_23 = Tstrata_types_Result_f510002f { v: Arc::new(__nm_Tstrata_types_Result_f510002f::C1(t_22)) };
}
r_24 = r_23;
}
r_25 = r_24;
}
r_26 = r_25;
}
r_27 = r_26;
}
r_28 = r_27;
}
r_158 = r_28;
return r_158;
}

pub fn k_strata_kernel_json_de_types_ArgSource_05524e0e_o1(mut v_31: Tstd_Map_3e2222ea) -> Tstrata_types_Result_f510002f {
let mut t_32: Big;
let mut t_33: Big;
let mut t_34: u8;
let mut r_157: Tstrata_types_Result_f510002f;
let mut r_158: Tstrata_types_Result_f510002f;
t_32 = k_std_map_size_a9803e75(v_31.clone());
t_33 = Big::S(1i64);
t_34 = __nm_beq(t_32, t_33);
if (t_34) != 0 {
r_157 = k_strata_kernel_json_de_types_ArgSource_05524e0e_o2(v_31);
} else {
r_157 = k_strata_kernel_json_de_types_ArgSource_05524e0e_kcf47057e();
}
r_158 = r_157;
return r_158;
}

pub fn k_strata_kernel_json_de_types_ArgSource_05524e0e_o2(mut v_31: Tstd_Map_3e2222ea) -> Tstrata_types_Result_f510002f {
let mut t_35: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_36: Big;
let mut t_37: Big;
let mut t_38: Tstd_Tuple2_10f8778a;
let mut t_39: Arc<String>;
let mut t_40: u8;
let mut r_156: Tstrata_types_Result_f510002f;
let mut r_157: Tstrata_types_Result_f510002f;
t_35 = k_std_map_entries_cdcfb600(v_31);
t_36 = Big::S(0i64);
t_37 = __nm_bofu((((t_35.len() as u64)) as u128));
if (((__nm_blt(t_36.clone(), Big::S(0i64))) | (__nm_ble(t_37, t_36.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ArgSource", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_38 = {t_35}[__nm_ix(((__nm_btos(t_36)) as u64))].clone();
t_39 = k_strata_kernel_json_de_types_ArgSource_05524e0e_k1fe82492();
t_40 = __nm_seq(&*{t_38.f_0.clone()}, &*{t_39});
if (t_40) != 0 {
let mut t_41: Tstrata_types_Result_bf59562b;
let mut r_45: Tstrata_types_Result_f510002f;
t_41 = k_strata_kernel_json_de_str_172dcb3a(t_38.f_1);
{ let __nm_s = t_41;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_42: Arc<String>;
let mut t_43: Tstrata_types_ArgSource;
v_42 = __f0;
t_43 = Tstrata_types_ArgSource { v: Arc::new(__nm_Tstrata_types_ArgSource::C0(v_42)) };
r_45 = Tstrata_types_Result_f510002f { v: Arc::new(__nm_Tstrata_types_Result_f510002f::C0(t_43)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_44: Arc<String>;
v_44 = __f0;
r_45 = Tstrata_types_Result_f510002f { v: Arc::new(__nm_Tstrata_types_Result_f510002f::C1(v_44)) };
}
_ => {
__nm_trap();
}
}
}
r_156 = r_45;
} else {
r_156 = k_strata_kernel_json_de_types_ArgSource_05524e0e_o3(t_38);
}
r_157 = r_156;
return r_157;
}

pub fn k_strata_kernel_json_de_types_ArgSource_05524e0e_o3(mut t_38: Tstd_Tuple2_10f8778a) -> Tstrata_types_Result_f510002f {
let mut t_46: Arc<String>;
let mut t_47: u8;
let mut r_155: Tstrata_types_Result_f510002f;
let mut r_156: Tstrata_types_Result_f510002f;
t_46 = k_strata_kernel_json_de_types_ArgSource_05524e0e_k3d08d495();
t_47 = __nm_seq(&*{t_38.f_0.clone()}, &*{t_46});
if (t_47) != 0 {
let mut t_48: Tstrata_types_Result_bf59562b;
let mut r_52: Tstrata_types_Result_f510002f;
t_48 = k_strata_kernel_json_de_str_172dcb3a(t_38.f_1);
{ let __nm_s = t_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_49: Arc<String>;
let mut t_50: Tstrata_types_ArgSource;
v_49 = __f0;
t_50 = Tstrata_types_ArgSource { v: Arc::new(__nm_Tstrata_types_ArgSource::C1(v_49)) };
r_52 = Tstrata_types_Result_f510002f { v: Arc::new(__nm_Tstrata_types_Result_f510002f::C0(t_50)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_51: Arc<String>;
v_51 = __f0;
r_52 = Tstrata_types_Result_f510002f { v: Arc::new(__nm_Tstrata_types_Result_f510002f::C1(v_51)) };
}
_ => {
__nm_trap();
}
}
}
r_155 = r_52;
} else {
r_155 = k_strata_kernel_json_de_types_ArgSource_05524e0e_o4(t_38);
}
r_156 = r_155;
return r_156;
}

pub fn k_strata_kernel_json_de_types_ArgSource_05524e0e_o4(mut t_38: Tstd_Tuple2_10f8778a) -> Tstrata_types_Result_f510002f {
let mut t_53: Arc<String>;
let mut t_54: u8;
let mut r_154: Tstrata_types_Result_f510002f;
let mut r_155: Tstrata_types_Result_f510002f;
t_53 = k_strata_kernel_json_de_types_ArgSource_05524e0e_kfd3b3290();
t_54 = __nm_seq(&*{t_38.f_0.clone()}, &*{t_53});
if (t_54) != 0 {
let mut t_55: Tstrata_types_Result_fb6d630f;
let mut r_59: Tstrata_types_Result_f510002f;
t_55 = k_strata_kernel_json_de_types_Value_ac36a9ea(t_38.f_1);
{ let __nm_s = t_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
let mut v_56: Tstrata_types_Value;
let mut t_57: Tstrata_types_ArgSource;
v_56 = __f0;
t_57 = Tstrata_types_ArgSource { v: Arc::new(__nm_Tstrata_types_ArgSource::C2(v_56)) };
r_59 = Tstrata_types_Result_f510002f { v: Arc::new(__nm_Tstrata_types_Result_f510002f::C0(t_57)) };
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
let mut v_58: Arc<String>;
v_58 = __f0;
r_59 = Tstrata_types_Result_f510002f { v: Arc::new(__nm_Tstrata_types_Result_f510002f::C1(v_58)) };
}
_ => {
__nm_trap();
}
}
}
r_154 = r_59;
} else {
r_154 = k_strata_kernel_json_de_types_ArgSource_05524e0e_o5(t_38);
}
r_155 = r_154;
return r_155;
}

pub fn k_strata_kernel_json_de_types_ArgSource_05524e0e_o5(mut t_38: Tstd_Tuple2_10f8778a) -> Tstrata_types_Result_f510002f {
let mut t_60: Arc<String>;
let mut t_61: u8;
let mut r_153: Tstrata_types_Result_f510002f;
let mut r_154: Tstrata_types_Result_f510002f;
t_60 = k_strata_kernel_json_de_types_ArgSource_05524e0e_k53911e06();
t_61 = __nm_seq(&*{t_38.f_0.clone()}, &*{t_60});
if (t_61) != 0 {
let mut r_126: Tstrata_types_Result_f510002f;
{ let __nm_s = t_38.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_71: Tstd_Map_3e2222ea;
let mut t_72: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_73: Arc<String>;
let mut t_74: Tstd_Option_3ee93bd4;
let mut r_77: Tstd_Option_f2e77094;
let mut x_78: Tstd_Option_f2e77094;
let mut t_79: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_80: Arc<String>;
let mut t_81: Tstd_Option_3ee93bd4;
let mut r_84: Tstd_Option_f2e77094;
let mut x_85: Tstd_Option_f2e77094;
let mut x_86: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_93: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_94: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_101: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_102: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_103: Tstd_Option_28373926;
let mut t_104: Tstd_Option_28373926;
let mut t_106: u64;
let mut t_107: u64;
let mut r_125: Tstrata_types_Result_f510002f;
v_71 = __f0.clone();
t_72 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_73 = k_strata_kernel_json_de_types_ArgSource_05524e0e_kc5457b10();
t_74 = k_std_map_get_a108ffd7_u(t_72, v_71.clone(), t_73);
{ let __nm_s = t_74;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_77 = k_strata_kernel_json_de_types_ArgSource_05524e0e_k0b889335();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_75: Tstrata_types_Json;
let mut t_76: Tstrata_types_Result_bf59562b;
v_75 = __f0;
t_76 = k_strata_kernel_json_de_str_172dcb3a(v_75);
r_77 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_76)) };
}
_ => {
__nm_trap();
}
}
}
x_78 = r_77;
t_79 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_80 = k_strata_kernel_json_de_types_ArgSource_05524e0e_k7ee6cc89();
t_81 = k_std_map_get_a108ffd7_u(t_79, v_71, t_80);
{ let __nm_s = t_81;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_84 = k_strata_kernel_json_de_types_ArgSource_05524e0e_k0b889335();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_82: Tstrata_types_Json;
let mut t_83: Tstrata_types_Result_bf59562b;
v_82 = __f0;
t_83 = k_strata_kernel_json_de_str_172dcb3a(v_82);
r_84 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_83)) };
}
_ => {
__nm_trap();
}
}
}
x_85 = r_84;
x_86 = k_strata_kernel_json_de_types_ArgSource_05524e0e_kd4d5eee9();
{ let __nm_s = x_78.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_93 = x_86;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_87: Tstrata_types_Result_bf59562b;
let mut r_92: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_87 = __f0.clone();
{ let __nm_s = v_87;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_92 = x_86;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_89: Arc<String>;
let mut t_90: Arc<String>;
let mut t_91: Tstd_Tuple2_c93ae201;
v_89 = __f0;
t_90 = k_strata_kernel_json_de_types_ArgSource_05524e0e_kc5457b10();
t_91 = Tstd_Tuple2_c93ae201 { f_0: t_90, f_1: v_89 };
r_92 = { let mut __t = x_86; let __v = t_91; __nm_push("strata.kernel.json.de.types.ArgSource", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_93 = r_92;
}
_ => {
__nm_trap();
}
}
}
x_94 = r_93;
{ let __nm_s = x_85.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_101 = x_94;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_95: Tstrata_types_Result_bf59562b;
let mut r_100: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_95 = __f0.clone();
{ let __nm_s = v_95;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_100 = x_94;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_97: Arc<String>;
let mut t_98: Arc<String>;
let mut t_99: Tstd_Tuple2_c93ae201;
v_97 = __f0;
t_98 = k_strata_kernel_json_de_types_ArgSource_05524e0e_k7ee6cc89();
t_99 = Tstd_Tuple2_c93ae201 { f_0: t_98, f_1: v_97 };
r_100 = { let mut __t = x_94; let __v = t_99; __nm_push("strata.kernel.json.de.types.ArgSource", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_101 = r_100;
}
_ => {
__nm_trap();
}
}
}
x_102 = r_101;
t_103 = k_strata_kernel_json_de_types_ArgSource_05524e0e_kb243c227();
t_104 = t_103;
t_106 = 0u64;
t_107 = (x_102.len() as u64);
'l_L_108: loop {
__nm_tick("strata.kernel.json.de.types.ArgSource");
let mut t_105: Tstd_Tuple2_c93ae201;
let mut r_112: Tstd_Option_28373926;
if ((((t_106) >= (t_107)) as u8)) != 0 {
break 'l_L_108;
} else {
}
t_105 = x_102[__nm_ix(t_106)].clone();
{ let __nm_s = t_104.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_112 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_105)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_109: Tstd_Tuple2_c93ae201;
let mut t_110: u8;
let mut r_111: Tstd_Option_28373926;
v_109 = __f0.clone();
t_110 = __nm_slt(&*{t_105.f_0.clone()}, &*{v_109.f_0});
if (t_110) != 0 {
r_111 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_105)) };
} else {
r_111 = t_104;
}
r_112 = r_111;
}
_ => {
__nm_trap();
}
}
}
t_104 = r_112;
t_106 = (t_106).wrapping_add(1u64);
}
{ let __nm_s = t_104;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_114: Tstrata_types_Result_bf59562b;
let mut r_123: Tstrata_types_Result_f510002f;
{ let __nm_s = x_78;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_114 = k_strata_kernel_json_de_types_ArgSource_05524e0e_ke7605a47();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_113: Tstrata_types_Result_bf59562b;
v_113 = __f0;
r_114 = v_113;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_114;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_115: Arc<String>;
let mut r_117: Tstrata_types_Result_bf59562b;
let mut r_121: Tstrata_types_Result_f510002f;
v_115 = __f0;
{ let __nm_s = x_85;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_117 = k_strata_kernel_json_de_types_ArgSource_05524e0e_k42c60129();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_116: Tstrata_types_Result_bf59562b;
v_116 = __f0;
r_117 = v_116;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_117;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_118: Arc<String>;
let mut t_119: Tstrata_types_ArgSource;
v_118 = __f0;
t_119 = Tstrata_types_ArgSource { v: Arc::new(__nm_Tstrata_types_ArgSource::C3(v_115, v_118)) };
r_121 = Tstrata_types_Result_f510002f { v: Arc::new(__nm_Tstrata_types_Result_f510002f::C0(t_119)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_120: Arc<String>;
v_120 = __f0;
r_121 = Tstrata_types_Result_f510002f { v: Arc::new(__nm_Tstrata_types_Result_f510002f::C1(v_120)) };
}
_ => {
__nm_trap();
}
}
}
r_123 = r_121;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_122: Arc<String>;
v_122 = __f0;
r_123 = Tstrata_types_Result_f510002f { v: Arc::new(__nm_Tstrata_types_Result_f510002f::C1(v_122)) };
}
_ => {
__nm_trap();
}
}
}
r_125 = r_123;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_124: Tstd_Tuple2_c93ae201;
v_124 = __f0;
r_125 = Tstrata_types_Result_f510002f { v: Arc::new(__nm_Tstrata_types_Result_f510002f::C1(v_124.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_126 = r_125;
}
_ => {
let mut t_62: Arc<String>;
t_62 = k_strata_kernel_json_de_types_ArgSource_05524e0e_kdb3c2ace();
r_126 = k_strata_kernel_json_de_invalid_aba98743_u(t_38.f_1, t_62);
}
}
}
r_153 = r_126;
} else {
let mut t_127: Arc<String>;
let mut t_128: u8;
let mut r_152: Tstrata_types_Result_f510002f;
t_127 = k_strata_kernel_json_de_types_ArgSource_05524e0e_k3552f4e2();
t_128 = __nm_seq(&*{t_38.f_0.clone()}, &*{t_127});
if (t_128) != 0 {
let mut t_129: Tstrata_types_Result_66e67c25;
let mut r_133: Tstrata_types_Result_f510002f;
t_129 = k_strata_kernel_json_de_types_SettingId_0c9bfdf0(t_38.f_1);
{ let __nm_s = t_129;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_66e67c25::C0(__f0) => {
let mut v_130: Tstrata_types_SettingId;
let mut t_131: Tstrata_types_ArgSource;
v_130 = __f0;
t_131 = Tstrata_types_ArgSource { v: Arc::new(__nm_Tstrata_types_ArgSource::C4(v_130)) };
r_133 = Tstrata_types_Result_f510002f { v: Arc::new(__nm_Tstrata_types_Result_f510002f::C0(t_131)) };
}
__nm_Tstrata_types_Result_66e67c25::C1(__f0) => {
let mut v_132: Arc<String>;
v_132 = __f0;
r_133 = Tstrata_types_Result_f510002f { v: Arc::new(__nm_Tstrata_types_Result_f510002f::C1(v_132)) };
}
_ => {
__nm_trap();
}
}
}
r_152 = r_133;
} else {
let mut t_134: Arc<String>;
let mut t_135: u8;
let mut r_151: Tstrata_types_Result_f510002f;
t_134 = k_strata_kernel_json_de_types_ArgSource_05524e0e_k80bf3299();
t_135 = __nm_seq(&*{t_38.f_0.clone()}, &*{t_134});
if (t_135) != 0 {
let mut r_146: Tstrata_types_Result_f510002f;
{ let __nm_s = t_38.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_146 = k_strata_kernel_json_de_types_ArgSource_05524e0e_k3ddb3252();
}
_ => {
let mut t_137: Arc<String>;
t_137 = k_strata_kernel_json_de_types_ArgSource_05524e0e_k889059e5();
r_146 = k_strata_kernel_json_de_invalid_aba98743_u(t_38.f_1, t_137);
}
}
}
r_151 = r_146;
} else {
let mut t_147: Arc<String>;
let mut t_148: Arc<String>;
let mut t_149: Arc<String>;
let mut t_150: Arc<String>;
t_147 = k_strata_kernel_json_de_types_ArgSource_05524e0e_kf9d9ff37();
t_148 = __nm_cat(t_147, &*{t_38.f_0});
t_149 = k_strata_kernel_json_de_types_ArgSource_05524e0e_kb5f5c4bf();
t_150 = __nm_cat(t_148, &*{t_149});
r_151 = Tstrata_types_Result_f510002f { v: Arc::new(__nm_Tstrata_types_Result_f510002f::C1(t_150)) };
}
r_152 = r_151;
}
r_153 = r_152;
}
r_154 = r_153;
return r_154;
}

pub fn k_strata_kernel_json_de_types_MailTemplate_015826c3(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_acf0c4f9 {
let mut r_123: Tstrata_types_Result_acf0c4f9;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_123 = k_strata_kernel_json_de_types_MailTemplate_015826c3_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_48: Tstd_Map_3e2222ea;
v_48 = __f0.clone();
r_123 = k_strata_kernel_json_de_types_MailTemplate_015826c3_o1(v_48);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_MailTemplate_015826c3_ke5c83f31();
r_123 = k_strata_kernel_json_de_invalid_3c644822_u(a0, t_0);
}
}
}
return r_123;
}

fn k_strata_kernel_json_de_types_MailTemplate_015826c3_k079df187__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("invalid length 1, expected struct MailTemplateDecl with 3 elements")))) };
}

pub fn k_strata_kernel_json_de_types_MailTemplate_015826c3_k079df187() -> Tstrata_types_Result_bf59562b { __nm_konst(10928860882046785416u64, "k_strata_kernel_json_de_types_MailTemplate_015826c3_k079df187", k_strata_kernel_json_de_types_MailTemplate_015826c3_k079df187__nm_init) }

fn k_strata_kernel_json_de_types_MailTemplate_015826c3_k16a2a9fd__nm_init() -> Tstrata_types_Result_ea2bff7c {
return Tstrata_types_Result_ea2bff7c { v: Arc::new(__nm_Tstrata_types_Result_ea2bff7c::C1(Arc::new(String::from("missing field `template`")))) };
}

pub fn k_strata_kernel_json_de_types_MailTemplate_015826c3_k16a2a9fd() -> Tstrata_types_Result_ea2bff7c { __nm_konst(10593759283221587737u64, "k_strata_kernel_json_de_types_MailTemplate_015826c3_k16a2a9fd", k_strata_kernel_json_de_types_MailTemplate_015826c3_k16a2a9fd__nm_init) }

fn k_strata_kernel_json_de_types_MailTemplate_015826c3_k26d048e0__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_MailTemplate_015826c3_k26d048e0() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(10201386751084087335u64, "k_strata_kernel_json_de_types_MailTemplate_015826c3_k26d048e0", k_strata_kernel_json_de_types_MailTemplate_015826c3_k26d048e0__nm_init) }

fn k_strata_kernel_json_de_types_MailTemplate_015826c3_k2c5864f2__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_MailTemplate_015826c3_k2c5864f2() -> Arc<String> { __nm_konst(12434607398731225921u64, "k_strata_kernel_json_de_types_MailTemplate_015826c3_k2c5864f2", k_strata_kernel_json_de_types_MailTemplate_015826c3_k2c5864f2__nm_init) }

fn k_strata_kernel_json_de_types_MailTemplate_015826c3_k45624516__nm_init() -> Tstd_Option_cca6b70e {
return Tstd_Option_cca6b70e { v: Arc::new(__nm_Tstd_Option_cca6b70e::C0) };
}

pub fn k_strata_kernel_json_de_types_MailTemplate_015826c3_k45624516() -> Tstd_Option_cca6b70e { __nm_konst(9963928623671860437u64, "k_strata_kernel_json_de_types_MailTemplate_015826c3_k45624516", k_strata_kernel_json_de_types_MailTemplate_015826c3_k45624516__nm_init) }

fn k_strata_kernel_json_de_types_MailTemplate_015826c3_k92da8c04__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `subject`")))) };
}

pub fn k_strata_kernel_json_de_types_MailTemplate_015826c3_k92da8c04() -> Tstrata_types_Result_bf59562b { __nm_konst(4029535765658806433u64, "k_strata_kernel_json_de_types_MailTemplate_015826c3_k92da8c04", k_strata_kernel_json_de_types_MailTemplate_015826c3_k92da8c04__nm_init) }

fn k_strata_kernel_json_de_types_MailTemplate_015826c3_k9bf6bcc6__nm_init() -> Tstrata_types_Result_ea2bff7c {
return Tstrata_types_Result_ea2bff7c { v: Arc::new(__nm_Tstrata_types_Result_ea2bff7c::C1(Arc::new(String::from("invalid length 0, expected struct MailTemplateDecl with 3 elements")))) };
}

pub fn k_strata_kernel_json_de_types_MailTemplate_015826c3_k9bf6bcc6() -> Tstrata_types_Result_ea2bff7c { __nm_konst(6482586191237457136u64, "k_strata_kernel_json_de_types_MailTemplate_015826c3_k9bf6bcc6", k_strata_kernel_json_de_types_MailTemplate_015826c3_k9bf6bcc6__nm_init) }

fn k_strata_kernel_json_de_types_MailTemplate_015826c3_ka35b6b1e__nm_init() -> Tstd_Option_2487c0f5 {
return Tstd_Option_2487c0f5 { v: Arc::new(__nm_Tstd_Option_2487c0f5::C0) };
}

pub fn k_strata_kernel_json_de_types_MailTemplate_015826c3_ka35b6b1e() -> Tstd_Option_2487c0f5 { __nm_konst(16478525019836795488u64, "k_strata_kernel_json_de_types_MailTemplate_015826c3_ka35b6b1e", k_strata_kernel_json_de_types_MailTemplate_015826c3_ka35b6b1e__nm_init) }

fn k_strata_kernel_json_de_types_MailTemplate_015826c3_kb03c175e__nm_init() -> Arc<String> {
return Arc::new(String::from("template"));
}

pub fn k_strata_kernel_json_de_types_MailTemplate_015826c3_kb03c175e() -> Arc<String> { __nm_konst(10071612921413242672u64, "k_strata_kernel_json_de_types_MailTemplate_015826c3_kb03c175e", k_strata_kernel_json_de_types_MailTemplate_015826c3_kb03c175e__nm_init) }

fn k_strata_kernel_json_de_types_MailTemplate_015826c3_kbda18308__nm_init() -> Tstd_Option_f2e77094 {
return Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C0) };
}

pub fn k_strata_kernel_json_de_types_MailTemplate_015826c3_kbda18308() -> Tstd_Option_f2e77094 { __nm_konst(6697784954439414151u64, "k_strata_kernel_json_de_types_MailTemplate_015826c3_kbda18308", k_strata_kernel_json_de_types_MailTemplate_015826c3_kbda18308__nm_init) }

fn k_strata_kernel_json_de_types_MailTemplate_015826c3_kccaa87df__nm_init() -> Tstrata_types_Result_dc922e43 {
return Tstrata_types_Result_dc922e43 { v: Arc::new(__nm_Tstrata_types_Result_dc922e43::C1(Arc::new(String::from("invalid length 2, expected struct MailTemplateDecl with 3 elements")))) };
}

pub fn k_strata_kernel_json_de_types_MailTemplate_015826c3_kccaa87df() -> Tstrata_types_Result_dc922e43 { __nm_konst(5285336220355431u64, "k_strata_kernel_json_de_types_MailTemplate_015826c3_kccaa87df", k_strata_kernel_json_de_types_MailTemplate_015826c3_kccaa87df__nm_init) }

fn k_strata_kernel_json_de_types_MailTemplate_015826c3_ke1c91ddd__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_MailTemplate_015826c3_ke1c91ddd() -> Arc<String> { __nm_konst(7834376380295043618u64, "k_strata_kernel_json_de_types_MailTemplate_015826c3_ke1c91ddd", k_strata_kernel_json_de_types_MailTemplate_015826c3_ke1c91ddd__nm_init) }

fn k_strata_kernel_json_de_types_MailTemplate_015826c3_ke5c83f31__nm_init() -> Arc<String> {
return Arc::new(String::from("struct MailTemplateDecl"));
}

pub fn k_strata_kernel_json_de_types_MailTemplate_015826c3_ke5c83f31() -> Arc<String> { __nm_konst(5446417580734206377u64, "k_strata_kernel_json_de_types_MailTemplate_015826c3_ke5c83f31", k_strata_kernel_json_de_types_MailTemplate_015826c3_ke5c83f31__nm_init) }

fn k_strata_kernel_json_de_types_MailTemplate_015826c3_kea51c51a__nm_init() -> Arc<String> {
return Arc::new(String::from("subject"));
}

pub fn k_strata_kernel_json_de_types_MailTemplate_015826c3_kea51c51a() -> Arc<String> { __nm_konst(16580415086819789759u64, "k_strata_kernel_json_de_types_MailTemplate_015826c3_kea51c51a", k_strata_kernel_json_de_types_MailTemplate_015826c3_kea51c51a__nm_init) }

fn k_strata_kernel_json_de_types_MailTemplate_015826c3_kf276ad0a__nm_init() -> Arc<String> {
return Arc::new(String::from("body"));
}

pub fn k_strata_kernel_json_de_types_MailTemplate_015826c3_kf276ad0a() -> Arc<String> { __nm_konst(15457339420225029658u64, "k_strata_kernel_json_de_types_MailTemplate_015826c3_kf276ad0a", k_strata_kernel_json_de_types_MailTemplate_015826c3_kf276ad0a__nm_init) }

fn k_strata_kernel_json_de_types_MailTemplate_015826c3_kf5c481b7__nm_init() -> Tstrata_types_Result_dc922e43 {
return Tstrata_types_Result_dc922e43 { v: Arc::new(__nm_Tstrata_types_Result_dc922e43::C1(Arc::new(String::from("missing field `body`")))) };
}

pub fn k_strata_kernel_json_de_types_MailTemplate_015826c3_kf5c481b7() -> Tstrata_types_Result_dc922e43 { __nm_konst(3098832008985391943u64, "k_strata_kernel_json_de_types_MailTemplate_015826c3_kf5c481b7", k_strata_kernel_json_de_types_MailTemplate_015826c3_kf5c481b7__nm_init) }

fn k_strata_kernel_json_de_types_MailTemplate_015826c3_kf8c2b794__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_MailTemplate_015826c3_kf8c2b794() -> Tstd_Option_28373926 { __nm_konst(6193705039881757853u64, "k_strata_kernel_json_de_types_MailTemplate_015826c3_kf8c2b794", k_strata_kernel_json_de_types_MailTemplate_015826c3_kf8c2b794__nm_init) }

pub fn k_strata_kernel_json_de_types_MailTemplate_015826c3_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_acf0c4f9 {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_ea2bff7c;
let mut x_15: Tstrata_types_Result_ea2bff7c;
let mut r_47: Tstrata_types_Result_acf0c4f9;
let mut r_123: Tstrata_types_Result_acf0c4f9;
x_8 = __nm_bofu((((v_7.len() as u64)) as u128));
t_9 = Big::S(0i64);
t_10 = __nm_blt(t_9, x_8.clone());
if (t_10) != 0 {
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: Tstrata_types_Json;
t_11 = Big::S(0i64);
t_12 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_11.clone(), Big::S(0i64))) | (__nm_ble(t_12, t_11.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.MailTemplateDecl", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_types_TemplateId_10cf2be8(t_13);
} else {
r_14 = k_strata_kernel_json_de_types_MailTemplate_015826c3_k9bf6bcc6();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ea2bff7c::C0(__f0) => {
let mut v_16: Tstrata_types_TemplateId;
let mut t_17: Big;
let mut t_18: u8;
let mut r_22: Tstrata_types_Result_bf59562b;
let mut x_23: Tstrata_types_Result_bf59562b;
let mut r_45: Tstrata_types_Result_acf0c4f9;
v_16 = __f0;
t_17 = Big::S(1i64);
t_18 = __nm_blt(t_17, x_8.clone());
if (t_18) != 0 {
let mut t_19: Big;
let mut t_20: Big;
let mut t_21: Tstrata_types_Json;
t_19 = Big::S(1i64);
t_20 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_19.clone(), Big::S(0i64))) | (__nm_ble(t_20, t_19.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.MailTemplateDecl", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_21 = v_7[__nm_ix(((__nm_btos(t_19)) as u64))].clone();
r_22 = k_strata_kernel_json_de_str_172dcb3a(t_21);
} else {
r_22 = k_strata_kernel_json_de_types_MailTemplate_015826c3_k079df187();
}
x_23 = r_22;
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_24: Arc<String>;
let mut t_25: Big;
let mut t_26: u8;
let mut r_30: Tstrata_types_Result_dc922e43;
let mut x_31: Tstrata_types_Result_dc922e43;
let mut r_43: Tstrata_types_Result_acf0c4f9;
v_24 = __f0;
t_25 = Big::S(2i64);
t_26 = __nm_blt(t_25, x_8.clone());
if (t_26) != 0 {
let mut t_27: Big;
let mut t_28: Big;
let mut t_29: Tstrata_types_Json;
t_27 = Big::S(2i64);
t_28 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_27.clone(), Big::S(0i64))) | (__nm_ble(t_28, t_27.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.MailTemplateDecl", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_29 = {v_7}[__nm_ix(((__nm_btos(t_27)) as u64))].clone();
r_30 = k_strata_kernel_json_de_types_StructuredBl_a9a66728(t_29);
} else {
r_30 = k_strata_kernel_json_de_types_MailTemplate_015826c3_kccaa87df();
}
x_31 = r_30;
{ let __nm_s = x_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_dc922e43::C0(__f0) => {
let mut v_32: Tstrata_types_StructuredBlocks;
let mut t_33: Big;
let mut t_34: u8;
let mut r_41: Tstrata_types_Result_acf0c4f9;
v_32 = __f0;
t_33 = Big::S(3i64);
t_34 = __nm_blt(t_33, x_8.clone());
if (t_34) != 0 {
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
t_35 = k_strata_kernel_json_de_types_MailTemplate_015826c3_ke1c91ddd();
t_36 = __nm_bdec(x_8);
t_37 = __nm_cat(t_35, &*{t_36});
t_38 = k_strata_kernel_json_de_types_MailTemplate_015826c3_k2c5864f2();
t_39 = __nm_cat(t_37, &*{t_38});
r_41 = Tstrata_types_Result_acf0c4f9 { v: Arc::new(__nm_Tstrata_types_Result_acf0c4f9::C1(t_39)) };
} else {
let mut t_40: Tstrata_types_MailTemplateDecl;
t_40 = Tstrata_types_MailTemplateDecl { f_0: v_16, f_1: v_24, f_2: v_32 };
r_41 = Tstrata_types_Result_acf0c4f9 { v: Arc::new(__nm_Tstrata_types_Result_acf0c4f9::C0(t_40)) };
}
r_43 = r_41;
}
__nm_Tstrata_types_Result_dc922e43::C1(__f0) => {
let mut v_42: Arc<String>;
v_42 = __f0;
r_43 = Tstrata_types_Result_acf0c4f9 { v: Arc::new(__nm_Tstrata_types_Result_acf0c4f9::C1(v_42)) };
}
_ => {
__nm_trap();
}
}
}
r_45 = r_43;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_44: Arc<String>;
v_44 = __f0;
r_45 = Tstrata_types_Result_acf0c4f9 { v: Arc::new(__nm_Tstrata_types_Result_acf0c4f9::C1(v_44)) };
}
_ => {
__nm_trap();
}
}
}
r_47 = r_45;
}
__nm_Tstrata_types_Result_ea2bff7c::C1(__f0) => {
let mut v_46: Arc<String>;
v_46 = __f0;
r_47 = Tstrata_types_Result_acf0c4f9 { v: Arc::new(__nm_Tstrata_types_Result_acf0c4f9::C1(v_46)) };
}
_ => {
__nm_trap();
}
}
}
r_123 = r_47;
return r_123;
}

pub fn k_strata_kernel_json_de_types_MailTemplate_015826c3_o1(mut v_48: Tstd_Map_3e2222ea) -> Tstrata_types_Result_acf0c4f9 {
let mut t_49: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_50: Arc<String>;
let mut t_51: Tstd_Option_3ee93bd4;
let mut r_54: Tstd_Option_2487c0f5;
let mut x_55: Tstd_Option_2487c0f5;
let mut t_56: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_57: Arc<String>;
let mut t_58: Tstd_Option_3ee93bd4;
let mut r_61: Tstd_Option_f2e77094;
let mut x_62: Tstd_Option_f2e77094;
let mut t_63: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_64: Arc<String>;
let mut t_65: Tstd_Option_3ee93bd4;
let mut r_68: Tstd_Option_cca6b70e;
let mut x_69: Tstd_Option_cca6b70e;
let mut x_70: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_77: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_78: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_85: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_86: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_93: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_94: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_95: Tstd_Option_28373926;
let mut t_96: Tstd_Option_28373926;
let mut t_98: u64;
let mut t_99: u64;
let mut r_122: Tstrata_types_Result_acf0c4f9;
let mut r_123: Tstrata_types_Result_acf0c4f9;
t_49 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_50 = k_strata_kernel_json_de_types_MailTemplate_015826c3_kb03c175e();
t_51 = k_std_map_get_a108ffd7_u(t_49, v_48.clone(), t_50);
{ let __nm_s = t_51;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_54 = k_strata_kernel_json_de_types_MailTemplate_015826c3_ka35b6b1e();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_52: Tstrata_types_Json;
let mut t_53: Tstrata_types_Result_ea2bff7c;
v_52 = __f0;
t_53 = k_strata_kernel_json_de_types_TemplateId_10cf2be8(v_52);
r_54 = Tstd_Option_2487c0f5 { v: Arc::new(__nm_Tstd_Option_2487c0f5::C1(t_53)) };
}
_ => {
__nm_trap();
}
}
}
x_55 = r_54;
t_56 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_57 = k_strata_kernel_json_de_types_MailTemplate_015826c3_kea51c51a();
t_58 = k_std_map_get_a108ffd7_u(t_56, v_48.clone(), t_57);
{ let __nm_s = t_58;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_61 = k_strata_kernel_json_de_types_MailTemplate_015826c3_kbda18308();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_59: Tstrata_types_Json;
let mut t_60: Tstrata_types_Result_bf59562b;
v_59 = __f0;
t_60 = k_strata_kernel_json_de_str_172dcb3a(v_59);
r_61 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_60)) };
}
_ => {
__nm_trap();
}
}
}
x_62 = r_61;
t_63 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_64 = k_strata_kernel_json_de_types_MailTemplate_015826c3_kf276ad0a();
t_65 = k_std_map_get_a108ffd7_u(t_63, v_48, t_64);
{ let __nm_s = t_65;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_68 = k_strata_kernel_json_de_types_MailTemplate_015826c3_k45624516();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_66: Tstrata_types_Json;
let mut t_67: Tstrata_types_Result_dc922e43;
v_66 = __f0;
t_67 = k_strata_kernel_json_de_types_StructuredBl_a9a66728(v_66);
r_68 = Tstd_Option_cca6b70e { v: Arc::new(__nm_Tstd_Option_cca6b70e::C1(t_67)) };
}
_ => {
__nm_trap();
}
}
}
x_69 = r_68;
x_70 = k_strata_kernel_json_de_types_MailTemplate_015826c3_k26d048e0();
{ let __nm_s = x_55.clone();
match &*__nm_s.v {
__nm_Tstd_Option_2487c0f5::C0 => {
r_77 = x_70;
}
__nm_Tstd_Option_2487c0f5::C1(__f0) => {
let mut v_71: Tstrata_types_Result_ea2bff7c;
let mut r_76: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_71 = __f0.clone();
{ let __nm_s = v_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ea2bff7c::C0(__f0) => {
r_76 = x_70;
}
__nm_Tstrata_types_Result_ea2bff7c::C1(__f0) => {
let mut v_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Tstd_Tuple2_c93ae201;
v_73 = __f0;
t_74 = k_strata_kernel_json_de_types_MailTemplate_015826c3_kb03c175e();
t_75 = Tstd_Tuple2_c93ae201 { f_0: t_74, f_1: v_73 };
r_76 = { let mut __t = x_70; let __v = t_75; __nm_push("strata.kernel.json.de.types.MailTemplateDecl", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_77 = r_76;
}
_ => {
__nm_trap();
}
}
}
x_78 = r_77;
{ let __nm_s = x_62.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_85 = x_78;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_79: Tstrata_types_Result_bf59562b;
let mut r_84: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_79 = __f0.clone();
{ let __nm_s = v_79;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_84 = x_78;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Tstd_Tuple2_c93ae201;
v_81 = __f0;
t_82 = k_strata_kernel_json_de_types_MailTemplate_015826c3_kea51c51a();
t_83 = Tstd_Tuple2_c93ae201 { f_0: t_82, f_1: v_81 };
r_84 = { let mut __t = x_78; let __v = t_83; __nm_push("strata.kernel.json.de.types.MailTemplateDecl", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_85 = r_84;
}
_ => {
__nm_trap();
}
}
}
x_86 = r_85;
{ let __nm_s = x_69.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cca6b70e::C0 => {
r_93 = x_86;
}
__nm_Tstd_Option_cca6b70e::C1(__f0) => {
let mut v_87: Tstrata_types_Result_dc922e43;
let mut r_92: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_87 = __f0.clone();
{ let __nm_s = v_87;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_dc922e43::C0(__f0) => {
r_92 = x_86;
}
__nm_Tstrata_types_Result_dc922e43::C1(__f0) => {
let mut v_89: Arc<String>;
let mut t_90: Arc<String>;
let mut t_91: Tstd_Tuple2_c93ae201;
v_89 = __f0;
t_90 = k_strata_kernel_json_de_types_MailTemplate_015826c3_kf276ad0a();
t_91 = Tstd_Tuple2_c93ae201 { f_0: t_90, f_1: v_89 };
r_92 = { let mut __t = x_86; let __v = t_91; __nm_push("strata.kernel.json.de.types.MailTemplateDecl", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_93 = r_92;
}
_ => {
__nm_trap();
}
}
}
x_94 = r_93;
t_95 = k_strata_kernel_json_de_types_MailTemplate_015826c3_kf8c2b794();
t_96 = t_95;
t_98 = 0u64;
t_99 = (x_94.len() as u64);
'l_L_100: loop {
__nm_tick("strata.kernel.json.de.types.MailTemplateDecl");
let mut t_97: Tstd_Tuple2_c93ae201;
let mut r_104: Tstd_Option_28373926;
if ((((t_98) >= (t_99)) as u8)) != 0 {
break 'l_L_100;
} else {
}
t_97 = x_94[__nm_ix(t_98)].clone();
{ let __nm_s = t_96.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_104 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_97)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_101: Tstd_Tuple2_c93ae201;
let mut t_102: u8;
let mut r_103: Tstd_Option_28373926;
v_101 = __f0.clone();
t_102 = __nm_slt(&*{t_97.f_0.clone()}, &*{v_101.f_0});
if (t_102) != 0 {
r_103 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_97)) };
} else {
r_103 = t_96;
}
r_104 = r_103;
}
_ => {
__nm_trap();
}
}
}
t_96 = r_104;
t_98 = (t_98).wrapping_add(1u64);
}
{ let __nm_s = t_96;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_106: Tstrata_types_Result_ea2bff7c;
let mut r_120: Tstrata_types_Result_acf0c4f9;
{ let __nm_s = x_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2487c0f5::C0 => {
r_106 = k_strata_kernel_json_de_types_MailTemplate_015826c3_k16a2a9fd();
}
__nm_Tstd_Option_2487c0f5::C1(__f0) => {
let mut v_105: Tstrata_types_Result_ea2bff7c;
v_105 = __f0;
r_106 = v_105;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_106;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ea2bff7c::C0(__f0) => {
let mut v_107: Tstrata_types_TemplateId;
let mut r_109: Tstrata_types_Result_bf59562b;
let mut r_118: Tstrata_types_Result_acf0c4f9;
v_107 = __f0;
{ let __nm_s = x_62;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_109 = k_strata_kernel_json_de_types_MailTemplate_015826c3_k92da8c04();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_108: Tstrata_types_Result_bf59562b;
v_108 = __f0;
r_109 = v_108;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_109;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_110: Arc<String>;
let mut r_112: Tstrata_types_Result_dc922e43;
let mut r_116: Tstrata_types_Result_acf0c4f9;
v_110 = __f0;
{ let __nm_s = x_69;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cca6b70e::C0 => {
r_112 = k_strata_kernel_json_de_types_MailTemplate_015826c3_kf5c481b7();
}
__nm_Tstd_Option_cca6b70e::C1(__f0) => {
let mut v_111: Tstrata_types_Result_dc922e43;
v_111 = __f0;
r_112 = v_111;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_112;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_dc922e43::C0(__f0) => {
let mut v_113: Tstrata_types_StructuredBlocks;
let mut t_114: Tstrata_types_MailTemplateDecl;
v_113 = __f0;
t_114 = Tstrata_types_MailTemplateDecl { f_0: v_107, f_1: v_110, f_2: v_113 };
r_116 = Tstrata_types_Result_acf0c4f9 { v: Arc::new(__nm_Tstrata_types_Result_acf0c4f9::C0(t_114)) };
}
__nm_Tstrata_types_Result_dc922e43::C1(__f0) => {
let mut v_115: Arc<String>;
v_115 = __f0;
r_116 = Tstrata_types_Result_acf0c4f9 { v: Arc::new(__nm_Tstrata_types_Result_acf0c4f9::C1(v_115)) };
}
_ => {
__nm_trap();
}
}
}
r_118 = r_116;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_117: Arc<String>;
v_117 = __f0;
r_118 = Tstrata_types_Result_acf0c4f9 { v: Arc::new(__nm_Tstrata_types_Result_acf0c4f9::C1(v_117)) };
}
_ => {
__nm_trap();
}
}
}
r_120 = r_118;
}
__nm_Tstrata_types_Result_ea2bff7c::C1(__f0) => {
let mut v_119: Arc<String>;
v_119 = __f0;
r_120 = Tstrata_types_Result_acf0c4f9 { v: Arc::new(__nm_Tstrata_types_Result_acf0c4f9::C1(v_119)) };
}
_ => {
__nm_trap();
}
}
}
r_122 = r_120;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_121: Tstd_Tuple2_c93ae201;
v_121 = __f0;
r_122 = Tstrata_types_Result_acf0c4f9 { v: Arc::new(__nm_Tstrata_types_Result_acf0c4f9::C1(v_121.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_123 = r_122;
return r_123;
}

pub fn k_strata_kernel_json_de_types_NoticeTempla_429b04a6(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_6b161a16 {
let mut r_123: Tstrata_types_Result_6b161a16;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_123 = k_strata_kernel_json_de_types_NoticeTempla_429b04a6_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_48: Tstd_Map_3e2222ea;
v_48 = __f0.clone();
r_123 = k_strata_kernel_json_de_types_NoticeTempla_429b04a6_o1(v_48);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k914206f3();
r_123 = k_strata_kernel_json_de_invalid_5dddc788_u(a0, t_0);
}
}
}
return r_123;
}

fn k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k055b18a8__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k055b18a8() -> Arc<String> { __nm_konst(8850363871228503458u64, "k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k055b18a8", k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k055b18a8__nm_init) }

fn k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k2a6e3d8f__nm_init() -> Arc<String> {
return Arc::new(String::from("template"));
}

pub fn k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k2a6e3d8f() -> Arc<String> { __nm_konst(17479330969653233149u64, "k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k2a6e3d8f", k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k2a6e3d8f__nm_init) }

fn k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k347343e2__nm_init() -> Tstrata_types_Result_ea2bff7c {
return Tstrata_types_Result_ea2bff7c { v: Arc::new(__nm_Tstrata_types_Result_ea2bff7c::C1(Arc::new(String::from("invalid length 0, expected struct NoticeTemplateDecl with 3 elements")))) };
}

pub fn k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k347343e2() -> Tstrata_types_Result_ea2bff7c { __nm_konst(6264182266824024025u64, "k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k347343e2", k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k347343e2__nm_init) }

fn k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k366f486c__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k366f486c() -> Arc<String> { __nm_konst(30416873359706356u64, "k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k366f486c", k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k366f486c__nm_init) }

fn k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k3e6453ca__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k3e6453ca() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(14422480430344211087u64, "k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k3e6453ca", k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k3e6453ca__nm_init) }

fn k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k4b851207__nm_init() -> Tstd_Option_cca6b70e {
return Tstd_Option_cca6b70e { v: Arc::new(__nm_Tstd_Option_cca6b70e::C0) };
}

pub fn k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k4b851207() -> Tstd_Option_cca6b70e { __nm_konst(15765725418697256063u64, "k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k4b851207", k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k4b851207__nm_init) }

fn k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k4edde9f4__nm_init() -> Tstrata_types_Result_dc922e43 {
return Tstrata_types_Result_dc922e43 { v: Arc::new(__nm_Tstrata_types_Result_dc922e43::C1(Arc::new(String::from("invalid length 2, expected struct NoticeTemplateDecl with 3 elements")))) };
}

pub fn k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k4edde9f4() -> Tstrata_types_Result_dc922e43 { __nm_konst(16904352579536189298u64, "k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k4edde9f4", k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k4edde9f4__nm_init) }

fn k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k5cefef5e__nm_init() -> Tstrata_types_Result_dc922e43 {
return Tstrata_types_Result_dc922e43 { v: Arc::new(__nm_Tstrata_types_Result_dc922e43::C1(Arc::new(String::from("missing field `body`")))) };
}

pub fn k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k5cefef5e() -> Tstrata_types_Result_dc922e43 { __nm_konst(15518211016688988941u64, "k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k5cefef5e", k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k5cefef5e__nm_init) }

fn k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k7c0c32a1__nm_init() -> Arc<String> {
return Arc::new(String::from("body"));
}

pub fn k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k7c0c32a1() -> Arc<String> { __nm_konst(12092926899859616286u64, "k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k7c0c32a1", k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k7c0c32a1__nm_init) }

fn k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k7f32e2d1__nm_init() -> Tstd_Option_2487c0f5 {
return Tstd_Option_2487c0f5 { v: Arc::new(__nm_Tstd_Option_2487c0f5::C0) };
}

pub fn k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k7f32e2d1() -> Tstd_Option_2487c0f5 { __nm_konst(15286600041927531877u64, "k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k7f32e2d1", k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k7f32e2d1__nm_init) }

fn k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k88b1e184__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `title`")))) };
}

pub fn k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k88b1e184() -> Tstrata_types_Result_bf59562b { __nm_konst(13813257030952825198u64, "k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k88b1e184", k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k88b1e184__nm_init) }

fn k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k8b40d346__nm_init() -> Arc<String> {
return Arc::new(String::from("title"));
}

pub fn k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k8b40d346() -> Arc<String> { __nm_konst(1152337535596989851u64, "k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k8b40d346", k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k8b40d346__nm_init) }

fn k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k90b6c215__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k90b6c215() -> Tstd_Option_28373926 { __nm_konst(14198998398038859405u64, "k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k90b6c215", k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k90b6c215__nm_init) }

fn k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k914206f3__nm_init() -> Arc<String> {
return Arc::new(String::from("struct NoticeTemplateDecl"));
}

pub fn k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k914206f3() -> Arc<String> { __nm_konst(13143246876067083185u64, "k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k914206f3", k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k914206f3__nm_init) }

fn k_strata_kernel_json_de_types_NoticeTempla_429b04a6_kbb1f04b5__nm_init() -> Tstd_Option_f2e77094 {
return Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C0) };
}

pub fn k_strata_kernel_json_de_types_NoticeTempla_429b04a6_kbb1f04b5() -> Tstd_Option_f2e77094 { __nm_konst(12808900040055782249u64, "k_strata_kernel_json_de_types_NoticeTempla_429b04a6_kbb1f04b5", k_strata_kernel_json_de_types_NoticeTempla_429b04a6_kbb1f04b5__nm_init) }

fn k_strata_kernel_json_de_types_NoticeTempla_429b04a6_kce81f8ae__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("invalid length 1, expected struct NoticeTemplateDecl with 3 elements")))) };
}

pub fn k_strata_kernel_json_de_types_NoticeTempla_429b04a6_kce81f8ae() -> Tstrata_types_Result_bf59562b { __nm_konst(9271347944433199594u64, "k_strata_kernel_json_de_types_NoticeTempla_429b04a6_kce81f8ae", k_strata_kernel_json_de_types_NoticeTempla_429b04a6_kce81f8ae__nm_init) }

fn k_strata_kernel_json_de_types_NoticeTempla_429b04a6_ke0d8bfd0__nm_init() -> Tstrata_types_Result_ea2bff7c {
return Tstrata_types_Result_ea2bff7c { v: Arc::new(__nm_Tstrata_types_Result_ea2bff7c::C1(Arc::new(String::from("missing field `template`")))) };
}

pub fn k_strata_kernel_json_de_types_NoticeTempla_429b04a6_ke0d8bfd0() -> Tstrata_types_Result_ea2bff7c { __nm_konst(5835413733224566775u64, "k_strata_kernel_json_de_types_NoticeTempla_429b04a6_ke0d8bfd0", k_strata_kernel_json_de_types_NoticeTempla_429b04a6_ke0d8bfd0__nm_init) }

pub fn k_strata_kernel_json_de_types_NoticeTempla_429b04a6_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_6b161a16 {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_ea2bff7c;
let mut x_15: Tstrata_types_Result_ea2bff7c;
let mut r_47: Tstrata_types_Result_6b161a16;
let mut r_123: Tstrata_types_Result_6b161a16;
x_8 = __nm_bofu((((v_7.len() as u64)) as u128));
t_9 = Big::S(0i64);
t_10 = __nm_blt(t_9, x_8.clone());
if (t_10) != 0 {
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: Tstrata_types_Json;
t_11 = Big::S(0i64);
t_12 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_11.clone(), Big::S(0i64))) | (__nm_ble(t_12, t_11.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.NoticeTemplateDecl", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_types_TemplateId_10cf2be8(t_13);
} else {
r_14 = k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k347343e2();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ea2bff7c::C0(__f0) => {
let mut v_16: Tstrata_types_TemplateId;
let mut t_17: Big;
let mut t_18: u8;
let mut r_22: Tstrata_types_Result_bf59562b;
let mut x_23: Tstrata_types_Result_bf59562b;
let mut r_45: Tstrata_types_Result_6b161a16;
v_16 = __f0;
t_17 = Big::S(1i64);
t_18 = __nm_blt(t_17, x_8.clone());
if (t_18) != 0 {
let mut t_19: Big;
let mut t_20: Big;
let mut t_21: Tstrata_types_Json;
t_19 = Big::S(1i64);
t_20 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_19.clone(), Big::S(0i64))) | (__nm_ble(t_20, t_19.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.NoticeTemplateDecl", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_21 = v_7[__nm_ix(((__nm_btos(t_19)) as u64))].clone();
r_22 = k_strata_kernel_json_de_str_172dcb3a(t_21);
} else {
r_22 = k_strata_kernel_json_de_types_NoticeTempla_429b04a6_kce81f8ae();
}
x_23 = r_22;
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_24: Arc<String>;
let mut t_25: Big;
let mut t_26: u8;
let mut r_30: Tstrata_types_Result_dc922e43;
let mut x_31: Tstrata_types_Result_dc922e43;
let mut r_43: Tstrata_types_Result_6b161a16;
v_24 = __f0;
t_25 = Big::S(2i64);
t_26 = __nm_blt(t_25, x_8.clone());
if (t_26) != 0 {
let mut t_27: Big;
let mut t_28: Big;
let mut t_29: Tstrata_types_Json;
t_27 = Big::S(2i64);
t_28 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_27.clone(), Big::S(0i64))) | (__nm_ble(t_28, t_27.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.NoticeTemplateDecl", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_29 = {v_7}[__nm_ix(((__nm_btos(t_27)) as u64))].clone();
r_30 = k_strata_kernel_json_de_types_StructuredBl_a9a66728(t_29);
} else {
r_30 = k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k4edde9f4();
}
x_31 = r_30;
{ let __nm_s = x_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_dc922e43::C0(__f0) => {
let mut v_32: Tstrata_types_StructuredBlocks;
let mut t_33: Big;
let mut t_34: u8;
let mut r_41: Tstrata_types_Result_6b161a16;
v_32 = __f0;
t_33 = Big::S(3i64);
t_34 = __nm_blt(t_33, x_8.clone());
if (t_34) != 0 {
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
t_35 = k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k055b18a8();
t_36 = __nm_bdec(x_8);
t_37 = __nm_cat(t_35, &*{t_36});
t_38 = k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k366f486c();
t_39 = __nm_cat(t_37, &*{t_38});
r_41 = Tstrata_types_Result_6b161a16 { v: Arc::new(__nm_Tstrata_types_Result_6b161a16::C1(t_39)) };
} else {
let mut t_40: Tstrata_types_NoticeTemplateDecl;
t_40 = Tstrata_types_NoticeTemplateDecl { f_0: v_16, f_1: v_24, f_2: v_32 };
r_41 = Tstrata_types_Result_6b161a16 { v: Arc::new(__nm_Tstrata_types_Result_6b161a16::C0(t_40)) };
}
r_43 = r_41;
}
__nm_Tstrata_types_Result_dc922e43::C1(__f0) => {
let mut v_42: Arc<String>;
v_42 = __f0;
r_43 = Tstrata_types_Result_6b161a16 { v: Arc::new(__nm_Tstrata_types_Result_6b161a16::C1(v_42)) };
}
_ => {
__nm_trap();
}
}
}
r_45 = r_43;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_44: Arc<String>;
v_44 = __f0;
r_45 = Tstrata_types_Result_6b161a16 { v: Arc::new(__nm_Tstrata_types_Result_6b161a16::C1(v_44)) };
}
_ => {
__nm_trap();
}
}
}
r_47 = r_45;
}
__nm_Tstrata_types_Result_ea2bff7c::C1(__f0) => {
let mut v_46: Arc<String>;
v_46 = __f0;
r_47 = Tstrata_types_Result_6b161a16 { v: Arc::new(__nm_Tstrata_types_Result_6b161a16::C1(v_46)) };
}
_ => {
__nm_trap();
}
}
}
r_123 = r_47;
return r_123;
}

pub fn k_strata_kernel_json_de_types_NoticeTempla_429b04a6_o1(mut v_48: Tstd_Map_3e2222ea) -> Tstrata_types_Result_6b161a16 {
let mut t_49: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_50: Arc<String>;
let mut t_51: Tstd_Option_3ee93bd4;
let mut r_54: Tstd_Option_2487c0f5;
let mut x_55: Tstd_Option_2487c0f5;
let mut t_56: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_57: Arc<String>;
let mut t_58: Tstd_Option_3ee93bd4;
let mut r_61: Tstd_Option_f2e77094;
let mut x_62: Tstd_Option_f2e77094;
let mut t_63: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_64: Arc<String>;
let mut t_65: Tstd_Option_3ee93bd4;
let mut r_68: Tstd_Option_cca6b70e;
let mut x_69: Tstd_Option_cca6b70e;
let mut x_70: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_77: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_78: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_85: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_86: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_93: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_94: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_95: Tstd_Option_28373926;
let mut t_96: Tstd_Option_28373926;
let mut t_98: u64;
let mut t_99: u64;
let mut r_122: Tstrata_types_Result_6b161a16;
let mut r_123: Tstrata_types_Result_6b161a16;
t_49 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_50 = k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k2a6e3d8f();
t_51 = k_std_map_get_a108ffd7_u(t_49, v_48.clone(), t_50);
{ let __nm_s = t_51;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_54 = k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k7f32e2d1();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_52: Tstrata_types_Json;
let mut t_53: Tstrata_types_Result_ea2bff7c;
v_52 = __f0;
t_53 = k_strata_kernel_json_de_types_TemplateId_10cf2be8(v_52);
r_54 = Tstd_Option_2487c0f5 { v: Arc::new(__nm_Tstd_Option_2487c0f5::C1(t_53)) };
}
_ => {
__nm_trap();
}
}
}
x_55 = r_54;
t_56 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_57 = k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k8b40d346();
t_58 = k_std_map_get_a108ffd7_u(t_56, v_48.clone(), t_57);
{ let __nm_s = t_58;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_61 = k_strata_kernel_json_de_types_NoticeTempla_429b04a6_kbb1f04b5();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_59: Tstrata_types_Json;
let mut t_60: Tstrata_types_Result_bf59562b;
v_59 = __f0;
t_60 = k_strata_kernel_json_de_str_172dcb3a(v_59);
r_61 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_60)) };
}
_ => {
__nm_trap();
}
}
}
x_62 = r_61;
t_63 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_64 = k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k7c0c32a1();
t_65 = k_std_map_get_a108ffd7_u(t_63, v_48, t_64);
{ let __nm_s = t_65;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_68 = k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k4b851207();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_66: Tstrata_types_Json;
let mut t_67: Tstrata_types_Result_dc922e43;
v_66 = __f0;
t_67 = k_strata_kernel_json_de_types_StructuredBl_a9a66728(v_66);
r_68 = Tstd_Option_cca6b70e { v: Arc::new(__nm_Tstd_Option_cca6b70e::C1(t_67)) };
}
_ => {
__nm_trap();
}
}
}
x_69 = r_68;
x_70 = k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k3e6453ca();
{ let __nm_s = x_55.clone();
match &*__nm_s.v {
__nm_Tstd_Option_2487c0f5::C0 => {
r_77 = x_70;
}
__nm_Tstd_Option_2487c0f5::C1(__f0) => {
let mut v_71: Tstrata_types_Result_ea2bff7c;
let mut r_76: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_71 = __f0.clone();
{ let __nm_s = v_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ea2bff7c::C0(__f0) => {
r_76 = x_70;
}
__nm_Tstrata_types_Result_ea2bff7c::C1(__f0) => {
let mut v_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Tstd_Tuple2_c93ae201;
v_73 = __f0;
t_74 = k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k2a6e3d8f();
t_75 = Tstd_Tuple2_c93ae201 { f_0: t_74, f_1: v_73 };
r_76 = { let mut __t = x_70; let __v = t_75; __nm_push("strata.kernel.json.de.types.NoticeTemplateDecl", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_77 = r_76;
}
_ => {
__nm_trap();
}
}
}
x_78 = r_77;
{ let __nm_s = x_62.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_85 = x_78;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_79: Tstrata_types_Result_bf59562b;
let mut r_84: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_79 = __f0.clone();
{ let __nm_s = v_79;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_84 = x_78;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Tstd_Tuple2_c93ae201;
v_81 = __f0;
t_82 = k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k8b40d346();
t_83 = Tstd_Tuple2_c93ae201 { f_0: t_82, f_1: v_81 };
r_84 = { let mut __t = x_78; let __v = t_83; __nm_push("strata.kernel.json.de.types.NoticeTemplateDecl", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_85 = r_84;
}
_ => {
__nm_trap();
}
}
}
x_86 = r_85;
{ let __nm_s = x_69.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cca6b70e::C0 => {
r_93 = x_86;
}
__nm_Tstd_Option_cca6b70e::C1(__f0) => {
let mut v_87: Tstrata_types_Result_dc922e43;
let mut r_92: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_87 = __f0.clone();
{ let __nm_s = v_87;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_dc922e43::C0(__f0) => {
r_92 = x_86;
}
__nm_Tstrata_types_Result_dc922e43::C1(__f0) => {
let mut v_89: Arc<String>;
let mut t_90: Arc<String>;
let mut t_91: Tstd_Tuple2_c93ae201;
v_89 = __f0;
t_90 = k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k7c0c32a1();
t_91 = Tstd_Tuple2_c93ae201 { f_0: t_90, f_1: v_89 };
r_92 = { let mut __t = x_86; let __v = t_91; __nm_push("strata.kernel.json.de.types.NoticeTemplateDecl", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_93 = r_92;
}
_ => {
__nm_trap();
}
}
}
x_94 = r_93;
t_95 = k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k90b6c215();
t_96 = t_95;
t_98 = 0u64;
t_99 = (x_94.len() as u64);
'l_L_100: loop {
__nm_tick("strata.kernel.json.de.types.NoticeTemplateDecl");
let mut t_97: Tstd_Tuple2_c93ae201;
let mut r_104: Tstd_Option_28373926;
if ((((t_98) >= (t_99)) as u8)) != 0 {
break 'l_L_100;
} else {
}
t_97 = x_94[__nm_ix(t_98)].clone();
{ let __nm_s = t_96.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_104 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_97)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_101: Tstd_Tuple2_c93ae201;
let mut t_102: u8;
let mut r_103: Tstd_Option_28373926;
v_101 = __f0.clone();
t_102 = __nm_slt(&*{t_97.f_0.clone()}, &*{v_101.f_0});
if (t_102) != 0 {
r_103 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_97)) };
} else {
r_103 = t_96;
}
r_104 = r_103;
}
_ => {
__nm_trap();
}
}
}
t_96 = r_104;
t_98 = (t_98).wrapping_add(1u64);
}
{ let __nm_s = t_96;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_106: Tstrata_types_Result_ea2bff7c;
let mut r_120: Tstrata_types_Result_6b161a16;
{ let __nm_s = x_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2487c0f5::C0 => {
r_106 = k_strata_kernel_json_de_types_NoticeTempla_429b04a6_ke0d8bfd0();
}
__nm_Tstd_Option_2487c0f5::C1(__f0) => {
let mut v_105: Tstrata_types_Result_ea2bff7c;
v_105 = __f0;
r_106 = v_105;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_106;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ea2bff7c::C0(__f0) => {
let mut v_107: Tstrata_types_TemplateId;
let mut r_109: Tstrata_types_Result_bf59562b;
let mut r_118: Tstrata_types_Result_6b161a16;
v_107 = __f0;
{ let __nm_s = x_62;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_109 = k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k88b1e184();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_108: Tstrata_types_Result_bf59562b;
v_108 = __f0;
r_109 = v_108;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_109;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_110: Arc<String>;
let mut r_112: Tstrata_types_Result_dc922e43;
let mut r_116: Tstrata_types_Result_6b161a16;
v_110 = __f0;
{ let __nm_s = x_69;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cca6b70e::C0 => {
r_112 = k_strata_kernel_json_de_types_NoticeTempla_429b04a6_k5cefef5e();
}
__nm_Tstd_Option_cca6b70e::C1(__f0) => {
let mut v_111: Tstrata_types_Result_dc922e43;
v_111 = __f0;
r_112 = v_111;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_112;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_dc922e43::C0(__f0) => {
let mut v_113: Tstrata_types_StructuredBlocks;
let mut t_114: Tstrata_types_NoticeTemplateDecl;
v_113 = __f0;
t_114 = Tstrata_types_NoticeTemplateDecl { f_0: v_107, f_1: v_110, f_2: v_113 };
r_116 = Tstrata_types_Result_6b161a16 { v: Arc::new(__nm_Tstrata_types_Result_6b161a16::C0(t_114)) };
}
__nm_Tstrata_types_Result_dc922e43::C1(__f0) => {
let mut v_115: Arc<String>;
v_115 = __f0;
r_116 = Tstrata_types_Result_6b161a16 { v: Arc::new(__nm_Tstrata_types_Result_6b161a16::C1(v_115)) };
}
_ => {
__nm_trap();
}
}
}
r_118 = r_116;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_117: Arc<String>;
v_117 = __f0;
r_118 = Tstrata_types_Result_6b161a16 { v: Arc::new(__nm_Tstrata_types_Result_6b161a16::C1(v_117)) };
}
_ => {
__nm_trap();
}
}
}
r_120 = r_118;
}
__nm_Tstrata_types_Result_ea2bff7c::C1(__f0) => {
let mut v_119: Arc<String>;
v_119 = __f0;
r_120 = Tstrata_types_Result_6b161a16 { v: Arc::new(__nm_Tstrata_types_Result_6b161a16::C1(v_119)) };
}
_ => {
__nm_trap();
}
}
}
r_122 = r_120;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_121: Tstd_Tuple2_c93ae201;
v_121 = __f0;
r_122 = Tstrata_types_Result_6b161a16 { v: Arc::new(__nm_Tstrata_types_Result_6b161a16::C1(v_121.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_123 = r_122;
return r_123;
}

pub fn k_strata_kernel_json_de_types_OrderKey_c221357f(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_063e37ad {
let mut r_93: Tstrata_types_Result_063e37ad;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_93 = k_strata_kernel_json_de_types_OrderKey_c221357f_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_38: Tstd_Map_3e2222ea;
v_38 = __f0.clone();
r_93 = k_strata_kernel_json_de_types_OrderKey_c221357f_o1(v_38);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_OrderKey_c221357f_k671f73a9();
r_93 = k_strata_kernel_json_de_invalid_f90e588a_u(a0, t_0);
}
}
}
return r_93;
}

fn k_strata_kernel_json_de_types_OrderKey_c221357f_k18f575f3__nm_init() -> Tstrata_types_Result_f41683d1 {
return Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C1(Arc::new(String::from("missing field `descending`")))) };
}

pub fn k_strata_kernel_json_de_types_OrderKey_c221357f_k18f575f3() -> Tstrata_types_Result_f41683d1 { __nm_konst(4161283017649261667u64, "k_strata_kernel_json_de_types_OrderKey_c221357f_k18f575f3", k_strata_kernel_json_de_types_OrderKey_c221357f_k18f575f3__nm_init) }

fn k_strata_kernel_json_de_types_OrderKey_c221357f_k426f9626__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_OrderKey_c221357f_k426f9626() -> Tstd_Option_28373926 { __nm_konst(8228439772530517184u64, "k_strata_kernel_json_de_types_OrderKey_c221357f_k426f9626", k_strata_kernel_json_de_types_OrderKey_c221357f_k426f9626__nm_init) }

fn k_strata_kernel_json_de_types_OrderKey_c221357f_k437c0f3f__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_OrderKey_c221357f_k437c0f3f() -> Arc<String> { __nm_konst(15519973876278698579u64, "k_strata_kernel_json_de_types_OrderKey_c221357f_k437c0f3f", k_strata_kernel_json_de_types_OrderKey_c221357f_k437c0f3f__nm_init) }

fn k_strata_kernel_json_de_types_OrderKey_c221357f_k446702da__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `field`")))) };
}

pub fn k_strata_kernel_json_de_types_OrderKey_c221357f_k446702da() -> Tstrata_types_Result_bf59562b { __nm_konst(4615080166769631275u64, "k_strata_kernel_json_de_types_OrderKey_c221357f_k446702da", k_strata_kernel_json_de_types_OrderKey_c221357f_k446702da__nm_init) }

fn k_strata_kernel_json_de_types_OrderKey_c221357f_k63c23af8__nm_init() -> Arc<String> {
return Arc::new(String::from("descending"));
}

pub fn k_strata_kernel_json_de_types_OrderKey_c221357f_k63c23af8() -> Arc<String> { __nm_konst(7461626636758881805u64, "k_strata_kernel_json_de_types_OrderKey_c221357f_k63c23af8", k_strata_kernel_json_de_types_OrderKey_c221357f_k63c23af8__nm_init) }

fn k_strata_kernel_json_de_types_OrderKey_c221357f_k671f73a9__nm_init() -> Arc<String> {
return Arc::new(String::from("struct OrderKey"));
}

pub fn k_strata_kernel_json_de_types_OrderKey_c221357f_k671f73a9() -> Arc<String> { __nm_konst(9168106132290224931u64, "k_strata_kernel_json_de_types_OrderKey_c221357f_k671f73a9", k_strata_kernel_json_de_types_OrderKey_c221357f_k671f73a9__nm_init) }

fn k_strata_kernel_json_de_types_OrderKey_c221357f_k6af8b117__nm_init() -> Arc<String> {
return Arc::new(String::from("field"));
}

pub fn k_strata_kernel_json_de_types_OrderKey_c221357f_k6af8b117() -> Arc<String> { __nm_konst(14621403443976876489u64, "k_strata_kernel_json_de_types_OrderKey_c221357f_k6af8b117", k_strata_kernel_json_de_types_OrderKey_c221357f_k6af8b117__nm_init) }

fn k_strata_kernel_json_de_types_OrderKey_c221357f_k7c121dc9__nm_init() -> Tstd_Option_32fdea85 {
return Tstd_Option_32fdea85 { v: Arc::new(__nm_Tstd_Option_32fdea85::C0) };
}

pub fn k_strata_kernel_json_de_types_OrderKey_c221357f_k7c121dc9() -> Tstd_Option_32fdea85 { __nm_konst(3173972724349090468u64, "k_strata_kernel_json_de_types_OrderKey_c221357f_k7c121dc9", k_strata_kernel_json_de_types_OrderKey_c221357f_k7c121dc9__nm_init) }

fn k_strata_kernel_json_de_types_OrderKey_c221357f_k89e40adf__nm_init() -> Tstrata_types_Result_f41683d1 {
return Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C1(Arc::new(String::from("invalid length 1, expected struct OrderKey with 2 elements")))) };
}

pub fn k_strata_kernel_json_de_types_OrderKey_c221357f_k89e40adf() -> Tstrata_types_Result_f41683d1 { __nm_konst(6012640406658303538u64, "k_strata_kernel_json_de_types_OrderKey_c221357f_k89e40adf", k_strata_kernel_json_de_types_OrderKey_c221357f_k89e40adf__nm_init) }

fn k_strata_kernel_json_de_types_OrderKey_c221357f_ka0eb25cd__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("invalid length 0, expected struct OrderKey with 2 elements")))) };
}

pub fn k_strata_kernel_json_de_types_OrderKey_c221357f_ka0eb25cd() -> Tstrata_types_Result_bf59562b { __nm_konst(5464850356689191944u64, "k_strata_kernel_json_de_types_OrderKey_c221357f_ka0eb25cd", k_strata_kernel_json_de_types_OrderKey_c221357f_ka0eb25cd__nm_init) }

fn k_strata_kernel_json_de_types_OrderKey_c221357f_kd24c9b4e__nm_init() -> Tstd_Option_f2e77094 {
return Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C0) };
}

pub fn k_strata_kernel_json_de_types_OrderKey_c221357f_kd24c9b4e() -> Tstd_Option_f2e77094 { __nm_konst(8860885695379712968u64, "k_strata_kernel_json_de_types_OrderKey_c221357f_kd24c9b4e", k_strata_kernel_json_de_types_OrderKey_c221357f_kd24c9b4e__nm_init) }

fn k_strata_kernel_json_de_types_OrderKey_c221357f_kd793744c__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_OrderKey_c221357f_kd793744c() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(8977146098093750508u64, "k_strata_kernel_json_de_types_OrderKey_c221357f_kd793744c", k_strata_kernel_json_de_types_OrderKey_c221357f_kd793744c__nm_init) }

fn k_strata_kernel_json_de_types_OrderKey_c221357f_ke9d77e0b__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_OrderKey_c221357f_ke9d77e0b() -> Arc<String> { __nm_konst(17962579077718878762u64, "k_strata_kernel_json_de_types_OrderKey_c221357f_ke9d77e0b", k_strata_kernel_json_de_types_OrderKey_c221357f_ke9d77e0b__nm_init) }

pub fn k_strata_kernel_json_de_types_OrderKey_c221357f_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_063e37ad {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_bf59562b;
let mut x_15: Tstrata_types_Result_bf59562b;
let mut r_37: Tstrata_types_Result_063e37ad;
let mut r_93: Tstrata_types_Result_063e37ad;
x_8 = __nm_bofu((((v_7.len() as u64)) as u128));
t_9 = Big::S(0i64);
t_10 = __nm_blt(t_9, x_8.clone());
if (t_10) != 0 {
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: Tstrata_types_Json;
t_11 = Big::S(0i64);
t_12 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_11.clone(), Big::S(0i64))) | (__nm_ble(t_12, t_11.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.OrderKey", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_str_172dcb3a(t_13);
} else {
r_14 = k_strata_kernel_json_de_types_OrderKey_c221357f_ka0eb25cd();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_16: Arc<String>;
let mut t_17: Big;
let mut t_18: u8;
let mut r_22: Tstrata_types_Result_f41683d1;
let mut x_23: Tstrata_types_Result_f41683d1;
let mut r_35: Tstrata_types_Result_063e37ad;
v_16 = __f0;
t_17 = Big::S(1i64);
t_18 = __nm_blt(t_17, x_8.clone());
if (t_18) != 0 {
let mut t_19: Big;
let mut t_20: Big;
let mut t_21: Tstrata_types_Json;
t_19 = Big::S(1i64);
t_20 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_19.clone(), Big::S(0i64))) | (__nm_ble(t_20, t_19.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.OrderKey", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_21 = {v_7}[__nm_ix(((__nm_btos(t_19)) as u64))].clone();
r_22 = k_strata_kernel_json_de_bool_96e37f39(t_21);
} else {
r_22 = k_strata_kernel_json_de_types_OrderKey_c221357f_k89e40adf();
}
x_23 = r_22;
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
let mut v_24: u8;
let mut t_25: Big;
let mut t_26: u8;
let mut r_33: Tstrata_types_Result_063e37ad;
v_24 = __f0;
t_25 = Big::S(2i64);
t_26 = __nm_blt(t_25, x_8.clone());
if (t_26) != 0 {
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
t_27 = k_strata_kernel_json_de_types_OrderKey_c221357f_k437c0f3f();
t_28 = __nm_bdec(x_8);
t_29 = __nm_cat(t_27, &*{t_28});
t_30 = k_strata_kernel_json_de_types_OrderKey_c221357f_ke9d77e0b();
t_31 = __nm_cat(t_29, &*{t_30});
r_33 = Tstrata_types_Result_063e37ad { v: Arc::new(__nm_Tstrata_types_Result_063e37ad::C1(t_31)) };
} else {
let mut t_32: Tstrata_types_OrderKey;
t_32 = Tstrata_types_OrderKey { f_0: v_16, f_1: v_24 };
r_33 = Tstrata_types_Result_063e37ad { v: Arc::new(__nm_Tstrata_types_Result_063e37ad::C0(t_32)) };
}
r_35 = r_33;
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
let mut v_34: Arc<String>;
v_34 = __f0;
r_35 = Tstrata_types_Result_063e37ad { v: Arc::new(__nm_Tstrata_types_Result_063e37ad::C1(v_34)) };
}
_ => {
__nm_trap();
}
}
}
r_37 = r_35;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_36: Arc<String>;
v_36 = __f0;
r_37 = Tstrata_types_Result_063e37ad { v: Arc::new(__nm_Tstrata_types_Result_063e37ad::C1(v_36)) };
}
_ => {
__nm_trap();
}
}
}
r_93 = r_37;
return r_93;
}

pub fn k_strata_kernel_json_de_types_OrderKey_c221357f_o1(mut v_38: Tstd_Map_3e2222ea) -> Tstrata_types_Result_063e37ad {
let mut t_39: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_40: Arc<String>;
let mut t_41: Tstd_Option_3ee93bd4;
let mut r_44: Tstd_Option_f2e77094;
let mut x_45: Tstd_Option_f2e77094;
let mut t_46: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_47: Arc<String>;
let mut t_48: Tstd_Option_3ee93bd4;
let mut r_51: Tstd_Option_32fdea85;
let mut x_52: Tstd_Option_32fdea85;
let mut x_53: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_60: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_61: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_68: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_69: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_70: Tstd_Option_28373926;
let mut t_71: Tstd_Option_28373926;
let mut t_73: u64;
let mut t_74: u64;
let mut r_92: Tstrata_types_Result_063e37ad;
let mut r_93: Tstrata_types_Result_063e37ad;
t_39 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_40 = k_strata_kernel_json_de_types_OrderKey_c221357f_k6af8b117();
t_41 = k_std_map_get_a108ffd7_u(t_39, v_38.clone(), t_40);
{ let __nm_s = t_41;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_44 = k_strata_kernel_json_de_types_OrderKey_c221357f_kd24c9b4e();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_42: Tstrata_types_Json;
let mut t_43: Tstrata_types_Result_bf59562b;
v_42 = __f0;
t_43 = k_strata_kernel_json_de_str_172dcb3a(v_42);
r_44 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_43)) };
}
_ => {
__nm_trap();
}
}
}
x_45 = r_44;
t_46 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_47 = k_strata_kernel_json_de_types_OrderKey_c221357f_k63c23af8();
t_48 = k_std_map_get_a108ffd7_u(t_46, v_38, t_47);
{ let __nm_s = t_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_51 = k_strata_kernel_json_de_types_OrderKey_c221357f_k7c121dc9();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_49: Tstrata_types_Json;
let mut t_50: Tstrata_types_Result_f41683d1;
v_49 = __f0;
t_50 = k_strata_kernel_json_de_bool_96e37f39(v_49);
r_51 = Tstd_Option_32fdea85 { v: Arc::new(__nm_Tstd_Option_32fdea85::C1(t_50)) };
}
_ => {
__nm_trap();
}
}
}
x_52 = r_51;
x_53 = k_strata_kernel_json_de_types_OrderKey_c221357f_kd793744c();
{ let __nm_s = x_45.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_60 = x_53;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_54: Tstrata_types_Result_bf59562b;
let mut r_59: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_54 = __f0.clone();
{ let __nm_s = v_54;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_59 = x_53;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Tstd_Tuple2_c93ae201;
v_56 = __f0;
t_57 = k_strata_kernel_json_de_types_OrderKey_c221357f_k6af8b117();
t_58 = Tstd_Tuple2_c93ae201 { f_0: t_57, f_1: v_56 };
r_59 = { let mut __t = x_53; let __v = t_58; __nm_push("strata.kernel.json.de.types.OrderKey", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_60 = r_59;
}
_ => {
__nm_trap();
}
}
}
x_61 = r_60;
{ let __nm_s = x_52.clone();
match &*__nm_s.v {
__nm_Tstd_Option_32fdea85::C0 => {
r_68 = x_61;
}
__nm_Tstd_Option_32fdea85::C1(__f0) => {
let mut v_62: Tstrata_types_Result_f41683d1;
let mut r_67: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_62 = __f0.clone();
{ let __nm_s = v_62;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
r_67 = x_61;
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
let mut v_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Tstd_Tuple2_c93ae201;
v_64 = __f0;
t_65 = k_strata_kernel_json_de_types_OrderKey_c221357f_k63c23af8();
t_66 = Tstd_Tuple2_c93ae201 { f_0: t_65, f_1: v_64 };
r_67 = { let mut __t = x_61; let __v = t_66; __nm_push("strata.kernel.json.de.types.OrderKey", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_68 = r_67;
}
_ => {
__nm_trap();
}
}
}
x_69 = r_68;
t_70 = k_strata_kernel_json_de_types_OrderKey_c221357f_k426f9626();
t_71 = t_70;
t_73 = 0u64;
t_74 = (x_69.len() as u64);
'l_L_75: loop {
__nm_tick("strata.kernel.json.de.types.OrderKey");
let mut t_72: Tstd_Tuple2_c93ae201;
let mut r_79: Tstd_Option_28373926;
if ((((t_73) >= (t_74)) as u8)) != 0 {
break 'l_L_75;
} else {
}
t_72 = x_69[__nm_ix(t_73)].clone();
{ let __nm_s = t_71.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_79 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_72)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_76: Tstd_Tuple2_c93ae201;
let mut t_77: u8;
let mut r_78: Tstd_Option_28373926;
v_76 = __f0.clone();
t_77 = __nm_slt(&*{t_72.f_0.clone()}, &*{v_76.f_0});
if (t_77) != 0 {
r_78 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_72)) };
} else {
r_78 = t_71;
}
r_79 = r_78;
}
_ => {
__nm_trap();
}
}
}
t_71 = r_79;
t_73 = (t_73).wrapping_add(1u64);
}
{ let __nm_s = t_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_81: Tstrata_types_Result_bf59562b;
let mut r_90: Tstrata_types_Result_063e37ad;
{ let __nm_s = x_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_81 = k_strata_kernel_json_de_types_OrderKey_c221357f_k446702da();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_80: Tstrata_types_Result_bf59562b;
v_80 = __f0;
r_81 = v_80;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_81;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_82: Arc<String>;
let mut r_84: Tstrata_types_Result_f41683d1;
let mut r_88: Tstrata_types_Result_063e37ad;
v_82 = __f0;
{ let __nm_s = x_52;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_32fdea85::C0 => {
r_84 = k_strata_kernel_json_de_types_OrderKey_c221357f_k18f575f3();
}
__nm_Tstd_Option_32fdea85::C1(__f0) => {
let mut v_83: Tstrata_types_Result_f41683d1;
v_83 = __f0;
r_84 = v_83;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_84;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
let mut v_85: u8;
let mut t_86: Tstrata_types_OrderKey;
v_85 = __f0;
t_86 = Tstrata_types_OrderKey { f_0: v_82, f_1: v_85 };
r_88 = Tstrata_types_Result_063e37ad { v: Arc::new(__nm_Tstrata_types_Result_063e37ad::C0(t_86)) };
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
let mut v_87: Arc<String>;
v_87 = __f0;
r_88 = Tstrata_types_Result_063e37ad { v: Arc::new(__nm_Tstrata_types_Result_063e37ad::C1(v_87)) };
}
_ => {
__nm_trap();
}
}
}
r_90 = r_88;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_89: Arc<String>;
v_89 = __f0;
r_90 = Tstrata_types_Result_063e37ad { v: Arc::new(__nm_Tstrata_types_Result_063e37ad::C1(v_89)) };
}
_ => {
__nm_trap();
}
}
}
r_92 = r_90;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_91: Tstd_Tuple2_c93ae201;
v_91 = __f0;
r_92 = Tstrata_types_Result_063e37ad { v: Arc::new(__nm_Tstrata_types_Result_063e37ad::C1(v_91.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_93 = r_92;
return r_93;
}

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k04697b74__nm_init() -> Tstd_Option_bc173aa9 {
return Tstd_Option_bc173aa9 { v: Arc::new(__nm_Tstd_Option_bc173aa9::C0) };
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k04697b74() -> Tstd_Option_bc173aa9 { __nm_konst(7099559662318197679u64, "k_strata_kernel_json_de_types_QueryDef_263b3b8e_k04697b74", k_strata_kernel_json_de_types_QueryDef_263b3b8e_k04697b74__nm_init) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k048595ce__nm_init() -> Tstd_Option_cfd842d4 {
return Tstd_Option_cfd842d4 { v: Arc::new(__nm_Tstd_Option_cfd842d4::C0) };
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k048595ce() -> Tstd_Option_cfd842d4 { __nm_konst(9358489774115656591u64, "k_strata_kernel_json_de_types_QueryDef_263b3b8e_k048595ce", k_strata_kernel_json_de_types_QueryDef_263b3b8e_k048595ce__nm_init) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k0dc7b569__nm_init() -> Tstrata_types_Result_0debdeea {
return Tstrata_types_Result_0debdeea { v: Arc::new(__nm_Tstrata_types_Result_0debdeea::C1(Arc::new(String::from("invalid length 4, expected struct QueryDef with 9 elements")))) };
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k0dc7b569() -> Tstrata_types_Result_0debdeea { __nm_konst(2974918811324111264u64, "k_strata_kernel_json_de_types_QueryDef_263b3b8e_k0dc7b569", k_strata_kernel_json_de_types_QueryDef_263b3b8e_k0dc7b569__nm_init) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k11696275__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k11696275() -> Arc<String> { __nm_konst(13139132900756614881u64, "k_strata_kernel_json_de_types_QueryDef_263b3b8e_k11696275", k_strata_kernel_json_de_types_QueryDef_263b3b8e_k11696275__nm_init) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k13a916a4__nm_init() -> Arc<String> {
return Arc::new(String::from("order"));
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k13a916a4() -> Arc<String> { __nm_konst(15778986325594137510u64, "k_strata_kernel_json_de_types_QueryDef_263b3b8e_k13a916a4", k_strata_kernel_json_de_types_QueryDef_263b3b8e_k13a916a4__nm_init) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k20bb5dd9__nm_init() -> Tstd_Option_88884a1d {
return Tstd_Option_88884a1d { v: Arc::new(__nm_Tstd_Option_88884a1d::C0) };
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k20bb5dd9() -> Tstd_Option_88884a1d { __nm_konst(4702615912125979037u64, "k_strata_kernel_json_de_types_QueryDef_263b3b8e_k20bb5dd9", k_strata_kernel_json_de_types_QueryDef_263b3b8e_k20bb5dd9__nm_init) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k2fa69186__nm_init() -> Tstd_Option_6287af5a {
return Tstd_Option_6287af5a { v: Arc::new(__nm_Tstd_Option_6287af5a::C0) };
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k2fa69186() -> Tstd_Option_6287af5a { __nm_konst(7670290905647674975u64, "k_strata_kernel_json_de_types_QueryDef_263b3b8e_k2fa69186", k_strata_kernel_json_de_types_QueryDef_263b3b8e_k2fa69186__nm_init) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k36abb231__nm_init() -> Tstrata_types_Result_9f986ba3 {
let mut t_0: Tstd_Option_28e54c83;
t_0 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
return Tstrata_types_Result_9f986ba3 { v: Arc::new(__nm_Tstrata_types_Result_9f986ba3::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k36abb231() -> Tstrata_types_Result_9f986ba3 { __nm_konst(5224095453426370650u64, "k_strata_kernel_json_de_types_QueryDef_263b3b8e_k36abb231", k_strata_kernel_json_de_types_QueryDef_263b3b8e_k36abb231__nm_init) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k378dbd9a__nm_init() -> Arc<String> {
return Arc::new(String::from("filter"));
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k378dbd9a() -> Arc<String> { __nm_konst(1968405103858281781u64, "k_strata_kernel_json_de_types_QueryDef_263b3b8e_k378dbd9a", k_strata_kernel_json_de_types_QueryDef_263b3b8e_k378dbd9a__nm_init) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k3c510e54__nm_init() -> Tstrata_types_Result_b458f903 {
return Tstrata_types_Result_b458f903 { v: Arc::new(__nm_Tstrata_types_Result_b458f903::C1(Arc::new(String::from("invalid length 1, expected struct QueryDef with 9 elements")))) };
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k3c510e54() -> Tstrata_types_Result_b458f903 { __nm_konst(1393552565728333024u64, "k_strata_kernel_json_de_types_QueryDef_263b3b8e_k3c510e54", k_strata_kernel_json_de_types_QueryDef_263b3b8e_k3c510e54__nm_init) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k3e7a8084__nm_init() -> Tstrata_types_Result_9f986ba3 {
return Tstrata_types_Result_9f986ba3 { v: Arc::new(__nm_Tstrata_types_Result_9f986ba3::C1(Arc::new(String::from("invalid length 2, expected struct QueryDef with 9 elements")))) };
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k3e7a8084() -> Tstrata_types_Result_9f986ba3 { __nm_konst(11854431331638117758u64, "k_strata_kernel_json_de_types_QueryDef_263b3b8e_k3e7a8084", k_strata_kernel_json_de_types_QueryDef_263b3b8e_k3e7a8084__nm_init) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k43397f77__nm_init() -> Tstrata_types_Result_1a60211b {
return Tstrata_types_Result_1a60211b { v: Arc::new(__nm_Tstrata_types_Result_1a60211b::C1(Arc::new(String::from("invalid length 0, expected struct QueryDef with 9 elements")))) };
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k43397f77() -> Tstrata_types_Result_1a60211b { __nm_konst(9594817491239437501u64, "k_strata_kernel_json_de_types_QueryDef_263b3b8e_k43397f77", k_strata_kernel_json_de_types_QueryDef_263b3b8e_k43397f77__nm_init) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k46ea2341__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k46ea2341() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(16165579341743131884u64, "k_strata_kernel_json_de_types_QueryDef_263b3b8e_k46ea2341", k_strata_kernel_json_de_types_QueryDef_263b3b8e_k46ea2341__nm_init) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k5353a522__nm_init() -> Arc<String> {
return Arc::new(String::from("object"));
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k5353a522() -> Arc<String> { __nm_konst(16388499142458450927u64, "k_strata_kernel_json_de_types_QueryDef_263b3b8e_k5353a522", k_strata_kernel_json_de_types_QueryDef_263b3b8e_k5353a522__nm_init) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k572704a1__nm_init() -> Arc<String> {
return Arc::new(String::from("id"));
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k572704a1() -> Arc<String> { __nm_konst(5151500774432522373u64, "k_strata_kernel_json_de_types_QueryDef_263b3b8e_k572704a1", k_strata_kernel_json_de_types_QueryDef_263b3b8e_k572704a1__nm_init) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k58bebb8b__nm_init() -> Arc<String> {
return Arc::new(String::from("struct QueryDef"));
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k58bebb8b() -> Arc<String> { __nm_konst(4451175923789601781u64, "k_strata_kernel_json_de_types_QueryDef_263b3b8e_k58bebb8b", k_strata_kernel_json_de_types_QueryDef_263b3b8e_k58bebb8b__nm_init) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k5c15a11a__nm_init() -> Tstrata_types_Result_1a60211b {
return Tstrata_types_Result_1a60211b { v: Arc::new(__nm_Tstrata_types_Result_1a60211b::C1(Arc::new(String::from("missing field `id`")))) };
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k5c15a11a() -> Tstrata_types_Result_1a60211b { __nm_konst(16269120138714329396u64, "k_strata_kernel_json_de_types_QueryDef_263b3b8e_k5c15a11a", k_strata_kernel_json_de_types_QueryDef_263b3b8e_k5c15a11a__nm_init) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k677ae092__nm_init() -> Arc<String> {
return Arc::new(String::from("declared_fields"));
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k677ae092() -> Arc<String> { __nm_konst(634067788526894101u64, "k_strata_kernel_json_de_types_QueryDef_263b3b8e_k677ae092", k_strata_kernel_json_de_types_QueryDef_263b3b8e_k677ae092__nm_init) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k6c60affc__nm_init() -> Tstd_Option_78d0d399 {
return Tstd_Option_78d0d399 { v: Arc::new(__nm_Tstd_Option_78d0d399::C0) };
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k6c60affc() -> Tstd_Option_78d0d399 { __nm_konst(16174344202089035085u64, "k_strata_kernel_json_de_types_QueryDef_263b3b8e_k6c60affc", k_strata_kernel_json_de_types_QueryDef_263b3b8e_k6c60affc__nm_init) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k6f46cb85__nm_init() -> Tstrata_types_Result_8ab5c1dc {
return Tstrata_types_Result_8ab5c1dc { v: Arc::new(__nm_Tstrata_types_Result_8ab5c1dc::C1(Arc::new(String::from("invalid length 3, expected struct QueryDef with 9 elements")))) };
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k6f46cb85() -> Tstrata_types_Result_8ab5c1dc { __nm_konst(8210620194604256820u64, "k_strata_kernel_json_de_types_QueryDef_263b3b8e_k6f46cb85", k_strata_kernel_json_de_types_QueryDef_263b3b8e_k6f46cb85__nm_init) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k741358f3__nm_init() -> Tstrata_types_Result_cb42b998 {
return Tstrata_types_Result_cb42b998 { v: Arc::new(__nm_Tstrata_types_Result_cb42b998::C1(Arc::new(String::from("invalid length 5, expected struct QueryDef with 9 elements")))) };
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k741358f3() -> Tstrata_types_Result_cb42b998 { __nm_konst(17363505551569021254u64, "k_strata_kernel_json_de_types_QueryDef_263b3b8e_k741358f3", k_strata_kernel_json_de_types_QueryDef_263b3b8e_k741358f3__nm_init) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k76b67f04__nm_init() -> Tstrata_types_Result_8ab5c1dc {
return Tstrata_types_Result_8ab5c1dc { v: Arc::new(__nm_Tstrata_types_Result_8ab5c1dc::C1(Arc::new(String::from("missing field `params`")))) };
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k76b67f04() -> Tstrata_types_Result_8ab5c1dc { __nm_konst(15131335395301464413u64, "k_strata_kernel_json_de_types_QueryDef_263b3b8e_k76b67f04", k_strata_kernel_json_de_types_QueryDef_263b3b8e_k76b67f04__nm_init) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k7978adb4__nm_init() -> Tstrata_types_Result_cb42b998 {
let mut t_0: Tstd_Option_e029f5cd;
t_0 = Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) };
return Tstrata_types_Result_cb42b998 { v: Arc::new(__nm_Tstrata_types_Result_cb42b998::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k7978adb4() -> Tstrata_types_Result_cb42b998 { __nm_konst(9986635246109846243u64, "k_strata_kernel_json_de_types_QueryDef_263b3b8e_k7978adb4", k_strata_kernel_json_de_types_QueryDef_263b3b8e_k7978adb4__nm_init) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k7cbf943c__nm_init() -> Tstd_Option_5f8060c7 {
return Tstd_Option_5f8060c7 { v: Arc::new(__nm_Tstd_Option_5f8060c7::C0) };
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k7cbf943c() -> Tstd_Option_5f8060c7 { __nm_konst(4227511405491573148u64, "k_strata_kernel_json_de_types_QueryDef_263b3b8e_k7cbf943c", k_strata_kernel_json_de_types_QueryDef_263b3b8e_k7cbf943c__nm_init) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k8b5faeea__nm_init() -> Tstd_Option_fe50e6d1 {
return Tstd_Option_fe50e6d1 { v: Arc::new(__nm_Tstd_Option_fe50e6d1::C0) };
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k8b5faeea() -> Tstd_Option_fe50e6d1 { __nm_konst(6106073477883292575u64, "k_strata_kernel_json_de_types_QueryDef_263b3b8e_k8b5faeea", k_strata_kernel_json_de_types_QueryDef_263b3b8e_k8b5faeea__nm_init) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k8e4bd1bd__nm_init() -> Tstd_Option_ac79e080 {
return Tstd_Option_ac79e080 { v: Arc::new(__nm_Tstd_Option_ac79e080::C0) };
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k8e4bd1bd() -> Tstd_Option_ac79e080 { __nm_konst(16825138202454284074u64, "k_strata_kernel_json_de_types_QueryDef_263b3b8e_k8e4bd1bd", k_strata_kernel_json_de_types_QueryDef_263b3b8e_k8e4bd1bd__nm_init) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_ka8266938__nm_init() -> Tstrata_types_Result_b0cdcc13 {
let mut t_0: Tstd_Option_a1c65d1b;
t_0 = Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C0) };
return Tstrata_types_Result_b0cdcc13 { v: Arc::new(__nm_Tstrata_types_Result_b0cdcc13::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_ka8266938() -> Tstrata_types_Result_b0cdcc13 { __nm_konst(6074065131149922445u64, "k_strata_kernel_json_de_types_QueryDef_263b3b8e_ka8266938", k_strata_kernel_json_de_types_QueryDef_263b3b8e_ka8266938__nm_init) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_kb029291b__nm_init() -> Arc<String> {
return Arc::new(String::from("tree"));
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_kb029291b() -> Arc<String> { __nm_konst(9244008894206218026u64, "k_strata_kernel_json_de_types_QueryDef_263b3b8e_kb029291b", k_strata_kernel_json_de_types_QueryDef_263b3b8e_kb029291b__nm_init) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_kb56c3651__nm_init() -> Tstrata_types_Result_0debdeea {
return Tstrata_types_Result_0debdeea { v: Arc::new(__nm_Tstrata_types_Result_0debdeea::C1(Arc::new(String::from("missing field `order`")))) };
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_kb56c3651() -> Tstrata_types_Result_0debdeea { __nm_konst(2083514155725717985u64, "k_strata_kernel_json_de_types_QueryDef_263b3b8e_kb56c3651", k_strata_kernel_json_de_types_QueryDef_263b3b8e_kb56c3651__nm_init) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_kb81d2416__nm_init() -> Tstrata_types_Result_b458f903 {
return Tstrata_types_Result_b458f903 { v: Arc::new(__nm_Tstrata_types_Result_b458f903::C1(Arc::new(String::from("missing field `object`")))) };
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_kb81d2416() -> Tstrata_types_Result_b458f903 { __nm_konst(61351585622494658u64, "k_strata_kernel_json_de_types_QueryDef_263b3b8e_kb81d2416", k_strata_kernel_json_de_types_QueryDef_263b3b8e_kb81d2416__nm_init) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_kc6835540__nm_init() -> Tstrata_types_Result_abb4b459 {
let mut t_0: Tstd_Option_1397fb54;
t_0 = Tstd_Option_1397fb54 { v: Arc::new(__nm_Tstd_Option_1397fb54::C0) };
return Tstrata_types_Result_abb4b459 { v: Arc::new(__nm_Tstrata_types_Result_abb4b459::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_kc6835540() -> Tstrata_types_Result_abb4b459 { __nm_konst(1819973890345924875u64, "k_strata_kernel_json_de_types_QueryDef_263b3b8e_kc6835540", k_strata_kernel_json_de_types_QueryDef_263b3b8e_kc6835540__nm_init) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_kca716d99__nm_init() -> Arc<String> {
return Arc::new(String::from("limit"));
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_kca716d99() -> Arc<String> { __nm_konst(5772727768199363559u64, "k_strata_kernel_json_de_types_QueryDef_263b3b8e_kca716d99", k_strata_kernel_json_de_types_QueryDef_263b3b8e_kca716d99__nm_init) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_kccadc96a__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_kccadc96a() -> Arc<String> { __nm_konst(2787296577142854477u64, "k_strata_kernel_json_de_types_QueryDef_263b3b8e_kccadc96a", k_strata_kernel_json_de_types_QueryDef_263b3b8e_kccadc96a__nm_init) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_kcdbd9274__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_kcdbd9274() -> Tstd_Option_28373926 { __nm_konst(13072471798842884217u64, "k_strata_kernel_json_de_types_QueryDef_263b3b8e_kcdbd9274", k_strata_kernel_json_de_types_QueryDef_263b3b8e_kcdbd9274__nm_init) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_kd1455098__nm_init() -> Arc<String> {
return Arc::new(String::from("params"));
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_kd1455098() -> Arc<String> { __nm_konst(3007502227257344188u64, "k_strata_kernel_json_de_types_QueryDef_263b3b8e_kd1455098", k_strata_kernel_json_de_types_QueryDef_263b3b8e_kd1455098__nm_init) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_kdb25706b__nm_init() -> Arc<String> {
return Arc::new(String::from("aggregates"));
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_kdb25706b() -> Arc<String> { __nm_konst(1498996672930649334u64, "k_strata_kernel_json_de_types_QueryDef_263b3b8e_kdb25706b", k_strata_kernel_json_de_types_QueryDef_263b3b8e_kdb25706b__nm_init) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_kdcc02418__nm_init() -> Tstd_Option_1ddf5762 {
return Tstd_Option_1ddf5762 { v: Arc::new(__nm_Tstd_Option_1ddf5762::C0) };
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_kdcc02418() -> Tstd_Option_1ddf5762 { __nm_konst(17043414127551148899u64, "k_strata_kernel_json_de_types_QueryDef_263b3b8e_kdcc02418", k_strata_kernel_json_de_types_QueryDef_263b3b8e_kdcc02418__nm_init) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_kef55a572__nm_init() -> Tstrata_types_Result_358e0e88 {
let mut t_0: Tstd_Option_b7a94a80;
t_0 = Tstd_Option_b7a94a80 { v: Arc::new(__nm_Tstd_Option_b7a94a80::C0) };
return Tstrata_types_Result_358e0e88 { v: Arc::new(__nm_Tstrata_types_Result_358e0e88::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_kef55a572() -> Tstrata_types_Result_358e0e88 { __nm_konst(16102757887655531402u64, "k_strata_kernel_json_de_types_QueryDef_263b3b8e_kef55a572", k_strata_kernel_json_de_types_QueryDef_263b3b8e_kef55a572__nm_init) }

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_ff7d1914 {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_1a60211b;
let mut x_15: Tstrata_types_Result_1a60211b;
let mut r_117: Tstrata_types_Result_ff7d1914;
let mut r_323: Tstrata_types_Result_ff7d1914;
x_8 = __nm_bofu((((v_7.len() as u64)) as u128));
t_9 = Big::S(0i64);
t_10 = __nm_blt(t_9, x_8.clone());
if (t_10) != 0 {
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: Tstrata_types_Json;
t_11 = Big::S(0i64);
t_12 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_11.clone(), Big::S(0i64))) | (__nm_ble(t_12, t_11.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.QueryDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_types_QueryId_d198f5ba(t_13);
} else {
r_14 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_k43397f77();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1a60211b::C0(__f0) => {
let mut v_16: Tstrata_types_QueryId;
v_16 = __f0;
r_117 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_o1(x_8, v_7, v_16);
}
__nm_Tstrata_types_Result_1a60211b::C1(__f0) => {
let mut v_116: Arc<String>;
v_116 = __f0;
r_117 = Tstrata_types_Result_ff7d1914 { v: Arc::new(__nm_Tstrata_types_Result_ff7d1914::C1(v_116)) };
}
_ => {
__nm_trap();
}
}
}
r_323 = r_117;
return r_323;
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_o1(mut x_8: Big, mut v_7: Arc<Vec<Tstrata_types_Json>>, mut v_16: Tstrata_types_QueryId) -> Tstrata_types_Result_ff7d1914 {
let mut t_17: Big;
let mut t_18: u8;
let mut r_22: Tstrata_types_Result_b458f903;
let mut x_23: Tstrata_types_Result_b458f903;
let mut r_115: Tstrata_types_Result_ff7d1914;
let mut r_117: Tstrata_types_Result_ff7d1914;
t_17 = Big::S(1i64);
t_18 = __nm_blt(t_17, x_8.clone());
if (t_18) != 0 {
let mut t_19: Big;
let mut t_20: Big;
let mut t_21: Tstrata_types_Json;
t_19 = Big::S(1i64);
t_20 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_19.clone(), Big::S(0i64))) | (__nm_ble(t_20, t_19.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.QueryDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_21 = v_7[__nm_ix(((__nm_btos(t_19)) as u64))].clone();
r_22 = k_strata_kernel_json_de_types_ObjectTypeId_8f337c83(t_21);
} else {
r_22 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_k3c510e54();
}
x_23 = r_22;
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
let mut v_24: Tstrata_types_ObjectTypeId;
v_24 = __f0;
r_115 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_o2(x_8, v_7, v_16, v_24);
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_114: Arc<String>;
v_114 = __f0;
r_115 = Tstrata_types_Result_ff7d1914 { v: Arc::new(__nm_Tstrata_types_Result_ff7d1914::C1(v_114)) };
}
_ => {
__nm_trap();
}
}
}
r_117 = r_115;
return r_117;
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_o10(mut v_169: Tstrata_types_Json) -> Tstd_Option_5f8060c7 {
let mut t_170: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_090e02c8>;
let mut t_171: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_5a91c367>;
let mut t_172: Tstrata_types_Result_358e0e88;
let mut r_173: Tstd_Option_5f8060c7;
t_170 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_090e02c8 { k_strata_kernel_json_de_types_AggregateDef_bcf3175e(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_090e02c8>) };
t_171 = k_strata_kernel_json_de_array_4931ac9f(t_170);
t_172 = k_strata_kernel_json_de_option_7416d285_u(t_171, v_169);
r_173 = Tstd_Option_5f8060c7 { v: Arc::new(__nm_Tstd_Option_5f8060c7::C1(t_172)) };
return r_173;
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_o11(mut v_178: Tstrata_types_Json) -> Tstd_Option_bc173aa9 {
let mut t_179: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_180: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_45087c4d>;
let mut t_181: Tstrata_types_Result_b0cdcc13;
let mut r_182: Tstd_Option_bc173aa9;
t_179 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_180 = k_strata_kernel_json_de_array_3951d5c8(t_179);
t_181 = k_strata_kernel_json_de_option_e28a71b2_u(t_180, v_178);
r_182 = Tstd_Option_bc173aa9 { v: Arc::new(__nm_Tstd_Option_bc173aa9::C1(t_181)) };
return r_182;
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_o12(mut v_187: Tstrata_types_Json) -> Tstd_Option_fe50e6d1 {
let mut t_188: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f2ce7847>;
let mut t_189: Tstrata_types_Result_abb4b459;
let mut r_190: Tstd_Option_fe50e6d1;
t_188 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_f2ce7847 { k_strata_kernel_json_de_types_TreeDef_c0077f48(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f2ce7847>) };
t_189 = k_strata_kernel_json_de_option_53110596_u(t_188, v_187);
r_190 = Tstd_Option_fe50e6d1 { v: Arc::new(__nm_Tstd_Option_fe50e6d1::C1(t_189)) };
return r_190;
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_o13(mut v_193: Tstrata_types_Result_1a60211b, mut x_192: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_198: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_199: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_193;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1a60211b::C0(__f0) => {
r_198 = x_192;
}
__nm_Tstrata_types_Result_1a60211b::C1(__f0) => {
let mut v_195: Arc<String>;
let mut t_196: Arc<String>;
let mut t_197: Tstd_Tuple2_c93ae201;
v_195 = __f0;
t_196 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_k572704a1();
t_197 = Tstd_Tuple2_c93ae201 { f_0: t_196, f_1: v_195 };
r_198 = { let mut __t = x_192; let __v = t_197; __nm_push("strata.kernel.json.de.types.QueryDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_199 = r_198;
return r_199;
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_o14(mut v_201: Tstrata_types_Result_b458f903, mut x_200: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_206: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_207: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_201;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
r_206 = x_200;
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_203: Arc<String>;
let mut t_204: Arc<String>;
let mut t_205: Tstd_Tuple2_c93ae201;
v_203 = __f0;
t_204 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_k5353a522();
t_205 = Tstd_Tuple2_c93ae201 { f_0: t_204, f_1: v_203 };
r_206 = { let mut __t = x_200; let __v = t_205; __nm_push("strata.kernel.json.de.types.QueryDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_207 = r_206;
return r_207;
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_o15(mut v_209: Tstrata_types_Result_9f986ba3, mut x_208: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_214: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_215: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_209;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
r_214 = x_208;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
let mut v_211: Arc<String>;
let mut t_212: Arc<String>;
let mut t_213: Tstd_Tuple2_c93ae201;
v_211 = __f0;
t_212 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_k378dbd9a();
t_213 = Tstd_Tuple2_c93ae201 { f_0: t_212, f_1: v_211 };
r_214 = { let mut __t = x_208; let __v = t_213; __nm_push("strata.kernel.json.de.types.QueryDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_215 = r_214;
return r_215;
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_o16(mut v_217: Tstrata_types_Result_8ab5c1dc, mut x_216: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_222: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_223: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_217;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8ab5c1dc::C0(__f0) => {
r_222 = x_216;
}
__nm_Tstrata_types_Result_8ab5c1dc::C1(__f0) => {
let mut v_219: Arc<String>;
let mut t_220: Arc<String>;
let mut t_221: Tstd_Tuple2_c93ae201;
v_219 = __f0;
t_220 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_kd1455098();
t_221 = Tstd_Tuple2_c93ae201 { f_0: t_220, f_1: v_219 };
r_222 = { let mut __t = x_216; let __v = t_221; __nm_push("strata.kernel.json.de.types.QueryDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_223 = r_222;
return r_223;
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_o17(mut v_225: Tstrata_types_Result_0debdeea, mut x_224: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_230: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_231: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_225;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0debdeea::C0(__f0) => {
r_230 = x_224;
}
__nm_Tstrata_types_Result_0debdeea::C1(__f0) => {
let mut v_227: Arc<String>;
let mut t_228: Arc<String>;
let mut t_229: Tstd_Tuple2_c93ae201;
v_227 = __f0;
t_228 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_k13a916a4();
t_229 = Tstd_Tuple2_c93ae201 { f_0: t_228, f_1: v_227 };
r_230 = { let mut __t = x_224; let __v = t_229; __nm_push("strata.kernel.json.de.types.QueryDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_231 = r_230;
return r_231;
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_o18(mut v_233: Tstrata_types_Result_cb42b998, mut x_232: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_238: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_239: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_233;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cb42b998::C0(__f0) => {
r_238 = x_232;
}
__nm_Tstrata_types_Result_cb42b998::C1(__f0) => {
let mut v_235: Arc<String>;
let mut t_236: Arc<String>;
let mut t_237: Tstd_Tuple2_c93ae201;
v_235 = __f0;
t_236 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_kca716d99();
t_237 = Tstd_Tuple2_c93ae201 { f_0: t_236, f_1: v_235 };
r_238 = { let mut __t = x_232; let __v = t_237; __nm_push("strata.kernel.json.de.types.QueryDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_239 = r_238;
return r_239;
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_o19(mut v_241: Tstrata_types_Result_358e0e88, mut x_240: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_246: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_247: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_241;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_358e0e88::C0(__f0) => {
r_246 = x_240;
}
__nm_Tstrata_types_Result_358e0e88::C1(__f0) => {
let mut v_243: Arc<String>;
let mut t_244: Arc<String>;
let mut t_245: Tstd_Tuple2_c93ae201;
v_243 = __f0;
t_244 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_kdb25706b();
t_245 = Tstd_Tuple2_c93ae201 { f_0: t_244, f_1: v_243 };
r_246 = { let mut __t = x_240; let __v = t_245; __nm_push("strata.kernel.json.de.types.QueryDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_247 = r_246;
return r_247;
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_o2(mut x_8: Big, mut v_7: Arc<Vec<Tstrata_types_Json>>, mut v_16: Tstrata_types_QueryId, mut v_24: Tstrata_types_ObjectTypeId) -> Tstrata_types_Result_ff7d1914 {
let mut t_25: Big;
let mut t_26: u8;
let mut r_31: Tstrata_types_Result_9f986ba3;
let mut x_32: Tstrata_types_Result_9f986ba3;
let mut r_113: Tstrata_types_Result_ff7d1914;
let mut r_115: Tstrata_types_Result_ff7d1914;
t_25 = Big::S(2i64);
t_26 = __nm_blt(t_25, x_8.clone());
if (t_26) != 0 {
let mut t_27: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>;
let mut t_28: Big;
let mut t_29: Big;
let mut t_30: Tstrata_types_Json;
t_27 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_51e0da99 { k_strata_kernel_json_de_types_Expr_5fe5a722(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>) };
t_28 = Big::S(2i64);
t_29 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_28.clone(), Big::S(0i64))) | (__nm_ble(t_29, t_28.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.QueryDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_30 = v_7[__nm_ix(((__nm_btos(t_28)) as u64))].clone();
r_31 = k_strata_kernel_json_de_option_2f131468_u(t_27, t_30);
} else {
r_31 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_k3e7a8084();
}
x_32 = r_31;
{ let __nm_s = x_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
let mut v_33: Tstd_Option_28e54c83;
v_33 = __f0;
r_113 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_o3(x_8, v_7, v_16, v_24, v_33);
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
let mut v_112: Arc<String>;
v_112 = __f0;
r_113 = Tstrata_types_Result_ff7d1914 { v: Arc::new(__nm_Tstrata_types_Result_ff7d1914::C1(v_112)) };
}
_ => {
__nm_trap();
}
}
}
r_115 = r_113;
return r_115;
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_o20(mut v_249: Tstrata_types_Result_b0cdcc13, mut x_248: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_254: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_255: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_249;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b0cdcc13::C0(__f0) => {
r_254 = x_248;
}
__nm_Tstrata_types_Result_b0cdcc13::C1(__f0) => {
let mut v_251: Arc<String>;
let mut t_252: Arc<String>;
let mut t_253: Tstd_Tuple2_c93ae201;
v_251 = __f0;
t_252 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_k677ae092();
t_253 = Tstd_Tuple2_c93ae201 { f_0: t_252, f_1: v_251 };
r_254 = { let mut __t = x_248; let __v = t_253; __nm_push("strata.kernel.json.de.types.QueryDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_255 = r_254;
return r_255;
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_o21(mut v_257: Tstrata_types_Result_abb4b459, mut x_256: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_262: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_263: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_257;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_abb4b459::C0(__f0) => {
r_262 = x_256;
}
__nm_Tstrata_types_Result_abb4b459::C1(__f0) => {
let mut v_259: Arc<String>;
let mut t_260: Arc<String>;
let mut t_261: Tstd_Tuple2_c93ae201;
v_259 = __f0;
t_260 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_kb029291b();
t_261 = Tstd_Tuple2_c93ae201 { f_0: t_260, f_1: v_259 };
r_262 = { let mut __t = x_256; let __v = t_261; __nm_push("strata.kernel.json.de.types.QueryDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_263 = r_262;
return r_263;
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_o22(mut t_267: Tstd_Tuple2_c93ae201, mut v_271: Tstd_Tuple2_c93ae201, mut t_266: Tstd_Option_28373926) -> Tstd_Option_28373926 {
let mut t_272: u8;
let mut r_273: Tstd_Option_28373926;
let mut r_274: Tstd_Option_28373926;
t_272 = __nm_slt(&*{t_267.f_0.clone()}, &*{v_271.f_0});
if (t_272) != 0 {
r_273 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_267)) };
} else {
r_273 = t_266;
}
r_274 = r_273;
return r_274;
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_o3(mut x_8: Big, mut v_7: Arc<Vec<Tstrata_types_Json>>, mut v_16: Tstrata_types_QueryId, mut v_24: Tstrata_types_ObjectTypeId, mut v_33: Tstd_Option_28e54c83) -> Tstrata_types_Result_ff7d1914 {
let mut t_34: Big;
let mut t_35: u8;
let mut r_41: Tstrata_types_Result_8ab5c1dc;
let mut x_42: Tstrata_types_Result_8ab5c1dc;
let mut r_111: Tstrata_types_Result_ff7d1914;
let mut r_113: Tstrata_types_Result_ff7d1914;
t_34 = Big::S(3i64);
t_35 = __nm_blt(t_34, x_8.clone());
if (t_35) != 0 {
let mut t_36: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_37: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_38: Big;
let mut t_39: Big;
let mut t_40: Tstrata_types_Json;
t_36 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_37 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_38 = Big::S(3i64);
t_39 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_38.clone(), Big::S(0i64))) | (__nm_ble(t_39, t_38.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.QueryDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_40 = v_7[__nm_ix(((__nm_btos(t_38)) as u64))].clone();
r_41 = k_strata_kernel_json_de_distinct_set_104bb57d_u(t_36, t_37, t_40);
} else {
r_41 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_k6f46cb85();
}
x_42 = r_41;
{ let __nm_s = x_42;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8ab5c1dc::C0(__f0) => {
let mut v_43: Tstd_Set_284063f7;
let mut t_44: Big;
let mut t_45: u8;
let mut r_50: Tstrata_types_Result_0debdeea;
let mut x_51: Tstrata_types_Result_0debdeea;
let mut r_109: Tstrata_types_Result_ff7d1914;
v_43 = __f0;
t_44 = Big::S(4i64);
t_45 = __nm_blt(t_44, x_8.clone());
if (t_45) != 0 {
let mut t_46: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_063e37ad>;
let mut t_47: Big;
let mut t_48: Big;
let mut t_49: Tstrata_types_Json;
t_46 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_063e37ad { k_strata_kernel_json_de_types_OrderKey_c221357f(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_063e37ad>) };
t_47 = Big::S(4i64);
t_48 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_47.clone(), Big::S(0i64))) | (__nm_ble(t_48, t_47.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.QueryDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_49 = v_7[__nm_ix(((__nm_btos(t_47)) as u64))].clone();
r_50 = k_strata_kernel_json_de_array_2fea14b7_u(t_46, t_49);
} else {
r_50 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_k0dc7b569();
}
x_51 = r_50;
{ let __nm_s = x_51;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0debdeea::C0(__f0) => {
let mut v_52: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_53: Big;
let mut t_54: u8;
let mut r_59: Tstrata_types_Result_cb42b998;
let mut x_60: Tstrata_types_Result_cb42b998;
let mut r_107: Tstrata_types_Result_ff7d1914;
v_52 = __f0;
t_53 = Big::S(5i64);
t_54 = __nm_blt(t_53, x_8.clone());
if (t_54) != 0 {
let mut t_55: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_248e2173>;
let mut t_56: Big;
let mut t_57: Big;
let mut t_58: Tstrata_types_Json;
t_55 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_248e2173 { k_strata_kernel_json_de_u32_8630af84(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_248e2173>) };
t_56 = Big::S(5i64);
t_57 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_56.clone(), Big::S(0i64))) | (__nm_ble(t_57, t_56.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.QueryDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_58 = v_7[__nm_ix(((__nm_btos(t_56)) as u64))].clone();
r_59 = k_strata_kernel_json_de_option_8dbdf0f4_u(t_55, t_58);
} else {
r_59 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_k741358f3();
}
x_60 = r_59;
{ let __nm_s = x_60;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cb42b998::C0(__f0) => {
let mut v_61: Tstd_Option_e029f5cd;
let mut t_62: Big;
let mut t_63: u8;
let mut r_69: Tstrata_types_Result_358e0e88;
let mut x_70: Tstrata_types_Result_358e0e88;
let mut r_105: Tstrata_types_Result_ff7d1914;
v_61 = __f0;
t_62 = Big::S(6i64);
t_63 = __nm_blt(t_62, x_8.clone());
if (t_63) != 0 {
let mut t_64: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_090e02c8>;
let mut t_65: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_5a91c367>;
let mut t_66: Big;
let mut t_67: Big;
let mut t_68: Tstrata_types_Json;
t_64 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_090e02c8 { k_strata_kernel_json_de_types_AggregateDef_bcf3175e(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_090e02c8>) };
t_65 = k_strata_kernel_json_de_array_4931ac9f(t_64);
t_66 = Big::S(6i64);
t_67 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_66.clone(), Big::S(0i64))) | (__nm_ble(t_67, t_66.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.QueryDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_68 = v_7[__nm_ix(((__nm_btos(t_66)) as u64))].clone();
r_69 = k_strata_kernel_json_de_option_7416d285_u(t_65, t_68);
} else {
r_69 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_kef55a572();
}
x_70 = r_69;
{ let __nm_s = x_70;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_358e0e88::C0(__f0) => {
let mut v_71: Tstd_Option_b7a94a80;
let mut t_72: Big;
let mut t_73: u8;
let mut r_79: Tstrata_types_Result_b0cdcc13;
let mut x_80: Tstrata_types_Result_b0cdcc13;
let mut r_103: Tstrata_types_Result_ff7d1914;
v_71 = __f0;
t_72 = Big::S(7i64);
t_73 = __nm_blt(t_72, x_8.clone());
if (t_73) != 0 {
let mut t_74: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_75: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_45087c4d>;
let mut t_76: Big;
let mut t_77: Big;
let mut t_78: Tstrata_types_Json;
t_74 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_75 = k_strata_kernel_json_de_array_3951d5c8(t_74);
t_76 = Big::S(7i64);
t_77 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_76.clone(), Big::S(0i64))) | (__nm_ble(t_77, t_76.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.QueryDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_78 = v_7[__nm_ix(((__nm_btos(t_76)) as u64))].clone();
r_79 = k_strata_kernel_json_de_option_e28a71b2_u(t_75, t_78);
} else {
r_79 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_ka8266938();
}
x_80 = r_79;
{ let __nm_s = x_80;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b0cdcc13::C0(__f0) => {
let mut v_81: Tstd_Option_a1c65d1b;
let mut t_82: Big;
let mut t_83: u8;
let mut r_88: Tstrata_types_Result_abb4b459;
let mut x_89: Tstrata_types_Result_abb4b459;
let mut r_101: Tstrata_types_Result_ff7d1914;
v_81 = __f0;
t_82 = Big::S(8i64);
t_83 = __nm_blt(t_82, x_8.clone());
if (t_83) != 0 {
let mut t_84: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f2ce7847>;
let mut t_85: Big;
let mut t_86: Big;
let mut t_87: Tstrata_types_Json;
t_84 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_f2ce7847 { k_strata_kernel_json_de_types_TreeDef_c0077f48(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f2ce7847>) };
t_85 = Big::S(8i64);
t_86 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_85.clone(), Big::S(0i64))) | (__nm_ble(t_86, t_85.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.QueryDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_87 = {v_7}[__nm_ix(((__nm_btos(t_85)) as u64))].clone();
r_88 = k_strata_kernel_json_de_option_53110596_u(t_84, t_87);
} else {
r_88 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_kc6835540();
}
x_89 = r_88;
{ let __nm_s = x_89;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_abb4b459::C0(__f0) => {
let mut v_90: Tstd_Option_1397fb54;
let mut t_91: Big;
let mut t_92: u8;
let mut r_99: Tstrata_types_Result_ff7d1914;
v_90 = __f0;
t_91 = Big::S(9i64);
t_92 = __nm_blt(t_91, x_8.clone());
if (t_92) != 0 {
let mut t_93: Arc<String>;
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
let mut t_96: Arc<String>;
let mut t_97: Arc<String>;
t_93 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_k11696275();
t_94 = __nm_bdec(x_8);
t_95 = __nm_cat(t_93, &*{t_94});
t_96 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_kccadc96a();
t_97 = __nm_cat(t_95, &*{t_96});
r_99 = Tstrata_types_Result_ff7d1914 { v: Arc::new(__nm_Tstrata_types_Result_ff7d1914::C1(t_97)) };
} else {
let mut t_98: Tstrata_types_QueryDef;
t_98 = Tstrata_types_QueryDef { f_0: v_16, f_1: v_24, f_2: v_33, f_3: v_43, f_4: v_52, f_5: v_61, f_6: v_71, f_7: v_81, f_8: v_90 };
r_99 = Tstrata_types_Result_ff7d1914 { v: Arc::new(__nm_Tstrata_types_Result_ff7d1914::C0(t_98)) };
}
r_101 = r_99;
}
__nm_Tstrata_types_Result_abb4b459::C1(__f0) => {
let mut v_100: Arc<String>;
v_100 = __f0;
r_101 = Tstrata_types_Result_ff7d1914 { v: Arc::new(__nm_Tstrata_types_Result_ff7d1914::C1(v_100)) };
}
_ => {
__nm_trap();
}
}
}
r_103 = r_101;
}
__nm_Tstrata_types_Result_b0cdcc13::C1(__f0) => {
let mut v_102: Arc<String>;
v_102 = __f0;
r_103 = Tstrata_types_Result_ff7d1914 { v: Arc::new(__nm_Tstrata_types_Result_ff7d1914::C1(v_102)) };
}
_ => {
__nm_trap();
}
}
}
r_105 = r_103;
}
__nm_Tstrata_types_Result_358e0e88::C1(__f0) => {
let mut v_104: Arc<String>;
v_104 = __f0;
r_105 = Tstrata_types_Result_ff7d1914 { v: Arc::new(__nm_Tstrata_types_Result_ff7d1914::C1(v_104)) };
}
_ => {
__nm_trap();
}
}
}
r_107 = r_105;
}
__nm_Tstrata_types_Result_cb42b998::C1(__f0) => {
let mut v_106: Arc<String>;
v_106 = __f0;
r_107 = Tstrata_types_Result_ff7d1914 { v: Arc::new(__nm_Tstrata_types_Result_ff7d1914::C1(v_106)) };
}
_ => {
__nm_trap();
}
}
}
r_109 = r_107;
}
__nm_Tstrata_types_Result_0debdeea::C1(__f0) => {
let mut v_108: Arc<String>;
v_108 = __f0;
r_109 = Tstrata_types_Result_ff7d1914 { v: Arc::new(__nm_Tstrata_types_Result_ff7d1914::C1(v_108)) };
}
_ => {
__nm_trap();
}
}
}
r_111 = r_109;
}
__nm_Tstrata_types_Result_8ab5c1dc::C1(__f0) => {
let mut v_110: Arc<String>;
v_110 = __f0;
r_111 = Tstrata_types_Result_ff7d1914 { v: Arc::new(__nm_Tstrata_types_Result_ff7d1914::C1(v_110)) };
}
_ => {
__nm_trap();
}
}
}
r_113 = r_111;
return r_113;
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_o5(mut x_125: Tstd_Option_88884a1d, mut x_132: Tstd_Option_6287af5a, mut x_140: Tstd_Option_ac79e080, mut x_149: Tstd_Option_cfd842d4, mut x_157: Tstd_Option_1ddf5762, mut x_165: Tstd_Option_78d0d399, mut x_174: Tstd_Option_5f8060c7, mut x_183: Tstd_Option_bc173aa9, mut x_191: Tstd_Option_fe50e6d1) -> Tstrata_types_Result_ff7d1914 {
let mut r_276: Tstrata_types_Result_1a60211b;
let mut r_320: Tstrata_types_Result_ff7d1914;
let mut r_322: Tstrata_types_Result_ff7d1914;
{ let __nm_s = x_125;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_88884a1d::C0 => {
r_276 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_k5c15a11a();
}
__nm_Tstd_Option_88884a1d::C1(__f0) => {
let mut v_275: Tstrata_types_Result_1a60211b;
v_275 = __f0;
r_276 = v_275;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_276;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1a60211b::C0(__f0) => {
let mut v_277: Tstrata_types_QueryId;
let mut r_279: Tstrata_types_Result_b458f903;
let mut r_318: Tstrata_types_Result_ff7d1914;
v_277 = __f0;
{ let __nm_s = x_132;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6287af5a::C0 => {
r_279 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_kb81d2416();
}
__nm_Tstd_Option_6287af5a::C1(__f0) => {
let mut v_278: Tstrata_types_Result_b458f903;
v_278 = __f0;
r_279 = v_278;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_279;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
let mut v_280: Tstrata_types_ObjectTypeId;
let mut r_282: Tstrata_types_Result_9f986ba3;
let mut r_316: Tstrata_types_Result_ff7d1914;
v_280 = __f0;
{ let __nm_s = x_140;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac79e080::C0 => {
r_282 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_k36abb231();
}
__nm_Tstd_Option_ac79e080::C1(__f0) => {
let mut v_281: Tstrata_types_Result_9f986ba3;
v_281 = __f0;
r_282 = v_281;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_282;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
let mut v_283: Tstd_Option_28e54c83;
let mut r_285: Tstrata_types_Result_8ab5c1dc;
let mut r_314: Tstrata_types_Result_ff7d1914;
v_283 = __f0;
{ let __nm_s = x_149;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cfd842d4::C0 => {
r_285 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_k76b67f04();
}
__nm_Tstd_Option_cfd842d4::C1(__f0) => {
let mut v_284: Tstrata_types_Result_8ab5c1dc;
v_284 = __f0;
r_285 = v_284;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_285;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8ab5c1dc::C0(__f0) => {
let mut v_286: Tstd_Set_284063f7;
let mut r_288: Tstrata_types_Result_0debdeea;
let mut r_312: Tstrata_types_Result_ff7d1914;
v_286 = __f0;
{ let __nm_s = x_157;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1ddf5762::C0 => {
r_288 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_kb56c3651();
}
__nm_Tstd_Option_1ddf5762::C1(__f0) => {
let mut v_287: Tstrata_types_Result_0debdeea;
v_287 = __f0;
r_288 = v_287;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_288;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0debdeea::C0(__f0) => {
let mut v_289: Arc<Vec<Tstrata_types_OrderKey>>;
let mut r_291: Tstrata_types_Result_cb42b998;
let mut r_310: Tstrata_types_Result_ff7d1914;
v_289 = __f0;
{ let __nm_s = x_165;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_78d0d399::C0 => {
r_291 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_k7978adb4();
}
__nm_Tstd_Option_78d0d399::C1(__f0) => {
let mut v_290: Tstrata_types_Result_cb42b998;
v_290 = __f0;
r_291 = v_290;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_291;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cb42b998::C0(__f0) => {
let mut v_292: Tstd_Option_e029f5cd;
let mut r_294: Tstrata_types_Result_358e0e88;
let mut r_308: Tstrata_types_Result_ff7d1914;
v_292 = __f0;
{ let __nm_s = x_174;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_5f8060c7::C0 => {
r_294 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_kef55a572();
}
__nm_Tstd_Option_5f8060c7::C1(__f0) => {
let mut v_293: Tstrata_types_Result_358e0e88;
v_293 = __f0;
r_294 = v_293;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_294;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_358e0e88::C0(__f0) => {
let mut v_295: Tstd_Option_b7a94a80;
let mut r_297: Tstrata_types_Result_b0cdcc13;
let mut r_306: Tstrata_types_Result_ff7d1914;
v_295 = __f0;
{ let __nm_s = x_183;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_bc173aa9::C0 => {
r_297 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_ka8266938();
}
__nm_Tstd_Option_bc173aa9::C1(__f0) => {
let mut v_296: Tstrata_types_Result_b0cdcc13;
v_296 = __f0;
r_297 = v_296;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_297;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b0cdcc13::C0(__f0) => {
let mut v_298: Tstd_Option_a1c65d1b;
let mut r_300: Tstrata_types_Result_abb4b459;
let mut r_304: Tstrata_types_Result_ff7d1914;
v_298 = __f0;
{ let __nm_s = x_191;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fe50e6d1::C0 => {
r_300 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_kc6835540();
}
__nm_Tstd_Option_fe50e6d1::C1(__f0) => {
let mut v_299: Tstrata_types_Result_abb4b459;
v_299 = __f0;
r_300 = v_299;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_300;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_abb4b459::C0(__f0) => {
let mut v_301: Tstd_Option_1397fb54;
let mut t_302: Tstrata_types_QueryDef;
v_301 = __f0;
t_302 = Tstrata_types_QueryDef { f_0: v_277, f_1: v_280, f_2: v_283, f_3: v_286, f_4: v_289, f_5: v_292, f_6: v_295, f_7: v_298, f_8: v_301 };
r_304 = Tstrata_types_Result_ff7d1914 { v: Arc::new(__nm_Tstrata_types_Result_ff7d1914::C0(t_302)) };
}
__nm_Tstrata_types_Result_abb4b459::C1(__f0) => {
let mut v_303: Arc<String>;
v_303 = __f0;
r_304 = Tstrata_types_Result_ff7d1914 { v: Arc::new(__nm_Tstrata_types_Result_ff7d1914::C1(v_303)) };
}
_ => {
__nm_trap();
}
}
}
r_306 = r_304;
}
__nm_Tstrata_types_Result_b0cdcc13::C1(__f0) => {
let mut v_305: Arc<String>;
v_305 = __f0;
r_306 = Tstrata_types_Result_ff7d1914 { v: Arc::new(__nm_Tstrata_types_Result_ff7d1914::C1(v_305)) };
}
_ => {
__nm_trap();
}
}
}
r_308 = r_306;
}
__nm_Tstrata_types_Result_358e0e88::C1(__f0) => {
let mut v_307: Arc<String>;
v_307 = __f0;
r_308 = Tstrata_types_Result_ff7d1914 { v: Arc::new(__nm_Tstrata_types_Result_ff7d1914::C1(v_307)) };
}
_ => {
__nm_trap();
}
}
}
r_310 = r_308;
}
__nm_Tstrata_types_Result_cb42b998::C1(__f0) => {
let mut v_309: Arc<String>;
v_309 = __f0;
r_310 = Tstrata_types_Result_ff7d1914 { v: Arc::new(__nm_Tstrata_types_Result_ff7d1914::C1(v_309)) };
}
_ => {
__nm_trap();
}
}
}
r_312 = r_310;
}
__nm_Tstrata_types_Result_0debdeea::C1(__f0) => {
let mut v_311: Arc<String>;
v_311 = __f0;
r_312 = Tstrata_types_Result_ff7d1914 { v: Arc::new(__nm_Tstrata_types_Result_ff7d1914::C1(v_311)) };
}
_ => {
__nm_trap();
}
}
}
r_314 = r_312;
}
__nm_Tstrata_types_Result_8ab5c1dc::C1(__f0) => {
let mut v_313: Arc<String>;
v_313 = __f0;
r_314 = Tstrata_types_Result_ff7d1914 { v: Arc::new(__nm_Tstrata_types_Result_ff7d1914::C1(v_313)) };
}
_ => {
__nm_trap();
}
}
}
r_316 = r_314;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
let mut v_315: Arc<String>;
v_315 = __f0;
r_316 = Tstrata_types_Result_ff7d1914 { v: Arc::new(__nm_Tstrata_types_Result_ff7d1914::C1(v_315)) };
}
_ => {
__nm_trap();
}
}
}
r_318 = r_316;
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_317: Arc<String>;
v_317 = __f0;
r_318 = Tstrata_types_Result_ff7d1914 { v: Arc::new(__nm_Tstrata_types_Result_ff7d1914::C1(v_317)) };
}
_ => {
__nm_trap();
}
}
}
r_320 = r_318;
}
__nm_Tstrata_types_Result_1a60211b::C1(__f0) => {
let mut v_319: Arc<String>;
v_319 = __f0;
r_320 = Tstrata_types_Result_ff7d1914 { v: Arc::new(__nm_Tstrata_types_Result_ff7d1914::C1(v_319)) };
}
_ => {
__nm_trap();
}
}
}
r_322 = r_320;
return r_322;
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_o6(mut v_136: Tstrata_types_Json) -> Tstd_Option_ac79e080 {
let mut t_137: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>;
let mut t_138: Tstrata_types_Result_9f986ba3;
let mut r_139: Tstd_Option_ac79e080;
t_137 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_51e0da99 { k_strata_kernel_json_de_types_Expr_5fe5a722(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>) };
t_138 = k_strata_kernel_json_de_option_2f131468_u(t_137, v_136);
r_139 = Tstd_Option_ac79e080 { v: Arc::new(__nm_Tstd_Option_ac79e080::C1(t_138)) };
return r_139;
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_o7(mut v_144: Tstrata_types_Json) -> Tstd_Option_cfd842d4 {
let mut t_145: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_146: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_147: Tstrata_types_Result_8ab5c1dc;
let mut r_148: Tstd_Option_cfd842d4;
t_145 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_146 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_147 = k_strata_kernel_json_de_distinct_set_104bb57d_u(t_145, t_146, v_144);
r_148 = Tstd_Option_cfd842d4 { v: Arc::new(__nm_Tstd_Option_cfd842d4::C1(t_147)) };
return r_148;
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_o8(mut v_153: Tstrata_types_Json) -> Tstd_Option_1ddf5762 {
let mut t_154: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_063e37ad>;
let mut t_155: Tstrata_types_Result_0debdeea;
let mut r_156: Tstd_Option_1ddf5762;
t_154 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_063e37ad { k_strata_kernel_json_de_types_OrderKey_c221357f(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_063e37ad>) };
t_155 = k_strata_kernel_json_de_array_2fea14b7_u(t_154, v_153);
r_156 = Tstd_Option_1ddf5762 { v: Arc::new(__nm_Tstd_Option_1ddf5762::C1(t_155)) };
return r_156;
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_o9(mut v_161: Tstrata_types_Json) -> Tstd_Option_78d0d399 {
let mut t_162: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_248e2173>;
let mut t_163: Tstrata_types_Result_cb42b998;
let mut r_164: Tstd_Option_78d0d399;
t_162 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_248e2173 { k_strata_kernel_json_de_u32_8630af84(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_248e2173>) };
t_163 = k_strata_kernel_json_de_option_8dbdf0f4_u(t_162, v_161);
r_164 = Tstd_Option_78d0d399 { v: Arc::new(__nm_Tstd_Option_78d0d399::C1(t_163)) };
return r_164;
}

pub fn k_strata_kernel_json_de_types_QueryId_d198f5ba(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_1a60211b {
let mut t_0: Tstrata_types_Result_bf59562b;
let mut r_14: Tstrata_types_Result_1a60211b;
t_0 = k_strata_kernel_json_de_str_172dcb3a(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_1: Arc<String>;
let mut t_2: Tstrata_types_Result_1c3ddf09;
let mut r_12: Tstrata_types_Result_1a60211b;
v_1 = __f0;
t_2 = k_strata_kernel_model_QueryId_new_c545d61a(v_1);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1c3ddf09::C0(__f0) => {
let mut v_3: Tstrata_types_QueryId;
v_3 = __f0;
r_12 = Tstrata_types_Result_1a60211b { v: Arc::new(__nm_Tstrata_types_Result_1a60211b::C0(v_3)) };
}
__nm_Tstrata_types_Result_1c3ddf09::C1(__f0) => {
let mut v_4: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
v_4 = __f0;
t_5 = k_strata_kernel_json_de_types_QueryId_d198f5ba_kaea207f7();
t_6 = __nm_cat(t_5, &*{v_4.f_0});
t_7 = k_strata_kernel_json_de_types_QueryId_d198f5ba_ke8e9bc85();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = __nm_cat(t_8, &*{v_4.f_1});
t_10 = k_strata_kernel_json_de_types_QueryId_d198f5ba_k96e539cc();
t_11 = __nm_cat(t_9, &*{t_10});
r_12 = Tstrata_types_Result_1a60211b { v: Arc::new(__nm_Tstrata_types_Result_1a60211b::C1(t_11)) };
}
_ => {
__nm_trap();
}
}
}
r_14 = r_12;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_13: Arc<String>;
v_13 = __f0;
r_14 = Tstrata_types_Result_1a60211b { v: Arc::new(__nm_Tstrata_types_Result_1a60211b::C1(v_13)) };
}
_ => {
__nm_trap();
}
}
}
return r_14;
}

fn k_strata_kernel_json_de_types_QueryId_d198f5ba_k96e539cc__nm_init() -> Arc<String> {
return Arc::new(String::from(" constraint"));
}

pub fn k_strata_kernel_json_de_types_QueryId_d198f5ba_k96e539cc() -> Arc<String> { __nm_konst(4483523310731617100u64, "k_strata_kernel_json_de_types_QueryId_d198f5ba_k96e539cc", k_strata_kernel_json_de_types_QueryId_d198f5ba_k96e539cc__nm_init) }

fn k_strata_kernel_json_de_types_QueryId_d198f5ba_kaea207f7__nm_init() -> Arc<String> {
return Arc::new(String::from("a value of type "));
}

pub fn k_strata_kernel_json_de_types_QueryId_d198f5ba_kaea207f7() -> Arc<String> { __nm_konst(9470423049661386761u64, "k_strata_kernel_json_de_types_QueryId_d198f5ba_kaea207f7", k_strata_kernel_json_de_types_QueryId_d198f5ba_kaea207f7__nm_init) }

fn k_strata_kernel_json_de_types_QueryId_d198f5ba_ke8e9bc85__nm_init() -> Arc<String> {
return Arc::new(String::from(" breaks its "));
}

pub fn k_strata_kernel_json_de_types_QueryId_d198f5ba_ke8e9bc85() -> Arc<String> { __nm_konst(13067262766395283468u64, "k_strata_kernel_json_de_types_QueryId_d198f5ba_ke8e9bc85", k_strata_kernel_json_de_types_QueryId_d198f5ba_ke8e9bc85__nm_init) }

pub fn k_strata_kernel_json_de_types_RowJoin_534dff22(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_052c06a3 {
let mut r_165: Tstrata_types_Result_052c06a3;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_165 = k_strata_kernel_json_de_types_RowJoin_534dff22_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_64: Tstd_Map_3e2222ea;
v_64 = __f0.clone();
r_165 = k_strata_kernel_json_de_types_RowJoin_534dff22_o1(v_64);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_RowJoin_534dff22_kb93d084e();
r_165 = k_strata_kernel_json_de_invalid_d12226d2_u(a0, t_0);
}
}
}
return r_165;
}

fn k_strata_kernel_json_de_types_RowJoin_534dff22_k0add727b__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_RowJoin_534dff22_k0add727b() -> Arc<String> { __nm_konst(12774353508654132890u64, "k_strata_kernel_json_de_types_RowJoin_534dff22_k0add727b", k_strata_kernel_json_de_types_RowJoin_534dff22_k0add727b__nm_init) }

fn k_strata_kernel_json_de_types_RowJoin_534dff22_k28127343__nm_init() -> Arc<String> {
return Arc::new(String::from("aggregate"));
}

pub fn k_strata_kernel_json_de_types_RowJoin_534dff22_k28127343() -> Arc<String> { __nm_konst(231598456287503809u64, "k_strata_kernel_json_de_types_RowJoin_534dff22_k28127343", k_strata_kernel_json_de_types_RowJoin_534dff22_k28127343__nm_init) }

fn k_strata_kernel_json_de_types_RowJoin_534dff22_k3f505d76__nm_init() -> Arc<String> {
return Arc::new(String::from("key"));
}

pub fn k_strata_kernel_json_de_types_RowJoin_534dff22_k3f505d76() -> Arc<String> { __nm_konst(5290154779265070470u64, "k_strata_kernel_json_de_types_RowJoin_534dff22_k3f505d76", k_strata_kernel_json_de_types_RowJoin_534dff22_k3f505d76__nm_init) }

fn k_strata_kernel_json_de_types_RowJoin_534dff22_k412fb9a3__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("invalid length 2, expected struct RowJoin with 4 elements")))) };
}

pub fn k_strata_kernel_json_de_types_RowJoin_534dff22_k412fb9a3() -> Tstrata_types_Result_bf59562b { __nm_konst(16875039844062598184u64, "k_strata_kernel_json_de_types_RowJoin_534dff22_k412fb9a3", k_strata_kernel_json_de_types_RowJoin_534dff22_k412fb9a3__nm_init) }

fn k_strata_kernel_json_de_types_RowJoin_534dff22_k42de77b8__nm_init() -> Tstrata_types_Result_b92b7ad2 {
return Tstrata_types_Result_b92b7ad2 { v: Arc::new(__nm_Tstrata_types_Result_b92b7ad2::C1(Arc::new(String::from("invalid length 1, expected struct RowJoin with 4 elements")))) };
}

pub fn k_strata_kernel_json_de_types_RowJoin_534dff22_k42de77b8() -> Tstrata_types_Result_b92b7ad2 { __nm_konst(6783447910825718250u64, "k_strata_kernel_json_de_types_RowJoin_534dff22_k42de77b8", k_strata_kernel_json_de_types_RowJoin_534dff22_k42de77b8__nm_init) }

fn k_strata_kernel_json_de_types_RowJoin_534dff22_k4bea859c__nm_init() -> Tstrata_types_Result_1a60211b {
return Tstrata_types_Result_1a60211b { v: Arc::new(__nm_Tstrata_types_Result_1a60211b::C1(Arc::new(String::from("missing field `query`")))) };
}

pub fn k_strata_kernel_json_de_types_RowJoin_534dff22_k4bea859c() -> Tstrata_types_Result_1a60211b { __nm_konst(8305907373082697156u64, "k_strata_kernel_json_de_types_RowJoin_534dff22_k4bea859c", k_strata_kernel_json_de_types_RowJoin_534dff22_k4bea859c__nm_init) }

fn k_strata_kernel_json_de_types_RowJoin_534dff22_k514eb28d__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_RowJoin_534dff22_k514eb28d() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(10688371987975205051u64, "k_strata_kernel_json_de_types_RowJoin_534dff22_k514eb28d", k_strata_kernel_json_de_types_RowJoin_534dff22_k514eb28d__nm_init) }

fn k_strata_kernel_json_de_types_RowJoin_534dff22_k53f30834__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_RowJoin_534dff22_k53f30834() -> Arc<String> { __nm_konst(6126852530601406834u64, "k_strata_kernel_json_de_types_RowJoin_534dff22_k53f30834", k_strata_kernel_json_de_types_RowJoin_534dff22_k53f30834__nm_init) }

fn k_strata_kernel_json_de_types_RowJoin_534dff22_k64d60e86__nm_init() -> Tstd_Option_88884a1d {
return Tstd_Option_88884a1d { v: Arc::new(__nm_Tstd_Option_88884a1d::C0) };
}

pub fn k_strata_kernel_json_de_types_RowJoin_534dff22_k64d60e86() -> Tstd_Option_88884a1d { __nm_konst(12746672368967372637u64, "k_strata_kernel_json_de_types_RowJoin_534dff22_k64d60e86", k_strata_kernel_json_de_types_RowJoin_534dff22_k64d60e86__nm_init) }

fn k_strata_kernel_json_de_types_RowJoin_534dff22_k69ccf2f7__nm_init() -> Tstrata_types_Result_1a60211b {
return Tstrata_types_Result_1a60211b { v: Arc::new(__nm_Tstrata_types_Result_1a60211b::C1(Arc::new(String::from("invalid length 0, expected struct RowJoin with 4 elements")))) };
}

pub fn k_strata_kernel_json_de_types_RowJoin_534dff22_k69ccf2f7() -> Tstrata_types_Result_1a60211b { __nm_konst(2463779652790804016u64, "k_strata_kernel_json_de_types_RowJoin_534dff22_k69ccf2f7", k_strata_kernel_json_de_types_RowJoin_534dff22_k69ccf2f7__nm_init) }

fn k_strata_kernel_json_de_types_RowJoin_534dff22_k78827ec2__nm_init() -> Tstd_Option_b1cf306a {
return Tstd_Option_b1cf306a { v: Arc::new(__nm_Tstd_Option_b1cf306a::C0) };
}

pub fn k_strata_kernel_json_de_types_RowJoin_534dff22_k78827ec2() -> Tstd_Option_b1cf306a { __nm_konst(12192163573851138265u64, "k_strata_kernel_json_de_types_RowJoin_534dff22_k78827ec2", k_strata_kernel_json_de_types_RowJoin_534dff22_k78827ec2__nm_init) }

fn k_strata_kernel_json_de_types_RowJoin_534dff22_k8935c275__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `key`")))) };
}

pub fn k_strata_kernel_json_de_types_RowJoin_534dff22_k8935c275() -> Tstrata_types_Result_bf59562b { __nm_konst(631468110522318828u64, "k_strata_kernel_json_de_types_RowJoin_534dff22_k8935c275", k_strata_kernel_json_de_types_RowJoin_534dff22_k8935c275__nm_init) }

fn k_strata_kernel_json_de_types_RowJoin_534dff22_k96aa223c__nm_init() -> Tstd_Option_8d1de041 {
return Tstd_Option_8d1de041 { v: Arc::new(__nm_Tstd_Option_8d1de041::C0) };
}

pub fn k_strata_kernel_json_de_types_RowJoin_534dff22_k96aa223c() -> Tstd_Option_8d1de041 { __nm_konst(10748876440159262455u64, "k_strata_kernel_json_de_types_RowJoin_534dff22_k96aa223c", k_strata_kernel_json_de_types_RowJoin_534dff22_k96aa223c__nm_init) }

fn k_strata_kernel_json_de_types_RowJoin_534dff22_k9aae2a07__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_RowJoin_534dff22_k9aae2a07() -> Tstd_Option_28373926 { __nm_konst(3372452069460583862u64, "k_strata_kernel_json_de_types_RowJoin_534dff22_k9aae2a07", k_strata_kernel_json_de_types_RowJoin_534dff22_k9aae2a07__nm_init) }

fn k_strata_kernel_json_de_types_RowJoin_534dff22_ka18f9c98__nm_init() -> Tstrata_types_Result_8d53c40a {
let mut t_0: Tstd_Option_4754939d;
t_0 = Tstd_Option_4754939d { v: Arc::new(__nm_Tstd_Option_4754939d::C0) };
return Tstrata_types_Result_8d53c40a { v: Arc::new(__nm_Tstrata_types_Result_8d53c40a::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_RowJoin_534dff22_ka18f9c98() -> Tstrata_types_Result_8d53c40a { __nm_konst(9268830498069390401u64, "k_strata_kernel_json_de_types_RowJoin_534dff22_ka18f9c98", k_strata_kernel_json_de_types_RowJoin_534dff22_ka18f9c98__nm_init) }

fn k_strata_kernel_json_de_types_RowJoin_534dff22_kaf4d02a8__nm_init() -> Arc<String> {
return Arc::new(String::from("query"));
}

pub fn k_strata_kernel_json_de_types_RowJoin_534dff22_kaf4d02a8() -> Arc<String> { __nm_konst(14665441881864874107u64, "k_strata_kernel_json_de_types_RowJoin_534dff22_kaf4d02a8", k_strata_kernel_json_de_types_RowJoin_534dff22_kaf4d02a8__nm_init) }

fn k_strata_kernel_json_de_types_RowJoin_534dff22_kb93d084e__nm_init() -> Arc<String> {
return Arc::new(String::from("struct RowJoin"));
}

pub fn k_strata_kernel_json_de_types_RowJoin_534dff22_kb93d084e() -> Arc<String> { __nm_konst(6517447705620008590u64, "k_strata_kernel_json_de_types_RowJoin_534dff22_kb93d084e", k_strata_kernel_json_de_types_RowJoin_534dff22_kb93d084e__nm_init) }

fn k_strata_kernel_json_de_types_RowJoin_534dff22_kc155d21f__nm_init() -> Arc<String> {
return Arc::new(String::from("args"));
}

pub fn k_strata_kernel_json_de_types_RowJoin_534dff22_kc155d21f() -> Arc<String> { __nm_konst(13327057978308705458u64, "k_strata_kernel_json_de_types_RowJoin_534dff22_kc155d21f", k_strata_kernel_json_de_types_RowJoin_534dff22_kc155d21f__nm_init) }

fn k_strata_kernel_json_de_types_RowJoin_534dff22_kd4fdb0fe__nm_init() -> Tstrata_types_Result_b92b7ad2 {
return Tstrata_types_Result_b92b7ad2 { v: Arc::new(__nm_Tstrata_types_Result_b92b7ad2::C1(Arc::new(String::from("missing field `aggregate`")))) };
}

pub fn k_strata_kernel_json_de_types_RowJoin_534dff22_kd4fdb0fe() -> Tstrata_types_Result_b92b7ad2 { __nm_konst(16314677305525615472u64, "k_strata_kernel_json_de_types_RowJoin_534dff22_kd4fdb0fe", k_strata_kernel_json_de_types_RowJoin_534dff22_kd4fdb0fe__nm_init) }

fn k_strata_kernel_json_de_types_RowJoin_534dff22_kef2d0f86__nm_init() -> Tstd_Option_f2e77094 {
return Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C0) };
}

pub fn k_strata_kernel_json_de_types_RowJoin_534dff22_kef2d0f86() -> Tstd_Option_f2e77094 { __nm_konst(4532870412816868967u64, "k_strata_kernel_json_de_types_RowJoin_534dff22_kef2d0f86", k_strata_kernel_json_de_types_RowJoin_534dff22_kef2d0f86__nm_init) }

pub fn k_strata_kernel_json_de_types_RowJoin_534dff22_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_052c06a3 {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_1a60211b;
let mut x_15: Tstrata_types_Result_1a60211b;
let mut r_63: Tstrata_types_Result_052c06a3;
let mut r_165: Tstrata_types_Result_052c06a3;
x_8 = __nm_bofu((((v_7.len() as u64)) as u128));
t_9 = Big::S(0i64);
t_10 = __nm_blt(t_9, x_8.clone());
if (t_10) != 0 {
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: Tstrata_types_Json;
t_11 = Big::S(0i64);
t_12 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_11.clone(), Big::S(0i64))) | (__nm_ble(t_12, t_11.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.RowJoin", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_types_QueryId_d198f5ba(t_13);
} else {
r_14 = k_strata_kernel_json_de_types_RowJoin_534dff22_k69ccf2f7();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1a60211b::C0(__f0) => {
let mut v_16: Tstrata_types_QueryId;
let mut t_17: Big;
let mut t_18: u8;
let mut r_22: Tstrata_types_Result_b92b7ad2;
let mut x_23: Tstrata_types_Result_b92b7ad2;
let mut r_61: Tstrata_types_Result_052c06a3;
v_16 = __f0;
t_17 = Big::S(1i64);
t_18 = __nm_blt(t_17, x_8.clone());
if (t_18) != 0 {
let mut t_19: Big;
let mut t_20: Big;
let mut t_21: Tstrata_types_Json;
t_19 = Big::S(1i64);
t_20 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_19.clone(), Big::S(0i64))) | (__nm_ble(t_20, t_19.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.RowJoin", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_21 = v_7[__nm_ix(((__nm_btos(t_19)) as u64))].clone();
r_22 = k_strata_kernel_json_de_types_AggregateId_8cc95ee0(t_21);
} else {
r_22 = k_strata_kernel_json_de_types_RowJoin_534dff22_k42de77b8();
}
x_23 = r_22;
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b92b7ad2::C0(__f0) => {
let mut v_24: Tstrata_types_AggregateId;
let mut t_25: Big;
let mut t_26: u8;
let mut r_30: Tstrata_types_Result_bf59562b;
let mut x_31: Tstrata_types_Result_bf59562b;
let mut r_59: Tstrata_types_Result_052c06a3;
v_24 = __f0;
t_25 = Big::S(2i64);
t_26 = __nm_blt(t_25, x_8.clone());
if (t_26) != 0 {
let mut t_27: Big;
let mut t_28: Big;
let mut t_29: Tstrata_types_Json;
t_27 = Big::S(2i64);
t_28 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_27.clone(), Big::S(0i64))) | (__nm_ble(t_28, t_27.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.RowJoin", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_29 = v_7[__nm_ix(((__nm_btos(t_27)) as u64))].clone();
r_30 = k_strata_kernel_json_de_str_172dcb3a(t_29);
} else {
r_30 = k_strata_kernel_json_de_types_RowJoin_534dff22_k412fb9a3();
}
x_31 = r_30;
{ let __nm_s = x_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_32: Arc<String>;
let mut t_33: Big;
let mut t_34: u8;
let mut r_44: Tstrata_types_Result_8d53c40a;
let mut x_45: Tstrata_types_Result_8d53c40a;
let mut r_57: Tstrata_types_Result_052c06a3;
v_32 = __f0;
t_33 = Big::S(3i64);
t_34 = __nm_blt(t_33, x_8.clone());
if (t_34) != 0 {
let mut t_35: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_36: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ac914ddd>>>;
let mut t_37: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>;
let mut t_38: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ac914ddd>>;
let mut t_39: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>;
let mut t_40: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ac914ddd>;
let mut t_41: Big;
let mut t_42: Big;
let mut t_43: Tstrata_types_Json;
t_35 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_36 = k_strata_kernel_json_de_map_124e1bcc(t_35);
t_37 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_key_str_3c875d3e(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) };
t_38 = (&*(t_36))(t_37);
t_39 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_f510002f { k_strata_kernel_json_de_types_ArgSource_05524e0e(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>) };
t_40 = (&*(t_38))(t_39);
t_41 = Big::S(3i64);
t_42 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_41.clone(), Big::S(0i64))) | (__nm_ble(t_42, t_41.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.RowJoin", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_43 = {v_7}[__nm_ix(((__nm_btos(t_41)) as u64))].clone();
r_44 = k_strata_kernel_json_de_option_63a9f378_u(t_40, t_43);
} else {
r_44 = k_strata_kernel_json_de_types_RowJoin_534dff22_ka18f9c98();
}
x_45 = r_44;
{ let __nm_s = x_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8d53c40a::C0(__f0) => {
let mut v_46: Tstd_Option_4754939d;
let mut t_47: Big;
let mut t_48: u8;
let mut r_55: Tstrata_types_Result_052c06a3;
v_46 = __f0;
t_47 = Big::S(4i64);
t_48 = __nm_blt(t_47, x_8.clone());
if (t_48) != 0 {
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
let mut t_53: Arc<String>;
t_49 = k_strata_kernel_json_de_types_RowJoin_534dff22_k53f30834();
t_50 = __nm_bdec(x_8);
t_51 = __nm_cat(t_49, &*{t_50});
t_52 = k_strata_kernel_json_de_types_RowJoin_534dff22_k0add727b();
t_53 = __nm_cat(t_51, &*{t_52});
r_55 = Tstrata_types_Result_052c06a3 { v: Arc::new(__nm_Tstrata_types_Result_052c06a3::C1(t_53)) };
} else {
let mut t_54: Tstrata_types_RowJoin;
t_54 = Tstrata_types_RowJoin { f_0: v_16, f_1: v_24, f_2: v_32, f_3: v_46 };
r_55 = Tstrata_types_Result_052c06a3 { v: Arc::new(__nm_Tstrata_types_Result_052c06a3::C0(t_54)) };
}
r_57 = r_55;
}
__nm_Tstrata_types_Result_8d53c40a::C1(__f0) => {
let mut v_56: Arc<String>;
v_56 = __f0;
r_57 = Tstrata_types_Result_052c06a3 { v: Arc::new(__nm_Tstrata_types_Result_052c06a3::C1(v_56)) };
}
_ => {
__nm_trap();
}
}
}
r_59 = r_57;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_58: Arc<String>;
v_58 = __f0;
r_59 = Tstrata_types_Result_052c06a3 { v: Arc::new(__nm_Tstrata_types_Result_052c06a3::C1(v_58)) };
}
_ => {
__nm_trap();
}
}
}
r_61 = r_59;
}
__nm_Tstrata_types_Result_b92b7ad2::C1(__f0) => {
let mut v_60: Arc<String>;
v_60 = __f0;
r_61 = Tstrata_types_Result_052c06a3 { v: Arc::new(__nm_Tstrata_types_Result_052c06a3::C1(v_60)) };
}
_ => {
__nm_trap();
}
}
}
r_63 = r_61;
}
__nm_Tstrata_types_Result_1a60211b::C1(__f0) => {
let mut v_62: Arc<String>;
v_62 = __f0;
r_63 = Tstrata_types_Result_052c06a3 { v: Arc::new(__nm_Tstrata_types_Result_052c06a3::C1(v_62)) };
}
_ => {
__nm_trap();
}
}
}
r_165 = r_63;
return r_165;
}

pub fn k_strata_kernel_json_de_types_RowJoin_534dff22_o1(mut v_64: Tstd_Map_3e2222ea) -> Tstrata_types_Result_052c06a3 {
let mut t_65: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_66: Arc<String>;
let mut t_67: Tstd_Option_3ee93bd4;
let mut r_70: Tstd_Option_88884a1d;
let mut x_71: Tstd_Option_88884a1d;
let mut t_72: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_73: Arc<String>;
let mut t_74: Tstd_Option_3ee93bd4;
let mut r_77: Tstd_Option_b1cf306a;
let mut x_78: Tstd_Option_b1cf306a;
let mut t_79: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_80: Arc<String>;
let mut t_81: Tstd_Option_3ee93bd4;
let mut r_84: Tstd_Option_f2e77094;
let mut x_85: Tstd_Option_f2e77094;
let mut t_86: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_87: Arc<String>;
let mut t_88: Tstd_Option_3ee93bd4;
let mut r_97: Tstd_Option_8d1de041;
let mut x_98: Tstd_Option_8d1de041;
let mut x_99: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_106: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_107: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_114: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_115: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_122: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_123: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_130: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_131: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_132: Tstd_Option_28373926;
let mut t_133: Tstd_Option_28373926;
let mut t_135: u64;
let mut t_136: u64;
let mut r_164: Tstrata_types_Result_052c06a3;
let mut r_165: Tstrata_types_Result_052c06a3;
t_65 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_66 = k_strata_kernel_json_de_types_RowJoin_534dff22_kaf4d02a8();
t_67 = k_std_map_get_a108ffd7_u(t_65, v_64.clone(), t_66);
{ let __nm_s = t_67;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_70 = k_strata_kernel_json_de_types_RowJoin_534dff22_k64d60e86();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_68: Tstrata_types_Json;
let mut t_69: Tstrata_types_Result_1a60211b;
v_68 = __f0;
t_69 = k_strata_kernel_json_de_types_QueryId_d198f5ba(v_68);
r_70 = Tstd_Option_88884a1d { v: Arc::new(__nm_Tstd_Option_88884a1d::C1(t_69)) };
}
_ => {
__nm_trap();
}
}
}
x_71 = r_70;
t_72 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_73 = k_strata_kernel_json_de_types_RowJoin_534dff22_k28127343();
t_74 = k_std_map_get_a108ffd7_u(t_72, v_64.clone(), t_73);
{ let __nm_s = t_74;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_77 = k_strata_kernel_json_de_types_RowJoin_534dff22_k78827ec2();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_75: Tstrata_types_Json;
let mut t_76: Tstrata_types_Result_b92b7ad2;
v_75 = __f0;
t_76 = k_strata_kernel_json_de_types_AggregateId_8cc95ee0(v_75);
r_77 = Tstd_Option_b1cf306a { v: Arc::new(__nm_Tstd_Option_b1cf306a::C1(t_76)) };
}
_ => {
__nm_trap();
}
}
}
x_78 = r_77;
t_79 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_80 = k_strata_kernel_json_de_types_RowJoin_534dff22_k3f505d76();
t_81 = k_std_map_get_a108ffd7_u(t_79, v_64.clone(), t_80);
{ let __nm_s = t_81;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_84 = k_strata_kernel_json_de_types_RowJoin_534dff22_kef2d0f86();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_82: Tstrata_types_Json;
let mut t_83: Tstrata_types_Result_bf59562b;
v_82 = __f0;
t_83 = k_strata_kernel_json_de_str_172dcb3a(v_82);
r_84 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_83)) };
}
_ => {
__nm_trap();
}
}
}
x_85 = r_84;
t_86 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_87 = k_strata_kernel_json_de_types_RowJoin_534dff22_kc155d21f();
t_88 = k_std_map_get_a108ffd7_u(t_86, v_64, t_87);
{ let __nm_s = t_88;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_97 = k_strata_kernel_json_de_types_RowJoin_534dff22_k96aa223c();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_89: Tstrata_types_Json;
let mut t_90: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_91: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ac914ddd>>>;
let mut t_92: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>;
let mut t_93: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ac914ddd>>;
let mut t_94: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>;
let mut t_95: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ac914ddd>;
let mut t_96: Tstrata_types_Result_8d53c40a;
v_89 = __f0;
t_90 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_91 = k_strata_kernel_json_de_map_124e1bcc(t_90);
t_92 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_key_str_3c875d3e(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) };
t_93 = (&*(t_91))(t_92);
t_94 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_f510002f { k_strata_kernel_json_de_types_ArgSource_05524e0e(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>) };
t_95 = (&*(t_93))(t_94);
t_96 = k_strata_kernel_json_de_option_63a9f378_u(t_95, v_89);
r_97 = Tstd_Option_8d1de041 { v: Arc::new(__nm_Tstd_Option_8d1de041::C1(t_96)) };
}
_ => {
__nm_trap();
}
}
}
x_98 = r_97;
x_99 = k_strata_kernel_json_de_types_RowJoin_534dff22_k514eb28d();
{ let __nm_s = x_71.clone();
match &*__nm_s.v {
__nm_Tstd_Option_88884a1d::C0 => {
r_106 = x_99;
}
__nm_Tstd_Option_88884a1d::C1(__f0) => {
let mut v_100: Tstrata_types_Result_1a60211b;
let mut r_105: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_100 = __f0.clone();
{ let __nm_s = v_100;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1a60211b::C0(__f0) => {
r_105 = x_99;
}
__nm_Tstrata_types_Result_1a60211b::C1(__f0) => {
let mut v_102: Arc<String>;
let mut t_103: Arc<String>;
let mut t_104: Tstd_Tuple2_c93ae201;
v_102 = __f0;
t_103 = k_strata_kernel_json_de_types_RowJoin_534dff22_kaf4d02a8();
t_104 = Tstd_Tuple2_c93ae201 { f_0: t_103, f_1: v_102 };
r_105 = { let mut __t = x_99; let __v = t_104; __nm_push("strata.kernel.json.de.types.RowJoin", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_106 = r_105;
}
_ => {
__nm_trap();
}
}
}
x_107 = r_106;
{ let __nm_s = x_78.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b1cf306a::C0 => {
r_114 = x_107;
}
__nm_Tstd_Option_b1cf306a::C1(__f0) => {
let mut v_108: Tstrata_types_Result_b92b7ad2;
let mut r_113: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_108 = __f0.clone();
{ let __nm_s = v_108;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b92b7ad2::C0(__f0) => {
r_113 = x_107;
}
__nm_Tstrata_types_Result_b92b7ad2::C1(__f0) => {
let mut v_110: Arc<String>;
let mut t_111: Arc<String>;
let mut t_112: Tstd_Tuple2_c93ae201;
v_110 = __f0;
t_111 = k_strata_kernel_json_de_types_RowJoin_534dff22_k28127343();
t_112 = Tstd_Tuple2_c93ae201 { f_0: t_111, f_1: v_110 };
r_113 = { let mut __t = x_107; let __v = t_112; __nm_push("strata.kernel.json.de.types.RowJoin", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_114 = r_113;
}
_ => {
__nm_trap();
}
}
}
x_115 = r_114;
{ let __nm_s = x_85.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_122 = x_115;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_116: Tstrata_types_Result_bf59562b;
let mut r_121: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_116 = __f0.clone();
{ let __nm_s = v_116;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_121 = x_115;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_118: Arc<String>;
let mut t_119: Arc<String>;
let mut t_120: Tstd_Tuple2_c93ae201;
v_118 = __f0;
t_119 = k_strata_kernel_json_de_types_RowJoin_534dff22_k3f505d76();
t_120 = Tstd_Tuple2_c93ae201 { f_0: t_119, f_1: v_118 };
r_121 = { let mut __t = x_115; let __v = t_120; __nm_push("strata.kernel.json.de.types.RowJoin", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_122 = r_121;
}
_ => {
__nm_trap();
}
}
}
x_123 = r_122;
{ let __nm_s = x_98.clone();
match &*__nm_s.v {
__nm_Tstd_Option_8d1de041::C0 => {
r_130 = x_123;
}
__nm_Tstd_Option_8d1de041::C1(__f0) => {
let mut v_124: Tstrata_types_Result_8d53c40a;
let mut r_129: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_124 = __f0.clone();
{ let __nm_s = v_124;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8d53c40a::C0(__f0) => {
r_129 = x_123;
}
__nm_Tstrata_types_Result_8d53c40a::C1(__f0) => {
let mut v_126: Arc<String>;
let mut t_127: Arc<String>;
let mut t_128: Tstd_Tuple2_c93ae201;
v_126 = __f0;
t_127 = k_strata_kernel_json_de_types_RowJoin_534dff22_kc155d21f();
t_128 = Tstd_Tuple2_c93ae201 { f_0: t_127, f_1: v_126 };
r_129 = { let mut __t = x_123; let __v = t_128; __nm_push("strata.kernel.json.de.types.RowJoin", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_130 = r_129;
}
_ => {
__nm_trap();
}
}
}
x_131 = r_130;
t_132 = k_strata_kernel_json_de_types_RowJoin_534dff22_k9aae2a07();
t_133 = t_132;
t_135 = 0u64;
t_136 = (x_131.len() as u64);
'l_L_137: loop {
__nm_tick("strata.kernel.json.de.types.RowJoin");
let mut t_134: Tstd_Tuple2_c93ae201;
let mut r_141: Tstd_Option_28373926;
if ((((t_135) >= (t_136)) as u8)) != 0 {
break 'l_L_137;
} else {
}
t_134 = x_131[__nm_ix(t_135)].clone();
{ let __nm_s = t_133.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_141 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_134)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_138: Tstd_Tuple2_c93ae201;
let mut t_139: u8;
let mut r_140: Tstd_Option_28373926;
v_138 = __f0.clone();
t_139 = __nm_slt(&*{t_134.f_0.clone()}, &*{v_138.f_0});
if (t_139) != 0 {
r_140 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_134)) };
} else {
r_140 = t_133;
}
r_141 = r_140;
}
_ => {
__nm_trap();
}
}
}
t_133 = r_141;
t_135 = (t_135).wrapping_add(1u64);
}
{ let __nm_s = t_133;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
r_164 = k_strata_kernel_json_de_types_RowJoin_534dff22_o2(x_71, x_78, x_85, x_98);
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_163: Tstd_Tuple2_c93ae201;
v_163 = __f0;
r_164 = Tstrata_types_Result_052c06a3 { v: Arc::new(__nm_Tstrata_types_Result_052c06a3::C1(v_163.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_165 = r_164;
return r_165;
}

pub fn k_strata_kernel_json_de_types_RowJoin_534dff22_o2(mut x_71: Tstd_Option_88884a1d, mut x_78: Tstd_Option_b1cf306a, mut x_85: Tstd_Option_f2e77094, mut x_98: Tstd_Option_8d1de041) -> Tstrata_types_Result_052c06a3 {
let mut r_143: Tstrata_types_Result_1a60211b;
let mut r_162: Tstrata_types_Result_052c06a3;
let mut r_164: Tstrata_types_Result_052c06a3;
{ let __nm_s = x_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_88884a1d::C0 => {
r_143 = k_strata_kernel_json_de_types_RowJoin_534dff22_k4bea859c();
}
__nm_Tstd_Option_88884a1d::C1(__f0) => {
let mut v_142: Tstrata_types_Result_1a60211b;
v_142 = __f0;
r_143 = v_142;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_143;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1a60211b::C0(__f0) => {
let mut v_144: Tstrata_types_QueryId;
let mut r_146: Tstrata_types_Result_b92b7ad2;
let mut r_160: Tstrata_types_Result_052c06a3;
v_144 = __f0;
{ let __nm_s = x_78;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b1cf306a::C0 => {
r_146 = k_strata_kernel_json_de_types_RowJoin_534dff22_kd4fdb0fe();
}
__nm_Tstd_Option_b1cf306a::C1(__f0) => {
let mut v_145: Tstrata_types_Result_b92b7ad2;
v_145 = __f0;
r_146 = v_145;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_146;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b92b7ad2::C0(__f0) => {
let mut v_147: Tstrata_types_AggregateId;
let mut r_149: Tstrata_types_Result_bf59562b;
let mut r_158: Tstrata_types_Result_052c06a3;
v_147 = __f0;
{ let __nm_s = x_85;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_149 = k_strata_kernel_json_de_types_RowJoin_534dff22_k8935c275();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_148: Tstrata_types_Result_bf59562b;
v_148 = __f0;
r_149 = v_148;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_149;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_150: Arc<String>;
let mut r_152: Tstrata_types_Result_8d53c40a;
let mut r_156: Tstrata_types_Result_052c06a3;
v_150 = __f0;
{ let __nm_s = x_98;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8d1de041::C0 => {
r_152 = k_strata_kernel_json_de_types_RowJoin_534dff22_ka18f9c98();
}
__nm_Tstd_Option_8d1de041::C1(__f0) => {
let mut v_151: Tstrata_types_Result_8d53c40a;
v_151 = __f0;
r_152 = v_151;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_152;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8d53c40a::C0(__f0) => {
let mut v_153: Tstd_Option_4754939d;
let mut t_154: Tstrata_types_RowJoin;
v_153 = __f0;
t_154 = Tstrata_types_RowJoin { f_0: v_144, f_1: v_147, f_2: v_150, f_3: v_153 };
r_156 = Tstrata_types_Result_052c06a3 { v: Arc::new(__nm_Tstrata_types_Result_052c06a3::C0(t_154)) };
}
__nm_Tstrata_types_Result_8d53c40a::C1(__f0) => {
let mut v_155: Arc<String>;
v_155 = __f0;
r_156 = Tstrata_types_Result_052c06a3 { v: Arc::new(__nm_Tstrata_types_Result_052c06a3::C1(v_155)) };
}
_ => {
__nm_trap();
}
}
}
r_158 = r_156;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_157: Arc<String>;
v_157 = __f0;
r_158 = Tstrata_types_Result_052c06a3 { v: Arc::new(__nm_Tstrata_types_Result_052c06a3::C1(v_157)) };
}
_ => {
__nm_trap();
}
}
}
r_160 = r_158;
}
__nm_Tstrata_types_Result_b92b7ad2::C1(__f0) => {
let mut v_159: Arc<String>;
v_159 = __f0;
r_160 = Tstrata_types_Result_052c06a3 { v: Arc::new(__nm_Tstrata_types_Result_052c06a3::C1(v_159)) };
}
_ => {
__nm_trap();
}
}
}
r_162 = r_160;
}
__nm_Tstrata_types_Result_1a60211b::C1(__f0) => {
let mut v_161: Arc<String>;
v_161 = __f0;
r_162 = Tstrata_types_Result_052c06a3 { v: Arc::new(__nm_Tstrata_types_Result_052c06a3::C1(v_161)) };
}
_ => {
__nm_trap();
}
}
}
r_164 = r_162;
return r_164;
}

pub fn k_strata_kernel_json_de_types_RowMark_0193f7c0(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_81c9a660 {
let mut r_165: Tstrata_types_Result_81c9a660;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_165 = k_strata_kernel_json_de_types_RowMark_0193f7c0_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_64: Tstd_Map_3e2222ea;
v_64 = __f0.clone();
r_165 = k_strata_kernel_json_de_types_RowMark_0193f7c0_o1(v_64);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_RowMark_0193f7c0_kcb83f963();
r_165 = k_strata_kernel_json_de_invalid_9761614c_u(a0, t_0);
}
}
}
return r_165;
}

fn k_strata_kernel_json_de_types_RowMark_0193f7c0_k0efa7591__nm_init() -> Tstd_Option_88884a1d {
return Tstd_Option_88884a1d { v: Arc::new(__nm_Tstd_Option_88884a1d::C0) };
}

pub fn k_strata_kernel_json_de_types_RowMark_0193f7c0_k0efa7591() -> Tstd_Option_88884a1d { __nm_konst(18421287248193307322u64, "k_strata_kernel_json_de_types_RowMark_0193f7c0_k0efa7591", k_strata_kernel_json_de_types_RowMark_0193f7c0_k0efa7591__nm_init) }

fn k_strata_kernel_json_de_types_RowMark_0193f7c0_k1910ebe3__nm_init() -> Tstd_Option_8d1de041 {
return Tstd_Option_8d1de041 { v: Arc::new(__nm_Tstd_Option_8d1de041::C0) };
}

pub fn k_strata_kernel_json_de_types_RowMark_0193f7c0_k1910ebe3() -> Tstd_Option_8d1de041 { __nm_konst(17128156560965829710u64, "k_strata_kernel_json_de_types_RowMark_0193f7c0_k1910ebe3", k_strata_kernel_json_de_types_RowMark_0193f7c0_k1910ebe3__nm_init) }

fn k_strata_kernel_json_de_types_RowMark_0193f7c0_k25312fac__nm_init() -> Tstrata_types_Result_b92b7ad2 {
return Tstrata_types_Result_b92b7ad2 { v: Arc::new(__nm_Tstrata_types_Result_b92b7ad2::C1(Arc::new(String::from("missing field `aggregate`")))) };
}

pub fn k_strata_kernel_json_de_types_RowMark_0193f7c0_k25312fac() -> Tstrata_types_Result_b92b7ad2 { __nm_konst(13306774603317016294u64, "k_strata_kernel_json_de_types_RowMark_0193f7c0_k25312fac", k_strata_kernel_json_de_types_RowMark_0193f7c0_k25312fac__nm_init) }

fn k_strata_kernel_json_de_types_RowMark_0193f7c0_k47855407__nm_init() -> Tstd_Option_b1cf306a {
return Tstd_Option_b1cf306a { v: Arc::new(__nm_Tstd_Option_b1cf306a::C0) };
}

pub fn k_strata_kernel_json_de_types_RowMark_0193f7c0_k47855407() -> Tstd_Option_b1cf306a { __nm_konst(12003270976815231217u64, "k_strata_kernel_json_de_types_RowMark_0193f7c0_k47855407", k_strata_kernel_json_de_types_RowMark_0193f7c0_k47855407__nm_init) }

fn k_strata_kernel_json_de_types_RowMark_0193f7c0_k479de7a5__nm_init() -> Arc<String> {
return Arc::new(String::from("args"));
}

pub fn k_strata_kernel_json_de_types_RowMark_0193f7c0_k479de7a5() -> Arc<String> { __nm_konst(1112392762152877560u64, "k_strata_kernel_json_de_types_RowMark_0193f7c0_k479de7a5", k_strata_kernel_json_de_types_RowMark_0193f7c0_k479de7a5__nm_init) }

fn k_strata_kernel_json_de_types_RowMark_0193f7c0_k5f62d66c__nm_init() -> Tstrata_types_Result_8d53c40a {
let mut t_0: Tstd_Option_4754939d;
t_0 = Tstd_Option_4754939d { v: Arc::new(__nm_Tstd_Option_4754939d::C0) };
return Tstrata_types_Result_8d53c40a { v: Arc::new(__nm_Tstrata_types_Result_8d53c40a::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_RowMark_0193f7c0_k5f62d66c() -> Tstrata_types_Result_8d53c40a { __nm_konst(967941908359929153u64, "k_strata_kernel_json_de_types_RowMark_0193f7c0_k5f62d66c", k_strata_kernel_json_de_types_RowMark_0193f7c0_k5f62d66c__nm_init) }

fn k_strata_kernel_json_de_types_RowMark_0193f7c0_k731c02de__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_RowMark_0193f7c0_k731c02de() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(6864541116018958845u64, "k_strata_kernel_json_de_types_RowMark_0193f7c0_k731c02de", k_strata_kernel_json_de_types_RowMark_0193f7c0_k731c02de__nm_init) }

fn k_strata_kernel_json_de_types_RowMark_0193f7c0_k736f9186__nm_init() -> Tstrata_types_Result_b92b7ad2 {
return Tstrata_types_Result_b92b7ad2 { v: Arc::new(__nm_Tstrata_types_Result_b92b7ad2::C1(Arc::new(String::from("invalid length 1, expected struct RowMark with 4 elements")))) };
}

pub fn k_strata_kernel_json_de_types_RowMark_0193f7c0_k736f9186() -> Tstrata_types_Result_b92b7ad2 { __nm_konst(13224429685702553377u64, "k_strata_kernel_json_de_types_RowMark_0193f7c0_k736f9186", k_strata_kernel_json_de_types_RowMark_0193f7c0_k736f9186__nm_init) }

fn k_strata_kernel_json_de_types_RowMark_0193f7c0_k929b3c67__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("invalid length 2, expected struct RowMark with 4 elements")))) };
}

pub fn k_strata_kernel_json_de_types_RowMark_0193f7c0_k929b3c67() -> Tstrata_types_Result_bf59562b { __nm_konst(5982540383294196577u64, "k_strata_kernel_json_de_types_RowMark_0193f7c0_k929b3c67", k_strata_kernel_json_de_types_RowMark_0193f7c0_k929b3c67__nm_init) }

fn k_strata_kernel_json_de_types_RowMark_0193f7c0_ka46c8cd8__nm_init() -> Tstrata_types_Result_1a60211b {
return Tstrata_types_Result_1a60211b { v: Arc::new(__nm_Tstrata_types_Result_1a60211b::C1(Arc::new(String::from("invalid length 0, expected struct RowMark with 4 elements")))) };
}

pub fn k_strata_kernel_json_de_types_RowMark_0193f7c0_ka46c8cd8() -> Tstrata_types_Result_1a60211b { __nm_konst(16386996191861745670u64, "k_strata_kernel_json_de_types_RowMark_0193f7c0_ka46c8cd8", k_strata_kernel_json_de_types_RowMark_0193f7c0_ka46c8cd8__nm_init) }

fn k_strata_kernel_json_de_types_RowMark_0193f7c0_kbc3a6c72__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_RowMark_0193f7c0_kbc3a6c72() -> Arc<String> { __nm_konst(5425238594644138203u64, "k_strata_kernel_json_de_types_RowMark_0193f7c0_kbc3a6c72", k_strata_kernel_json_de_types_RowMark_0193f7c0_kbc3a6c72__nm_init) }

fn k_strata_kernel_json_de_types_RowMark_0193f7c0_kcb83f963__nm_init() -> Arc<String> {
return Arc::new(String::from("struct RowMark"));
}

pub fn k_strata_kernel_json_de_types_RowMark_0193f7c0_kcb83f963() -> Arc<String> { __nm_konst(6038595101470701190u64, "k_strata_kernel_json_de_types_RowMark_0193f7c0_kcb83f963", k_strata_kernel_json_de_types_RowMark_0193f7c0_kcb83f963__nm_init) }

fn k_strata_kernel_json_de_types_RowMark_0193f7c0_kd79214ca__nm_init() -> Arc<String> {
return Arc::new(String::from("key"));
}

pub fn k_strata_kernel_json_de_types_RowMark_0193f7c0_kd79214ca() -> Arc<String> { __nm_konst(2574288984823991944u64, "k_strata_kernel_json_de_types_RowMark_0193f7c0_kd79214ca", k_strata_kernel_json_de_types_RowMark_0193f7c0_kd79214ca__nm_init) }

fn k_strata_kernel_json_de_types_RowMark_0193f7c0_kdad11c1d__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_RowMark_0193f7c0_kdad11c1d() -> Arc<String> { __nm_konst(5630491950367542277u64, "k_strata_kernel_json_de_types_RowMark_0193f7c0_kdad11c1d", k_strata_kernel_json_de_types_RowMark_0193f7c0_kdad11c1d__nm_init) }

fn k_strata_kernel_json_de_types_RowMark_0193f7c0_kdc664b01__nm_init() -> Arc<String> {
return Arc::new(String::from("query"));
}

pub fn k_strata_kernel_json_de_types_RowMark_0193f7c0_kdc664b01() -> Arc<String> { __nm_konst(3610251009184080106u64, "k_strata_kernel_json_de_types_RowMark_0193f7c0_kdc664b01", k_strata_kernel_json_de_types_RowMark_0193f7c0_kdc664b01__nm_init) }

fn k_strata_kernel_json_de_types_RowMark_0193f7c0_kdfa9b993__nm_init() -> Arc<String> {
return Arc::new(String::from("aggregate"));
}

pub fn k_strata_kernel_json_de_types_RowMark_0193f7c0_kdfa9b993() -> Arc<String> { __nm_konst(8744782873406623244u64, "k_strata_kernel_json_de_types_RowMark_0193f7c0_kdfa9b993", k_strata_kernel_json_de_types_RowMark_0193f7c0_kdfa9b993__nm_init) }

fn k_strata_kernel_json_de_types_RowMark_0193f7c0_ke2fcae39__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_RowMark_0193f7c0_ke2fcae39() -> Tstd_Option_28373926 { __nm_konst(12699354328450745109u64, "k_strata_kernel_json_de_types_RowMark_0193f7c0_ke2fcae39", k_strata_kernel_json_de_types_RowMark_0193f7c0_ke2fcae39__nm_init) }

fn k_strata_kernel_json_de_types_RowMark_0193f7c0_kedb3a53b__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `key`")))) };
}

pub fn k_strata_kernel_json_de_types_RowMark_0193f7c0_kedb3a53b() -> Tstrata_types_Result_bf59562b { __nm_konst(9446473485164128817u64, "k_strata_kernel_json_de_types_RowMark_0193f7c0_kedb3a53b", k_strata_kernel_json_de_types_RowMark_0193f7c0_kedb3a53b__nm_init) }

fn k_strata_kernel_json_de_types_RowMark_0193f7c0_kf3c84aef__nm_init() -> Tstd_Option_f2e77094 {
return Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C0) };
}

pub fn k_strata_kernel_json_de_types_RowMark_0193f7c0_kf3c84aef() -> Tstd_Option_f2e77094 { __nm_konst(9585446740429496510u64, "k_strata_kernel_json_de_types_RowMark_0193f7c0_kf3c84aef", k_strata_kernel_json_de_types_RowMark_0193f7c0_kf3c84aef__nm_init) }

fn k_strata_kernel_json_de_types_RowMark_0193f7c0_kfbc5bac5__nm_init() -> Tstrata_types_Result_1a60211b {
return Tstrata_types_Result_1a60211b { v: Arc::new(__nm_Tstrata_types_Result_1a60211b::C1(Arc::new(String::from("missing field `query`")))) };
}

pub fn k_strata_kernel_json_de_types_RowMark_0193f7c0_kfbc5bac5() -> Tstrata_types_Result_1a60211b { __nm_konst(8561356644143073974u64, "k_strata_kernel_json_de_types_RowMark_0193f7c0_kfbc5bac5", k_strata_kernel_json_de_types_RowMark_0193f7c0_kfbc5bac5__nm_init) }

pub fn k_strata_kernel_json_de_types_RowMark_0193f7c0_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_81c9a660 {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_1a60211b;
let mut x_15: Tstrata_types_Result_1a60211b;
let mut r_63: Tstrata_types_Result_81c9a660;
let mut r_165: Tstrata_types_Result_81c9a660;
x_8 = __nm_bofu((((v_7.len() as u64)) as u128));
t_9 = Big::S(0i64);
t_10 = __nm_blt(t_9, x_8.clone());
if (t_10) != 0 {
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: Tstrata_types_Json;
t_11 = Big::S(0i64);
t_12 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_11.clone(), Big::S(0i64))) | (__nm_ble(t_12, t_11.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.RowMark", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_types_QueryId_d198f5ba(t_13);
} else {
r_14 = k_strata_kernel_json_de_types_RowMark_0193f7c0_ka46c8cd8();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1a60211b::C0(__f0) => {
let mut v_16: Tstrata_types_QueryId;
let mut t_17: Big;
let mut t_18: u8;
let mut r_22: Tstrata_types_Result_b92b7ad2;
let mut x_23: Tstrata_types_Result_b92b7ad2;
let mut r_61: Tstrata_types_Result_81c9a660;
v_16 = __f0;
t_17 = Big::S(1i64);
t_18 = __nm_blt(t_17, x_8.clone());
if (t_18) != 0 {
let mut t_19: Big;
let mut t_20: Big;
let mut t_21: Tstrata_types_Json;
t_19 = Big::S(1i64);
t_20 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_19.clone(), Big::S(0i64))) | (__nm_ble(t_20, t_19.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.RowMark", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_21 = v_7[__nm_ix(((__nm_btos(t_19)) as u64))].clone();
r_22 = k_strata_kernel_json_de_types_AggregateId_8cc95ee0(t_21);
} else {
r_22 = k_strata_kernel_json_de_types_RowMark_0193f7c0_k736f9186();
}
x_23 = r_22;
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b92b7ad2::C0(__f0) => {
let mut v_24: Tstrata_types_AggregateId;
let mut t_25: Big;
let mut t_26: u8;
let mut r_30: Tstrata_types_Result_bf59562b;
let mut x_31: Tstrata_types_Result_bf59562b;
let mut r_59: Tstrata_types_Result_81c9a660;
v_24 = __f0;
t_25 = Big::S(2i64);
t_26 = __nm_blt(t_25, x_8.clone());
if (t_26) != 0 {
let mut t_27: Big;
let mut t_28: Big;
let mut t_29: Tstrata_types_Json;
t_27 = Big::S(2i64);
t_28 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_27.clone(), Big::S(0i64))) | (__nm_ble(t_28, t_27.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.RowMark", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_29 = v_7[__nm_ix(((__nm_btos(t_27)) as u64))].clone();
r_30 = k_strata_kernel_json_de_str_172dcb3a(t_29);
} else {
r_30 = k_strata_kernel_json_de_types_RowMark_0193f7c0_k929b3c67();
}
x_31 = r_30;
{ let __nm_s = x_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_32: Arc<String>;
let mut t_33: Big;
let mut t_34: u8;
let mut r_44: Tstrata_types_Result_8d53c40a;
let mut x_45: Tstrata_types_Result_8d53c40a;
let mut r_57: Tstrata_types_Result_81c9a660;
v_32 = __f0;
t_33 = Big::S(3i64);
t_34 = __nm_blt(t_33, x_8.clone());
if (t_34) != 0 {
let mut t_35: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_36: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ac914ddd>>>;
let mut t_37: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>;
let mut t_38: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ac914ddd>>;
let mut t_39: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>;
let mut t_40: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ac914ddd>;
let mut t_41: Big;
let mut t_42: Big;
let mut t_43: Tstrata_types_Json;
t_35 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_36 = k_strata_kernel_json_de_map_124e1bcc(t_35);
t_37 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_key_str_3c875d3e(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) };
t_38 = (&*(t_36))(t_37);
t_39 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_f510002f { k_strata_kernel_json_de_types_ArgSource_05524e0e(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>) };
t_40 = (&*(t_38))(t_39);
t_41 = Big::S(3i64);
t_42 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_41.clone(), Big::S(0i64))) | (__nm_ble(t_42, t_41.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.RowMark", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_43 = {v_7}[__nm_ix(((__nm_btos(t_41)) as u64))].clone();
r_44 = k_strata_kernel_json_de_option_63a9f378_u(t_40, t_43);
} else {
r_44 = k_strata_kernel_json_de_types_RowMark_0193f7c0_k5f62d66c();
}
x_45 = r_44;
{ let __nm_s = x_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8d53c40a::C0(__f0) => {
let mut v_46: Tstd_Option_4754939d;
let mut t_47: Big;
let mut t_48: u8;
let mut r_55: Tstrata_types_Result_81c9a660;
v_46 = __f0;
t_47 = Big::S(4i64);
t_48 = __nm_blt(t_47, x_8.clone());
if (t_48) != 0 {
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
let mut t_53: Arc<String>;
t_49 = k_strata_kernel_json_de_types_RowMark_0193f7c0_kdad11c1d();
t_50 = __nm_bdec(x_8);
t_51 = __nm_cat(t_49, &*{t_50});
t_52 = k_strata_kernel_json_de_types_RowMark_0193f7c0_kbc3a6c72();
t_53 = __nm_cat(t_51, &*{t_52});
r_55 = Tstrata_types_Result_81c9a660 { v: Arc::new(__nm_Tstrata_types_Result_81c9a660::C1(t_53)) };
} else {
let mut t_54: Tstrata_types_RowMark;
t_54 = Tstrata_types_RowMark { f_0: v_16, f_1: v_24, f_2: v_32, f_3: v_46 };
r_55 = Tstrata_types_Result_81c9a660 { v: Arc::new(__nm_Tstrata_types_Result_81c9a660::C0(t_54)) };
}
r_57 = r_55;
}
__nm_Tstrata_types_Result_8d53c40a::C1(__f0) => {
let mut v_56: Arc<String>;
v_56 = __f0;
r_57 = Tstrata_types_Result_81c9a660 { v: Arc::new(__nm_Tstrata_types_Result_81c9a660::C1(v_56)) };
}
_ => {
__nm_trap();
}
}
}
r_59 = r_57;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_58: Arc<String>;
v_58 = __f0;
r_59 = Tstrata_types_Result_81c9a660 { v: Arc::new(__nm_Tstrata_types_Result_81c9a660::C1(v_58)) };
}
_ => {
__nm_trap();
}
}
}
r_61 = r_59;
}
__nm_Tstrata_types_Result_b92b7ad2::C1(__f0) => {
let mut v_60: Arc<String>;
v_60 = __f0;
r_61 = Tstrata_types_Result_81c9a660 { v: Arc::new(__nm_Tstrata_types_Result_81c9a660::C1(v_60)) };
}
_ => {
__nm_trap();
}
}
}
r_63 = r_61;
}
__nm_Tstrata_types_Result_1a60211b::C1(__f0) => {
let mut v_62: Arc<String>;
v_62 = __f0;
r_63 = Tstrata_types_Result_81c9a660 { v: Arc::new(__nm_Tstrata_types_Result_81c9a660::C1(v_62)) };
}
_ => {
__nm_trap();
}
}
}
r_165 = r_63;
return r_165;
}

pub fn k_strata_kernel_json_de_types_RowMark_0193f7c0_o1(mut v_64: Tstd_Map_3e2222ea) -> Tstrata_types_Result_81c9a660 {
let mut t_65: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_66: Arc<String>;
let mut t_67: Tstd_Option_3ee93bd4;
let mut r_70: Tstd_Option_88884a1d;
let mut x_71: Tstd_Option_88884a1d;
let mut t_72: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_73: Arc<String>;
let mut t_74: Tstd_Option_3ee93bd4;
let mut r_77: Tstd_Option_b1cf306a;
let mut x_78: Tstd_Option_b1cf306a;
let mut t_79: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_80: Arc<String>;
let mut t_81: Tstd_Option_3ee93bd4;
let mut r_84: Tstd_Option_f2e77094;
let mut x_85: Tstd_Option_f2e77094;
let mut t_86: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_87: Arc<String>;
let mut t_88: Tstd_Option_3ee93bd4;
let mut r_97: Tstd_Option_8d1de041;
let mut x_98: Tstd_Option_8d1de041;
let mut x_99: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_106: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_107: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_114: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_115: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_122: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_123: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_130: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_131: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_132: Tstd_Option_28373926;
let mut t_133: Tstd_Option_28373926;
let mut t_135: u64;
let mut t_136: u64;
let mut r_164: Tstrata_types_Result_81c9a660;
let mut r_165: Tstrata_types_Result_81c9a660;
t_65 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_66 = k_strata_kernel_json_de_types_RowMark_0193f7c0_kdc664b01();
t_67 = k_std_map_get_a108ffd7_u(t_65, v_64.clone(), t_66);
{ let __nm_s = t_67;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_70 = k_strata_kernel_json_de_types_RowMark_0193f7c0_k0efa7591();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_68: Tstrata_types_Json;
let mut t_69: Tstrata_types_Result_1a60211b;
v_68 = __f0;
t_69 = k_strata_kernel_json_de_types_QueryId_d198f5ba(v_68);
r_70 = Tstd_Option_88884a1d { v: Arc::new(__nm_Tstd_Option_88884a1d::C1(t_69)) };
}
_ => {
__nm_trap();
}
}
}
x_71 = r_70;
t_72 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_73 = k_strata_kernel_json_de_types_RowMark_0193f7c0_kdfa9b993();
t_74 = k_std_map_get_a108ffd7_u(t_72, v_64.clone(), t_73);
{ let __nm_s = t_74;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_77 = k_strata_kernel_json_de_types_RowMark_0193f7c0_k47855407();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_75: Tstrata_types_Json;
let mut t_76: Tstrata_types_Result_b92b7ad2;
v_75 = __f0;
t_76 = k_strata_kernel_json_de_types_AggregateId_8cc95ee0(v_75);
r_77 = Tstd_Option_b1cf306a { v: Arc::new(__nm_Tstd_Option_b1cf306a::C1(t_76)) };
}
_ => {
__nm_trap();
}
}
}
x_78 = r_77;
t_79 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_80 = k_strata_kernel_json_de_types_RowMark_0193f7c0_kd79214ca();
t_81 = k_std_map_get_a108ffd7_u(t_79, v_64.clone(), t_80);
{ let __nm_s = t_81;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_84 = k_strata_kernel_json_de_types_RowMark_0193f7c0_kf3c84aef();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_82: Tstrata_types_Json;
let mut t_83: Tstrata_types_Result_bf59562b;
v_82 = __f0;
t_83 = k_strata_kernel_json_de_str_172dcb3a(v_82);
r_84 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_83)) };
}
_ => {
__nm_trap();
}
}
}
x_85 = r_84;
t_86 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_87 = k_strata_kernel_json_de_types_RowMark_0193f7c0_k479de7a5();
t_88 = k_std_map_get_a108ffd7_u(t_86, v_64, t_87);
{ let __nm_s = t_88;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_97 = k_strata_kernel_json_de_types_RowMark_0193f7c0_k1910ebe3();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_89: Tstrata_types_Json;
let mut t_90: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_91: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ac914ddd>>>;
let mut t_92: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>;
let mut t_93: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ac914ddd>>;
let mut t_94: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>;
let mut t_95: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ac914ddd>;
let mut t_96: Tstrata_types_Result_8d53c40a;
v_89 = __f0;
t_90 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_91 = k_strata_kernel_json_de_map_124e1bcc(t_90);
t_92 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_key_str_3c875d3e(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) };
t_93 = (&*(t_91))(t_92);
t_94 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_f510002f { k_strata_kernel_json_de_types_ArgSource_05524e0e(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>) };
t_95 = (&*(t_93))(t_94);
t_96 = k_strata_kernel_json_de_option_63a9f378_u(t_95, v_89);
r_97 = Tstd_Option_8d1de041 { v: Arc::new(__nm_Tstd_Option_8d1de041::C1(t_96)) };
}
_ => {
__nm_trap();
}
}
}
x_98 = r_97;
x_99 = k_strata_kernel_json_de_types_RowMark_0193f7c0_k731c02de();
{ let __nm_s = x_71.clone();
match &*__nm_s.v {
__nm_Tstd_Option_88884a1d::C0 => {
r_106 = x_99;
}
__nm_Tstd_Option_88884a1d::C1(__f0) => {
let mut v_100: Tstrata_types_Result_1a60211b;
let mut r_105: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_100 = __f0.clone();
{ let __nm_s = v_100;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1a60211b::C0(__f0) => {
r_105 = x_99;
}
__nm_Tstrata_types_Result_1a60211b::C1(__f0) => {
let mut v_102: Arc<String>;
let mut t_103: Arc<String>;
let mut t_104: Tstd_Tuple2_c93ae201;
v_102 = __f0;
t_103 = k_strata_kernel_json_de_types_RowMark_0193f7c0_kdc664b01();
t_104 = Tstd_Tuple2_c93ae201 { f_0: t_103, f_1: v_102 };
r_105 = { let mut __t = x_99; let __v = t_104; __nm_push("strata.kernel.json.de.types.RowMark", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_106 = r_105;
}
_ => {
__nm_trap();
}
}
}
x_107 = r_106;
{ let __nm_s = x_78.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b1cf306a::C0 => {
r_114 = x_107;
}
__nm_Tstd_Option_b1cf306a::C1(__f0) => {
let mut v_108: Tstrata_types_Result_b92b7ad2;
let mut r_113: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_108 = __f0.clone();
{ let __nm_s = v_108;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b92b7ad2::C0(__f0) => {
r_113 = x_107;
}
__nm_Tstrata_types_Result_b92b7ad2::C1(__f0) => {
let mut v_110: Arc<String>;
let mut t_111: Arc<String>;
let mut t_112: Tstd_Tuple2_c93ae201;
v_110 = __f0;
t_111 = k_strata_kernel_json_de_types_RowMark_0193f7c0_kdfa9b993();
t_112 = Tstd_Tuple2_c93ae201 { f_0: t_111, f_1: v_110 };
r_113 = { let mut __t = x_107; let __v = t_112; __nm_push("strata.kernel.json.de.types.RowMark", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_114 = r_113;
}
_ => {
__nm_trap();
}
}
}
x_115 = r_114;
{ let __nm_s = x_85.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_122 = x_115;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_116: Tstrata_types_Result_bf59562b;
let mut r_121: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_116 = __f0.clone();
{ let __nm_s = v_116;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_121 = x_115;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_118: Arc<String>;
let mut t_119: Arc<String>;
let mut t_120: Tstd_Tuple2_c93ae201;
v_118 = __f0;
t_119 = k_strata_kernel_json_de_types_RowMark_0193f7c0_kd79214ca();
t_120 = Tstd_Tuple2_c93ae201 { f_0: t_119, f_1: v_118 };
r_121 = { let mut __t = x_115; let __v = t_120; __nm_push("strata.kernel.json.de.types.RowMark", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_122 = r_121;
}
_ => {
__nm_trap();
}
}
}
x_123 = r_122;
{ let __nm_s = x_98.clone();
match &*__nm_s.v {
__nm_Tstd_Option_8d1de041::C0 => {
r_130 = x_123;
}
__nm_Tstd_Option_8d1de041::C1(__f0) => {
let mut v_124: Tstrata_types_Result_8d53c40a;
let mut r_129: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_124 = __f0.clone();
{ let __nm_s = v_124;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8d53c40a::C0(__f0) => {
r_129 = x_123;
}
__nm_Tstrata_types_Result_8d53c40a::C1(__f0) => {
let mut v_126: Arc<String>;
let mut t_127: Arc<String>;
let mut t_128: Tstd_Tuple2_c93ae201;
v_126 = __f0;
t_127 = k_strata_kernel_json_de_types_RowMark_0193f7c0_k479de7a5();
t_128 = Tstd_Tuple2_c93ae201 { f_0: t_127, f_1: v_126 };
r_129 = { let mut __t = x_123; let __v = t_128; __nm_push("strata.kernel.json.de.types.RowMark", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_130 = r_129;
}
_ => {
__nm_trap();
}
}
}
x_131 = r_130;
t_132 = k_strata_kernel_json_de_types_RowMark_0193f7c0_ke2fcae39();
t_133 = t_132;
t_135 = 0u64;
t_136 = (x_131.len() as u64);
'l_L_137: loop {
__nm_tick("strata.kernel.json.de.types.RowMark");
let mut t_134: Tstd_Tuple2_c93ae201;
let mut r_141: Tstd_Option_28373926;
if ((((t_135) >= (t_136)) as u8)) != 0 {
break 'l_L_137;
} else {
}
t_134 = x_131[__nm_ix(t_135)].clone();
{ let __nm_s = t_133.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_141 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_134)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_138: Tstd_Tuple2_c93ae201;
let mut t_139: u8;
let mut r_140: Tstd_Option_28373926;
v_138 = __f0.clone();
t_139 = __nm_slt(&*{t_134.f_0.clone()}, &*{v_138.f_0});
if (t_139) != 0 {
r_140 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_134)) };
} else {
r_140 = t_133;
}
r_141 = r_140;
}
_ => {
__nm_trap();
}
}
}
t_133 = r_141;
t_135 = (t_135).wrapping_add(1u64);
}
{ let __nm_s = t_133;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
r_164 = k_strata_kernel_json_de_types_RowMark_0193f7c0_o2(x_71, x_78, x_85, x_98);
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_163: Tstd_Tuple2_c93ae201;
v_163 = __f0;
r_164 = Tstrata_types_Result_81c9a660 { v: Arc::new(__nm_Tstrata_types_Result_81c9a660::C1(v_163.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_165 = r_164;
return r_165;
}

pub fn k_strata_kernel_json_de_types_RowMark_0193f7c0_o2(mut x_71: Tstd_Option_88884a1d, mut x_78: Tstd_Option_b1cf306a, mut x_85: Tstd_Option_f2e77094, mut x_98: Tstd_Option_8d1de041) -> Tstrata_types_Result_81c9a660 {
let mut r_143: Tstrata_types_Result_1a60211b;
let mut r_162: Tstrata_types_Result_81c9a660;
let mut r_164: Tstrata_types_Result_81c9a660;
{ let __nm_s = x_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_88884a1d::C0 => {
r_143 = k_strata_kernel_json_de_types_RowMark_0193f7c0_kfbc5bac5();
}
__nm_Tstd_Option_88884a1d::C1(__f0) => {
let mut v_142: Tstrata_types_Result_1a60211b;
v_142 = __f0;
r_143 = v_142;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_143;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1a60211b::C0(__f0) => {
let mut v_144: Tstrata_types_QueryId;
let mut r_146: Tstrata_types_Result_b92b7ad2;
let mut r_160: Tstrata_types_Result_81c9a660;
v_144 = __f0;
{ let __nm_s = x_78;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b1cf306a::C0 => {
r_146 = k_strata_kernel_json_de_types_RowMark_0193f7c0_k25312fac();
}
__nm_Tstd_Option_b1cf306a::C1(__f0) => {
let mut v_145: Tstrata_types_Result_b92b7ad2;
v_145 = __f0;
r_146 = v_145;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_146;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b92b7ad2::C0(__f0) => {
let mut v_147: Tstrata_types_AggregateId;
let mut r_149: Tstrata_types_Result_bf59562b;
let mut r_158: Tstrata_types_Result_81c9a660;
v_147 = __f0;
{ let __nm_s = x_85;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_149 = k_strata_kernel_json_de_types_RowMark_0193f7c0_kedb3a53b();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_148: Tstrata_types_Result_bf59562b;
v_148 = __f0;
r_149 = v_148;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_149;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_150: Arc<String>;
let mut r_152: Tstrata_types_Result_8d53c40a;
let mut r_156: Tstrata_types_Result_81c9a660;
v_150 = __f0;
{ let __nm_s = x_98;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8d1de041::C0 => {
r_152 = k_strata_kernel_json_de_types_RowMark_0193f7c0_k5f62d66c();
}
__nm_Tstd_Option_8d1de041::C1(__f0) => {
let mut v_151: Tstrata_types_Result_8d53c40a;
v_151 = __f0;
r_152 = v_151;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_152;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8d53c40a::C0(__f0) => {
let mut v_153: Tstd_Option_4754939d;
let mut t_154: Tstrata_types_RowMark;
v_153 = __f0;
t_154 = Tstrata_types_RowMark { f_0: v_144, f_1: v_147, f_2: v_150, f_3: v_153 };
r_156 = Tstrata_types_Result_81c9a660 { v: Arc::new(__nm_Tstrata_types_Result_81c9a660::C0(t_154)) };
}
__nm_Tstrata_types_Result_8d53c40a::C1(__f0) => {
let mut v_155: Arc<String>;
v_155 = __f0;
r_156 = Tstrata_types_Result_81c9a660 { v: Arc::new(__nm_Tstrata_types_Result_81c9a660::C1(v_155)) };
}
_ => {
__nm_trap();
}
}
}
r_158 = r_156;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_157: Arc<String>;
v_157 = __f0;
r_158 = Tstrata_types_Result_81c9a660 { v: Arc::new(__nm_Tstrata_types_Result_81c9a660::C1(v_157)) };
}
_ => {
__nm_trap();
}
}
}
r_160 = r_158;
}
__nm_Tstrata_types_Result_b92b7ad2::C1(__f0) => {
let mut v_159: Arc<String>;
v_159 = __f0;
r_160 = Tstrata_types_Result_81c9a660 { v: Arc::new(__nm_Tstrata_types_Result_81c9a660::C1(v_159)) };
}
_ => {
__nm_trap();
}
}
}
r_162 = r_160;
}
__nm_Tstrata_types_Result_1a60211b::C1(__f0) => {
let mut v_161: Arc<String>;
v_161 = __f0;
r_162 = Tstrata_types_Result_81c9a660 { v: Arc::new(__nm_Tstrata_types_Result_81c9a660::C1(v_161)) };
}
_ => {
__nm_trap();
}
}
}
r_164 = r_162;
return r_164;
}

pub fn k_strata_kernel_json_de_types_StructuredBl_a9a66728(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_dc922e43 {
let mut t_0: Tstrata_types_Result_bf59562b;
let mut r_4: Tstrata_types_Result_dc922e43;
t_0 = k_strata_kernel_json_de_str_172dcb3a(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_1: Arc<String>;
let mut t_2: Tstrata_types_StructuredBlocks;
v_1 = __f0;
t_2 = Tstrata_types_StructuredBlocks { f_0: v_1 };
r_4 = Tstrata_types_Result_dc922e43 { v: Arc::new(__nm_Tstrata_types_Result_dc922e43::C0(t_2)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_3: Arc<String>;
v_3 = __f0;
r_4 = Tstrata_types_Result_dc922e43 { v: Arc::new(__nm_Tstrata_types_Result_dc922e43::C1(v_3)) };
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_kernel_json_de_types_SummaryDecl_befe78fd(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_92771fe4 {
let mut r_99: Tstrata_types_Result_92771fe4;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_99 = k_strata_kernel_json_de_types_SummaryDecl_befe78fd_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_41: Tstd_Map_3e2222ea;
v_41 = __f0.clone();
r_99 = k_strata_kernel_json_de_types_SummaryDecl_befe78fd_o1(v_41);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k32c1e1ea();
r_99 = k_strata_kernel_json_de_invalid_dcaff504_u(a0, t_0);
}
}
}
return r_99;
}

fn k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k2120e49f__nm_init() -> Tstd_Option_adf58ac7 {
return Tstd_Option_adf58ac7 { v: Arc::new(__nm_Tstd_Option_adf58ac7::C0) };
}

pub fn k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k2120e49f() -> Tstd_Option_adf58ac7 { __nm_konst(18010096377362078438u64, "k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k2120e49f", k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k2120e49f__nm_init) }

fn k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k22992beb__nm_init() -> Tstrata_types_Result_e3ca5eeb {
return Tstrata_types_Result_e3ca5eeb { v: Arc::new(__nm_Tstrata_types_Result_e3ca5eeb::C1(Arc::new(String::from("invalid length 0, expected struct SummaryDecl with 2 elements")))) };
}

pub fn k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k22992beb() -> Tstrata_types_Result_e3ca5eeb { __nm_konst(7209879629550680204u64, "k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k22992beb", k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k22992beb__nm_init) }

fn k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k2c4bae5b__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k2c4bae5b() -> Tstd_Option_28373926 { __nm_konst(13435845406815486485u64, "k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k2c4bae5b", k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k2c4bae5b__nm_init) }

fn k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k32c1e1ea__nm_init() -> Arc<String> {
return Arc::new(String::from("struct SummaryDecl"));
}

pub fn k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k32c1e1ea() -> Arc<String> { __nm_konst(8505655283390982460u64, "k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k32c1e1ea", k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k32c1e1ea__nm_init) }

fn k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k4a38ad00__nm_init() -> Tstd_Option_78d0d399 {
return Tstd_Option_78d0d399 { v: Arc::new(__nm_Tstd_Option_78d0d399::C0) };
}

pub fn k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k4a38ad00() -> Tstd_Option_78d0d399 { __nm_konst(14306976714866792701u64, "k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k4a38ad00", k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k4a38ad00__nm_init) }

fn k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k6c1949e7__nm_init() -> Arc<String> {
return Arc::new(String::from("fan_out"));
}

pub fn k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k6c1949e7() -> Arc<String> { __nm_konst(15850323045196755076u64, "k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k6c1949e7", k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k6c1949e7__nm_init) }

fn k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k6dd68e8c__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k6dd68e8c() -> Arc<String> { __nm_konst(14538549726005201804u64, "k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k6dd68e8c", k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k6dd68e8c__nm_init) }

fn k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k796300db__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k796300db() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(2699954304739515546u64, "k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k796300db", k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k796300db__nm_init) }

fn k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k7999705f__nm_init() -> Arc<String> {
return Arc::new(String::from("audience"));
}

pub fn k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k7999705f() -> Arc<String> { __nm_konst(2463164530869877607u64, "k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k7999705f", k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k7999705f__nm_init) }

fn k_strata_kernel_json_de_types_SummaryDecl_befe78fd_ke27b96c8__nm_init() -> Tstrata_types_Result_e3ca5eeb {
return Tstrata_types_Result_e3ca5eeb { v: Arc::new(__nm_Tstrata_types_Result_e3ca5eeb::C1(Arc::new(String::from("missing field `audience`")))) };
}

pub fn k_strata_kernel_json_de_types_SummaryDecl_befe78fd_ke27b96c8() -> Tstrata_types_Result_e3ca5eeb { __nm_konst(3496901209053201031u64, "k_strata_kernel_json_de_types_SummaryDecl_befe78fd_ke27b96c8", k_strata_kernel_json_de_types_SummaryDecl_befe78fd_ke27b96c8__nm_init) }

fn k_strata_kernel_json_de_types_SummaryDecl_befe78fd_kf59bcbcf__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_SummaryDecl_befe78fd_kf59bcbcf() -> Arc<String> { __nm_konst(12736739136186613841u64, "k_strata_kernel_json_de_types_SummaryDecl_befe78fd_kf59bcbcf", k_strata_kernel_json_de_types_SummaryDecl_befe78fd_kf59bcbcf__nm_init) }

fn k_strata_kernel_json_de_types_SummaryDecl_befe78fd_kfbca0a9c__nm_init() -> Tstrata_types_Result_cb42b998 {
let mut t_0: Tstd_Option_e029f5cd;
t_0 = Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) };
return Tstrata_types_Result_cb42b998 { v: Arc::new(__nm_Tstrata_types_Result_cb42b998::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_SummaryDecl_befe78fd_kfbca0a9c() -> Tstrata_types_Result_cb42b998 { __nm_konst(12985607345721437583u64, "k_strata_kernel_json_de_types_SummaryDecl_befe78fd_kfbca0a9c", k_strata_kernel_json_de_types_SummaryDecl_befe78fd_kfbca0a9c__nm_init) }

pub fn k_strata_kernel_json_de_types_SummaryDecl_befe78fd_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_92771fe4 {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_16: Tstrata_types_Result_e3ca5eeb;
let mut x_17: Tstrata_types_Result_e3ca5eeb;
let mut r_40: Tstrata_types_Result_92771fe4;
let mut r_99: Tstrata_types_Result_92771fe4;
x_8 = __nm_bofu((((v_7.len() as u64)) as u128));
t_9 = Big::S(0i64);
t_10 = __nm_blt(t_9, x_8.clone());
if (t_10) != 0 {
let mut t_11: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_12: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_165047e6>;
let mut t_13: Big;
let mut t_14: Big;
let mut t_15: Tstrata_types_Json;
t_11 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_12 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_165047e6 { k_strata_kernel_json_de_types_RoleId_69fd356f(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_165047e6>) };
t_13 = Big::S(0i64);
t_14 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_13.clone(), Big::S(0i64))) | (__nm_ble(t_14, t_13.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.SummaryDecl", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_15 = v_7[__nm_ix(((__nm_btos(t_13)) as u64))].clone();
r_16 = k_strata_kernel_json_de_distinct_set_b0f3ac36_u(t_11, t_12, t_15);
} else {
r_16 = k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k22992beb();
}
x_17 = r_16;
{ let __nm_s = x_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e3ca5eeb::C0(__f0) => {
let mut v_18: Tstd_Set_a4e5261e;
let mut t_19: Big;
let mut t_20: u8;
let mut r_25: Tstrata_types_Result_cb42b998;
let mut x_26: Tstrata_types_Result_cb42b998;
let mut r_38: Tstrata_types_Result_92771fe4;
v_18 = __f0;
t_19 = Big::S(1i64);
t_20 = __nm_blt(t_19, x_8.clone());
if (t_20) != 0 {
let mut t_21: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_248e2173>;
let mut t_22: Big;
let mut t_23: Big;
let mut t_24: Tstrata_types_Json;
t_21 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_248e2173 { k_strata_kernel_json_de_u32_8630af84(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_248e2173>) };
t_22 = Big::S(1i64);
t_23 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_22.clone(), Big::S(0i64))) | (__nm_ble(t_23, t_22.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.SummaryDecl", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_24 = {v_7}[__nm_ix(((__nm_btos(t_22)) as u64))].clone();
r_25 = k_strata_kernel_json_de_option_8dbdf0f4_u(t_21, t_24);
} else {
r_25 = k_strata_kernel_json_de_types_SummaryDecl_befe78fd_kfbca0a9c();
}
x_26 = r_25;
{ let __nm_s = x_26;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cb42b998::C0(__f0) => {
let mut v_27: Tstd_Option_e029f5cd;
let mut t_28: Big;
let mut t_29: u8;
let mut r_36: Tstrata_types_Result_92771fe4;
v_27 = __f0;
t_28 = Big::S(2i64);
t_29 = __nm_blt(t_28, x_8.clone());
if (t_29) != 0 {
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
t_30 = k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k6dd68e8c();
t_31 = __nm_bdec(x_8);
t_32 = __nm_cat(t_30, &*{t_31});
t_33 = k_strata_kernel_json_de_types_SummaryDecl_befe78fd_kf59bcbcf();
t_34 = __nm_cat(t_32, &*{t_33});
r_36 = Tstrata_types_Result_92771fe4 { v: Arc::new(__nm_Tstrata_types_Result_92771fe4::C1(t_34)) };
} else {
let mut t_35: Tstrata_types_SummaryDecl;
t_35 = Tstrata_types_SummaryDecl { f_0: v_18, f_1: v_27 };
r_36 = Tstrata_types_Result_92771fe4 { v: Arc::new(__nm_Tstrata_types_Result_92771fe4::C0(t_35)) };
}
r_38 = r_36;
}
__nm_Tstrata_types_Result_cb42b998::C1(__f0) => {
let mut v_37: Arc<String>;
v_37 = __f0;
r_38 = Tstrata_types_Result_92771fe4 { v: Arc::new(__nm_Tstrata_types_Result_92771fe4::C1(v_37)) };
}
_ => {
__nm_trap();
}
}
}
r_40 = r_38;
}
__nm_Tstrata_types_Result_e3ca5eeb::C1(__f0) => {
let mut v_39: Arc<String>;
v_39 = __f0;
r_40 = Tstrata_types_Result_92771fe4 { v: Arc::new(__nm_Tstrata_types_Result_92771fe4::C1(v_39)) };
}
_ => {
__nm_trap();
}
}
}
r_99 = r_40;
return r_99;
}

pub fn k_strata_kernel_json_de_types_SummaryDecl_befe78fd_o1(mut v_41: Tstd_Map_3e2222ea) -> Tstrata_types_Result_92771fe4 {
let mut t_42: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_43: Arc<String>;
let mut t_44: Tstd_Option_3ee93bd4;
let mut r_49: Tstd_Option_adf58ac7;
let mut x_50: Tstd_Option_adf58ac7;
let mut t_51: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_52: Arc<String>;
let mut t_53: Tstd_Option_3ee93bd4;
let mut r_57: Tstd_Option_78d0d399;
let mut x_58: Tstd_Option_78d0d399;
let mut x_59: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_66: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_67: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_74: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_75: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_76: Tstd_Option_28373926;
let mut t_77: Tstd_Option_28373926;
let mut t_79: u64;
let mut t_80: u64;
let mut r_98: Tstrata_types_Result_92771fe4;
let mut r_99: Tstrata_types_Result_92771fe4;
t_42 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_43 = k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k7999705f();
t_44 = k_std_map_get_a108ffd7_u(t_42, v_41.clone(), t_43);
{ let __nm_s = t_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_49 = k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k2120e49f();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_45: Tstrata_types_Json;
let mut t_46: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_47: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_165047e6>;
let mut t_48: Tstrata_types_Result_e3ca5eeb;
v_45 = __f0;
t_46 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_47 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_165047e6 { k_strata_kernel_json_de_types_RoleId_69fd356f(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_165047e6>) };
t_48 = k_strata_kernel_json_de_distinct_set_b0f3ac36_u(t_46, t_47, v_45);
r_49 = Tstd_Option_adf58ac7 { v: Arc::new(__nm_Tstd_Option_adf58ac7::C1(t_48)) };
}
_ => {
__nm_trap();
}
}
}
x_50 = r_49;
t_51 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_52 = k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k6c1949e7();
t_53 = k_std_map_get_a108ffd7_u(t_51, v_41, t_52);
{ let __nm_s = t_53;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_57 = k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k4a38ad00();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_54: Tstrata_types_Json;
let mut t_55: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_248e2173>;
let mut t_56: Tstrata_types_Result_cb42b998;
v_54 = __f0;
t_55 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_248e2173 { k_strata_kernel_json_de_u32_8630af84(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_248e2173>) };
t_56 = k_strata_kernel_json_de_option_8dbdf0f4_u(t_55, v_54);
r_57 = Tstd_Option_78d0d399 { v: Arc::new(__nm_Tstd_Option_78d0d399::C1(t_56)) };
}
_ => {
__nm_trap();
}
}
}
x_58 = r_57;
x_59 = k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k796300db();
{ let __nm_s = x_50.clone();
match &*__nm_s.v {
__nm_Tstd_Option_adf58ac7::C0 => {
r_66 = x_59;
}
__nm_Tstd_Option_adf58ac7::C1(__f0) => {
let mut v_60: Tstrata_types_Result_e3ca5eeb;
let mut r_65: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_60 = __f0.clone();
{ let __nm_s = v_60;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e3ca5eeb::C0(__f0) => {
r_65 = x_59;
}
__nm_Tstrata_types_Result_e3ca5eeb::C1(__f0) => {
let mut v_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Tstd_Tuple2_c93ae201;
v_62 = __f0;
t_63 = k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k7999705f();
t_64 = Tstd_Tuple2_c93ae201 { f_0: t_63, f_1: v_62 };
r_65 = { let mut __t = x_59; let __v = t_64; __nm_push("strata.kernel.json.de.types.SummaryDecl", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_66 = r_65;
}
_ => {
__nm_trap();
}
}
}
x_67 = r_66;
{ let __nm_s = x_58.clone();
match &*__nm_s.v {
__nm_Tstd_Option_78d0d399::C0 => {
r_74 = x_67;
}
__nm_Tstd_Option_78d0d399::C1(__f0) => {
let mut v_68: Tstrata_types_Result_cb42b998;
let mut r_73: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_68 = __f0.clone();
{ let __nm_s = v_68;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cb42b998::C0(__f0) => {
r_73 = x_67;
}
__nm_Tstrata_types_Result_cb42b998::C1(__f0) => {
let mut v_70: Arc<String>;
let mut t_71: Arc<String>;
let mut t_72: Tstd_Tuple2_c93ae201;
v_70 = __f0;
t_71 = k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k6c1949e7();
t_72 = Tstd_Tuple2_c93ae201 { f_0: t_71, f_1: v_70 };
r_73 = { let mut __t = x_67; let __v = t_72; __nm_push("strata.kernel.json.de.types.SummaryDecl", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_74 = r_73;
}
_ => {
__nm_trap();
}
}
}
x_75 = r_74;
t_76 = k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k2c4bae5b();
t_77 = t_76;
t_79 = 0u64;
t_80 = (x_75.len() as u64);
'l_L_81: loop {
__nm_tick("strata.kernel.json.de.types.SummaryDecl");
let mut t_78: Tstd_Tuple2_c93ae201;
let mut r_85: Tstd_Option_28373926;
if ((((t_79) >= (t_80)) as u8)) != 0 {
break 'l_L_81;
} else {
}
t_78 = x_75[__nm_ix(t_79)].clone();
{ let __nm_s = t_77.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_85 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_78)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_82: Tstd_Tuple2_c93ae201;
let mut t_83: u8;
let mut r_84: Tstd_Option_28373926;
v_82 = __f0.clone();
t_83 = __nm_slt(&*{t_78.f_0.clone()}, &*{v_82.f_0});
if (t_83) != 0 {
r_84 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_78)) };
} else {
r_84 = t_77;
}
r_85 = r_84;
}
_ => {
__nm_trap();
}
}
}
t_77 = r_85;
t_79 = (t_79).wrapping_add(1u64);
}
{ let __nm_s = t_77;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_87: Tstrata_types_Result_e3ca5eeb;
let mut r_96: Tstrata_types_Result_92771fe4;
{ let __nm_s = x_50;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_adf58ac7::C0 => {
r_87 = k_strata_kernel_json_de_types_SummaryDecl_befe78fd_ke27b96c8();
}
__nm_Tstd_Option_adf58ac7::C1(__f0) => {
let mut v_86: Tstrata_types_Result_e3ca5eeb;
v_86 = __f0;
r_87 = v_86;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_87;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e3ca5eeb::C0(__f0) => {
let mut v_88: Tstd_Set_a4e5261e;
let mut r_90: Tstrata_types_Result_cb42b998;
let mut r_94: Tstrata_types_Result_92771fe4;
v_88 = __f0;
{ let __nm_s = x_58;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_78d0d399::C0 => {
r_90 = k_strata_kernel_json_de_types_SummaryDecl_befe78fd_kfbca0a9c();
}
__nm_Tstd_Option_78d0d399::C1(__f0) => {
let mut v_89: Tstrata_types_Result_cb42b998;
v_89 = __f0;
r_90 = v_89;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_90;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cb42b998::C0(__f0) => {
let mut v_91: Tstd_Option_e029f5cd;
let mut t_92: Tstrata_types_SummaryDecl;
v_91 = __f0;
t_92 = Tstrata_types_SummaryDecl { f_0: v_88, f_1: v_91 };
r_94 = Tstrata_types_Result_92771fe4 { v: Arc::new(__nm_Tstrata_types_Result_92771fe4::C0(t_92)) };
}
__nm_Tstrata_types_Result_cb42b998::C1(__f0) => {
let mut v_93: Arc<String>;
v_93 = __f0;
r_94 = Tstrata_types_Result_92771fe4 { v: Arc::new(__nm_Tstrata_types_Result_92771fe4::C1(v_93)) };
}
_ => {
__nm_trap();
}
}
}
r_96 = r_94;
}
__nm_Tstrata_types_Result_e3ca5eeb::C1(__f0) => {
let mut v_95: Arc<String>;
v_95 = __f0;
r_96 = Tstrata_types_Result_92771fe4 { v: Arc::new(__nm_Tstrata_types_Result_92771fe4::C1(v_95)) };
}
_ => {
__nm_trap();
}
}
}
r_98 = r_96;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_97: Tstd_Tuple2_c93ae201;
v_97 = __f0;
r_98 = Tstrata_types_Result_92771fe4 { v: Arc::new(__nm_Tstrata_types_Result_92771fe4::C1(v_97.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_99 = r_98;
return r_99;
}

pub fn k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_f07cb818 {
let mut r_77: Tstrata_types_Result_f07cb818;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_5: Arc<String>;
let mut x_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: u8;
let mut r_19: Tstrata_types_Result_f07cb818;
v_5 = __f0.clone();
x_6 = v_5;
t_7 = k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_kf9a98f73();
t_8 = __nm_seq(&*{x_6.clone()}, &*{t_7});
if (t_8) != 0 {
r_19 = k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k230c6fd1();
} else {
let mut t_9: Arc<String>;
let mut t_10: u8;
let mut r_18: Tstrata_types_Result_f07cb818;
t_9 = k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_kc8270e68();
t_10 = __nm_seq(&*{x_6.clone()}, &*{t_9});
if (t_10) != 0 {
r_18 = k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k939e62ee();
} else {
let mut t_11: Arc<String>;
let mut t_12: u8;
let mut r_17: Tstrata_types_Result_f07cb818;
t_11 = k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k7d763e69();
t_12 = __nm_seq(&*{x_6.clone()}, &*{t_11});
if (t_12) != 0 {
r_17 = k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k13b12924();
} else {
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
t_13 = k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k32dec7df();
t_14 = __nm_cat(t_13, &*{x_6});
t_15 = k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k2b9de8a3();
t_16 = __nm_cat(t_14, &*{t_15});
r_17 = Tstrata_types_Result_f07cb818 { v: Arc::new(__nm_Tstrata_types_Result_f07cb818::C1(t_16)) };
}
r_18 = r_17;
}
r_19 = r_18;
}
r_77 = r_19;
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_22: Tstd_Map_3e2222ea;
let mut t_23: Big;
let mut t_24: Big;
let mut t_25: u8;
let mut r_76: Tstrata_types_Result_f07cb818;
v_22 = __f0.clone();
t_23 = k_std_map_size_a9803e75(v_22.clone());
t_24 = Big::S(1i64);
t_25 = __nm_beq(t_23, t_24);
if (t_25) != 0 {
let mut t_26: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_27: Big;
let mut t_28: Big;
let mut t_29: Tstd_Tuple2_10f8778a;
let mut t_30: Arc<String>;
let mut t_31: u8;
let mut r_75: Tstrata_types_Result_f07cb818;
t_26 = k_std_map_entries_cdcfb600(v_22);
t_27 = Big::S(0i64);
t_28 = __nm_bofu((((t_26.len() as u64)) as u128));
if (((__nm_blt(t_27.clone(), Big::S(0i64))) | (__nm_ble(t_28, t_27.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.TimeBucketUnit", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_29 = {t_26}[__nm_ix(((__nm_btos(t_27)) as u64))].clone();
t_30 = k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_kf9a98f73();
t_31 = __nm_seq(&*{t_29.f_0.clone()}, &*{t_30});
if (t_31) != 0 {
let mut r_42: Tstrata_types_Result_f07cb818;
{ let __nm_s = t_29.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_42 = k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k230c6fd1();
}
_ => {
let mut t_33: Arc<String>;
t_33 = k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k8da385e4();
r_42 = k_strata_kernel_json_de_invalid_29ed8c1b_u(t_29.f_1, t_33);
}
}
}
r_75 = r_42;
} else {
let mut t_43: Arc<String>;
let mut t_44: u8;
let mut r_74: Tstrata_types_Result_f07cb818;
t_43 = k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_kc8270e68();
t_44 = __nm_seq(&*{t_29.f_0.clone()}, &*{t_43});
if (t_44) != 0 {
let mut r_55: Tstrata_types_Result_f07cb818;
{ let __nm_s = t_29.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_55 = k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k939e62ee();
}
_ => {
let mut t_46: Arc<String>;
t_46 = k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k8da385e4();
r_55 = k_strata_kernel_json_de_invalid_29ed8c1b_u(t_29.f_1, t_46);
}
}
}
r_74 = r_55;
} else {
let mut t_56: Arc<String>;
let mut t_57: u8;
let mut r_73: Tstrata_types_Result_f07cb818;
t_56 = k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k7d763e69();
t_57 = __nm_seq(&*{t_29.f_0.clone()}, &*{t_56});
if (t_57) != 0 {
let mut r_68: Tstrata_types_Result_f07cb818;
{ let __nm_s = t_29.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_68 = k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k13b12924();
}
_ => {
let mut t_59: Arc<String>;
t_59 = k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k8da385e4();
r_68 = k_strata_kernel_json_de_invalid_29ed8c1b_u(t_29.f_1, t_59);
}
}
}
r_73 = r_68;
} else {
let mut t_69: Arc<String>;
let mut t_70: Arc<String>;
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
t_69 = k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k32dec7df();
t_70 = __nm_cat(t_69, &*{t_29.f_0});
t_71 = k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k2b9de8a3();
t_72 = __nm_cat(t_70, &*{t_71});
r_73 = Tstrata_types_Result_f07cb818 { v: Arc::new(__nm_Tstrata_types_Result_f07cb818::C1(t_72)) };
}
r_74 = r_73;
}
r_75 = r_74;
}
r_76 = r_75;
} else {
r_76 = k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_kfbeaea9f();
}
r_77 = r_76;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_kaa7b8d5f();
r_77 = k_strata_kernel_json_de_invalid_29ed8c1b_u(a0, t_0);
}
}
}
return r_77;
}

fn k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k13b12924__nm_init() -> Tstrata_types_Result_f07cb818 {
let mut t_0: Tstrata_types_TimeBucketUnit;
t_0 = Tstrata_types_TimeBucketUnit { v: Arc::new(__nm_Tstrata_types_TimeBucketUnit::C2) };
return Tstrata_types_Result_f07cb818 { v: Arc::new(__nm_Tstrata_types_Result_f07cb818::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k13b12924() -> Tstrata_types_Result_f07cb818 { __nm_konst(9558918136778416082u64, "k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k13b12924", k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k13b12924__nm_init) }

fn k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k230c6fd1__nm_init() -> Tstrata_types_Result_f07cb818 {
let mut t_0: Tstrata_types_TimeBucketUnit;
t_0 = Tstrata_types_TimeBucketUnit { v: Arc::new(__nm_Tstrata_types_TimeBucketUnit::C0) };
return Tstrata_types_Result_f07cb818 { v: Arc::new(__nm_Tstrata_types_Result_f07cb818::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k230c6fd1() -> Tstrata_types_Result_f07cb818 { __nm_konst(7958014253282651663u64, "k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k230c6fd1", k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k230c6fd1__nm_init) }

fn k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k2b9de8a3__nm_init() -> Arc<String> {
return Arc::new(String::from("`, expected one of `day`, `week`, `month`"));
}

pub fn k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k2b9de8a3() -> Arc<String> { __nm_konst(17447823505530331604u64, "k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k2b9de8a3", k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k2b9de8a3__nm_init) }

fn k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k32dec7df__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown variant `"));
}

pub fn k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k32dec7df() -> Arc<String> { __nm_konst(591635636104305986u64, "k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k32dec7df", k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k32dec7df__nm_init) }

fn k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k7d763e69__nm_init() -> Arc<String> {
return Arc::new(String::from("month"));
}

pub fn k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k7d763e69() -> Arc<String> { __nm_konst(7989102756862021223u64, "k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k7d763e69", k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k7d763e69__nm_init) }

fn k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k8da385e4__nm_init() -> Arc<String> {
return Arc::new(String::from("unit"));
}

pub fn k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k8da385e4() -> Arc<String> { __nm_konst(6962302015523025039u64, "k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k8da385e4", k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k8da385e4__nm_init) }

fn k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k939e62ee__nm_init() -> Tstrata_types_Result_f07cb818 {
let mut t_0: Tstrata_types_TimeBucketUnit;
t_0 = Tstrata_types_TimeBucketUnit { v: Arc::new(__nm_Tstrata_types_TimeBucketUnit::C1) };
return Tstrata_types_Result_f07cb818 { v: Arc::new(__nm_Tstrata_types_Result_f07cb818::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k939e62ee() -> Tstrata_types_Result_f07cb818 { __nm_konst(8467175496262639502u64, "k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k939e62ee", k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k939e62ee__nm_init) }

fn k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_kaa7b8d5f__nm_init() -> Arc<String> {
return Arc::new(String::from("string or map"));
}

pub fn k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_kaa7b8d5f() -> Arc<String> { __nm_konst(14557182692560805626u64, "k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_kaa7b8d5f", k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_kaa7b8d5f__nm_init) }

fn k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_kc8270e68__nm_init() -> Arc<String> {
return Arc::new(String::from("week"));
}

pub fn k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_kc8270e68() -> Arc<String> { __nm_konst(15384247373856454255u64, "k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_kc8270e68", k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_kc8270e68__nm_init) }

fn k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_kf9a98f73__nm_init() -> Arc<String> {
return Arc::new(String::from("day"));
}

pub fn k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_kf9a98f73() -> Arc<String> { __nm_konst(5556724153623106975u64, "k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_kf9a98f73", k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_kf9a98f73__nm_init) }

fn k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_kfbeaea9f__nm_init() -> Tstrata_types_Result_f07cb818 {
return Tstrata_types_Result_f07cb818 { v: Arc::new(__nm_Tstrata_types_Result_f07cb818::C1(Arc::new(String::from("invalid value: map, expected map with a single key")))) };
}

pub fn k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_kfbeaea9f() -> Tstrata_types_Result_f07cb818 { __nm_konst(12381484763925949253u64, "k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_kfbeaea9f", k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_kfbeaea9f__nm_init) }

pub fn k_strata_kernel_json_de_types_TimeBucket_3c4baba3(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_45844d2c {
let mut r_127: Tstrata_types_Result_45844d2c;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_127 = k_strata_kernel_json_de_types_TimeBucket_3c4baba3_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_50: Tstd_Map_3e2222ea;
v_50 = __f0.clone();
r_127 = k_strata_kernel_json_de_types_TimeBucket_3c4baba3_o1(v_50);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k5d7f86c0();
r_127 = k_strata_kernel_json_de_invalid_ceca99cc_u(a0, t_0);
}
}
}
return r_127;
}

fn k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k07b7905a__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k07b7905a() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(14529330452130692722u64, "k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k07b7905a", k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k07b7905a__nm_init) }

fn k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k1e8ccced__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k1e8ccced() -> Tstd_Option_28373926 { __nm_konst(7828653734833142673u64, "k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k1e8ccced", k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k1e8ccced__nm_init) }

fn k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k291e822b__nm_init() -> Arc<String> {
return Arc::new(String::from("offset_minutes"));
}

pub fn k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k291e822b() -> Arc<String> { __nm_konst(14962851464801077256u64, "k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k291e822b", k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k291e822b__nm_init) }

fn k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k382bc1f4__nm_init() -> Arc<String> {
return Arc::new(String::from("unit"));
}

pub fn k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k382bc1f4() -> Arc<String> { __nm_konst(9522809825797253076u64, "k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k382bc1f4", k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k382bc1f4__nm_init) }

fn k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k5aa1b706__nm_init() -> Tstrata_types_Result_87e562e5 {
let mut t_0: Tstd_Option_960e8fd3;
t_0 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
return Tstrata_types_Result_87e562e5 { v: Arc::new(__nm_Tstrata_types_Result_87e562e5::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k5aa1b706() -> Tstrata_types_Result_87e562e5 { __nm_konst(14110556183253611699u64, "k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k5aa1b706", k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k5aa1b706__nm_init) }

fn k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k5d7f86c0__nm_init() -> Arc<String> {
return Arc::new(String::from("struct TimeBucket"));
}

pub fn k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k5d7f86c0() -> Arc<String> { __nm_konst(8227551288657525502u64, "k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k5d7f86c0", k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k5d7f86c0__nm_init) }

fn k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k72ffb9c9__nm_init() -> Tstrata_types_Result_cb42b998 {
let mut t_0: Tstd_Option_e029f5cd;
t_0 = Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) };
return Tstrata_types_Result_cb42b998 { v: Arc::new(__nm_Tstrata_types_Result_cb42b998::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k72ffb9c9() -> Tstrata_types_Result_cb42b998 { __nm_konst(17467542992696210667u64, "k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k72ffb9c9", k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k72ffb9c9__nm_init) }

fn k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k82463c8c__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k82463c8c() -> Arc<String> { __nm_konst(9229380913827656000u64, "k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k82463c8c", k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k82463c8c__nm_init) }

fn k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k980cf8bc__nm_init() -> Tstrata_types_Result_f07cb818 {
return Tstrata_types_Result_f07cb818 { v: Arc::new(__nm_Tstrata_types_Result_f07cb818::C1(Arc::new(String::from("invalid length 0, expected struct TimeBucket with 3 elements")))) };
}

pub fn k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k980cf8bc() -> Tstrata_types_Result_f07cb818 { __nm_konst(13044923437002421089u64, "k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k980cf8bc", k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k980cf8bc__nm_init) }

fn k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k9cabf425__nm_init() -> Tstd_Option_7abba205 {
return Tstd_Option_7abba205 { v: Arc::new(__nm_Tstd_Option_7abba205::C0) };
}

pub fn k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k9cabf425() -> Tstd_Option_7abba205 { __nm_konst(10478337495310769299u64, "k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k9cabf425", k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k9cabf425__nm_init) }

fn k_strata_kernel_json_de_types_TimeBucket_3c4baba3_kaaeec1ba__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_TimeBucket_3c4baba3_kaaeec1ba() -> Arc<String> { __nm_konst(5588481069714445125u64, "k_strata_kernel_json_de_types_TimeBucket_3c4baba3_kaaeec1ba", k_strata_kernel_json_de_types_TimeBucket_3c4baba3_kaaeec1ba__nm_init) }

fn k_strata_kernel_json_de_types_TimeBucket_3c4baba3_kcf4ace80__nm_init() -> Tstrata_types_Result_f07cb818 {
return Tstrata_types_Result_f07cb818 { v: Arc::new(__nm_Tstrata_types_Result_f07cb818::C1(Arc::new(String::from("missing field `unit`")))) };
}

pub fn k_strata_kernel_json_de_types_TimeBucket_3c4baba3_kcf4ace80() -> Tstrata_types_Result_f07cb818 { __nm_konst(12796842556006684812u64, "k_strata_kernel_json_de_types_TimeBucket_3c4baba3_kcf4ace80", k_strata_kernel_json_de_types_TimeBucket_3c4baba3_kcf4ace80__nm_init) }

fn k_strata_kernel_json_de_types_TimeBucket_3c4baba3_kd01488bb__nm_init() -> Arc<String> {
return Arc::new(String::from("week_start"));
}

pub fn k_strata_kernel_json_de_types_TimeBucket_3c4baba3_kd01488bb() -> Arc<String> { __nm_konst(17879740741713333986u64, "k_strata_kernel_json_de_types_TimeBucket_3c4baba3_kd01488bb", k_strata_kernel_json_de_types_TimeBucket_3c4baba3_kd01488bb__nm_init) }

fn k_strata_kernel_json_de_types_TimeBucket_3c4baba3_kd6d86f8a__nm_init() -> Tstd_Option_78d0d399 {
return Tstd_Option_78d0d399 { v: Arc::new(__nm_Tstd_Option_78d0d399::C0) };
}

pub fn k_strata_kernel_json_de_types_TimeBucket_3c4baba3_kd6d86f8a() -> Tstd_Option_78d0d399 { __nm_konst(6153750907119152050u64, "k_strata_kernel_json_de_types_TimeBucket_3c4baba3_kd6d86f8a", k_strata_kernel_json_de_types_TimeBucket_3c4baba3_kd6d86f8a__nm_init) }

fn k_strata_kernel_json_de_types_TimeBucket_3c4baba3_kdd345997__nm_init() -> Tstd_Option_91fae558 {
return Tstd_Option_91fae558 { v: Arc::new(__nm_Tstd_Option_91fae558::C0) };
}

pub fn k_strata_kernel_json_de_types_TimeBucket_3c4baba3_kdd345997() -> Tstd_Option_91fae558 { __nm_konst(8688039307434207556u64, "k_strata_kernel_json_de_types_TimeBucket_3c4baba3_kdd345997", k_strata_kernel_json_de_types_TimeBucket_3c4baba3_kdd345997__nm_init) }

pub fn k_strata_kernel_json_de_types_TimeBucket_3c4baba3_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_45844d2c {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_f07cb818;
let mut x_15: Tstrata_types_Result_f07cb818;
let mut r_49: Tstrata_types_Result_45844d2c;
let mut r_127: Tstrata_types_Result_45844d2c;
x_8 = __nm_bofu((((v_7.len() as u64)) as u128));
t_9 = Big::S(0i64);
t_10 = __nm_blt(t_9, x_8.clone());
if (t_10) != 0 {
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: Tstrata_types_Json;
t_11 = Big::S(0i64);
t_12 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_11.clone(), Big::S(0i64))) | (__nm_ble(t_12, t_11.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.TimeBucket", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7(t_13);
} else {
r_14 = k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k980cf8bc();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f07cb818::C0(__f0) => {
let mut v_16: Tstrata_types_TimeBucketUnit;
let mut t_17: Big;
let mut t_18: u8;
let mut r_23: Tstrata_types_Result_87e562e5;
let mut x_24: Tstrata_types_Result_87e562e5;
let mut r_47: Tstrata_types_Result_45844d2c;
v_16 = __f0;
t_17 = Big::S(1i64);
t_18 = __nm_blt(t_17, x_8.clone());
if (t_18) != 0 {
let mut t_19: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_4dad7280>;
let mut t_20: Big;
let mut t_21: Big;
let mut t_22: Tstrata_types_Json;
t_19 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_4dad7280 { k_strata_kernel_json_de_i64_43d11b9f(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_4dad7280>) };
t_20 = Big::S(1i64);
t_21 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_20.clone(), Big::S(0i64))) | (__nm_ble(t_21, t_20.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.TimeBucket", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_22 = v_7[__nm_ix(((__nm_btos(t_20)) as u64))].clone();
r_23 = k_strata_kernel_json_de_option_02f3f951_u(t_19, t_22);
} else {
r_23 = k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k5aa1b706();
}
x_24 = r_23;
{ let __nm_s = x_24;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_87e562e5::C0(__f0) => {
let mut v_25: Tstd_Option_960e8fd3;
let mut t_26: Big;
let mut t_27: u8;
let mut r_32: Tstrata_types_Result_cb42b998;
let mut x_33: Tstrata_types_Result_cb42b998;
let mut r_45: Tstrata_types_Result_45844d2c;
v_25 = __f0;
t_26 = Big::S(2i64);
t_27 = __nm_blt(t_26, x_8.clone());
if (t_27) != 0 {
let mut t_28: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_248e2173>;
let mut t_29: Big;
let mut t_30: Big;
let mut t_31: Tstrata_types_Json;
t_28 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_248e2173 { k_strata_kernel_json_de_u32_8630af84(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_248e2173>) };
t_29 = Big::S(2i64);
t_30 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_29.clone(), Big::S(0i64))) | (__nm_ble(t_30, t_29.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.TimeBucket", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_31 = {v_7}[__nm_ix(((__nm_btos(t_29)) as u64))].clone();
r_32 = k_strata_kernel_json_de_option_8dbdf0f4_u(t_28, t_31);
} else {
r_32 = k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k72ffb9c9();
}
x_33 = r_32;
{ let __nm_s = x_33;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cb42b998::C0(__f0) => {
let mut v_34: Tstd_Option_e029f5cd;
let mut t_35: Big;
let mut t_36: u8;
let mut r_43: Tstrata_types_Result_45844d2c;
v_34 = __f0;
t_35 = Big::S(3i64);
t_36 = __nm_blt(t_35, x_8.clone());
if (t_36) != 0 {
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
t_37 = k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k82463c8c();
t_38 = __nm_bdec(x_8);
t_39 = __nm_cat(t_37, &*{t_38});
t_40 = k_strata_kernel_json_de_types_TimeBucket_3c4baba3_kaaeec1ba();
t_41 = __nm_cat(t_39, &*{t_40});
r_43 = Tstrata_types_Result_45844d2c { v: Arc::new(__nm_Tstrata_types_Result_45844d2c::C1(t_41)) };
} else {
let mut t_42: Tstrata_types_TimeBucket;
t_42 = Tstrata_types_TimeBucket { f_0: v_16, f_1: v_25, f_2: v_34 };
r_43 = Tstrata_types_Result_45844d2c { v: Arc::new(__nm_Tstrata_types_Result_45844d2c::C0(t_42)) };
}
r_45 = r_43;
}
__nm_Tstrata_types_Result_cb42b998::C1(__f0) => {
let mut v_44: Arc<String>;
v_44 = __f0;
r_45 = Tstrata_types_Result_45844d2c { v: Arc::new(__nm_Tstrata_types_Result_45844d2c::C1(v_44)) };
}
_ => {
__nm_trap();
}
}
}
r_47 = r_45;
}
__nm_Tstrata_types_Result_87e562e5::C1(__f0) => {
let mut v_46: Arc<String>;
v_46 = __f0;
r_47 = Tstrata_types_Result_45844d2c { v: Arc::new(__nm_Tstrata_types_Result_45844d2c::C1(v_46)) };
}
_ => {
__nm_trap();
}
}
}
r_49 = r_47;
}
__nm_Tstrata_types_Result_f07cb818::C1(__f0) => {
let mut v_48: Arc<String>;
v_48 = __f0;
r_49 = Tstrata_types_Result_45844d2c { v: Arc::new(__nm_Tstrata_types_Result_45844d2c::C1(v_48)) };
}
_ => {
__nm_trap();
}
}
}
r_127 = r_49;
return r_127;
}

pub fn k_strata_kernel_json_de_types_TimeBucket_3c4baba3_o1(mut v_50: Tstd_Map_3e2222ea) -> Tstrata_types_Result_45844d2c {
let mut t_51: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_52: Arc<String>;
let mut t_53: Tstd_Option_3ee93bd4;
let mut r_56: Tstd_Option_7abba205;
let mut x_57: Tstd_Option_7abba205;
let mut t_58: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_59: Arc<String>;
let mut t_60: Tstd_Option_3ee93bd4;
let mut r_64: Tstd_Option_91fae558;
let mut x_65: Tstd_Option_91fae558;
let mut t_66: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_67: Arc<String>;
let mut t_68: Tstd_Option_3ee93bd4;
let mut r_72: Tstd_Option_78d0d399;
let mut x_73: Tstd_Option_78d0d399;
let mut x_74: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_81: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_82: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_89: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_90: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_97: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_98: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_99: Tstd_Option_28373926;
let mut t_100: Tstd_Option_28373926;
let mut t_102: u64;
let mut t_103: u64;
let mut r_126: Tstrata_types_Result_45844d2c;
let mut r_127: Tstrata_types_Result_45844d2c;
t_51 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_52 = k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k382bc1f4();
t_53 = k_std_map_get_a108ffd7_u(t_51, v_50.clone(), t_52);
{ let __nm_s = t_53;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_56 = k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k9cabf425();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_54: Tstrata_types_Json;
let mut t_55: Tstrata_types_Result_f07cb818;
v_54 = __f0;
t_55 = k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7(v_54);
r_56 = Tstd_Option_7abba205 { v: Arc::new(__nm_Tstd_Option_7abba205::C1(t_55)) };
}
_ => {
__nm_trap();
}
}
}
x_57 = r_56;
t_58 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_59 = k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k291e822b();
t_60 = k_std_map_get_a108ffd7_u(t_58, v_50.clone(), t_59);
{ let __nm_s = t_60;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_64 = k_strata_kernel_json_de_types_TimeBucket_3c4baba3_kdd345997();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_61: Tstrata_types_Json;
let mut t_62: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_4dad7280>;
let mut t_63: Tstrata_types_Result_87e562e5;
v_61 = __f0;
t_62 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_4dad7280 { k_strata_kernel_json_de_i64_43d11b9f(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_4dad7280>) };
t_63 = k_strata_kernel_json_de_option_02f3f951_u(t_62, v_61);
r_64 = Tstd_Option_91fae558 { v: Arc::new(__nm_Tstd_Option_91fae558::C1(t_63)) };
}
_ => {
__nm_trap();
}
}
}
x_65 = r_64;
t_66 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_67 = k_strata_kernel_json_de_types_TimeBucket_3c4baba3_kd01488bb();
t_68 = k_std_map_get_a108ffd7_u(t_66, v_50, t_67);
{ let __nm_s = t_68;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_72 = k_strata_kernel_json_de_types_TimeBucket_3c4baba3_kd6d86f8a();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_69: Tstrata_types_Json;
let mut t_70: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_248e2173>;
let mut t_71: Tstrata_types_Result_cb42b998;
v_69 = __f0;
t_70 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_248e2173 { k_strata_kernel_json_de_u32_8630af84(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_248e2173>) };
t_71 = k_strata_kernel_json_de_option_8dbdf0f4_u(t_70, v_69);
r_72 = Tstd_Option_78d0d399 { v: Arc::new(__nm_Tstd_Option_78d0d399::C1(t_71)) };
}
_ => {
__nm_trap();
}
}
}
x_73 = r_72;
x_74 = k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k07b7905a();
{ let __nm_s = x_57.clone();
match &*__nm_s.v {
__nm_Tstd_Option_7abba205::C0 => {
r_81 = x_74;
}
__nm_Tstd_Option_7abba205::C1(__f0) => {
let mut v_75: Tstrata_types_Result_f07cb818;
let mut r_80: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_75 = __f0.clone();
{ let __nm_s = v_75;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f07cb818::C0(__f0) => {
r_80 = x_74;
}
__nm_Tstrata_types_Result_f07cb818::C1(__f0) => {
let mut v_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Tstd_Tuple2_c93ae201;
v_77 = __f0;
t_78 = k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k382bc1f4();
t_79 = Tstd_Tuple2_c93ae201 { f_0: t_78, f_1: v_77 };
r_80 = { let mut __t = x_74; let __v = t_79; __nm_push("strata.kernel.json.de.types.TimeBucket", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_81 = r_80;
}
_ => {
__nm_trap();
}
}
}
x_82 = r_81;
{ let __nm_s = x_65.clone();
match &*__nm_s.v {
__nm_Tstd_Option_91fae558::C0 => {
r_89 = x_82;
}
__nm_Tstd_Option_91fae558::C1(__f0) => {
let mut v_83: Tstrata_types_Result_87e562e5;
let mut r_88: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_83 = __f0.clone();
{ let __nm_s = v_83;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_87e562e5::C0(__f0) => {
r_88 = x_82;
}
__nm_Tstrata_types_Result_87e562e5::C1(__f0) => {
let mut v_85: Arc<String>;
let mut t_86: Arc<String>;
let mut t_87: Tstd_Tuple2_c93ae201;
v_85 = __f0;
t_86 = k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k291e822b();
t_87 = Tstd_Tuple2_c93ae201 { f_0: t_86, f_1: v_85 };
r_88 = { let mut __t = x_82; let __v = t_87; __nm_push("strata.kernel.json.de.types.TimeBucket", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_89 = r_88;
}
_ => {
__nm_trap();
}
}
}
x_90 = r_89;
{ let __nm_s = x_73.clone();
match &*__nm_s.v {
__nm_Tstd_Option_78d0d399::C0 => {
r_97 = x_90;
}
__nm_Tstd_Option_78d0d399::C1(__f0) => {
let mut v_91: Tstrata_types_Result_cb42b998;
let mut r_96: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_91 = __f0.clone();
{ let __nm_s = v_91;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cb42b998::C0(__f0) => {
r_96 = x_90;
}
__nm_Tstrata_types_Result_cb42b998::C1(__f0) => {
let mut v_93: Arc<String>;
let mut t_94: Arc<String>;
let mut t_95: Tstd_Tuple2_c93ae201;
v_93 = __f0;
t_94 = k_strata_kernel_json_de_types_TimeBucket_3c4baba3_kd01488bb();
t_95 = Tstd_Tuple2_c93ae201 { f_0: t_94, f_1: v_93 };
r_96 = { let mut __t = x_90; let __v = t_95; __nm_push("strata.kernel.json.de.types.TimeBucket", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_97 = r_96;
}
_ => {
__nm_trap();
}
}
}
x_98 = r_97;
t_99 = k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k1e8ccced();
t_100 = t_99;
t_102 = 0u64;
t_103 = (x_98.len() as u64);
'l_L_104: loop {
__nm_tick("strata.kernel.json.de.types.TimeBucket");
let mut t_101: Tstd_Tuple2_c93ae201;
let mut r_108: Tstd_Option_28373926;
if ((((t_102) >= (t_103)) as u8)) != 0 {
break 'l_L_104;
} else {
}
t_101 = x_98[__nm_ix(t_102)].clone();
{ let __nm_s = t_100.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_108 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_101)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_105: Tstd_Tuple2_c93ae201;
let mut t_106: u8;
let mut r_107: Tstd_Option_28373926;
v_105 = __f0.clone();
t_106 = __nm_slt(&*{t_101.f_0.clone()}, &*{v_105.f_0});
if (t_106) != 0 {
r_107 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_101)) };
} else {
r_107 = t_100;
}
r_108 = r_107;
}
_ => {
__nm_trap();
}
}
}
t_100 = r_108;
t_102 = (t_102).wrapping_add(1u64);
}
{ let __nm_s = t_100;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_110: Tstrata_types_Result_f07cb818;
let mut r_124: Tstrata_types_Result_45844d2c;
{ let __nm_s = x_57;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7abba205::C0 => {
r_110 = k_strata_kernel_json_de_types_TimeBucket_3c4baba3_kcf4ace80();
}
__nm_Tstd_Option_7abba205::C1(__f0) => {
let mut v_109: Tstrata_types_Result_f07cb818;
v_109 = __f0;
r_110 = v_109;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_110;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f07cb818::C0(__f0) => {
let mut v_111: Tstrata_types_TimeBucketUnit;
let mut r_113: Tstrata_types_Result_87e562e5;
let mut r_122: Tstrata_types_Result_45844d2c;
v_111 = __f0;
{ let __nm_s = x_65;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_91fae558::C0 => {
r_113 = k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k5aa1b706();
}
__nm_Tstd_Option_91fae558::C1(__f0) => {
let mut v_112: Tstrata_types_Result_87e562e5;
v_112 = __f0;
r_113 = v_112;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_113;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_87e562e5::C0(__f0) => {
let mut v_114: Tstd_Option_960e8fd3;
let mut r_116: Tstrata_types_Result_cb42b998;
let mut r_120: Tstrata_types_Result_45844d2c;
v_114 = __f0;
{ let __nm_s = x_73;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_78d0d399::C0 => {
r_116 = k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k72ffb9c9();
}
__nm_Tstd_Option_78d0d399::C1(__f0) => {
let mut v_115: Tstrata_types_Result_cb42b998;
v_115 = __f0;
r_116 = v_115;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_116;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cb42b998::C0(__f0) => {
let mut v_117: Tstd_Option_e029f5cd;
let mut t_118: Tstrata_types_TimeBucket;
v_117 = __f0;
t_118 = Tstrata_types_TimeBucket { f_0: v_111, f_1: v_114, f_2: v_117 };
r_120 = Tstrata_types_Result_45844d2c { v: Arc::new(__nm_Tstrata_types_Result_45844d2c::C0(t_118)) };
}
__nm_Tstrata_types_Result_cb42b998::C1(__f0) => {
let mut v_119: Arc<String>;
v_119 = __f0;
r_120 = Tstrata_types_Result_45844d2c { v: Arc::new(__nm_Tstrata_types_Result_45844d2c::C1(v_119)) };
}
_ => {
__nm_trap();
}
}
}
r_122 = r_120;
}
__nm_Tstrata_types_Result_87e562e5::C1(__f0) => {
let mut v_121: Arc<String>;
v_121 = __f0;
r_122 = Tstrata_types_Result_45844d2c { v: Arc::new(__nm_Tstrata_types_Result_45844d2c::C1(v_121)) };
}
_ => {
__nm_trap();
}
}
}
r_124 = r_122;
}
__nm_Tstrata_types_Result_f07cb818::C1(__f0) => {
let mut v_123: Arc<String>;
v_123 = __f0;
r_124 = Tstrata_types_Result_45844d2c { v: Arc::new(__nm_Tstrata_types_Result_45844d2c::C1(v_123)) };
}
_ => {
__nm_trap();
}
}
}
r_126 = r_124;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_125: Tstd_Tuple2_c93ae201;
v_125 = __f0;
r_126 = Tstrata_types_Result_45844d2c { v: Arc::new(__nm_Tstrata_types_Result_45844d2c::C1(v_125.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_127 = r_126;
return r_127;
}

pub fn k_strata_kernel_json_de_types_TreeDef_c0077f48(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_f2ce7847 {
let mut r_123: Tstrata_types_Result_f2ce7847;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_123 = k_strata_kernel_json_de_types_TreeDef_c0077f48_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_48: Tstd_Map_3e2222ea;
v_48 = __f0.clone();
r_123 = k_strata_kernel_json_de_types_TreeDef_c0077f48_o1(v_48);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_TreeDef_c0077f48_k91ec0770();
r_123 = k_strata_kernel_json_de_invalid_def0188d_u(a0, t_0);
}
}
}
return r_123;
}

fn k_strata_kernel_json_de_types_TreeDef_c0077f48_k003890fa__nm_init() -> Tstd_Option_9b2c1158 {
return Tstd_Option_9b2c1158 { v: Arc::new(__nm_Tstd_Option_9b2c1158::C0) };
}

pub fn k_strata_kernel_json_de_types_TreeDef_c0077f48_k003890fa() -> Tstd_Option_9b2c1158 { __nm_konst(1572925291087589485u64, "k_strata_kernel_json_de_types_TreeDef_c0077f48_k003890fa", k_strata_kernel_json_de_types_TreeDef_c0077f48_k003890fa__nm_init) }

fn k_strata_kernel_json_de_types_TreeDef_c0077f48_k0f676325__nm_init() -> Arc<String> {
return Arc::new(String::from("root"));
}

pub fn k_strata_kernel_json_de_types_TreeDef_c0077f48_k0f676325() -> Arc<String> { __nm_konst(16510039492729231125u64, "k_strata_kernel_json_de_types_TreeDef_c0077f48_k0f676325", k_strata_kernel_json_de_types_TreeDef_c0077f48_k0f676325__nm_init) }

fn k_strata_kernel_json_de_types_TreeDef_c0077f48_k1860b4be__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_TreeDef_c0077f48_k1860b4be() -> Tstd_Option_28373926 { __nm_konst(1228621775703221048u64, "k_strata_kernel_json_de_types_TreeDef_c0077f48_k1860b4be", k_strata_kernel_json_de_types_TreeDef_c0077f48_k1860b4be__nm_init) }

fn k_strata_kernel_json_de_types_TreeDef_c0077f48_k2dded1b6__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("invalid length 1, expected struct TreeDef with 3 elements")))) };
}

pub fn k_strata_kernel_json_de_types_TreeDef_c0077f48_k2dded1b6() -> Tstrata_types_Result_bf59562b { __nm_konst(2395390873459171639u64, "k_strata_kernel_json_de_types_TreeDef_c0077f48_k2dded1b6", k_strata_kernel_json_de_types_TreeDef_c0077f48_k2dded1b6__nm_init) }

fn k_strata_kernel_json_de_types_TreeDef_c0077f48_k419c0833__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_TreeDef_c0077f48_k419c0833() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(2005943811942798620u64, "k_strata_kernel_json_de_types_TreeDef_c0077f48_k419c0833", k_strata_kernel_json_de_types_TreeDef_c0077f48_k419c0833__nm_init) }

fn k_strata_kernel_json_de_types_TreeDef_c0077f48_k4aba0cbb__nm_init() -> Tstd_Option_f2e77094 {
return Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C0) };
}

pub fn k_strata_kernel_json_de_types_TreeDef_c0077f48_k4aba0cbb() -> Tstd_Option_f2e77094 { __nm_konst(7868713763621944272u64, "k_strata_kernel_json_de_types_TreeDef_c0077f48_k4aba0cbb", k_strata_kernel_json_de_types_TreeDef_c0077f48_k4aba0cbb__nm_init) }

fn k_strata_kernel_json_de_types_TreeDef_c0077f48_k5f67052c__nm_init() -> Arc<String> {
return Arc::new(String::from("max_depth"));
}

pub fn k_strata_kernel_json_de_types_TreeDef_c0077f48_k5f67052c() -> Arc<String> { __nm_konst(17660901500514163862u64, "k_strata_kernel_json_de_types_TreeDef_c0077f48_k5f67052c", k_strata_kernel_json_de_types_TreeDef_c0077f48_k5f67052c__nm_init) }

fn k_strata_kernel_json_de_types_TreeDef_c0077f48_k8e5bd7b6__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `via`")))) };
}

pub fn k_strata_kernel_json_de_types_TreeDef_c0077f48_k8e5bd7b6() -> Tstrata_types_Result_bf59562b { __nm_konst(10872667282082232746u64, "k_strata_kernel_json_de_types_TreeDef_c0077f48_k8e5bd7b6", k_strata_kernel_json_de_types_TreeDef_c0077f48_k8e5bd7b6__nm_init) }

fn k_strata_kernel_json_de_types_TreeDef_c0077f48_k8ed1ed24__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_TreeDef_c0077f48_k8ed1ed24() -> Arc<String> { __nm_konst(14170522252496537811u64, "k_strata_kernel_json_de_types_TreeDef_c0077f48_k8ed1ed24", k_strata_kernel_json_de_types_TreeDef_c0077f48_k8ed1ed24__nm_init) }

fn k_strata_kernel_json_de_types_TreeDef_c0077f48_k91ec0770__nm_init() -> Arc<String> {
return Arc::new(String::from("struct TreeDef"));
}

pub fn k_strata_kernel_json_de_types_TreeDef_c0077f48_k91ec0770() -> Arc<String> { __nm_konst(1703048651278354921u64, "k_strata_kernel_json_de_types_TreeDef_c0077f48_k91ec0770", k_strata_kernel_json_de_types_TreeDef_c0077f48_k91ec0770__nm_init) }

fn k_strata_kernel_json_de_types_TreeDef_c0077f48_kaf433a2b__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("invalid length 0, expected struct TreeDef with 3 elements")))) };
}

pub fn k_strata_kernel_json_de_types_TreeDef_c0077f48_kaf433a2b() -> Tstrata_types_Result_bf59562b { __nm_konst(4172839737723179010u64, "k_strata_kernel_json_de_types_TreeDef_c0077f48_kaf433a2b", k_strata_kernel_json_de_types_TreeDef_c0077f48_kaf433a2b__nm_init) }

fn k_strata_kernel_json_de_types_TreeDef_c0077f48_kb5db17e0__nm_init() -> Tstrata_types_Result_248e2173 {
return Tstrata_types_Result_248e2173 { v: Arc::new(__nm_Tstrata_types_Result_248e2173::C1(Arc::new(String::from("missing field `max_depth`")))) };
}

pub fn k_strata_kernel_json_de_types_TreeDef_c0077f48_kb5db17e0() -> Tstrata_types_Result_248e2173 { __nm_konst(12102640272567315114u64, "k_strata_kernel_json_de_types_TreeDef_c0077f48_kb5db17e0", k_strata_kernel_json_de_types_TreeDef_c0077f48_kb5db17e0__nm_init) }

fn k_strata_kernel_json_de_types_TreeDef_c0077f48_kc809a2e3__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_TreeDef_c0077f48_kc809a2e3() -> Arc<String> { __nm_konst(577612211078760744u64, "k_strata_kernel_json_de_types_TreeDef_c0077f48_kc809a2e3", k_strata_kernel_json_de_types_TreeDef_c0077f48_kc809a2e3__nm_init) }

fn k_strata_kernel_json_de_types_TreeDef_c0077f48_kd66acae3__nm_init() -> Tstrata_types_Result_248e2173 {
return Tstrata_types_Result_248e2173 { v: Arc::new(__nm_Tstrata_types_Result_248e2173::C1(Arc::new(String::from("invalid length 2, expected struct TreeDef with 3 elements")))) };
}

pub fn k_strata_kernel_json_de_types_TreeDef_c0077f48_kd66acae3() -> Tstrata_types_Result_248e2173 { __nm_konst(3471311606312220257u64, "k_strata_kernel_json_de_types_TreeDef_c0077f48_kd66acae3", k_strata_kernel_json_de_types_TreeDef_c0077f48_kd66acae3__nm_init) }

fn k_strata_kernel_json_de_types_TreeDef_c0077f48_kdf16d699__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `root`")))) };
}

pub fn k_strata_kernel_json_de_types_TreeDef_c0077f48_kdf16d699() -> Tstrata_types_Result_bf59562b { __nm_konst(16572513812239845336u64, "k_strata_kernel_json_de_types_TreeDef_c0077f48_kdf16d699", k_strata_kernel_json_de_types_TreeDef_c0077f48_kdf16d699__nm_init) }

fn k_strata_kernel_json_de_types_TreeDef_c0077f48_kf95effe3__nm_init() -> Arc<String> {
return Arc::new(String::from("via"));
}

pub fn k_strata_kernel_json_de_types_TreeDef_c0077f48_kf95effe3() -> Arc<String> { __nm_konst(16477404596733996466u64, "k_strata_kernel_json_de_types_TreeDef_c0077f48_kf95effe3", k_strata_kernel_json_de_types_TreeDef_c0077f48_kf95effe3__nm_init) }

pub fn k_strata_kernel_json_de_types_TreeDef_c0077f48_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_f2ce7847 {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_bf59562b;
let mut x_15: Tstrata_types_Result_bf59562b;
let mut r_47: Tstrata_types_Result_f2ce7847;
let mut r_123: Tstrata_types_Result_f2ce7847;
x_8 = __nm_bofu((((v_7.len() as u64)) as u128));
t_9 = Big::S(0i64);
t_10 = __nm_blt(t_9, x_8.clone());
if (t_10) != 0 {
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: Tstrata_types_Json;
t_11 = Big::S(0i64);
t_12 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_11.clone(), Big::S(0i64))) | (__nm_ble(t_12, t_11.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.TreeDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_str_172dcb3a(t_13);
} else {
r_14 = k_strata_kernel_json_de_types_TreeDef_c0077f48_kaf433a2b();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_16: Arc<String>;
let mut t_17: Big;
let mut t_18: u8;
let mut r_22: Tstrata_types_Result_bf59562b;
let mut x_23: Tstrata_types_Result_bf59562b;
let mut r_45: Tstrata_types_Result_f2ce7847;
v_16 = __f0;
t_17 = Big::S(1i64);
t_18 = __nm_blt(t_17, x_8.clone());
if (t_18) != 0 {
let mut t_19: Big;
let mut t_20: Big;
let mut t_21: Tstrata_types_Json;
t_19 = Big::S(1i64);
t_20 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_19.clone(), Big::S(0i64))) | (__nm_ble(t_20, t_19.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.TreeDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_21 = v_7[__nm_ix(((__nm_btos(t_19)) as u64))].clone();
r_22 = k_strata_kernel_json_de_str_172dcb3a(t_21);
} else {
r_22 = k_strata_kernel_json_de_types_TreeDef_c0077f48_k2dded1b6();
}
x_23 = r_22;
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_24: Arc<String>;
let mut t_25: Big;
let mut t_26: u8;
let mut r_30: Tstrata_types_Result_248e2173;
let mut x_31: Tstrata_types_Result_248e2173;
let mut r_43: Tstrata_types_Result_f2ce7847;
v_24 = __f0;
t_25 = Big::S(2i64);
t_26 = __nm_blt(t_25, x_8.clone());
if (t_26) != 0 {
let mut t_27: Big;
let mut t_28: Big;
let mut t_29: Tstrata_types_Json;
t_27 = Big::S(2i64);
t_28 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_27.clone(), Big::S(0i64))) | (__nm_ble(t_28, t_27.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.TreeDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_29 = {v_7}[__nm_ix(((__nm_btos(t_27)) as u64))].clone();
r_30 = k_strata_kernel_json_de_u32_8630af84(t_29);
} else {
r_30 = k_strata_kernel_json_de_types_TreeDef_c0077f48_kd66acae3();
}
x_31 = r_30;
{ let __nm_s = x_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_248e2173::C0(__f0) => {
let mut v_32: u32;
let mut t_33: Big;
let mut t_34: u8;
let mut r_41: Tstrata_types_Result_f2ce7847;
v_32 = __f0;
t_33 = Big::S(3i64);
t_34 = __nm_blt(t_33, x_8.clone());
if (t_34) != 0 {
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
t_35 = k_strata_kernel_json_de_types_TreeDef_c0077f48_kc809a2e3();
t_36 = __nm_bdec(x_8);
t_37 = __nm_cat(t_35, &*{t_36});
t_38 = k_strata_kernel_json_de_types_TreeDef_c0077f48_k8ed1ed24();
t_39 = __nm_cat(t_37, &*{t_38});
r_41 = Tstrata_types_Result_f2ce7847 { v: Arc::new(__nm_Tstrata_types_Result_f2ce7847::C1(t_39)) };
} else {
let mut t_40: Tstrata_types_TreeDef;
t_40 = Tstrata_types_TreeDef { f_0: v_16, f_1: v_24, f_2: v_32 };
r_41 = Tstrata_types_Result_f2ce7847 { v: Arc::new(__nm_Tstrata_types_Result_f2ce7847::C0(t_40)) };
}
r_43 = r_41;
}
__nm_Tstrata_types_Result_248e2173::C1(__f0) => {
let mut v_42: Arc<String>;
v_42 = __f0;
r_43 = Tstrata_types_Result_f2ce7847 { v: Arc::new(__nm_Tstrata_types_Result_f2ce7847::C1(v_42)) };
}
_ => {
__nm_trap();
}
}
}
r_45 = r_43;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_44: Arc<String>;
v_44 = __f0;
r_45 = Tstrata_types_Result_f2ce7847 { v: Arc::new(__nm_Tstrata_types_Result_f2ce7847::C1(v_44)) };
}
_ => {
__nm_trap();
}
}
}
r_47 = r_45;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_46: Arc<String>;
v_46 = __f0;
r_47 = Tstrata_types_Result_f2ce7847 { v: Arc::new(__nm_Tstrata_types_Result_f2ce7847::C1(v_46)) };
}
_ => {
__nm_trap();
}
}
}
r_123 = r_47;
return r_123;
}

pub fn k_strata_kernel_json_de_types_TreeDef_c0077f48_o1(mut v_48: Tstd_Map_3e2222ea) -> Tstrata_types_Result_f2ce7847 {
let mut t_49: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_50: Arc<String>;
let mut t_51: Tstd_Option_3ee93bd4;
let mut r_54: Tstd_Option_f2e77094;
let mut x_55: Tstd_Option_f2e77094;
let mut t_56: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_57: Arc<String>;
let mut t_58: Tstd_Option_3ee93bd4;
let mut r_61: Tstd_Option_f2e77094;
let mut x_62: Tstd_Option_f2e77094;
let mut t_63: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_64: Arc<String>;
let mut t_65: Tstd_Option_3ee93bd4;
let mut r_68: Tstd_Option_9b2c1158;
let mut x_69: Tstd_Option_9b2c1158;
let mut x_70: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_77: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_78: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_85: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_86: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_93: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_94: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_95: Tstd_Option_28373926;
let mut t_96: Tstd_Option_28373926;
let mut t_98: u64;
let mut t_99: u64;
let mut r_122: Tstrata_types_Result_f2ce7847;
let mut r_123: Tstrata_types_Result_f2ce7847;
t_49 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_50 = k_strata_kernel_json_de_types_TreeDef_c0077f48_kf95effe3();
t_51 = k_std_map_get_a108ffd7_u(t_49, v_48.clone(), t_50);
{ let __nm_s = t_51;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_54 = k_strata_kernel_json_de_types_TreeDef_c0077f48_k4aba0cbb();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_52: Tstrata_types_Json;
let mut t_53: Tstrata_types_Result_bf59562b;
v_52 = __f0;
t_53 = k_strata_kernel_json_de_str_172dcb3a(v_52);
r_54 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_53)) };
}
_ => {
__nm_trap();
}
}
}
x_55 = r_54;
t_56 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_57 = k_strata_kernel_json_de_types_TreeDef_c0077f48_k0f676325();
t_58 = k_std_map_get_a108ffd7_u(t_56, v_48.clone(), t_57);
{ let __nm_s = t_58;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_61 = k_strata_kernel_json_de_types_TreeDef_c0077f48_k4aba0cbb();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_59: Tstrata_types_Json;
let mut t_60: Tstrata_types_Result_bf59562b;
v_59 = __f0;
t_60 = k_strata_kernel_json_de_str_172dcb3a(v_59);
r_61 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_60)) };
}
_ => {
__nm_trap();
}
}
}
x_62 = r_61;
t_63 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_64 = k_strata_kernel_json_de_types_TreeDef_c0077f48_k5f67052c();
t_65 = k_std_map_get_a108ffd7_u(t_63, v_48, t_64);
{ let __nm_s = t_65;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_68 = k_strata_kernel_json_de_types_TreeDef_c0077f48_k003890fa();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_66: Tstrata_types_Json;
let mut t_67: Tstrata_types_Result_248e2173;
v_66 = __f0;
t_67 = k_strata_kernel_json_de_u32_8630af84(v_66);
r_68 = Tstd_Option_9b2c1158 { v: Arc::new(__nm_Tstd_Option_9b2c1158::C1(t_67)) };
}
_ => {
__nm_trap();
}
}
}
x_69 = r_68;
x_70 = k_strata_kernel_json_de_types_TreeDef_c0077f48_k419c0833();
{ let __nm_s = x_55.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_77 = x_70;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_71: Tstrata_types_Result_bf59562b;
let mut r_76: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_71 = __f0.clone();
{ let __nm_s = v_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_76 = x_70;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Tstd_Tuple2_c93ae201;
v_73 = __f0;
t_74 = k_strata_kernel_json_de_types_TreeDef_c0077f48_kf95effe3();
t_75 = Tstd_Tuple2_c93ae201 { f_0: t_74, f_1: v_73 };
r_76 = { let mut __t = x_70; let __v = t_75; __nm_push("strata.kernel.json.de.types.TreeDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_77 = r_76;
}
_ => {
__nm_trap();
}
}
}
x_78 = r_77;
{ let __nm_s = x_62.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_85 = x_78;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_79: Tstrata_types_Result_bf59562b;
let mut r_84: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_79 = __f0.clone();
{ let __nm_s = v_79;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_84 = x_78;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Tstd_Tuple2_c93ae201;
v_81 = __f0;
t_82 = k_strata_kernel_json_de_types_TreeDef_c0077f48_k0f676325();
t_83 = Tstd_Tuple2_c93ae201 { f_0: t_82, f_1: v_81 };
r_84 = { let mut __t = x_78; let __v = t_83; __nm_push("strata.kernel.json.de.types.TreeDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_85 = r_84;
}
_ => {
__nm_trap();
}
}
}
x_86 = r_85;
{ let __nm_s = x_69.clone();
match &*__nm_s.v {
__nm_Tstd_Option_9b2c1158::C0 => {
r_93 = x_86;
}
__nm_Tstd_Option_9b2c1158::C1(__f0) => {
let mut v_87: Tstrata_types_Result_248e2173;
let mut r_92: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_87 = __f0.clone();
{ let __nm_s = v_87;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_248e2173::C0(__f0) => {
r_92 = x_86;
}
__nm_Tstrata_types_Result_248e2173::C1(__f0) => {
let mut v_89: Arc<String>;
let mut t_90: Arc<String>;
let mut t_91: Tstd_Tuple2_c93ae201;
v_89 = __f0;
t_90 = k_strata_kernel_json_de_types_TreeDef_c0077f48_k5f67052c();
t_91 = Tstd_Tuple2_c93ae201 { f_0: t_90, f_1: v_89 };
r_92 = { let mut __t = x_86; let __v = t_91; __nm_push("strata.kernel.json.de.types.TreeDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_93 = r_92;
}
_ => {
__nm_trap();
}
}
}
x_94 = r_93;
t_95 = k_strata_kernel_json_de_types_TreeDef_c0077f48_k1860b4be();
t_96 = t_95;
t_98 = 0u64;
t_99 = (x_94.len() as u64);
'l_L_100: loop {
__nm_tick("strata.kernel.json.de.types.TreeDef");
let mut t_97: Tstd_Tuple2_c93ae201;
let mut r_104: Tstd_Option_28373926;
if ((((t_98) >= (t_99)) as u8)) != 0 {
break 'l_L_100;
} else {
}
t_97 = x_94[__nm_ix(t_98)].clone();
{ let __nm_s = t_96.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_104 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_97)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_101: Tstd_Tuple2_c93ae201;
let mut t_102: u8;
let mut r_103: Tstd_Option_28373926;
v_101 = __f0.clone();
t_102 = __nm_slt(&*{t_97.f_0.clone()}, &*{v_101.f_0});
if (t_102) != 0 {
r_103 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_97)) };
} else {
r_103 = t_96;
}
r_104 = r_103;
}
_ => {
__nm_trap();
}
}
}
t_96 = r_104;
t_98 = (t_98).wrapping_add(1u64);
}
{ let __nm_s = t_96;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_106: Tstrata_types_Result_bf59562b;
let mut r_120: Tstrata_types_Result_f2ce7847;
{ let __nm_s = x_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_106 = k_strata_kernel_json_de_types_TreeDef_c0077f48_k8e5bd7b6();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_105: Tstrata_types_Result_bf59562b;
v_105 = __f0;
r_106 = v_105;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_106;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_107: Arc<String>;
let mut r_109: Tstrata_types_Result_bf59562b;
let mut r_118: Tstrata_types_Result_f2ce7847;
v_107 = __f0;
{ let __nm_s = x_62;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_109 = k_strata_kernel_json_de_types_TreeDef_c0077f48_kdf16d699();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_108: Tstrata_types_Result_bf59562b;
v_108 = __f0;
r_109 = v_108;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_109;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_110: Arc<String>;
let mut r_112: Tstrata_types_Result_248e2173;
let mut r_116: Tstrata_types_Result_f2ce7847;
v_110 = __f0;
{ let __nm_s = x_69;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9b2c1158::C0 => {
r_112 = k_strata_kernel_json_de_types_TreeDef_c0077f48_kb5db17e0();
}
__nm_Tstd_Option_9b2c1158::C1(__f0) => {
let mut v_111: Tstrata_types_Result_248e2173;
v_111 = __f0;
r_112 = v_111;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_112;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_248e2173::C0(__f0) => {
let mut v_113: u32;
let mut t_114: Tstrata_types_TreeDef;
v_113 = __f0;
t_114 = Tstrata_types_TreeDef { f_0: v_107, f_1: v_110, f_2: v_113 };
r_116 = Tstrata_types_Result_f2ce7847 { v: Arc::new(__nm_Tstrata_types_Result_f2ce7847::C0(t_114)) };
}
__nm_Tstrata_types_Result_248e2173::C1(__f0) => {
let mut v_115: Arc<String>;
v_115 = __f0;
r_116 = Tstrata_types_Result_f2ce7847 { v: Arc::new(__nm_Tstrata_types_Result_f2ce7847::C1(v_115)) };
}
_ => {
__nm_trap();
}
}
}
r_118 = r_116;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_117: Arc<String>;
v_117 = __f0;
r_118 = Tstrata_types_Result_f2ce7847 { v: Arc::new(__nm_Tstrata_types_Result_f2ce7847::C1(v_117)) };
}
_ => {
__nm_trap();
}
}
}
r_120 = r_118;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_119: Arc<String>;
v_119 = __f0;
r_120 = Tstrata_types_Result_f2ce7847 { v: Arc::new(__nm_Tstrata_types_Result_f2ce7847::C1(v_119)) };
}
_ => {
__nm_trap();
}
}
}
r_122 = r_120;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_121: Tstd_Tuple2_c93ae201;
v_121 = __f0;
r_122 = Tstrata_types_Result_f2ce7847 { v: Arc::new(__nm_Tstrata_types_Result_f2ce7847::C1(v_121.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_123 = r_122;
return r_123;
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_f16f18d7 {
let mut r_347: Tstrata_types_Result_f16f18d7;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_347 = k_strata_kernel_json_de_types_UiAction_ca0344ca_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_125: Tstd_Map_3e2222ea;
v_125 = __f0.clone();
r_347 = k_strata_kernel_json_de_types_UiAction_ca0344ca_o5(v_125);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_UiAction_ca0344ca_k9da792a1();
r_347 = k_strata_kernel_json_de_invalid_6f7debe0_u(a0, t_0);
}
}
}
return r_347;
}

fn k_strata_kernel_json_de_types_UiAction_ca0344ca_k0454e09a__nm_init() -> Arc<String> {
return Arc::new(String::from("screen"));
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_k0454e09a() -> Arc<String> { __nm_konst(12754069434689577055u64, "k_strata_kernel_json_de_types_UiAction_ca0344ca_k0454e09a", k_strata_kernel_json_de_types_UiAction_ca0344ca_k0454e09a__nm_init) }

fn k_strata_kernel_json_de_types_UiAction_ca0344ca_k083807a3__nm_init() -> Arc<String> {
return Arc::new(String::from("operation"));
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_k083807a3() -> Arc<String> { __nm_konst(9179148661855780045u64, "k_strata_kernel_json_de_types_UiAction_ca0344ca_k083807a3", k_strata_kernel_json_de_types_UiAction_ca0344ca_k083807a3__nm_init) }

fn k_strata_kernel_json_de_types_UiAction_ca0344ca_k0bae9917__nm_init() -> Tstrata_types_Result_142da949 {
return Tstrata_types_Result_142da949 { v: Arc::new(__nm_Tstrata_types_Result_142da949::C1(Arc::new(String::from("missing field `on_error`")))) };
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_k0bae9917() -> Tstrata_types_Result_142da949 { __nm_konst(9611671411959055674u64, "k_strata_kernel_json_de_types_UiAction_ca0344ca_k0bae9917", k_strata_kernel_json_de_types_UiAction_ca0344ca_k0bae9917__nm_init) }

fn k_strata_kernel_json_de_types_UiAction_ca0344ca_k0da48fac__nm_init() -> Arc<String> {
return Arc::new(String::from("when_refused"));
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_k0da48fac() -> Arc<String> { __nm_konst(12423756334107103481u64, "k_strata_kernel_json_de_types_UiAction_ca0344ca_k0da48fac", k_strata_kernel_json_de_types_UiAction_ca0344ca_k0da48fac__nm_init) }

fn k_strata_kernel_json_de_types_UiAction_ca0344ca_k12686f72__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("invalid length 1, expected struct UiAction with 10 elements")))) };
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_k12686f72() -> Tstrata_types_Result_bf59562b { __nm_konst(9561871885442396930u64, "k_strata_kernel_json_de_types_UiAction_ca0344ca_k12686f72", k_strata_kernel_json_de_types_UiAction_ca0344ca_k12686f72__nm_init) }

fn k_strata_kernel_json_de_types_UiAction_ca0344ca_k172c09e6__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("invalid length 0, expected struct UiAction with 10 elements")))) };
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_k172c09e6() -> Tstrata_types_Result_bf59562b { __nm_konst(10814183759958682044u64, "k_strata_kernel_json_de_types_UiAction_ca0344ca_k172c09e6", k_strata_kernel_json_de_types_UiAction_ca0344ca_k172c09e6__nm_init) }

fn k_strata_kernel_json_de_types_UiAction_ca0344ca_k1fcf7837__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `label`")))) };
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_k1fcf7837() -> Tstrata_types_Result_bf59562b { __nm_konst(18239062636694003355u64, "k_strata_kernel_json_de_types_UiAction_ca0344ca_k1fcf7837", k_strata_kernel_json_de_types_UiAction_ca0344ca_k1fcf7837__nm_init) }

fn k_strata_kernel_json_de_types_UiAction_ca0344ca_k2553dfc8__nm_init() -> Arc<String> {
return Arc::new(String::from("confirm"));
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_k2553dfc8() -> Arc<String> { __nm_konst(7406883217796709703u64, "k_strata_kernel_json_de_types_UiAction_ca0344ca_k2553dfc8", k_strata_kernel_json_de_types_UiAction_ca0344ca_k2553dfc8__nm_init) }

fn k_strata_kernel_json_de_types_UiAction_ca0344ca_k2e0cd5a6__nm_init() -> Tstrata_types_Result_723cc801 {
let mut t_0: Tstd_Option_3624ff86;
t_0 = Tstd_Option_3624ff86 { v: Arc::new(__nm_Tstd_Option_3624ff86::C0) };
return Tstrata_types_Result_723cc801 { v: Arc::new(__nm_Tstrata_types_Result_723cc801::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_k2e0cd5a6() -> Tstrata_types_Result_723cc801 { __nm_konst(16682130702518825926u64, "k_strata_kernel_json_de_types_UiAction_ca0344ca_k2e0cd5a6", k_strata_kernel_json_de_types_UiAction_ca0344ca_k2e0cd5a6__nm_init) }

fn k_strata_kernel_json_de_types_UiAction_ca0344ca_k2f3599db__nm_init() -> Arc<String> {
return Arc::new(String::from("label"));
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_k2f3599db() -> Arc<String> { __nm_konst(1819330208058007171u64, "k_strata_kernel_json_de_types_UiAction_ca0344ca_k2f3599db", k_strata_kernel_json_de_types_UiAction_ca0344ca_k2f3599db__nm_init) }

fn k_strata_kernel_json_de_types_UiAction_ca0344ca_k415d2964__nm_init() -> Tstd_Option_7644f3f6 {
return Tstd_Option_7644f3f6 { v: Arc::new(__nm_Tstd_Option_7644f3f6::C0) };
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_k415d2964() -> Tstd_Option_7644f3f6 { __nm_konst(993673104231849006u64, "k_strata_kernel_json_de_types_UiAction_ca0344ca_k415d2964", k_strata_kernel_json_de_types_UiAction_ca0344ca_k415d2964__nm_init) }

fn k_strata_kernel_json_de_types_UiAction_ca0344ca_k4451f12f__nm_init() -> Tstrata_types_Result_142da949 {
return Tstrata_types_Result_142da949 { v: Arc::new(__nm_Tstrata_types_Result_142da949::C1(Arc::new(String::from("invalid length 8, expected struct UiAction with 10 elements")))) };
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_k4451f12f() -> Tstrata_types_Result_142da949 { __nm_konst(4278466332434963592u64, "k_strata_kernel_json_de_types_UiAction_ca0344ca_k4451f12f", k_strata_kernel_json_de_types_UiAction_ca0344ca_k4451f12f__nm_init) }

fn k_strata_kernel_json_de_types_UiAction_ca0344ca_k53b7181a__nm_init() -> Tstd_Option_6afa7963 {
return Tstd_Option_6afa7963 { v: Arc::new(__nm_Tstd_Option_6afa7963::C0) };
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_k53b7181a() -> Tstd_Option_6afa7963 { __nm_konst(10742564931587467891u64, "k_strata_kernel_json_de_types_UiAction_ca0344ca_k53b7181a", k_strata_kernel_json_de_types_UiAction_ca0344ca_k53b7181a__nm_init) }

fn k_strata_kernel_json_de_types_UiAction_ca0344ca_k6fb50df1__nm_init() -> Tstd_Option_f2e77094 {
return Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C0) };
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_k6fb50df1() -> Tstd_Option_f2e77094 { __nm_konst(9190310429593619050u64, "k_strata_kernel_json_de_types_UiAction_ca0344ca_k6fb50df1", k_strata_kernel_json_de_types_UiAction_ca0344ca_k6fb50df1__nm_init) }

fn k_strata_kernel_json_de_types_UiAction_ca0344ca_k6fcee534__nm_init() -> Tstd_Option_8f6c85c8 {
return Tstd_Option_8f6c85c8 { v: Arc::new(__nm_Tstd_Option_8f6c85c8::C0) };
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_k6fcee534() -> Tstd_Option_8f6c85c8 { __nm_konst(1614469754544861297u64, "k_strata_kernel_json_de_types_UiAction_ca0344ca_k6fcee534", k_strata_kernel_json_de_types_UiAction_ca0344ca_k6fcee534__nm_init) }

fn k_strata_kernel_json_de_types_UiAction_ca0344ca_k74fa0243__nm_init() -> Arc<String> {
return Arc::new(String::from("row"));
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_k74fa0243() -> Arc<String> { __nm_konst(10875498153469621926u64, "k_strata_kernel_json_de_types_UiAction_ca0344ca_k74fa0243", k_strata_kernel_json_de_types_UiAction_ca0344ca_k74fa0243__nm_init) }

fn k_strata_kernel_json_de_types_UiAction_ca0344ca_k7ab47930__nm_init() -> Tstrata_types_Result_edda9cb5 {
return Tstrata_types_Result_edda9cb5 { v: Arc::new(__nm_Tstrata_types_Result_edda9cb5::C1(Arc::new(String::from("missing field `on_success`")))) };
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_k7ab47930() -> Tstrata_types_Result_edda9cb5 { __nm_konst(5871902156313948044u64, "k_strata_kernel_json_de_types_UiAction_ca0344ca_k7ab47930", k_strata_kernel_json_de_types_UiAction_ca0344ca_k7ab47930__nm_init) }

fn k_strata_kernel_json_de_types_UiAction_ca0344ca_k7e681731__nm_init() -> Tstrata_types_Result_edda9cb5 {
return Tstrata_types_Result_edda9cb5 { v: Arc::new(__nm_Tstrata_types_Result_edda9cb5::C1(Arc::new(String::from("invalid length 7, expected struct UiAction with 10 elements")))) };
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_k7e681731() -> Tstrata_types_Result_edda9cb5 { __nm_konst(10911123429944210570u64, "k_strata_kernel_json_de_types_UiAction_ca0344ca_k7e681731", k_strata_kernel_json_de_types_UiAction_ca0344ca_k7e681731__nm_init) }

fn k_strata_kernel_json_de_types_UiAction_ca0344ca_k864cfe8a__nm_init() -> Tstd_Option_dc857174 {
return Tstd_Option_dc857174 { v: Arc::new(__nm_Tstd_Option_dc857174::C0) };
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_k864cfe8a() -> Tstd_Option_dc857174 { __nm_konst(2480913478350905086u64, "k_strata_kernel_json_de_types_UiAction_ca0344ca_k864cfe8a", k_strata_kernel_json_de_types_UiAction_ca0344ca_k864cfe8a__nm_init) }

fn k_strata_kernel_json_de_types_UiAction_ca0344ca_k8b420035__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_k8b420035() -> Arc<String> { __nm_konst(10764216378189722247u64, "k_strata_kernel_json_de_types_UiAction_ca0344ca_k8b420035", k_strata_kernel_json_de_types_UiAction_ca0344ca_k8b420035__nm_init) }

fn k_strata_kernel_json_de_types_UiAction_ca0344ca_k8fe7b107__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_k8fe7b107() -> Tstd_Option_28373926 { __nm_konst(2258830571677525886u64, "k_strata_kernel_json_de_types_UiAction_ca0344ca_k8fe7b107", k_strata_kernel_json_de_types_UiAction_ca0344ca_k8fe7b107__nm_init) }

fn k_strata_kernel_json_de_types_UiAction_ca0344ca_k9d251c0b__nm_init() -> Tstd_Option_7bb69dc1 {
return Tstd_Option_7bb69dc1 { v: Arc::new(__nm_Tstd_Option_7bb69dc1::C0) };
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_k9d251c0b() -> Tstd_Option_7bb69dc1 { __nm_konst(11990701114413216979u64, "k_strata_kernel_json_de_types_UiAction_ca0344ca_k9d251c0b", k_strata_kernel_json_de_types_UiAction_ca0344ca_k9d251c0b__nm_init) }

fn k_strata_kernel_json_de_types_UiAction_ca0344ca_k9da792a1__nm_init() -> Arc<String> {
return Arc::new(String::from("struct UiAction"));
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_k9da792a1() -> Arc<String> { __nm_konst(3060443394382952713u64, "k_strata_kernel_json_de_types_UiAction_ca0344ca_k9da792a1", k_strata_kernel_json_de_types_UiAction_ca0344ca_k9da792a1__nm_init) }

fn k_strata_kernel_json_de_types_UiAction_ca0344ca_ka953aabf__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_ka953aabf() -> Arc<String> { __nm_konst(12534734808126856326u64, "k_strata_kernel_json_de_types_UiAction_ca0344ca_ka953aabf", k_strata_kernel_json_de_types_UiAction_ca0344ca_ka953aabf__nm_init) }

fn k_strata_kernel_json_de_types_UiAction_ca0344ca_kaa93408f__nm_init() -> Tstrata_types_Result_6d27ba69 {
return Tstrata_types_Result_6d27ba69 { v: Arc::new(__nm_Tstrata_types_Result_6d27ba69::C1(Arc::new(String::from("invalid length 5, expected struct UiAction with 10 elements")))) };
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_kaa93408f() -> Tstrata_types_Result_6d27ba69 { __nm_konst(12797920260832397788u64, "k_strata_kernel_json_de_types_UiAction_ca0344ca_kaa93408f", k_strata_kernel_json_de_types_UiAction_ca0344ca_kaa93408f__nm_init) }

fn k_strata_kernel_json_de_types_UiAction_ca0344ca_kb83a32a5__nm_init() -> Tstrata_types_Result_f42fbd00 {
return Tstrata_types_Result_f42fbd00 { v: Arc::new(__nm_Tstrata_types_Result_f42fbd00::C1(Arc::new(String::from("invalid length 2, expected struct UiAction with 10 elements")))) };
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_kb83a32a5() -> Tstrata_types_Result_f42fbd00 { __nm_konst(14448313859299506510u64, "k_strata_kernel_json_de_types_UiAction_ca0344ca_kb83a32a5", k_strata_kernel_json_de_types_UiAction_ca0344ca_kb83a32a5__nm_init) }

fn k_strata_kernel_json_de_types_UiAction_ca0344ca_kbd9a84cd__nm_init() -> Tstd_Option_a17c2a0c {
return Tstd_Option_a17c2a0c { v: Arc::new(__nm_Tstd_Option_a17c2a0c::C0) };
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_kbd9a84cd() -> Tstd_Option_a17c2a0c { __nm_konst(5058902587159393487u64, "k_strata_kernel_json_de_types_UiAction_ca0344ca_kbd9a84cd", k_strata_kernel_json_de_types_UiAction_ca0344ca_kbd9a84cd__nm_init) }

fn k_strata_kernel_json_de_types_UiAction_ca0344ca_kc982e3e2__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_kc982e3e2() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(6790919944874125543u64, "k_strata_kernel_json_de_types_UiAction_ca0344ca_kc982e3e2", k_strata_kernel_json_de_types_UiAction_ca0344ca_kc982e3e2__nm_init) }

fn k_strata_kernel_json_de_types_UiAction_ca0344ca_kcbc6ca1f__nm_init() -> Tstrata_types_Result_f42fbd00 {
return Tstrata_types_Result_f42fbd00 { v: Arc::new(__nm_Tstrata_types_Result_f42fbd00::C1(Arc::new(String::from("missing field `operation`")))) };
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_kcbc6ca1f() -> Tstrata_types_Result_f42fbd00 { __nm_konst(6929541153059108260u64, "k_strata_kernel_json_de_types_UiAction_ca0344ca_kcbc6ca1f", k_strata_kernel_json_de_types_UiAction_ca0344ca_kcbc6ca1f__nm_init) }

fn k_strata_kernel_json_de_types_UiAction_ca0344ca_kdbd721a4__nm_init() -> Arc<String> {
return Arc::new(String::from("arguments"));
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_kdbd721a4() -> Arc<String> { __nm_konst(12787962020534834849u64, "k_strata_kernel_json_de_types_UiAction_ca0344ca_kdbd721a4", k_strata_kernel_json_de_types_UiAction_ca0344ca_kdbd721a4__nm_init) }

fn k_strata_kernel_json_de_types_UiAction_ca0344ca_kdc9c5781__nm_init() -> Tstrata_types_Result_d2fe202b {
let mut t_0: Tstd_Option_ac72a09a;
t_0 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
return Tstrata_types_Result_d2fe202b { v: Arc::new(__nm_Tstrata_types_Result_d2fe202b::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_kdc9c5781() -> Tstrata_types_Result_d2fe202b { __nm_konst(4526996497310214312u64, "k_strata_kernel_json_de_types_UiAction_ca0344ca_kdc9c5781", k_strata_kernel_json_de_types_UiAction_ca0344ca_kdc9c5781__nm_init) }

fn k_strata_kernel_json_de_types_UiAction_ca0344ca_kdede00de__nm_init() -> Arc<String> {
return Arc::new(String::from("on_success"));
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_kdede00de() -> Arc<String> { __nm_konst(6237328967110785341u64, "k_strata_kernel_json_de_types_UiAction_ca0344ca_kdede00de", k_strata_kernel_json_de_types_UiAction_ca0344ca_kdede00de__nm_init) }

fn k_strata_kernel_json_de_types_UiAction_ca0344ca_kdef0e889__nm_init() -> Tstrata_types_Result_6d27ba69 {
return Tstrata_types_Result_6d27ba69 { v: Arc::new(__nm_Tstrata_types_Result_6d27ba69::C1(Arc::new(String::from("missing field `arguments`")))) };
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_kdef0e889() -> Tstrata_types_Result_6d27ba69 { __nm_konst(18085246566994725786u64, "k_strata_kernel_json_de_types_UiAction_ca0344ca_kdef0e889", k_strata_kernel_json_de_types_UiAction_ca0344ca_kdef0e889__nm_init) }

fn k_strata_kernel_json_de_types_UiAction_ca0344ca_ke2653395__nm_init() -> Arc<String> {
return Arc::new(String::from("form"));
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_ke2653395() -> Arc<String> { __nm_konst(6747926920472090400u64, "k_strata_kernel_json_de_types_UiAction_ca0344ca_ke2653395", k_strata_kernel_json_de_types_UiAction_ca0344ca_ke2653395__nm_init) }

fn k_strata_kernel_json_de_types_UiAction_ca0344ca_kf06fb49c__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `screen`")))) };
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_kf06fb49c() -> Tstrata_types_Result_bf59562b { __nm_konst(10991499814066748422u64, "k_strata_kernel_json_de_types_UiAction_ca0344ca_kf06fb49c", k_strata_kernel_json_de_types_UiAction_ca0344ca_kf06fb49c__nm_init) }

fn k_strata_kernel_json_de_types_UiAction_ca0344ca_kffd62f87__nm_init() -> Arc<String> {
return Arc::new(String::from("on_error"));
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_kffd62f87() -> Arc<String> { __nm_konst(3005614259880579482u64, "k_strata_kernel_json_de_types_UiAction_ca0344ca_kffd62f87", k_strata_kernel_json_de_types_UiAction_ca0344ca_kffd62f87__nm_init) }

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_f16f18d7 {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_bf59562b;
let mut x_15: Tstrata_types_Result_bf59562b;
let mut r_124: Tstrata_types_Result_f16f18d7;
let mut r_347: Tstrata_types_Result_f16f18d7;
x_8 = __nm_bofu((((v_7.len() as u64)) as u128));
t_9 = Big::S(0i64);
t_10 = __nm_blt(t_9, x_8.clone());
if (t_10) != 0 {
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: Tstrata_types_Json;
t_11 = Big::S(0i64);
t_12 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_11.clone(), Big::S(0i64))) | (__nm_ble(t_12, t_11.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiAction", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_str_172dcb3a(t_13);
} else {
r_14 = k_strata_kernel_json_de_types_UiAction_ca0344ca_k172c09e6();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_16: Arc<String>;
v_16 = __f0;
r_124 = k_strata_kernel_json_de_types_UiAction_ca0344ca_o1(x_8, v_7, v_16);
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_123: Arc<String>;
v_123 = __f0;
r_124 = Tstrata_types_Result_f16f18d7 { v: Arc::new(__nm_Tstrata_types_Result_f16f18d7::C1(v_123)) };
}
_ => {
__nm_trap();
}
}
}
r_347 = r_124;
return r_347;
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_o1(mut x_8: Big, mut v_7: Arc<Vec<Tstrata_types_Json>>, mut v_16: Arc<String>) -> Tstrata_types_Result_f16f18d7 {
let mut t_17: Big;
let mut t_18: u8;
let mut r_22: Tstrata_types_Result_bf59562b;
let mut x_23: Tstrata_types_Result_bf59562b;
let mut r_122: Tstrata_types_Result_f16f18d7;
let mut r_124: Tstrata_types_Result_f16f18d7;
t_17 = Big::S(1i64);
t_18 = __nm_blt(t_17, x_8.clone());
if (t_18) != 0 {
let mut t_19: Big;
let mut t_20: Big;
let mut t_21: Tstrata_types_Json;
t_19 = Big::S(1i64);
t_20 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_19.clone(), Big::S(0i64))) | (__nm_ble(t_20, t_19.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiAction", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_21 = v_7[__nm_ix(((__nm_btos(t_19)) as u64))].clone();
r_22 = k_strata_kernel_json_de_str_172dcb3a(t_21);
} else {
r_22 = k_strata_kernel_json_de_types_UiAction_ca0344ca_k12686f72();
}
x_23 = r_22;
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_24: Arc<String>;
v_24 = __f0;
r_122 = k_strata_kernel_json_de_types_UiAction_ca0344ca_o2(x_8, v_7, v_16, v_24);
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_121: Arc<String>;
v_121 = __f0;
r_122 = Tstrata_types_Result_f16f18d7 { v: Arc::new(__nm_Tstrata_types_Result_f16f18d7::C1(v_121)) };
}
_ => {
__nm_trap();
}
}
}
r_124 = r_122;
return r_124;
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_o10(mut v_176: Tstrata_types_Json) -> Tstd_Option_6afa7963 {
let mut t_177: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_178: Tstrata_types_Result_d2fe202b;
let mut r_179: Tstd_Option_6afa7963;
t_177 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_178 = k_strata_kernel_json_de_option_67999e6b_u(t_177, v_176);
r_179 = Tstd_Option_6afa7963 { v: Arc::new(__nm_Tstd_Option_6afa7963::C1(t_178)) };
return r_179;
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_o11(mut v_198: Tstrata_types_Json) -> Tstd_Option_a17c2a0c {
let mut t_199: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_66686e78>;
let mut t_200: Tstrata_types_Result_723cc801;
let mut r_201: Tstd_Option_a17c2a0c;
t_199 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_66686e78 { k_strata_kernel_json_de_types_UiWhenRefuse_15747f61(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_66686e78>) };
t_200 = k_strata_kernel_json_de_option_e5fec262_u(t_199, v_198);
r_201 = Tstd_Option_a17c2a0c { v: Arc::new(__nm_Tstd_Option_a17c2a0c::C1(t_200)) };
return r_201;
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_o12(mut v_204: Tstrata_types_Result_bf59562b, mut x_203: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_209: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_210: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_204;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_209 = x_203;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_206: Arc<String>;
let mut t_207: Arc<String>;
let mut t_208: Tstd_Tuple2_c93ae201;
v_206 = __f0;
t_207 = k_strata_kernel_json_de_types_UiAction_ca0344ca_k0454e09a();
t_208 = Tstd_Tuple2_c93ae201 { f_0: t_207, f_1: v_206 };
r_209 = { let mut __t = x_203; let __v = t_208; __nm_push("strata.kernel.json.de.types.UiAction", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_210 = r_209;
return r_210;
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_o13(mut v_212: Tstrata_types_Result_bf59562b, mut x_211: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_217: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_218: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_212;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_217 = x_211;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_214: Arc<String>;
let mut t_215: Arc<String>;
let mut t_216: Tstd_Tuple2_c93ae201;
v_214 = __f0;
t_215 = k_strata_kernel_json_de_types_UiAction_ca0344ca_k2f3599db();
t_216 = Tstd_Tuple2_c93ae201 { f_0: t_215, f_1: v_214 };
r_217 = { let mut __t = x_211; let __v = t_216; __nm_push("strata.kernel.json.de.types.UiAction", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_218 = r_217;
return r_218;
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_o14(mut v_220: Tstrata_types_Result_f42fbd00, mut x_219: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_225: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_226: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_220;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f42fbd00::C0(__f0) => {
r_225 = x_219;
}
__nm_Tstrata_types_Result_f42fbd00::C1(__f0) => {
let mut v_222: Arc<String>;
let mut t_223: Arc<String>;
let mut t_224: Tstd_Tuple2_c93ae201;
v_222 = __f0;
t_223 = k_strata_kernel_json_de_types_UiAction_ca0344ca_k083807a3();
t_224 = Tstd_Tuple2_c93ae201 { f_0: t_223, f_1: v_222 };
r_225 = { let mut __t = x_219; let __v = t_224; __nm_push("strata.kernel.json.de.types.UiAction", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_226 = r_225;
return r_226;
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_o15(mut v_228: Tstrata_types_Result_d2fe202b, mut x_227: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_233: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_234: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_228;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d2fe202b::C0(__f0) => {
r_233 = x_227;
}
__nm_Tstrata_types_Result_d2fe202b::C1(__f0) => {
let mut v_230: Arc<String>;
let mut t_231: Arc<String>;
let mut t_232: Tstd_Tuple2_c93ae201;
v_230 = __f0;
t_231 = k_strata_kernel_json_de_types_UiAction_ca0344ca_ke2653395();
t_232 = Tstd_Tuple2_c93ae201 { f_0: t_231, f_1: v_230 };
r_233 = { let mut __t = x_227; let __v = t_232; __nm_push("strata.kernel.json.de.types.UiAction", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_234 = r_233;
return r_234;
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_o16(mut v_236: Tstrata_types_Result_d2fe202b, mut x_235: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_241: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_242: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_236;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d2fe202b::C0(__f0) => {
r_241 = x_235;
}
__nm_Tstrata_types_Result_d2fe202b::C1(__f0) => {
let mut v_238: Arc<String>;
let mut t_239: Arc<String>;
let mut t_240: Tstd_Tuple2_c93ae201;
v_238 = __f0;
t_239 = k_strata_kernel_json_de_types_UiAction_ca0344ca_k74fa0243();
t_240 = Tstd_Tuple2_c93ae201 { f_0: t_239, f_1: v_238 };
r_241 = { let mut __t = x_235; let __v = t_240; __nm_push("strata.kernel.json.de.types.UiAction", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_242 = r_241;
return r_242;
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_o17(mut v_244: Tstrata_types_Result_6d27ba69, mut x_243: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_249: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_250: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_244;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6d27ba69::C0(__f0) => {
r_249 = x_243;
}
__nm_Tstrata_types_Result_6d27ba69::C1(__f0) => {
let mut v_246: Arc<String>;
let mut t_247: Arc<String>;
let mut t_248: Tstd_Tuple2_c93ae201;
v_246 = __f0;
t_247 = k_strata_kernel_json_de_types_UiAction_ca0344ca_kdbd721a4();
t_248 = Tstd_Tuple2_c93ae201 { f_0: t_247, f_1: v_246 };
r_249 = { let mut __t = x_243; let __v = t_248; __nm_push("strata.kernel.json.de.types.UiAction", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_250 = r_249;
return r_250;
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_o18(mut v_252: Tstrata_types_Result_d2fe202b, mut x_251: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_257: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_258: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_252;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d2fe202b::C0(__f0) => {
r_257 = x_251;
}
__nm_Tstrata_types_Result_d2fe202b::C1(__f0) => {
let mut v_254: Arc<String>;
let mut t_255: Arc<String>;
let mut t_256: Tstd_Tuple2_c93ae201;
v_254 = __f0;
t_255 = k_strata_kernel_json_de_types_UiAction_ca0344ca_k2553dfc8();
t_256 = Tstd_Tuple2_c93ae201 { f_0: t_255, f_1: v_254 };
r_257 = { let mut __t = x_251; let __v = t_256; __nm_push("strata.kernel.json.de.types.UiAction", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_258 = r_257;
return r_258;
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_o19(mut v_260: Tstrata_types_Result_edda9cb5, mut x_259: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_265: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_266: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_260;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_edda9cb5::C0(__f0) => {
r_265 = x_259;
}
__nm_Tstrata_types_Result_edda9cb5::C1(__f0) => {
let mut v_262: Arc<String>;
let mut t_263: Arc<String>;
let mut t_264: Tstd_Tuple2_c93ae201;
v_262 = __f0;
t_263 = k_strata_kernel_json_de_types_UiAction_ca0344ca_kdede00de();
t_264 = Tstd_Tuple2_c93ae201 { f_0: t_263, f_1: v_262 };
r_265 = { let mut __t = x_259; let __v = t_264; __nm_push("strata.kernel.json.de.types.UiAction", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_266 = r_265;
return r_266;
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_o2(mut x_8: Big, mut v_7: Arc<Vec<Tstrata_types_Json>>, mut v_16: Arc<String>, mut v_24: Arc<String>) -> Tstrata_types_Result_f16f18d7 {
let mut t_25: Big;
let mut t_26: u8;
let mut r_30: Tstrata_types_Result_f42fbd00;
let mut x_31: Tstrata_types_Result_f42fbd00;
let mut r_120: Tstrata_types_Result_f16f18d7;
let mut r_122: Tstrata_types_Result_f16f18d7;
t_25 = Big::S(2i64);
t_26 = __nm_blt(t_25, x_8.clone());
if (t_26) != 0 {
let mut t_27: Big;
let mut t_28: Big;
let mut t_29: Tstrata_types_Json;
t_27 = Big::S(2i64);
t_28 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_27.clone(), Big::S(0i64))) | (__nm_ble(t_28, t_27.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiAction", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_29 = v_7[__nm_ix(((__nm_btos(t_27)) as u64))].clone();
r_30 = k_strata_kernel_json_de_types_TenantOperat_fb5a9eaa(t_29);
} else {
r_30 = k_strata_kernel_json_de_types_UiAction_ca0344ca_kb83a32a5();
}
x_31 = r_30;
{ let __nm_s = x_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f42fbd00::C0(__f0) => {
let mut v_32: Tstrata_types_TenantOperationId;
v_32 = __f0;
r_120 = k_strata_kernel_json_de_types_UiAction_ca0344ca_o3(x_8, v_7, v_16, v_24, v_32);
}
__nm_Tstrata_types_Result_f42fbd00::C1(__f0) => {
let mut v_119: Arc<String>;
v_119 = __f0;
r_120 = Tstrata_types_Result_f16f18d7 { v: Arc::new(__nm_Tstrata_types_Result_f16f18d7::C1(v_119)) };
}
_ => {
__nm_trap();
}
}
}
r_122 = r_120;
return r_122;
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_o20(mut v_268: Tstrata_types_Result_142da949, mut x_267: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_273: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_274: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_268;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_142da949::C0(__f0) => {
r_273 = x_267;
}
__nm_Tstrata_types_Result_142da949::C1(__f0) => {
let mut v_270: Arc<String>;
let mut t_271: Arc<String>;
let mut t_272: Tstd_Tuple2_c93ae201;
v_270 = __f0;
t_271 = k_strata_kernel_json_de_types_UiAction_ca0344ca_kffd62f87();
t_272 = Tstd_Tuple2_c93ae201 { f_0: t_271, f_1: v_270 };
r_273 = { let mut __t = x_267; let __v = t_272; __nm_push("strata.kernel.json.de.types.UiAction", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_274 = r_273;
return r_274;
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_o21(mut v_276: Tstrata_types_Result_723cc801, mut x_275: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_281: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_282: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_276;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_723cc801::C0(__f0) => {
r_281 = x_275;
}
__nm_Tstrata_types_Result_723cc801::C1(__f0) => {
let mut v_278: Arc<String>;
let mut t_279: Arc<String>;
let mut t_280: Tstd_Tuple2_c93ae201;
v_278 = __f0;
t_279 = k_strata_kernel_json_de_types_UiAction_ca0344ca_k0da48fac();
t_280 = Tstd_Tuple2_c93ae201 { f_0: t_279, f_1: v_278 };
r_281 = { let mut __t = x_275; let __v = t_280; __nm_push("strata.kernel.json.de.types.UiAction", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_282 = r_281;
return r_282;
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_o22(mut t_286: Tstd_Tuple2_c93ae201, mut v_290: Tstd_Tuple2_c93ae201, mut t_285: Tstd_Option_28373926) -> Tstd_Option_28373926 {
let mut t_291: u8;
let mut r_292: Tstd_Option_28373926;
let mut r_293: Tstd_Option_28373926;
t_291 = __nm_slt(&*{t_286.f_0.clone()}, &*{v_290.f_0});
if (t_291) != 0 {
r_292 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_286)) };
} else {
r_292 = t_285;
}
r_293 = r_292;
return r_293;
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_o3(mut x_8: Big, mut v_7: Arc<Vec<Tstrata_types_Json>>, mut v_16: Arc<String>, mut v_24: Arc<String>, mut v_32: Tstrata_types_TenantOperationId) -> Tstrata_types_Result_f16f18d7 {
let mut t_33: Big;
let mut t_34: u8;
let mut r_39: Tstrata_types_Result_d2fe202b;
let mut x_40: Tstrata_types_Result_d2fe202b;
let mut r_118: Tstrata_types_Result_f16f18d7;
let mut r_120: Tstrata_types_Result_f16f18d7;
t_33 = Big::S(3i64);
t_34 = __nm_blt(t_33, x_8.clone());
if (t_34) != 0 {
let mut t_35: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_36: Big;
let mut t_37: Big;
let mut t_38: Tstrata_types_Json;
t_35 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_36 = Big::S(3i64);
t_37 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_36.clone(), Big::S(0i64))) | (__nm_ble(t_37, t_36.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiAction", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_38 = v_7[__nm_ix(((__nm_btos(t_36)) as u64))].clone();
r_39 = k_strata_kernel_json_de_option_67999e6b_u(t_35, t_38);
} else {
r_39 = k_strata_kernel_json_de_types_UiAction_ca0344ca_kdc9c5781();
}
x_40 = r_39;
{ let __nm_s = x_40;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d2fe202b::C0(__f0) => {
let mut v_41: Tstd_Option_ac72a09a;
v_41 = __f0;
r_118 = k_strata_kernel_json_de_types_UiAction_ca0344ca_o4(x_8, v_7, v_16, v_24, v_32, v_41);
}
__nm_Tstrata_types_Result_d2fe202b::C1(__f0) => {
let mut v_117: Arc<String>;
v_117 = __f0;
r_118 = Tstrata_types_Result_f16f18d7 { v: Arc::new(__nm_Tstrata_types_Result_f16f18d7::C1(v_117)) };
}
_ => {
__nm_trap();
}
}
}
r_120 = r_118;
return r_120;
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_o4(mut x_8: Big, mut v_7: Arc<Vec<Tstrata_types_Json>>, mut v_16: Arc<String>, mut v_24: Arc<String>, mut v_32: Tstrata_types_TenantOperationId, mut v_41: Tstd_Option_ac72a09a) -> Tstrata_types_Result_f16f18d7 {
let mut t_42: Big;
let mut t_43: u8;
let mut r_48: Tstrata_types_Result_d2fe202b;
let mut x_49: Tstrata_types_Result_d2fe202b;
let mut r_116: Tstrata_types_Result_f16f18d7;
let mut r_118: Tstrata_types_Result_f16f18d7;
t_42 = Big::S(4i64);
t_43 = __nm_blt(t_42, x_8.clone());
if (t_43) != 0 {
let mut t_44: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_45: Big;
let mut t_46: Big;
let mut t_47: Tstrata_types_Json;
t_44 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_45 = Big::S(4i64);
t_46 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_45.clone(), Big::S(0i64))) | (__nm_ble(t_46, t_45.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiAction", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_47 = v_7[__nm_ix(((__nm_btos(t_45)) as u64))].clone();
r_48 = k_strata_kernel_json_de_option_67999e6b_u(t_44, t_47);
} else {
r_48 = k_strata_kernel_json_de_types_UiAction_ca0344ca_kdc9c5781();
}
x_49 = r_48;
{ let __nm_s = x_49;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d2fe202b::C0(__f0) => {
let mut v_50: Tstd_Option_ac72a09a;
let mut t_51: Big;
let mut t_52: u8;
let mut r_59: Tstrata_types_Result_6d27ba69;
let mut x_60: Tstrata_types_Result_6d27ba69;
let mut r_114: Tstrata_types_Result_f16f18d7;
v_50 = __f0;
t_51 = Big::S(5i64);
t_52 = __nm_blt(t_51, x_8.clone());
if (t_52) != 0 {
let mut t_53: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_54: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>;
let mut t_55: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_56: Big;
let mut t_57: Big;
let mut t_58: Tstrata_types_Json;
t_53 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_54 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_key_str_3c875d3e(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) };
t_55 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_56 = Big::S(5i64);
t_57 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_56.clone(), Big::S(0i64))) | (__nm_ble(t_57, t_56.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiAction", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_58 = v_7[__nm_ix(((__nm_btos(t_56)) as u64))].clone();
r_59 = k_strata_kernel_json_de_map_70f2d6a0_u(t_53, t_54, t_55, t_58);
} else {
r_59 = k_strata_kernel_json_de_types_UiAction_ca0344ca_kaa93408f();
}
x_60 = r_59;
{ let __nm_s = x_60;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6d27ba69::C0(__f0) => {
let mut v_61: Tstd_Map_f7883c28;
let mut t_62: Big;
let mut t_63: u8;
let mut r_68: Tstrata_types_Result_d2fe202b;
let mut x_69: Tstrata_types_Result_d2fe202b;
let mut r_112: Tstrata_types_Result_f16f18d7;
v_61 = __f0;
t_62 = Big::S(6i64);
t_63 = __nm_blt(t_62, x_8.clone());
if (t_63) != 0 {
let mut t_64: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_65: Big;
let mut t_66: Big;
let mut t_67: Tstrata_types_Json;
t_64 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_65 = Big::S(6i64);
t_66 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_65.clone(), Big::S(0i64))) | (__nm_ble(t_66, t_65.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiAction", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_67 = v_7[__nm_ix(((__nm_btos(t_65)) as u64))].clone();
r_68 = k_strata_kernel_json_de_option_67999e6b_u(t_64, t_67);
} else {
r_68 = k_strata_kernel_json_de_types_UiAction_ca0344ca_kdc9c5781();
}
x_69 = r_68;
{ let __nm_s = x_69;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d2fe202b::C0(__f0) => {
let mut v_70: Tstd_Option_ac72a09a;
let mut t_71: Big;
let mut t_72: u8;
let mut r_76: Tstrata_types_Result_edda9cb5;
let mut x_77: Tstrata_types_Result_edda9cb5;
let mut r_110: Tstrata_types_Result_f16f18d7;
v_70 = __f0;
t_71 = Big::S(7i64);
t_72 = __nm_blt(t_71, x_8.clone());
if (t_72) != 0 {
let mut t_73: Big;
let mut t_74: Big;
let mut t_75: Tstrata_types_Json;
t_73 = Big::S(7i64);
t_74 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_73.clone(), Big::S(0i64))) | (__nm_ble(t_74, t_73.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiAction", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_75 = v_7[__nm_ix(((__nm_btos(t_73)) as u64))].clone();
r_76 = k_strata_kernel_json_de_types_UiOutcome_a2487f97(t_75);
} else {
r_76 = k_strata_kernel_json_de_types_UiAction_ca0344ca_k7e681731();
}
x_77 = r_76;
{ let __nm_s = x_77;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_edda9cb5::C0(__f0) => {
let mut v_78: Tstrata_types_UiOutcome;
let mut t_79: Big;
let mut t_80: u8;
let mut r_84: Tstrata_types_Result_142da949;
let mut x_85: Tstrata_types_Result_142da949;
let mut r_108: Tstrata_types_Result_f16f18d7;
v_78 = __f0;
t_79 = Big::S(8i64);
t_80 = __nm_blt(t_79, x_8.clone());
if (t_80) != 0 {
let mut t_81: Big;
let mut t_82: Big;
let mut t_83: Tstrata_types_Json;
t_81 = Big::S(8i64);
t_82 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_81.clone(), Big::S(0i64))) | (__nm_ble(t_82, t_81.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiAction", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_83 = v_7[__nm_ix(((__nm_btos(t_81)) as u64))].clone();
r_84 = k_strata_kernel_json_de_types_UiErrorDispl_e59634f0(t_83);
} else {
r_84 = k_strata_kernel_json_de_types_UiAction_ca0344ca_k4451f12f();
}
x_85 = r_84;
{ let __nm_s = x_85;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_142da949::C0(__f0) => {
let mut v_86: Tstrata_types_UiErrorDisplay;
let mut t_87: Big;
let mut t_88: u8;
let mut r_93: Tstrata_types_Result_723cc801;
let mut x_94: Tstrata_types_Result_723cc801;
let mut r_106: Tstrata_types_Result_f16f18d7;
v_86 = __f0;
t_87 = Big::S(9i64);
t_88 = __nm_blt(t_87, x_8.clone());
if (t_88) != 0 {
let mut t_89: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_66686e78>;
let mut t_90: Big;
let mut t_91: Big;
let mut t_92: Tstrata_types_Json;
t_89 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_66686e78 { k_strata_kernel_json_de_types_UiWhenRefuse_15747f61(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_66686e78>) };
t_90 = Big::S(9i64);
t_91 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_90.clone(), Big::S(0i64))) | (__nm_ble(t_91, t_90.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiAction", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_92 = {v_7}[__nm_ix(((__nm_btos(t_90)) as u64))].clone();
r_93 = k_strata_kernel_json_de_option_e5fec262_u(t_89, t_92);
} else {
r_93 = k_strata_kernel_json_de_types_UiAction_ca0344ca_k2e0cd5a6();
}
x_94 = r_93;
{ let __nm_s = x_94;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_723cc801::C0(__f0) => {
let mut v_95: Tstd_Option_3624ff86;
let mut t_96: Big;
let mut t_97: u8;
let mut r_104: Tstrata_types_Result_f16f18d7;
v_95 = __f0;
t_96 = Big::S(10i64);
t_97 = __nm_blt(t_96, x_8.clone());
if (t_97) != 0 {
let mut t_98: Arc<String>;
let mut t_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
t_98 = k_strata_kernel_json_de_types_UiAction_ca0344ca_k8b420035();
t_99 = __nm_bdec(x_8);
t_100 = __nm_cat(t_98, &*{t_99});
t_101 = k_strata_kernel_json_de_types_UiAction_ca0344ca_ka953aabf();
t_102 = __nm_cat(t_100, &*{t_101});
r_104 = Tstrata_types_Result_f16f18d7 { v: Arc::new(__nm_Tstrata_types_Result_f16f18d7::C1(t_102)) };
} else {
let mut t_103: Tstrata_types_UiAction;
t_103 = Tstrata_types_UiAction { f_0: v_16, f_1: v_24, f_2: v_32, f_3: v_41, f_4: v_50, f_5: v_61, f_6: v_70, f_7: v_78, f_8: v_86, f_9: v_95 };
r_104 = Tstrata_types_Result_f16f18d7 { v: Arc::new(__nm_Tstrata_types_Result_f16f18d7::C0(t_103)) };
}
r_106 = r_104;
}
__nm_Tstrata_types_Result_723cc801::C1(__f0) => {
let mut v_105: Arc<String>;
v_105 = __f0;
r_106 = Tstrata_types_Result_f16f18d7 { v: Arc::new(__nm_Tstrata_types_Result_f16f18d7::C1(v_105)) };
}
_ => {
__nm_trap();
}
}
}
r_108 = r_106;
}
__nm_Tstrata_types_Result_142da949::C1(__f0) => {
let mut v_107: Arc<String>;
v_107 = __f0;
r_108 = Tstrata_types_Result_f16f18d7 { v: Arc::new(__nm_Tstrata_types_Result_f16f18d7::C1(v_107)) };
}
_ => {
__nm_trap();
}
}
}
r_110 = r_108;
}
__nm_Tstrata_types_Result_edda9cb5::C1(__f0) => {
let mut v_109: Arc<String>;
v_109 = __f0;
r_110 = Tstrata_types_Result_f16f18d7 { v: Arc::new(__nm_Tstrata_types_Result_f16f18d7::C1(v_109)) };
}
_ => {
__nm_trap();
}
}
}
r_112 = r_110;
}
__nm_Tstrata_types_Result_d2fe202b::C1(__f0) => {
let mut v_111: Arc<String>;
v_111 = __f0;
r_112 = Tstrata_types_Result_f16f18d7 { v: Arc::new(__nm_Tstrata_types_Result_f16f18d7::C1(v_111)) };
}
_ => {
__nm_trap();
}
}
}
r_114 = r_112;
}
__nm_Tstrata_types_Result_6d27ba69::C1(__f0) => {
let mut v_113: Arc<String>;
v_113 = __f0;
r_114 = Tstrata_types_Result_f16f18d7 { v: Arc::new(__nm_Tstrata_types_Result_f16f18d7::C1(v_113)) };
}
_ => {
__nm_trap();
}
}
}
r_116 = r_114;
}
__nm_Tstrata_types_Result_d2fe202b::C1(__f0) => {
let mut v_115: Arc<String>;
v_115 = __f0;
r_116 = Tstrata_types_Result_f16f18d7 { v: Arc::new(__nm_Tstrata_types_Result_f16f18d7::C1(v_115)) };
}
_ => {
__nm_trap();
}
}
}
r_118 = r_116;
return r_118;
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_o5(mut v_125: Tstd_Map_3e2222ea) -> Tstrata_types_Result_f16f18d7 {
let mut t_126: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_127: Arc<String>;
let mut t_128: Tstd_Option_3ee93bd4;
let mut r_131: Tstd_Option_f2e77094;
let mut x_132: Tstd_Option_f2e77094;
let mut t_133: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_134: Arc<String>;
let mut t_135: Tstd_Option_3ee93bd4;
let mut r_138: Tstd_Option_f2e77094;
let mut x_139: Tstd_Option_f2e77094;
let mut t_140: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_141: Arc<String>;
let mut t_142: Tstd_Option_3ee93bd4;
let mut r_145: Tstd_Option_7644f3f6;
let mut x_146: Tstd_Option_7644f3f6;
let mut t_147: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_148: Arc<String>;
let mut t_149: Tstd_Option_3ee93bd4;
let mut r_153: Tstd_Option_6afa7963;
let mut x_154: Tstd_Option_6afa7963;
let mut t_155: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_156: Arc<String>;
let mut t_157: Tstd_Option_3ee93bd4;
let mut r_161: Tstd_Option_6afa7963;
let mut x_162: Tstd_Option_6afa7963;
let mut t_163: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_164: Arc<String>;
let mut t_165: Tstd_Option_3ee93bd4;
let mut r_171: Tstd_Option_8f6c85c8;
let mut x_172: Tstd_Option_8f6c85c8;
let mut t_173: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_174: Arc<String>;
let mut t_175: Tstd_Option_3ee93bd4;
let mut r_179: Tstd_Option_6afa7963;
let mut x_180: Tstd_Option_6afa7963;
let mut t_181: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_182: Arc<String>;
let mut t_183: Tstd_Option_3ee93bd4;
let mut r_186: Tstd_Option_7bb69dc1;
let mut x_187: Tstd_Option_7bb69dc1;
let mut t_188: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_189: Arc<String>;
let mut t_190: Tstd_Option_3ee93bd4;
let mut r_193: Tstd_Option_dc857174;
let mut x_194: Tstd_Option_dc857174;
let mut t_195: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_196: Arc<String>;
let mut t_197: Tstd_Option_3ee93bd4;
let mut r_201: Tstd_Option_a17c2a0c;
let mut x_202: Tstd_Option_a17c2a0c;
let mut x_203: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_210: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_211: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_218: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_219: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_226: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_227: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_234: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_235: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_242: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_243: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_250: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_251: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_258: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_259: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_266: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_267: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_274: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_275: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_282: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_283: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_284: Tstd_Option_28373926;
let mut t_285: Tstd_Option_28373926;
let mut t_287: u64;
let mut t_288: u64;
let mut r_346: Tstrata_types_Result_f16f18d7;
let mut r_347: Tstrata_types_Result_f16f18d7;
t_126 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_127 = k_strata_kernel_json_de_types_UiAction_ca0344ca_k0454e09a();
t_128 = k_std_map_get_a108ffd7_u(t_126, v_125.clone(), t_127);
{ let __nm_s = t_128;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_131 = k_strata_kernel_json_de_types_UiAction_ca0344ca_k6fb50df1();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_129: Tstrata_types_Json;
let mut t_130: Tstrata_types_Result_bf59562b;
v_129 = __f0;
t_130 = k_strata_kernel_json_de_str_172dcb3a(v_129);
r_131 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_130)) };
}
_ => {
__nm_trap();
}
}
}
x_132 = r_131;
t_133 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_134 = k_strata_kernel_json_de_types_UiAction_ca0344ca_k2f3599db();
t_135 = k_std_map_get_a108ffd7_u(t_133, v_125.clone(), t_134);
{ let __nm_s = t_135;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_138 = k_strata_kernel_json_de_types_UiAction_ca0344ca_k6fb50df1();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_136: Tstrata_types_Json;
let mut t_137: Tstrata_types_Result_bf59562b;
v_136 = __f0;
t_137 = k_strata_kernel_json_de_str_172dcb3a(v_136);
r_138 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_137)) };
}
_ => {
__nm_trap();
}
}
}
x_139 = r_138;
t_140 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_141 = k_strata_kernel_json_de_types_UiAction_ca0344ca_k083807a3();
t_142 = k_std_map_get_a108ffd7_u(t_140, v_125.clone(), t_141);
{ let __nm_s = t_142;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_145 = k_strata_kernel_json_de_types_UiAction_ca0344ca_k415d2964();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_143: Tstrata_types_Json;
let mut t_144: Tstrata_types_Result_f42fbd00;
v_143 = __f0;
t_144 = k_strata_kernel_json_de_types_TenantOperat_fb5a9eaa(v_143);
r_145 = Tstd_Option_7644f3f6 { v: Arc::new(__nm_Tstd_Option_7644f3f6::C1(t_144)) };
}
_ => {
__nm_trap();
}
}
}
x_146 = r_145;
t_147 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_148 = k_strata_kernel_json_de_types_UiAction_ca0344ca_ke2653395();
t_149 = k_std_map_get_a108ffd7_u(t_147, v_125.clone(), t_148);
{ let __nm_s = t_149;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_153 = k_strata_kernel_json_de_types_UiAction_ca0344ca_k53b7181a();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_150: Tstrata_types_Json;
v_150 = __f0;
r_153 = k_strata_kernel_json_de_types_UiAction_ca0344ca_o7(v_150);
}
_ => {
__nm_trap();
}
}
}
x_154 = r_153;
t_155 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_156 = k_strata_kernel_json_de_types_UiAction_ca0344ca_k74fa0243();
t_157 = k_std_map_get_a108ffd7_u(t_155, v_125.clone(), t_156);
{ let __nm_s = t_157;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_161 = k_strata_kernel_json_de_types_UiAction_ca0344ca_k53b7181a();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_158: Tstrata_types_Json;
v_158 = __f0;
r_161 = k_strata_kernel_json_de_types_UiAction_ca0344ca_o8(v_158);
}
_ => {
__nm_trap();
}
}
}
x_162 = r_161;
t_163 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_164 = k_strata_kernel_json_de_types_UiAction_ca0344ca_kdbd721a4();
t_165 = k_std_map_get_a108ffd7_u(t_163, v_125.clone(), t_164);
{ let __nm_s = t_165;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_171 = k_strata_kernel_json_de_types_UiAction_ca0344ca_k6fcee534();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_166: Tstrata_types_Json;
v_166 = __f0;
r_171 = k_strata_kernel_json_de_types_UiAction_ca0344ca_o9(v_166);
}
_ => {
__nm_trap();
}
}
}
x_172 = r_171;
t_173 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_174 = k_strata_kernel_json_de_types_UiAction_ca0344ca_k2553dfc8();
t_175 = k_std_map_get_a108ffd7_u(t_173, v_125.clone(), t_174);
{ let __nm_s = t_175;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_179 = k_strata_kernel_json_de_types_UiAction_ca0344ca_k53b7181a();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_176: Tstrata_types_Json;
v_176 = __f0;
r_179 = k_strata_kernel_json_de_types_UiAction_ca0344ca_o10(v_176);
}
_ => {
__nm_trap();
}
}
}
x_180 = r_179;
t_181 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_182 = k_strata_kernel_json_de_types_UiAction_ca0344ca_kdede00de();
t_183 = k_std_map_get_a108ffd7_u(t_181, v_125.clone(), t_182);
{ let __nm_s = t_183;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_186 = k_strata_kernel_json_de_types_UiAction_ca0344ca_k9d251c0b();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_184: Tstrata_types_Json;
let mut t_185: Tstrata_types_Result_edda9cb5;
v_184 = __f0;
t_185 = k_strata_kernel_json_de_types_UiOutcome_a2487f97(v_184);
r_186 = Tstd_Option_7bb69dc1 { v: Arc::new(__nm_Tstd_Option_7bb69dc1::C1(t_185)) };
}
_ => {
__nm_trap();
}
}
}
x_187 = r_186;
t_188 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_189 = k_strata_kernel_json_de_types_UiAction_ca0344ca_kffd62f87();
t_190 = k_std_map_get_a108ffd7_u(t_188, v_125.clone(), t_189);
{ let __nm_s = t_190;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_193 = k_strata_kernel_json_de_types_UiAction_ca0344ca_k864cfe8a();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_191: Tstrata_types_Json;
let mut t_192: Tstrata_types_Result_142da949;
v_191 = __f0;
t_192 = k_strata_kernel_json_de_types_UiErrorDispl_e59634f0(v_191);
r_193 = Tstd_Option_dc857174 { v: Arc::new(__nm_Tstd_Option_dc857174::C1(t_192)) };
}
_ => {
__nm_trap();
}
}
}
x_194 = r_193;
t_195 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_196 = k_strata_kernel_json_de_types_UiAction_ca0344ca_k0da48fac();
t_197 = k_std_map_get_a108ffd7_u(t_195, v_125, t_196);
{ let __nm_s = t_197;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_201 = k_strata_kernel_json_de_types_UiAction_ca0344ca_kbd9a84cd();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_198: Tstrata_types_Json;
v_198 = __f0;
r_201 = k_strata_kernel_json_de_types_UiAction_ca0344ca_o11(v_198);
}
_ => {
__nm_trap();
}
}
}
x_202 = r_201;
x_203 = k_strata_kernel_json_de_types_UiAction_ca0344ca_kc982e3e2();
{ let __nm_s = x_132.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_210 = x_203;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_204: Tstrata_types_Result_bf59562b;
v_204 = __f0.clone();
r_210 = k_strata_kernel_json_de_types_UiAction_ca0344ca_o12(v_204, x_203);
}
_ => {
__nm_trap();
}
}
}
x_211 = r_210;
{ let __nm_s = x_139.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_218 = x_211;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_212: Tstrata_types_Result_bf59562b;
v_212 = __f0.clone();
r_218 = k_strata_kernel_json_de_types_UiAction_ca0344ca_o13(v_212, x_211);
}
_ => {
__nm_trap();
}
}
}
x_219 = r_218;
{ let __nm_s = x_146.clone();
match &*__nm_s.v {
__nm_Tstd_Option_7644f3f6::C0 => {
r_226 = x_219;
}
__nm_Tstd_Option_7644f3f6::C1(__f0) => {
let mut v_220: Tstrata_types_Result_f42fbd00;
v_220 = __f0.clone();
r_226 = k_strata_kernel_json_de_types_UiAction_ca0344ca_o14(v_220, x_219);
}
_ => {
__nm_trap();
}
}
}
x_227 = r_226;
{ let __nm_s = x_154.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6afa7963::C0 => {
r_234 = x_227;
}
__nm_Tstd_Option_6afa7963::C1(__f0) => {
let mut v_228: Tstrata_types_Result_d2fe202b;
v_228 = __f0.clone();
r_234 = k_strata_kernel_json_de_types_UiAction_ca0344ca_o15(v_228, x_227);
}
_ => {
__nm_trap();
}
}
}
x_235 = r_234;
{ let __nm_s = x_162.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6afa7963::C0 => {
r_242 = x_235;
}
__nm_Tstd_Option_6afa7963::C1(__f0) => {
let mut v_236: Tstrata_types_Result_d2fe202b;
v_236 = __f0.clone();
r_242 = k_strata_kernel_json_de_types_UiAction_ca0344ca_o16(v_236, x_235);
}
_ => {
__nm_trap();
}
}
}
x_243 = r_242;
{ let __nm_s = x_172.clone();
match &*__nm_s.v {
__nm_Tstd_Option_8f6c85c8::C0 => {
r_250 = x_243;
}
__nm_Tstd_Option_8f6c85c8::C1(__f0) => {
let mut v_244: Tstrata_types_Result_6d27ba69;
v_244 = __f0.clone();
r_250 = k_strata_kernel_json_de_types_UiAction_ca0344ca_o17(v_244, x_243);
}
_ => {
__nm_trap();
}
}
}
x_251 = r_250;
{ let __nm_s = x_180.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6afa7963::C0 => {
r_258 = x_251;
}
__nm_Tstd_Option_6afa7963::C1(__f0) => {
let mut v_252: Tstrata_types_Result_d2fe202b;
v_252 = __f0.clone();
r_258 = k_strata_kernel_json_de_types_UiAction_ca0344ca_o18(v_252, x_251);
}
_ => {
__nm_trap();
}
}
}
x_259 = r_258;
{ let __nm_s = x_187.clone();
match &*__nm_s.v {
__nm_Tstd_Option_7bb69dc1::C0 => {
r_266 = x_259;
}
__nm_Tstd_Option_7bb69dc1::C1(__f0) => {
let mut v_260: Tstrata_types_Result_edda9cb5;
v_260 = __f0.clone();
r_266 = k_strata_kernel_json_de_types_UiAction_ca0344ca_o19(v_260, x_259);
}
_ => {
__nm_trap();
}
}
}
x_267 = r_266;
{ let __nm_s = x_194.clone();
match &*__nm_s.v {
__nm_Tstd_Option_dc857174::C0 => {
r_274 = x_267;
}
__nm_Tstd_Option_dc857174::C1(__f0) => {
let mut v_268: Tstrata_types_Result_142da949;
v_268 = __f0.clone();
r_274 = k_strata_kernel_json_de_types_UiAction_ca0344ca_o20(v_268, x_267);
}
_ => {
__nm_trap();
}
}
}
x_275 = r_274;
{ let __nm_s = x_202.clone();
match &*__nm_s.v {
__nm_Tstd_Option_a17c2a0c::C0 => {
r_282 = x_275;
}
__nm_Tstd_Option_a17c2a0c::C1(__f0) => {
let mut v_276: Tstrata_types_Result_723cc801;
v_276 = __f0.clone();
r_282 = k_strata_kernel_json_de_types_UiAction_ca0344ca_o21(v_276, x_275);
}
_ => {
__nm_trap();
}
}
}
x_283 = r_282;
t_284 = k_strata_kernel_json_de_types_UiAction_ca0344ca_k8fe7b107();
t_285 = t_284;
t_287 = 0u64;
t_288 = (x_283.len() as u64);
'l_L_289: loop {
__nm_tick("strata.kernel.json.de.types.UiAction");
let mut t_286: Tstd_Tuple2_c93ae201;
let mut r_293: Tstd_Option_28373926;
if ((((t_287) >= (t_288)) as u8)) != 0 {
break 'l_L_289;
} else {
}
t_286 = x_283[__nm_ix(t_287)].clone();
{ let __nm_s = t_285.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_293 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_286)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_290: Tstd_Tuple2_c93ae201;
v_290 = __f0.clone();
r_293 = k_strata_kernel_json_de_types_UiAction_ca0344ca_o22(t_286, v_290, t_285);
}
_ => {
__nm_trap();
}
}
}
t_285 = r_293;
t_287 = (t_287).wrapping_add(1u64);
}
{ let __nm_s = t_285;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
r_346 = k_strata_kernel_json_de_types_UiAction_ca0344ca_o6(x_132, x_139, x_146, x_154, x_162, x_172, x_180, x_187, x_194, x_202);
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_345: Tstd_Tuple2_c93ae201;
v_345 = __f0;
r_346 = Tstrata_types_Result_f16f18d7 { v: Arc::new(__nm_Tstrata_types_Result_f16f18d7::C1(v_345.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_347 = r_346;
return r_347;
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_o6(mut x_132: Tstd_Option_f2e77094, mut x_139: Tstd_Option_f2e77094, mut x_146: Tstd_Option_7644f3f6, mut x_154: Tstd_Option_6afa7963, mut x_162: Tstd_Option_6afa7963, mut x_172: Tstd_Option_8f6c85c8, mut x_180: Tstd_Option_6afa7963, mut x_187: Tstd_Option_7bb69dc1, mut x_194: Tstd_Option_dc857174, mut x_202: Tstd_Option_a17c2a0c) -> Tstrata_types_Result_f16f18d7 {
let mut r_295: Tstrata_types_Result_bf59562b;
let mut r_344: Tstrata_types_Result_f16f18d7;
let mut r_346: Tstrata_types_Result_f16f18d7;
{ let __nm_s = x_132;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_295 = k_strata_kernel_json_de_types_UiAction_ca0344ca_kf06fb49c();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_294: Tstrata_types_Result_bf59562b;
v_294 = __f0;
r_295 = v_294;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_295;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_296: Arc<String>;
let mut r_298: Tstrata_types_Result_bf59562b;
let mut r_342: Tstrata_types_Result_f16f18d7;
v_296 = __f0;
{ let __nm_s = x_139;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_298 = k_strata_kernel_json_de_types_UiAction_ca0344ca_k1fcf7837();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_297: Tstrata_types_Result_bf59562b;
v_297 = __f0;
r_298 = v_297;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_298;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_299: Arc<String>;
let mut r_301: Tstrata_types_Result_f42fbd00;
let mut r_340: Tstrata_types_Result_f16f18d7;
v_299 = __f0;
{ let __nm_s = x_146;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7644f3f6::C0 => {
r_301 = k_strata_kernel_json_de_types_UiAction_ca0344ca_kcbc6ca1f();
}
__nm_Tstd_Option_7644f3f6::C1(__f0) => {
let mut v_300: Tstrata_types_Result_f42fbd00;
v_300 = __f0;
r_301 = v_300;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_301;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f42fbd00::C0(__f0) => {
let mut v_302: Tstrata_types_TenantOperationId;
let mut r_304: Tstrata_types_Result_d2fe202b;
let mut r_338: Tstrata_types_Result_f16f18d7;
v_302 = __f0;
{ let __nm_s = x_154;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6afa7963::C0 => {
r_304 = k_strata_kernel_json_de_types_UiAction_ca0344ca_kdc9c5781();
}
__nm_Tstd_Option_6afa7963::C1(__f0) => {
let mut v_303: Tstrata_types_Result_d2fe202b;
v_303 = __f0;
r_304 = v_303;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_304;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d2fe202b::C0(__f0) => {
let mut v_305: Tstd_Option_ac72a09a;
let mut r_307: Tstrata_types_Result_d2fe202b;
let mut r_336: Tstrata_types_Result_f16f18d7;
v_305 = __f0;
{ let __nm_s = x_162;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6afa7963::C0 => {
r_307 = k_strata_kernel_json_de_types_UiAction_ca0344ca_kdc9c5781();
}
__nm_Tstd_Option_6afa7963::C1(__f0) => {
let mut v_306: Tstrata_types_Result_d2fe202b;
v_306 = __f0;
r_307 = v_306;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_307;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d2fe202b::C0(__f0) => {
let mut v_308: Tstd_Option_ac72a09a;
let mut r_310: Tstrata_types_Result_6d27ba69;
let mut r_334: Tstrata_types_Result_f16f18d7;
v_308 = __f0;
{ let __nm_s = x_172;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8f6c85c8::C0 => {
r_310 = k_strata_kernel_json_de_types_UiAction_ca0344ca_kdef0e889();
}
__nm_Tstd_Option_8f6c85c8::C1(__f0) => {
let mut v_309: Tstrata_types_Result_6d27ba69;
v_309 = __f0;
r_310 = v_309;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_310;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6d27ba69::C0(__f0) => {
let mut v_311: Tstd_Map_f7883c28;
let mut r_313: Tstrata_types_Result_d2fe202b;
let mut r_332: Tstrata_types_Result_f16f18d7;
v_311 = __f0;
{ let __nm_s = x_180;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6afa7963::C0 => {
r_313 = k_strata_kernel_json_de_types_UiAction_ca0344ca_kdc9c5781();
}
__nm_Tstd_Option_6afa7963::C1(__f0) => {
let mut v_312: Tstrata_types_Result_d2fe202b;
v_312 = __f0;
r_313 = v_312;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_313;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d2fe202b::C0(__f0) => {
let mut v_314: Tstd_Option_ac72a09a;
let mut r_316: Tstrata_types_Result_edda9cb5;
let mut r_330: Tstrata_types_Result_f16f18d7;
v_314 = __f0;
{ let __nm_s = x_187;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7bb69dc1::C0 => {
r_316 = k_strata_kernel_json_de_types_UiAction_ca0344ca_k7ab47930();
}
__nm_Tstd_Option_7bb69dc1::C1(__f0) => {
let mut v_315: Tstrata_types_Result_edda9cb5;
v_315 = __f0;
r_316 = v_315;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_316;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_edda9cb5::C0(__f0) => {
let mut v_317: Tstrata_types_UiOutcome;
let mut r_319: Tstrata_types_Result_142da949;
let mut r_328: Tstrata_types_Result_f16f18d7;
v_317 = __f0;
{ let __nm_s = x_194;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dc857174::C0 => {
r_319 = k_strata_kernel_json_de_types_UiAction_ca0344ca_k0bae9917();
}
__nm_Tstd_Option_dc857174::C1(__f0) => {
let mut v_318: Tstrata_types_Result_142da949;
v_318 = __f0;
r_319 = v_318;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_319;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_142da949::C0(__f0) => {
let mut v_320: Tstrata_types_UiErrorDisplay;
let mut r_322: Tstrata_types_Result_723cc801;
let mut r_326: Tstrata_types_Result_f16f18d7;
v_320 = __f0;
{ let __nm_s = x_202;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a17c2a0c::C0 => {
r_322 = k_strata_kernel_json_de_types_UiAction_ca0344ca_k2e0cd5a6();
}
__nm_Tstd_Option_a17c2a0c::C1(__f0) => {
let mut v_321: Tstrata_types_Result_723cc801;
v_321 = __f0;
r_322 = v_321;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_322;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_723cc801::C0(__f0) => {
let mut v_323: Tstd_Option_3624ff86;
let mut t_324: Tstrata_types_UiAction;
v_323 = __f0;
t_324 = Tstrata_types_UiAction { f_0: v_296, f_1: v_299, f_2: v_302, f_3: v_305, f_4: v_308, f_5: v_311, f_6: v_314, f_7: v_317, f_8: v_320, f_9: v_323 };
r_326 = Tstrata_types_Result_f16f18d7 { v: Arc::new(__nm_Tstrata_types_Result_f16f18d7::C0(t_324)) };
}
__nm_Tstrata_types_Result_723cc801::C1(__f0) => {
let mut v_325: Arc<String>;
v_325 = __f0;
r_326 = Tstrata_types_Result_f16f18d7 { v: Arc::new(__nm_Tstrata_types_Result_f16f18d7::C1(v_325)) };
}
_ => {
__nm_trap();
}
}
}
r_328 = r_326;
}
__nm_Tstrata_types_Result_142da949::C1(__f0) => {
let mut v_327: Arc<String>;
v_327 = __f0;
r_328 = Tstrata_types_Result_f16f18d7 { v: Arc::new(__nm_Tstrata_types_Result_f16f18d7::C1(v_327)) };
}
_ => {
__nm_trap();
}
}
}
r_330 = r_328;
}
__nm_Tstrata_types_Result_edda9cb5::C1(__f0) => {
let mut v_329: Arc<String>;
v_329 = __f0;
r_330 = Tstrata_types_Result_f16f18d7 { v: Arc::new(__nm_Tstrata_types_Result_f16f18d7::C1(v_329)) };
}
_ => {
__nm_trap();
}
}
}
r_332 = r_330;
}
__nm_Tstrata_types_Result_d2fe202b::C1(__f0) => {
let mut v_331: Arc<String>;
v_331 = __f0;
r_332 = Tstrata_types_Result_f16f18d7 { v: Arc::new(__nm_Tstrata_types_Result_f16f18d7::C1(v_331)) };
}
_ => {
__nm_trap();
}
}
}
r_334 = r_332;
}
__nm_Tstrata_types_Result_6d27ba69::C1(__f0) => {
let mut v_333: Arc<String>;
v_333 = __f0;
r_334 = Tstrata_types_Result_f16f18d7 { v: Arc::new(__nm_Tstrata_types_Result_f16f18d7::C1(v_333)) };
}
_ => {
__nm_trap();
}
}
}
r_336 = r_334;
}
__nm_Tstrata_types_Result_d2fe202b::C1(__f0) => {
let mut v_335: Arc<String>;
v_335 = __f0;
r_336 = Tstrata_types_Result_f16f18d7 { v: Arc::new(__nm_Tstrata_types_Result_f16f18d7::C1(v_335)) };
}
_ => {
__nm_trap();
}
}
}
r_338 = r_336;
}
__nm_Tstrata_types_Result_d2fe202b::C1(__f0) => {
let mut v_337: Arc<String>;
v_337 = __f0;
r_338 = Tstrata_types_Result_f16f18d7 { v: Arc::new(__nm_Tstrata_types_Result_f16f18d7::C1(v_337)) };
}
_ => {
__nm_trap();
}
}
}
r_340 = r_338;
}
__nm_Tstrata_types_Result_f42fbd00::C1(__f0) => {
let mut v_339: Arc<String>;
v_339 = __f0;
r_340 = Tstrata_types_Result_f16f18d7 { v: Arc::new(__nm_Tstrata_types_Result_f16f18d7::C1(v_339)) };
}
_ => {
__nm_trap();
}
}
}
r_342 = r_340;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_341: Arc<String>;
v_341 = __f0;
r_342 = Tstrata_types_Result_f16f18d7 { v: Arc::new(__nm_Tstrata_types_Result_f16f18d7::C1(v_341)) };
}
_ => {
__nm_trap();
}
}
}
r_344 = r_342;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_343: Arc<String>;
v_343 = __f0;
r_344 = Tstrata_types_Result_f16f18d7 { v: Arc::new(__nm_Tstrata_types_Result_f16f18d7::C1(v_343)) };
}
_ => {
__nm_trap();
}
}
}
r_346 = r_344;
return r_346;
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_o7(mut v_150: Tstrata_types_Json) -> Tstd_Option_6afa7963 {
let mut t_151: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_152: Tstrata_types_Result_d2fe202b;
let mut r_153: Tstd_Option_6afa7963;
t_151 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_152 = k_strata_kernel_json_de_option_67999e6b_u(t_151, v_150);
r_153 = Tstd_Option_6afa7963 { v: Arc::new(__nm_Tstd_Option_6afa7963::C1(t_152)) };
return r_153;
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_o8(mut v_158: Tstrata_types_Json) -> Tstd_Option_6afa7963 {
let mut t_159: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_160: Tstrata_types_Result_d2fe202b;
let mut r_161: Tstd_Option_6afa7963;
t_159 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_160 = k_strata_kernel_json_de_option_67999e6b_u(t_159, v_158);
r_161 = Tstd_Option_6afa7963 { v: Arc::new(__nm_Tstd_Option_6afa7963::C1(t_160)) };
return r_161;
}

pub fn k_strata_kernel_json_de_types_UiAction_ca0344ca_o9(mut v_166: Tstrata_types_Json) -> Tstd_Option_8f6c85c8 {
let mut t_167: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_168: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>;
let mut t_169: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_170: Tstrata_types_Result_6d27ba69;
let mut r_171: Tstd_Option_8f6c85c8;
t_167 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_168 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_key_str_3c875d3e(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) };
t_169 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_170 = k_strata_kernel_json_de_map_70f2d6a0_u(t_167, t_168, t_169, v_166);
r_171 = Tstd_Option_8f6c85c8 { v: Arc::new(__nm_Tstd_Option_8f6c85c8::C1(t_170)) };
return r_171;
}

pub fn k_strata_kernel_json_de_types_UiControl_a058f67c(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_aa077a26 {
let mut r_162: Tstrata_types_Result_aa077a26;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_5: Arc<String>;
v_5 = __f0.clone();
r_162 = k_strata_kernel_json_de_types_UiControl_a058f67c_o0(v_5);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_37: Tstd_Map_3e2222ea;
v_37 = __f0.clone();
r_162 = k_strata_kernel_json_de_types_UiControl_a058f67c_o1(v_37);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_UiControl_a058f67c_k49cb5af7();
r_162 = k_strata_kernel_json_de_invalid_a322dd46_u(a0, t_0);
}
}
}
return r_162;
}

pub fn k_strata_kernel_json_de_types_UiControl_a058f67c_o1(mut v_37: Tstd_Map_3e2222ea) -> Tstrata_types_Result_aa077a26 {
let mut t_38: Big;
let mut t_39: Big;
let mut t_40: u8;
let mut r_161: Tstrata_types_Result_aa077a26;
let mut r_162: Tstrata_types_Result_aa077a26;
t_38 = k_std_map_size_a9803e75(v_37.clone());
t_39 = Big::S(1i64);
t_40 = __nm_beq(t_38, t_39);
if (t_40) != 0 {
let mut t_41: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_42: Big;
let mut t_43: Big;
let mut t_44: Tstd_Tuple2_10f8778a;
let mut t_45: Arc<String>;
let mut t_46: u8;
let mut r_160: Tstrata_types_Result_aa077a26;
t_41 = k_std_map_entries_cdcfb600(v_37);
t_42 = Big::S(0i64);
t_43 = __nm_bofu((((t_41.len() as u64)) as u128));
if (((__nm_blt(t_42.clone(), Big::S(0i64))) | (__nm_ble(t_43, t_42.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiControl", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_44 = {t_41}[__nm_ix(((__nm_btos(t_42)) as u64))].clone();
t_45 = k_strata_kernel_json_de_types_UiControl_a058f67c_kac398506();
t_46 = __nm_seq(&*{t_44.f_0.clone()}, &*{t_45});
if (t_46) != 0 {
let mut r_57: Tstrata_types_Result_aa077a26;
{ let __nm_s = t_44.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_57 = k_strata_kernel_json_de_types_UiControl_a058f67c_kecefc048();
}
_ => {
let mut t_48: Arc<String>;
t_48 = k_strata_kernel_json_de_types_UiControl_a058f67c_k32842f82();
r_57 = k_strata_kernel_json_de_invalid_a322dd46_u(t_44.f_1, t_48);
}
}
}
r_160 = r_57;
} else {
let mut t_58: Arc<String>;
let mut t_59: u8;
let mut r_159: Tstrata_types_Result_aa077a26;
t_58 = k_strata_kernel_json_de_types_UiControl_a058f67c_k32af4b94();
t_59 = __nm_seq(&*{t_44.f_0.clone()}, &*{t_58});
if (t_59) != 0 {
let mut r_70: Tstrata_types_Result_aa077a26;
{ let __nm_s = t_44.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_70 = k_strata_kernel_json_de_types_UiControl_a058f67c_k339090dd();
}
_ => {
let mut t_61: Arc<String>;
t_61 = k_strata_kernel_json_de_types_UiControl_a058f67c_k32842f82();
r_70 = k_strata_kernel_json_de_invalid_a322dd46_u(t_44.f_1, t_61);
}
}
}
r_159 = r_70;
} else {
let mut t_71: Arc<String>;
let mut t_72: u8;
let mut r_158: Tstrata_types_Result_aa077a26;
t_71 = k_strata_kernel_json_de_types_UiControl_a058f67c_k451c7560();
t_72 = __nm_seq(&*{t_44.f_0.clone()}, &*{t_71});
if (t_72) != 0 {
let mut r_83: Tstrata_types_Result_aa077a26;
{ let __nm_s = t_44.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_83 = k_strata_kernel_json_de_types_UiControl_a058f67c_k3ac3259b();
}
_ => {
let mut t_74: Arc<String>;
t_74 = k_strata_kernel_json_de_types_UiControl_a058f67c_k32842f82();
r_83 = k_strata_kernel_json_de_invalid_a322dd46_u(t_44.f_1, t_74);
}
}
}
r_158 = r_83;
} else {
let mut t_84: Arc<String>;
let mut t_85: u8;
let mut r_157: Tstrata_types_Result_aa077a26;
t_84 = k_strata_kernel_json_de_types_UiControl_a058f67c_kd4c4c3fb();
t_85 = __nm_seq(&*{t_44.f_0.clone()}, &*{t_84});
if (t_85) != 0 {
let mut r_96: Tstrata_types_Result_aa077a26;
{ let __nm_s = t_44.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_96 = k_strata_kernel_json_de_types_UiControl_a058f67c_k3174e84f();
}
_ => {
let mut t_87: Arc<String>;
t_87 = k_strata_kernel_json_de_types_UiControl_a058f67c_k32842f82();
r_96 = k_strata_kernel_json_de_invalid_a322dd46_u(t_44.f_1, t_87);
}
}
}
r_157 = r_96;
} else {
let mut t_97: Arc<String>;
let mut t_98: u8;
let mut r_156: Tstrata_types_Result_aa077a26;
t_97 = k_strata_kernel_json_de_types_UiControl_a058f67c_kbe98f6aa();
t_98 = __nm_seq(&*{t_44.f_0.clone()}, &*{t_97});
if (t_98) != 0 {
let mut r_109: Tstrata_types_Result_aa077a26;
{ let __nm_s = t_44.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_109 = k_strata_kernel_json_de_types_UiControl_a058f67c_kd9cdd23b();
}
_ => {
let mut t_100: Arc<String>;
t_100 = k_strata_kernel_json_de_types_UiControl_a058f67c_k32842f82();
r_109 = k_strata_kernel_json_de_invalid_a322dd46_u(t_44.f_1, t_100);
}
}
}
r_156 = r_109;
} else {
let mut t_110: Arc<String>;
let mut t_111: u8;
let mut r_155: Tstrata_types_Result_aa077a26;
t_110 = k_strata_kernel_json_de_types_UiControl_a058f67c_k80906d93();
t_111 = __nm_seq(&*{t_44.f_0.clone()}, &*{t_110});
if (t_111) != 0 {
let mut r_122: Tstrata_types_Result_aa077a26;
{ let __nm_s = t_44.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_122 = k_strata_kernel_json_de_types_UiControl_a058f67c_k0c24c572();
}
_ => {
let mut t_113: Arc<String>;
t_113 = k_strata_kernel_json_de_types_UiControl_a058f67c_k32842f82();
r_122 = k_strata_kernel_json_de_invalid_a322dd46_u(t_44.f_1, t_113);
}
}
}
r_155 = r_122;
} else {
let mut t_123: Arc<String>;
let mut t_124: u8;
let mut r_154: Tstrata_types_Result_aa077a26;
t_123 = k_strata_kernel_json_de_types_UiControl_a058f67c_kfcdcd20b();
t_124 = __nm_seq(&*{t_44.f_0.clone()}, &*{t_123});
if (t_124) != 0 {
let mut r_135: Tstrata_types_Result_aa077a26;
{ let __nm_s = t_44.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_135 = k_strata_kernel_json_de_types_UiControl_a058f67c_kb190ea55();
}
_ => {
let mut t_126: Arc<String>;
t_126 = k_strata_kernel_json_de_types_UiControl_a058f67c_k32842f82();
r_135 = k_strata_kernel_json_de_invalid_a322dd46_u(t_44.f_1, t_126);
}
}
}
r_154 = r_135;
} else {
let mut t_136: Arc<String>;
let mut t_137: u8;
let mut r_153: Tstrata_types_Result_aa077a26;
t_136 = k_strata_kernel_json_de_types_UiControl_a058f67c_kaebcccd0();
t_137 = __nm_seq(&*{t_44.f_0.clone()}, &*{t_136});
if (t_137) != 0 {
let mut r_148: Tstrata_types_Result_aa077a26;
{ let __nm_s = t_44.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_148 = k_strata_kernel_json_de_types_UiControl_a058f67c_k865c50f1();
}
_ => {
let mut t_139: Arc<String>;
t_139 = k_strata_kernel_json_de_types_UiControl_a058f67c_k32842f82();
r_148 = k_strata_kernel_json_de_invalid_a322dd46_u(t_44.f_1, t_139);
}
}
}
r_153 = r_148;
} else {
let mut t_149: Arc<String>;
let mut t_150: Arc<String>;
let mut t_151: Arc<String>;
let mut t_152: Arc<String>;
t_149 = k_strata_kernel_json_de_types_UiControl_a058f67c_k6ac0f822();
t_150 = __nm_cat(t_149, &*{t_44.f_0});
t_151 = k_strata_kernel_json_de_types_UiControl_a058f67c_k91b7cee2();
t_152 = __nm_cat(t_150, &*{t_151});
r_153 = Tstrata_types_Result_aa077a26 { v: Arc::new(__nm_Tstrata_types_Result_aa077a26::C1(t_152)) };
}
r_154 = r_153;
}
r_155 = r_154;
}
r_156 = r_155;
}
r_157 = r_156;
}
r_158 = r_157;
}
r_159 = r_158;
}
r_160 = r_159;
}
r_161 = r_160;
} else {
r_161 = k_strata_kernel_json_de_types_UiControl_a058f67c_k885e00af();
}
r_162 = r_161;
return r_162;
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_c59f2064 {
let mut r_383: Tstrata_types_Result_c59f2064;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_5: Arc<String>;
v_5 = __f0.clone();
r_383 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_o0(v_5);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_76: Tstd_Map_3e2222ea;
v_76 = __f0.clone();
r_383 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_o1(v_76);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k4728baeb();
r_383 = k_strata_kernel_json_de_invalid_94b2e576_u(a0, t_0);
}
}
}
return r_383;
}

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k077cacb1__nm_init() -> Arc<String> {
return Arc::new(String::from("person"));
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k077cacb1() -> Arc<String> { __nm_konst(11146575064559507704u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k077cacb1", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k077cacb1__nm_init) }

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k08664232__nm_init() -> Tstrata_types_Result_c59f2064 {
let mut t_0: Tstrata_types_UiDisplayType;
t_0 = Tstrata_types_UiDisplayType { v: Arc::new(__nm_Tstrata_types_UiDisplayType::C20) };
return Tstrata_types_Result_c59f2064 { v: Arc::new(__nm_Tstrata_types_Result_c59f2064::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k08664232() -> Tstrata_types_Result_c59f2064 { __nm_konst(5318488408232310089u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k08664232", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k08664232__nm_init) }

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k08686cc2__nm_init() -> Arc<String> {
return Arc::new(String::from("percent"));
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k08686cc2() -> Arc<String> { __nm_konst(10595949443688692285u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k08686cc2", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k08686cc2__nm_init) }

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k1a5c70df__nm_init() -> Arc<String> {
return Arc::new(String::from("`, expected one of `text`, `rich-text`, `datetime`, `date`, `duration`, `count`, `number`, `money`, `percent`, `boolean`, `status`, `choice`, `person`, `reference`, `references`, `tags`, `language`, `media`, `url`, `email`, `code`"));
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k1a5c70df() -> Arc<String> { __nm_konst(11425020784950246666u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k1a5c70df", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k1a5c70df__nm_init) }

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k2b9cc2d5__nm_init() -> Arc<String> {
return Arc::new(String::from("references"));
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k2b9cc2d5() -> Arc<String> { __nm_konst(16419526247878754163u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k2b9cc2d5", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k2b9cc2d5__nm_init) }

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k2dad3404__nm_init() -> Arc<String> {
return Arc::new(String::from("reference"));
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k2dad3404() -> Arc<String> { __nm_konst(14397223479051815341u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k2dad3404", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k2dad3404__nm_init) }

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k35751239__nm_init() -> Arc<String> {
return Arc::new(String::from("duration"));
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k35751239() -> Arc<String> { __nm_konst(5770573034124354893u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k35751239", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k35751239__nm_init) }

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k392bd960__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown variant `"));
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k392bd960() -> Arc<String> { __nm_konst(326017579989197146u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k392bd960", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k392bd960__nm_init) }

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k3baa9dbe__nm_init() -> Tstrata_types_Result_c59f2064 {
let mut t_0: Tstrata_types_UiDisplayType;
t_0 = Tstrata_types_UiDisplayType { v: Arc::new(__nm_Tstrata_types_UiDisplayType::C7) };
return Tstrata_types_Result_c59f2064 { v: Arc::new(__nm_Tstrata_types_Result_c59f2064::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k3baa9dbe() -> Tstrata_types_Result_c59f2064 { __nm_konst(11885414640203039517u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k3baa9dbe", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k3baa9dbe__nm_init) }

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k3ee5abdd__nm_init() -> Tstrata_types_Result_c59f2064 {
let mut t_0: Tstrata_types_UiDisplayType;
t_0 = Tstrata_types_UiDisplayType { v: Arc::new(__nm_Tstrata_types_UiDisplayType::C18) };
return Tstrata_types_Result_c59f2064 { v: Arc::new(__nm_Tstrata_types_Result_c59f2064::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k3ee5abdd() -> Tstrata_types_Result_c59f2064 { __nm_konst(9919505681952157356u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k3ee5abdd", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k3ee5abdd__nm_init) }

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k4728baeb__nm_init() -> Arc<String> {
return Arc::new(String::from("string or map"));
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k4728baeb() -> Arc<String> { __nm_konst(3681084515719306384u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k4728baeb", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k4728baeb__nm_init) }

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k47609b96__nm_init() -> Tstrata_types_Result_c59f2064 {
let mut t_0: Tstrata_types_UiDisplayType;
t_0 = Tstrata_types_UiDisplayType { v: Arc::new(__nm_Tstrata_types_UiDisplayType::C3) };
return Tstrata_types_Result_c59f2064 { v: Arc::new(__nm_Tstrata_types_Result_c59f2064::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k47609b96() -> Tstrata_types_Result_c59f2064 { __nm_konst(3879737938212926179u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k47609b96", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k47609b96__nm_init) }

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k47f14c71__nm_init() -> Arc<String> {
return Arc::new(String::from("media"));
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k47f14c71() -> Arc<String> { __nm_konst(11188430834401125350u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k47f14c71", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k47f14c71__nm_init) }

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k51b6d53b__nm_init() -> Tstrata_types_Result_c59f2064 {
let mut t_0: Tstrata_types_UiDisplayType;
t_0 = Tstrata_types_UiDisplayType { v: Arc::new(__nm_Tstrata_types_UiDisplayType::C17) };
return Tstrata_types_Result_c59f2064 { v: Arc::new(__nm_Tstrata_types_Result_c59f2064::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k51b6d53b() -> Tstrata_types_Result_c59f2064 { __nm_konst(9008402209397631432u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k51b6d53b", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k51b6d53b__nm_init) }

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k547228f2__nm_init() -> Tstrata_types_Result_c59f2064 {
let mut t_0: Tstrata_types_UiDisplayType;
t_0 = Tstrata_types_UiDisplayType { v: Arc::new(__nm_Tstrata_types_UiDisplayType::C12) };
return Tstrata_types_Result_c59f2064 { v: Arc::new(__nm_Tstrata_types_Result_c59f2064::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k547228f2() -> Tstrata_types_Result_c59f2064 { __nm_konst(9277167907418774645u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k547228f2", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k547228f2__nm_init) }

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k5c2428a5__nm_init() -> Tstrata_types_Result_c59f2064 {
let mut t_0: Tstrata_types_UiDisplayType;
t_0 = Tstrata_types_UiDisplayType { v: Arc::new(__nm_Tstrata_types_UiDisplayType::C13) };
return Tstrata_types_Result_c59f2064 { v: Arc::new(__nm_Tstrata_types_Result_c59f2064::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k5c2428a5() -> Tstrata_types_Result_c59f2064 { __nm_konst(6655935155131401816u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k5c2428a5", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k5c2428a5__nm_init) }

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k65159244__nm_init() -> Tstrata_types_Result_c59f2064 {
let mut t_0: Tstrata_types_UiDisplayType;
t_0 = Tstrata_types_UiDisplayType { v: Arc::new(__nm_Tstrata_types_UiDisplayType::C10) };
return Tstrata_types_Result_c59f2064 { v: Arc::new(__nm_Tstrata_types_Result_c59f2064::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k65159244() -> Tstrata_types_Result_c59f2064 { __nm_konst(16471673946347897643u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k65159244", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k65159244__nm_init) }

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k65b914ab__nm_init() -> Arc<String> {
return Arc::new(String::from("count"));
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k65b914ab() -> Arc<String> { __nm_konst(7091266435425923513u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k65b914ab", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k65b914ab__nm_init) }

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k6b166f73__nm_init() -> Arc<String> {
return Arc::new(String::from("number"));
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k6b166f73() -> Arc<String> { __nm_konst(17347318870639660121u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k6b166f73", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k6b166f73__nm_init) }

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k6e9f6693__nm_init() -> Arc<String> {
return Arc::new(String::from("boolean"));
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k6e9f6693() -> Arc<String> { __nm_konst(17177487512588040457u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k6e9f6693", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k6e9f6693__nm_init) }

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k7d04d1f7__nm_init() -> Tstrata_types_Result_c59f2064 {
let mut t_0: Tstrata_types_UiDisplayType;
t_0 = Tstrata_types_UiDisplayType { v: Arc::new(__nm_Tstrata_types_UiDisplayType::C0) };
return Tstrata_types_Result_c59f2064 { v: Arc::new(__nm_Tstrata_types_Result_c59f2064::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k7d04d1f7() -> Tstrata_types_Result_c59f2064 { __nm_konst(10482772461500022834u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k7d04d1f7", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k7d04d1f7__nm_init) }

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k82838ff1__nm_init() -> Arc<String> {
return Arc::new(String::from("date"));
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k82838ff1() -> Arc<String> { __nm_konst(1424011735443326503u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k82838ff1", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k82838ff1__nm_init) }

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k857e4c92__nm_init() -> Tstrata_types_Result_c59f2064 {
let mut t_0: Tstrata_types_UiDisplayType;
t_0 = Tstrata_types_UiDisplayType { v: Arc::new(__nm_Tstrata_types_UiDisplayType::C16) };
return Tstrata_types_Result_c59f2064 { v: Arc::new(__nm_Tstrata_types_Result_c59f2064::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k857e4c92() -> Tstrata_types_Result_c59f2064 { __nm_konst(654777051936851053u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k857e4c92", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k857e4c92__nm_init) }

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k904e3376__nm_init() -> Tstrata_types_Result_c59f2064 {
let mut t_0: Tstrata_types_UiDisplayType;
t_0 = Tstrata_types_UiDisplayType { v: Arc::new(__nm_Tstrata_types_UiDisplayType::C9) };
return Tstrata_types_Result_c59f2064 { v: Arc::new(__nm_Tstrata_types_Result_c59f2064::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k904e3376() -> Tstrata_types_Result_c59f2064 { __nm_konst(17549048840234241524u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k904e3376", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k904e3376__nm_init) }

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k95a620a0__nm_init() -> Tstrata_types_Result_c59f2064 {
let mut t_0: Tstrata_types_UiDisplayType;
t_0 = Tstrata_types_UiDisplayType { v: Arc::new(__nm_Tstrata_types_UiDisplayType::C1) };
return Tstrata_types_Result_c59f2064 { v: Arc::new(__nm_Tstrata_types_Result_c59f2064::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k95a620a0() -> Tstrata_types_Result_c59f2064 { __nm_konst(13794668446942943832u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k95a620a0", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k95a620a0__nm_init) }

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k9a7f636f__nm_init() -> Arc<String> {
return Arc::new(String::from("text"));
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k9a7f636f() -> Arc<String> { __nm_konst(6266015658880249951u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k9a7f636f", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k9a7f636f__nm_init) }

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k9c385c6e__nm_init() -> Tstrata_types_Result_c59f2064 {
let mut t_0: Tstrata_types_UiDisplayType;
t_0 = Tstrata_types_UiDisplayType { v: Arc::new(__nm_Tstrata_types_UiDisplayType::C6) };
return Tstrata_types_Result_c59f2064 { v: Arc::new(__nm_Tstrata_types_Result_c59f2064::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k9c385c6e() -> Tstrata_types_Result_c59f2064 { __nm_konst(10014742260426211763u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k9c385c6e", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k9c385c6e__nm_init) }

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ka3239f3e__nm_init() -> Arc<String> {
return Arc::new(String::from("email"));
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ka3239f3e() -> Arc<String> { __nm_konst(14123182384552354145u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ka3239f3e", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ka3239f3e__nm_init) }

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kb25e1496__nm_init() -> Arc<String> {
return Arc::new(String::from("money"));
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kb25e1496() -> Arc<String> { __nm_konst(11356594389310447948u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kb25e1496", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kb25e1496__nm_init) }

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kb44b5b1c__nm_init() -> Tstrata_types_Result_c59f2064 {
return Tstrata_types_Result_c59f2064 { v: Arc::new(__nm_Tstrata_types_Result_c59f2064::C1(Arc::new(String::from("invalid value: map, expected map with a single key")))) };
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kb44b5b1c() -> Tstrata_types_Result_c59f2064 { __nm_konst(10724440025010875895u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kb44b5b1c", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kb44b5b1c__nm_init) }

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kb76b5681__nm_init() -> Tstrata_types_Result_c59f2064 {
let mut t_0: Tstrata_types_UiDisplayType;
t_0 = Tstrata_types_UiDisplayType { v: Arc::new(__nm_Tstrata_types_UiDisplayType::C15) };
return Tstrata_types_Result_c59f2064 { v: Arc::new(__nm_Tstrata_types_Result_c59f2064::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kb76b5681() -> Tstrata_types_Result_c59f2064 { __nm_konst(7517869436500531884u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kb76b5681", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kb76b5681__nm_init) }

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kbb4aa9fb__nm_init() -> Tstrata_types_Result_c59f2064 {
let mut t_0: Tstrata_types_UiDisplayType;
t_0 = Tstrata_types_UiDisplayType { v: Arc::new(__nm_Tstrata_types_UiDisplayType::C11) };
return Tstrata_types_Result_c59f2064 { v: Arc::new(__nm_Tstrata_types_Result_c59f2064::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kbb4aa9fb() -> Tstrata_types_Result_c59f2064 { __nm_konst(12571607250330863987u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kbb4aa9fb", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kbb4aa9fb__nm_init) }

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kc6c9e3f7__nm_init() -> Tstrata_types_Result_c59f2064 {
let mut t_0: Tstrata_types_UiDisplayType;
t_0 = Tstrata_types_UiDisplayType { v: Arc::new(__nm_Tstrata_types_UiDisplayType::C19) };
return Tstrata_types_Result_c59f2064 { v: Arc::new(__nm_Tstrata_types_Result_c59f2064::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kc6c9e3f7() -> Tstrata_types_Result_c59f2064 { __nm_konst(8455209188120481278u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kc6c9e3f7", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kc6c9e3f7__nm_init) }

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kc9d45dca__nm_init() -> Arc<String> {
return Arc::new(String::from("language"));
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kc9d45dca() -> Arc<String> { __nm_konst(15201272121641176015u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kc9d45dca", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kc9d45dca__nm_init) }

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kca0a1c94__nm_init() -> Tstrata_types_Result_c59f2064 {
let mut t_0: Tstrata_types_UiDisplayType;
t_0 = Tstrata_types_UiDisplayType { v: Arc::new(__nm_Tstrata_types_UiDisplayType::C4) };
return Tstrata_types_Result_c59f2064 { v: Arc::new(__nm_Tstrata_types_Result_c59f2064::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kca0a1c94() -> Tstrata_types_Result_c59f2064 { __nm_konst(14762345888587150920u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kca0a1c94", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kca0a1c94__nm_init) }

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kcb39e081__nm_init() -> Arc<String> {
return Arc::new(String::from("datetime"));
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kcb39e081() -> Arc<String> { __nm_konst(3866866882663680168u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kcb39e081", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kcb39e081__nm_init) }

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kd75c3b9d__nm_init() -> Arc<String> {
return Arc::new(String::from("choice"));
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kd75c3b9d() -> Arc<String> { __nm_konst(7375762210125004269u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kd75c3b9d", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kd75c3b9d__nm_init) }

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kd7c33b02__nm_init() -> Tstrata_types_Result_c59f2064 {
let mut t_0: Tstrata_types_UiDisplayType;
t_0 = Tstrata_types_UiDisplayType { v: Arc::new(__nm_Tstrata_types_UiDisplayType::C2) };
return Tstrata_types_Result_c59f2064 { v: Arc::new(__nm_Tstrata_types_Result_c59f2064::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kd7c33b02() -> Tstrata_types_Result_c59f2064 { __nm_konst(6758007695889558627u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kd7c33b02", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kd7c33b02__nm_init) }

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ke5178d4c__nm_init() -> Arc<String> {
return Arc::new(String::from("status"));
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ke5178d4c() -> Arc<String> { __nm_konst(8133617590112375507u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ke5178d4c", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ke5178d4c__nm_init) }

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ke584be41__nm_init() -> Tstrata_types_Result_c59f2064 {
let mut t_0: Tstrata_types_UiDisplayType;
t_0 = Tstrata_types_UiDisplayType { v: Arc::new(__nm_Tstrata_types_UiDisplayType::C8) };
return Tstrata_types_Result_c59f2064 { v: Arc::new(__nm_Tstrata_types_Result_c59f2064::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ke584be41() -> Tstrata_types_Result_c59f2064 { __nm_konst(1791801080892995398u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ke584be41", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ke584be41__nm_init) }

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ke6f35273__nm_init() -> Arc<String> {
return Arc::new(String::from("unit"));
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ke6f35273() -> Arc<String> { __nm_konst(14526771466748832337u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ke6f35273", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ke6f35273__nm_init) }

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ke88be58c__nm_init() -> Arc<String> {
return Arc::new(String::from("tags"));
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ke88be58c() -> Arc<String> { __nm_konst(12091370960980403847u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ke88be58c", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ke88be58c__nm_init) }

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_keae41222__nm_init() -> Arc<String> {
return Arc::new(String::from("rich-text"));
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_keae41222() -> Arc<String> { __nm_konst(9400357210017230762u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_keae41222", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_keae41222__nm_init) }

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kef411683__nm_init() -> Tstrata_types_Result_c59f2064 {
let mut t_0: Tstrata_types_UiDisplayType;
t_0 = Tstrata_types_UiDisplayType { v: Arc::new(__nm_Tstrata_types_UiDisplayType::C14) };
return Tstrata_types_Result_c59f2064 { v: Arc::new(__nm_Tstrata_types_Result_c59f2064::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kef411683() -> Tstrata_types_Result_c59f2064 { __nm_konst(5590670769413236047u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kef411683", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kef411683__nm_init) }

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kefbeee45__nm_init() -> Arc<String> {
return Arc::new(String::from("code"));
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kefbeee45() -> Arc<String> { __nm_konst(7487952705041339570u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kefbeee45", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kefbeee45__nm_init) }

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kf65d0df7__nm_init() -> Tstrata_types_Result_c59f2064 {
let mut t_0: Tstrata_types_UiDisplayType;
t_0 = Tstrata_types_UiDisplayType { v: Arc::new(__nm_Tstrata_types_UiDisplayType::C5) };
return Tstrata_types_Result_c59f2064 { v: Arc::new(__nm_Tstrata_types_Result_c59f2064::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kf65d0df7() -> Tstrata_types_Result_c59f2064 { __nm_konst(9822674666421760756u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kf65d0df7", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kf65d0df7__nm_init) }

fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kfbd329bf__nm_init() -> Arc<String> {
return Arc::new(String::from("url"));
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kfbd329bf() -> Arc<String> { __nm_konst(10205318981038094914u64, "k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kfbd329bf", k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kfbd329bf__nm_init) }

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_o0(mut v_5: Arc<String>) -> Tstrata_types_Result_c59f2064 {
let mut x_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: u8;
let mut r_73: Tstrata_types_Result_c59f2064;
let mut r_383: Tstrata_types_Result_c59f2064;
x_6 = v_5;
t_7 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k9a7f636f();
t_8 = __nm_seq(&*{x_6.clone()}, &*{t_7});
if (t_8) != 0 {
r_73 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k7d04d1f7();
} else {
let mut t_9: Arc<String>;
let mut t_10: u8;
let mut r_72: Tstrata_types_Result_c59f2064;
t_9 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_keae41222();
t_10 = __nm_seq(&*{x_6.clone()}, &*{t_9});
if (t_10) != 0 {
r_72 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k95a620a0();
} else {
let mut t_11: Arc<String>;
let mut t_12: u8;
let mut r_71: Tstrata_types_Result_c59f2064;
t_11 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kcb39e081();
t_12 = __nm_seq(&*{x_6.clone()}, &*{t_11});
if (t_12) != 0 {
r_71 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kd7c33b02();
} else {
let mut t_13: Arc<String>;
let mut t_14: u8;
let mut r_70: Tstrata_types_Result_c59f2064;
t_13 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k82838ff1();
t_14 = __nm_seq(&*{x_6.clone()}, &*{t_13});
if (t_14) != 0 {
r_70 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k47609b96();
} else {
let mut t_15: Arc<String>;
let mut t_16: u8;
let mut r_69: Tstrata_types_Result_c59f2064;
t_15 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k35751239();
t_16 = __nm_seq(&*{x_6.clone()}, &*{t_15});
if (t_16) != 0 {
r_69 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kca0a1c94();
} else {
let mut t_17: Arc<String>;
let mut t_18: u8;
let mut r_68: Tstrata_types_Result_c59f2064;
t_17 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k65b914ab();
t_18 = __nm_seq(&*{x_6.clone()}, &*{t_17});
if (t_18) != 0 {
r_68 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kf65d0df7();
} else {
let mut t_19: Arc<String>;
let mut t_20: u8;
let mut r_67: Tstrata_types_Result_c59f2064;
t_19 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k6b166f73();
t_20 = __nm_seq(&*{x_6.clone()}, &*{t_19});
if (t_20) != 0 {
r_67 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k9c385c6e();
} else {
let mut t_21: Arc<String>;
let mut t_22: u8;
let mut r_66: Tstrata_types_Result_c59f2064;
t_21 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kb25e1496();
t_22 = __nm_seq(&*{x_6.clone()}, &*{t_21});
if (t_22) != 0 {
r_66 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k3baa9dbe();
} else {
let mut t_23: Arc<String>;
let mut t_24: u8;
let mut r_65: Tstrata_types_Result_c59f2064;
t_23 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k08686cc2();
t_24 = __nm_seq(&*{x_6.clone()}, &*{t_23});
if (t_24) != 0 {
r_65 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ke584be41();
} else {
let mut t_25: Arc<String>;
let mut t_26: u8;
let mut r_64: Tstrata_types_Result_c59f2064;
t_25 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k6e9f6693();
t_26 = __nm_seq(&*{x_6.clone()}, &*{t_25});
if (t_26) != 0 {
r_64 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k904e3376();
} else {
let mut t_27: Arc<String>;
let mut t_28: u8;
let mut r_63: Tstrata_types_Result_c59f2064;
t_27 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ke5178d4c();
t_28 = __nm_seq(&*{x_6.clone()}, &*{t_27});
if (t_28) != 0 {
r_63 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k65159244();
} else {
let mut t_29: Arc<String>;
let mut t_30: u8;
let mut r_62: Tstrata_types_Result_c59f2064;
t_29 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kd75c3b9d();
t_30 = __nm_seq(&*{x_6.clone()}, &*{t_29});
if (t_30) != 0 {
r_62 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kbb4aa9fb();
} else {
let mut t_31: Arc<String>;
let mut t_32: u8;
let mut r_61: Tstrata_types_Result_c59f2064;
t_31 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k077cacb1();
t_32 = __nm_seq(&*{x_6.clone()}, &*{t_31});
if (t_32) != 0 {
r_61 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k547228f2();
} else {
let mut t_33: Arc<String>;
let mut t_34: u8;
let mut r_60: Tstrata_types_Result_c59f2064;
t_33 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k2dad3404();
t_34 = __nm_seq(&*{x_6.clone()}, &*{t_33});
if (t_34) != 0 {
r_60 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k5c2428a5();
} else {
let mut t_35: Arc<String>;
let mut t_36: u8;
let mut r_59: Tstrata_types_Result_c59f2064;
t_35 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k2b9cc2d5();
t_36 = __nm_seq(&*{x_6.clone()}, &*{t_35});
if (t_36) != 0 {
r_59 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kef411683();
} else {
let mut t_37: Arc<String>;
let mut t_38: u8;
let mut r_58: Tstrata_types_Result_c59f2064;
t_37 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ke88be58c();
t_38 = __nm_seq(&*{x_6.clone()}, &*{t_37});
if (t_38) != 0 {
r_58 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kb76b5681();
} else {
let mut t_39: Arc<String>;
let mut t_40: u8;
let mut r_57: Tstrata_types_Result_c59f2064;
t_39 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kc9d45dca();
t_40 = __nm_seq(&*{x_6.clone()}, &*{t_39});
if (t_40) != 0 {
r_57 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k857e4c92();
} else {
let mut t_41: Arc<String>;
let mut t_42: u8;
let mut r_56: Tstrata_types_Result_c59f2064;
t_41 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k47f14c71();
t_42 = __nm_seq(&*{x_6.clone()}, &*{t_41});
if (t_42) != 0 {
r_56 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k51b6d53b();
} else {
let mut t_43: Arc<String>;
let mut t_44: u8;
let mut r_55: Tstrata_types_Result_c59f2064;
t_43 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kfbd329bf();
t_44 = __nm_seq(&*{x_6.clone()}, &*{t_43});
if (t_44) != 0 {
r_55 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k3ee5abdd();
} else {
let mut t_45: Arc<String>;
let mut t_46: u8;
let mut r_54: Tstrata_types_Result_c59f2064;
t_45 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ka3239f3e();
t_46 = __nm_seq(&*{x_6.clone()}, &*{t_45});
if (t_46) != 0 {
r_54 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kc6c9e3f7();
} else {
let mut t_47: Arc<String>;
let mut t_48: u8;
let mut r_53: Tstrata_types_Result_c59f2064;
t_47 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kefbeee45();
t_48 = __nm_seq(&*{x_6.clone()}, &*{t_47});
if (t_48) != 0 {
r_53 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k08664232();
} else {
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
t_49 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k392bd960();
t_50 = __nm_cat(t_49, &*{x_6});
t_51 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k1a5c70df();
t_52 = __nm_cat(t_50, &*{t_51});
r_53 = Tstrata_types_Result_c59f2064 { v: Arc::new(__nm_Tstrata_types_Result_c59f2064::C1(t_52)) };
}
r_54 = r_53;
}
r_55 = r_54;
}
r_56 = r_55;
}
r_57 = r_56;
}
r_58 = r_57;
}
r_59 = r_58;
}
r_60 = r_59;
}
r_61 = r_60;
}
r_62 = r_61;
}
r_63 = r_62;
}
r_64 = r_63;
}
r_65 = r_64;
}
r_66 = r_65;
}
r_67 = r_66;
}
r_68 = r_67;
}
r_69 = r_68;
}
r_70 = r_69;
}
r_71 = r_70;
}
r_72 = r_71;
}
r_73 = r_72;
}
r_383 = r_73;
return r_383;
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_o1(mut v_76: Tstd_Map_3e2222ea) -> Tstrata_types_Result_c59f2064 {
let mut t_77: Big;
let mut t_78: Big;
let mut t_79: u8;
let mut r_382: Tstrata_types_Result_c59f2064;
let mut r_383: Tstrata_types_Result_c59f2064;
t_77 = k_std_map_size_a9803e75(v_76.clone());
t_78 = Big::S(1i64);
t_79 = __nm_beq(t_77, t_78);
if (t_79) != 0 {
r_382 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_o2(v_76);
} else {
r_382 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kb44b5b1c();
}
r_383 = r_382;
return r_383;
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_o10(mut t_83: Tstd_Tuple2_10f8778a) -> Tstrata_types_Result_c59f2064 {
let mut t_188: Arc<String>;
let mut t_189: u8;
let mut r_373: Tstrata_types_Result_c59f2064;
let mut r_374: Tstrata_types_Result_c59f2064;
t_188 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k08686cc2();
t_189 = __nm_seq(&*{t_83.f_0.clone()}, &*{t_188});
if (t_189) != 0 {
let mut r_200: Tstrata_types_Result_c59f2064;
{ let __nm_s = t_83.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_200 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ke584be41();
}
_ => {
let mut t_191: Arc<String>;
t_191 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ke6f35273();
r_200 = k_strata_kernel_json_de_invalid_94b2e576_u(t_83.f_1, t_191);
}
}
}
r_373 = r_200;
} else {
r_373 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_o11(t_83);
}
r_374 = r_373;
return r_374;
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_o11(mut t_83: Tstd_Tuple2_10f8778a) -> Tstrata_types_Result_c59f2064 {
let mut t_201: Arc<String>;
let mut t_202: u8;
let mut r_372: Tstrata_types_Result_c59f2064;
let mut r_373: Tstrata_types_Result_c59f2064;
t_201 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k6e9f6693();
t_202 = __nm_seq(&*{t_83.f_0.clone()}, &*{t_201});
if (t_202) != 0 {
let mut r_213: Tstrata_types_Result_c59f2064;
{ let __nm_s = t_83.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_213 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k904e3376();
}
_ => {
let mut t_204: Arc<String>;
t_204 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ke6f35273();
r_213 = k_strata_kernel_json_de_invalid_94b2e576_u(t_83.f_1, t_204);
}
}
}
r_372 = r_213;
} else {
let mut t_214: Arc<String>;
let mut t_215: u8;
let mut r_371: Tstrata_types_Result_c59f2064;
t_214 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ke5178d4c();
t_215 = __nm_seq(&*{t_83.f_0.clone()}, &*{t_214});
if (t_215) != 0 {
let mut r_226: Tstrata_types_Result_c59f2064;
{ let __nm_s = t_83.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_226 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k65159244();
}
_ => {
let mut t_217: Arc<String>;
t_217 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ke6f35273();
r_226 = k_strata_kernel_json_de_invalid_94b2e576_u(t_83.f_1, t_217);
}
}
}
r_371 = r_226;
} else {
let mut t_227: Arc<String>;
let mut t_228: u8;
let mut r_370: Tstrata_types_Result_c59f2064;
t_227 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kd75c3b9d();
t_228 = __nm_seq(&*{t_83.f_0.clone()}, &*{t_227});
if (t_228) != 0 {
let mut r_239: Tstrata_types_Result_c59f2064;
{ let __nm_s = t_83.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_239 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kbb4aa9fb();
}
_ => {
let mut t_230: Arc<String>;
t_230 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ke6f35273();
r_239 = k_strata_kernel_json_de_invalid_94b2e576_u(t_83.f_1, t_230);
}
}
}
r_370 = r_239;
} else {
let mut t_240: Arc<String>;
let mut t_241: u8;
let mut r_369: Tstrata_types_Result_c59f2064;
t_240 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k077cacb1();
t_241 = __nm_seq(&*{t_83.f_0.clone()}, &*{t_240});
if (t_241) != 0 {
let mut r_252: Tstrata_types_Result_c59f2064;
{ let __nm_s = t_83.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_252 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k547228f2();
}
_ => {
let mut t_243: Arc<String>;
t_243 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ke6f35273();
r_252 = k_strata_kernel_json_de_invalid_94b2e576_u(t_83.f_1, t_243);
}
}
}
r_369 = r_252;
} else {
let mut t_253: Arc<String>;
let mut t_254: u8;
let mut r_368: Tstrata_types_Result_c59f2064;
t_253 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k2dad3404();
t_254 = __nm_seq(&*{t_83.f_0.clone()}, &*{t_253});
if (t_254) != 0 {
let mut r_265: Tstrata_types_Result_c59f2064;
{ let __nm_s = t_83.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_265 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k5c2428a5();
}
_ => {
let mut t_256: Arc<String>;
t_256 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ke6f35273();
r_265 = k_strata_kernel_json_de_invalid_94b2e576_u(t_83.f_1, t_256);
}
}
}
r_368 = r_265;
} else {
let mut t_266: Arc<String>;
let mut t_267: u8;
let mut r_367: Tstrata_types_Result_c59f2064;
t_266 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k2b9cc2d5();
t_267 = __nm_seq(&*{t_83.f_0.clone()}, &*{t_266});
if (t_267) != 0 {
let mut r_278: Tstrata_types_Result_c59f2064;
{ let __nm_s = t_83.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_278 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kef411683();
}
_ => {
let mut t_269: Arc<String>;
t_269 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ke6f35273();
r_278 = k_strata_kernel_json_de_invalid_94b2e576_u(t_83.f_1, t_269);
}
}
}
r_367 = r_278;
} else {
let mut t_279: Arc<String>;
let mut t_280: u8;
let mut r_366: Tstrata_types_Result_c59f2064;
t_279 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ke88be58c();
t_280 = __nm_seq(&*{t_83.f_0.clone()}, &*{t_279});
if (t_280) != 0 {
let mut r_291: Tstrata_types_Result_c59f2064;
{ let __nm_s = t_83.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_291 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kb76b5681();
}
_ => {
let mut t_282: Arc<String>;
t_282 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ke6f35273();
r_291 = k_strata_kernel_json_de_invalid_94b2e576_u(t_83.f_1, t_282);
}
}
}
r_366 = r_291;
} else {
let mut t_292: Arc<String>;
let mut t_293: u8;
let mut r_365: Tstrata_types_Result_c59f2064;
t_292 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kc9d45dca();
t_293 = __nm_seq(&*{t_83.f_0.clone()}, &*{t_292});
if (t_293) != 0 {
let mut r_304: Tstrata_types_Result_c59f2064;
{ let __nm_s = t_83.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_304 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k857e4c92();
}
_ => {
let mut t_295: Arc<String>;
t_295 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ke6f35273();
r_304 = k_strata_kernel_json_de_invalid_94b2e576_u(t_83.f_1, t_295);
}
}
}
r_365 = r_304;
} else {
let mut t_305: Arc<String>;
let mut t_306: u8;
let mut r_364: Tstrata_types_Result_c59f2064;
t_305 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k47f14c71();
t_306 = __nm_seq(&*{t_83.f_0.clone()}, &*{t_305});
if (t_306) != 0 {
let mut r_317: Tstrata_types_Result_c59f2064;
{ let __nm_s = t_83.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_317 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k51b6d53b();
}
_ => {
let mut t_308: Arc<String>;
t_308 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ke6f35273();
r_317 = k_strata_kernel_json_de_invalid_94b2e576_u(t_83.f_1, t_308);
}
}
}
r_364 = r_317;
} else {
let mut t_318: Arc<String>;
let mut t_319: u8;
let mut r_363: Tstrata_types_Result_c59f2064;
t_318 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kfbd329bf();
t_319 = __nm_seq(&*{t_83.f_0.clone()}, &*{t_318});
if (t_319) != 0 {
let mut r_330: Tstrata_types_Result_c59f2064;
{ let __nm_s = t_83.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_330 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k3ee5abdd();
}
_ => {
let mut t_321: Arc<String>;
t_321 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ke6f35273();
r_330 = k_strata_kernel_json_de_invalid_94b2e576_u(t_83.f_1, t_321);
}
}
}
r_363 = r_330;
} else {
let mut t_331: Arc<String>;
let mut t_332: u8;
let mut r_362: Tstrata_types_Result_c59f2064;
t_331 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ka3239f3e();
t_332 = __nm_seq(&*{t_83.f_0.clone()}, &*{t_331});
if (t_332) != 0 {
let mut r_343: Tstrata_types_Result_c59f2064;
{ let __nm_s = t_83.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_343 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kc6c9e3f7();
}
_ => {
let mut t_334: Arc<String>;
t_334 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ke6f35273();
r_343 = k_strata_kernel_json_de_invalid_94b2e576_u(t_83.f_1, t_334);
}
}
}
r_362 = r_343;
} else {
let mut t_344: Arc<String>;
let mut t_345: u8;
let mut r_361: Tstrata_types_Result_c59f2064;
t_344 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kefbeee45();
t_345 = __nm_seq(&*{t_83.f_0.clone()}, &*{t_344});
if (t_345) != 0 {
let mut r_356: Tstrata_types_Result_c59f2064;
{ let __nm_s = t_83.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_356 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k08664232();
}
_ => {
let mut t_347: Arc<String>;
t_347 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ke6f35273();
r_356 = k_strata_kernel_json_de_invalid_94b2e576_u(t_83.f_1, t_347);
}
}
}
r_361 = r_356;
} else {
let mut t_357: Arc<String>;
let mut t_358: Arc<String>;
let mut t_359: Arc<String>;
let mut t_360: Arc<String>;
t_357 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k392bd960();
t_358 = __nm_cat(t_357, &*{t_83.f_0});
t_359 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k1a5c70df();
t_360 = __nm_cat(t_358, &*{t_359});
r_361 = Tstrata_types_Result_c59f2064 { v: Arc::new(__nm_Tstrata_types_Result_c59f2064::C1(t_360)) };
}
r_362 = r_361;
}
r_363 = r_362;
}
r_364 = r_363;
}
r_365 = r_364;
}
r_366 = r_365;
}
r_367 = r_366;
}
r_368 = r_367;
}
r_369 = r_368;
}
r_370 = r_369;
}
r_371 = r_370;
}
r_372 = r_371;
}
r_373 = r_372;
return r_373;
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_o2(mut v_76: Tstd_Map_3e2222ea) -> Tstrata_types_Result_c59f2064 {
let mut t_80: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_81: Big;
let mut t_82: Big;
let mut t_83: Tstd_Tuple2_10f8778a;
let mut t_84: Arc<String>;
let mut t_85: u8;
let mut r_381: Tstrata_types_Result_c59f2064;
let mut r_382: Tstrata_types_Result_c59f2064;
t_80 = k_std_map_entries_cdcfb600(v_76);
t_81 = Big::S(0i64);
t_82 = __nm_bofu((((t_80.len() as u64)) as u128));
if (((__nm_blt(t_81.clone(), Big::S(0i64))) | (__nm_ble(t_82, t_81.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiDisplayType", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_83 = {t_80}[__nm_ix(((__nm_btos(t_81)) as u64))].clone();
t_84 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k9a7f636f();
t_85 = __nm_seq(&*{t_83.f_0.clone()}, &*{t_84});
if (t_85) != 0 {
let mut r_96: Tstrata_types_Result_c59f2064;
{ let __nm_s = t_83.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_96 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k7d04d1f7();
}
_ => {
let mut t_87: Arc<String>;
t_87 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ke6f35273();
r_96 = k_strata_kernel_json_de_invalid_94b2e576_u(t_83.f_1, t_87);
}
}
}
r_381 = r_96;
} else {
r_381 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_o3(t_83);
}
r_382 = r_381;
return r_382;
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_o3(mut t_83: Tstd_Tuple2_10f8778a) -> Tstrata_types_Result_c59f2064 {
let mut t_97: Arc<String>;
let mut t_98: u8;
let mut r_380: Tstrata_types_Result_c59f2064;
let mut r_381: Tstrata_types_Result_c59f2064;
t_97 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_keae41222();
t_98 = __nm_seq(&*{t_83.f_0.clone()}, &*{t_97});
if (t_98) != 0 {
let mut r_109: Tstrata_types_Result_c59f2064;
{ let __nm_s = t_83.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_109 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k95a620a0();
}
_ => {
let mut t_100: Arc<String>;
t_100 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ke6f35273();
r_109 = k_strata_kernel_json_de_invalid_94b2e576_u(t_83.f_1, t_100);
}
}
}
r_380 = r_109;
} else {
r_380 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_o4(t_83);
}
r_381 = r_380;
return r_381;
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_o4(mut t_83: Tstd_Tuple2_10f8778a) -> Tstrata_types_Result_c59f2064 {
let mut t_110: Arc<String>;
let mut t_111: u8;
let mut r_379: Tstrata_types_Result_c59f2064;
let mut r_380: Tstrata_types_Result_c59f2064;
t_110 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kcb39e081();
t_111 = __nm_seq(&*{t_83.f_0.clone()}, &*{t_110});
if (t_111) != 0 {
let mut r_122: Tstrata_types_Result_c59f2064;
{ let __nm_s = t_83.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_122 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kd7c33b02();
}
_ => {
let mut t_113: Arc<String>;
t_113 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ke6f35273();
r_122 = k_strata_kernel_json_de_invalid_94b2e576_u(t_83.f_1, t_113);
}
}
}
r_379 = r_122;
} else {
r_379 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_o5(t_83);
}
r_380 = r_379;
return r_380;
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_o5(mut t_83: Tstd_Tuple2_10f8778a) -> Tstrata_types_Result_c59f2064 {
let mut t_123: Arc<String>;
let mut t_124: u8;
let mut r_378: Tstrata_types_Result_c59f2064;
let mut r_379: Tstrata_types_Result_c59f2064;
t_123 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k82838ff1();
t_124 = __nm_seq(&*{t_83.f_0.clone()}, &*{t_123});
if (t_124) != 0 {
let mut r_135: Tstrata_types_Result_c59f2064;
{ let __nm_s = t_83.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_135 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k47609b96();
}
_ => {
let mut t_126: Arc<String>;
t_126 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ke6f35273();
r_135 = k_strata_kernel_json_de_invalid_94b2e576_u(t_83.f_1, t_126);
}
}
}
r_378 = r_135;
} else {
r_378 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_o6(t_83);
}
r_379 = r_378;
return r_379;
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_o6(mut t_83: Tstd_Tuple2_10f8778a) -> Tstrata_types_Result_c59f2064 {
let mut t_136: Arc<String>;
let mut t_137: u8;
let mut r_377: Tstrata_types_Result_c59f2064;
let mut r_378: Tstrata_types_Result_c59f2064;
t_136 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k35751239();
t_137 = __nm_seq(&*{t_83.f_0.clone()}, &*{t_136});
if (t_137) != 0 {
let mut r_148: Tstrata_types_Result_c59f2064;
{ let __nm_s = t_83.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_148 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kca0a1c94();
}
_ => {
let mut t_139: Arc<String>;
t_139 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ke6f35273();
r_148 = k_strata_kernel_json_de_invalid_94b2e576_u(t_83.f_1, t_139);
}
}
}
r_377 = r_148;
} else {
r_377 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_o7(t_83);
}
r_378 = r_377;
return r_378;
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_o7(mut t_83: Tstd_Tuple2_10f8778a) -> Tstrata_types_Result_c59f2064 {
let mut t_149: Arc<String>;
let mut t_150: u8;
let mut r_376: Tstrata_types_Result_c59f2064;
let mut r_377: Tstrata_types_Result_c59f2064;
t_149 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k65b914ab();
t_150 = __nm_seq(&*{t_83.f_0.clone()}, &*{t_149});
if (t_150) != 0 {
let mut r_161: Tstrata_types_Result_c59f2064;
{ let __nm_s = t_83.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_161 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kf65d0df7();
}
_ => {
let mut t_152: Arc<String>;
t_152 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ke6f35273();
r_161 = k_strata_kernel_json_de_invalid_94b2e576_u(t_83.f_1, t_152);
}
}
}
r_376 = r_161;
} else {
r_376 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_o8(t_83);
}
r_377 = r_376;
return r_377;
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_o8(mut t_83: Tstd_Tuple2_10f8778a) -> Tstrata_types_Result_c59f2064 {
let mut t_162: Arc<String>;
let mut t_163: u8;
let mut r_375: Tstrata_types_Result_c59f2064;
let mut r_376: Tstrata_types_Result_c59f2064;
t_162 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k6b166f73();
t_163 = __nm_seq(&*{t_83.f_0.clone()}, &*{t_162});
if (t_163) != 0 {
let mut r_174: Tstrata_types_Result_c59f2064;
{ let __nm_s = t_83.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_174 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k9c385c6e();
}
_ => {
let mut t_165: Arc<String>;
t_165 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ke6f35273();
r_174 = k_strata_kernel_json_de_invalid_94b2e576_u(t_83.f_1, t_165);
}
}
}
r_375 = r_174;
} else {
r_375 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_o9(t_83);
}
r_376 = r_375;
return r_376;
}

pub fn k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_o9(mut t_83: Tstd_Tuple2_10f8778a) -> Tstrata_types_Result_c59f2064 {
let mut t_175: Arc<String>;
let mut t_176: u8;
let mut r_374: Tstrata_types_Result_c59f2064;
let mut r_375: Tstrata_types_Result_c59f2064;
t_175 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_kb25e1496();
t_176 = __nm_seq(&*{t_83.f_0.clone()}, &*{t_175});
if (t_176) != 0 {
let mut r_187: Tstrata_types_Result_c59f2064;
{ let __nm_s = t_83.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_187 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_k3baa9dbe();
}
_ => {
let mut t_178: Arc<String>;
t_178 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_ke6f35273();
r_187 = k_strata_kernel_json_de_invalid_94b2e576_u(t_83.f_1, t_178);
}
}
}
r_374 = r_187;
} else {
r_374 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc_o10(t_83);
}
r_375 = r_374;
return r_375;
}

pub fn k_strata_kernel_json_de_types_UiElement_fd3dc8e9(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_27f18560 {
let mut r_92: Tstrata_types_Result_27f18560;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_5: Arc<String>;
v_5 = __f0.clone();
r_92 = k_strata_kernel_json_de_types_UiElement_fd3dc8e9_o0(v_5);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_31: Tstd_Map_3e2222ea;
v_31 = __f0.clone();
r_92 = k_strata_kernel_json_de_types_UiElement_fd3dc8e9_o1(v_31);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_UiElement_fd3dc8e9_kac68f993();
r_92 = k_strata_kernel_json_de_invalid_17af3db5_u(a0, t_0);
}
}
}
return r_92;
}

pub fn k_strata_kernel_json_de_types_UiElement_fd3dc8e9_o1(mut v_31: Tstd_Map_3e2222ea) -> Tstrata_types_Result_27f18560 {
let mut t_32: Big;
let mut t_33: Big;
let mut t_34: u8;
let mut r_91: Tstrata_types_Result_27f18560;
let mut r_92: Tstrata_types_Result_27f18560;
t_32 = k_std_map_size_a9803e75(v_31.clone());
t_33 = Big::S(1i64);
t_34 = __nm_beq(t_32, t_33);
if (t_34) != 0 {
let mut t_35: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_36: Big;
let mut t_37: Big;
let mut t_38: Tstd_Tuple2_10f8778a;
let mut t_39: Arc<String>;
let mut t_40: u8;
let mut r_90: Tstrata_types_Result_27f18560;
t_35 = k_std_map_entries_cdcfb600(v_31);
t_36 = Big::S(0i64);
t_37 = __nm_bofu((((t_35.len() as u64)) as u128));
if (((__nm_blt(t_36.clone(), Big::S(0i64))) | (__nm_ble(t_37, t_36.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiElement", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_38 = {t_35}[__nm_ix(((__nm_btos(t_36)) as u64))].clone();
t_39 = k_strata_kernel_json_de_types_UiElement_fd3dc8e9_kedf8f0af();
t_40 = __nm_seq(&*{t_38.f_0.clone()}, &*{t_39});
if (t_40) != 0 {
let mut t_41: Tstrata_types_Result_1e248a9b;
let mut r_45: Tstrata_types_Result_27f18560;
t_41 = k_strata_kernel_json_de_types_UiScreen_01398b7d(t_38.f_1);
{ let __nm_s = t_41;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1e248a9b::C0(__f0) => {
let mut v_42: Tstrata_types_UiScreen;
let mut t_43: Tstrata_types_UiElement;
v_42 = __f0;
t_43 = Tstrata_types_UiElement { v: Arc::new(__nm_Tstrata_types_UiElement::C0(v_42)) };
r_45 = Tstrata_types_Result_27f18560 { v: Arc::new(__nm_Tstrata_types_Result_27f18560::C0(t_43)) };
}
__nm_Tstrata_types_Result_1e248a9b::C1(__f0) => {
let mut v_44: Arc<String>;
v_44 = __f0;
r_45 = Tstrata_types_Result_27f18560 { v: Arc::new(__nm_Tstrata_types_Result_27f18560::C1(v_44)) };
}
_ => {
__nm_trap();
}
}
}
r_90 = r_45;
} else {
let mut t_46: Arc<String>;
let mut t_47: u8;
let mut r_89: Tstrata_types_Result_27f18560;
t_46 = k_strata_kernel_json_de_types_UiElement_fd3dc8e9_kd5a17faf();
t_47 = __nm_seq(&*{t_38.f_0.clone()}, &*{t_46});
if (t_47) != 0 {
let mut t_48: Tstrata_types_Result_3b74fde0;
let mut r_52: Tstrata_types_Result_27f18560;
t_48 = k_strata_kernel_json_de_types_UiForm_1a23d899(t_38.f_1);
{ let __nm_s = t_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3b74fde0::C0(__f0) => {
let mut v_49: Tstrata_types_UiForm;
let mut t_50: Tstrata_types_UiElement;
v_49 = __f0;
t_50 = Tstrata_types_UiElement { v: Arc::new(__nm_Tstrata_types_UiElement::C1(v_49)) };
r_52 = Tstrata_types_Result_27f18560 { v: Arc::new(__nm_Tstrata_types_Result_27f18560::C0(t_50)) };
}
__nm_Tstrata_types_Result_3b74fde0::C1(__f0) => {
let mut v_51: Arc<String>;
v_51 = __f0;
r_52 = Tstrata_types_Result_27f18560 { v: Arc::new(__nm_Tstrata_types_Result_27f18560::C1(v_51)) };
}
_ => {
__nm_trap();
}
}
}
r_89 = r_52;
} else {
let mut t_53: Arc<String>;
let mut t_54: u8;
let mut r_88: Tstrata_types_Result_27f18560;
t_53 = k_strata_kernel_json_de_types_UiElement_fd3dc8e9_k0a7a35fe();
t_54 = __nm_seq(&*{t_38.f_0.clone()}, &*{t_53});
if (t_54) != 0 {
let mut t_55: Tstrata_types_Result_f16f18d7;
let mut r_59: Tstrata_types_Result_27f18560;
t_55 = k_strata_kernel_json_de_types_UiAction_ca0344ca(t_38.f_1);
{ let __nm_s = t_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f16f18d7::C0(__f0) => {
let mut v_56: Tstrata_types_UiAction;
let mut t_57: Tstrata_types_UiElement;
v_56 = __f0;
t_57 = Tstrata_types_UiElement { v: Arc::new(__nm_Tstrata_types_UiElement::C2(v_56)) };
r_59 = Tstrata_types_Result_27f18560 { v: Arc::new(__nm_Tstrata_types_Result_27f18560::C0(t_57)) };
}
__nm_Tstrata_types_Result_f16f18d7::C1(__f0) => {
let mut v_58: Arc<String>;
v_58 = __f0;
r_59 = Tstrata_types_Result_27f18560 { v: Arc::new(__nm_Tstrata_types_Result_27f18560::C1(v_58)) };
}
_ => {
__nm_trap();
}
}
}
r_88 = r_59;
} else {
let mut t_60: Arc<String>;
let mut t_61: u8;
let mut r_87: Tstrata_types_Result_27f18560;
t_60 = k_strata_kernel_json_de_types_UiElement_fd3dc8e9_kd8ce2de9();
t_61 = __nm_seq(&*{t_38.f_0.clone()}, &*{t_60});
if (t_61) != 0 {
let mut t_62: Tstrata_types_Result_e603f224;
let mut r_66: Tstrata_types_Result_27f18560;
t_62 = k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5(t_38.f_1);
{ let __nm_s = t_62;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e603f224::C0(__f0) => {
let mut v_63: Tstrata_types_UiLiveBinding;
let mut t_64: Tstrata_types_UiElement;
v_63 = __f0;
t_64 = Tstrata_types_UiElement { v: Arc::new(__nm_Tstrata_types_UiElement::C3(v_63)) };
r_66 = Tstrata_types_Result_27f18560 { v: Arc::new(__nm_Tstrata_types_Result_27f18560::C0(t_64)) };
}
__nm_Tstrata_types_Result_e603f224::C1(__f0) => {
let mut v_65: Arc<String>;
v_65 = __f0;
r_66 = Tstrata_types_Result_27f18560 { v: Arc::new(__nm_Tstrata_types_Result_27f18560::C1(v_65)) };
}
_ => {
__nm_trap();
}
}
}
r_87 = r_66;
} else {
let mut t_67: Arc<String>;
let mut t_68: u8;
let mut r_86: Tstrata_types_Result_27f18560;
t_67 = k_strata_kernel_json_de_types_UiElement_fd3dc8e9_kb1eba82d();
t_68 = __nm_seq(&*{t_38.f_0.clone()}, &*{t_67});
if (t_68) != 0 {
let mut t_69: Tstrata_types_Result_9acb7e69;
let mut r_73: Tstrata_types_Result_27f18560;
t_69 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8(t_38.f_1);
{ let __nm_s = t_69;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9acb7e69::C0(__f0) => {
let mut v_70: Tstrata_types_UiErrorMessage;
let mut t_71: Tstrata_types_UiElement;
v_70 = __f0;
t_71 = Tstrata_types_UiElement { v: Arc::new(__nm_Tstrata_types_UiElement::C4(v_70)) };
r_73 = Tstrata_types_Result_27f18560 { v: Arc::new(__nm_Tstrata_types_Result_27f18560::C0(t_71)) };
}
__nm_Tstrata_types_Result_9acb7e69::C1(__f0) => {
let mut v_72: Arc<String>;
v_72 = __f0;
r_73 = Tstrata_types_Result_27f18560 { v: Arc::new(__nm_Tstrata_types_Result_27f18560::C1(v_72)) };
}
_ => {
__nm_trap();
}
}
}
r_86 = r_73;
} else {
let mut t_74: Arc<String>;
let mut t_75: u8;
let mut r_85: Tstrata_types_Result_27f18560;
t_74 = k_strata_kernel_json_de_types_UiElement_fd3dc8e9_kd267b33b();
t_75 = __nm_seq(&*{t_38.f_0.clone()}, &*{t_74});
if (t_75) != 0 {
let mut t_76: Tstrata_types_Result_aabfe193;
let mut r_80: Tstrata_types_Result_27f18560;
t_76 = k_strata_kernel_json_de_types_UiPresentati_c04ff6d8(t_38.f_1);
{ let __nm_s = t_76;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_aabfe193::C0(__f0) => {
let mut v_77: Tstrata_types_UiPresentation;
let mut t_78: Tstrata_types_UiElement;
v_77 = __f0;
t_78 = Tstrata_types_UiElement { v: Arc::new(__nm_Tstrata_types_UiElement::C5(v_77)) };
r_80 = Tstrata_types_Result_27f18560 { v: Arc::new(__nm_Tstrata_types_Result_27f18560::C0(t_78)) };
}
__nm_Tstrata_types_Result_aabfe193::C1(__f0) => {
let mut v_79: Arc<String>;
v_79 = __f0;
r_80 = Tstrata_types_Result_27f18560 { v: Arc::new(__nm_Tstrata_types_Result_27f18560::C1(v_79)) };
}
_ => {
__nm_trap();
}
}
}
r_85 = r_80;
} else {
let mut t_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut t_84: Arc<String>;
t_81 = k_strata_kernel_json_de_types_UiElement_fd3dc8e9_k560dd0af();
t_82 = __nm_cat(t_81, &*{t_38.f_0});
t_83 = k_strata_kernel_json_de_types_UiElement_fd3dc8e9_kf78ab7f6();
t_84 = __nm_cat(t_82, &*{t_83});
r_85 = Tstrata_types_Result_27f18560 { v: Arc::new(__nm_Tstrata_types_Result_27f18560::C1(t_84)) };
}
r_86 = r_85;
}
r_87 = r_86;
}
r_88 = r_87;
}
r_89 = r_88;
}
r_90 = r_89;
}
r_91 = r_90;
} else {
r_91 = k_strata_kernel_json_de_types_UiElement_fd3dc8e9_k96b5abf6();
}
r_92 = r_91;
return r_92;
}

pub fn k_strata_kernel_json_de_types_UiErrorDispl_e59634f0(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_142da949 {
let mut r_60: Tstrata_types_Result_142da949;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_5: Arc<String>;
let mut x_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: u8;
let mut r_16: Tstrata_types_Result_142da949;
v_5 = __f0.clone();
x_6 = v_5;
t_7 = k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_k5140f4a1();
t_8 = __nm_seq(&*{x_6.clone()}, &*{t_7});
if (t_8) != 0 {
r_16 = k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_k9d7a74f6();
} else {
let mut t_9: Arc<String>;
let mut t_10: u8;
let mut r_15: Tstrata_types_Result_142da949;
t_9 = k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_kf6adfed0();
t_10 = __nm_seq(&*{x_6.clone()}, &*{t_9});
if (t_10) != 0 {
r_15 = k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_k28725393();
} else {
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
t_11 = k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_k37bad7d8();
t_12 = __nm_cat(t_11, &*{x_6});
t_13 = k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_k19effa05();
t_14 = __nm_cat(t_12, &*{t_13});
r_15 = Tstrata_types_Result_142da949 { v: Arc::new(__nm_Tstrata_types_Result_142da949::C1(t_14)) };
}
r_16 = r_15;
}
r_60 = r_16;
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_19: Tstd_Map_3e2222ea;
let mut t_20: Big;
let mut t_21: Big;
let mut t_22: u8;
let mut r_59: Tstrata_types_Result_142da949;
v_19 = __f0.clone();
t_20 = k_std_map_size_a9803e75(v_19.clone());
t_21 = Big::S(1i64);
t_22 = __nm_beq(t_20, t_21);
if (t_22) != 0 {
let mut t_23: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_24: Big;
let mut t_25: Big;
let mut t_26: Tstd_Tuple2_10f8778a;
let mut t_27: Arc<String>;
let mut t_28: u8;
let mut r_58: Tstrata_types_Result_142da949;
t_23 = k_std_map_entries_cdcfb600(v_19);
t_24 = Big::S(0i64);
t_25 = __nm_bofu((((t_23.len() as u64)) as u128));
if (((__nm_blt(t_24.clone(), Big::S(0i64))) | (__nm_ble(t_25, t_24.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiErrorDisplay", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_26 = {t_23}[__nm_ix(((__nm_btos(t_24)) as u64))].clone();
t_27 = k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_k5140f4a1();
t_28 = __nm_seq(&*{t_26.f_0.clone()}, &*{t_27});
if (t_28) != 0 {
let mut r_39: Tstrata_types_Result_142da949;
{ let __nm_s = t_26.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_39 = k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_k9d7a74f6();
}
_ => {
let mut t_30: Arc<String>;
t_30 = k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_k9700b60f();
r_39 = k_strata_kernel_json_de_invalid_6e9c3d70_u(t_26.f_1, t_30);
}
}
}
r_58 = r_39;
} else {
let mut t_40: Arc<String>;
let mut t_41: u8;
let mut r_57: Tstrata_types_Result_142da949;
t_40 = k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_kf6adfed0();
t_41 = __nm_seq(&*{t_26.f_0.clone()}, &*{t_40});
if (t_41) != 0 {
let mut r_52: Tstrata_types_Result_142da949;
{ let __nm_s = t_26.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_52 = k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_k28725393();
}
_ => {
let mut t_43: Arc<String>;
t_43 = k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_k9700b60f();
r_52 = k_strata_kernel_json_de_invalid_6e9c3d70_u(t_26.f_1, t_43);
}
}
}
r_57 = r_52;
} else {
let mut t_53: Arc<String>;
let mut t_54: Arc<String>;
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
t_53 = k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_k37bad7d8();
t_54 = __nm_cat(t_53, &*{t_26.f_0});
t_55 = k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_k19effa05();
t_56 = __nm_cat(t_54, &*{t_55});
r_57 = Tstrata_types_Result_142da949 { v: Arc::new(__nm_Tstrata_types_Result_142da949::C1(t_56)) };
}
r_58 = r_57;
}
r_59 = r_58;
} else {
r_59 = k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_k50c491a4();
}
r_60 = r_59;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_kbdbc251a();
r_60 = k_strata_kernel_json_de_invalid_6e9c3d70_u(a0, t_0);
}
}
}
return r_60;
}

fn k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_k19effa05__nm_init() -> Arc<String> {
return Arc::new(String::from("`, expected `inline` or `toast`"));
}

pub fn k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_k19effa05() -> Arc<String> { __nm_konst(12796232082270227484u64, "k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_k19effa05", k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_k19effa05__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_k28725393__nm_init() -> Tstrata_types_Result_142da949 {
let mut t_0: Tstrata_types_UiErrorDisplay;
t_0 = Tstrata_types_UiErrorDisplay { v: Arc::new(__nm_Tstrata_types_UiErrorDisplay::C1) };
return Tstrata_types_Result_142da949 { v: Arc::new(__nm_Tstrata_types_Result_142da949::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_k28725393() -> Tstrata_types_Result_142da949 { __nm_konst(14002341846869893112u64, "k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_k28725393", k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_k28725393__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_k37bad7d8__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown variant `"));
}

pub fn k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_k37bad7d8() -> Arc<String> { __nm_konst(2478409454197580599u64, "k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_k37bad7d8", k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_k37bad7d8__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_k50c491a4__nm_init() -> Tstrata_types_Result_142da949 {
return Tstrata_types_Result_142da949 { v: Arc::new(__nm_Tstrata_types_Result_142da949::C1(Arc::new(String::from("invalid value: map, expected map with a single key")))) };
}

pub fn k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_k50c491a4() -> Tstrata_types_Result_142da949 { __nm_konst(10617503293157813240u64, "k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_k50c491a4", k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_k50c491a4__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_k5140f4a1__nm_init() -> Arc<String> {
return Arc::new(String::from("inline"));
}

pub fn k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_k5140f4a1() -> Arc<String> { __nm_konst(15969538859058335277u64, "k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_k5140f4a1", k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_k5140f4a1__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_k9700b60f__nm_init() -> Arc<String> {
return Arc::new(String::from("unit"));
}

pub fn k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_k9700b60f() -> Arc<String> { __nm_konst(10723211708635760009u64, "k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_k9700b60f", k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_k9700b60f__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_k9d7a74f6__nm_init() -> Tstrata_types_Result_142da949 {
let mut t_0: Tstrata_types_UiErrorDisplay;
t_0 = Tstrata_types_UiErrorDisplay { v: Arc::new(__nm_Tstrata_types_UiErrorDisplay::C0) };
return Tstrata_types_Result_142da949 { v: Arc::new(__nm_Tstrata_types_Result_142da949::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_k9d7a74f6() -> Tstrata_types_Result_142da949 { __nm_konst(12627838990871429416u64, "k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_k9d7a74f6", k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_k9d7a74f6__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_kbdbc251a__nm_init() -> Arc<String> {
return Arc::new(String::from("string or map"));
}

pub fn k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_kbdbc251a() -> Arc<String> { __nm_konst(7669359493841353254u64, "k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_kbdbc251a", k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_kbdbc251a__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_kf6adfed0__nm_init() -> Arc<String> {
return Arc::new(String::from("toast"));
}

pub fn k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_kf6adfed0() -> Arc<String> { __nm_konst(1025679190915629368u64, "k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_kf6adfed0", k_strata_kernel_json_de_types_UiErrorDispl_e59634f0_kf6adfed0__nm_init) }

pub fn k_strata_kernel_json_de_types_UiErrorField_66cee961(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_8a632499 {
let mut r_60: Tstrata_types_Result_8a632499;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_5: Arc<String>;
let mut x_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: u8;
let mut r_16: Tstrata_types_Result_8a632499;
v_5 = __f0.clone();
x_6 = v_5;
t_7 = k_strata_kernel_json_de_types_UiErrorField_66cee961_kcfe921df();
t_8 = __nm_seq(&*{x_6.clone()}, &*{t_7});
if (t_8) != 0 {
r_16 = k_strata_kernel_json_de_types_UiErrorField_66cee961_kd7342353();
} else {
let mut t_9: Arc<String>;
let mut t_10: u8;
let mut r_15: Tstrata_types_Result_8a632499;
t_9 = k_strata_kernel_json_de_types_UiErrorField_66cee961_ke545c282();
t_10 = __nm_seq(&*{x_6.clone()}, &*{t_9});
if (t_10) != 0 {
r_15 = k_strata_kernel_json_de_types_UiErrorField_66cee961_k7dacaa70();
} else {
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
t_11 = k_strata_kernel_json_de_types_UiErrorField_66cee961_k5bc9568a();
t_12 = __nm_cat(t_11, &*{x_6});
t_13 = k_strata_kernel_json_de_types_UiErrorField_66cee961_k151cea3d();
t_14 = __nm_cat(t_12, &*{t_13});
r_15 = Tstrata_types_Result_8a632499 { v: Arc::new(__nm_Tstrata_types_Result_8a632499::C1(t_14)) };
}
r_16 = r_15;
}
r_60 = r_16;
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_19: Tstd_Map_3e2222ea;
let mut t_20: Big;
let mut t_21: Big;
let mut t_22: u8;
let mut r_59: Tstrata_types_Result_8a632499;
v_19 = __f0.clone();
t_20 = k_std_map_size_a9803e75(v_19.clone());
t_21 = Big::S(1i64);
t_22 = __nm_beq(t_20, t_21);
if (t_22) != 0 {
let mut t_23: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_24: Big;
let mut t_25: Big;
let mut t_26: Tstd_Tuple2_10f8778a;
let mut t_27: Arc<String>;
let mut t_28: u8;
let mut r_58: Tstrata_types_Result_8a632499;
t_23 = k_std_map_entries_cdcfb600(v_19);
t_24 = Big::S(0i64);
t_25 = __nm_bofu((((t_23.len() as u64)) as u128));
if (((__nm_blt(t_24.clone(), Big::S(0i64))) | (__nm_ble(t_25, t_24.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiErrorField", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_26 = {t_23}[__nm_ix(((__nm_btos(t_24)) as u64))].clone();
t_27 = k_strata_kernel_json_de_types_UiErrorField_66cee961_kcfe921df();
t_28 = __nm_seq(&*{t_26.f_0.clone()}, &*{t_27});
if (t_28) != 0 {
let mut r_39: Tstrata_types_Result_8a632499;
{ let __nm_s = t_26.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_39 = k_strata_kernel_json_de_types_UiErrorField_66cee961_kd7342353();
}
_ => {
let mut t_30: Arc<String>;
t_30 = k_strata_kernel_json_de_types_UiErrorField_66cee961_k094f8c60();
r_39 = k_strata_kernel_json_de_invalid_2fd8eacc_u(t_26.f_1, t_30);
}
}
}
r_58 = r_39;
} else {
let mut t_40: Arc<String>;
let mut t_41: u8;
let mut r_57: Tstrata_types_Result_8a632499;
t_40 = k_strata_kernel_json_de_types_UiErrorField_66cee961_ke545c282();
t_41 = __nm_seq(&*{t_26.f_0.clone()}, &*{t_40});
if (t_41) != 0 {
let mut r_52: Tstrata_types_Result_8a632499;
{ let __nm_s = t_26.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_52 = k_strata_kernel_json_de_types_UiErrorField_66cee961_k7dacaa70();
}
_ => {
let mut t_43: Arc<String>;
t_43 = k_strata_kernel_json_de_types_UiErrorField_66cee961_k094f8c60();
r_52 = k_strata_kernel_json_de_invalid_2fd8eacc_u(t_26.f_1, t_43);
}
}
}
r_57 = r_52;
} else {
let mut t_53: Arc<String>;
let mut t_54: Arc<String>;
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
t_53 = k_strata_kernel_json_de_types_UiErrorField_66cee961_k5bc9568a();
t_54 = __nm_cat(t_53, &*{t_26.f_0});
t_55 = k_strata_kernel_json_de_types_UiErrorField_66cee961_k151cea3d();
t_56 = __nm_cat(t_54, &*{t_55});
r_57 = Tstrata_types_Result_8a632499 { v: Arc::new(__nm_Tstrata_types_Result_8a632499::C1(t_56)) };
}
r_58 = r_57;
}
r_59 = r_58;
} else {
r_59 = k_strata_kernel_json_de_types_UiErrorField_66cee961_k8acb4531();
}
r_60 = r_59;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_UiErrorField_66cee961_kee399156();
r_60 = k_strata_kernel_json_de_invalid_2fd8eacc_u(a0, t_0);
}
}
}
return r_60;
}

fn k_strata_kernel_json_de_types_UiErrorField_66cee961_k094f8c60__nm_init() -> Arc<String> {
return Arc::new(String::from("unit"));
}

pub fn k_strata_kernel_json_de_types_UiErrorField_66cee961_k094f8c60() -> Arc<String> { __nm_konst(1388346755957683538u64, "k_strata_kernel_json_de_types_UiErrorField_66cee961_k094f8c60", k_strata_kernel_json_de_types_UiErrorField_66cee961_k094f8c60__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorField_66cee961_k151cea3d__nm_init() -> Arc<String> {
return Arc::new(String::from("`, expected `name` or `prefix`"));
}

pub fn k_strata_kernel_json_de_types_UiErrorField_66cee961_k151cea3d() -> Arc<String> { __nm_konst(2296313684250178718u64, "k_strata_kernel_json_de_types_UiErrorField_66cee961_k151cea3d", k_strata_kernel_json_de_types_UiErrorField_66cee961_k151cea3d__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorField_66cee961_k5bc9568a__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown variant `"));
}

pub fn k_strata_kernel_json_de_types_UiErrorField_66cee961_k5bc9568a() -> Arc<String> { __nm_konst(14461291657829050135u64, "k_strata_kernel_json_de_types_UiErrorField_66cee961_k5bc9568a", k_strata_kernel_json_de_types_UiErrorField_66cee961_k5bc9568a__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorField_66cee961_k7dacaa70__nm_init() -> Tstrata_types_Result_8a632499 {
let mut t_0: Tstrata_types_UiErrorField;
t_0 = Tstrata_types_UiErrorField { v: Arc::new(__nm_Tstrata_types_UiErrorField::C1) };
return Tstrata_types_Result_8a632499 { v: Arc::new(__nm_Tstrata_types_Result_8a632499::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiErrorField_66cee961_k7dacaa70() -> Tstrata_types_Result_8a632499 { __nm_konst(674204768222530122u64, "k_strata_kernel_json_de_types_UiErrorField_66cee961_k7dacaa70", k_strata_kernel_json_de_types_UiErrorField_66cee961_k7dacaa70__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorField_66cee961_k8acb4531__nm_init() -> Tstrata_types_Result_8a632499 {
return Tstrata_types_Result_8a632499 { v: Arc::new(__nm_Tstrata_types_Result_8a632499::C1(Arc::new(String::from("invalid value: map, expected map with a single key")))) };
}

pub fn k_strata_kernel_json_de_types_UiErrorField_66cee961_k8acb4531() -> Tstrata_types_Result_8a632499 { __nm_konst(3863776886927469963u64, "k_strata_kernel_json_de_types_UiErrorField_66cee961_k8acb4531", k_strata_kernel_json_de_types_UiErrorField_66cee961_k8acb4531__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorField_66cee961_kcfe921df__nm_init() -> Arc<String> {
return Arc::new(String::from("name"));
}

pub fn k_strata_kernel_json_de_types_UiErrorField_66cee961_kcfe921df() -> Arc<String> { __nm_konst(4754379011475202970u64, "k_strata_kernel_json_de_types_UiErrorField_66cee961_kcfe921df", k_strata_kernel_json_de_types_UiErrorField_66cee961_kcfe921df__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorField_66cee961_kd7342353__nm_init() -> Tstrata_types_Result_8a632499 {
let mut t_0: Tstrata_types_UiErrorField;
t_0 = Tstrata_types_UiErrorField { v: Arc::new(__nm_Tstrata_types_UiErrorField::C0) };
return Tstrata_types_Result_8a632499 { v: Arc::new(__nm_Tstrata_types_Result_8a632499::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiErrorField_66cee961_kd7342353() -> Tstrata_types_Result_8a632499 { __nm_konst(9151078365228675343u64, "k_strata_kernel_json_de_types_UiErrorField_66cee961_kd7342353", k_strata_kernel_json_de_types_UiErrorField_66cee961_kd7342353__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorField_66cee961_ke545c282__nm_init() -> Arc<String> {
return Arc::new(String::from("prefix"));
}

pub fn k_strata_kernel_json_de_types_UiErrorField_66cee961_ke545c282() -> Arc<String> { __nm_konst(1811151280150641691u64, "k_strata_kernel_json_de_types_UiErrorField_66cee961_ke545c282", k_strata_kernel_json_de_types_UiErrorField_66cee961_ke545c282__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorField_66cee961_kee399156__nm_init() -> Arc<String> {
return Arc::new(String::from("string or map"));
}

pub fn k_strata_kernel_json_de_types_UiErrorField_66cee961_kee399156() -> Arc<String> { __nm_konst(12958455404684083576u64, "k_strata_kernel_json_de_types_UiErrorField_66cee961_kee399156", k_strata_kernel_json_de_types_UiErrorField_66cee961_kee399156__nm_init) }

pub fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_9acb7e69 {
let mut r_221: Tstrata_types_Result_9acb7e69;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_221 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_82: Tstd_Map_3e2222ea;
v_82 = __f0.clone();
r_221 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_o1(v_82);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k078e7021();
r_221 = k_strata_kernel_json_de_invalid_73b3f96f_u(a0, t_0);
}
}
}
return r_221;
}

fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k078e7021__nm_init() -> Arc<String> {
return Arc::new(String::from("struct UiErrorMessage"));
}

pub fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k078e7021() -> Arc<String> { __nm_konst(16051690276777000358u64, "k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k078e7021", k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k078e7021__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k0d3e9271__nm_init() -> Tstd_Option_f2e77094 {
return Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C0) };
}

pub fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k0d3e9271() -> Tstd_Option_f2e77094 { __nm_konst(4786963382547090175u64, "k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k0d3e9271", k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k0d3e9271__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k1269f7b4__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k1269f7b4() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(10862235958445858008u64, "k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k1269f7b4", k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k1269f7b4__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k12944d73__nm_init() -> Arc<String> {
return Arc::new(String::from("on"));
}

pub fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k12944d73() -> Arc<String> { __nm_konst(2608091453335657996u64, "k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k12944d73", k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k12944d73__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k146f8279__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k146f8279() -> Arc<String> { __nm_konst(17033573396987811442u64, "k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k146f8279", k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k146f8279__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k2545ff04__nm_init() -> Tstrata_types_Result_7350585b {
return Tstrata_types_Result_7350585b { v: Arc::new(__nm_Tstrata_types_Result_7350585b::C1(Arc::new(String::from("missing field `on`")))) };
}

pub fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k2545ff04() -> Tstrata_types_Result_7350585b { __nm_konst(16827185183539337252u64, "k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k2545ff04", k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k2545ff04__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k27f1412b__nm_init() -> Arc<String> {
return Arc::new(String::from("fallback"));
}

pub fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k27f1412b() -> Arc<String> { __nm_konst(15025496263300932761u64, "k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k27f1412b", k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k27f1412b__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k2a656f18__nm_init() -> Tstrata_types_Result_e190b6db {
return Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(Arc::new(String::from("missing field `applies_to`")))) };
}

pub fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k2a656f18() -> Tstrata_types_Result_e190b6db { __nm_konst(10160324317205270215u64, "k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k2a656f18", k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k2a656f18__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k4c59d05e__nm_init() -> Tstd_Option_c520696d {
return Tstd_Option_c520696d { v: Arc::new(__nm_Tstd_Option_c520696d::C0) };
}

pub fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k4c59d05e() -> Tstd_Option_c520696d { __nm_konst(12360066710262079386u64, "k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k4c59d05e", k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k4c59d05e__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k4e784a9c__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `text`")))) };
}

pub fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k4e784a9c() -> Tstrata_types_Result_bf59562b { __nm_konst(16701390292926163200u64, "k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k4e784a9c", k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k4e784a9c__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k54ecc86a__nm_init() -> Tstrata_types_Result_d2fe202b {
let mut t_0: Tstd_Option_ac72a09a;
t_0 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
return Tstrata_types_Result_d2fe202b { v: Arc::new(__nm_Tstrata_types_Result_d2fe202b::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k54ecc86a() -> Tstrata_types_Result_d2fe202b { __nm_konst(8726597290594646221u64, "k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k54ecc86a", k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k54ecc86a__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k5da47b59__nm_init() -> Tstrata_types_Result_e190b6db {
return Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(Arc::new(String::from("invalid length 5, expected struct UiErrorMessage with 6 elements")))) };
}

pub fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k5da47b59() -> Tstrata_types_Result_e190b6db { __nm_konst(16996357463454937074u64, "k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k5da47b59", k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k5da47b59__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k65efb1a8__nm_init() -> Arc<String> {
return Arc::new(String::from("text"));
}

pub fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k65efb1a8() -> Arc<String> { __nm_konst(4733905271285589221u64, "k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k65efb1a8", k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k65efb1a8__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k8257bc11__nm_init() -> Tstrata_types_Result_e190b6db {
return Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(Arc::new(String::from("invalid length 1, expected struct UiErrorMessage with 6 elements")))) };
}

pub fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k8257bc11() -> Tstrata_types_Result_e190b6db { __nm_konst(5068531645096181567u64, "k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k8257bc11", k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k8257bc11__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k86a12cb1__nm_init() -> Tstd_Option_603483f8 {
return Tstd_Option_603483f8 { v: Arc::new(__nm_Tstd_Option_603483f8::C0) };
}

pub fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k86a12cb1() -> Tstd_Option_603483f8 { __nm_konst(3284520220163851931u64, "k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k86a12cb1", k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k86a12cb1__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k899e8e96__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k899e8e96() -> Tstd_Option_28373926 { __nm_konst(11112699111098655848u64, "k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k899e8e96", k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k899e8e96__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k8bda3c8b__nm_init() -> Tstrata_types_Result_e190b6db {
return Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(Arc::new(String::from("missing field `kinds`")))) };
}

pub fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k8bda3c8b() -> Tstrata_types_Result_e190b6db { __nm_konst(15905033550213762117u64, "k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k8bda3c8b", k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k8bda3c8b__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k8ecfc891__nm_init() -> Tstd_Option_6afa7963 {
return Tstd_Option_6afa7963 { v: Arc::new(__nm_Tstd_Option_6afa7963::C0) };
}

pub fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k8ecfc891() -> Tstd_Option_6afa7963 { __nm_konst(3492301891670236362u64, "k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k8ecfc891", k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k8ecfc891__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k9a41f51b__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("invalid length 2, expected struct UiErrorMessage with 6 elements")))) };
}

pub fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k9a41f51b() -> Tstrata_types_Result_bf59562b { __nm_konst(14257137716111067257u64, "k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k9a41f51b", k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k9a41f51b__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_ka00ff319__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_ka00ff319() -> Arc<String> { __nm_konst(7512974161411806949u64, "k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_ka00ff319", k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_ka00ff319__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_kb0a52fc0__nm_init() -> Tstd_Option_2c81920a {
return Tstd_Option_2c81920a { v: Arc::new(__nm_Tstd_Option_2c81920a::C0) };
}

pub fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_kb0a52fc0() -> Tstd_Option_2c81920a { __nm_konst(5803877078812300451u64, "k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_kb0a52fc0", k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_kb0a52fc0__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_kc24fa66d__nm_init() -> Arc<String> {
return Arc::new(String::from("field"));
}

pub fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_kc24fa66d() -> Arc<String> { __nm_konst(12463958176933014985u64, "k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_kc24fa66d", k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_kc24fa66d__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_kc838f0a9__nm_init() -> Tstrata_types_Result_ffed1ce1 {
let mut t_0: Tstd_Option_d20b2e08;
t_0 = Tstd_Option_d20b2e08 { v: Arc::new(__nm_Tstd_Option_d20b2e08::C0) };
return Tstrata_types_Result_ffed1ce1 { v: Arc::new(__nm_Tstrata_types_Result_ffed1ce1::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_kc838f0a9() -> Tstrata_types_Result_ffed1ce1 { __nm_konst(10368864195246652410u64, "k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_kc838f0a9", k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_kc838f0a9__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_kf1b90d67__nm_init() -> Arc<String> {
return Arc::new(String::from("kinds"));
}

pub fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_kf1b90d67() -> Arc<String> { __nm_konst(11636401515938831114u64, "k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_kf1b90d67", k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_kf1b90d67__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_kf1c5ea95__nm_init() -> Tstrata_types_Result_7350585b {
return Tstrata_types_Result_7350585b { v: Arc::new(__nm_Tstrata_types_Result_7350585b::C1(Arc::new(String::from("invalid length 0, expected struct UiErrorMessage with 6 elements")))) };
}

pub fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_kf1c5ea95() -> Tstrata_types_Result_7350585b { __nm_konst(3620437072115454269u64, "k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_kf1c5ea95", k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_kf1c5ea95__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_kf5912f4e__nm_init() -> Arc<String> {
return Arc::new(String::from("applies_to"));
}

pub fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_kf5912f4e() -> Arc<String> { __nm_konst(4243862571655453030u64, "k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_kf5912f4e", k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_kf5912f4e__nm_init) }

pub fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_9acb7e69 {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_7350585b;
let mut x_15: Tstrata_types_Result_7350585b;
let mut r_81: Tstrata_types_Result_9acb7e69;
let mut r_221: Tstrata_types_Result_9acb7e69;
x_8 = __nm_bofu((((v_7.len() as u64)) as u128));
t_9 = Big::S(0i64);
t_10 = __nm_blt(t_9, x_8.clone());
if (t_10) != 0 {
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: Tstrata_types_Json;
t_11 = Big::S(0i64);
t_12 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_11.clone(), Big::S(0i64))) | (__nm_ble(t_12, t_11.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiErrorMessage", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_types_UiErrorOn_a5484845(t_13);
} else {
r_14 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_kf1c5ea95();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_7350585b::C0(__f0) => {
let mut v_16: Tstrata_types_UiErrorOn;
let mut t_17: Big;
let mut t_18: u8;
let mut r_23: Tstrata_types_Result_e190b6db;
let mut x_24: Tstrata_types_Result_e190b6db;
let mut r_79: Tstrata_types_Result_9acb7e69;
v_16 = __f0;
t_17 = Big::S(1i64);
t_18 = __nm_blt(t_17, x_8.clone());
if (t_18) != 0 {
let mut t_19: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_20: Big;
let mut t_21: Big;
let mut t_22: Tstrata_types_Json;
t_19 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_20 = Big::S(1i64);
t_21 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_20.clone(), Big::S(0i64))) | (__nm_ble(t_21, t_20.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiErrorMessage", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_22 = v_7[__nm_ix(((__nm_btos(t_20)) as u64))].clone();
r_23 = k_strata_kernel_json_de_array_ebc5802f_u(t_19, t_22);
} else {
r_23 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k8257bc11();
}
x_24 = r_23;
{ let __nm_s = x_24;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e190b6db::C0(__f0) => {
let mut v_25: Arc<Vec<Arc<String>>>;
let mut t_26: Big;
let mut t_27: u8;
let mut r_31: Tstrata_types_Result_bf59562b;
let mut x_32: Tstrata_types_Result_bf59562b;
let mut r_77: Tstrata_types_Result_9acb7e69;
v_25 = __f0;
t_26 = Big::S(2i64);
t_27 = __nm_blt(t_26, x_8.clone());
if (t_27) != 0 {
let mut t_28: Big;
let mut t_29: Big;
let mut t_30: Tstrata_types_Json;
t_28 = Big::S(2i64);
t_29 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_28.clone(), Big::S(0i64))) | (__nm_ble(t_29, t_28.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiErrorMessage", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_30 = v_7[__nm_ix(((__nm_btos(t_28)) as u64))].clone();
r_31 = k_strata_kernel_json_de_str_172dcb3a(t_30);
} else {
r_31 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k9a41f51b();
}
x_32 = r_31;
{ let __nm_s = x_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_33: Arc<String>;
let mut t_34: Big;
let mut t_35: u8;
let mut r_40: Tstrata_types_Result_d2fe202b;
let mut x_41: Tstrata_types_Result_d2fe202b;
let mut r_75: Tstrata_types_Result_9acb7e69;
v_33 = __f0;
t_34 = Big::S(3i64);
t_35 = __nm_blt(t_34, x_8.clone());
if (t_35) != 0 {
let mut t_36: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_37: Big;
let mut t_38: Big;
let mut t_39: Tstrata_types_Json;
t_36 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_37 = Big::S(3i64);
t_38 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_37.clone(), Big::S(0i64))) | (__nm_ble(t_38, t_37.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiErrorMessage", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_39 = v_7[__nm_ix(((__nm_btos(t_37)) as u64))].clone();
r_40 = k_strata_kernel_json_de_option_67999e6b_u(t_36, t_39);
} else {
r_40 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k54ecc86a();
}
x_41 = r_40;
{ let __nm_s = x_41;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d2fe202b::C0(__f0) => {
let mut v_42: Tstd_Option_ac72a09a;
let mut t_43: Big;
let mut t_44: u8;
let mut r_49: Tstrata_types_Result_ffed1ce1;
let mut x_50: Tstrata_types_Result_ffed1ce1;
let mut r_73: Tstrata_types_Result_9acb7e69;
v_42 = __f0;
t_43 = Big::S(4i64);
t_44 = __nm_blt(t_43, x_8.clone());
if (t_44) != 0 {
let mut t_45: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_8a632499>;
let mut t_46: Big;
let mut t_47: Big;
let mut t_48: Tstrata_types_Json;
t_45 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_8a632499 { k_strata_kernel_json_de_types_UiErrorField_66cee961(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_8a632499>) };
t_46 = Big::S(4i64);
t_47 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_46.clone(), Big::S(0i64))) | (__nm_ble(t_47, t_46.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiErrorMessage", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_48 = v_7[__nm_ix(((__nm_btos(t_46)) as u64))].clone();
r_49 = k_strata_kernel_json_de_option_9fd0778c_u(t_45, t_48);
} else {
r_49 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_kc838f0a9();
}
x_50 = r_49;
{ let __nm_s = x_50;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ffed1ce1::C0(__f0) => {
let mut v_51: Tstd_Option_d20b2e08;
let mut t_52: Big;
let mut t_53: u8;
let mut r_58: Tstrata_types_Result_e190b6db;
let mut x_59: Tstrata_types_Result_e190b6db;
let mut r_71: Tstrata_types_Result_9acb7e69;
v_51 = __f0;
t_52 = Big::S(5i64);
t_53 = __nm_blt(t_52, x_8.clone());
if (t_53) != 0 {
let mut t_54: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_55: Big;
let mut t_56: Big;
let mut t_57: Tstrata_types_Json;
t_54 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_55 = Big::S(5i64);
t_56 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_55.clone(), Big::S(0i64))) | (__nm_ble(t_56, t_55.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiErrorMessage", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_57 = {v_7}[__nm_ix(((__nm_btos(t_55)) as u64))].clone();
r_58 = k_strata_kernel_json_de_array_ebc5802f_u(t_54, t_57);
} else {
r_58 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k5da47b59();
}
x_59 = r_58;
{ let __nm_s = x_59;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e190b6db::C0(__f0) => {
let mut v_60: Arc<Vec<Arc<String>>>;
let mut t_61: Big;
let mut t_62: u8;
let mut r_69: Tstrata_types_Result_9acb7e69;
v_60 = __f0;
t_61 = Big::S(6i64);
t_62 = __nm_blt(t_61, x_8.clone());
if (t_62) != 0 {
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Arc<String>;
let mut t_67: Arc<String>;
t_63 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k146f8279();
t_64 = __nm_bdec(x_8);
t_65 = __nm_cat(t_63, &*{t_64});
t_66 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_ka00ff319();
t_67 = __nm_cat(t_65, &*{t_66});
r_69 = Tstrata_types_Result_9acb7e69 { v: Arc::new(__nm_Tstrata_types_Result_9acb7e69::C1(t_67)) };
} else {
let mut t_68: Tstrata_types_UiErrorMessage;
t_68 = Tstrata_types_UiErrorMessage { f_0: v_16, f_1: v_25, f_2: v_33, f_3: v_42, f_4: v_51, f_5: v_60 };
r_69 = Tstrata_types_Result_9acb7e69 { v: Arc::new(__nm_Tstrata_types_Result_9acb7e69::C0(t_68)) };
}
r_71 = r_69;
}
__nm_Tstrata_types_Result_e190b6db::C1(__f0) => {
let mut v_70: Arc<String>;
v_70 = __f0;
r_71 = Tstrata_types_Result_9acb7e69 { v: Arc::new(__nm_Tstrata_types_Result_9acb7e69::C1(v_70)) };
}
_ => {
__nm_trap();
}
}
}
r_73 = r_71;
}
__nm_Tstrata_types_Result_ffed1ce1::C1(__f0) => {
let mut v_72: Arc<String>;
v_72 = __f0;
r_73 = Tstrata_types_Result_9acb7e69 { v: Arc::new(__nm_Tstrata_types_Result_9acb7e69::C1(v_72)) };
}
_ => {
__nm_trap();
}
}
}
r_75 = r_73;
}
__nm_Tstrata_types_Result_d2fe202b::C1(__f0) => {
let mut v_74: Arc<String>;
v_74 = __f0;
r_75 = Tstrata_types_Result_9acb7e69 { v: Arc::new(__nm_Tstrata_types_Result_9acb7e69::C1(v_74)) };
}
_ => {
__nm_trap();
}
}
}
r_77 = r_75;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_76: Arc<String>;
v_76 = __f0;
r_77 = Tstrata_types_Result_9acb7e69 { v: Arc::new(__nm_Tstrata_types_Result_9acb7e69::C1(v_76)) };
}
_ => {
__nm_trap();
}
}
}
r_79 = r_77;
}
__nm_Tstrata_types_Result_e190b6db::C1(__f0) => {
let mut v_78: Arc<String>;
v_78 = __f0;
r_79 = Tstrata_types_Result_9acb7e69 { v: Arc::new(__nm_Tstrata_types_Result_9acb7e69::C1(v_78)) };
}
_ => {
__nm_trap();
}
}
}
r_81 = r_79;
}
__nm_Tstrata_types_Result_7350585b::C1(__f0) => {
let mut v_80: Arc<String>;
v_80 = __f0;
r_81 = Tstrata_types_Result_9acb7e69 { v: Arc::new(__nm_Tstrata_types_Result_9acb7e69::C1(v_80)) };
}
_ => {
__nm_trap();
}
}
}
r_221 = r_81;
return r_221;
}

pub fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_o1(mut v_82: Tstd_Map_3e2222ea) -> Tstrata_types_Result_9acb7e69 {
let mut t_83: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_84: Arc<String>;
let mut t_85: Tstd_Option_3ee93bd4;
let mut r_88: Tstd_Option_2c81920a;
let mut x_89: Tstd_Option_2c81920a;
let mut t_90: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_91: Arc<String>;
let mut t_92: Tstd_Option_3ee93bd4;
let mut r_96: Tstd_Option_603483f8;
let mut x_97: Tstd_Option_603483f8;
let mut t_98: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_99: Arc<String>;
let mut t_100: Tstd_Option_3ee93bd4;
let mut r_103: Tstd_Option_f2e77094;
let mut x_104: Tstd_Option_f2e77094;
let mut t_105: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_106: Arc<String>;
let mut t_107: Tstd_Option_3ee93bd4;
let mut r_111: Tstd_Option_6afa7963;
let mut x_112: Tstd_Option_6afa7963;
let mut t_113: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_114: Arc<String>;
let mut t_115: Tstd_Option_3ee93bd4;
let mut r_119: Tstd_Option_c520696d;
let mut x_120: Tstd_Option_c520696d;
let mut t_121: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_122: Arc<String>;
let mut t_123: Tstd_Option_3ee93bd4;
let mut r_127: Tstd_Option_603483f8;
let mut x_128: Tstd_Option_603483f8;
let mut x_129: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_136: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_137: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_144: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_145: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_152: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_153: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_160: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_161: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_168: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_169: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_176: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_177: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_178: Tstd_Option_28373926;
let mut t_179: Tstd_Option_28373926;
let mut t_181: u64;
let mut t_182: u64;
let mut r_220: Tstrata_types_Result_9acb7e69;
let mut r_221: Tstrata_types_Result_9acb7e69;
t_83 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_84 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k12944d73();
t_85 = k_std_map_get_a108ffd7_u(t_83, v_82.clone(), t_84);
{ let __nm_s = t_85;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_88 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_kb0a52fc0();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_86: Tstrata_types_Json;
let mut t_87: Tstrata_types_Result_7350585b;
v_86 = __f0;
t_87 = k_strata_kernel_json_de_types_UiErrorOn_a5484845(v_86);
r_88 = Tstd_Option_2c81920a { v: Arc::new(__nm_Tstd_Option_2c81920a::C1(t_87)) };
}
_ => {
__nm_trap();
}
}
}
x_89 = r_88;
t_90 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_91 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_kf1b90d67();
t_92 = k_std_map_get_a108ffd7_u(t_90, v_82.clone(), t_91);
{ let __nm_s = t_92;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_96 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k86a12cb1();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_93: Tstrata_types_Json;
v_93 = __f0;
r_96 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_o3(v_93);
}
_ => {
__nm_trap();
}
}
}
x_97 = r_96;
t_98 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_99 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k65efb1a8();
t_100 = k_std_map_get_a108ffd7_u(t_98, v_82.clone(), t_99);
{ let __nm_s = t_100;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_103 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k0d3e9271();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_101: Tstrata_types_Json;
let mut t_102: Tstrata_types_Result_bf59562b;
v_101 = __f0;
t_102 = k_strata_kernel_json_de_str_172dcb3a(v_101);
r_103 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_102)) };
}
_ => {
__nm_trap();
}
}
}
x_104 = r_103;
t_105 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_106 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k27f1412b();
t_107 = k_std_map_get_a108ffd7_u(t_105, v_82.clone(), t_106);
{ let __nm_s = t_107;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_111 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k8ecfc891();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_108: Tstrata_types_Json;
v_108 = __f0;
r_111 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_o4(v_108);
}
_ => {
__nm_trap();
}
}
}
x_112 = r_111;
t_113 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_114 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_kc24fa66d();
t_115 = k_std_map_get_a108ffd7_u(t_113, v_82.clone(), t_114);
{ let __nm_s = t_115;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_119 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k4c59d05e();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_116: Tstrata_types_Json;
v_116 = __f0;
r_119 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_o5(v_116);
}
_ => {
__nm_trap();
}
}
}
x_120 = r_119;
t_121 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_122 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_kf5912f4e();
t_123 = k_std_map_get_a108ffd7_u(t_121, v_82, t_122);
{ let __nm_s = t_123;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_127 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k86a12cb1();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_124: Tstrata_types_Json;
v_124 = __f0;
r_127 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_o6(v_124);
}
_ => {
__nm_trap();
}
}
}
x_128 = r_127;
x_129 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k1269f7b4();
{ let __nm_s = x_89.clone();
match &*__nm_s.v {
__nm_Tstd_Option_2c81920a::C0 => {
r_136 = x_129;
}
__nm_Tstd_Option_2c81920a::C1(__f0) => {
let mut v_130: Tstrata_types_Result_7350585b;
v_130 = __f0.clone();
r_136 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_o7(v_130, x_129);
}
_ => {
__nm_trap();
}
}
}
x_137 = r_136;
{ let __nm_s = x_97.clone();
match &*__nm_s.v {
__nm_Tstd_Option_603483f8::C0 => {
r_144 = x_137;
}
__nm_Tstd_Option_603483f8::C1(__f0) => {
let mut v_138: Tstrata_types_Result_e190b6db;
v_138 = __f0.clone();
r_144 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_o8(v_138, x_137);
}
_ => {
__nm_trap();
}
}
}
x_145 = r_144;
{ let __nm_s = x_104.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_152 = x_145;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_146: Tstrata_types_Result_bf59562b;
v_146 = __f0.clone();
r_152 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_o9(v_146, x_145);
}
_ => {
__nm_trap();
}
}
}
x_153 = r_152;
{ let __nm_s = x_112.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6afa7963::C0 => {
r_160 = x_153;
}
__nm_Tstd_Option_6afa7963::C1(__f0) => {
let mut v_154: Tstrata_types_Result_d2fe202b;
v_154 = __f0.clone();
r_160 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_o10(v_154, x_153);
}
_ => {
__nm_trap();
}
}
}
x_161 = r_160;
{ let __nm_s = x_120.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c520696d::C0 => {
r_168 = x_161;
}
__nm_Tstd_Option_c520696d::C1(__f0) => {
let mut v_162: Tstrata_types_Result_ffed1ce1;
v_162 = __f0.clone();
r_168 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_o11(v_162, x_161);
}
_ => {
__nm_trap();
}
}
}
x_169 = r_168;
{ let __nm_s = x_128.clone();
match &*__nm_s.v {
__nm_Tstd_Option_603483f8::C0 => {
r_176 = x_169;
}
__nm_Tstd_Option_603483f8::C1(__f0) => {
let mut v_170: Tstrata_types_Result_e190b6db;
v_170 = __f0.clone();
r_176 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_o12(v_170, x_169);
}
_ => {
__nm_trap();
}
}
}
x_177 = r_176;
t_178 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k899e8e96();
t_179 = t_178;
t_181 = 0u64;
t_182 = (x_177.len() as u64);
'l_L_183: loop {
__nm_tick("strata.kernel.json.de.types.UiErrorMessage");
let mut t_180: Tstd_Tuple2_c93ae201;
let mut r_187: Tstd_Option_28373926;
if ((((t_181) >= (t_182)) as u8)) != 0 {
break 'l_L_183;
} else {
}
t_180 = x_177[__nm_ix(t_181)].clone();
{ let __nm_s = t_179.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_187 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_180)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_184: Tstd_Tuple2_c93ae201;
v_184 = __f0.clone();
r_187 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_o13(t_180, v_184, t_179);
}
_ => {
__nm_trap();
}
}
}
t_179 = r_187;
t_181 = (t_181).wrapping_add(1u64);
}
{ let __nm_s = t_179;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
r_220 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_o2(x_89, x_97, x_104, x_112, x_120, x_128);
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_219: Tstd_Tuple2_c93ae201;
v_219 = __f0;
r_220 = Tstrata_types_Result_9acb7e69 { v: Arc::new(__nm_Tstrata_types_Result_9acb7e69::C1(v_219.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_221 = r_220;
return r_221;
}

pub fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_o10(mut v_154: Tstrata_types_Result_d2fe202b, mut x_153: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_159: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_160: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_154;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d2fe202b::C0(__f0) => {
r_159 = x_153;
}
__nm_Tstrata_types_Result_d2fe202b::C1(__f0) => {
let mut v_156: Arc<String>;
let mut t_157: Arc<String>;
let mut t_158: Tstd_Tuple2_c93ae201;
v_156 = __f0;
t_157 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k27f1412b();
t_158 = Tstd_Tuple2_c93ae201 { f_0: t_157, f_1: v_156 };
r_159 = { let mut __t = x_153; let __v = t_158; __nm_push("strata.kernel.json.de.types.UiErrorMessage", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_160 = r_159;
return r_160;
}

pub fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_o11(mut v_162: Tstrata_types_Result_ffed1ce1, mut x_161: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_167: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_168: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_162;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ffed1ce1::C0(__f0) => {
r_167 = x_161;
}
__nm_Tstrata_types_Result_ffed1ce1::C1(__f0) => {
let mut v_164: Arc<String>;
let mut t_165: Arc<String>;
let mut t_166: Tstd_Tuple2_c93ae201;
v_164 = __f0;
t_165 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_kc24fa66d();
t_166 = Tstd_Tuple2_c93ae201 { f_0: t_165, f_1: v_164 };
r_167 = { let mut __t = x_161; let __v = t_166; __nm_push("strata.kernel.json.de.types.UiErrorMessage", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_168 = r_167;
return r_168;
}

pub fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_o12(mut v_170: Tstrata_types_Result_e190b6db, mut x_169: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_175: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_176: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_170;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e190b6db::C0(__f0) => {
r_175 = x_169;
}
__nm_Tstrata_types_Result_e190b6db::C1(__f0) => {
let mut v_172: Arc<String>;
let mut t_173: Arc<String>;
let mut t_174: Tstd_Tuple2_c93ae201;
v_172 = __f0;
t_173 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_kf5912f4e();
t_174 = Tstd_Tuple2_c93ae201 { f_0: t_173, f_1: v_172 };
r_175 = { let mut __t = x_169; let __v = t_174; __nm_push("strata.kernel.json.de.types.UiErrorMessage", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_176 = r_175;
return r_176;
}

pub fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_o13(mut t_180: Tstd_Tuple2_c93ae201, mut v_184: Tstd_Tuple2_c93ae201, mut t_179: Tstd_Option_28373926) -> Tstd_Option_28373926 {
let mut t_185: u8;
let mut r_186: Tstd_Option_28373926;
let mut r_187: Tstd_Option_28373926;
t_185 = __nm_slt(&*{t_180.f_0.clone()}, &*{v_184.f_0});
if (t_185) != 0 {
r_186 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_180)) };
} else {
r_186 = t_179;
}
r_187 = r_186;
return r_187;
}

pub fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_o2(mut x_89: Tstd_Option_2c81920a, mut x_97: Tstd_Option_603483f8, mut x_104: Tstd_Option_f2e77094, mut x_112: Tstd_Option_6afa7963, mut x_120: Tstd_Option_c520696d, mut x_128: Tstd_Option_603483f8) -> Tstrata_types_Result_9acb7e69 {
let mut r_189: Tstrata_types_Result_7350585b;
let mut r_218: Tstrata_types_Result_9acb7e69;
let mut r_220: Tstrata_types_Result_9acb7e69;
{ let __nm_s = x_89;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c81920a::C0 => {
r_189 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k2545ff04();
}
__nm_Tstd_Option_2c81920a::C1(__f0) => {
let mut v_188: Tstrata_types_Result_7350585b;
v_188 = __f0;
r_189 = v_188;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_189;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_7350585b::C0(__f0) => {
let mut v_190: Tstrata_types_UiErrorOn;
let mut r_192: Tstrata_types_Result_e190b6db;
let mut r_216: Tstrata_types_Result_9acb7e69;
v_190 = __f0;
{ let __nm_s = x_97;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_603483f8::C0 => {
r_192 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k8bda3c8b();
}
__nm_Tstd_Option_603483f8::C1(__f0) => {
let mut v_191: Tstrata_types_Result_e190b6db;
v_191 = __f0;
r_192 = v_191;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_192;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e190b6db::C0(__f0) => {
let mut v_193: Arc<Vec<Arc<String>>>;
let mut r_195: Tstrata_types_Result_bf59562b;
let mut r_214: Tstrata_types_Result_9acb7e69;
v_193 = __f0;
{ let __nm_s = x_104;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_195 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k4e784a9c();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_194: Tstrata_types_Result_bf59562b;
v_194 = __f0;
r_195 = v_194;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_195;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_196: Arc<String>;
let mut r_198: Tstrata_types_Result_d2fe202b;
let mut r_212: Tstrata_types_Result_9acb7e69;
v_196 = __f0;
{ let __nm_s = x_112;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6afa7963::C0 => {
r_198 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k54ecc86a();
}
__nm_Tstd_Option_6afa7963::C1(__f0) => {
let mut v_197: Tstrata_types_Result_d2fe202b;
v_197 = __f0;
r_198 = v_197;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_198;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d2fe202b::C0(__f0) => {
let mut v_199: Tstd_Option_ac72a09a;
let mut r_201: Tstrata_types_Result_ffed1ce1;
let mut r_210: Tstrata_types_Result_9acb7e69;
v_199 = __f0;
{ let __nm_s = x_120;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c520696d::C0 => {
r_201 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_kc838f0a9();
}
__nm_Tstd_Option_c520696d::C1(__f0) => {
let mut v_200: Tstrata_types_Result_ffed1ce1;
v_200 = __f0;
r_201 = v_200;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_201;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ffed1ce1::C0(__f0) => {
let mut v_202: Tstd_Option_d20b2e08;
let mut r_204: Tstrata_types_Result_e190b6db;
let mut r_208: Tstrata_types_Result_9acb7e69;
v_202 = __f0;
{ let __nm_s = x_128;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_603483f8::C0 => {
r_204 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k2a656f18();
}
__nm_Tstd_Option_603483f8::C1(__f0) => {
let mut v_203: Tstrata_types_Result_e190b6db;
v_203 = __f0;
r_204 = v_203;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_204;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e190b6db::C0(__f0) => {
let mut v_205: Arc<Vec<Arc<String>>>;
let mut t_206: Tstrata_types_UiErrorMessage;
v_205 = __f0;
t_206 = Tstrata_types_UiErrorMessage { f_0: v_190, f_1: v_193, f_2: v_196, f_3: v_199, f_4: v_202, f_5: v_205 };
r_208 = Tstrata_types_Result_9acb7e69 { v: Arc::new(__nm_Tstrata_types_Result_9acb7e69::C0(t_206)) };
}
__nm_Tstrata_types_Result_e190b6db::C1(__f0) => {
let mut v_207: Arc<String>;
v_207 = __f0;
r_208 = Tstrata_types_Result_9acb7e69 { v: Arc::new(__nm_Tstrata_types_Result_9acb7e69::C1(v_207)) };
}
_ => {
__nm_trap();
}
}
}
r_210 = r_208;
}
__nm_Tstrata_types_Result_ffed1ce1::C1(__f0) => {
let mut v_209: Arc<String>;
v_209 = __f0;
r_210 = Tstrata_types_Result_9acb7e69 { v: Arc::new(__nm_Tstrata_types_Result_9acb7e69::C1(v_209)) };
}
_ => {
__nm_trap();
}
}
}
r_212 = r_210;
}
__nm_Tstrata_types_Result_d2fe202b::C1(__f0) => {
let mut v_211: Arc<String>;
v_211 = __f0;
r_212 = Tstrata_types_Result_9acb7e69 { v: Arc::new(__nm_Tstrata_types_Result_9acb7e69::C1(v_211)) };
}
_ => {
__nm_trap();
}
}
}
r_214 = r_212;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_213: Arc<String>;
v_213 = __f0;
r_214 = Tstrata_types_Result_9acb7e69 { v: Arc::new(__nm_Tstrata_types_Result_9acb7e69::C1(v_213)) };
}
_ => {
__nm_trap();
}
}
}
r_216 = r_214;
}
__nm_Tstrata_types_Result_e190b6db::C1(__f0) => {
let mut v_215: Arc<String>;
v_215 = __f0;
r_216 = Tstrata_types_Result_9acb7e69 { v: Arc::new(__nm_Tstrata_types_Result_9acb7e69::C1(v_215)) };
}
_ => {
__nm_trap();
}
}
}
r_218 = r_216;
}
__nm_Tstrata_types_Result_7350585b::C1(__f0) => {
let mut v_217: Arc<String>;
v_217 = __f0;
r_218 = Tstrata_types_Result_9acb7e69 { v: Arc::new(__nm_Tstrata_types_Result_9acb7e69::C1(v_217)) };
}
_ => {
__nm_trap();
}
}
}
r_220 = r_218;
return r_220;
}

pub fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_o3(mut v_93: Tstrata_types_Json) -> Tstd_Option_603483f8 {
let mut t_94: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_95: Tstrata_types_Result_e190b6db;
let mut r_96: Tstd_Option_603483f8;
t_94 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_95 = k_strata_kernel_json_de_array_ebc5802f_u(t_94, v_93);
r_96 = Tstd_Option_603483f8 { v: Arc::new(__nm_Tstd_Option_603483f8::C1(t_95)) };
return r_96;
}

pub fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_o4(mut v_108: Tstrata_types_Json) -> Tstd_Option_6afa7963 {
let mut t_109: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_110: Tstrata_types_Result_d2fe202b;
let mut r_111: Tstd_Option_6afa7963;
t_109 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_110 = k_strata_kernel_json_de_option_67999e6b_u(t_109, v_108);
r_111 = Tstd_Option_6afa7963 { v: Arc::new(__nm_Tstd_Option_6afa7963::C1(t_110)) };
return r_111;
}

pub fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_o5(mut v_116: Tstrata_types_Json) -> Tstd_Option_c520696d {
let mut t_117: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_8a632499>;
let mut t_118: Tstrata_types_Result_ffed1ce1;
let mut r_119: Tstd_Option_c520696d;
t_117 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_8a632499 { k_strata_kernel_json_de_types_UiErrorField_66cee961(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_8a632499>) };
t_118 = k_strata_kernel_json_de_option_9fd0778c_u(t_117, v_116);
r_119 = Tstd_Option_c520696d { v: Arc::new(__nm_Tstd_Option_c520696d::C1(t_118)) };
return r_119;
}

pub fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_o6(mut v_124: Tstrata_types_Json) -> Tstd_Option_603483f8 {
let mut t_125: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_126: Tstrata_types_Result_e190b6db;
let mut r_127: Tstd_Option_603483f8;
t_125 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_126 = k_strata_kernel_json_de_array_ebc5802f_u(t_125, v_124);
r_127 = Tstd_Option_603483f8 { v: Arc::new(__nm_Tstd_Option_603483f8::C1(t_126)) };
return r_127;
}

pub fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_o7(mut v_130: Tstrata_types_Result_7350585b, mut x_129: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_135: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_136: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_130;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_7350585b::C0(__f0) => {
r_135 = x_129;
}
__nm_Tstrata_types_Result_7350585b::C1(__f0) => {
let mut v_132: Arc<String>;
let mut t_133: Arc<String>;
let mut t_134: Tstd_Tuple2_c93ae201;
v_132 = __f0;
t_133 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k12944d73();
t_134 = Tstd_Tuple2_c93ae201 { f_0: t_133, f_1: v_132 };
r_135 = { let mut __t = x_129; let __v = t_134; __nm_push("strata.kernel.json.de.types.UiErrorMessage", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_136 = r_135;
return r_136;
}

pub fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_o8(mut v_138: Tstrata_types_Result_e190b6db, mut x_137: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_143: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_144: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_138;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e190b6db::C0(__f0) => {
r_143 = x_137;
}
__nm_Tstrata_types_Result_e190b6db::C1(__f0) => {
let mut v_140: Arc<String>;
let mut t_141: Arc<String>;
let mut t_142: Tstd_Tuple2_c93ae201;
v_140 = __f0;
t_141 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_kf1b90d67();
t_142 = Tstd_Tuple2_c93ae201 { f_0: t_141, f_1: v_140 };
r_143 = { let mut __t = x_137; let __v = t_142; __nm_push("strata.kernel.json.de.types.UiErrorMessage", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_144 = r_143;
return r_144;
}

pub fn k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_o9(mut v_146: Tstrata_types_Result_bf59562b, mut x_145: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_151: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_152: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_146;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_151 = x_145;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_148: Arc<String>;
let mut t_149: Arc<String>;
let mut t_150: Tstd_Tuple2_c93ae201;
v_148 = __f0;
t_149 = k_strata_kernel_json_de_types_UiErrorMessa_52b151e8_k65efb1a8();
t_150 = Tstd_Tuple2_c93ae201 { f_0: t_149, f_1: v_148 };
r_151 = { let mut __t = x_145; let __v = t_150; __nm_push("strata.kernel.json.de.types.UiErrorMessage", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_152 = r_151;
return r_152;
}

pub fn k_strata_kernel_json_de_types_UiErrorOn_a5484845(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_7350585b {
let mut r_60: Tstrata_types_Result_7350585b;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_5: Arc<String>;
let mut x_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: u8;
let mut r_16: Tstrata_types_Result_7350585b;
v_5 = __f0.clone();
x_6 = v_5;
t_7 = k_strata_kernel_json_de_types_UiErrorOn_a5484845_k4d207685();
t_8 = __nm_seq(&*{x_6.clone()}, &*{t_7});
if (t_8) != 0 {
r_16 = k_strata_kernel_json_de_types_UiErrorOn_a5484845_k218a0a18();
} else {
let mut t_9: Arc<String>;
let mut t_10: u8;
let mut r_15: Tstrata_types_Result_7350585b;
t_9 = k_strata_kernel_json_de_types_UiErrorOn_a5484845_kf5577d7f();
t_10 = __nm_seq(&*{x_6.clone()}, &*{t_9});
if (t_10) != 0 {
r_15 = k_strata_kernel_json_de_types_UiErrorOn_a5484845_k7f3a0f30();
} else {
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
t_11 = k_strata_kernel_json_de_types_UiErrorOn_a5484845_k26ae6de8();
t_12 = __nm_cat(t_11, &*{x_6});
t_13 = k_strata_kernel_json_de_types_UiErrorOn_a5484845_k6b097387();
t_14 = __nm_cat(t_12, &*{t_13});
r_15 = Tstrata_types_Result_7350585b { v: Arc::new(__nm_Tstrata_types_Result_7350585b::C1(t_14)) };
}
r_16 = r_15;
}
r_60 = r_16;
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_19: Tstd_Map_3e2222ea;
let mut t_20: Big;
let mut t_21: Big;
let mut t_22: u8;
let mut r_59: Tstrata_types_Result_7350585b;
v_19 = __f0.clone();
t_20 = k_std_map_size_a9803e75(v_19.clone());
t_21 = Big::S(1i64);
t_22 = __nm_beq(t_20, t_21);
if (t_22) != 0 {
let mut t_23: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_24: Big;
let mut t_25: Big;
let mut t_26: Tstd_Tuple2_10f8778a;
let mut t_27: Arc<String>;
let mut t_28: u8;
let mut r_58: Tstrata_types_Result_7350585b;
t_23 = k_std_map_entries_cdcfb600(v_19);
t_24 = Big::S(0i64);
t_25 = __nm_bofu((((t_23.len() as u64)) as u128));
if (((__nm_blt(t_24.clone(), Big::S(0i64))) | (__nm_ble(t_25, t_24.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiErrorOn", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_26 = {t_23}[__nm_ix(((__nm_btos(t_24)) as u64))].clone();
t_27 = k_strata_kernel_json_de_types_UiErrorOn_a5484845_k4d207685();
t_28 = __nm_seq(&*{t_26.f_0.clone()}, &*{t_27});
if (t_28) != 0 {
let mut r_39: Tstrata_types_Result_7350585b;
{ let __nm_s = t_26.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_39 = k_strata_kernel_json_de_types_UiErrorOn_a5484845_k218a0a18();
}
_ => {
let mut t_30: Arc<String>;
t_30 = k_strata_kernel_json_de_types_UiErrorOn_a5484845_k1475a1bd();
r_39 = k_strata_kernel_json_de_invalid_65a08e4f_u(t_26.f_1, t_30);
}
}
}
r_58 = r_39;
} else {
let mut t_40: Arc<String>;
let mut t_41: u8;
let mut r_57: Tstrata_types_Result_7350585b;
t_40 = k_strata_kernel_json_de_types_UiErrorOn_a5484845_kf5577d7f();
t_41 = __nm_seq(&*{t_26.f_0.clone()}, &*{t_40});
if (t_41) != 0 {
let mut r_52: Tstrata_types_Result_7350585b;
{ let __nm_s = t_26.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_52 = k_strata_kernel_json_de_types_UiErrorOn_a5484845_k7f3a0f30();
}
_ => {
let mut t_43: Arc<String>;
t_43 = k_strata_kernel_json_de_types_UiErrorOn_a5484845_k1475a1bd();
r_52 = k_strata_kernel_json_de_invalid_65a08e4f_u(t_26.f_1, t_43);
}
}
}
r_57 = r_52;
} else {
let mut t_53: Arc<String>;
let mut t_54: Arc<String>;
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
t_53 = k_strata_kernel_json_de_types_UiErrorOn_a5484845_k26ae6de8();
t_54 = __nm_cat(t_53, &*{t_26.f_0});
t_55 = k_strata_kernel_json_de_types_UiErrorOn_a5484845_k6b097387();
t_56 = __nm_cat(t_54, &*{t_55});
r_57 = Tstrata_types_Result_7350585b { v: Arc::new(__nm_Tstrata_types_Result_7350585b::C1(t_56)) };
}
r_58 = r_57;
}
r_59 = r_58;
} else {
r_59 = k_strata_kernel_json_de_types_UiErrorOn_a5484845_k2c71314f();
}
r_60 = r_59;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_UiErrorOn_a5484845_ka8e65402();
r_60 = k_strata_kernel_json_de_invalid_65a08e4f_u(a0, t_0);
}
}
}
return r_60;
}

fn k_strata_kernel_json_de_types_UiErrorOn_a5484845_k1475a1bd__nm_init() -> Arc<String> {
return Arc::new(String::from("unit"));
}

pub fn k_strata_kernel_json_de_types_UiErrorOn_a5484845_k1475a1bd() -> Arc<String> { __nm_konst(14116405291004914985u64, "k_strata_kernel_json_de_types_UiErrorOn_a5484845_k1475a1bd", k_strata_kernel_json_de_types_UiErrorOn_a5484845_k1475a1bd__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorOn_a5484845_k218a0a18__nm_init() -> Tstrata_types_Result_7350585b {
let mut t_0: Tstrata_types_UiErrorOn;
t_0 = Tstrata_types_UiErrorOn { v: Arc::new(__nm_Tstrata_types_UiErrorOn::C0) };
return Tstrata_types_Result_7350585b { v: Arc::new(__nm_Tstrata_types_Result_7350585b::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiErrorOn_a5484845_k218a0a18() -> Tstrata_types_Result_7350585b { __nm_konst(11906748455509162128u64, "k_strata_kernel_json_de_types_UiErrorOn_a5484845_k218a0a18", k_strata_kernel_json_de_types_UiErrorOn_a5484845_k218a0a18__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorOn_a5484845_k26ae6de8__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown variant `"));
}

pub fn k_strata_kernel_json_de_types_UiErrorOn_a5484845_k26ae6de8() -> Arc<String> { __nm_konst(12892546572989931260u64, "k_strata_kernel_json_de_types_UiErrorOn_a5484845_k26ae6de8", k_strata_kernel_json_de_types_UiErrorOn_a5484845_k26ae6de8__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorOn_a5484845_k2c71314f__nm_init() -> Tstrata_types_Result_7350585b {
return Tstrata_types_Result_7350585b { v: Arc::new(__nm_Tstrata_types_Result_7350585b::C1(Arc::new(String::from("invalid value: map, expected map with a single key")))) };
}

pub fn k_strata_kernel_json_de_types_UiErrorOn_a5484845_k2c71314f() -> Tstrata_types_Result_7350585b { __nm_konst(4423686569394472310u64, "k_strata_kernel_json_de_types_UiErrorOn_a5484845_k2c71314f", k_strata_kernel_json_de_types_UiErrorOn_a5484845_k2c71314f__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorOn_a5484845_k4d207685__nm_init() -> Arc<String> {
return Arc::new(String::from("check"));
}

pub fn k_strata_kernel_json_de_types_UiErrorOn_a5484845_k4d207685() -> Arc<String> { __nm_konst(10532221078496566654u64, "k_strata_kernel_json_de_types_UiErrorOn_a5484845_k4d207685", k_strata_kernel_json_de_types_UiErrorOn_a5484845_k4d207685__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorOn_a5484845_k6b097387__nm_init() -> Arc<String> {
return Arc::new(String::from("`, expected `check` or `error`"));
}

pub fn k_strata_kernel_json_de_types_UiErrorOn_a5484845_k6b097387() -> Arc<String> { __nm_konst(16052293274947540547u64, "k_strata_kernel_json_de_types_UiErrorOn_a5484845_k6b097387", k_strata_kernel_json_de_types_UiErrorOn_a5484845_k6b097387__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorOn_a5484845_k7f3a0f30__nm_init() -> Tstrata_types_Result_7350585b {
let mut t_0: Tstrata_types_UiErrorOn;
t_0 = Tstrata_types_UiErrorOn { v: Arc::new(__nm_Tstrata_types_UiErrorOn::C1) };
return Tstrata_types_Result_7350585b { v: Arc::new(__nm_Tstrata_types_Result_7350585b::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiErrorOn_a5484845_k7f3a0f30() -> Tstrata_types_Result_7350585b { __nm_konst(11036340327440401849u64, "k_strata_kernel_json_de_types_UiErrorOn_a5484845_k7f3a0f30", k_strata_kernel_json_de_types_UiErrorOn_a5484845_k7f3a0f30__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorOn_a5484845_ka8e65402__nm_init() -> Arc<String> {
return Arc::new(String::from("string or map"));
}

pub fn k_strata_kernel_json_de_types_UiErrorOn_a5484845_ka8e65402() -> Arc<String> { __nm_konst(9541996103512517909u64, "k_strata_kernel_json_de_types_UiErrorOn_a5484845_ka8e65402", k_strata_kernel_json_de_types_UiErrorOn_a5484845_ka8e65402__nm_init) }

fn k_strata_kernel_json_de_types_UiErrorOn_a5484845_kf5577d7f__nm_init() -> Arc<String> {
return Arc::new(String::from("error"));
}

pub fn k_strata_kernel_json_de_types_UiErrorOn_a5484845_kf5577d7f() -> Arc<String> { __nm_konst(2686103550820447333u64, "k_strata_kernel_json_de_types_UiErrorOn_a5484845_kf5577d7f", k_strata_kernel_json_de_types_UiErrorOn_a5484845_kf5577d7f__nm_init) }

pub fn k_strata_kernel_json_de_types_UiFieldDispl_09fef45a(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_db53df62 {
let mut r_105: Tstrata_types_Result_db53df62;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_105 = k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_44: Tstd_Map_3e2222ea;
v_44 = __f0.clone();
r_105 = k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_o1(v_44);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_k2e574d3e();
r_105 = k_strata_kernel_json_de_invalid_5d425fc1_u(a0, t_0);
}
}
}
return r_105;
}

fn k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_k2e574d3e__nm_init() -> Arc<String> {
return Arc::new(String::from("struct UiFieldDisplay"));
}

pub fn k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_k2e574d3e() -> Arc<String> { __nm_konst(3484664833029399987u64, "k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_k2e574d3e", k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_k2e574d3e__nm_init) }

fn k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_k7b389fb9__nm_init() -> Tstrata_types_Result_c59f2064 {
return Tstrata_types_Result_c59f2064 { v: Arc::new(__nm_Tstrata_types_Result_c59f2064::C1(Arc::new(String::from("invalid length 0, expected struct UiFieldDisplay with 2 elements")))) };
}

pub fn k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_k7b389fb9() -> Tstrata_types_Result_c59f2064 { __nm_konst(3792340654267461530u64, "k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_k7b389fb9", k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_k7b389fb9__nm_init) }

fn k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_k7ed0ddbf__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_k7ed0ddbf() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(14476305876233975234u64, "k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_k7ed0ddbf", k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_k7ed0ddbf__nm_init) }

fn k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kaaf1c858__nm_init() -> Tstd_Option_ae121e57 {
return Tstd_Option_ae121e57 { v: Arc::new(__nm_Tstd_Option_ae121e57::C0) };
}

pub fn k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kaaf1c858() -> Tstd_Option_ae121e57 { __nm_konst(12867318981651388533u64, "k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kaaf1c858", k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kaaf1c858__nm_init) }

fn k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kbb2d8a9c__nm_init() -> Tstrata_types_Result_76e994c5 {
let mut t_0: Tstd_Option_8bca4f8a;
t_0 = Tstd_Option_8bca4f8a { v: Arc::new(__nm_Tstd_Option_8bca4f8a::C0) };
return Tstrata_types_Result_76e994c5 { v: Arc::new(__nm_Tstrata_types_Result_76e994c5::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kbb2d8a9c() -> Tstrata_types_Result_76e994c5 { __nm_konst(11588495038962776287u64, "k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kbb2d8a9c", k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kbb2d8a9c__nm_init) }

fn k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kc33facaa__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kc33facaa() -> Arc<String> { __nm_konst(14561570582094930592u64, "k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kc33facaa", k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kc33facaa__nm_init) }

fn k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kca3ddfcf__nm_init() -> Tstrata_types_Result_c59f2064 {
return Tstrata_types_Result_c59f2064 { v: Arc::new(__nm_Tstrata_types_Result_c59f2064::C1(Arc::new(String::from("missing field `display`")))) };
}

pub fn k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kca3ddfcf() -> Tstrata_types_Result_c59f2064 { __nm_konst(6323707089447853884u64, "k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kca3ddfcf", k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kca3ddfcf__nm_init) }

fn k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kcc2fbb4e__nm_init() -> Arc<String> {
return Arc::new(String::from("display"));
}

pub fn k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kcc2fbb4e() -> Arc<String> { __nm_konst(6614430797391184069u64, "k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kcc2fbb4e", k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kcc2fbb4e__nm_init) }

fn k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kd1dc43dd__nm_init() -> Arc<String> {
return Arc::new(String::from("props"));
}

pub fn k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kd1dc43dd() -> Arc<String> { __nm_konst(961023246041925684u64, "k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kd1dc43dd", k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kd1dc43dd__nm_init) }

fn k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kdc5f85fb__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kdc5f85fb() -> Tstd_Option_28373926 { __nm_konst(18245774227482872800u64, "k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kdc5f85fb", k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kdc5f85fb__nm_init) }

fn k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kfde9a7c2__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kfde9a7c2() -> Arc<String> { __nm_konst(8610812541811845897u64, "k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kfde9a7c2", k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kfde9a7c2__nm_init) }

fn k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kffa9ab8b__nm_init() -> Tstd_Option_29dba8a2 {
return Tstd_Option_29dba8a2 { v: Arc::new(__nm_Tstd_Option_29dba8a2::C0) };
}

pub fn k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kffa9ab8b() -> Tstd_Option_29dba8a2 { __nm_konst(6091636490561375598u64, "k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kffa9ab8b", k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kffa9ab8b__nm_init) }

pub fn k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_db53df62 {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_c59f2064;
let mut x_15: Tstrata_types_Result_c59f2064;
let mut r_43: Tstrata_types_Result_db53df62;
let mut r_105: Tstrata_types_Result_db53df62;
x_8 = __nm_bofu((((v_7.len() as u64)) as u128));
t_9 = Big::S(0i64);
t_10 = __nm_blt(t_9, x_8.clone());
if (t_10) != 0 {
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: Tstrata_types_Json;
t_11 = Big::S(0i64);
t_12 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_11.clone(), Big::S(0i64))) | (__nm_ble(t_12, t_11.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiFieldDisplay", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc(t_13);
} else {
r_14 = k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_k7b389fb9();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c59f2064::C0(__f0) => {
let mut v_16: Tstrata_types_UiDisplayType;
let mut t_17: Big;
let mut t_18: u8;
let mut r_28: Tstrata_types_Result_76e994c5;
let mut x_29: Tstrata_types_Result_76e994c5;
let mut r_41: Tstrata_types_Result_db53df62;
v_16 = __f0;
t_17 = Big::S(1i64);
t_18 = __nm_blt(t_17, x_8.clone());
if (t_18) != 0 {
let mut t_19: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_20: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6d27ba69>>>;
let mut t_21: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>;
let mut t_22: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6d27ba69>>;
let mut t_23: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_24: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6d27ba69>;
let mut t_25: Big;
let mut t_26: Big;
let mut t_27: Tstrata_types_Json;
t_19 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_20 = k_strata_kernel_json_de_map_70f2d6a0(t_19);
t_21 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_key_str_3c875d3e(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) };
t_22 = (&*(t_20))(t_21);
t_23 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_24 = (&*(t_22))(t_23);
t_25 = Big::S(1i64);
t_26 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_25.clone(), Big::S(0i64))) | (__nm_ble(t_26, t_25.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiFieldDisplay", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_27 = {v_7}[__nm_ix(((__nm_btos(t_25)) as u64))].clone();
r_28 = k_strata_kernel_json_de_option_99ba8f26_u(t_24, t_27);
} else {
r_28 = k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kbb2d8a9c();
}
x_29 = r_28;
{ let __nm_s = x_29;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_76e994c5::C0(__f0) => {
let mut v_30: Tstd_Option_8bca4f8a;
let mut t_31: Big;
let mut t_32: u8;
let mut r_39: Tstrata_types_Result_db53df62;
v_30 = __f0;
t_31 = Big::S(2i64);
t_32 = __nm_blt(t_31, x_8.clone());
if (t_32) != 0 {
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
t_33 = k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kfde9a7c2();
t_34 = __nm_bdec(x_8);
t_35 = __nm_cat(t_33, &*{t_34});
t_36 = k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kc33facaa();
t_37 = __nm_cat(t_35, &*{t_36});
r_39 = Tstrata_types_Result_db53df62 { v: Arc::new(__nm_Tstrata_types_Result_db53df62::C1(t_37)) };
} else {
let mut t_38: Tstrata_types_UiFieldDisplay;
t_38 = Tstrata_types_UiFieldDisplay { f_0: v_16, f_1: v_30 };
r_39 = Tstrata_types_Result_db53df62 { v: Arc::new(__nm_Tstrata_types_Result_db53df62::C0(t_38)) };
}
r_41 = r_39;
}
__nm_Tstrata_types_Result_76e994c5::C1(__f0) => {
let mut v_40: Arc<String>;
v_40 = __f0;
r_41 = Tstrata_types_Result_db53df62 { v: Arc::new(__nm_Tstrata_types_Result_db53df62::C1(v_40)) };
}
_ => {
__nm_trap();
}
}
}
r_43 = r_41;
}
__nm_Tstrata_types_Result_c59f2064::C1(__f0) => {
let mut v_42: Arc<String>;
v_42 = __f0;
r_43 = Tstrata_types_Result_db53df62 { v: Arc::new(__nm_Tstrata_types_Result_db53df62::C1(v_42)) };
}
_ => {
__nm_trap();
}
}
}
r_105 = r_43;
return r_105;
}

pub fn k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_o1(mut v_44: Tstd_Map_3e2222ea) -> Tstrata_types_Result_db53df62 {
let mut t_45: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_46: Arc<String>;
let mut t_47: Tstd_Option_3ee93bd4;
let mut r_50: Tstd_Option_29dba8a2;
let mut x_51: Tstd_Option_29dba8a2;
let mut t_52: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_53: Arc<String>;
let mut t_54: Tstd_Option_3ee93bd4;
let mut r_63: Tstd_Option_ae121e57;
let mut x_64: Tstd_Option_ae121e57;
let mut x_65: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_72: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_73: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_80: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_81: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_82: Tstd_Option_28373926;
let mut t_83: Tstd_Option_28373926;
let mut t_85: u64;
let mut t_86: u64;
let mut r_104: Tstrata_types_Result_db53df62;
let mut r_105: Tstrata_types_Result_db53df62;
t_45 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_46 = k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kcc2fbb4e();
t_47 = k_std_map_get_a108ffd7_u(t_45, v_44.clone(), t_46);
{ let __nm_s = t_47;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_50 = k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kffa9ab8b();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_48: Tstrata_types_Json;
let mut t_49: Tstrata_types_Result_c59f2064;
v_48 = __f0;
t_49 = k_strata_kernel_json_de_types_UiDisplayTyp_98070ebc(v_48);
r_50 = Tstd_Option_29dba8a2 { v: Arc::new(__nm_Tstd_Option_29dba8a2::C1(t_49)) };
}
_ => {
__nm_trap();
}
}
}
x_51 = r_50;
t_52 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_53 = k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kd1dc43dd();
t_54 = k_std_map_get_a108ffd7_u(t_52, v_44, t_53);
{ let __nm_s = t_54;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_63 = k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kaaf1c858();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_55: Tstrata_types_Json;
let mut t_56: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_57: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6d27ba69>>>;
let mut t_58: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>;
let mut t_59: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6d27ba69>>;
let mut t_60: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_61: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6d27ba69>;
let mut t_62: Tstrata_types_Result_76e994c5;
v_55 = __f0;
t_56 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_57 = k_strata_kernel_json_de_map_70f2d6a0(t_56);
t_58 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_key_str_3c875d3e(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) };
t_59 = (&*(t_57))(t_58);
t_60 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_61 = (&*(t_59))(t_60);
t_62 = k_strata_kernel_json_de_option_99ba8f26_u(t_61, v_55);
r_63 = Tstd_Option_ae121e57 { v: Arc::new(__nm_Tstd_Option_ae121e57::C1(t_62)) };
}
_ => {
__nm_trap();
}
}
}
x_64 = r_63;
x_65 = k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_k7ed0ddbf();
{ let __nm_s = x_51.clone();
match &*__nm_s.v {
__nm_Tstd_Option_29dba8a2::C0 => {
r_72 = x_65;
}
__nm_Tstd_Option_29dba8a2::C1(__f0) => {
let mut v_66: Tstrata_types_Result_c59f2064;
let mut r_71: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_66 = __f0.clone();
{ let __nm_s = v_66;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c59f2064::C0(__f0) => {
r_71 = x_65;
}
__nm_Tstrata_types_Result_c59f2064::C1(__f0) => {
let mut v_68: Arc<String>;
let mut t_69: Arc<String>;
let mut t_70: Tstd_Tuple2_c93ae201;
v_68 = __f0;
t_69 = k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kcc2fbb4e();
t_70 = Tstd_Tuple2_c93ae201 { f_0: t_69, f_1: v_68 };
r_71 = { let mut __t = x_65; let __v = t_70; __nm_push("strata.kernel.json.de.types.UiFieldDisplay", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_72 = r_71;
}
_ => {
__nm_trap();
}
}
}
x_73 = r_72;
{ let __nm_s = x_64.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ae121e57::C0 => {
r_80 = x_73;
}
__nm_Tstd_Option_ae121e57::C1(__f0) => {
let mut v_74: Tstrata_types_Result_76e994c5;
let mut r_79: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_74 = __f0.clone();
{ let __nm_s = v_74;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_76e994c5::C0(__f0) => {
r_79 = x_73;
}
__nm_Tstrata_types_Result_76e994c5::C1(__f0) => {
let mut v_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Tstd_Tuple2_c93ae201;
v_76 = __f0;
t_77 = k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kd1dc43dd();
t_78 = Tstd_Tuple2_c93ae201 { f_0: t_77, f_1: v_76 };
r_79 = { let mut __t = x_73; let __v = t_78; __nm_push("strata.kernel.json.de.types.UiFieldDisplay", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_80 = r_79;
}
_ => {
__nm_trap();
}
}
}
x_81 = r_80;
t_82 = k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kdc5f85fb();
t_83 = t_82;
t_85 = 0u64;
t_86 = (x_81.len() as u64);
'l_L_87: loop {
__nm_tick("strata.kernel.json.de.types.UiFieldDisplay");
let mut t_84: Tstd_Tuple2_c93ae201;
let mut r_91: Tstd_Option_28373926;
if ((((t_85) >= (t_86)) as u8)) != 0 {
break 'l_L_87;
} else {
}
t_84 = x_81[__nm_ix(t_85)].clone();
{ let __nm_s = t_83.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_91 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_84)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_88: Tstd_Tuple2_c93ae201;
let mut t_89: u8;
let mut r_90: Tstd_Option_28373926;
v_88 = __f0.clone();
t_89 = __nm_slt(&*{t_84.f_0.clone()}, &*{v_88.f_0});
if (t_89) != 0 {
r_90 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_84)) };
} else {
r_90 = t_83;
}
r_91 = r_90;
}
_ => {
__nm_trap();
}
}
}
t_83 = r_91;
t_85 = (t_85).wrapping_add(1u64);
}
{ let __nm_s = t_83;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_93: Tstrata_types_Result_c59f2064;
let mut r_102: Tstrata_types_Result_db53df62;
{ let __nm_s = x_51;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_29dba8a2::C0 => {
r_93 = k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kca3ddfcf();
}
__nm_Tstd_Option_29dba8a2::C1(__f0) => {
let mut v_92: Tstrata_types_Result_c59f2064;
v_92 = __f0;
r_93 = v_92;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_93;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c59f2064::C0(__f0) => {
let mut v_94: Tstrata_types_UiDisplayType;
let mut r_96: Tstrata_types_Result_76e994c5;
let mut r_100: Tstrata_types_Result_db53df62;
v_94 = __f0;
{ let __nm_s = x_64;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ae121e57::C0 => {
r_96 = k_strata_kernel_json_de_types_UiFieldDispl_09fef45a_kbb2d8a9c();
}
__nm_Tstd_Option_ae121e57::C1(__f0) => {
let mut v_95: Tstrata_types_Result_76e994c5;
v_95 = __f0;
r_96 = v_95;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_96;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_76e994c5::C0(__f0) => {
let mut v_97: Tstd_Option_8bca4f8a;
let mut t_98: Tstrata_types_UiFieldDisplay;
v_97 = __f0;
t_98 = Tstrata_types_UiFieldDisplay { f_0: v_94, f_1: v_97 };
r_100 = Tstrata_types_Result_db53df62 { v: Arc::new(__nm_Tstrata_types_Result_db53df62::C0(t_98)) };
}
__nm_Tstrata_types_Result_76e994c5::C1(__f0) => {
let mut v_99: Arc<String>;
v_99 = __f0;
r_100 = Tstrata_types_Result_db53df62 { v: Arc::new(__nm_Tstrata_types_Result_db53df62::C1(v_99)) };
}
_ => {
__nm_trap();
}
}
}
r_102 = r_100;
}
__nm_Tstrata_types_Result_c59f2064::C1(__f0) => {
let mut v_101: Arc<String>;
v_101 = __f0;
r_102 = Tstrata_types_Result_db53df62 { v: Arc::new(__nm_Tstrata_types_Result_db53df62::C1(v_101)) };
}
_ => {
__nm_trap();
}
}
}
r_104 = r_102;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_103: Tstd_Tuple2_c93ae201;
v_103 = __f0;
r_104 = Tstrata_types_Result_db53df62 { v: Arc::new(__nm_Tstrata_types_Result_db53df62::C1(v_103.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_105 = r_104;
return r_105;
}

pub fn k_strata_kernel_json_de_types_UiField_f181ada9(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_65e83879 {
let mut r_219: Tstrata_types_Result_65e83879;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_219 = k_strata_kernel_json_de_types_UiField_f181ada9_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_81: Tstd_Map_3e2222ea;
v_81 = __f0.clone();
r_219 = k_strata_kernel_json_de_types_UiField_f181ada9_o1(v_81);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_UiField_f181ada9_kfbb28990();
r_219 = k_strata_kernel_json_de_invalid_57648d7e_u(a0, t_0);
}
}
}
return r_219;
}

fn k_strata_kernel_json_de_types_UiField_f181ada9_k1740093d__nm_init() -> Arc<String> {
return Arc::new(String::from("control"));
}

pub fn k_strata_kernel_json_de_types_UiField_f181ada9_k1740093d() -> Arc<String> { __nm_konst(11682027408972071981u64, "k_strata_kernel_json_de_types_UiField_f181ada9_k1740093d", k_strata_kernel_json_de_types_UiField_f181ada9_k1740093d__nm_init) }

fn k_strata_kernel_json_de_types_UiField_f181ada9_k1bb4e773__nm_init() -> Arc<String> {
return Arc::new(String::from("options"));
}

pub fn k_strata_kernel_json_de_types_UiField_f181ada9_k1bb4e773() -> Arc<String> { __nm_konst(7655871440258092915u64, "k_strata_kernel_json_de_types_UiField_f181ada9_k1bb4e773", k_strata_kernel_json_de_types_UiField_f181ada9_k1bb4e773__nm_init) }

fn k_strata_kernel_json_de_types_UiField_f181ada9_k4bb9d181__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_UiField_f181ada9_k4bb9d181() -> Tstd_Option_28373926 { __nm_konst(8102333704723629583u64, "k_strata_kernel_json_de_types_UiField_f181ada9_k4bb9d181", k_strata_kernel_json_de_types_UiField_f181ada9_k4bb9d181__nm_init) }

fn k_strata_kernel_json_de_types_UiField_f181ada9_k5d0231c6__nm_init() -> Arc<String> {
return Arc::new(String::from("input"));
}

pub fn k_strata_kernel_json_de_types_UiField_f181ada9_k5d0231c6() -> Arc<String> { __nm_konst(10445115859455035860u64, "k_strata_kernel_json_de_types_UiField_f181ada9_k5d0231c6", k_strata_kernel_json_de_types_UiField_f181ada9_k5d0231c6__nm_init) }

fn k_strata_kernel_json_de_types_UiField_f181ada9_k65671a12__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `input`")))) };
}

pub fn k_strata_kernel_json_de_types_UiField_f181ada9_k65671a12() -> Tstrata_types_Result_bf59562b { __nm_konst(17826012748918726364u64, "k_strata_kernel_json_de_types_UiField_f181ada9_k65671a12", k_strata_kernel_json_de_types_UiField_f181ada9_k65671a12__nm_init) }

fn k_strata_kernel_json_de_types_UiField_f181ada9_k784b0f89__nm_init() -> Arc<String> {
return Arc::new(String::from("trim"));
}

pub fn k_strata_kernel_json_de_types_UiField_f181ada9_k784b0f89() -> Arc<String> { __nm_konst(9288380018266181245u64, "k_strata_kernel_json_de_types_UiField_f181ada9_k784b0f89", k_strata_kernel_json_de_types_UiField_f181ada9_k784b0f89__nm_init) }

fn k_strata_kernel_json_de_types_UiField_f181ada9_k85379f0e__nm_init() -> Arc<String> {
return Arc::new(String::from("label"));
}

pub fn k_strata_kernel_json_de_types_UiField_f181ada9_k85379f0e() -> Arc<String> { __nm_konst(5360071814894085965u64, "k_strata_kernel_json_de_types_UiField_f181ada9_k85379f0e", k_strata_kernel_json_de_types_UiField_f181ada9_k85379f0e__nm_init) }

fn k_strata_kernel_json_de_types_UiField_f181ada9_k8ac32b24__nm_init() -> Tstd_Option_29db68c5 {
return Tstd_Option_29db68c5 { v: Arc::new(__nm_Tstd_Option_29db68c5::C0) };
}

pub fn k_strata_kernel_json_de_types_UiField_f181ada9_k8ac32b24() -> Tstd_Option_29db68c5 { __nm_konst(3381432767290064193u64, "k_strata_kernel_json_de_types_UiField_f181ada9_k8ac32b24", k_strata_kernel_json_de_types_UiField_f181ada9_k8ac32b24__nm_init) }

fn k_strata_kernel_json_de_types_UiField_f181ada9_k8b1b3984__nm_init() -> Arc<String> {
return Arc::new(String::from("name"));
}

pub fn k_strata_kernel_json_de_types_UiField_f181ada9_k8b1b3984() -> Arc<String> { __nm_konst(6575175935042693284u64, "k_strata_kernel_json_de_types_UiField_f181ada9_k8b1b3984", k_strata_kernel_json_de_types_UiField_f181ada9_k8b1b3984__nm_init) }

fn k_strata_kernel_json_de_types_UiField_f181ada9_k8dc4a775__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `name`")))) };
}

pub fn k_strata_kernel_json_de_types_UiField_f181ada9_k8dc4a775() -> Tstrata_types_Result_bf59562b { __nm_konst(7333790371747146129u64, "k_strata_kernel_json_de_types_UiField_f181ada9_k8dc4a775", k_strata_kernel_json_de_types_UiField_f181ada9_k8dc4a775__nm_init) }

fn k_strata_kernel_json_de_types_UiField_f181ada9_kb4d8f226__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `label`")))) };
}

pub fn k_strata_kernel_json_de_types_UiField_f181ada9_kb4d8f226() -> Tstrata_types_Result_bf59562b { __nm_konst(17219694363221983876u64, "k_strata_kernel_json_de_types_UiField_f181ada9_kb4d8f226", k_strata_kernel_json_de_types_UiField_f181ada9_kb4d8f226__nm_init) }

fn k_strata_kernel_json_de_types_UiField_f181ada9_kc1130a9d__nm_init() -> Tstd_Option_f2e77094 {
return Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C0) };
}

pub fn k_strata_kernel_json_de_types_UiField_f181ada9_kc1130a9d() -> Tstd_Option_f2e77094 { __nm_konst(7907104880830817318u64, "k_strata_kernel_json_de_types_UiField_f181ada9_kc1130a9d", k_strata_kernel_json_de_types_UiField_f181ada9_kc1130a9d__nm_init) }

fn k_strata_kernel_json_de_types_UiField_f181ada9_kc8f0e6ee__nm_init() -> Tstd_Option_08822b34 {
return Tstd_Option_08822b34 { v: Arc::new(__nm_Tstd_Option_08822b34::C0) };
}

pub fn k_strata_kernel_json_de_types_UiField_f181ada9_kc8f0e6ee() -> Tstd_Option_08822b34 { __nm_konst(1657339060968273110u64, "k_strata_kernel_json_de_types_UiField_f181ada9_kc8f0e6ee", k_strata_kernel_json_de_types_UiField_f181ada9_kc8f0e6ee__nm_init) }

fn k_strata_kernel_json_de_types_UiField_f181ada9_kd09d9ec6__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_UiField_f181ada9_kd09d9ec6() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(17087351077411489504u64, "k_strata_kernel_json_de_types_UiField_f181ada9_kd09d9ec6", k_strata_kernel_json_de_types_UiField_f181ada9_kd09d9ec6__nm_init) }

fn k_strata_kernel_json_de_types_UiField_f181ada9_kedad29d5__nm_init() -> Tstrata_types_Result_aa077a26 {
return Tstrata_types_Result_aa077a26 { v: Arc::new(__nm_Tstrata_types_Result_aa077a26::C1(Arc::new(String::from("missing field `control`")))) };
}

pub fn k_strata_kernel_json_de_types_UiField_f181ada9_kedad29d5() -> Tstrata_types_Result_aa077a26 { __nm_konst(5655523348175458905u64, "k_strata_kernel_json_de_types_UiField_f181ada9_kedad29d5", k_strata_kernel_json_de_types_UiField_f181ada9_kedad29d5__nm_init) }

fn k_strata_kernel_json_de_types_UiField_f181ada9_kf03cf98c__nm_init() -> Tstd_Option_a4a96044 {
return Tstd_Option_a4a96044 { v: Arc::new(__nm_Tstd_Option_a4a96044::C0) };
}

pub fn k_strata_kernel_json_de_types_UiField_f181ada9_kf03cf98c() -> Tstd_Option_a4a96044 { __nm_konst(634191316564805129u64, "k_strata_kernel_json_de_types_UiField_f181ada9_kf03cf98c", k_strata_kernel_json_de_types_UiField_f181ada9_kf03cf98c__nm_init) }

pub fn k_strata_kernel_json_de_types_UiField_f181ada9_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_65e83879 {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_bf59562b;
let mut x_15: Tstrata_types_Result_bf59562b;
let mut r_80: Tstrata_types_Result_65e83879;
let mut r_219: Tstrata_types_Result_65e83879;
x_8 = __nm_bofu((((v_7.len() as u64)) as u128));
t_9 = Big::S(0i64);
t_10 = __nm_blt(t_9, x_8.clone());
if (t_10) != 0 {
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: Tstrata_types_Json;
t_11 = Big::S(0i64);
t_12 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_11.clone(), Big::S(0i64))) | (__nm_ble(t_12, t_11.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiField", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_str_172dcb3a(t_13);
} else {
r_14 = k_strata_kernel_json_de_types_UiField_f181ada9_k623a8171();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_16: Arc<String>;
let mut t_17: Big;
let mut t_18: u8;
let mut r_22: Tstrata_types_Result_bf59562b;
let mut x_23: Tstrata_types_Result_bf59562b;
let mut r_78: Tstrata_types_Result_65e83879;
v_16 = __f0;
t_17 = Big::S(1i64);
t_18 = __nm_blt(t_17, x_8.clone());
if (t_18) != 0 {
let mut t_19: Big;
let mut t_20: Big;
let mut t_21: Tstrata_types_Json;
t_19 = Big::S(1i64);
t_20 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_19.clone(), Big::S(0i64))) | (__nm_ble(t_20, t_19.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiField", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_21 = v_7[__nm_ix(((__nm_btos(t_19)) as u64))].clone();
r_22 = k_strata_kernel_json_de_str_172dcb3a(t_21);
} else {
r_22 = k_strata_kernel_json_de_types_UiField_f181ada9_k0b94ee77();
}
x_23 = r_22;
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_24: Arc<String>;
let mut t_25: Big;
let mut t_26: u8;
let mut r_30: Tstrata_types_Result_bf59562b;
let mut x_31: Tstrata_types_Result_bf59562b;
let mut r_76: Tstrata_types_Result_65e83879;
v_24 = __f0;
t_25 = Big::S(2i64);
t_26 = __nm_blt(t_25, x_8.clone());
if (t_26) != 0 {
let mut t_27: Big;
let mut t_28: Big;
let mut t_29: Tstrata_types_Json;
t_27 = Big::S(2i64);
t_28 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_27.clone(), Big::S(0i64))) | (__nm_ble(t_28, t_27.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiField", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_29 = v_7[__nm_ix(((__nm_btos(t_27)) as u64))].clone();
r_30 = k_strata_kernel_json_de_str_172dcb3a(t_29);
} else {
r_30 = k_strata_kernel_json_de_types_UiField_f181ada9_kd37eb98d();
}
x_31 = r_30;
{ let __nm_s = x_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_32: Arc<String>;
let mut t_33: Big;
let mut t_34: u8;
let mut r_38: Tstrata_types_Result_aa077a26;
let mut x_39: Tstrata_types_Result_aa077a26;
let mut r_74: Tstrata_types_Result_65e83879;
v_32 = __f0;
t_33 = Big::S(3i64);
t_34 = __nm_blt(t_33, x_8.clone());
if (t_34) != 0 {
let mut t_35: Big;
let mut t_36: Big;
let mut t_37: Tstrata_types_Json;
t_35 = Big::S(3i64);
t_36 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_35.clone(), Big::S(0i64))) | (__nm_ble(t_36, t_35.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiField", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_37 = v_7[__nm_ix(((__nm_btos(t_35)) as u64))].clone();
r_38 = k_strata_kernel_json_de_types_UiControl_a058f67c(t_37);
} else {
r_38 = k_strata_kernel_json_de_types_UiField_f181ada9_kee294bb7();
}
x_39 = r_38;
{ let __nm_s = x_39;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_aa077a26::C0(__f0) => {
let mut v_40: Tstrata_types_UiControl;
let mut t_41: Big;
let mut t_42: u8;
let mut r_48: Tstrata_types_Result_afffb1c3;
let mut x_49: Tstrata_types_Result_afffb1c3;
let mut r_72: Tstrata_types_Result_65e83879;
v_40 = __f0;
t_41 = Big::S(4i64);
t_42 = __nm_blt(t_41, x_8.clone());
if (t_42) != 0 {
let mut t_43: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_d7ce486a>;
let mut t_44: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_4e23e210>;
let mut t_45: Big;
let mut t_46: Big;
let mut t_47: Tstrata_types_Json;
t_43 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_d7ce486a { k_strata_kernel_json_de_types_UiOption_0e207a3d(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_d7ce486a>) };
t_44 = k_strata_kernel_json_de_array_5beed534(t_43);
t_45 = Big::S(4i64);
t_46 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_45.clone(), Big::S(0i64))) | (__nm_ble(t_46, t_45.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiField", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_47 = v_7[__nm_ix(((__nm_btos(t_45)) as u64))].clone();
r_48 = k_strata_kernel_json_de_option_f1aafba6_u(t_44, t_47);
} else {
r_48 = k_strata_kernel_json_de_types_UiField_f181ada9_k56b7b7c7();
}
x_49 = r_48;
{ let __nm_s = x_49;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_afffb1c3::C0(__f0) => {
let mut v_50: Tstd_Option_7b468963;
let mut t_51: Big;
let mut t_52: u8;
let mut r_57: Tstrata_types_Result_ea449559;
let mut x_58: Tstrata_types_Result_ea449559;
let mut r_70: Tstrata_types_Result_65e83879;
v_50 = __f0;
t_51 = Big::S(5i64);
t_52 = __nm_blt(t_51, x_8.clone());
if (t_52) != 0 {
let mut t_53: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f41683d1>;
let mut t_54: Big;
let mut t_55: Big;
let mut t_56: Tstrata_types_Json;
t_53 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_f41683d1 { k_strata_kernel_json_de_bool_96e37f39(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f41683d1>) };
t_54 = Big::S(5i64);
t_55 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_54.clone(), Big::S(0i64))) | (__nm_ble(t_55, t_54.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiField", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_56 = {v_7}[__nm_ix(((__nm_btos(t_54)) as u64))].clone();
r_57 = k_strata_kernel_json_de_option_7fa39452_u(t_53, t_56);
} else {
r_57 = k_strata_kernel_json_de_types_UiField_f181ada9_k8938029e();
}
x_58 = r_57;
{ let __nm_s = x_58;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ea449559::C0(__f0) => {
let mut v_59: Tstd_Option_eb5e3c8e;
let mut t_60: Big;
let mut t_61: u8;
let mut r_68: Tstrata_types_Result_65e83879;
v_59 = __f0;
t_60 = Big::S(6i64);
t_61 = __nm_blt(t_60, x_8.clone());
if (t_61) != 0 {
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Arc<String>;
t_62 = k_strata_kernel_json_de_types_UiField_f181ada9_k01daef16();
t_63 = __nm_bdec(x_8);
t_64 = __nm_cat(t_62, &*{t_63});
t_65 = k_strata_kernel_json_de_types_UiField_f181ada9_kf3d2f87b();
t_66 = __nm_cat(t_64, &*{t_65});
r_68 = Tstrata_types_Result_65e83879 { v: Arc::new(__nm_Tstrata_types_Result_65e83879::C1(t_66)) };
} else {
let mut t_67: Tstrata_types_UiField;
t_67 = Tstrata_types_UiField { f_0: v_16, f_1: v_24, f_2: v_32, f_3: v_40, f_4: v_50, f_5: v_59 };
r_68 = Tstrata_types_Result_65e83879 { v: Arc::new(__nm_Tstrata_types_Result_65e83879::C0(t_67)) };
}
r_70 = r_68;
}
__nm_Tstrata_types_Result_ea449559::C1(__f0) => {
let mut v_69: Arc<String>;
v_69 = __f0;
r_70 = Tstrata_types_Result_65e83879 { v: Arc::new(__nm_Tstrata_types_Result_65e83879::C1(v_69)) };
}
_ => {
__nm_trap();
}
}
}
r_72 = r_70;
}
__nm_Tstrata_types_Result_afffb1c3::C1(__f0) => {
let mut v_71: Arc<String>;
v_71 = __f0;
r_72 = Tstrata_types_Result_65e83879 { v: Arc::new(__nm_Tstrata_types_Result_65e83879::C1(v_71)) };
}
_ => {
__nm_trap();
}
}
}
r_74 = r_72;
}
__nm_Tstrata_types_Result_aa077a26::C1(__f0) => {
let mut v_73: Arc<String>;
v_73 = __f0;
r_74 = Tstrata_types_Result_65e83879 { v: Arc::new(__nm_Tstrata_types_Result_65e83879::C1(v_73)) };
}
_ => {
__nm_trap();
}
}
}
r_76 = r_74;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_75: Arc<String>;
v_75 = __f0;
r_76 = Tstrata_types_Result_65e83879 { v: Arc::new(__nm_Tstrata_types_Result_65e83879::C1(v_75)) };
}
_ => {
__nm_trap();
}
}
}
r_78 = r_76;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_77: Arc<String>;
v_77 = __f0;
r_78 = Tstrata_types_Result_65e83879 { v: Arc::new(__nm_Tstrata_types_Result_65e83879::C1(v_77)) };
}
_ => {
__nm_trap();
}
}
}
r_80 = r_78;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_79: Arc<String>;
v_79 = __f0;
r_80 = Tstrata_types_Result_65e83879 { v: Arc::new(__nm_Tstrata_types_Result_65e83879::C1(v_79)) };
}
_ => {
__nm_trap();
}
}
}
r_219 = r_80;
return r_219;
}

pub fn k_strata_kernel_json_de_types_UiField_f181ada9_o1(mut v_81: Tstd_Map_3e2222ea) -> Tstrata_types_Result_65e83879 {
let mut t_82: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_83: Arc<String>;
let mut t_84: Tstd_Option_3ee93bd4;
let mut r_87: Tstd_Option_f2e77094;
let mut x_88: Tstd_Option_f2e77094;
let mut t_89: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_90: Arc<String>;
let mut t_91: Tstd_Option_3ee93bd4;
let mut r_94: Tstd_Option_f2e77094;
let mut x_95: Tstd_Option_f2e77094;
let mut t_96: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_97: Arc<String>;
let mut t_98: Tstd_Option_3ee93bd4;
let mut r_101: Tstd_Option_f2e77094;
let mut x_102: Tstd_Option_f2e77094;
let mut t_103: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_104: Arc<String>;
let mut t_105: Tstd_Option_3ee93bd4;
let mut r_108: Tstd_Option_a4a96044;
let mut x_109: Tstd_Option_a4a96044;
let mut t_110: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_111: Arc<String>;
let mut t_112: Tstd_Option_3ee93bd4;
let mut r_117: Tstd_Option_29db68c5;
let mut x_118: Tstd_Option_29db68c5;
let mut t_119: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_120: Arc<String>;
let mut t_121: Tstd_Option_3ee93bd4;
let mut r_125: Tstd_Option_08822b34;
let mut x_126: Tstd_Option_08822b34;
let mut x_127: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_134: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_135: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_142: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_143: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_150: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_151: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_158: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_159: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_166: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_167: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_174: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_175: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_176: Tstd_Option_28373926;
let mut t_177: Tstd_Option_28373926;
let mut t_179: u64;
let mut t_180: u64;
let mut r_218: Tstrata_types_Result_65e83879;
let mut r_219: Tstrata_types_Result_65e83879;
t_82 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_83 = k_strata_kernel_json_de_types_UiField_f181ada9_k8b1b3984();
t_84 = k_std_map_get_a108ffd7_u(t_82, v_81.clone(), t_83);
{ let __nm_s = t_84;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_87 = k_strata_kernel_json_de_types_UiField_f181ada9_kc1130a9d();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_85: Tstrata_types_Json;
let mut t_86: Tstrata_types_Result_bf59562b;
v_85 = __f0;
t_86 = k_strata_kernel_json_de_str_172dcb3a(v_85);
r_87 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_86)) };
}
_ => {
__nm_trap();
}
}
}
x_88 = r_87;
t_89 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_90 = k_strata_kernel_json_de_types_UiField_f181ada9_k5d0231c6();
t_91 = k_std_map_get_a108ffd7_u(t_89, v_81.clone(), t_90);
{ let __nm_s = t_91;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_94 = k_strata_kernel_json_de_types_UiField_f181ada9_kc1130a9d();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_92: Tstrata_types_Json;
let mut t_93: Tstrata_types_Result_bf59562b;
v_92 = __f0;
t_93 = k_strata_kernel_json_de_str_172dcb3a(v_92);
r_94 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_93)) };
}
_ => {
__nm_trap();
}
}
}
x_95 = r_94;
t_96 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_97 = k_strata_kernel_json_de_types_UiField_f181ada9_k85379f0e();
t_98 = k_std_map_get_a108ffd7_u(t_96, v_81.clone(), t_97);
{ let __nm_s = t_98;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_101 = k_strata_kernel_json_de_types_UiField_f181ada9_kc1130a9d();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_99: Tstrata_types_Json;
let mut t_100: Tstrata_types_Result_bf59562b;
v_99 = __f0;
t_100 = k_strata_kernel_json_de_str_172dcb3a(v_99);
r_101 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_100)) };
}
_ => {
__nm_trap();
}
}
}
x_102 = r_101;
t_103 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_104 = k_strata_kernel_json_de_types_UiField_f181ada9_k1740093d();
t_105 = k_std_map_get_a108ffd7_u(t_103, v_81.clone(), t_104);
{ let __nm_s = t_105;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_108 = k_strata_kernel_json_de_types_UiField_f181ada9_kf03cf98c();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_106: Tstrata_types_Json;
let mut t_107: Tstrata_types_Result_aa077a26;
v_106 = __f0;
t_107 = k_strata_kernel_json_de_types_UiControl_a058f67c(v_106);
r_108 = Tstd_Option_a4a96044 { v: Arc::new(__nm_Tstd_Option_a4a96044::C1(t_107)) };
}
_ => {
__nm_trap();
}
}
}
x_109 = r_108;
t_110 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_111 = k_strata_kernel_json_de_types_UiField_f181ada9_k1bb4e773();
t_112 = k_std_map_get_a108ffd7_u(t_110, v_81.clone(), t_111);
{ let __nm_s = t_112;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_117 = k_strata_kernel_json_de_types_UiField_f181ada9_k8ac32b24();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_113: Tstrata_types_Json;
v_113 = __f0;
r_117 = k_strata_kernel_json_de_types_UiField_f181ada9_o3(v_113);
}
_ => {
__nm_trap();
}
}
}
x_118 = r_117;
t_119 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_120 = k_strata_kernel_json_de_types_UiField_f181ada9_k784b0f89();
t_121 = k_std_map_get_a108ffd7_u(t_119, v_81, t_120);
{ let __nm_s = t_121;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_125 = k_strata_kernel_json_de_types_UiField_f181ada9_kc8f0e6ee();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_122: Tstrata_types_Json;
v_122 = __f0;
r_125 = k_strata_kernel_json_de_types_UiField_f181ada9_o4(v_122);
}
_ => {
__nm_trap();
}
}
}
x_126 = r_125;
x_127 = k_strata_kernel_json_de_types_UiField_f181ada9_kd09d9ec6();
{ let __nm_s = x_88.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_134 = x_127;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_128: Tstrata_types_Result_bf59562b;
v_128 = __f0.clone();
r_134 = k_strata_kernel_json_de_types_UiField_f181ada9_o5(v_128, x_127);
}
_ => {
__nm_trap();
}
}
}
x_135 = r_134;
{ let __nm_s = x_95.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_142 = x_135;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_136: Tstrata_types_Result_bf59562b;
v_136 = __f0.clone();
r_142 = k_strata_kernel_json_de_types_UiField_f181ada9_o6(v_136, x_135);
}
_ => {
__nm_trap();
}
}
}
x_143 = r_142;
{ let __nm_s = x_102.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_150 = x_143;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_144: Tstrata_types_Result_bf59562b;
v_144 = __f0.clone();
r_150 = k_strata_kernel_json_de_types_UiField_f181ada9_o7(v_144, x_143);
}
_ => {
__nm_trap();
}
}
}
x_151 = r_150;
{ let __nm_s = x_109.clone();
match &*__nm_s.v {
__nm_Tstd_Option_a4a96044::C0 => {
r_158 = x_151;
}
__nm_Tstd_Option_a4a96044::C1(__f0) => {
let mut v_152: Tstrata_types_Result_aa077a26;
v_152 = __f0.clone();
r_158 = k_strata_kernel_json_de_types_UiField_f181ada9_o8(v_152, x_151);
}
_ => {
__nm_trap();
}
}
}
x_159 = r_158;
{ let __nm_s = x_118.clone();
match &*__nm_s.v {
__nm_Tstd_Option_29db68c5::C0 => {
r_166 = x_159;
}
__nm_Tstd_Option_29db68c5::C1(__f0) => {
let mut v_160: Tstrata_types_Result_afffb1c3;
v_160 = __f0.clone();
r_166 = k_strata_kernel_json_de_types_UiField_f181ada9_o9(v_160, x_159);
}
_ => {
__nm_trap();
}
}
}
x_167 = r_166;
{ let __nm_s = x_126.clone();
match &*__nm_s.v {
__nm_Tstd_Option_08822b34::C0 => {
r_174 = x_167;
}
__nm_Tstd_Option_08822b34::C1(__f0) => {
let mut v_168: Tstrata_types_Result_ea449559;
v_168 = __f0.clone();
r_174 = k_strata_kernel_json_de_types_UiField_f181ada9_o10(v_168, x_167);
}
_ => {
__nm_trap();
}
}
}
x_175 = r_174;
t_176 = k_strata_kernel_json_de_types_UiField_f181ada9_k4bb9d181();
t_177 = t_176;
t_179 = 0u64;
t_180 = (x_175.len() as u64);
'l_L_181: loop {
__nm_tick("strata.kernel.json.de.types.UiField");
let mut t_178: Tstd_Tuple2_c93ae201;
let mut r_185: Tstd_Option_28373926;
if ((((t_179) >= (t_180)) as u8)) != 0 {
break 'l_L_181;
} else {
}
t_178 = x_175[__nm_ix(t_179)].clone();
{ let __nm_s = t_177.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_185 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_178)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_182: Tstd_Tuple2_c93ae201;
v_182 = __f0.clone();
r_185 = k_strata_kernel_json_de_types_UiField_f181ada9_o11(t_178, v_182, t_177);
}
_ => {
__nm_trap();
}
}
}
t_177 = r_185;
t_179 = (t_179).wrapping_add(1u64);
}
{ let __nm_s = t_177;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
r_218 = k_strata_kernel_json_de_types_UiField_f181ada9_o2(x_88, x_95, x_102, x_109, x_118, x_126);
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_217: Tstd_Tuple2_c93ae201;
v_217 = __f0;
r_218 = Tstrata_types_Result_65e83879 { v: Arc::new(__nm_Tstrata_types_Result_65e83879::C1(v_217.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_219 = r_218;
return r_219;
}

pub fn k_strata_kernel_json_de_types_UiField_f181ada9_o10(mut v_168: Tstrata_types_Result_ea449559, mut x_167: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_173: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_174: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_168;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ea449559::C0(__f0) => {
r_173 = x_167;
}
__nm_Tstrata_types_Result_ea449559::C1(__f0) => {
let mut v_170: Arc<String>;
let mut t_171: Arc<String>;
let mut t_172: Tstd_Tuple2_c93ae201;
v_170 = __f0;
t_171 = k_strata_kernel_json_de_types_UiField_f181ada9_k784b0f89();
t_172 = Tstd_Tuple2_c93ae201 { f_0: t_171, f_1: v_170 };
r_173 = { let mut __t = x_167; let __v = t_172; __nm_push("strata.kernel.json.de.types.UiField", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_174 = r_173;
return r_174;
}

pub fn k_strata_kernel_json_de_types_UiField_f181ada9_o11(mut t_178: Tstd_Tuple2_c93ae201, mut v_182: Tstd_Tuple2_c93ae201, mut t_177: Tstd_Option_28373926) -> Tstd_Option_28373926 {
let mut t_183: u8;
let mut r_184: Tstd_Option_28373926;
let mut r_185: Tstd_Option_28373926;
t_183 = __nm_slt(&*{t_178.f_0.clone()}, &*{v_182.f_0});
if (t_183) != 0 {
r_184 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_178)) };
} else {
r_184 = t_177;
}
r_185 = r_184;
return r_185;
}

pub fn k_strata_kernel_json_de_types_UiField_f181ada9_o2(mut x_88: Tstd_Option_f2e77094, mut x_95: Tstd_Option_f2e77094, mut x_102: Tstd_Option_f2e77094, mut x_109: Tstd_Option_a4a96044, mut x_118: Tstd_Option_29db68c5, mut x_126: Tstd_Option_08822b34) -> Tstrata_types_Result_65e83879 {
let mut r_187: Tstrata_types_Result_bf59562b;
let mut r_216: Tstrata_types_Result_65e83879;
let mut r_218: Tstrata_types_Result_65e83879;
{ let __nm_s = x_88;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_187 = k_strata_kernel_json_de_types_UiField_f181ada9_k8dc4a775();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_186: Tstrata_types_Result_bf59562b;
v_186 = __f0;
r_187 = v_186;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_187;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_188: Arc<String>;
let mut r_190: Tstrata_types_Result_bf59562b;
let mut r_214: Tstrata_types_Result_65e83879;
v_188 = __f0;
{ let __nm_s = x_95;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_190 = k_strata_kernel_json_de_types_UiField_f181ada9_k65671a12();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_189: Tstrata_types_Result_bf59562b;
v_189 = __f0;
r_190 = v_189;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_190;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_191: Arc<String>;
let mut r_193: Tstrata_types_Result_bf59562b;
let mut r_212: Tstrata_types_Result_65e83879;
v_191 = __f0;
{ let __nm_s = x_102;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_193 = k_strata_kernel_json_de_types_UiField_f181ada9_kb4d8f226();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_192: Tstrata_types_Result_bf59562b;
v_192 = __f0;
r_193 = v_192;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_193;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_194: Arc<String>;
let mut r_196: Tstrata_types_Result_aa077a26;
let mut r_210: Tstrata_types_Result_65e83879;
v_194 = __f0;
{ let __nm_s = x_109;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a4a96044::C0 => {
r_196 = k_strata_kernel_json_de_types_UiField_f181ada9_kedad29d5();
}
__nm_Tstd_Option_a4a96044::C1(__f0) => {
let mut v_195: Tstrata_types_Result_aa077a26;
v_195 = __f0;
r_196 = v_195;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_196;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_aa077a26::C0(__f0) => {
let mut v_197: Tstrata_types_UiControl;
let mut r_199: Tstrata_types_Result_afffb1c3;
let mut r_208: Tstrata_types_Result_65e83879;
v_197 = __f0;
{ let __nm_s = x_118;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_29db68c5::C0 => {
r_199 = k_strata_kernel_json_de_types_UiField_f181ada9_k56b7b7c7();
}
__nm_Tstd_Option_29db68c5::C1(__f0) => {
let mut v_198: Tstrata_types_Result_afffb1c3;
v_198 = __f0;
r_199 = v_198;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_199;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_afffb1c3::C0(__f0) => {
let mut v_200: Tstd_Option_7b468963;
let mut r_202: Tstrata_types_Result_ea449559;
let mut r_206: Tstrata_types_Result_65e83879;
v_200 = __f0;
{ let __nm_s = x_126;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_08822b34::C0 => {
r_202 = k_strata_kernel_json_de_types_UiField_f181ada9_k8938029e();
}
__nm_Tstd_Option_08822b34::C1(__f0) => {
let mut v_201: Tstrata_types_Result_ea449559;
v_201 = __f0;
r_202 = v_201;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_202;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ea449559::C0(__f0) => {
let mut v_203: Tstd_Option_eb5e3c8e;
let mut t_204: Tstrata_types_UiField;
v_203 = __f0;
t_204 = Tstrata_types_UiField { f_0: v_188, f_1: v_191, f_2: v_194, f_3: v_197, f_4: v_200, f_5: v_203 };
r_206 = Tstrata_types_Result_65e83879 { v: Arc::new(__nm_Tstrata_types_Result_65e83879::C0(t_204)) };
}
__nm_Tstrata_types_Result_ea449559::C1(__f0) => {
let mut v_205: Arc<String>;
v_205 = __f0;
r_206 = Tstrata_types_Result_65e83879 { v: Arc::new(__nm_Tstrata_types_Result_65e83879::C1(v_205)) };
}
_ => {
__nm_trap();
}
}
}
r_208 = r_206;
}
__nm_Tstrata_types_Result_afffb1c3::C1(__f0) => {
let mut v_207: Arc<String>;
v_207 = __f0;
r_208 = Tstrata_types_Result_65e83879 { v: Arc::new(__nm_Tstrata_types_Result_65e83879::C1(v_207)) };
}
_ => {
__nm_trap();
}
}
}
r_210 = r_208;
}
__nm_Tstrata_types_Result_aa077a26::C1(__f0) => {
let mut v_209: Arc<String>;
v_209 = __f0;
r_210 = Tstrata_types_Result_65e83879 { v: Arc::new(__nm_Tstrata_types_Result_65e83879::C1(v_209)) };
}
_ => {
__nm_trap();
}
}
}
r_212 = r_210;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_211: Arc<String>;
v_211 = __f0;
r_212 = Tstrata_types_Result_65e83879 { v: Arc::new(__nm_Tstrata_types_Result_65e83879::C1(v_211)) };
}
_ => {
__nm_trap();
}
}
}
r_214 = r_212;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_213: Arc<String>;
v_213 = __f0;
r_214 = Tstrata_types_Result_65e83879 { v: Arc::new(__nm_Tstrata_types_Result_65e83879::C1(v_213)) };
}
_ => {
__nm_trap();
}
}
}
r_216 = r_214;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_215: Arc<String>;
v_215 = __f0;
r_216 = Tstrata_types_Result_65e83879 { v: Arc::new(__nm_Tstrata_types_Result_65e83879::C1(v_215)) };
}
_ => {
__nm_trap();
}
}
}
r_218 = r_216;
return r_218;
}

pub fn k_strata_kernel_json_de_types_UiField_f181ada9_o3(mut v_113: Tstrata_types_Json) -> Tstd_Option_29db68c5 {
let mut t_114: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_d7ce486a>;
let mut t_115: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_4e23e210>;
let mut t_116: Tstrata_types_Result_afffb1c3;
let mut r_117: Tstd_Option_29db68c5;
t_114 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_d7ce486a { k_strata_kernel_json_de_types_UiOption_0e207a3d(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_d7ce486a>) };
t_115 = k_strata_kernel_json_de_array_5beed534(t_114);
t_116 = k_strata_kernel_json_de_option_f1aafba6_u(t_115, v_113);
r_117 = Tstd_Option_29db68c5 { v: Arc::new(__nm_Tstd_Option_29db68c5::C1(t_116)) };
return r_117;
}

pub fn k_strata_kernel_json_de_types_UiField_f181ada9_o4(mut v_122: Tstrata_types_Json) -> Tstd_Option_08822b34 {
let mut t_123: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f41683d1>;
let mut t_124: Tstrata_types_Result_ea449559;
let mut r_125: Tstd_Option_08822b34;
t_123 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_f41683d1 { k_strata_kernel_json_de_bool_96e37f39(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f41683d1>) };
t_124 = k_strata_kernel_json_de_option_7fa39452_u(t_123, v_122);
r_125 = Tstd_Option_08822b34 { v: Arc::new(__nm_Tstd_Option_08822b34::C1(t_124)) };
return r_125;
}

pub fn k_strata_kernel_json_de_types_UiField_f181ada9_o5(mut v_128: Tstrata_types_Result_bf59562b, mut x_127: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_133: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_134: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_128;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_133 = x_127;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_130: Arc<String>;
let mut t_131: Arc<String>;
let mut t_132: Tstd_Tuple2_c93ae201;
v_130 = __f0;
t_131 = k_strata_kernel_json_de_types_UiField_f181ada9_k8b1b3984();
t_132 = Tstd_Tuple2_c93ae201 { f_0: t_131, f_1: v_130 };
r_133 = { let mut __t = x_127; let __v = t_132; __nm_push("strata.kernel.json.de.types.UiField", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_134 = r_133;
return r_134;
}

pub fn k_strata_kernel_json_de_types_UiField_f181ada9_o6(mut v_136: Tstrata_types_Result_bf59562b, mut x_135: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_141: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_142: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_136;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_141 = x_135;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_138: Arc<String>;
let mut t_139: Arc<String>;
let mut t_140: Tstd_Tuple2_c93ae201;
v_138 = __f0;
t_139 = k_strata_kernel_json_de_types_UiField_f181ada9_k5d0231c6();
t_140 = Tstd_Tuple2_c93ae201 { f_0: t_139, f_1: v_138 };
r_141 = { let mut __t = x_135; let __v = t_140; __nm_push("strata.kernel.json.de.types.UiField", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_142 = r_141;
return r_142;
}

pub fn k_strata_kernel_json_de_types_UiField_f181ada9_o7(mut v_144: Tstrata_types_Result_bf59562b, mut x_143: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_149: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_150: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_144;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_149 = x_143;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_146: Arc<String>;
let mut t_147: Arc<String>;
let mut t_148: Tstd_Tuple2_c93ae201;
v_146 = __f0;
t_147 = k_strata_kernel_json_de_types_UiField_f181ada9_k85379f0e();
t_148 = Tstd_Tuple2_c93ae201 { f_0: t_147, f_1: v_146 };
r_149 = { let mut __t = x_143; let __v = t_148; __nm_push("strata.kernel.json.de.types.UiField", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_150 = r_149;
return r_150;
}

pub fn k_strata_kernel_json_de_types_UiField_f181ada9_o8(mut v_152: Tstrata_types_Result_aa077a26, mut x_151: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_157: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_158: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_152;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_aa077a26::C0(__f0) => {
r_157 = x_151;
}
__nm_Tstrata_types_Result_aa077a26::C1(__f0) => {
let mut v_154: Arc<String>;
let mut t_155: Arc<String>;
let mut t_156: Tstd_Tuple2_c93ae201;
v_154 = __f0;
t_155 = k_strata_kernel_json_de_types_UiField_f181ada9_k1740093d();
t_156 = Tstd_Tuple2_c93ae201 { f_0: t_155, f_1: v_154 };
r_157 = { let mut __t = x_151; let __v = t_156; __nm_push("strata.kernel.json.de.types.UiField", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_158 = r_157;
return r_158;
}

pub fn k_strata_kernel_json_de_types_UiField_f181ada9_o9(mut v_160: Tstrata_types_Result_afffb1c3, mut x_159: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_165: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_166: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_160;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_afffb1c3::C0(__f0) => {
r_165 = x_159;
}
__nm_Tstrata_types_Result_afffb1c3::C1(__f0) => {
let mut v_162: Arc<String>;
let mut t_163: Arc<String>;
let mut t_164: Tstd_Tuple2_c93ae201;
v_162 = __f0;
t_163 = k_strata_kernel_json_de_types_UiField_f181ada9_k1bb4e773();
t_164 = Tstd_Tuple2_c93ae201 { f_0: t_163, f_1: v_162 };
r_165 = { let mut __t = x_159; let __v = t_164; __nm_push("strata.kernel.json.de.types.UiField", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_166 = r_165;
return r_166;
}

pub fn k_strata_kernel_json_de_types_UiForm_1a23d899(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_3b74fde0 {
let mut r_257: Tstrata_types_Result_3b74fde0;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_257 = k_strata_kernel_json_de_types_UiForm_1a23d899_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_95: Tstd_Map_3e2222ea;
v_95 = __f0.clone();
r_257 = k_strata_kernel_json_de_types_UiForm_1a23d899_o2(v_95);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_UiForm_1a23d899_k71c61848();
r_257 = k_strata_kernel_json_de_invalid_1865e9c5_u(a0, t_0);
}
}
}
return r_257;
}

fn k_strata_kernel_json_de_types_UiForm_1a23d899_k0869e0ab__nm_init() -> Tstd_Option_ae121e57 {
return Tstd_Option_ae121e57 { v: Arc::new(__nm_Tstd_Option_ae121e57::C0) };
}

pub fn k_strata_kernel_json_de_types_UiForm_1a23d899_k0869e0ab() -> Tstd_Option_ae121e57 { __nm_konst(7036418688304052720u64, "k_strata_kernel_json_de_types_UiForm_1a23d899_k0869e0ab", k_strata_kernel_json_de_types_UiForm_1a23d899_k0869e0ab__nm_init) }

fn k_strata_kernel_json_de_types_UiForm_1a23d899_k0af7cffa__nm_init() -> Tstd_Option_f2e77094 {
return Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C0) };
}

pub fn k_strata_kernel_json_de_types_UiForm_1a23d899_k0af7cffa() -> Tstd_Option_f2e77094 { __nm_konst(11690149567463962326u64, "k_strata_kernel_json_de_types_UiForm_1a23d899_k0af7cffa", k_strata_kernel_json_de_types_UiForm_1a23d899_k0af7cffa__nm_init) }

fn k_strata_kernel_json_de_types_UiForm_1a23d899_k0b6e56f6__nm_init() -> Arc<String> {
return Arc::new(String::from("screen"));
}

pub fn k_strata_kernel_json_de_types_UiForm_1a23d899_k0b6e56f6() -> Arc<String> { __nm_konst(10695797770051044333u64, "k_strata_kernel_json_de_types_UiForm_1a23d899_k0b6e56f6", k_strata_kernel_json_de_types_UiForm_1a23d899_k0b6e56f6__nm_init) }

fn k_strata_kernel_json_de_types_UiForm_1a23d899_k14d630b5__nm_init() -> Tstd_Option_dc857174 {
return Tstd_Option_dc857174 { v: Arc::new(__nm_Tstd_Option_dc857174::C0) };
}

pub fn k_strata_kernel_json_de_types_UiForm_1a23d899_k14d630b5() -> Tstd_Option_dc857174 { __nm_konst(7392011220233464915u64, "k_strata_kernel_json_de_types_UiForm_1a23d899_k14d630b5", k_strata_kernel_json_de_types_UiForm_1a23d899_k14d630b5__nm_init) }

fn k_strata_kernel_json_de_types_UiForm_1a23d899_k331e0db4__nm_init() -> Tstrata_types_Result_142da949 {
return Tstrata_types_Result_142da949 { v: Arc::new(__nm_Tstrata_types_Result_142da949::C1(Arc::new(String::from("missing field `on_error`")))) };
}

pub fn k_strata_kernel_json_de_types_UiForm_1a23d899_k331e0db4() -> Tstrata_types_Result_142da949 { __nm_konst(5916081347223011558u64, "k_strata_kernel_json_de_types_UiForm_1a23d899_k331e0db4", k_strata_kernel_json_de_types_UiForm_1a23d899_k331e0db4__nm_init) }

fn k_strata_kernel_json_de_types_UiForm_1a23d899_k467a048c__nm_init() -> Tstrata_types_Result_f42fbd00 {
return Tstrata_types_Result_f42fbd00 { v: Arc::new(__nm_Tstrata_types_Result_f42fbd00::C1(Arc::new(String::from("missing field `operation`")))) };
}

pub fn k_strata_kernel_json_de_types_UiForm_1a23d899_k467a048c() -> Tstrata_types_Result_f42fbd00 { __nm_konst(14264138080223892139u64, "k_strata_kernel_json_de_types_UiForm_1a23d899_k467a048c", k_strata_kernel_json_de_types_UiForm_1a23d899_k467a048c__nm_init) }

fn k_strata_kernel_json_de_types_UiForm_1a23d899_k48c6fb90__nm_init() -> Arc<String> {
return Arc::new(String::from("submit_label"));
}

pub fn k_strata_kernel_json_de_types_UiForm_1a23d899_k48c6fb90() -> Arc<String> { __nm_konst(1844380301185276929u64, "k_strata_kernel_json_de_types_UiForm_1a23d899_k48c6fb90", k_strata_kernel_json_de_types_UiForm_1a23d899_k48c6fb90__nm_init) }

fn k_strata_kernel_json_de_types_UiForm_1a23d899_k5ce9f37b__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_UiForm_1a23d899_k5ce9f37b() -> Tstd_Option_28373926 { __nm_konst(14237821607939553041u64, "k_strata_kernel_json_de_types_UiForm_1a23d899_k5ce9f37b", k_strata_kernel_json_de_types_UiForm_1a23d899_k5ce9f37b__nm_init) }

fn k_strata_kernel_json_de_types_UiForm_1a23d899_k649061fe__nm_init() -> Tstrata_types_Result_15a1e09a {
return Tstrata_types_Result_15a1e09a { v: Arc::new(__nm_Tstrata_types_Result_15a1e09a::C1(Arc::new(String::from("missing field `fields`")))) };
}

pub fn k_strata_kernel_json_de_types_UiForm_1a23d899_k649061fe() -> Tstrata_types_Result_15a1e09a { __nm_konst(9060864358439291347u64, "k_strata_kernel_json_de_types_UiForm_1a23d899_k649061fe", k_strata_kernel_json_de_types_UiForm_1a23d899_k649061fe__nm_init) }

fn k_strata_kernel_json_de_types_UiForm_1a23d899_k6cc3514f__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_UiForm_1a23d899_k6cc3514f() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(6739917913396149902u64, "k_strata_kernel_json_de_types_UiForm_1a23d899_k6cc3514f", k_strata_kernel_json_de_types_UiForm_1a23d899_k6cc3514f__nm_init) }

fn k_strata_kernel_json_de_types_UiForm_1a23d899_k76fd770e__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `screen`")))) };
}

pub fn k_strata_kernel_json_de_types_UiForm_1a23d899_k76fd770e() -> Tstrata_types_Result_bf59562b { __nm_konst(9967701730443963641u64, "k_strata_kernel_json_de_types_UiForm_1a23d899_k76fd770e", k_strata_kernel_json_de_types_UiForm_1a23d899_k76fd770e__nm_init) }

fn k_strata_kernel_json_de_types_UiForm_1a23d899_k7ce147b1__nm_init() -> Tstd_Option_7644f3f6 {
return Tstd_Option_7644f3f6 { v: Arc::new(__nm_Tstd_Option_7644f3f6::C0) };
}

pub fn k_strata_kernel_json_de_types_UiForm_1a23d899_k7ce147b1() -> Tstd_Option_7644f3f6 { __nm_konst(3392548296114653044u64, "k_strata_kernel_json_de_types_UiForm_1a23d899_k7ce147b1", k_strata_kernel_json_de_types_UiForm_1a23d899_k7ce147b1__nm_init) }

fn k_strata_kernel_json_de_types_UiForm_1a23d899_k802f555d__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `submit_label`")))) };
}

pub fn k_strata_kernel_json_de_types_UiForm_1a23d899_k802f555d() -> Tstrata_types_Result_bf59562b { __nm_konst(4681160289868950754u64, "k_strata_kernel_json_de_types_UiForm_1a23d899_k802f555d", k_strata_kernel_json_de_types_UiForm_1a23d899_k802f555d__nm_init) }

fn k_strata_kernel_json_de_types_UiForm_1a23d899_k84110372__nm_init() -> Arc<String> {
return Arc::new(String::from("operation"));
}

pub fn k_strata_kernel_json_de_types_UiForm_1a23d899_k84110372() -> Arc<String> { __nm_konst(14426910090022196044u64, "k_strata_kernel_json_de_types_UiForm_1a23d899_k84110372", k_strata_kernel_json_de_types_UiForm_1a23d899_k84110372__nm_init) }

fn k_strata_kernel_json_de_types_UiForm_1a23d899_k8a3e84e0__nm_init() -> Arc<String> {
return Arc::new(String::from("fields"));
}

pub fn k_strata_kernel_json_de_types_UiForm_1a23d899_k8a3e84e0() -> Arc<String> { __nm_konst(2127655918304599682u64, "k_strata_kernel_json_de_types_UiForm_1a23d899_k8a3e84e0", k_strata_kernel_json_de_types_UiForm_1a23d899_k8a3e84e0__nm_init) }

fn k_strata_kernel_json_de_types_UiForm_1a23d899_k9c1b0332__nm_init() -> Arc<String> {
return Arc::new(String::from("on_error"));
}

pub fn k_strata_kernel_json_de_types_UiForm_1a23d899_k9c1b0332() -> Arc<String> { __nm_konst(17680979316218971928u64, "k_strata_kernel_json_de_types_UiForm_1a23d899_k9c1b0332", k_strata_kernel_json_de_types_UiForm_1a23d899_k9c1b0332__nm_init) }

fn k_strata_kernel_json_de_types_UiForm_1a23d899_k9d86780e__nm_init() -> Arc<String> {
return Arc::new(String::from("on_success"));
}

pub fn k_strata_kernel_json_de_types_UiForm_1a23d899_k9d86780e() -> Arc<String> { __nm_konst(258920550686887337u64, "k_strata_kernel_json_de_types_UiForm_1a23d899_k9d86780e", k_strata_kernel_json_de_types_UiForm_1a23d899_k9d86780e__nm_init) }

fn k_strata_kernel_json_de_types_UiForm_1a23d899_ka60ef410__nm_init() -> Tstd_Option_7bb69dc1 {
return Tstd_Option_7bb69dc1 { v: Arc::new(__nm_Tstd_Option_7bb69dc1::C0) };
}

pub fn k_strata_kernel_json_de_types_UiForm_1a23d899_ka60ef410() -> Tstd_Option_7bb69dc1 { __nm_konst(10204811650375508214u64, "k_strata_kernel_json_de_types_UiForm_1a23d899_ka60ef410", k_strata_kernel_json_de_types_UiForm_1a23d899_ka60ef410__nm_init) }

fn k_strata_kernel_json_de_types_UiForm_1a23d899_kb4a11df5__nm_init() -> Tstrata_types_Result_edda9cb5 {
return Tstrata_types_Result_edda9cb5 { v: Arc::new(__nm_Tstrata_types_Result_edda9cb5::C1(Arc::new(String::from("missing field `on_success`")))) };
}

pub fn k_strata_kernel_json_de_types_UiForm_1a23d899_kb4a11df5() -> Tstrata_types_Result_edda9cb5 { __nm_konst(14581003722461724006u64, "k_strata_kernel_json_de_types_UiForm_1a23d899_kb4a11df5", k_strata_kernel_json_de_types_UiForm_1a23d899_kb4a11df5__nm_init) }

fn k_strata_kernel_json_de_types_UiForm_1a23d899_kd571cf5d__nm_init() -> Arc<String> {
return Arc::new(String::from("prefill"));
}

pub fn k_strata_kernel_json_de_types_UiForm_1a23d899_kd571cf5d() -> Arc<String> { __nm_konst(3194113628600593180u64, "k_strata_kernel_json_de_types_UiForm_1a23d899_kd571cf5d", k_strata_kernel_json_de_types_UiForm_1a23d899_kd571cf5d__nm_init) }

fn k_strata_kernel_json_de_types_UiForm_1a23d899_ke8ae814c__nm_init() -> Tstd_Option_46b7afa2 {
return Tstd_Option_46b7afa2 { v: Arc::new(__nm_Tstd_Option_46b7afa2::C0) };
}

pub fn k_strata_kernel_json_de_types_UiForm_1a23d899_ke8ae814c() -> Tstd_Option_46b7afa2 { __nm_konst(14710265135226007156u64, "k_strata_kernel_json_de_types_UiForm_1a23d899_ke8ae814c", k_strata_kernel_json_de_types_UiForm_1a23d899_ke8ae814c__nm_init) }

pub fn k_strata_kernel_json_de_types_UiForm_1a23d899_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_3b74fde0 {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_bf59562b;
let mut x_15: Tstrata_types_Result_bf59562b;
let mut r_94: Tstrata_types_Result_3b74fde0;
let mut r_257: Tstrata_types_Result_3b74fde0;
x_8 = __nm_bofu((((v_7.len() as u64)) as u128));
t_9 = Big::S(0i64);
t_10 = __nm_blt(t_9, x_8.clone());
if (t_10) != 0 {
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: Tstrata_types_Json;
t_11 = Big::S(0i64);
t_12 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_11.clone(), Big::S(0i64))) | (__nm_ble(t_12, t_11.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiForm", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_str_172dcb3a(t_13);
} else {
r_14 = k_strata_kernel_json_de_types_UiForm_1a23d899_k6a1ee298();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_16: Arc<String>;
v_16 = __f0;
r_94 = k_strata_kernel_json_de_types_UiForm_1a23d899_o1(x_8, v_7, v_16);
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_93: Arc<String>;
v_93 = __f0;
r_94 = Tstrata_types_Result_3b74fde0 { v: Arc::new(__nm_Tstrata_types_Result_3b74fde0::C1(v_93)) };
}
_ => {
__nm_trap();
}
}
}
r_257 = r_94;
return r_257;
}

pub fn k_strata_kernel_json_de_types_UiForm_1a23d899_o1(mut x_8: Big, mut v_7: Arc<Vec<Tstrata_types_Json>>, mut v_16: Arc<String>) -> Tstrata_types_Result_3b74fde0 {
let mut t_17: Big;
let mut t_18: u8;
let mut r_22: Tstrata_types_Result_f42fbd00;
let mut x_23: Tstrata_types_Result_f42fbd00;
let mut r_92: Tstrata_types_Result_3b74fde0;
let mut r_94: Tstrata_types_Result_3b74fde0;
t_17 = Big::S(1i64);
t_18 = __nm_blt(t_17, x_8.clone());
if (t_18) != 0 {
let mut t_19: Big;
let mut t_20: Big;
let mut t_21: Tstrata_types_Json;
t_19 = Big::S(1i64);
t_20 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_19.clone(), Big::S(0i64))) | (__nm_ble(t_20, t_19.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiForm", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_21 = v_7[__nm_ix(((__nm_btos(t_19)) as u64))].clone();
r_22 = k_strata_kernel_json_de_types_TenantOperat_fb5a9eaa(t_21);
} else {
r_22 = k_strata_kernel_json_de_types_UiForm_1a23d899_k464c30e7();
}
x_23 = r_22;
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f42fbd00::C0(__f0) => {
let mut v_24: Tstrata_types_TenantOperationId;
let mut t_25: Big;
let mut t_26: u8;
let mut r_31: Tstrata_types_Result_15a1e09a;
let mut x_32: Tstrata_types_Result_15a1e09a;
let mut r_90: Tstrata_types_Result_3b74fde0;
v_24 = __f0;
t_25 = Big::S(2i64);
t_26 = __nm_blt(t_25, x_8.clone());
if (t_26) != 0 {
let mut t_27: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_65e83879>;
let mut t_28: Big;
let mut t_29: Big;
let mut t_30: Tstrata_types_Json;
t_27 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_65e83879 { k_strata_kernel_json_de_types_UiField_f181ada9(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_65e83879>) };
t_28 = Big::S(2i64);
t_29 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_28.clone(), Big::S(0i64))) | (__nm_ble(t_29, t_28.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiForm", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_30 = v_7[__nm_ix(((__nm_btos(t_28)) as u64))].clone();
r_31 = k_strata_kernel_json_de_array_56d7cff3_u(t_27, t_30);
} else {
r_31 = k_strata_kernel_json_de_types_UiForm_1a23d899_k15c468b0();
}
x_32 = r_31;
{ let __nm_s = x_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_15a1e09a::C0(__f0) => {
let mut v_33: Arc<Vec<Tstrata_types_UiField>>;
let mut t_34: Big;
let mut t_35: u8;
let mut r_39: Tstrata_types_Result_bf59562b;
let mut x_40: Tstrata_types_Result_bf59562b;
let mut r_88: Tstrata_types_Result_3b74fde0;
v_33 = __f0;
t_34 = Big::S(3i64);
t_35 = __nm_blt(t_34, x_8.clone());
if (t_35) != 0 {
let mut t_36: Big;
let mut t_37: Big;
let mut t_38: Tstrata_types_Json;
t_36 = Big::S(3i64);
t_37 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_36.clone(), Big::S(0i64))) | (__nm_ble(t_37, t_36.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiForm", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_38 = v_7[__nm_ix(((__nm_btos(t_36)) as u64))].clone();
r_39 = k_strata_kernel_json_de_str_172dcb3a(t_38);
} else {
r_39 = k_strata_kernel_json_de_types_UiForm_1a23d899_k304fa8db();
}
x_40 = r_39;
{ let __nm_s = x_40;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_41: Arc<String>;
let mut t_42: Big;
let mut t_43: u8;
let mut r_47: Tstrata_types_Result_edda9cb5;
let mut x_48: Tstrata_types_Result_edda9cb5;
let mut r_86: Tstrata_types_Result_3b74fde0;
v_41 = __f0;
t_42 = Big::S(4i64);
t_43 = __nm_blt(t_42, x_8.clone());
if (t_43) != 0 {
let mut t_44: Big;
let mut t_45: Big;
let mut t_46: Tstrata_types_Json;
t_44 = Big::S(4i64);
t_45 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_44.clone(), Big::S(0i64))) | (__nm_ble(t_45, t_44.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiForm", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_46 = v_7[__nm_ix(((__nm_btos(t_44)) as u64))].clone();
r_47 = k_strata_kernel_json_de_types_UiOutcome_a2487f97(t_46);
} else {
r_47 = k_strata_kernel_json_de_types_UiForm_1a23d899_keceba859();
}
x_48 = r_47;
{ let __nm_s = x_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_edda9cb5::C0(__f0) => {
let mut v_49: Tstrata_types_UiOutcome;
let mut t_50: Big;
let mut t_51: u8;
let mut r_55: Tstrata_types_Result_142da949;
let mut x_56: Tstrata_types_Result_142da949;
let mut r_84: Tstrata_types_Result_3b74fde0;
v_49 = __f0;
t_50 = Big::S(5i64);
t_51 = __nm_blt(t_50, x_8.clone());
if (t_51) != 0 {
let mut t_52: Big;
let mut t_53: Big;
let mut t_54: Tstrata_types_Json;
t_52 = Big::S(5i64);
t_53 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_52.clone(), Big::S(0i64))) | (__nm_ble(t_53, t_52.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiForm", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_54 = v_7[__nm_ix(((__nm_btos(t_52)) as u64))].clone();
r_55 = k_strata_kernel_json_de_types_UiErrorDispl_e59634f0(t_54);
} else {
r_55 = k_strata_kernel_json_de_types_UiForm_1a23d899_k03030a58();
}
x_56 = r_55;
{ let __nm_s = x_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_142da949::C0(__f0) => {
let mut v_57: Tstrata_types_UiErrorDisplay;
let mut t_58: Big;
let mut t_59: u8;
let mut r_69: Tstrata_types_Result_76e994c5;
let mut x_70: Tstrata_types_Result_76e994c5;
let mut r_82: Tstrata_types_Result_3b74fde0;
v_57 = __f0;
t_58 = Big::S(6i64);
t_59 = __nm_blt(t_58, x_8.clone());
if (t_59) != 0 {
let mut t_60: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_61: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6d27ba69>>>;
let mut t_62: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>;
let mut t_63: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6d27ba69>>;
let mut t_64: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_65: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6d27ba69>;
let mut t_66: Big;
let mut t_67: Big;
let mut t_68: Tstrata_types_Json;
t_60 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_61 = k_strata_kernel_json_de_map_70f2d6a0(t_60);
t_62 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_key_str_3c875d3e(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) };
t_63 = (&*(t_61))(t_62);
t_64 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_65 = (&*(t_63))(t_64);
t_66 = Big::S(6i64);
t_67 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_66.clone(), Big::S(0i64))) | (__nm_ble(t_67, t_66.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiForm", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_68 = {v_7}[__nm_ix(((__nm_btos(t_66)) as u64))].clone();
r_69 = k_strata_kernel_json_de_option_99ba8f26_u(t_65, t_68);
} else {
r_69 = k_strata_kernel_json_de_types_UiForm_1a23d899_k2c44b936();
}
x_70 = r_69;
{ let __nm_s = x_70;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_76e994c5::C0(__f0) => {
let mut v_71: Tstd_Option_8bca4f8a;
let mut t_72: Big;
let mut t_73: u8;
let mut r_80: Tstrata_types_Result_3b74fde0;
v_71 = __f0;
t_72 = Big::S(7i64);
t_73 = __nm_blt(t_72, x_8.clone());
if (t_73) != 0 {
let mut t_74: Arc<String>;
let mut t_75: Arc<String>;
let mut t_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
t_74 = k_strata_kernel_json_de_types_UiForm_1a23d899_k2ca6d81e();
t_75 = __nm_bdec(x_8);
t_76 = __nm_cat(t_74, &*{t_75});
t_77 = k_strata_kernel_json_de_types_UiForm_1a23d899_k76489a4c();
t_78 = __nm_cat(t_76, &*{t_77});
r_80 = Tstrata_types_Result_3b74fde0 { v: Arc::new(__nm_Tstrata_types_Result_3b74fde0::C1(t_78)) };
} else {
let mut t_79: Tstrata_types_UiForm;
t_79 = Tstrata_types_UiForm { f_0: v_16, f_1: v_24, f_2: v_33, f_3: v_41, f_4: v_49, f_5: v_57, f_6: v_71 };
r_80 = Tstrata_types_Result_3b74fde0 { v: Arc::new(__nm_Tstrata_types_Result_3b74fde0::C0(t_79)) };
}
r_82 = r_80;
}
__nm_Tstrata_types_Result_76e994c5::C1(__f0) => {
let mut v_81: Arc<String>;
v_81 = __f0;
r_82 = Tstrata_types_Result_3b74fde0 { v: Arc::new(__nm_Tstrata_types_Result_3b74fde0::C1(v_81)) };
}
_ => {
__nm_trap();
}
}
}
r_84 = r_82;
}
__nm_Tstrata_types_Result_142da949::C1(__f0) => {
let mut v_83: Arc<String>;
v_83 = __f0;
r_84 = Tstrata_types_Result_3b74fde0 { v: Arc::new(__nm_Tstrata_types_Result_3b74fde0::C1(v_83)) };
}
_ => {
__nm_trap();
}
}
}
r_86 = r_84;
}
__nm_Tstrata_types_Result_edda9cb5::C1(__f0) => {
let mut v_85: Arc<String>;
v_85 = __f0;
r_86 = Tstrata_types_Result_3b74fde0 { v: Arc::new(__nm_Tstrata_types_Result_3b74fde0::C1(v_85)) };
}
_ => {
__nm_trap();
}
}
}
r_88 = r_86;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_87: Arc<String>;
v_87 = __f0;
r_88 = Tstrata_types_Result_3b74fde0 { v: Arc::new(__nm_Tstrata_types_Result_3b74fde0::C1(v_87)) };
}
_ => {
__nm_trap();
}
}
}
r_90 = r_88;
}
__nm_Tstrata_types_Result_15a1e09a::C1(__f0) => {
let mut v_89: Arc<String>;
v_89 = __f0;
r_90 = Tstrata_types_Result_3b74fde0 { v: Arc::new(__nm_Tstrata_types_Result_3b74fde0::C1(v_89)) };
}
_ => {
__nm_trap();
}
}
}
r_92 = r_90;
}
__nm_Tstrata_types_Result_f42fbd00::C1(__f0) => {
let mut v_91: Arc<String>;
v_91 = __f0;
r_92 = Tstrata_types_Result_3b74fde0 { v: Arc::new(__nm_Tstrata_types_Result_3b74fde0::C1(v_91)) };
}
_ => {
__nm_trap();
}
}
}
r_94 = r_92;
return r_94;
}

pub fn k_strata_kernel_json_de_types_UiForm_1a23d899_o10(mut v_185: Tstrata_types_Result_edda9cb5, mut x_184: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_190: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_191: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_185;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_edda9cb5::C0(__f0) => {
r_190 = x_184;
}
__nm_Tstrata_types_Result_edda9cb5::C1(__f0) => {
let mut v_187: Arc<String>;
let mut t_188: Arc<String>;
let mut t_189: Tstd_Tuple2_c93ae201;
v_187 = __f0;
t_188 = k_strata_kernel_json_de_types_UiForm_1a23d899_k9d86780e();
t_189 = Tstd_Tuple2_c93ae201 { f_0: t_188, f_1: v_187 };
r_190 = { let mut __t = x_184; let __v = t_189; __nm_push("strata.kernel.json.de.types.UiForm", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_191 = r_190;
return r_191;
}

pub fn k_strata_kernel_json_de_types_UiForm_1a23d899_o11(mut v_193: Tstrata_types_Result_142da949, mut x_192: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_198: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_199: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_193;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_142da949::C0(__f0) => {
r_198 = x_192;
}
__nm_Tstrata_types_Result_142da949::C1(__f0) => {
let mut v_195: Arc<String>;
let mut t_196: Arc<String>;
let mut t_197: Tstd_Tuple2_c93ae201;
v_195 = __f0;
t_196 = k_strata_kernel_json_de_types_UiForm_1a23d899_k9c1b0332();
t_197 = Tstd_Tuple2_c93ae201 { f_0: t_196, f_1: v_195 };
r_198 = { let mut __t = x_192; let __v = t_197; __nm_push("strata.kernel.json.de.types.UiForm", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_199 = r_198;
return r_199;
}

pub fn k_strata_kernel_json_de_types_UiForm_1a23d899_o12(mut v_201: Tstrata_types_Result_76e994c5, mut x_200: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_206: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_207: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_201;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_76e994c5::C0(__f0) => {
r_206 = x_200;
}
__nm_Tstrata_types_Result_76e994c5::C1(__f0) => {
let mut v_203: Arc<String>;
let mut t_204: Arc<String>;
let mut t_205: Tstd_Tuple2_c93ae201;
v_203 = __f0;
t_204 = k_strata_kernel_json_de_types_UiForm_1a23d899_kd571cf5d();
t_205 = Tstd_Tuple2_c93ae201 { f_0: t_204, f_1: v_203 };
r_206 = { let mut __t = x_200; let __v = t_205; __nm_push("strata.kernel.json.de.types.UiForm", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_207 = r_206;
return r_207;
}

pub fn k_strata_kernel_json_de_types_UiForm_1a23d899_o13(mut t_211: Tstd_Tuple2_c93ae201, mut v_215: Tstd_Tuple2_c93ae201, mut t_210: Tstd_Option_28373926) -> Tstd_Option_28373926 {
let mut t_216: u8;
let mut r_217: Tstd_Option_28373926;
let mut r_218: Tstd_Option_28373926;
t_216 = __nm_slt(&*{t_211.f_0.clone()}, &*{v_215.f_0});
if (t_216) != 0 {
r_217 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_211)) };
} else {
r_217 = t_210;
}
r_218 = r_217;
return r_218;
}

pub fn k_strata_kernel_json_de_types_UiForm_1a23d899_o2(mut v_95: Tstd_Map_3e2222ea) -> Tstrata_types_Result_3b74fde0 {
let mut t_96: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_97: Arc<String>;
let mut t_98: Tstd_Option_3ee93bd4;
let mut r_101: Tstd_Option_f2e77094;
let mut x_102: Tstd_Option_f2e77094;
let mut t_103: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_104: Arc<String>;
let mut t_105: Tstd_Option_3ee93bd4;
let mut r_108: Tstd_Option_7644f3f6;
let mut x_109: Tstd_Option_7644f3f6;
let mut t_110: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_111: Arc<String>;
let mut t_112: Tstd_Option_3ee93bd4;
let mut r_116: Tstd_Option_46b7afa2;
let mut x_117: Tstd_Option_46b7afa2;
let mut t_118: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_119: Arc<String>;
let mut t_120: Tstd_Option_3ee93bd4;
let mut r_123: Tstd_Option_f2e77094;
let mut x_124: Tstd_Option_f2e77094;
let mut t_125: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_126: Arc<String>;
let mut t_127: Tstd_Option_3ee93bd4;
let mut r_130: Tstd_Option_7bb69dc1;
let mut x_131: Tstd_Option_7bb69dc1;
let mut t_132: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_133: Arc<String>;
let mut t_134: Tstd_Option_3ee93bd4;
let mut r_137: Tstd_Option_dc857174;
let mut x_138: Tstd_Option_dc857174;
let mut t_139: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_140: Arc<String>;
let mut t_141: Tstd_Option_3ee93bd4;
let mut r_150: Tstd_Option_ae121e57;
let mut x_151: Tstd_Option_ae121e57;
let mut x_152: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_159: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_160: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_167: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_168: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_175: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_176: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_183: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_184: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_191: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_192: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_199: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_200: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_207: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_208: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_209: Tstd_Option_28373926;
let mut t_210: Tstd_Option_28373926;
let mut t_212: u64;
let mut t_213: u64;
let mut r_256: Tstrata_types_Result_3b74fde0;
let mut r_257: Tstrata_types_Result_3b74fde0;
t_96 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_97 = k_strata_kernel_json_de_types_UiForm_1a23d899_k0b6e56f6();
t_98 = k_std_map_get_a108ffd7_u(t_96, v_95.clone(), t_97);
{ let __nm_s = t_98;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_101 = k_strata_kernel_json_de_types_UiForm_1a23d899_k0af7cffa();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_99: Tstrata_types_Json;
let mut t_100: Tstrata_types_Result_bf59562b;
v_99 = __f0;
t_100 = k_strata_kernel_json_de_str_172dcb3a(v_99);
r_101 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_100)) };
}
_ => {
__nm_trap();
}
}
}
x_102 = r_101;
t_103 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_104 = k_strata_kernel_json_de_types_UiForm_1a23d899_k84110372();
t_105 = k_std_map_get_a108ffd7_u(t_103, v_95.clone(), t_104);
{ let __nm_s = t_105;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_108 = k_strata_kernel_json_de_types_UiForm_1a23d899_k7ce147b1();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_106: Tstrata_types_Json;
let mut t_107: Tstrata_types_Result_f42fbd00;
v_106 = __f0;
t_107 = k_strata_kernel_json_de_types_TenantOperat_fb5a9eaa(v_106);
r_108 = Tstd_Option_7644f3f6 { v: Arc::new(__nm_Tstd_Option_7644f3f6::C1(t_107)) };
}
_ => {
__nm_trap();
}
}
}
x_109 = r_108;
t_110 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_111 = k_strata_kernel_json_de_types_UiForm_1a23d899_k8a3e84e0();
t_112 = k_std_map_get_a108ffd7_u(t_110, v_95.clone(), t_111);
{ let __nm_s = t_112;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_116 = k_strata_kernel_json_de_types_UiForm_1a23d899_ke8ae814c();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_113: Tstrata_types_Json;
v_113 = __f0;
r_116 = k_strata_kernel_json_de_types_UiForm_1a23d899_o4(v_113);
}
_ => {
__nm_trap();
}
}
}
x_117 = r_116;
t_118 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_119 = k_strata_kernel_json_de_types_UiForm_1a23d899_k48c6fb90();
t_120 = k_std_map_get_a108ffd7_u(t_118, v_95.clone(), t_119);
{ let __nm_s = t_120;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_123 = k_strata_kernel_json_de_types_UiForm_1a23d899_k0af7cffa();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_121: Tstrata_types_Json;
let mut t_122: Tstrata_types_Result_bf59562b;
v_121 = __f0;
t_122 = k_strata_kernel_json_de_str_172dcb3a(v_121);
r_123 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_122)) };
}
_ => {
__nm_trap();
}
}
}
x_124 = r_123;
t_125 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_126 = k_strata_kernel_json_de_types_UiForm_1a23d899_k9d86780e();
t_127 = k_std_map_get_a108ffd7_u(t_125, v_95.clone(), t_126);
{ let __nm_s = t_127;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_130 = k_strata_kernel_json_de_types_UiForm_1a23d899_ka60ef410();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_128: Tstrata_types_Json;
let mut t_129: Tstrata_types_Result_edda9cb5;
v_128 = __f0;
t_129 = k_strata_kernel_json_de_types_UiOutcome_a2487f97(v_128);
r_130 = Tstd_Option_7bb69dc1 { v: Arc::new(__nm_Tstd_Option_7bb69dc1::C1(t_129)) };
}
_ => {
__nm_trap();
}
}
}
x_131 = r_130;
t_132 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_133 = k_strata_kernel_json_de_types_UiForm_1a23d899_k9c1b0332();
t_134 = k_std_map_get_a108ffd7_u(t_132, v_95.clone(), t_133);
{ let __nm_s = t_134;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_137 = k_strata_kernel_json_de_types_UiForm_1a23d899_k14d630b5();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_135: Tstrata_types_Json;
let mut t_136: Tstrata_types_Result_142da949;
v_135 = __f0;
t_136 = k_strata_kernel_json_de_types_UiErrorDispl_e59634f0(v_135);
r_137 = Tstd_Option_dc857174 { v: Arc::new(__nm_Tstd_Option_dc857174::C1(t_136)) };
}
_ => {
__nm_trap();
}
}
}
x_138 = r_137;
t_139 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_140 = k_strata_kernel_json_de_types_UiForm_1a23d899_kd571cf5d();
t_141 = k_std_map_get_a108ffd7_u(t_139, v_95, t_140);
{ let __nm_s = t_141;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_150 = k_strata_kernel_json_de_types_UiForm_1a23d899_k0869e0ab();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_142: Tstrata_types_Json;
v_142 = __f0;
r_150 = k_strata_kernel_json_de_types_UiForm_1a23d899_o5(v_142);
}
_ => {
__nm_trap();
}
}
}
x_151 = r_150;
x_152 = k_strata_kernel_json_de_types_UiForm_1a23d899_k6cc3514f();
{ let __nm_s = x_102.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_159 = x_152;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_153: Tstrata_types_Result_bf59562b;
v_153 = __f0.clone();
r_159 = k_strata_kernel_json_de_types_UiForm_1a23d899_o6(v_153, x_152);
}
_ => {
__nm_trap();
}
}
}
x_160 = r_159;
{ let __nm_s = x_109.clone();
match &*__nm_s.v {
__nm_Tstd_Option_7644f3f6::C0 => {
r_167 = x_160;
}
__nm_Tstd_Option_7644f3f6::C1(__f0) => {
let mut v_161: Tstrata_types_Result_f42fbd00;
v_161 = __f0.clone();
r_167 = k_strata_kernel_json_de_types_UiForm_1a23d899_o7(v_161, x_160);
}
_ => {
__nm_trap();
}
}
}
x_168 = r_167;
{ let __nm_s = x_117.clone();
match &*__nm_s.v {
__nm_Tstd_Option_46b7afa2::C0 => {
r_175 = x_168;
}
__nm_Tstd_Option_46b7afa2::C1(__f0) => {
let mut v_169: Tstrata_types_Result_15a1e09a;
v_169 = __f0.clone();
r_175 = k_strata_kernel_json_de_types_UiForm_1a23d899_o8(v_169, x_168);
}
_ => {
__nm_trap();
}
}
}
x_176 = r_175;
{ let __nm_s = x_124.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_183 = x_176;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_177: Tstrata_types_Result_bf59562b;
v_177 = __f0.clone();
r_183 = k_strata_kernel_json_de_types_UiForm_1a23d899_o9(v_177, x_176);
}
_ => {
__nm_trap();
}
}
}
x_184 = r_183;
{ let __nm_s = x_131.clone();
match &*__nm_s.v {
__nm_Tstd_Option_7bb69dc1::C0 => {
r_191 = x_184;
}
__nm_Tstd_Option_7bb69dc1::C1(__f0) => {
let mut v_185: Tstrata_types_Result_edda9cb5;
v_185 = __f0.clone();
r_191 = k_strata_kernel_json_de_types_UiForm_1a23d899_o10(v_185, x_184);
}
_ => {
__nm_trap();
}
}
}
x_192 = r_191;
{ let __nm_s = x_138.clone();
match &*__nm_s.v {
__nm_Tstd_Option_dc857174::C0 => {
r_199 = x_192;
}
__nm_Tstd_Option_dc857174::C1(__f0) => {
let mut v_193: Tstrata_types_Result_142da949;
v_193 = __f0.clone();
r_199 = k_strata_kernel_json_de_types_UiForm_1a23d899_o11(v_193, x_192);
}
_ => {
__nm_trap();
}
}
}
x_200 = r_199;
{ let __nm_s = x_151.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ae121e57::C0 => {
r_207 = x_200;
}
__nm_Tstd_Option_ae121e57::C1(__f0) => {
let mut v_201: Tstrata_types_Result_76e994c5;
v_201 = __f0.clone();
r_207 = k_strata_kernel_json_de_types_UiForm_1a23d899_o12(v_201, x_200);
}
_ => {
__nm_trap();
}
}
}
x_208 = r_207;
t_209 = k_strata_kernel_json_de_types_UiForm_1a23d899_k5ce9f37b();
t_210 = t_209;
t_212 = 0u64;
t_213 = (x_208.len() as u64);
'l_L_214: loop {
__nm_tick("strata.kernel.json.de.types.UiForm");
let mut t_211: Tstd_Tuple2_c93ae201;
let mut r_218: Tstd_Option_28373926;
if ((((t_212) >= (t_213)) as u8)) != 0 {
break 'l_L_214;
} else {
}
t_211 = x_208[__nm_ix(t_212)].clone();
{ let __nm_s = t_210.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_218 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_211)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_215: Tstd_Tuple2_c93ae201;
v_215 = __f0.clone();
r_218 = k_strata_kernel_json_de_types_UiForm_1a23d899_o13(t_211, v_215, t_210);
}
_ => {
__nm_trap();
}
}
}
t_210 = r_218;
t_212 = (t_212).wrapping_add(1u64);
}
{ let __nm_s = t_210;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
r_256 = k_strata_kernel_json_de_types_UiForm_1a23d899_o3(x_102, x_109, x_117, x_124, x_131, x_138, x_151);
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_255: Tstd_Tuple2_c93ae201;
v_255 = __f0;
r_256 = Tstrata_types_Result_3b74fde0 { v: Arc::new(__nm_Tstrata_types_Result_3b74fde0::C1(v_255.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_257 = r_256;
return r_257;
}

pub fn k_strata_kernel_json_de_types_UiForm_1a23d899_o3(mut x_102: Tstd_Option_f2e77094, mut x_109: Tstd_Option_7644f3f6, mut x_117: Tstd_Option_46b7afa2, mut x_124: Tstd_Option_f2e77094, mut x_131: Tstd_Option_7bb69dc1, mut x_138: Tstd_Option_dc857174, mut x_151: Tstd_Option_ae121e57) -> Tstrata_types_Result_3b74fde0 {
let mut r_220: Tstrata_types_Result_bf59562b;
let mut r_254: Tstrata_types_Result_3b74fde0;
let mut r_256: Tstrata_types_Result_3b74fde0;
{ let __nm_s = x_102;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_220 = k_strata_kernel_json_de_types_UiForm_1a23d899_k76fd770e();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_219: Tstrata_types_Result_bf59562b;
v_219 = __f0;
r_220 = v_219;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_220;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_221: Arc<String>;
let mut r_223: Tstrata_types_Result_f42fbd00;
let mut r_252: Tstrata_types_Result_3b74fde0;
v_221 = __f0;
{ let __nm_s = x_109;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7644f3f6::C0 => {
r_223 = k_strata_kernel_json_de_types_UiForm_1a23d899_k467a048c();
}
__nm_Tstd_Option_7644f3f6::C1(__f0) => {
let mut v_222: Tstrata_types_Result_f42fbd00;
v_222 = __f0;
r_223 = v_222;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_223;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f42fbd00::C0(__f0) => {
let mut v_224: Tstrata_types_TenantOperationId;
let mut r_226: Tstrata_types_Result_15a1e09a;
let mut r_250: Tstrata_types_Result_3b74fde0;
v_224 = __f0;
{ let __nm_s = x_117;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_46b7afa2::C0 => {
r_226 = k_strata_kernel_json_de_types_UiForm_1a23d899_k649061fe();
}
__nm_Tstd_Option_46b7afa2::C1(__f0) => {
let mut v_225: Tstrata_types_Result_15a1e09a;
v_225 = __f0;
r_226 = v_225;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_226;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_15a1e09a::C0(__f0) => {
let mut v_227: Arc<Vec<Tstrata_types_UiField>>;
let mut r_229: Tstrata_types_Result_bf59562b;
let mut r_248: Tstrata_types_Result_3b74fde0;
v_227 = __f0;
{ let __nm_s = x_124;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_229 = k_strata_kernel_json_de_types_UiForm_1a23d899_k802f555d();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_228: Tstrata_types_Result_bf59562b;
v_228 = __f0;
r_229 = v_228;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_229;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_230: Arc<String>;
let mut r_232: Tstrata_types_Result_edda9cb5;
let mut r_246: Tstrata_types_Result_3b74fde0;
v_230 = __f0;
{ let __nm_s = x_131;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7bb69dc1::C0 => {
r_232 = k_strata_kernel_json_de_types_UiForm_1a23d899_kb4a11df5();
}
__nm_Tstd_Option_7bb69dc1::C1(__f0) => {
let mut v_231: Tstrata_types_Result_edda9cb5;
v_231 = __f0;
r_232 = v_231;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_232;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_edda9cb5::C0(__f0) => {
let mut v_233: Tstrata_types_UiOutcome;
let mut r_235: Tstrata_types_Result_142da949;
let mut r_244: Tstrata_types_Result_3b74fde0;
v_233 = __f0;
{ let __nm_s = x_138;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dc857174::C0 => {
r_235 = k_strata_kernel_json_de_types_UiForm_1a23d899_k331e0db4();
}
__nm_Tstd_Option_dc857174::C1(__f0) => {
let mut v_234: Tstrata_types_Result_142da949;
v_234 = __f0;
r_235 = v_234;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_235;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_142da949::C0(__f0) => {
let mut v_236: Tstrata_types_UiErrorDisplay;
let mut r_238: Tstrata_types_Result_76e994c5;
let mut r_242: Tstrata_types_Result_3b74fde0;
v_236 = __f0;
{ let __nm_s = x_151;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ae121e57::C0 => {
r_238 = k_strata_kernel_json_de_types_UiForm_1a23d899_k2c44b936();
}
__nm_Tstd_Option_ae121e57::C1(__f0) => {
let mut v_237: Tstrata_types_Result_76e994c5;
v_237 = __f0;
r_238 = v_237;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_238;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_76e994c5::C0(__f0) => {
let mut v_239: Tstd_Option_8bca4f8a;
let mut t_240: Tstrata_types_UiForm;
v_239 = __f0;
t_240 = Tstrata_types_UiForm { f_0: v_221, f_1: v_224, f_2: v_227, f_3: v_230, f_4: v_233, f_5: v_236, f_6: v_239 };
r_242 = Tstrata_types_Result_3b74fde0 { v: Arc::new(__nm_Tstrata_types_Result_3b74fde0::C0(t_240)) };
}
__nm_Tstrata_types_Result_76e994c5::C1(__f0) => {
let mut v_241: Arc<String>;
v_241 = __f0;
r_242 = Tstrata_types_Result_3b74fde0 { v: Arc::new(__nm_Tstrata_types_Result_3b74fde0::C1(v_241)) };
}
_ => {
__nm_trap();
}
}
}
r_244 = r_242;
}
__nm_Tstrata_types_Result_142da949::C1(__f0) => {
let mut v_243: Arc<String>;
v_243 = __f0;
r_244 = Tstrata_types_Result_3b74fde0 { v: Arc::new(__nm_Tstrata_types_Result_3b74fde0::C1(v_243)) };
}
_ => {
__nm_trap();
}
}
}
r_246 = r_244;
}
__nm_Tstrata_types_Result_edda9cb5::C1(__f0) => {
let mut v_245: Arc<String>;
v_245 = __f0;
r_246 = Tstrata_types_Result_3b74fde0 { v: Arc::new(__nm_Tstrata_types_Result_3b74fde0::C1(v_245)) };
}
_ => {
__nm_trap();
}
}
}
r_248 = r_246;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_247: Arc<String>;
v_247 = __f0;
r_248 = Tstrata_types_Result_3b74fde0 { v: Arc::new(__nm_Tstrata_types_Result_3b74fde0::C1(v_247)) };
}
_ => {
__nm_trap();
}
}
}
r_250 = r_248;
}
__nm_Tstrata_types_Result_15a1e09a::C1(__f0) => {
let mut v_249: Arc<String>;
v_249 = __f0;
r_250 = Tstrata_types_Result_3b74fde0 { v: Arc::new(__nm_Tstrata_types_Result_3b74fde0::C1(v_249)) };
}
_ => {
__nm_trap();
}
}
}
r_252 = r_250;
}
__nm_Tstrata_types_Result_f42fbd00::C1(__f0) => {
let mut v_251: Arc<String>;
v_251 = __f0;
r_252 = Tstrata_types_Result_3b74fde0 { v: Arc::new(__nm_Tstrata_types_Result_3b74fde0::C1(v_251)) };
}
_ => {
__nm_trap();
}
}
}
r_254 = r_252;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_253: Arc<String>;
v_253 = __f0;
r_254 = Tstrata_types_Result_3b74fde0 { v: Arc::new(__nm_Tstrata_types_Result_3b74fde0::C1(v_253)) };
}
_ => {
__nm_trap();
}
}
}
r_256 = r_254;
return r_256;
}

pub fn k_strata_kernel_json_de_types_UiForm_1a23d899_o4(mut v_113: Tstrata_types_Json) -> Tstd_Option_46b7afa2 {
let mut t_114: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_65e83879>;
let mut t_115: Tstrata_types_Result_15a1e09a;
let mut r_116: Tstd_Option_46b7afa2;
t_114 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_65e83879 { k_strata_kernel_json_de_types_UiField_f181ada9(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_65e83879>) };
t_115 = k_strata_kernel_json_de_array_56d7cff3_u(t_114, v_113);
r_116 = Tstd_Option_46b7afa2 { v: Arc::new(__nm_Tstd_Option_46b7afa2::C1(t_115)) };
return r_116;
}

pub fn k_strata_kernel_json_de_types_UiForm_1a23d899_o5(mut v_142: Tstrata_types_Json) -> Tstd_Option_ae121e57 {
let mut t_143: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_144: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6d27ba69>>>;
let mut t_145: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>;
let mut t_146: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6d27ba69>>;
let mut t_147: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_148: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6d27ba69>;
let mut t_149: Tstrata_types_Result_76e994c5;
let mut r_150: Tstd_Option_ae121e57;
t_143 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_144 = k_strata_kernel_json_de_map_70f2d6a0(t_143);
t_145 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_key_str_3c875d3e(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) };
t_146 = (&*(t_144))(t_145);
t_147 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_148 = (&*(t_146))(t_147);
t_149 = k_strata_kernel_json_de_option_99ba8f26_u(t_148, v_142);
r_150 = Tstd_Option_ae121e57 { v: Arc::new(__nm_Tstd_Option_ae121e57::C1(t_149)) };
return r_150;
}

pub fn k_strata_kernel_json_de_types_UiForm_1a23d899_o6(mut v_153: Tstrata_types_Result_bf59562b, mut x_152: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_158: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_159: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_153;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_158 = x_152;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_155: Arc<String>;
let mut t_156: Arc<String>;
let mut t_157: Tstd_Tuple2_c93ae201;
v_155 = __f0;
t_156 = k_strata_kernel_json_de_types_UiForm_1a23d899_k0b6e56f6();
t_157 = Tstd_Tuple2_c93ae201 { f_0: t_156, f_1: v_155 };
r_158 = { let mut __t = x_152; let __v = t_157; __nm_push("strata.kernel.json.de.types.UiForm", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_159 = r_158;
return r_159;
}

pub fn k_strata_kernel_json_de_types_UiForm_1a23d899_o7(mut v_161: Tstrata_types_Result_f42fbd00, mut x_160: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_166: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_167: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_161;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f42fbd00::C0(__f0) => {
r_166 = x_160;
}
__nm_Tstrata_types_Result_f42fbd00::C1(__f0) => {
let mut v_163: Arc<String>;
let mut t_164: Arc<String>;
let mut t_165: Tstd_Tuple2_c93ae201;
v_163 = __f0;
t_164 = k_strata_kernel_json_de_types_UiForm_1a23d899_k84110372();
t_165 = Tstd_Tuple2_c93ae201 { f_0: t_164, f_1: v_163 };
r_166 = { let mut __t = x_160; let __v = t_165; __nm_push("strata.kernel.json.de.types.UiForm", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_167 = r_166;
return r_167;
}

pub fn k_strata_kernel_json_de_types_UiForm_1a23d899_o8(mut v_169: Tstrata_types_Result_15a1e09a, mut x_168: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_174: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_175: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_169;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_15a1e09a::C0(__f0) => {
r_174 = x_168;
}
__nm_Tstrata_types_Result_15a1e09a::C1(__f0) => {
let mut v_171: Arc<String>;
let mut t_172: Arc<String>;
let mut t_173: Tstd_Tuple2_c93ae201;
v_171 = __f0;
t_172 = k_strata_kernel_json_de_types_UiForm_1a23d899_k8a3e84e0();
t_173 = Tstd_Tuple2_c93ae201 { f_0: t_172, f_1: v_171 };
r_174 = { let mut __t = x_168; let __v = t_173; __nm_push("strata.kernel.json.de.types.UiForm", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_175 = r_174;
return r_175;
}

pub fn k_strata_kernel_json_de_types_UiForm_1a23d899_o9(mut v_177: Tstrata_types_Result_bf59562b, mut x_176: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_182: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_183: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_177;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_182 = x_176;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_179: Arc<String>;
let mut t_180: Arc<String>;
let mut t_181: Tstd_Tuple2_c93ae201;
v_179 = __f0;
t_180 = k_strata_kernel_json_de_types_UiForm_1a23d899_k48c6fb90();
t_181 = Tstd_Tuple2_c93ae201 { f_0: t_180, f_1: v_179 };
r_182 = { let mut __t = x_176; let __v = t_181; __nm_push("strata.kernel.json.de.types.UiForm", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_183 = r_182;
return r_183;
}

pub fn k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_e603f224 {
let mut r_155: Tstrata_types_Result_e603f224;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_155 = k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_59: Tstd_Map_3e2222ea;
v_59 = __f0.clone();
r_155 = k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_o1(v_59);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k2432c854();
r_155 = k_strata_kernel_json_de_invalid_d36c1fa0_u(a0, t_0);
}
}
}
return r_155;
}

fn k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k0793f956__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k0793f956() -> Arc<String> { __nm_konst(12248827363148244982u64, "k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k0793f956", k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k0793f956__nm_init) }

fn k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k2432c854__nm_init() -> Arc<String> {
return Arc::new(String::from("struct UiLiveBinding"));
}

pub fn k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k2432c854() -> Arc<String> { __nm_konst(4328263512156464694u64, "k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k2432c854", k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k2432c854__nm_init) }

fn k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k2811ae0c__nm_init() -> Tstd_Option_603483f8 {
return Tstd_Option_603483f8 { v: Arc::new(__nm_Tstd_Option_603483f8::C0) };
}

pub fn k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k2811ae0c() -> Tstd_Option_603483f8 { __nm_konst(15543789729904001436u64, "k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k2811ae0c", k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k2811ae0c__nm_init) }

fn k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k33c71475__nm_init() -> Arc<String> {
return Arc::new(String::from("objects"));
}

pub fn k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k33c71475() -> Arc<String> { __nm_konst(1157440795896815957u64, "k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k33c71475", k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k33c71475__nm_init) }

fn k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k427beb1f__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("invalid length 0, expected struct UiLiveBinding with 4 elements")))) };
}

pub fn k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k427beb1f() -> Tstrata_types_Result_bf59562b { __nm_konst(6985471152271191726u64, "k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k427beb1f", k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k427beb1f__nm_init) }

fn k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k4cee66e5__nm_init() -> Tstd_Option_f2e77094 {
return Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C0) };
}

pub fn k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k4cee66e5() -> Tstd_Option_f2e77094 { __nm_konst(9290468706764267422u64, "k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k4cee66e5", k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k4cee66e5__nm_init) }

fn k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k5af49b9e__nm_init() -> Arc<String> {
return Arc::new(String::from("kinds"));
}

pub fn k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k5af49b9e() -> Arc<String> { __nm_konst(774251102260011808u64, "k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k5af49b9e", k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k5af49b9e__nm_init) }

fn k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k62eea596__nm_init() -> Tstrata_types_Result_e190b6db {
return Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(Arc::new(String::from("missing field `kinds`")))) };
}

pub fn k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k62eea596() -> Tstrata_types_Result_e190b6db { __nm_konst(14123029984572327355u64, "k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k62eea596", k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k62eea596__nm_init) }

fn k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k6e6107e1__nm_init() -> Arc<String> {
return Arc::new(String::from("screen"));
}

pub fn k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k6e6107e1() -> Arc<String> { __nm_konst(17619885051997407737u64, "k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k6e6107e1", k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k6e6107e1__nm_init) }

fn k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k7226c614__nm_init() -> Tstrata_types_Result_f41683d1 {
return Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C1(Arc::new(String::from("missing field `objects`")))) };
}

pub fn k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k7226c614() -> Tstrata_types_Result_f41683d1 { __nm_konst(14697394263662723598u64, "k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k7226c614", k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k7226c614__nm_init) }

fn k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k74dc295b__nm_init() -> Tstrata_types_Result_0722baa9 {
return Tstrata_types_Result_0722baa9 { v: Arc::new(__nm_Tstrata_types_Result_0722baa9::C1(Arc::new(String::from("invalid length 1, expected struct UiLiveBinding with 4 elements")))) };
}

pub fn k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k74dc295b() -> Tstrata_types_Result_0722baa9 { __nm_konst(14193822519074521156u64, "k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k74dc295b", k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k74dc295b__nm_init) }

fn k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k86dac191__nm_init() -> Tstrata_types_Result_0722baa9 {
return Tstrata_types_Result_0722baa9 { v: Arc::new(__nm_Tstrata_types_Result_0722baa9::C1(Arc::new(String::from("missing field `event`")))) };
}

pub fn k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k86dac191() -> Tstrata_types_Result_0722baa9 { __nm_konst(13633922677574946240u64, "k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k86dac191", k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k86dac191__nm_init) }

fn k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k9dd372ba__nm_init() -> Tstrata_types_Result_e190b6db {
return Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(Arc::new(String::from("invalid length 2, expected struct UiLiveBinding with 4 elements")))) };
}

pub fn k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k9dd372ba() -> Tstrata_types_Result_e190b6db { __nm_konst(1794477786657843214u64, "k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k9dd372ba", k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k9dd372ba__nm_init) }

fn k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_ka1b6d330__nm_init() -> Arc<String> {
return Arc::new(String::from("event"));
}

pub fn k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_ka1b6d330() -> Arc<String> { __nm_konst(1655983608696042740u64, "k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_ka1b6d330", k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_ka1b6d330__nm_init) }

fn k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_ka34b1eed__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_ka34b1eed() -> Tstd_Option_28373926 { __nm_konst(5539458945456093705u64, "k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_ka34b1eed", k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_ka34b1eed__nm_init) }

fn k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_kb26c2019__nm_init() -> Tstd_Option_026a51fb {
return Tstd_Option_026a51fb { v: Arc::new(__nm_Tstd_Option_026a51fb::C0) };
}

pub fn k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_kb26c2019() -> Tstd_Option_026a51fb { __nm_konst(7987069231583865092u64, "k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_kb26c2019", k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_kb26c2019__nm_init) }

fn k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_kbc2ddfb6__nm_init() -> Tstrata_types_Result_f41683d1 {
return Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C1(Arc::new(String::from("invalid length 3, expected struct UiLiveBinding with 4 elements")))) };
}

pub fn k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_kbc2ddfb6() -> Tstrata_types_Result_f41683d1 { __nm_konst(555339685015223992u64, "k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_kbc2ddfb6", k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_kbc2ddfb6__nm_init) }

fn k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_kc1ea8471__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_kc1ea8471() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(7720133139593040773u64, "k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_kc1ea8471", k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_kc1ea8471__nm_init) }

fn k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_ke0c6ed1d__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_ke0c6ed1d() -> Arc<String> { __nm_konst(16455974189997429383u64, "k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_ke0c6ed1d", k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_ke0c6ed1d__nm_init) }

fn k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_ke5248e88__nm_init() -> Tstd_Option_32fdea85 {
return Tstd_Option_32fdea85 { v: Arc::new(__nm_Tstd_Option_32fdea85::C0) };
}

pub fn k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_ke5248e88() -> Tstd_Option_32fdea85 { __nm_konst(5420534481585220181u64, "k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_ke5248e88", k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_ke5248e88__nm_init) }

fn k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_kfab885b7__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `screen`")))) };
}

pub fn k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_kfab885b7() -> Tstrata_types_Result_bf59562b { __nm_konst(10016128043552011419u64, "k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_kfab885b7", k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_kfab885b7__nm_init) }

pub fn k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_e603f224 {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_bf59562b;
let mut x_15: Tstrata_types_Result_bf59562b;
let mut r_58: Tstrata_types_Result_e603f224;
let mut r_155: Tstrata_types_Result_e603f224;
x_8 = __nm_bofu((((v_7.len() as u64)) as u128));
t_9 = Big::S(0i64);
t_10 = __nm_blt(t_9, x_8.clone());
if (t_10) != 0 {
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: Tstrata_types_Json;
t_11 = Big::S(0i64);
t_12 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_11.clone(), Big::S(0i64))) | (__nm_ble(t_12, t_11.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiLiveBinding", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_str_172dcb3a(t_13);
} else {
r_14 = k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k427beb1f();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_16: Arc<String>;
let mut t_17: Big;
let mut t_18: u8;
let mut r_22: Tstrata_types_Result_0722baa9;
let mut x_23: Tstrata_types_Result_0722baa9;
let mut r_56: Tstrata_types_Result_e603f224;
v_16 = __f0;
t_17 = Big::S(1i64);
t_18 = __nm_blt(t_17, x_8.clone());
if (t_18) != 0 {
let mut t_19: Big;
let mut t_20: Big;
let mut t_21: Tstrata_types_Json;
t_19 = Big::S(1i64);
t_20 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_19.clone(), Big::S(0i64))) | (__nm_ble(t_20, t_19.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiLiveBinding", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_21 = v_7[__nm_ix(((__nm_btos(t_19)) as u64))].clone();
r_22 = k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0(t_21);
} else {
r_22 = k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k74dc295b();
}
x_23 = r_22;
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0722baa9::C0(__f0) => {
let mut v_24: Tstrata_types_UiLiveEvent;
let mut t_25: Big;
let mut t_26: u8;
let mut r_31: Tstrata_types_Result_e190b6db;
let mut x_32: Tstrata_types_Result_e190b6db;
let mut r_54: Tstrata_types_Result_e603f224;
v_24 = __f0;
t_25 = Big::S(2i64);
t_26 = __nm_blt(t_25, x_8.clone());
if (t_26) != 0 {
let mut t_27: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_28: Big;
let mut t_29: Big;
let mut t_30: Tstrata_types_Json;
t_27 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_28 = Big::S(2i64);
t_29 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_28.clone(), Big::S(0i64))) | (__nm_ble(t_29, t_28.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiLiveBinding", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_30 = v_7[__nm_ix(((__nm_btos(t_28)) as u64))].clone();
r_31 = k_strata_kernel_json_de_array_ebc5802f_u(t_27, t_30);
} else {
r_31 = k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k9dd372ba();
}
x_32 = r_31;
{ let __nm_s = x_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e190b6db::C0(__f0) => {
let mut v_33: Arc<Vec<Arc<String>>>;
let mut t_34: Big;
let mut t_35: u8;
let mut r_39: Tstrata_types_Result_f41683d1;
let mut x_40: Tstrata_types_Result_f41683d1;
let mut r_52: Tstrata_types_Result_e603f224;
v_33 = __f0;
t_34 = Big::S(3i64);
t_35 = __nm_blt(t_34, x_8.clone());
if (t_35) != 0 {
let mut t_36: Big;
let mut t_37: Big;
let mut t_38: Tstrata_types_Json;
t_36 = Big::S(3i64);
t_37 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_36.clone(), Big::S(0i64))) | (__nm_ble(t_37, t_36.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiLiveBinding", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_38 = {v_7}[__nm_ix(((__nm_btos(t_36)) as u64))].clone();
r_39 = k_strata_kernel_json_de_bool_96e37f39(t_38);
} else {
r_39 = k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_kbc2ddfb6();
}
x_40 = r_39;
{ let __nm_s = x_40;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
let mut v_41: u8;
let mut t_42: Big;
let mut t_43: u8;
let mut r_50: Tstrata_types_Result_e603f224;
v_41 = __f0;
t_42 = Big::S(4i64);
t_43 = __nm_blt(t_42, x_8.clone());
if (t_43) != 0 {
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
let mut t_48: Arc<String>;
t_44 = k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k0793f956();
t_45 = __nm_bdec(x_8);
t_46 = __nm_cat(t_44, &*{t_45});
t_47 = k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_ke0c6ed1d();
t_48 = __nm_cat(t_46, &*{t_47});
r_50 = Tstrata_types_Result_e603f224 { v: Arc::new(__nm_Tstrata_types_Result_e603f224::C1(t_48)) };
} else {
let mut t_49: Tstrata_types_UiLiveBinding;
t_49 = Tstrata_types_UiLiveBinding { f_0: v_16, f_1: v_24, f_2: v_33, f_3: v_41 };
r_50 = Tstrata_types_Result_e603f224 { v: Arc::new(__nm_Tstrata_types_Result_e603f224::C0(t_49)) };
}
r_52 = r_50;
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
let mut v_51: Arc<String>;
v_51 = __f0;
r_52 = Tstrata_types_Result_e603f224 { v: Arc::new(__nm_Tstrata_types_Result_e603f224::C1(v_51)) };
}
_ => {
__nm_trap();
}
}
}
r_54 = r_52;
}
__nm_Tstrata_types_Result_e190b6db::C1(__f0) => {
let mut v_53: Arc<String>;
v_53 = __f0;
r_54 = Tstrata_types_Result_e603f224 { v: Arc::new(__nm_Tstrata_types_Result_e603f224::C1(v_53)) };
}
_ => {
__nm_trap();
}
}
}
r_56 = r_54;
}
__nm_Tstrata_types_Result_0722baa9::C1(__f0) => {
let mut v_55: Arc<String>;
v_55 = __f0;
r_56 = Tstrata_types_Result_e603f224 { v: Arc::new(__nm_Tstrata_types_Result_e603f224::C1(v_55)) };
}
_ => {
__nm_trap();
}
}
}
r_58 = r_56;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_57: Arc<String>;
v_57 = __f0;
r_58 = Tstrata_types_Result_e603f224 { v: Arc::new(__nm_Tstrata_types_Result_e603f224::C1(v_57)) };
}
_ => {
__nm_trap();
}
}
}
r_155 = r_58;
return r_155;
}

pub fn k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_o1(mut v_59: Tstd_Map_3e2222ea) -> Tstrata_types_Result_e603f224 {
let mut t_60: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_61: Arc<String>;
let mut t_62: Tstd_Option_3ee93bd4;
let mut r_65: Tstd_Option_f2e77094;
let mut x_66: Tstd_Option_f2e77094;
let mut t_67: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_68: Arc<String>;
let mut t_69: Tstd_Option_3ee93bd4;
let mut r_72: Tstd_Option_026a51fb;
let mut x_73: Tstd_Option_026a51fb;
let mut t_74: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_75: Arc<String>;
let mut t_76: Tstd_Option_3ee93bd4;
let mut r_80: Tstd_Option_603483f8;
let mut x_81: Tstd_Option_603483f8;
let mut t_82: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_83: Arc<String>;
let mut t_84: Tstd_Option_3ee93bd4;
let mut r_87: Tstd_Option_32fdea85;
let mut x_88: Tstd_Option_32fdea85;
let mut x_89: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_96: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_97: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_104: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_105: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_112: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_113: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_120: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_121: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_122: Tstd_Option_28373926;
let mut t_123: Tstd_Option_28373926;
let mut t_125: u64;
let mut t_126: u64;
let mut r_154: Tstrata_types_Result_e603f224;
let mut r_155: Tstrata_types_Result_e603f224;
t_60 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_61 = k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k6e6107e1();
t_62 = k_std_map_get_a108ffd7_u(t_60, v_59.clone(), t_61);
{ let __nm_s = t_62;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_65 = k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k4cee66e5();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_63: Tstrata_types_Json;
let mut t_64: Tstrata_types_Result_bf59562b;
v_63 = __f0;
t_64 = k_strata_kernel_json_de_str_172dcb3a(v_63);
r_65 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_64)) };
}
_ => {
__nm_trap();
}
}
}
x_66 = r_65;
t_67 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_68 = k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_ka1b6d330();
t_69 = k_std_map_get_a108ffd7_u(t_67, v_59.clone(), t_68);
{ let __nm_s = t_69;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_72 = k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_kb26c2019();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_70: Tstrata_types_Json;
let mut t_71: Tstrata_types_Result_0722baa9;
v_70 = __f0;
t_71 = k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0(v_70);
r_72 = Tstd_Option_026a51fb { v: Arc::new(__nm_Tstd_Option_026a51fb::C1(t_71)) };
}
_ => {
__nm_trap();
}
}
}
x_73 = r_72;
t_74 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_75 = k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k5af49b9e();
t_76 = k_std_map_get_a108ffd7_u(t_74, v_59.clone(), t_75);
{ let __nm_s = t_76;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_80 = k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k2811ae0c();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_77: Tstrata_types_Json;
let mut t_78: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_79: Tstrata_types_Result_e190b6db;
v_77 = __f0;
t_78 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_79 = k_strata_kernel_json_de_array_ebc5802f_u(t_78, v_77);
r_80 = Tstd_Option_603483f8 { v: Arc::new(__nm_Tstd_Option_603483f8::C1(t_79)) };
}
_ => {
__nm_trap();
}
}
}
x_81 = r_80;
t_82 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_83 = k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k33c71475();
t_84 = k_std_map_get_a108ffd7_u(t_82, v_59, t_83);
{ let __nm_s = t_84;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_87 = k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_ke5248e88();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_85: Tstrata_types_Json;
let mut t_86: Tstrata_types_Result_f41683d1;
v_85 = __f0;
t_86 = k_strata_kernel_json_de_bool_96e37f39(v_85);
r_87 = Tstd_Option_32fdea85 { v: Arc::new(__nm_Tstd_Option_32fdea85::C1(t_86)) };
}
_ => {
__nm_trap();
}
}
}
x_88 = r_87;
x_89 = k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_kc1ea8471();
{ let __nm_s = x_66.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_96 = x_89;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_90: Tstrata_types_Result_bf59562b;
let mut r_95: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_90 = __f0.clone();
{ let __nm_s = v_90;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_95 = x_89;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_92: Arc<String>;
let mut t_93: Arc<String>;
let mut t_94: Tstd_Tuple2_c93ae201;
v_92 = __f0;
t_93 = k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k6e6107e1();
t_94 = Tstd_Tuple2_c93ae201 { f_0: t_93, f_1: v_92 };
r_95 = { let mut __t = x_89; let __v = t_94; __nm_push("strata.kernel.json.de.types.UiLiveBinding", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_96 = r_95;
}
_ => {
__nm_trap();
}
}
}
x_97 = r_96;
{ let __nm_s = x_73.clone();
match &*__nm_s.v {
__nm_Tstd_Option_026a51fb::C0 => {
r_104 = x_97;
}
__nm_Tstd_Option_026a51fb::C1(__f0) => {
let mut v_98: Tstrata_types_Result_0722baa9;
let mut r_103: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_98 = __f0.clone();
{ let __nm_s = v_98;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0722baa9::C0(__f0) => {
r_103 = x_97;
}
__nm_Tstrata_types_Result_0722baa9::C1(__f0) => {
let mut v_100: Arc<String>;
let mut t_101: Arc<String>;
let mut t_102: Tstd_Tuple2_c93ae201;
v_100 = __f0;
t_101 = k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_ka1b6d330();
t_102 = Tstd_Tuple2_c93ae201 { f_0: t_101, f_1: v_100 };
r_103 = { let mut __t = x_97; let __v = t_102; __nm_push("strata.kernel.json.de.types.UiLiveBinding", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_104 = r_103;
}
_ => {
__nm_trap();
}
}
}
x_105 = r_104;
{ let __nm_s = x_81.clone();
match &*__nm_s.v {
__nm_Tstd_Option_603483f8::C0 => {
r_112 = x_105;
}
__nm_Tstd_Option_603483f8::C1(__f0) => {
let mut v_106: Tstrata_types_Result_e190b6db;
let mut r_111: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_106 = __f0.clone();
{ let __nm_s = v_106;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e190b6db::C0(__f0) => {
r_111 = x_105;
}
__nm_Tstrata_types_Result_e190b6db::C1(__f0) => {
let mut v_108: Arc<String>;
let mut t_109: Arc<String>;
let mut t_110: Tstd_Tuple2_c93ae201;
v_108 = __f0;
t_109 = k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k5af49b9e();
t_110 = Tstd_Tuple2_c93ae201 { f_0: t_109, f_1: v_108 };
r_111 = { let mut __t = x_105; let __v = t_110; __nm_push("strata.kernel.json.de.types.UiLiveBinding", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_112 = r_111;
}
_ => {
__nm_trap();
}
}
}
x_113 = r_112;
{ let __nm_s = x_88.clone();
match &*__nm_s.v {
__nm_Tstd_Option_32fdea85::C0 => {
r_120 = x_113;
}
__nm_Tstd_Option_32fdea85::C1(__f0) => {
let mut v_114: Tstrata_types_Result_f41683d1;
let mut r_119: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_114 = __f0.clone();
{ let __nm_s = v_114;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
r_119 = x_113;
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
let mut v_116: Arc<String>;
let mut t_117: Arc<String>;
let mut t_118: Tstd_Tuple2_c93ae201;
v_116 = __f0;
t_117 = k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k33c71475();
t_118 = Tstd_Tuple2_c93ae201 { f_0: t_117, f_1: v_116 };
r_119 = { let mut __t = x_113; let __v = t_118; __nm_push("strata.kernel.json.de.types.UiLiveBinding", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_120 = r_119;
}
_ => {
__nm_trap();
}
}
}
x_121 = r_120;
t_122 = k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_ka34b1eed();
t_123 = t_122;
t_125 = 0u64;
t_126 = (x_121.len() as u64);
'l_L_127: loop {
__nm_tick("strata.kernel.json.de.types.UiLiveBinding");
let mut t_124: Tstd_Tuple2_c93ae201;
let mut r_131: Tstd_Option_28373926;
if ((((t_125) >= (t_126)) as u8)) != 0 {
break 'l_L_127;
} else {
}
t_124 = x_121[__nm_ix(t_125)].clone();
{ let __nm_s = t_123.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_131 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_124)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_128: Tstd_Tuple2_c93ae201;
let mut t_129: u8;
let mut r_130: Tstd_Option_28373926;
v_128 = __f0.clone();
t_129 = __nm_slt(&*{t_124.f_0.clone()}, &*{v_128.f_0});
if (t_129) != 0 {
r_130 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_124)) };
} else {
r_130 = t_123;
}
r_131 = r_130;
}
_ => {
__nm_trap();
}
}
}
t_123 = r_131;
t_125 = (t_125).wrapping_add(1u64);
}
{ let __nm_s = t_123;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
r_154 = k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_o2(x_66, x_73, x_81, x_88);
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_153: Tstd_Tuple2_c93ae201;
v_153 = __f0;
r_154 = Tstrata_types_Result_e603f224 { v: Arc::new(__nm_Tstrata_types_Result_e603f224::C1(v_153.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_155 = r_154;
return r_155;
}

pub fn k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_o2(mut x_66: Tstd_Option_f2e77094, mut x_73: Tstd_Option_026a51fb, mut x_81: Tstd_Option_603483f8, mut x_88: Tstd_Option_32fdea85) -> Tstrata_types_Result_e603f224 {
let mut r_133: Tstrata_types_Result_bf59562b;
let mut r_152: Tstrata_types_Result_e603f224;
let mut r_154: Tstrata_types_Result_e603f224;
{ let __nm_s = x_66;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_133 = k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_kfab885b7();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_132: Tstrata_types_Result_bf59562b;
v_132 = __f0;
r_133 = v_132;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_133;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_134: Arc<String>;
let mut r_136: Tstrata_types_Result_0722baa9;
let mut r_150: Tstrata_types_Result_e603f224;
v_134 = __f0;
{ let __nm_s = x_73;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_026a51fb::C0 => {
r_136 = k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k86dac191();
}
__nm_Tstd_Option_026a51fb::C1(__f0) => {
let mut v_135: Tstrata_types_Result_0722baa9;
v_135 = __f0;
r_136 = v_135;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_136;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0722baa9::C0(__f0) => {
let mut v_137: Tstrata_types_UiLiveEvent;
let mut r_139: Tstrata_types_Result_e190b6db;
let mut r_148: Tstrata_types_Result_e603f224;
v_137 = __f0;
{ let __nm_s = x_81;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_603483f8::C0 => {
r_139 = k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k62eea596();
}
__nm_Tstd_Option_603483f8::C1(__f0) => {
let mut v_138: Tstrata_types_Result_e190b6db;
v_138 = __f0;
r_139 = v_138;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_139;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e190b6db::C0(__f0) => {
let mut v_140: Arc<Vec<Arc<String>>>;
let mut r_142: Tstrata_types_Result_f41683d1;
let mut r_146: Tstrata_types_Result_e603f224;
v_140 = __f0;
{ let __nm_s = x_88;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_32fdea85::C0 => {
r_142 = k_strata_kernel_json_de_types_UiLiveBindin_a9f81ba5_k7226c614();
}
__nm_Tstd_Option_32fdea85::C1(__f0) => {
let mut v_141: Tstrata_types_Result_f41683d1;
v_141 = __f0;
r_142 = v_141;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_142;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
let mut v_143: u8;
let mut t_144: Tstrata_types_UiLiveBinding;
v_143 = __f0;
t_144 = Tstrata_types_UiLiveBinding { f_0: v_134, f_1: v_137, f_2: v_140, f_3: v_143 };
r_146 = Tstrata_types_Result_e603f224 { v: Arc::new(__nm_Tstrata_types_Result_e603f224::C0(t_144)) };
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
let mut v_145: Arc<String>;
v_145 = __f0;
r_146 = Tstrata_types_Result_e603f224 { v: Arc::new(__nm_Tstrata_types_Result_e603f224::C1(v_145)) };
}
_ => {
__nm_trap();
}
}
}
r_148 = r_146;
}
__nm_Tstrata_types_Result_e190b6db::C1(__f0) => {
let mut v_147: Arc<String>;
v_147 = __f0;
r_148 = Tstrata_types_Result_e603f224 { v: Arc::new(__nm_Tstrata_types_Result_e603f224::C1(v_147)) };
}
_ => {
__nm_trap();
}
}
}
r_150 = r_148;
}
__nm_Tstrata_types_Result_0722baa9::C1(__f0) => {
let mut v_149: Arc<String>;
v_149 = __f0;
r_150 = Tstrata_types_Result_e603f224 { v: Arc::new(__nm_Tstrata_types_Result_e603f224::C1(v_149)) };
}
_ => {
__nm_trap();
}
}
}
r_152 = r_150;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_151: Arc<String>;
v_151 = __f0;
r_152 = Tstrata_types_Result_e603f224 { v: Arc::new(__nm_Tstrata_types_Result_e603f224::C1(v_151)) };
}
_ => {
__nm_trap();
}
}
}
r_154 = r_152;
return r_154;
}

pub fn k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_0722baa9 {
let mut r_60: Tstrata_types_Result_0722baa9;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_5: Arc<String>;
let mut x_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: u8;
let mut r_16: Tstrata_types_Result_0722baa9;
v_5 = __f0.clone();
x_6 = v_5;
t_7 = k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_kf7972ce1();
t_8 = __nm_seq(&*{x_6.clone()}, &*{t_7});
if (t_8) != 0 {
r_16 = k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_k448a4dbb();
} else {
let mut t_9: Arc<String>;
let mut t_10: u8;
let mut r_15: Tstrata_types_Result_0722baa9;
t_9 = k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_kf2e41016();
t_10 = __nm_seq(&*{x_6.clone()}, &*{t_9});
if (t_10) != 0 {
r_15 = k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_k1409a781();
} else {
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
t_11 = k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_k461f5fcc();
t_12 = __nm_cat(t_11, &*{x_6});
t_13 = k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_kf0a4b72e();
t_14 = __nm_cat(t_12, &*{t_13});
r_15 = Tstrata_types_Result_0722baa9 { v: Arc::new(__nm_Tstrata_types_Result_0722baa9::C1(t_14)) };
}
r_16 = r_15;
}
r_60 = r_16;
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_19: Tstd_Map_3e2222ea;
let mut t_20: Big;
let mut t_21: Big;
let mut t_22: u8;
let mut r_59: Tstrata_types_Result_0722baa9;
v_19 = __f0.clone();
t_20 = k_std_map_size_a9803e75(v_19.clone());
t_21 = Big::S(1i64);
t_22 = __nm_beq(t_20, t_21);
if (t_22) != 0 {
let mut t_23: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_24: Big;
let mut t_25: Big;
let mut t_26: Tstd_Tuple2_10f8778a;
let mut t_27: Arc<String>;
let mut t_28: u8;
let mut r_58: Tstrata_types_Result_0722baa9;
t_23 = k_std_map_entries_cdcfb600(v_19);
t_24 = Big::S(0i64);
t_25 = __nm_bofu((((t_23.len() as u64)) as u128));
if (((__nm_blt(t_24.clone(), Big::S(0i64))) | (__nm_ble(t_25, t_24.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiLiveEvent", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_26 = {t_23}[__nm_ix(((__nm_btos(t_24)) as u64))].clone();
t_27 = k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_kf7972ce1();
t_28 = __nm_seq(&*{t_26.f_0.clone()}, &*{t_27});
if (t_28) != 0 {
let mut r_39: Tstrata_types_Result_0722baa9;
{ let __nm_s = t_26.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_39 = k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_k448a4dbb();
}
_ => {
let mut t_30: Arc<String>;
t_30 = k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_keadd7577();
r_39 = k_strata_kernel_json_de_invalid_830d7b9b_u(t_26.f_1, t_30);
}
}
}
r_58 = r_39;
} else {
let mut t_40: Arc<String>;
let mut t_41: u8;
let mut r_57: Tstrata_types_Result_0722baa9;
t_40 = k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_kf2e41016();
t_41 = __nm_seq(&*{t_26.f_0.clone()}, &*{t_40});
if (t_41) != 0 {
let mut r_52: Tstrata_types_Result_0722baa9;
{ let __nm_s = t_26.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_52 = k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_k1409a781();
}
_ => {
let mut t_43: Arc<String>;
t_43 = k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_keadd7577();
r_52 = k_strata_kernel_json_de_invalid_830d7b9b_u(t_26.f_1, t_43);
}
}
}
r_57 = r_52;
} else {
let mut t_53: Arc<String>;
let mut t_54: Arc<String>;
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
t_53 = k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_k461f5fcc();
t_54 = __nm_cat(t_53, &*{t_26.f_0});
t_55 = k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_kf0a4b72e();
t_56 = __nm_cat(t_54, &*{t_55});
r_57 = Tstrata_types_Result_0722baa9 { v: Arc::new(__nm_Tstrata_types_Result_0722baa9::C1(t_56)) };
}
r_58 = r_57;
}
r_59 = r_58;
} else {
r_59 = k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_kb6724c62();
}
r_60 = r_59;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_k4428fba5();
r_60 = k_strata_kernel_json_de_invalid_830d7b9b_u(a0, t_0);
}
}
}
return r_60;
}

fn k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_k1409a781__nm_init() -> Tstrata_types_Result_0722baa9 {
let mut t_0: Tstrata_types_UiLiveEvent;
t_0 = Tstrata_types_UiLiveEvent { v: Arc::new(__nm_Tstrata_types_UiLiveEvent::C1) };
return Tstrata_types_Result_0722baa9 { v: Arc::new(__nm_Tstrata_types_Result_0722baa9::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_k1409a781() -> Tstrata_types_Result_0722baa9 { __nm_konst(9263393969590446972u64, "k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_k1409a781", k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_k1409a781__nm_init) }

fn k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_k4428fba5__nm_init() -> Arc<String> {
return Arc::new(String::from("string or map"));
}

pub fn k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_k4428fba5() -> Arc<String> { __nm_konst(17941991832803264446u64, "k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_k4428fba5", k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_k4428fba5__nm_init) }

fn k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_k448a4dbb__nm_init() -> Tstrata_types_Result_0722baa9 {
let mut t_0: Tstrata_types_UiLiveEvent;
t_0 = Tstrata_types_UiLiveEvent { v: Arc::new(__nm_Tstrata_types_UiLiveEvent::C0) };
return Tstrata_types_Result_0722baa9 { v: Arc::new(__nm_Tstrata_types_Result_0722baa9::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_k448a4dbb() -> Tstrata_types_Result_0722baa9 { __nm_konst(7638779070094880781u64, "k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_k448a4dbb", k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_k448a4dbb__nm_init) }

fn k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_k461f5fcc__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown variant `"));
}

pub fn k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_k461f5fcc() -> Arc<String> { __nm_konst(17211518886006503071u64, "k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_k461f5fcc", k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_k461f5fcc__nm_init) }

fn k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_kb6724c62__nm_init() -> Tstrata_types_Result_0722baa9 {
return Tstrata_types_Result_0722baa9 { v: Arc::new(__nm_Tstrata_types_Result_0722baa9::C1(Arc::new(String::from("invalid value: map, expected map with a single key")))) };
}

pub fn k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_kb6724c62() -> Tstrata_types_Result_0722baa9 { __nm_konst(5831752300258017694u64, "k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_kb6724c62", k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_kb6724c62__nm_init) }

fn k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_keadd7577__nm_init() -> Arc<String> {
return Arc::new(String::from("unit"));
}

pub fn k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_keadd7577() -> Arc<String> { __nm_konst(10297363159630785665u64, "k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_keadd7577", k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_keadd7577__nm_init) }

fn k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_kf0a4b72e__nm_init() -> Arc<String> {
return Arc::new(String::from("`, expected `notice` or `session-ended`"));
}

pub fn k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_kf0a4b72e() -> Arc<String> { __nm_konst(5442826763728470582u64, "k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_kf0a4b72e", k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_kf0a4b72e__nm_init) }

fn k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_kf2e41016__nm_init() -> Arc<String> {
return Arc::new(String::from("session-ended"));
}

pub fn k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_kf2e41016() -> Arc<String> { __nm_konst(14015366054768244799u64, "k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_kf2e41016", k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_kf2e41016__nm_init) }

fn k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_kf7972ce1__nm_init() -> Arc<String> {
return Arc::new(String::from("notice"));
}

pub fn k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_kf7972ce1() -> Arc<String> { __nm_konst(4585429529957706767u64, "k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_kf7972ce1", k_strata_kernel_json_de_types_UiLiveEvent_d61e49a0_kf7972ce1__nm_init) }

pub fn k_strata_kernel_json_de_types_UiOption_0e207a3d(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_d7ce486a {
let mut r_93: Tstrata_types_Result_d7ce486a;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_93 = k_strata_kernel_json_de_types_UiOption_0e207a3d_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_38: Tstd_Map_3e2222ea;
v_38 = __f0.clone();
r_93 = k_strata_kernel_json_de_types_UiOption_0e207a3d_o1(v_38);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_UiOption_0e207a3d_k995eae24();
r_93 = k_strata_kernel_json_de_invalid_ebaca683_u(a0, t_0);
}
}
}
return r_93;
}

fn k_strata_kernel_json_de_types_UiOption_0e207a3d_k17a88c7f__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `value`")))) };
}

pub fn k_strata_kernel_json_de_types_UiOption_0e207a3d_k17a88c7f() -> Tstrata_types_Result_bf59562b { __nm_konst(4304717135572475662u64, "k_strata_kernel_json_de_types_UiOption_0e207a3d_k17a88c7f", k_strata_kernel_json_de_types_UiOption_0e207a3d_k17a88c7f__nm_init) }

fn k_strata_kernel_json_de_types_UiOption_0e207a3d_k1bda7201__nm_init() -> Arc<String> {
return Arc::new(String::from("value"));
}

pub fn k_strata_kernel_json_de_types_UiOption_0e207a3d_k1bda7201() -> Arc<String> { __nm_konst(12622077000737157273u64, "k_strata_kernel_json_de_types_UiOption_0e207a3d_k1bda7201", k_strata_kernel_json_de_types_UiOption_0e207a3d_k1bda7201__nm_init) }

fn k_strata_kernel_json_de_types_UiOption_0e207a3d_k23c8ba2e__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("invalid length 0, expected struct UiOption with 2 elements")))) };
}

pub fn k_strata_kernel_json_de_types_UiOption_0e207a3d_k23c8ba2e() -> Tstrata_types_Result_bf59562b { __nm_konst(1510030050343693282u64, "k_strata_kernel_json_de_types_UiOption_0e207a3d_k23c8ba2e", k_strata_kernel_json_de_types_UiOption_0e207a3d_k23c8ba2e__nm_init) }

fn k_strata_kernel_json_de_types_UiOption_0e207a3d_k30b7152a__nm_init() -> Arc<String> {
return Arc::new(String::from("label"));
}

pub fn k_strata_kernel_json_de_types_UiOption_0e207a3d_k30b7152a() -> Arc<String> { __nm_konst(11333384397894516409u64, "k_strata_kernel_json_de_types_UiOption_0e207a3d_k30b7152a", k_strata_kernel_json_de_types_UiOption_0e207a3d_k30b7152a__nm_init) }

fn k_strata_kernel_json_de_types_UiOption_0e207a3d_k3b1f7874__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_UiOption_0e207a3d_k3b1f7874() -> Tstd_Option_28373926 { __nm_konst(10983971949222828511u64, "k_strata_kernel_json_de_types_UiOption_0e207a3d_k3b1f7874", k_strata_kernel_json_de_types_UiOption_0e207a3d_k3b1f7874__nm_init) }

fn k_strata_kernel_json_de_types_UiOption_0e207a3d_k4d7e7943__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `label`")))) };
}

pub fn k_strata_kernel_json_de_types_UiOption_0e207a3d_k4d7e7943() -> Tstrata_types_Result_bf59562b { __nm_konst(8196541662922176046u64, "k_strata_kernel_json_de_types_UiOption_0e207a3d_k4d7e7943", k_strata_kernel_json_de_types_UiOption_0e207a3d_k4d7e7943__nm_init) }

fn k_strata_kernel_json_de_types_UiOption_0e207a3d_k6f315744__nm_init() -> Tstd_Option_f2e77094 {
return Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C0) };
}

pub fn k_strata_kernel_json_de_types_UiOption_0e207a3d_k6f315744() -> Tstd_Option_f2e77094 { __nm_konst(5518332984328230503u64, "k_strata_kernel_json_de_types_UiOption_0e207a3d_k6f315744", k_strata_kernel_json_de_types_UiOption_0e207a3d_k6f315744__nm_init) }

fn k_strata_kernel_json_de_types_UiOption_0e207a3d_k995eae24__nm_init() -> Arc<String> {
return Arc::new(String::from("struct UiOption"));
}

pub fn k_strata_kernel_json_de_types_UiOption_0e207a3d_k995eae24() -> Arc<String> { __nm_konst(5216471605319881131u64, "k_strata_kernel_json_de_types_UiOption_0e207a3d_k995eae24", k_strata_kernel_json_de_types_UiOption_0e207a3d_k995eae24__nm_init) }

fn k_strata_kernel_json_de_types_UiOption_0e207a3d_ka3dbf044__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_UiOption_0e207a3d_ka3dbf044() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(9844326253787697651u64, "k_strata_kernel_json_de_types_UiOption_0e207a3d_ka3dbf044", k_strata_kernel_json_de_types_UiOption_0e207a3d_ka3dbf044__nm_init) }

fn k_strata_kernel_json_de_types_UiOption_0e207a3d_kda8d7fbe__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_UiOption_0e207a3d_kda8d7fbe() -> Arc<String> { __nm_konst(13776614613379491707u64, "k_strata_kernel_json_de_types_UiOption_0e207a3d_kda8d7fbe", k_strata_kernel_json_de_types_UiOption_0e207a3d_kda8d7fbe__nm_init) }

fn k_strata_kernel_json_de_types_UiOption_0e207a3d_kf89cbb78__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_UiOption_0e207a3d_kf89cbb78() -> Arc<String> { __nm_konst(17542777489804100408u64, "k_strata_kernel_json_de_types_UiOption_0e207a3d_kf89cbb78", k_strata_kernel_json_de_types_UiOption_0e207a3d_kf89cbb78__nm_init) }

fn k_strata_kernel_json_de_types_UiOption_0e207a3d_kfacad20d__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("invalid length 1, expected struct UiOption with 2 elements")))) };
}

pub fn k_strata_kernel_json_de_types_UiOption_0e207a3d_kfacad20d() -> Tstrata_types_Result_bf59562b { __nm_konst(5501943960518559500u64, "k_strata_kernel_json_de_types_UiOption_0e207a3d_kfacad20d", k_strata_kernel_json_de_types_UiOption_0e207a3d_kfacad20d__nm_init) }

pub fn k_strata_kernel_json_de_types_UiOption_0e207a3d_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_d7ce486a {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_bf59562b;
let mut x_15: Tstrata_types_Result_bf59562b;
let mut r_37: Tstrata_types_Result_d7ce486a;
let mut r_93: Tstrata_types_Result_d7ce486a;
x_8 = __nm_bofu((((v_7.len() as u64)) as u128));
t_9 = Big::S(0i64);
t_10 = __nm_blt(t_9, x_8.clone());
if (t_10) != 0 {
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: Tstrata_types_Json;
t_11 = Big::S(0i64);
t_12 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_11.clone(), Big::S(0i64))) | (__nm_ble(t_12, t_11.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiOption", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_str_172dcb3a(t_13);
} else {
r_14 = k_strata_kernel_json_de_types_UiOption_0e207a3d_k23c8ba2e();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_16: Arc<String>;
let mut t_17: Big;
let mut t_18: u8;
let mut r_22: Tstrata_types_Result_bf59562b;
let mut x_23: Tstrata_types_Result_bf59562b;
let mut r_35: Tstrata_types_Result_d7ce486a;
v_16 = __f0;
t_17 = Big::S(1i64);
t_18 = __nm_blt(t_17, x_8.clone());
if (t_18) != 0 {
let mut t_19: Big;
let mut t_20: Big;
let mut t_21: Tstrata_types_Json;
t_19 = Big::S(1i64);
t_20 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_19.clone(), Big::S(0i64))) | (__nm_ble(t_20, t_19.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiOption", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_21 = {v_7}[__nm_ix(((__nm_btos(t_19)) as u64))].clone();
r_22 = k_strata_kernel_json_de_str_172dcb3a(t_21);
} else {
r_22 = k_strata_kernel_json_de_types_UiOption_0e207a3d_kfacad20d();
}
x_23 = r_22;
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_24: Arc<String>;
let mut t_25: Big;
let mut t_26: u8;
let mut r_33: Tstrata_types_Result_d7ce486a;
v_24 = __f0;
t_25 = Big::S(2i64);
t_26 = __nm_blt(t_25, x_8.clone());
if (t_26) != 0 {
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
t_27 = k_strata_kernel_json_de_types_UiOption_0e207a3d_kda8d7fbe();
t_28 = __nm_bdec(x_8);
t_29 = __nm_cat(t_27, &*{t_28});
t_30 = k_strata_kernel_json_de_types_UiOption_0e207a3d_kf89cbb78();
t_31 = __nm_cat(t_29, &*{t_30});
r_33 = Tstrata_types_Result_d7ce486a { v: Arc::new(__nm_Tstrata_types_Result_d7ce486a::C1(t_31)) };
} else {
let mut t_32: Tstrata_types_UiOption;
t_32 = Tstrata_types_UiOption { f_0: v_16, f_1: v_24 };
r_33 = Tstrata_types_Result_d7ce486a { v: Arc::new(__nm_Tstrata_types_Result_d7ce486a::C0(t_32)) };
}
r_35 = r_33;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_34: Arc<String>;
v_34 = __f0;
r_35 = Tstrata_types_Result_d7ce486a { v: Arc::new(__nm_Tstrata_types_Result_d7ce486a::C1(v_34)) };
}
_ => {
__nm_trap();
}
}
}
r_37 = r_35;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_36: Arc<String>;
v_36 = __f0;
r_37 = Tstrata_types_Result_d7ce486a { v: Arc::new(__nm_Tstrata_types_Result_d7ce486a::C1(v_36)) };
}
_ => {
__nm_trap();
}
}
}
r_93 = r_37;
return r_93;
}

pub fn k_strata_kernel_json_de_types_UiOption_0e207a3d_o1(mut v_38: Tstd_Map_3e2222ea) -> Tstrata_types_Result_d7ce486a {
let mut t_39: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_40: Arc<String>;
let mut t_41: Tstd_Option_3ee93bd4;
let mut r_44: Tstd_Option_f2e77094;
let mut x_45: Tstd_Option_f2e77094;
let mut t_46: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_47: Arc<String>;
let mut t_48: Tstd_Option_3ee93bd4;
let mut r_51: Tstd_Option_f2e77094;
let mut x_52: Tstd_Option_f2e77094;
let mut x_53: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_60: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_61: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_68: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_69: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_70: Tstd_Option_28373926;
let mut t_71: Tstd_Option_28373926;
let mut t_73: u64;
let mut t_74: u64;
let mut r_92: Tstrata_types_Result_d7ce486a;
let mut r_93: Tstrata_types_Result_d7ce486a;
t_39 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_40 = k_strata_kernel_json_de_types_UiOption_0e207a3d_k1bda7201();
t_41 = k_std_map_get_a108ffd7_u(t_39, v_38.clone(), t_40);
{ let __nm_s = t_41;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_44 = k_strata_kernel_json_de_types_UiOption_0e207a3d_k6f315744();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_42: Tstrata_types_Json;
let mut t_43: Tstrata_types_Result_bf59562b;
v_42 = __f0;
t_43 = k_strata_kernel_json_de_str_172dcb3a(v_42);
r_44 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_43)) };
}
_ => {
__nm_trap();
}
}
}
x_45 = r_44;
t_46 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_47 = k_strata_kernel_json_de_types_UiOption_0e207a3d_k30b7152a();
t_48 = k_std_map_get_a108ffd7_u(t_46, v_38, t_47);
{ let __nm_s = t_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_51 = k_strata_kernel_json_de_types_UiOption_0e207a3d_k6f315744();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_49: Tstrata_types_Json;
let mut t_50: Tstrata_types_Result_bf59562b;
v_49 = __f0;
t_50 = k_strata_kernel_json_de_str_172dcb3a(v_49);
r_51 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_50)) };
}
_ => {
__nm_trap();
}
}
}
x_52 = r_51;
x_53 = k_strata_kernel_json_de_types_UiOption_0e207a3d_ka3dbf044();
{ let __nm_s = x_45.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_60 = x_53;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_54: Tstrata_types_Result_bf59562b;
let mut r_59: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_54 = __f0.clone();
{ let __nm_s = v_54;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_59 = x_53;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Tstd_Tuple2_c93ae201;
v_56 = __f0;
t_57 = k_strata_kernel_json_de_types_UiOption_0e207a3d_k1bda7201();
t_58 = Tstd_Tuple2_c93ae201 { f_0: t_57, f_1: v_56 };
r_59 = { let mut __t = x_53; let __v = t_58; __nm_push("strata.kernel.json.de.types.UiOption", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_60 = r_59;
}
_ => {
__nm_trap();
}
}
}
x_61 = r_60;
{ let __nm_s = x_52.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_68 = x_61;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_62: Tstrata_types_Result_bf59562b;
let mut r_67: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_62 = __f0.clone();
{ let __nm_s = v_62;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_67 = x_61;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Tstd_Tuple2_c93ae201;
v_64 = __f0;
t_65 = k_strata_kernel_json_de_types_UiOption_0e207a3d_k30b7152a();
t_66 = Tstd_Tuple2_c93ae201 { f_0: t_65, f_1: v_64 };
r_67 = { let mut __t = x_61; let __v = t_66; __nm_push("strata.kernel.json.de.types.UiOption", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_68 = r_67;
}
_ => {
__nm_trap();
}
}
}
x_69 = r_68;
t_70 = k_strata_kernel_json_de_types_UiOption_0e207a3d_k3b1f7874();
t_71 = t_70;
t_73 = 0u64;
t_74 = (x_69.len() as u64);
'l_L_75: loop {
__nm_tick("strata.kernel.json.de.types.UiOption");
let mut t_72: Tstd_Tuple2_c93ae201;
let mut r_79: Tstd_Option_28373926;
if ((((t_73) >= (t_74)) as u8)) != 0 {
break 'l_L_75;
} else {
}
t_72 = x_69[__nm_ix(t_73)].clone();
{ let __nm_s = t_71.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_79 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_72)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_76: Tstd_Tuple2_c93ae201;
let mut t_77: u8;
let mut r_78: Tstd_Option_28373926;
v_76 = __f0.clone();
t_77 = __nm_slt(&*{t_72.f_0.clone()}, &*{v_76.f_0});
if (t_77) != 0 {
r_78 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_72)) };
} else {
r_78 = t_71;
}
r_79 = r_78;
}
_ => {
__nm_trap();
}
}
}
t_71 = r_79;
t_73 = (t_73).wrapping_add(1u64);
}
{ let __nm_s = t_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_81: Tstrata_types_Result_bf59562b;
let mut r_90: Tstrata_types_Result_d7ce486a;
{ let __nm_s = x_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_81 = k_strata_kernel_json_de_types_UiOption_0e207a3d_k17a88c7f();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_80: Tstrata_types_Result_bf59562b;
v_80 = __f0;
r_81 = v_80;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_81;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_82: Arc<String>;
let mut r_84: Tstrata_types_Result_bf59562b;
let mut r_88: Tstrata_types_Result_d7ce486a;
v_82 = __f0;
{ let __nm_s = x_52;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_84 = k_strata_kernel_json_de_types_UiOption_0e207a3d_k4d7e7943();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_83: Tstrata_types_Result_bf59562b;
v_83 = __f0;
r_84 = v_83;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_84;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_85: Arc<String>;
let mut t_86: Tstrata_types_UiOption;
v_85 = __f0;
t_86 = Tstrata_types_UiOption { f_0: v_82, f_1: v_85 };
r_88 = Tstrata_types_Result_d7ce486a { v: Arc::new(__nm_Tstrata_types_Result_d7ce486a::C0(t_86)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_87: Arc<String>;
v_87 = __f0;
r_88 = Tstrata_types_Result_d7ce486a { v: Arc::new(__nm_Tstrata_types_Result_d7ce486a::C1(v_87)) };
}
_ => {
__nm_trap();
}
}
}
r_90 = r_88;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_89: Arc<String>;
v_89 = __f0;
r_90 = Tstrata_types_Result_d7ce486a { v: Arc::new(__nm_Tstrata_types_Result_d7ce486a::C1(v_89)) };
}
_ => {
__nm_trap();
}
}
}
r_92 = r_90;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_91: Tstd_Tuple2_c93ae201;
v_91 = __f0;
r_92 = Tstrata_types_Result_d7ce486a { v: Arc::new(__nm_Tstrata_types_Result_d7ce486a::C1(v_91.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_93 = r_92;
return r_93;
}

pub fn k_strata_kernel_json_de_types_UiOutcome_a2487f97(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_edda9cb5 {
let mut r_97: Tstrata_types_Result_edda9cb5;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_97 = k_strata_kernel_json_de_types_UiOutcome_a2487f97_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_40: Tstd_Map_3e2222ea;
v_40 = __f0.clone();
r_97 = k_strata_kernel_json_de_types_UiOutcome_a2487f97_o1(v_40);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_UiOutcome_a2487f97_k6f95a8b3();
r_97 = k_strata_kernel_json_de_invalid_8aa7ddb8_u(a0, t_0);
}
}
}
return r_97;
}

fn k_strata_kernel_json_de_types_UiOutcome_a2487f97_k22b3da39__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_UiOutcome_a2487f97_k22b3da39() -> Tstd_Option_28373926 { __nm_konst(5744570017239791469u64, "k_strata_kernel_json_de_types_UiOutcome_a2487f97_k22b3da39", k_strata_kernel_json_de_types_UiOutcome_a2487f97_k22b3da39__nm_init) }

fn k_strata_kernel_json_de_types_UiOutcome_a2487f97_k43f7ce37__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_UiOutcome_a2487f97_k43f7ce37() -> Arc<String> { __nm_konst(9079906414385425435u64, "k_strata_kernel_json_de_types_UiOutcome_a2487f97_k43f7ce37", k_strata_kernel_json_de_types_UiOutcome_a2487f97_k43f7ce37__nm_init) }

fn k_strata_kernel_json_de_types_UiOutcome_a2487f97_k6f95a8b3__nm_init() -> Arc<String> {
return Arc::new(String::from("struct UiOutcome"));
}

pub fn k_strata_kernel_json_de_types_UiOutcome_a2487f97_k6f95a8b3() -> Arc<String> { __nm_konst(807380888256556991u64, "k_strata_kernel_json_de_types_UiOutcome_a2487f97_k6f95a8b3", k_strata_kernel_json_de_types_UiOutcome_a2487f97_k6f95a8b3__nm_init) }

fn k_strata_kernel_json_de_types_UiOutcome_a2487f97_k83024608__nm_init() -> Arc<String> {
return Arc::new(String::from("navigate"));
}

pub fn k_strata_kernel_json_de_types_UiOutcome_a2487f97_k83024608() -> Arc<String> { __nm_konst(9943847912606392920u64, "k_strata_kernel_json_de_types_UiOutcome_a2487f97_k83024608", k_strata_kernel_json_de_types_UiOutcome_a2487f97_k83024608__nm_init) }

fn k_strata_kernel_json_de_types_UiOutcome_a2487f97_k9b46be5f__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_UiOutcome_a2487f97_k9b46be5f() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(4318317866088222922u64, "k_strata_kernel_json_de_types_UiOutcome_a2487f97_k9b46be5f", k_strata_kernel_json_de_types_UiOutcome_a2487f97_k9b46be5f__nm_init) }

fn k_strata_kernel_json_de_types_UiOutcome_a2487f97_kc2edb0c5__nm_init() -> Tstrata_types_Result_d2fe202b {
let mut t_0: Tstd_Option_ac72a09a;
t_0 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
return Tstrata_types_Result_d2fe202b { v: Arc::new(__nm_Tstrata_types_Result_d2fe202b::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiOutcome_a2487f97_kc2edb0c5() -> Tstrata_types_Result_d2fe202b { __nm_konst(9356855801744833553u64, "k_strata_kernel_json_de_types_UiOutcome_a2487f97_kc2edb0c5", k_strata_kernel_json_de_types_UiOutcome_a2487f97_kc2edb0c5__nm_init) }

fn k_strata_kernel_json_de_types_UiOutcome_a2487f97_kc2f6cc46__nm_init() -> Tstd_Option_6afa7963 {
return Tstd_Option_6afa7963 { v: Arc::new(__nm_Tstd_Option_6afa7963::C0) };
}

pub fn k_strata_kernel_json_de_types_UiOutcome_a2487f97_kc2f6cc46() -> Tstd_Option_6afa7963 { __nm_konst(6112384137386803389u64, "k_strata_kernel_json_de_types_UiOutcome_a2487f97_kc2f6cc46", k_strata_kernel_json_de_types_UiOutcome_a2487f97_kc2f6cc46__nm_init) }

fn k_strata_kernel_json_de_types_UiOutcome_a2487f97_kcb9dbff9__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_UiOutcome_a2487f97_kcb9dbff9() -> Arc<String> { __nm_konst(14825542356502746763u64, "k_strata_kernel_json_de_types_UiOutcome_a2487f97_kcb9dbff9", k_strata_kernel_json_de_types_UiOutcome_a2487f97_kcb9dbff9__nm_init) }

fn k_strata_kernel_json_de_types_UiOutcome_a2487f97_kec024253__nm_init() -> Arc<String> {
return Arc::new(String::from("toast"));
}

pub fn k_strata_kernel_json_de_types_UiOutcome_a2487f97_kec024253() -> Arc<String> { __nm_konst(16994626991198945452u64, "k_strata_kernel_json_de_types_UiOutcome_a2487f97_kec024253", k_strata_kernel_json_de_types_UiOutcome_a2487f97_kec024253__nm_init) }

pub fn k_strata_kernel_json_de_types_UiOutcome_a2487f97_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_edda9cb5 {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_15: Tstrata_types_Result_d2fe202b;
let mut x_16: Tstrata_types_Result_d2fe202b;
let mut r_39: Tstrata_types_Result_edda9cb5;
let mut r_97: Tstrata_types_Result_edda9cb5;
x_8 = __nm_bofu((((v_7.len() as u64)) as u128));
t_9 = Big::S(0i64);
t_10 = __nm_blt(t_9, x_8.clone());
if (t_10) != 0 {
let mut t_11: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_12: Big;
let mut t_13: Big;
let mut t_14: Tstrata_types_Json;
t_11 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_12 = Big::S(0i64);
t_13 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_12.clone(), Big::S(0i64))) | (__nm_ble(t_13, t_12.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiOutcome", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_14 = v_7[__nm_ix(((__nm_btos(t_12)) as u64))].clone();
r_15 = k_strata_kernel_json_de_option_67999e6b_u(t_11, t_14);
} else {
r_15 = k_strata_kernel_json_de_types_UiOutcome_a2487f97_kc2edb0c5();
}
x_16 = r_15;
{ let __nm_s = x_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d2fe202b::C0(__f0) => {
let mut v_17: Tstd_Option_ac72a09a;
let mut t_18: Big;
let mut t_19: u8;
let mut r_24: Tstrata_types_Result_d2fe202b;
let mut x_25: Tstrata_types_Result_d2fe202b;
let mut r_37: Tstrata_types_Result_edda9cb5;
v_17 = __f0;
t_18 = Big::S(1i64);
t_19 = __nm_blt(t_18, x_8.clone());
if (t_19) != 0 {
let mut t_20: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_21: Big;
let mut t_22: Big;
let mut t_23: Tstrata_types_Json;
t_20 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_21 = Big::S(1i64);
t_22 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_21.clone(), Big::S(0i64))) | (__nm_ble(t_22, t_21.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiOutcome", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_23 = {v_7}[__nm_ix(((__nm_btos(t_21)) as u64))].clone();
r_24 = k_strata_kernel_json_de_option_67999e6b_u(t_20, t_23);
} else {
r_24 = k_strata_kernel_json_de_types_UiOutcome_a2487f97_kc2edb0c5();
}
x_25 = r_24;
{ let __nm_s = x_25;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d2fe202b::C0(__f0) => {
let mut v_26: Tstd_Option_ac72a09a;
let mut t_27: Big;
let mut t_28: u8;
let mut r_35: Tstrata_types_Result_edda9cb5;
v_26 = __f0;
t_27 = Big::S(2i64);
t_28 = __nm_blt(t_27, x_8.clone());
if (t_28) != 0 {
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
t_29 = k_strata_kernel_json_de_types_UiOutcome_a2487f97_kcb9dbff9();
t_30 = __nm_bdec(x_8);
t_31 = __nm_cat(t_29, &*{t_30});
t_32 = k_strata_kernel_json_de_types_UiOutcome_a2487f97_k43f7ce37();
t_33 = __nm_cat(t_31, &*{t_32});
r_35 = Tstrata_types_Result_edda9cb5 { v: Arc::new(__nm_Tstrata_types_Result_edda9cb5::C1(t_33)) };
} else {
let mut t_34: Tstrata_types_UiOutcome;
t_34 = Tstrata_types_UiOutcome { f_0: v_17, f_1: v_26 };
r_35 = Tstrata_types_Result_edda9cb5 { v: Arc::new(__nm_Tstrata_types_Result_edda9cb5::C0(t_34)) };
}
r_37 = r_35;
}
__nm_Tstrata_types_Result_d2fe202b::C1(__f0) => {
let mut v_36: Arc<String>;
v_36 = __f0;
r_37 = Tstrata_types_Result_edda9cb5 { v: Arc::new(__nm_Tstrata_types_Result_edda9cb5::C1(v_36)) };
}
_ => {
__nm_trap();
}
}
}
r_39 = r_37;
}
__nm_Tstrata_types_Result_d2fe202b::C1(__f0) => {
let mut v_38: Arc<String>;
v_38 = __f0;
r_39 = Tstrata_types_Result_edda9cb5 { v: Arc::new(__nm_Tstrata_types_Result_edda9cb5::C1(v_38)) };
}
_ => {
__nm_trap();
}
}
}
r_97 = r_39;
return r_97;
}

pub fn k_strata_kernel_json_de_types_UiOutcome_a2487f97_o1(mut v_40: Tstd_Map_3e2222ea) -> Tstrata_types_Result_edda9cb5 {
let mut t_41: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_42: Arc<String>;
let mut t_43: Tstd_Option_3ee93bd4;
let mut r_47: Tstd_Option_6afa7963;
let mut x_48: Tstd_Option_6afa7963;
let mut t_49: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_50: Arc<String>;
let mut t_51: Tstd_Option_3ee93bd4;
let mut r_55: Tstd_Option_6afa7963;
let mut x_56: Tstd_Option_6afa7963;
let mut x_57: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_64: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_65: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_72: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_73: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_74: Tstd_Option_28373926;
let mut t_75: Tstd_Option_28373926;
let mut t_77: u64;
let mut t_78: u64;
let mut r_96: Tstrata_types_Result_edda9cb5;
let mut r_97: Tstrata_types_Result_edda9cb5;
t_41 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_42 = k_strata_kernel_json_de_types_UiOutcome_a2487f97_kec024253();
t_43 = k_std_map_get_a108ffd7_u(t_41, v_40.clone(), t_42);
{ let __nm_s = t_43;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_47 = k_strata_kernel_json_de_types_UiOutcome_a2487f97_kc2f6cc46();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_44: Tstrata_types_Json;
let mut t_45: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_46: Tstrata_types_Result_d2fe202b;
v_44 = __f0;
t_45 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_46 = k_strata_kernel_json_de_option_67999e6b_u(t_45, v_44);
r_47 = Tstd_Option_6afa7963 { v: Arc::new(__nm_Tstd_Option_6afa7963::C1(t_46)) };
}
_ => {
__nm_trap();
}
}
}
x_48 = r_47;
t_49 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_50 = k_strata_kernel_json_de_types_UiOutcome_a2487f97_k83024608();
t_51 = k_std_map_get_a108ffd7_u(t_49, v_40, t_50);
{ let __nm_s = t_51;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_55 = k_strata_kernel_json_de_types_UiOutcome_a2487f97_kc2f6cc46();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_52: Tstrata_types_Json;
let mut t_53: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_54: Tstrata_types_Result_d2fe202b;
v_52 = __f0;
t_53 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_54 = k_strata_kernel_json_de_option_67999e6b_u(t_53, v_52);
r_55 = Tstd_Option_6afa7963 { v: Arc::new(__nm_Tstd_Option_6afa7963::C1(t_54)) };
}
_ => {
__nm_trap();
}
}
}
x_56 = r_55;
x_57 = k_strata_kernel_json_de_types_UiOutcome_a2487f97_k9b46be5f();
{ let __nm_s = x_48.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6afa7963::C0 => {
r_64 = x_57;
}
__nm_Tstd_Option_6afa7963::C1(__f0) => {
let mut v_58: Tstrata_types_Result_d2fe202b;
let mut r_63: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_58 = __f0.clone();
{ let __nm_s = v_58;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d2fe202b::C0(__f0) => {
r_63 = x_57;
}
__nm_Tstrata_types_Result_d2fe202b::C1(__f0) => {
let mut v_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Tstd_Tuple2_c93ae201;
v_60 = __f0;
t_61 = k_strata_kernel_json_de_types_UiOutcome_a2487f97_kec024253();
t_62 = Tstd_Tuple2_c93ae201 { f_0: t_61, f_1: v_60 };
r_63 = { let mut __t = x_57; let __v = t_62; __nm_push("strata.kernel.json.de.types.UiOutcome", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_64 = r_63;
}
_ => {
__nm_trap();
}
}
}
x_65 = r_64;
{ let __nm_s = x_56.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6afa7963::C0 => {
r_72 = x_65;
}
__nm_Tstd_Option_6afa7963::C1(__f0) => {
let mut v_66: Tstrata_types_Result_d2fe202b;
let mut r_71: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_66 = __f0.clone();
{ let __nm_s = v_66;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d2fe202b::C0(__f0) => {
r_71 = x_65;
}
__nm_Tstrata_types_Result_d2fe202b::C1(__f0) => {
let mut v_68: Arc<String>;
let mut t_69: Arc<String>;
let mut t_70: Tstd_Tuple2_c93ae201;
v_68 = __f0;
t_69 = k_strata_kernel_json_de_types_UiOutcome_a2487f97_k83024608();
t_70 = Tstd_Tuple2_c93ae201 { f_0: t_69, f_1: v_68 };
r_71 = { let mut __t = x_65; let __v = t_70; __nm_push("strata.kernel.json.de.types.UiOutcome", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_72 = r_71;
}
_ => {
__nm_trap();
}
}
}
x_73 = r_72;
t_74 = k_strata_kernel_json_de_types_UiOutcome_a2487f97_k22b3da39();
t_75 = t_74;
t_77 = 0u64;
t_78 = (x_73.len() as u64);
'l_L_79: loop {
__nm_tick("strata.kernel.json.de.types.UiOutcome");
let mut t_76: Tstd_Tuple2_c93ae201;
let mut r_83: Tstd_Option_28373926;
if ((((t_77) >= (t_78)) as u8)) != 0 {
break 'l_L_79;
} else {
}
t_76 = x_73[__nm_ix(t_77)].clone();
{ let __nm_s = t_75.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_83 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_76)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_80: Tstd_Tuple2_c93ae201;
let mut t_81: u8;
let mut r_82: Tstd_Option_28373926;
v_80 = __f0.clone();
t_81 = __nm_slt(&*{t_76.f_0.clone()}, &*{v_80.f_0});
if (t_81) != 0 {
r_82 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_76)) };
} else {
r_82 = t_75;
}
r_83 = r_82;
}
_ => {
__nm_trap();
}
}
}
t_75 = r_83;
t_77 = (t_77).wrapping_add(1u64);
}
{ let __nm_s = t_75;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_85: Tstrata_types_Result_d2fe202b;
let mut r_94: Tstrata_types_Result_edda9cb5;
{ let __nm_s = x_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6afa7963::C0 => {
r_85 = k_strata_kernel_json_de_types_UiOutcome_a2487f97_kc2edb0c5();
}
__nm_Tstd_Option_6afa7963::C1(__f0) => {
let mut v_84: Tstrata_types_Result_d2fe202b;
v_84 = __f0;
r_85 = v_84;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_85;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d2fe202b::C0(__f0) => {
let mut v_86: Tstd_Option_ac72a09a;
let mut r_88: Tstrata_types_Result_d2fe202b;
let mut r_92: Tstrata_types_Result_edda9cb5;
v_86 = __f0;
{ let __nm_s = x_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6afa7963::C0 => {
r_88 = k_strata_kernel_json_de_types_UiOutcome_a2487f97_kc2edb0c5();
}
__nm_Tstd_Option_6afa7963::C1(__f0) => {
let mut v_87: Tstrata_types_Result_d2fe202b;
v_87 = __f0;
r_88 = v_87;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_88;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d2fe202b::C0(__f0) => {
let mut v_89: Tstd_Option_ac72a09a;
let mut t_90: Tstrata_types_UiOutcome;
v_89 = __f0;
t_90 = Tstrata_types_UiOutcome { f_0: v_86, f_1: v_89 };
r_92 = Tstrata_types_Result_edda9cb5 { v: Arc::new(__nm_Tstrata_types_Result_edda9cb5::C0(t_90)) };
}
__nm_Tstrata_types_Result_d2fe202b::C1(__f0) => {
let mut v_91: Arc<String>;
v_91 = __f0;
r_92 = Tstrata_types_Result_edda9cb5 { v: Arc::new(__nm_Tstrata_types_Result_edda9cb5::C1(v_91)) };
}
_ => {
__nm_trap();
}
}
}
r_94 = r_92;
}
__nm_Tstrata_types_Result_d2fe202b::C1(__f0) => {
let mut v_93: Arc<String>;
v_93 = __f0;
r_94 = Tstrata_types_Result_edda9cb5 { v: Arc::new(__nm_Tstrata_types_Result_edda9cb5::C1(v_93)) };
}
_ => {
__nm_trap();
}
}
}
r_96 = r_94;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_95: Tstd_Tuple2_c93ae201;
v_95 = __f0;
r_96 = Tstrata_types_Result_edda9cb5 { v: Arc::new(__nm_Tstrata_types_Result_edda9cb5::C1(v_95.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_97 = r_96;
return r_97;
}

pub fn k_strata_kernel_json_de_types_UiPresentati_c04ff6d8(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_aabfe193 {
let mut r_133: Tstrata_types_Result_aabfe193;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_133 = k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_53: Tstd_Map_3e2222ea;
v_53 = __f0.clone();
r_133 = k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_o1(v_53);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_ke4012e87();
r_133 = k_strata_kernel_json_de_invalid_a24c2a7d_u(a0, t_0);
}
}
}
return r_133;
}

fn k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_k10cbf89a__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_k10cbf89a() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(1911824438692866306u64, "k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_k10cbf89a", k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_k10cbf89a__nm_init) }

fn k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_k2aa0bcb8__nm_init() -> Arc<String> {
return Arc::new(String::from("object"));
}

pub fn k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_k2aa0bcb8() -> Arc<String> { __nm_konst(12176618698012760092u64, "k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_k2aa0bcb8", k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_k2aa0bcb8__nm_init) }

fn k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_k4bac0ff3__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_k4bac0ff3() -> Arc<String> { __nm_konst(10789350740435114069u64, "k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_k4bac0ff3", k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_k4bac0ff3__nm_init) }

fn k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_k51528e82__nm_init() -> Tstrata_types_Result_b458f903 {
return Tstrata_types_Result_b458f903 { v: Arc::new(__nm_Tstrata_types_Result_b458f903::C1(Arc::new(String::from("missing field `object`")))) };
}

pub fn k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_k51528e82() -> Tstrata_types_Result_b458f903 { __nm_konst(5399215960123833800u64, "k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_k51528e82", k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_k51528e82__nm_init) }

fn k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_k6695c300__nm_init() -> Tstd_Option_cd06b2a2 {
return Tstd_Option_cd06b2a2 { v: Arc::new(__nm_Tstd_Option_cd06b2a2::C0) };
}

pub fn k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_k6695c300() -> Tstd_Option_cd06b2a2 { __nm_konst(6438507223262604186u64, "k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_k6695c300", k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_k6695c300__nm_init) }

fn k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_k91d2d18c__nm_init() -> Tstrata_types_Result_624b555c {
return Tstrata_types_Result_624b555c { v: Arc::new(__nm_Tstrata_types_Result_624b555c::C1(Arc::new(String::from("invalid length 2, expected struct UiPresentation with 3 elements")))) };
}

pub fn k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_k91d2d18c() -> Tstrata_types_Result_624b555c { __nm_konst(15929734543884295829u64, "k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_k91d2d18c", k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_k91d2d18c__nm_init) }

fn k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_ka5c26390__nm_init() -> Tstd_Option_6287af5a {
return Tstd_Option_6287af5a { v: Arc::new(__nm_Tstd_Option_6287af5a::C0) };
}

pub fn k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_ka5c26390() -> Tstd_Option_6287af5a { __nm_konst(18151111125074010360u64, "k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_ka5c26390", k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_ka5c26390__nm_init) }

fn k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_kb8e282f9__nm_init() -> Tstrata_types_Result_af9d5fe1 {
let mut t_0: Tstd_Option_e67dac91;
t_0 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
return Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_kb8e282f9() -> Tstrata_types_Result_af9d5fe1 { __nm_konst(3574843402196822881u64, "k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_kb8e282f9", k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_kb8e282f9__nm_init) }

fn k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_kc711fed4__nm_init() -> Tstrata_types_Result_624b555c {
return Tstrata_types_Result_624b555c { v: Arc::new(__nm_Tstrata_types_Result_624b555c::C1(Arc::new(String::from("missing field `fields`")))) };
}

pub fn k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_kc711fed4() -> Tstrata_types_Result_624b555c { __nm_konst(7067156331120723785u64, "k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_kc711fed4", k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_kc711fed4__nm_init) }

fn k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_kc9a614b1__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_kc9a614b1() -> Arc<String> { __nm_konst(11930278996478973109u64, "k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_kc9a614b1", k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_kc9a614b1__nm_init) }

fn k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_ke4012e87__nm_init() -> Arc<String> {
return Arc::new(String::from("struct UiPresentation"));
}

pub fn k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_ke4012e87() -> Arc<String> { __nm_konst(8556357293695587370u64, "k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_ke4012e87", k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_ke4012e87__nm_init) }

fn k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_ke5f36f49__nm_init() -> Tstd_Option_4c01ebde {
return Tstd_Option_4c01ebde { v: Arc::new(__nm_Tstd_Option_4c01ebde::C0) };
}

pub fn k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_ke5f36f49() -> Tstd_Option_4c01ebde { __nm_konst(4609946174052546022u64, "k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_ke5f36f49", k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_ke5f36f49__nm_init) }

fn k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_kfbf3802e__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_kfbf3802e() -> Tstd_Option_28373926 { __nm_konst(17982021027039172361u64, "k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_kfbf3802e", k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_kfbf3802e__nm_init) }

fn k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_kfcdfdabb__nm_init() -> Arc<String> {
return Arc::new(String::from("title"));
}

pub fn k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_kfcdfdabb() -> Arc<String> { __nm_konst(880779145368591155u64, "k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_kfcdfdabb", k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_kfcdfdabb__nm_init) }

fn k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_kfcf5335b__nm_init() -> Arc<String> {
return Arc::new(String::from("fields"));
}

pub fn k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_kfcf5335b() -> Arc<String> { __nm_konst(77920817775053298u64, "k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_kfcf5335b", k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_kfcf5335b__nm_init) }

fn k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_kfd3b29d0__nm_init() -> Tstrata_types_Result_b458f903 {
return Tstrata_types_Result_b458f903 { v: Arc::new(__nm_Tstrata_types_Result_b458f903::C1(Arc::new(String::from("invalid length 0, expected struct UiPresentation with 3 elements")))) };
}

pub fn k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_kfd3b29d0() -> Tstrata_types_Result_b458f903 { __nm_konst(14645120676109457856u64, "k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_kfd3b29d0", k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_kfd3b29d0__nm_init) }

pub fn k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_aabfe193 {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_b458f903;
let mut x_15: Tstrata_types_Result_b458f903;
let mut r_52: Tstrata_types_Result_aabfe193;
let mut r_133: Tstrata_types_Result_aabfe193;
x_8 = __nm_bofu((((v_7.len() as u64)) as u128));
t_9 = Big::S(0i64);
t_10 = __nm_blt(t_9, x_8.clone());
if (t_10) != 0 {
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: Tstrata_types_Json;
t_11 = Big::S(0i64);
t_12 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_11.clone(), Big::S(0i64))) | (__nm_ble(t_12, t_11.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiPresentation", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_types_ObjectTypeId_8f337c83(t_13);
} else {
r_14 = k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_kfd3b29d0();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
let mut v_16: Tstrata_types_ObjectTypeId;
let mut t_17: Big;
let mut t_18: u8;
let mut r_23: Tstrata_types_Result_af9d5fe1;
let mut x_24: Tstrata_types_Result_af9d5fe1;
let mut r_50: Tstrata_types_Result_aabfe193;
v_16 = __f0;
t_17 = Big::S(1i64);
t_18 = __nm_blt(t_17, x_8.clone());
if (t_18) != 0 {
let mut t_19: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_20: Big;
let mut t_21: Big;
let mut t_22: Tstrata_types_Json;
t_19 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_20 = Big::S(1i64);
t_21 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_20.clone(), Big::S(0i64))) | (__nm_ble(t_21, t_20.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiPresentation", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_22 = v_7[__nm_ix(((__nm_btos(t_20)) as u64))].clone();
r_23 = k_strata_kernel_json_de_option_4b37a427_u(t_19, t_22);
} else {
r_23 = k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_kb8e282f9();
}
x_24 = r_23;
{ let __nm_s = x_24;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
let mut v_25: Tstd_Option_e67dac91;
let mut t_26: Big;
let mut t_27: u8;
let mut r_35: Tstrata_types_Result_624b555c;
let mut x_36: Tstrata_types_Result_624b555c;
let mut r_48: Tstrata_types_Result_aabfe193;
v_25 = __f0;
t_26 = Big::S(2i64);
t_27 = __nm_blt(t_26, x_8.clone());
if (t_27) != 0 {
let mut t_28: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_29: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_30: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_fda84735>;
let mut t_31: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_db53df62>;
let mut t_32: Big;
let mut t_33: Big;
let mut t_34: Tstrata_types_Json;
t_28 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_29 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_30 = k_strata_kernel_json_de_key_10c22a05(t_29);
t_31 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_db53df62 { k_strata_kernel_json_de_types_UiFieldDispl_09fef45a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_db53df62>) };
t_32 = Big::S(2i64);
t_33 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_32.clone(), Big::S(0i64))) | (__nm_ble(t_33, t_32.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiPresentation", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_34 = {v_7}[__nm_ix(((__nm_btos(t_32)) as u64))].clone();
r_35 = k_strata_kernel_json_de_map_6d2ffb2a_u(t_28, t_30, t_31, t_34);
} else {
r_35 = k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_k91d2d18c();
}
x_36 = r_35;
{ let __nm_s = x_36;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_624b555c::C0(__f0) => {
let mut v_37: Tstd_Map_b6eb4a85;
let mut t_38: Big;
let mut t_39: u8;
let mut r_46: Tstrata_types_Result_aabfe193;
v_37 = __f0;
t_38 = Big::S(3i64);
t_39 = __nm_blt(t_38, x_8.clone());
if (t_39) != 0 {
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
t_40 = k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_k4bac0ff3();
t_41 = __nm_bdec(x_8);
t_42 = __nm_cat(t_40, &*{t_41});
t_43 = k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_kc9a614b1();
t_44 = __nm_cat(t_42, &*{t_43});
r_46 = Tstrata_types_Result_aabfe193 { v: Arc::new(__nm_Tstrata_types_Result_aabfe193::C1(t_44)) };
} else {
let mut t_45: Tstrata_types_UiPresentation;
t_45 = Tstrata_types_UiPresentation { f_0: v_16, f_1: v_25, f_2: v_37 };
r_46 = Tstrata_types_Result_aabfe193 { v: Arc::new(__nm_Tstrata_types_Result_aabfe193::C0(t_45)) };
}
r_48 = r_46;
}
__nm_Tstrata_types_Result_624b555c::C1(__f0) => {
let mut v_47: Arc<String>;
v_47 = __f0;
r_48 = Tstrata_types_Result_aabfe193 { v: Arc::new(__nm_Tstrata_types_Result_aabfe193::C1(v_47)) };
}
_ => {
__nm_trap();
}
}
}
r_50 = r_48;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_49: Arc<String>;
v_49 = __f0;
r_50 = Tstrata_types_Result_aabfe193 { v: Arc::new(__nm_Tstrata_types_Result_aabfe193::C1(v_49)) };
}
_ => {
__nm_trap();
}
}
}
r_52 = r_50;
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_51: Arc<String>;
v_51 = __f0;
r_52 = Tstrata_types_Result_aabfe193 { v: Arc::new(__nm_Tstrata_types_Result_aabfe193::C1(v_51)) };
}
_ => {
__nm_trap();
}
}
}
r_133 = r_52;
return r_133;
}

pub fn k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_o1(mut v_53: Tstd_Map_3e2222ea) -> Tstrata_types_Result_aabfe193 {
let mut t_54: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_55: Arc<String>;
let mut t_56: Tstd_Option_3ee93bd4;
let mut r_59: Tstd_Option_6287af5a;
let mut x_60: Tstd_Option_6287af5a;
let mut t_61: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_62: Arc<String>;
let mut t_63: Tstd_Option_3ee93bd4;
let mut r_67: Tstd_Option_cd06b2a2;
let mut x_68: Tstd_Option_cd06b2a2;
let mut t_69: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_70: Arc<String>;
let mut t_71: Tstd_Option_3ee93bd4;
let mut r_78: Tstd_Option_4c01ebde;
let mut x_79: Tstd_Option_4c01ebde;
let mut x_80: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_87: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_88: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_95: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_96: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_103: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_104: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_105: Tstd_Option_28373926;
let mut t_106: Tstd_Option_28373926;
let mut t_108: u64;
let mut t_109: u64;
let mut r_132: Tstrata_types_Result_aabfe193;
let mut r_133: Tstrata_types_Result_aabfe193;
t_54 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_55 = k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_k2aa0bcb8();
t_56 = k_std_map_get_a108ffd7_u(t_54, v_53.clone(), t_55);
{ let __nm_s = t_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_59 = k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_ka5c26390();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_57: Tstrata_types_Json;
let mut t_58: Tstrata_types_Result_b458f903;
v_57 = __f0;
t_58 = k_strata_kernel_json_de_types_ObjectTypeId_8f337c83(v_57);
r_59 = Tstd_Option_6287af5a { v: Arc::new(__nm_Tstd_Option_6287af5a::C1(t_58)) };
}
_ => {
__nm_trap();
}
}
}
x_60 = r_59;
t_61 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_62 = k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_kfcdfdabb();
t_63 = k_std_map_get_a108ffd7_u(t_61, v_53.clone(), t_62);
{ let __nm_s = t_63;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_67 = k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_k6695c300();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_64: Tstrata_types_Json;
let mut t_65: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_66: Tstrata_types_Result_af9d5fe1;
v_64 = __f0;
t_65 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_66 = k_strata_kernel_json_de_option_4b37a427_u(t_65, v_64);
r_67 = Tstd_Option_cd06b2a2 { v: Arc::new(__nm_Tstd_Option_cd06b2a2::C1(t_66)) };
}
_ => {
__nm_trap();
}
}
}
x_68 = r_67;
t_69 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_70 = k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_kfcf5335b();
t_71 = k_std_map_get_a108ffd7_u(t_69, v_53, t_70);
{ let __nm_s = t_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_78 = k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_ke5f36f49();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_72: Tstrata_types_Json;
let mut t_73: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_74: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_75: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_fda84735>;
let mut t_76: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_db53df62>;
let mut t_77: Tstrata_types_Result_624b555c;
v_72 = __f0;
t_73 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_74 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_75 = k_strata_kernel_json_de_key_10c22a05(t_74);
t_76 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_db53df62 { k_strata_kernel_json_de_types_UiFieldDispl_09fef45a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_db53df62>) };
t_77 = k_strata_kernel_json_de_map_6d2ffb2a_u(t_73, t_75, t_76, v_72);
r_78 = Tstd_Option_4c01ebde { v: Arc::new(__nm_Tstd_Option_4c01ebde::C1(t_77)) };
}
_ => {
__nm_trap();
}
}
}
x_79 = r_78;
x_80 = k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_k10cbf89a();
{ let __nm_s = x_60.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6287af5a::C0 => {
r_87 = x_80;
}
__nm_Tstd_Option_6287af5a::C1(__f0) => {
let mut v_81: Tstrata_types_Result_b458f903;
let mut r_86: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_81 = __f0.clone();
{ let __nm_s = v_81;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
r_86 = x_80;
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_83: Arc<String>;
let mut t_84: Arc<String>;
let mut t_85: Tstd_Tuple2_c93ae201;
v_83 = __f0;
t_84 = k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_k2aa0bcb8();
t_85 = Tstd_Tuple2_c93ae201 { f_0: t_84, f_1: v_83 };
r_86 = { let mut __t = x_80; let __v = t_85; __nm_push("strata.kernel.json.de.types.UiPresentation", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_87 = r_86;
}
_ => {
__nm_trap();
}
}
}
x_88 = r_87;
{ let __nm_s = x_68.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cd06b2a2::C0 => {
r_95 = x_88;
}
__nm_Tstd_Option_cd06b2a2::C1(__f0) => {
let mut v_89: Tstrata_types_Result_af9d5fe1;
let mut r_94: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_89 = __f0.clone();
{ let __nm_s = v_89;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
r_94 = x_88;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_91: Arc<String>;
let mut t_92: Arc<String>;
let mut t_93: Tstd_Tuple2_c93ae201;
v_91 = __f0;
t_92 = k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_kfcdfdabb();
t_93 = Tstd_Tuple2_c93ae201 { f_0: t_92, f_1: v_91 };
r_94 = { let mut __t = x_88; let __v = t_93; __nm_push("strata.kernel.json.de.types.UiPresentation", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_95 = r_94;
}
_ => {
__nm_trap();
}
}
}
x_96 = r_95;
{ let __nm_s = x_79.clone();
match &*__nm_s.v {
__nm_Tstd_Option_4c01ebde::C0 => {
r_103 = x_96;
}
__nm_Tstd_Option_4c01ebde::C1(__f0) => {
let mut v_97: Tstrata_types_Result_624b555c;
let mut r_102: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_97 = __f0.clone();
{ let __nm_s = v_97;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_624b555c::C0(__f0) => {
r_102 = x_96;
}
__nm_Tstrata_types_Result_624b555c::C1(__f0) => {
let mut v_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: Tstd_Tuple2_c93ae201;
v_99 = __f0;
t_100 = k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_kfcf5335b();
t_101 = Tstd_Tuple2_c93ae201 { f_0: t_100, f_1: v_99 };
r_102 = { let mut __t = x_96; let __v = t_101; __nm_push("strata.kernel.json.de.types.UiPresentation", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_103 = r_102;
}
_ => {
__nm_trap();
}
}
}
x_104 = r_103;
t_105 = k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_kfbf3802e();
t_106 = t_105;
t_108 = 0u64;
t_109 = (x_104.len() as u64);
'l_L_110: loop {
__nm_tick("strata.kernel.json.de.types.UiPresentation");
let mut t_107: Tstd_Tuple2_c93ae201;
let mut r_114: Tstd_Option_28373926;
if ((((t_108) >= (t_109)) as u8)) != 0 {
break 'l_L_110;
} else {
}
t_107 = x_104[__nm_ix(t_108)].clone();
{ let __nm_s = t_106.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_114 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_107)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_111: Tstd_Tuple2_c93ae201;
let mut t_112: u8;
let mut r_113: Tstd_Option_28373926;
v_111 = __f0.clone();
t_112 = __nm_slt(&*{t_107.f_0.clone()}, &*{v_111.f_0});
if (t_112) != 0 {
r_113 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_107)) };
} else {
r_113 = t_106;
}
r_114 = r_113;
}
_ => {
__nm_trap();
}
}
}
t_106 = r_114;
t_108 = (t_108).wrapping_add(1u64);
}
{ let __nm_s = t_106;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_116: Tstrata_types_Result_b458f903;
let mut r_130: Tstrata_types_Result_aabfe193;
{ let __nm_s = x_60;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6287af5a::C0 => {
r_116 = k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_k51528e82();
}
__nm_Tstd_Option_6287af5a::C1(__f0) => {
let mut v_115: Tstrata_types_Result_b458f903;
v_115 = __f0;
r_116 = v_115;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_116;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
let mut v_117: Tstrata_types_ObjectTypeId;
let mut r_119: Tstrata_types_Result_af9d5fe1;
let mut r_128: Tstrata_types_Result_aabfe193;
v_117 = __f0;
{ let __nm_s = x_68;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cd06b2a2::C0 => {
r_119 = k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_kb8e282f9();
}
__nm_Tstd_Option_cd06b2a2::C1(__f0) => {
let mut v_118: Tstrata_types_Result_af9d5fe1;
v_118 = __f0;
r_119 = v_118;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_119;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
let mut v_120: Tstd_Option_e67dac91;
let mut r_122: Tstrata_types_Result_624b555c;
let mut r_126: Tstrata_types_Result_aabfe193;
v_120 = __f0;
{ let __nm_s = x_79;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4c01ebde::C0 => {
r_122 = k_strata_kernel_json_de_types_UiPresentati_c04ff6d8_kc711fed4();
}
__nm_Tstd_Option_4c01ebde::C1(__f0) => {
let mut v_121: Tstrata_types_Result_624b555c;
v_121 = __f0;
r_122 = v_121;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_122;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_624b555c::C0(__f0) => {
let mut v_123: Tstd_Map_b6eb4a85;
let mut t_124: Tstrata_types_UiPresentation;
v_123 = __f0;
t_124 = Tstrata_types_UiPresentation { f_0: v_117, f_1: v_120, f_2: v_123 };
r_126 = Tstrata_types_Result_aabfe193 { v: Arc::new(__nm_Tstrata_types_Result_aabfe193::C0(t_124)) };
}
__nm_Tstrata_types_Result_624b555c::C1(__f0) => {
let mut v_125: Arc<String>;
v_125 = __f0;
r_126 = Tstrata_types_Result_aabfe193 { v: Arc::new(__nm_Tstrata_types_Result_aabfe193::C1(v_125)) };
}
_ => {
__nm_trap();
}
}
}
r_128 = r_126;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_127: Arc<String>;
v_127 = __f0;
r_128 = Tstrata_types_Result_aabfe193 { v: Arc::new(__nm_Tstrata_types_Result_aabfe193::C1(v_127)) };
}
_ => {
__nm_trap();
}
}
}
r_130 = r_128;
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_129: Arc<String>;
v_129 = __f0;
r_130 = Tstrata_types_Result_aabfe193 { v: Arc::new(__nm_Tstrata_types_Result_aabfe193::C1(v_129)) };
}
_ => {
__nm_trap();
}
}
}
r_132 = r_130;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_131: Tstd_Tuple2_c93ae201;
v_131 = __f0;
r_132 = Tstrata_types_Result_aabfe193 { v: Arc::new(__nm_Tstrata_types_Result_aabfe193::C1(v_131.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_133 = r_132;
return r_133;
}

pub fn k_strata_kernel_json_de_types_UiWhenRefuse_15747f61(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_66686e78 {
let mut r_60: Tstrata_types_Result_66686e78;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_5: Arc<String>;
let mut x_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: u8;
let mut r_16: Tstrata_types_Result_66686e78;
v_5 = __f0.clone();
x_6 = v_5;
t_7 = k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_k62cb7cc5();
t_8 = __nm_seq(&*{x_6.clone()}, &*{t_7});
if (t_8) != 0 {
r_16 = k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_kadd4e751();
} else {
let mut t_9: Arc<String>;
let mut t_10: u8;
let mut r_15: Tstrata_types_Result_66686e78;
t_9 = k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_kd005d359();
t_10 = __nm_seq(&*{x_6.clone()}, &*{t_9});
if (t_10) != 0 {
r_15 = k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_k171438f9();
} else {
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
t_11 = k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_kf82d8fe8();
t_12 = __nm_cat(t_11, &*{x_6});
t_13 = k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_kff3ce209();
t_14 = __nm_cat(t_12, &*{t_13});
r_15 = Tstrata_types_Result_66686e78 { v: Arc::new(__nm_Tstrata_types_Result_66686e78::C1(t_14)) };
}
r_16 = r_15;
}
r_60 = r_16;
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_19: Tstd_Map_3e2222ea;
let mut t_20: Big;
let mut t_21: Big;
let mut t_22: u8;
let mut r_59: Tstrata_types_Result_66686e78;
v_19 = __f0.clone();
t_20 = k_std_map_size_a9803e75(v_19.clone());
t_21 = Big::S(1i64);
t_22 = __nm_beq(t_20, t_21);
if (t_22) != 0 {
let mut t_23: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_24: Big;
let mut t_25: Big;
let mut t_26: Tstd_Tuple2_10f8778a;
let mut t_27: Arc<String>;
let mut t_28: u8;
let mut r_58: Tstrata_types_Result_66686e78;
t_23 = k_std_map_entries_cdcfb600(v_19);
t_24 = Big::S(0i64);
t_25 = __nm_bofu((((t_23.len() as u64)) as u128));
if (((__nm_blt(t_24.clone(), Big::S(0i64))) | (__nm_ble(t_25, t_24.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiWhenRefused", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_26 = {t_23}[__nm_ix(((__nm_btos(t_24)) as u64))].clone();
t_27 = k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_k62cb7cc5();
t_28 = __nm_seq(&*{t_26.f_0.clone()}, &*{t_27});
if (t_28) != 0 {
let mut r_39: Tstrata_types_Result_66686e78;
{ let __nm_s = t_26.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_39 = k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_kadd4e751();
}
_ => {
let mut t_30: Arc<String>;
t_30 = k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_k2e63799f();
r_39 = k_strata_kernel_json_de_invalid_ba349d73_u(t_26.f_1, t_30);
}
}
}
r_58 = r_39;
} else {
let mut t_40: Arc<String>;
let mut t_41: u8;
let mut r_57: Tstrata_types_Result_66686e78;
t_40 = k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_kd005d359();
t_41 = __nm_seq(&*{t_26.f_0.clone()}, &*{t_40});
if (t_41) != 0 {
let mut r_52: Tstrata_types_Result_66686e78;
{ let __nm_s = t_26.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_52 = k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_k171438f9();
}
_ => {
let mut t_43: Arc<String>;
t_43 = k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_k2e63799f();
r_52 = k_strata_kernel_json_de_invalid_ba349d73_u(t_26.f_1, t_43);
}
}
}
r_57 = r_52;
} else {
let mut t_53: Arc<String>;
let mut t_54: Arc<String>;
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
t_53 = k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_kf82d8fe8();
t_54 = __nm_cat(t_53, &*{t_26.f_0});
t_55 = k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_kff3ce209();
t_56 = __nm_cat(t_54, &*{t_55});
r_57 = Tstrata_types_Result_66686e78 { v: Arc::new(__nm_Tstrata_types_Result_66686e78::C1(t_56)) };
}
r_58 = r_57;
}
r_59 = r_58;
} else {
r_59 = k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_k510feb27();
}
r_60 = r_59;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_k574ca46c();
r_60 = k_strata_kernel_json_de_invalid_ba349d73_u(a0, t_0);
}
}
}
return r_60;
}

fn k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_k171438f9__nm_init() -> Tstrata_types_Result_66686e78 {
let mut t_0: Tstrata_types_UiWhenRefused;
t_0 = Tstrata_types_UiWhenRefused { v: Arc::new(__nm_Tstrata_types_UiWhenRefused::C1) };
return Tstrata_types_Result_66686e78 { v: Arc::new(__nm_Tstrata_types_Result_66686e78::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_k171438f9() -> Tstrata_types_Result_66686e78 { __nm_konst(2067149952742803907u64, "k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_k171438f9", k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_k171438f9__nm_init) }

fn k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_k2e63799f__nm_init() -> Arc<String> {
return Arc::new(String::from("unit"));
}

pub fn k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_k2e63799f() -> Arc<String> { __nm_konst(10249987987909411870u64, "k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_k2e63799f", k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_k2e63799f__nm_init) }

fn k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_k510feb27__nm_init() -> Tstrata_types_Result_66686e78 {
return Tstrata_types_Result_66686e78 { v: Arc::new(__nm_Tstrata_types_Result_66686e78::C1(Arc::new(String::from("invalid value: map, expected map with a single key")))) };
}

pub fn k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_k510feb27() -> Tstrata_types_Result_66686e78 { __nm_konst(10365144727800704284u64, "k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_k510feb27", k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_k510feb27__nm_init) }

fn k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_k574ca46c__nm_init() -> Arc<String> {
return Arc::new(String::from("string or map"));
}

pub fn k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_k574ca46c() -> Arc<String> { __nm_konst(4975488843601485025u64, "k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_k574ca46c", k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_k574ca46c__nm_init) }

fn k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_k62cb7cc5__nm_init() -> Arc<String> {
return Arc::new(String::from("hide"));
}

pub fn k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_k62cb7cc5() -> Arc<String> { __nm_konst(10031978032729122036u64, "k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_k62cb7cc5", k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_k62cb7cc5__nm_init) }

fn k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_kadd4e751__nm_init() -> Tstrata_types_Result_66686e78 {
let mut t_0: Tstrata_types_UiWhenRefused;
t_0 = Tstrata_types_UiWhenRefused { v: Arc::new(__nm_Tstrata_types_UiWhenRefused::C0) };
return Tstrata_types_Result_66686e78 { v: Arc::new(__nm_Tstrata_types_Result_66686e78::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_kadd4e751() -> Tstrata_types_Result_66686e78 { __nm_konst(5502979143633567456u64, "k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_kadd4e751", k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_kadd4e751__nm_init) }

fn k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_kd005d359__nm_init() -> Arc<String> {
return Arc::new(String::from("disable"));
}

pub fn k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_kd005d359() -> Arc<String> { __nm_konst(1154275076034988879u64, "k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_kd005d359", k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_kd005d359__nm_init) }

fn k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_kf82d8fe8__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown variant `"));
}

pub fn k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_kf82d8fe8() -> Arc<String> { __nm_konst(10682740036765925485u64, "k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_kf82d8fe8", k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_kf82d8fe8__nm_init) }

fn k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_kff3ce209__nm_init() -> Arc<String> {
return Arc::new(String::from("`, expected `hide` or `disable`"));
}

pub fn k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_kff3ce209() -> Arc<String> { __nm_konst(2914276273088127752u64, "k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_kff3ce209", k_strata_kernel_json_de_types_UiWhenRefuse_15747f61_kff3ce209__nm_init) }

pub fn k_strata_kernel_json_de_types_ViewDef_57ac0040(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_cc5ebdc6 {
let mut r_159: Tstrata_types_Result_cc5ebdc6;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_159 = k_strata_kernel_json_de_types_ViewDef_57ac0040_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_61: Tstd_Map_3e2222ea;
v_61 = __f0.clone();
r_159 = k_strata_kernel_json_de_types_ViewDef_57ac0040_o1(v_61);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_ViewDef_57ac0040_k07e30086();
r_159 = k_strata_kernel_json_de_invalid_2451f062_u(a0, t_0);
}
}
}
return r_159;
}

fn k_strata_kernel_json_de_types_ViewDef_57ac0040_k07e30086__nm_init() -> Arc<String> {
return Arc::new(String::from("struct ViewDef"));
}

pub fn k_strata_kernel_json_de_types_ViewDef_57ac0040_k07e30086() -> Arc<String> { __nm_konst(6352321359458734224u64, "k_strata_kernel_json_de_types_ViewDef_57ac0040_k07e30086", k_strata_kernel_json_de_types_ViewDef_57ac0040_k07e30086__nm_init) }

fn k_strata_kernel_json_de_types_ViewDef_57ac0040_k34d33018__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_ViewDef_57ac0040_k34d33018() -> Arc<String> { __nm_konst(12108512525926542337u64, "k_strata_kernel_json_de_types_ViewDef_57ac0040_k34d33018", k_strata_kernel_json_de_types_ViewDef_57ac0040_k34d33018__nm_init) }

fn k_strata_kernel_json_de_types_ViewDef_57ac0040_k4708f9ea__nm_init() -> Arc<String> {
return Arc::new(String::from("title"));
}

pub fn k_strata_kernel_json_de_types_ViewDef_57ac0040_k4708f9ea() -> Arc<String> { __nm_konst(4579538998679507961u64, "k_strata_kernel_json_de_types_ViewDef_57ac0040_k4708f9ea", k_strata_kernel_json_de_types_ViewDef_57ac0040_k4708f9ea__nm_init) }

fn k_strata_kernel_json_de_types_ViewDef_57ac0040_k4d78a2d6__nm_init() -> Tstd_Option_734a12ff {
return Tstd_Option_734a12ff { v: Arc::new(__nm_Tstd_Option_734a12ff::C0) };
}

pub fn k_strata_kernel_json_de_types_ViewDef_57ac0040_k4d78a2d6() -> Tstd_Option_734a12ff { __nm_konst(11541389174313558716u64, "k_strata_kernel_json_de_types_ViewDef_57ac0040_k4d78a2d6", k_strata_kernel_json_de_types_ViewDef_57ac0040_k4d78a2d6__nm_init) }

fn k_strata_kernel_json_de_types_ViewDef_57ac0040_k566d1cef__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("invalid length 2, expected struct ViewDef with 4 elements")))) };
}

pub fn k_strata_kernel_json_de_types_ViewDef_57ac0040_k566d1cef() -> Tstrata_types_Result_bf59562b { __nm_konst(7867691756933703661u64, "k_strata_kernel_json_de_types_ViewDef_57ac0040_k566d1cef", k_strata_kernel_json_de_types_ViewDef_57ac0040_k566d1cef__nm_init) }

fn k_strata_kernel_json_de_types_ViewDef_57ac0040_k5e9ff4d0__nm_init() -> Arc<String> {
return Arc::new(String::from("id"));
}

pub fn k_strata_kernel_json_de_types_ViewDef_57ac0040_k5e9ff4d0() -> Arc<String> { __nm_konst(13866765413847645946u64, "k_strata_kernel_json_de_types_ViewDef_57ac0040_k5e9ff4d0", k_strata_kernel_json_de_types_ViewDef_57ac0040_k5e9ff4d0__nm_init) }

fn k_strata_kernel_json_de_types_ViewDef_57ac0040_k5ec94b2d__nm_init() -> Tstd_Option_f2e77094 {
return Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C0) };
}

pub fn k_strata_kernel_json_de_types_ViewDef_57ac0040_k5ec94b2d() -> Tstd_Option_f2e77094 { __nm_konst(10415663989695492052u64, "k_strata_kernel_json_de_types_ViewDef_57ac0040_k5ec94b2d", k_strata_kernel_json_de_types_ViewDef_57ac0040_k5ec94b2d__nm_init) }

fn k_strata_kernel_json_de_types_ViewDef_57ac0040_k65c8e95d__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("invalid length 1, expected struct ViewDef with 4 elements")))) };
}

pub fn k_strata_kernel_json_de_types_ViewDef_57ac0040_k65c8e95d() -> Tstrata_types_Result_bf59562b { __nm_konst(7433769957275415404u64, "k_strata_kernel_json_de_types_ViewDef_57ac0040_k65c8e95d", k_strata_kernel_json_de_types_ViewDef_57ac0040_k65c8e95d__nm_init) }

fn k_strata_kernel_json_de_types_ViewDef_57ac0040_k80e79534__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `route`")))) };
}

pub fn k_strata_kernel_json_de_types_ViewDef_57ac0040_k80e79534() -> Tstrata_types_Result_bf59562b { __nm_konst(6917071265666040627u64, "k_strata_kernel_json_de_types_ViewDef_57ac0040_k80e79534", k_strata_kernel_json_de_types_ViewDef_57ac0040_k80e79534__nm_init) }

fn k_strata_kernel_json_de_types_ViewDef_57ac0040_k85793020__nm_init() -> Arc<String> {
return Arc::new(String::from("route"));
}

pub fn k_strata_kernel_json_de_types_ViewDef_57ac0040_k85793020() -> Arc<String> { __nm_konst(3205182979418641781u64, "k_strata_kernel_json_de_types_ViewDef_57ac0040_k85793020", k_strata_kernel_json_de_types_ViewDef_57ac0040_k85793020__nm_init) }

fn k_strata_kernel_json_de_types_ViewDef_57ac0040_k95dfcc7a__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `title`")))) };
}

pub fn k_strata_kernel_json_de_types_ViewDef_57ac0040_k95dfcc7a() -> Tstrata_types_Result_bf59562b { __nm_konst(6779850601563263851u64, "k_strata_kernel_json_de_types_ViewDef_57ac0040_k95dfcc7a", k_strata_kernel_json_de_types_ViewDef_57ac0040_k95dfcc7a__nm_init) }

fn k_strata_kernel_json_de_types_ViewDef_57ac0040_ka60221c5__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_ViewDef_57ac0040_ka60221c5() -> Tstd_Option_28373926 { __nm_konst(14286856330950380069u64, "k_strata_kernel_json_de_types_ViewDef_57ac0040_ka60221c5", k_strata_kernel_json_de_types_ViewDef_57ac0040_ka60221c5__nm_init) }

fn k_strata_kernel_json_de_types_ViewDef_57ac0040_ka6b7df87__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_ViewDef_57ac0040_ka6b7df87() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(16944767173860275834u64, "k_strata_kernel_json_de_types_ViewDef_57ac0040_ka6b7df87", k_strata_kernel_json_de_types_ViewDef_57ac0040_ka6b7df87__nm_init) }

fn k_strata_kernel_json_de_types_ViewDef_57ac0040_kaebfb9b6__nm_init() -> Tstd_Option_be8d7282 {
return Tstd_Option_be8d7282 { v: Arc::new(__nm_Tstd_Option_be8d7282::C0) };
}

pub fn k_strata_kernel_json_de_types_ViewDef_57ac0040_kaebfb9b6() -> Tstd_Option_be8d7282 { __nm_konst(13674881649833676652u64, "k_strata_kernel_json_de_types_ViewDef_57ac0040_kaebfb9b6", k_strata_kernel_json_de_types_ViewDef_57ac0040_kaebfb9b6__nm_init) }

fn k_strata_kernel_json_de_types_ViewDef_57ac0040_kb3388156__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_ViewDef_57ac0040_kb3388156() -> Arc<String> { __nm_konst(15916664098441955999u64, "k_strata_kernel_json_de_types_ViewDef_57ac0040_kb3388156", k_strata_kernel_json_de_types_ViewDef_57ac0040_kb3388156__nm_init) }

fn k_strata_kernel_json_de_types_ViewDef_57ac0040_kb3802004__nm_init() -> Arc<String> {
return Arc::new(String::from("sections"));
}

pub fn k_strata_kernel_json_de_types_ViewDef_57ac0040_kb3802004() -> Arc<String> { __nm_konst(8237292728424200594u64, "k_strata_kernel_json_de_types_ViewDef_57ac0040_kb3802004", k_strata_kernel_json_de_types_ViewDef_57ac0040_kb3802004__nm_init) }

fn k_strata_kernel_json_de_types_ViewDef_57ac0040_kc208448a__nm_init() -> Tstrata_types_Result_8e211b41 {
return Tstrata_types_Result_8e211b41 { v: Arc::new(__nm_Tstrata_types_Result_8e211b41::C1(Arc::new(String::from("invalid length 0, expected struct ViewDef with 4 elements")))) };
}

pub fn k_strata_kernel_json_de_types_ViewDef_57ac0040_kc208448a() -> Tstrata_types_Result_8e211b41 { __nm_konst(6355122045491849345u64, "k_strata_kernel_json_de_types_ViewDef_57ac0040_kc208448a", k_strata_kernel_json_de_types_ViewDef_57ac0040_kc208448a__nm_init) }

fn k_strata_kernel_json_de_types_ViewDef_57ac0040_kdcca8fec__nm_init() -> Tstrata_types_Result_9fde56c7 {
return Tstrata_types_Result_9fde56c7 { v: Arc::new(__nm_Tstrata_types_Result_9fde56c7::C1(Arc::new(String::from("missing field `sections`")))) };
}

pub fn k_strata_kernel_json_de_types_ViewDef_57ac0040_kdcca8fec() -> Tstrata_types_Result_9fde56c7 { __nm_konst(16239049386783742892u64, "k_strata_kernel_json_de_types_ViewDef_57ac0040_kdcca8fec", k_strata_kernel_json_de_types_ViewDef_57ac0040_kdcca8fec__nm_init) }

fn k_strata_kernel_json_de_types_ViewDef_57ac0040_kea24d07b__nm_init() -> Tstrata_types_Result_9fde56c7 {
return Tstrata_types_Result_9fde56c7 { v: Arc::new(__nm_Tstrata_types_Result_9fde56c7::C1(Arc::new(String::from("invalid length 3, expected struct ViewDef with 4 elements")))) };
}

pub fn k_strata_kernel_json_de_types_ViewDef_57ac0040_kea24d07b() -> Tstrata_types_Result_9fde56c7 { __nm_konst(9702528290277004542u64, "k_strata_kernel_json_de_types_ViewDef_57ac0040_kea24d07b", k_strata_kernel_json_de_types_ViewDef_57ac0040_kea24d07b__nm_init) }

fn k_strata_kernel_json_de_types_ViewDef_57ac0040_kfda52a21__nm_init() -> Tstrata_types_Result_8e211b41 {
return Tstrata_types_Result_8e211b41 { v: Arc::new(__nm_Tstrata_types_Result_8e211b41::C1(Arc::new(String::from("missing field `id`")))) };
}

pub fn k_strata_kernel_json_de_types_ViewDef_57ac0040_kfda52a21() -> Tstrata_types_Result_8e211b41 { __nm_konst(1602352035136050165u64, "k_strata_kernel_json_de_types_ViewDef_57ac0040_kfda52a21", k_strata_kernel_json_de_types_ViewDef_57ac0040_kfda52a21__nm_init) }

pub fn k_strata_kernel_json_de_types_ViewDef_57ac0040_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_cc5ebdc6 {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_8e211b41;
let mut x_15: Tstrata_types_Result_8e211b41;
let mut r_60: Tstrata_types_Result_cc5ebdc6;
let mut r_159: Tstrata_types_Result_cc5ebdc6;
x_8 = __nm_bofu((((v_7.len() as u64)) as u128));
t_9 = Big::S(0i64);
t_10 = __nm_blt(t_9, x_8.clone());
if (t_10) != 0 {
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: Tstrata_types_Json;
t_11 = Big::S(0i64);
t_12 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_11.clone(), Big::S(0i64))) | (__nm_ble(t_12, t_11.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ViewDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_types_ViewId_13e3fb26(t_13);
} else {
r_14 = k_strata_kernel_json_de_types_ViewDef_57ac0040_kc208448a();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8e211b41::C0(__f0) => {
let mut v_16: Tstrata_types_ViewId;
let mut t_17: Big;
let mut t_18: u8;
let mut r_22: Tstrata_types_Result_bf59562b;
let mut x_23: Tstrata_types_Result_bf59562b;
let mut r_58: Tstrata_types_Result_cc5ebdc6;
v_16 = __f0;
t_17 = Big::S(1i64);
t_18 = __nm_blt(t_17, x_8.clone());
if (t_18) != 0 {
let mut t_19: Big;
let mut t_20: Big;
let mut t_21: Tstrata_types_Json;
t_19 = Big::S(1i64);
t_20 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_19.clone(), Big::S(0i64))) | (__nm_ble(t_20, t_19.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ViewDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_21 = v_7[__nm_ix(((__nm_btos(t_19)) as u64))].clone();
r_22 = k_strata_kernel_json_de_str_172dcb3a(t_21);
} else {
r_22 = k_strata_kernel_json_de_types_ViewDef_57ac0040_k65c8e95d();
}
x_23 = r_22;
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_24: Arc<String>;
let mut t_25: Big;
let mut t_26: u8;
let mut r_30: Tstrata_types_Result_bf59562b;
let mut x_31: Tstrata_types_Result_bf59562b;
let mut r_56: Tstrata_types_Result_cc5ebdc6;
v_24 = __f0;
t_25 = Big::S(2i64);
t_26 = __nm_blt(t_25, x_8.clone());
if (t_26) != 0 {
let mut t_27: Big;
let mut t_28: Big;
let mut t_29: Tstrata_types_Json;
t_27 = Big::S(2i64);
t_28 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_27.clone(), Big::S(0i64))) | (__nm_ble(t_28, t_27.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ViewDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_29 = v_7[__nm_ix(((__nm_btos(t_27)) as u64))].clone();
r_30 = k_strata_kernel_json_de_str_172dcb3a(t_29);
} else {
r_30 = k_strata_kernel_json_de_types_ViewDef_57ac0040_k566d1cef();
}
x_31 = r_30;
{ let __nm_s = x_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_32: Arc<String>;
let mut t_33: Big;
let mut t_34: u8;
let mut r_41: Tstrata_types_Result_9fde56c7;
let mut x_42: Tstrata_types_Result_9fde56c7;
let mut r_54: Tstrata_types_Result_cc5ebdc6;
v_32 = __f0;
t_33 = Big::S(3i64);
t_34 = __nm_blt(t_33, x_8.clone());
if (t_34) != 0 {
let mut t_35: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_36: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>;
let mut t_37: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ef75d7ff>;
let mut t_38: Big;
let mut t_39: Big;
let mut t_40: Tstrata_types_Json;
t_35 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_36 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_key_str_3c875d3e(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) };
t_37 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_ef75d7ff { k_strata_kernel_json_de_types_ViewSection_90e174e9(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ef75d7ff>) };
t_38 = Big::S(3i64);
t_39 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_38.clone(), Big::S(0i64))) | (__nm_ble(t_39, t_38.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ViewDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_40 = {v_7}[__nm_ix(((__nm_btos(t_38)) as u64))].clone();
r_41 = k_strata_kernel_json_de_map_eb6f7020_u(t_35, t_36, t_37, t_40);
} else {
r_41 = k_strata_kernel_json_de_types_ViewDef_57ac0040_kea24d07b();
}
x_42 = r_41;
{ let __nm_s = x_42;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9fde56c7::C0(__f0) => {
let mut v_43: Tstd_Map_fbadeb07;
let mut t_44: Big;
let mut t_45: u8;
let mut r_52: Tstrata_types_Result_cc5ebdc6;
v_43 = __f0;
t_44 = Big::S(4i64);
t_45 = __nm_blt(t_44, x_8.clone());
if (t_45) != 0 {
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
let mut t_48: Arc<String>;
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
t_46 = k_strata_kernel_json_de_types_ViewDef_57ac0040_kb3388156();
t_47 = __nm_bdec(x_8);
t_48 = __nm_cat(t_46, &*{t_47});
t_49 = k_strata_kernel_json_de_types_ViewDef_57ac0040_k34d33018();
t_50 = __nm_cat(t_48, &*{t_49});
r_52 = Tstrata_types_Result_cc5ebdc6 { v: Arc::new(__nm_Tstrata_types_Result_cc5ebdc6::C1(t_50)) };
} else {
let mut t_51: Tstrata_types_ViewDef;
t_51 = Tstrata_types_ViewDef { f_0: v_16, f_1: v_24, f_2: v_32, f_3: v_43 };
r_52 = Tstrata_types_Result_cc5ebdc6 { v: Arc::new(__nm_Tstrata_types_Result_cc5ebdc6::C0(t_51)) };
}
r_54 = r_52;
}
__nm_Tstrata_types_Result_9fde56c7::C1(__f0) => {
let mut v_53: Arc<String>;
v_53 = __f0;
r_54 = Tstrata_types_Result_cc5ebdc6 { v: Arc::new(__nm_Tstrata_types_Result_cc5ebdc6::C1(v_53)) };
}
_ => {
__nm_trap();
}
}
}
r_56 = r_54;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_55: Arc<String>;
v_55 = __f0;
r_56 = Tstrata_types_Result_cc5ebdc6 { v: Arc::new(__nm_Tstrata_types_Result_cc5ebdc6::C1(v_55)) };
}
_ => {
__nm_trap();
}
}
}
r_58 = r_56;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_57: Arc<String>;
v_57 = __f0;
r_58 = Tstrata_types_Result_cc5ebdc6 { v: Arc::new(__nm_Tstrata_types_Result_cc5ebdc6::C1(v_57)) };
}
_ => {
__nm_trap();
}
}
}
r_60 = r_58;
}
__nm_Tstrata_types_Result_8e211b41::C1(__f0) => {
let mut v_59: Arc<String>;
v_59 = __f0;
r_60 = Tstrata_types_Result_cc5ebdc6 { v: Arc::new(__nm_Tstrata_types_Result_cc5ebdc6::C1(v_59)) };
}
_ => {
__nm_trap();
}
}
}
r_159 = r_60;
return r_159;
}

pub fn k_strata_kernel_json_de_types_ViewDef_57ac0040_o1(mut v_61: Tstd_Map_3e2222ea) -> Tstrata_types_Result_cc5ebdc6 {
let mut t_62: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_63: Arc<String>;
let mut t_64: Tstd_Option_3ee93bd4;
let mut r_67: Tstd_Option_734a12ff;
let mut x_68: Tstd_Option_734a12ff;
let mut t_69: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_70: Arc<String>;
let mut t_71: Tstd_Option_3ee93bd4;
let mut r_74: Tstd_Option_f2e77094;
let mut x_75: Tstd_Option_f2e77094;
let mut t_76: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_77: Arc<String>;
let mut t_78: Tstd_Option_3ee93bd4;
let mut r_81: Tstd_Option_f2e77094;
let mut x_82: Tstd_Option_f2e77094;
let mut t_83: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_84: Arc<String>;
let mut t_85: Tstd_Option_3ee93bd4;
let mut r_91: Tstd_Option_be8d7282;
let mut x_92: Tstd_Option_be8d7282;
let mut x_93: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_100: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_101: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_108: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_109: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_116: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_117: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_124: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_125: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_126: Tstd_Option_28373926;
let mut t_127: Tstd_Option_28373926;
let mut t_129: u64;
let mut t_130: u64;
let mut r_158: Tstrata_types_Result_cc5ebdc6;
let mut r_159: Tstrata_types_Result_cc5ebdc6;
t_62 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_63 = k_strata_kernel_json_de_types_ViewDef_57ac0040_k5e9ff4d0();
t_64 = k_std_map_get_a108ffd7_u(t_62, v_61.clone(), t_63);
{ let __nm_s = t_64;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_67 = k_strata_kernel_json_de_types_ViewDef_57ac0040_k4d78a2d6();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_65: Tstrata_types_Json;
let mut t_66: Tstrata_types_Result_8e211b41;
v_65 = __f0;
t_66 = k_strata_kernel_json_de_types_ViewId_13e3fb26(v_65);
r_67 = Tstd_Option_734a12ff { v: Arc::new(__nm_Tstd_Option_734a12ff::C1(t_66)) };
}
_ => {
__nm_trap();
}
}
}
x_68 = r_67;
t_69 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_70 = k_strata_kernel_json_de_types_ViewDef_57ac0040_k85793020();
t_71 = k_std_map_get_a108ffd7_u(t_69, v_61.clone(), t_70);
{ let __nm_s = t_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_74 = k_strata_kernel_json_de_types_ViewDef_57ac0040_k5ec94b2d();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_72: Tstrata_types_Json;
let mut t_73: Tstrata_types_Result_bf59562b;
v_72 = __f0;
t_73 = k_strata_kernel_json_de_str_172dcb3a(v_72);
r_74 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_73)) };
}
_ => {
__nm_trap();
}
}
}
x_75 = r_74;
t_76 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_77 = k_strata_kernel_json_de_types_ViewDef_57ac0040_k4708f9ea();
t_78 = k_std_map_get_a108ffd7_u(t_76, v_61.clone(), t_77);
{ let __nm_s = t_78;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_81 = k_strata_kernel_json_de_types_ViewDef_57ac0040_k5ec94b2d();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_79: Tstrata_types_Json;
let mut t_80: Tstrata_types_Result_bf59562b;
v_79 = __f0;
t_80 = k_strata_kernel_json_de_str_172dcb3a(v_79);
r_81 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_80)) };
}
_ => {
__nm_trap();
}
}
}
x_82 = r_81;
t_83 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_84 = k_strata_kernel_json_de_types_ViewDef_57ac0040_kb3802004();
t_85 = k_std_map_get_a108ffd7_u(t_83, v_61, t_84);
{ let __nm_s = t_85;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_91 = k_strata_kernel_json_de_types_ViewDef_57ac0040_kaebfb9b6();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_86: Tstrata_types_Json;
let mut t_87: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_88: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>;
let mut t_89: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ef75d7ff>;
let mut t_90: Tstrata_types_Result_9fde56c7;
v_86 = __f0;
t_87 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_88 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_key_str_3c875d3e(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) };
t_89 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_ef75d7ff { k_strata_kernel_json_de_types_ViewSection_90e174e9(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ef75d7ff>) };
t_90 = k_strata_kernel_json_de_map_eb6f7020_u(t_87, t_88, t_89, v_86);
r_91 = Tstd_Option_be8d7282 { v: Arc::new(__nm_Tstd_Option_be8d7282::C1(t_90)) };
}
_ => {
__nm_trap();
}
}
}
x_92 = r_91;
x_93 = k_strata_kernel_json_de_types_ViewDef_57ac0040_ka6b7df87();
{ let __nm_s = x_68.clone();
match &*__nm_s.v {
__nm_Tstd_Option_734a12ff::C0 => {
r_100 = x_93;
}
__nm_Tstd_Option_734a12ff::C1(__f0) => {
let mut v_94: Tstrata_types_Result_8e211b41;
let mut r_99: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_94 = __f0.clone();
{ let __nm_s = v_94;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8e211b41::C0(__f0) => {
r_99 = x_93;
}
__nm_Tstrata_types_Result_8e211b41::C1(__f0) => {
let mut v_96: Arc<String>;
let mut t_97: Arc<String>;
let mut t_98: Tstd_Tuple2_c93ae201;
v_96 = __f0;
t_97 = k_strata_kernel_json_de_types_ViewDef_57ac0040_k5e9ff4d0();
t_98 = Tstd_Tuple2_c93ae201 { f_0: t_97, f_1: v_96 };
r_99 = { let mut __t = x_93; let __v = t_98; __nm_push("strata.kernel.json.de.types.ViewDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_100 = r_99;
}
_ => {
__nm_trap();
}
}
}
x_101 = r_100;
{ let __nm_s = x_75.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_108 = x_101;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_102: Tstrata_types_Result_bf59562b;
let mut r_107: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_102 = __f0.clone();
{ let __nm_s = v_102;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_107 = x_101;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_104: Arc<String>;
let mut t_105: Arc<String>;
let mut t_106: Tstd_Tuple2_c93ae201;
v_104 = __f0;
t_105 = k_strata_kernel_json_de_types_ViewDef_57ac0040_k85793020();
t_106 = Tstd_Tuple2_c93ae201 { f_0: t_105, f_1: v_104 };
r_107 = { let mut __t = x_101; let __v = t_106; __nm_push("strata.kernel.json.de.types.ViewDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_108 = r_107;
}
_ => {
__nm_trap();
}
}
}
x_109 = r_108;
{ let __nm_s = x_82.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_116 = x_109;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_110: Tstrata_types_Result_bf59562b;
let mut r_115: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_110 = __f0.clone();
{ let __nm_s = v_110;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_115 = x_109;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_112: Arc<String>;
let mut t_113: Arc<String>;
let mut t_114: Tstd_Tuple2_c93ae201;
v_112 = __f0;
t_113 = k_strata_kernel_json_de_types_ViewDef_57ac0040_k4708f9ea();
t_114 = Tstd_Tuple2_c93ae201 { f_0: t_113, f_1: v_112 };
r_115 = { let mut __t = x_109; let __v = t_114; __nm_push("strata.kernel.json.de.types.ViewDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_116 = r_115;
}
_ => {
__nm_trap();
}
}
}
x_117 = r_116;
{ let __nm_s = x_92.clone();
match &*__nm_s.v {
__nm_Tstd_Option_be8d7282::C0 => {
r_124 = x_117;
}
__nm_Tstd_Option_be8d7282::C1(__f0) => {
let mut v_118: Tstrata_types_Result_9fde56c7;
let mut r_123: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_118 = __f0.clone();
{ let __nm_s = v_118;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9fde56c7::C0(__f0) => {
r_123 = x_117;
}
__nm_Tstrata_types_Result_9fde56c7::C1(__f0) => {
let mut v_120: Arc<String>;
let mut t_121: Arc<String>;
let mut t_122: Tstd_Tuple2_c93ae201;
v_120 = __f0;
t_121 = k_strata_kernel_json_de_types_ViewDef_57ac0040_kb3802004();
t_122 = Tstd_Tuple2_c93ae201 { f_0: t_121, f_1: v_120 };
r_123 = { let mut __t = x_117; let __v = t_122; __nm_push("strata.kernel.json.de.types.ViewDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_124 = r_123;
}
_ => {
__nm_trap();
}
}
}
x_125 = r_124;
t_126 = k_strata_kernel_json_de_types_ViewDef_57ac0040_ka60221c5();
t_127 = t_126;
t_129 = 0u64;
t_130 = (x_125.len() as u64);
'l_L_131: loop {
__nm_tick("strata.kernel.json.de.types.ViewDef");
let mut t_128: Tstd_Tuple2_c93ae201;
let mut r_135: Tstd_Option_28373926;
if ((((t_129) >= (t_130)) as u8)) != 0 {
break 'l_L_131;
} else {
}
t_128 = x_125[__nm_ix(t_129)].clone();
{ let __nm_s = t_127.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_135 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_128)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_132: Tstd_Tuple2_c93ae201;
let mut t_133: u8;
let mut r_134: Tstd_Option_28373926;
v_132 = __f0.clone();
t_133 = __nm_slt(&*{t_128.f_0.clone()}, &*{v_132.f_0});
if (t_133) != 0 {
r_134 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_128)) };
} else {
r_134 = t_127;
}
r_135 = r_134;
}
_ => {
__nm_trap();
}
}
}
t_127 = r_135;
t_129 = (t_129).wrapping_add(1u64);
}
{ let __nm_s = t_127;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
r_158 = k_strata_kernel_json_de_types_ViewDef_57ac0040_o2(x_68, x_75, x_82, x_92);
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_157: Tstd_Tuple2_c93ae201;
v_157 = __f0;
r_158 = Tstrata_types_Result_cc5ebdc6 { v: Arc::new(__nm_Tstrata_types_Result_cc5ebdc6::C1(v_157.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_159 = r_158;
return r_159;
}

pub fn k_strata_kernel_json_de_types_ViewDef_57ac0040_o2(mut x_68: Tstd_Option_734a12ff, mut x_75: Tstd_Option_f2e77094, mut x_82: Tstd_Option_f2e77094, mut x_92: Tstd_Option_be8d7282) -> Tstrata_types_Result_cc5ebdc6 {
let mut r_137: Tstrata_types_Result_8e211b41;
let mut r_156: Tstrata_types_Result_cc5ebdc6;
let mut r_158: Tstrata_types_Result_cc5ebdc6;
{ let __nm_s = x_68;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_734a12ff::C0 => {
r_137 = k_strata_kernel_json_de_types_ViewDef_57ac0040_kfda52a21();
}
__nm_Tstd_Option_734a12ff::C1(__f0) => {
let mut v_136: Tstrata_types_Result_8e211b41;
v_136 = __f0;
r_137 = v_136;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_137;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8e211b41::C0(__f0) => {
let mut v_138: Tstrata_types_ViewId;
let mut r_140: Tstrata_types_Result_bf59562b;
let mut r_154: Tstrata_types_Result_cc5ebdc6;
v_138 = __f0;
{ let __nm_s = x_75;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_140 = k_strata_kernel_json_de_types_ViewDef_57ac0040_k80e79534();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_139: Tstrata_types_Result_bf59562b;
v_139 = __f0;
r_140 = v_139;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_140;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_141: Arc<String>;
let mut r_143: Tstrata_types_Result_bf59562b;
let mut r_152: Tstrata_types_Result_cc5ebdc6;
v_141 = __f0;
{ let __nm_s = x_82;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_143 = k_strata_kernel_json_de_types_ViewDef_57ac0040_k95dfcc7a();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_142: Tstrata_types_Result_bf59562b;
v_142 = __f0;
r_143 = v_142;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_143;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_144: Arc<String>;
let mut r_146: Tstrata_types_Result_9fde56c7;
let mut r_150: Tstrata_types_Result_cc5ebdc6;
v_144 = __f0;
{ let __nm_s = x_92;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_be8d7282::C0 => {
r_146 = k_strata_kernel_json_de_types_ViewDef_57ac0040_kdcca8fec();
}
__nm_Tstd_Option_be8d7282::C1(__f0) => {
let mut v_145: Tstrata_types_Result_9fde56c7;
v_145 = __f0;
r_146 = v_145;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_146;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9fde56c7::C0(__f0) => {
let mut v_147: Tstd_Map_fbadeb07;
let mut t_148: Tstrata_types_ViewDef;
v_147 = __f0;
t_148 = Tstrata_types_ViewDef { f_0: v_138, f_1: v_141, f_2: v_144, f_3: v_147 };
r_150 = Tstrata_types_Result_cc5ebdc6 { v: Arc::new(__nm_Tstrata_types_Result_cc5ebdc6::C0(t_148)) };
}
__nm_Tstrata_types_Result_9fde56c7::C1(__f0) => {
let mut v_149: Arc<String>;
v_149 = __f0;
r_150 = Tstrata_types_Result_cc5ebdc6 { v: Arc::new(__nm_Tstrata_types_Result_cc5ebdc6::C1(v_149)) };
}
_ => {
__nm_trap();
}
}
}
r_152 = r_150;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_151: Arc<String>;
v_151 = __f0;
r_152 = Tstrata_types_Result_cc5ebdc6 { v: Arc::new(__nm_Tstrata_types_Result_cc5ebdc6::C1(v_151)) };
}
_ => {
__nm_trap();
}
}
}
r_154 = r_152;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_153: Arc<String>;
v_153 = __f0;
r_154 = Tstrata_types_Result_cc5ebdc6 { v: Arc::new(__nm_Tstrata_types_Result_cc5ebdc6::C1(v_153)) };
}
_ => {
__nm_trap();
}
}
}
r_156 = r_154;
}
__nm_Tstrata_types_Result_8e211b41::C1(__f0) => {
let mut v_155: Arc<String>;
v_155 = __f0;
r_156 = Tstrata_types_Result_cc5ebdc6 { v: Arc::new(__nm_Tstrata_types_Result_cc5ebdc6::C1(v_155)) };
}
_ => {
__nm_trap();
}
}
}
r_158 = r_156;
return r_158;
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_ef75d7ff {
let mut r_309: Tstrata_types_Result_ef75d7ff;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_309 = k_strata_kernel_json_de_types_ViewSection_90e174e9_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_116: Tstd_Map_3e2222ea;
v_116 = __f0.clone();
r_309 = k_strata_kernel_json_de_types_ViewSection_90e174e9_o3(v_116);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_ViewSection_90e174e9_k36af3b59();
r_309 = k_strata_kernel_json_de_invalid_ba8653f2_u(a0, t_0);
}
}
}
return r_309;
}

fn k_strata_kernel_json_de_types_ViewSection_90e174e9_k04124f41__nm_init() -> Tstrata_types_Result_45087c4d {
return Tstrata_types_Result_45087c4d { v: Arc::new(__nm_Tstrata_types_Result_45087c4d::C1(Arc::new(String::from("missing field `markdown`")))) };
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_k04124f41() -> Tstrata_types_Result_45087c4d { __nm_konst(3283290570878538034u64, "k_strata_kernel_json_de_types_ViewSection_90e174e9_k04124f41", k_strata_kernel_json_de_types_ViewSection_90e174e9_k04124f41__nm_init) }

fn k_strata_kernel_json_de_types_ViewSection_90e174e9_k1090feef__nm_init() -> Arc<String> {
return Arc::new(String::from("markdown"));
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_k1090feef() -> Arc<String> { __nm_konst(5901246863755217190u64, "k_strata_kernel_json_de_types_ViewSection_90e174e9_k1090feef", k_strata_kernel_json_de_types_ViewSection_90e174e9_k1090feef__nm_init) }

fn k_strata_kernel_json_de_types_ViewSection_90e174e9_k186f9e8d__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_k186f9e8d() -> Tstd_Option_28373926 { __nm_konst(10588116056509144652u64, "k_strata_kernel_json_de_types_ViewSection_90e174e9_k186f9e8d", k_strata_kernel_json_de_types_ViewSection_90e174e9_k186f9e8d__nm_init) }

fn k_strata_kernel_json_de_types_ViewSection_90e174e9_k1b406b01__nm_init() -> Tstrata_types_Result_ac914ddd {
return Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C1(Arc::new(String::from("missing field `args`")))) };
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_k1b406b01() -> Tstrata_types_Result_ac914ddd { __nm_konst(9677716447497863575u64, "k_strata_kernel_json_de_types_ViewSection_90e174e9_k1b406b01", k_strata_kernel_json_de_types_ViewSection_90e174e9_k1b406b01__nm_init) }

fn k_strata_kernel_json_de_types_ViewSection_90e174e9_k205ee0cd__nm_init() -> Arc<String> {
return Arc::new(String::from("args"));
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_k205ee0cd() -> Arc<String> { __nm_konst(8978032069002432410u64, "k_strata_kernel_json_de_types_ViewSection_90e174e9_k205ee0cd", k_strata_kernel_json_de_types_ViewSection_90e174e9_k205ee0cd__nm_init) }

fn k_strata_kernel_json_de_types_ViewSection_90e174e9_k224af9ee__nm_init() -> Arc<String> {
return Arc::new(String::from("include"));
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_k224af9ee() -> Arc<String> { __nm_konst(14239690412951649041u64, "k_strata_kernel_json_de_types_ViewSection_90e174e9_k224af9ee", k_strata_kernel_json_de_types_ViewSection_90e174e9_k224af9ee__nm_init) }

fn k_strata_kernel_json_de_types_ViewSection_90e174e9_k22a3eb38__nm_init() -> Tstd_Option_10ef3172 {
return Tstd_Option_10ef3172 { v: Arc::new(__nm_Tstd_Option_10ef3172::C0) };
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_k22a3eb38() -> Tstd_Option_10ef3172 { __nm_konst(11325002283532616153u64, "k_strata_kernel_json_de_types_ViewSection_90e174e9_k22a3eb38", k_strata_kernel_json_de_types_ViewSection_90e174e9_k22a3eb38__nm_init) }

fn k_strata_kernel_json_de_types_ViewSection_90e174e9_k266f454f__nm_init() -> Tstrata_types_Result_1a60211b {
return Tstrata_types_Result_1a60211b { v: Arc::new(__nm_Tstrata_types_Result_1a60211b::C1(Arc::new(String::from("invalid length 0, expected struct ViewSection with 8 elements")))) };
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_k266f454f() -> Tstrata_types_Result_1a60211b { __nm_konst(11043183894746025236u64, "k_strata_kernel_json_de_types_ViewSection_90e174e9_k266f454f", k_strata_kernel_json_de_types_ViewSection_90e174e9_k266f454f__nm_init) }

fn k_strata_kernel_json_de_types_ViewSection_90e174e9_k3421ccc1__nm_init() -> Arc<String> {
return Arc::new(String::from("marks"));
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_k3421ccc1() -> Arc<String> { __nm_konst(4822631487470796300u64, "k_strata_kernel_json_de_types_ViewSection_90e174e9_k3421ccc1", k_strata_kernel_json_de_types_ViewSection_90e174e9_k3421ccc1__nm_init) }

fn k_strata_kernel_json_de_types_ViewSection_90e174e9_k36af3b59__nm_init() -> Arc<String> {
return Arc::new(String::from("struct ViewSection"));
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_k36af3b59() -> Arc<String> { __nm_konst(17701835477291462529u64, "k_strata_kernel_json_de_types_ViewSection_90e174e9_k36af3b59", k_strata_kernel_json_de_types_ViewSection_90e174e9_k36af3b59__nm_init) }

fn k_strata_kernel_json_de_types_ViewSection_90e174e9_k453d8b76__nm_init() -> Tstrata_types_Result_45087c4d {
return Tstrata_types_Result_45087c4d { v: Arc::new(__nm_Tstrata_types_Result_45087c4d::C1(Arc::new(String::from("invalid length 2, expected struct ViewSection with 8 elements")))) };
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_k453d8b76() -> Tstrata_types_Result_45087c4d { __nm_konst(17680114886699267394u64, "k_strata_kernel_json_de_types_ViewSection_90e174e9_k453d8b76", k_strata_kernel_json_de_types_ViewSection_90e174e9_k453d8b76__nm_init) }

fn k_strata_kernel_json_de_types_ViewSection_90e174e9_k54855178__nm_init() -> Tstrata_types_Result_8a259804 {
let mut t_0: Tstd_Option_b8b0810d;
t_0 = Tstd_Option_b8b0810d { v: Arc::new(__nm_Tstd_Option_b8b0810d::C0) };
return Tstrata_types_Result_8a259804 { v: Arc::new(__nm_Tstrata_types_Result_8a259804::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_k54855178() -> Tstrata_types_Result_8a259804 { __nm_konst(960414078409231295u64, "k_strata_kernel_json_de_types_ViewSection_90e174e9_k54855178", k_strata_kernel_json_de_types_ViewSection_90e174e9_k54855178__nm_init) }

fn k_strata_kernel_json_de_types_ViewSection_90e174e9_k56ce8404__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_k56ce8404() -> Arc<String> { __nm_konst(16310263408526645882u64, "k_strata_kernel_json_de_types_ViewSection_90e174e9_k56ce8404", k_strata_kernel_json_de_types_ViewSection_90e174e9_k56ce8404__nm_init) }

fn k_strata_kernel_json_de_types_ViewSection_90e174e9_k58217bd6__nm_init() -> Arc<String> {
return Arc::new(String::from("single"));
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_k58217bd6() -> Arc<String> { __nm_konst(5228626804891044950u64, "k_strata_kernel_json_de_types_ViewSection_90e174e9_k58217bd6", k_strata_kernel_json_de_types_ViewSection_90e174e9_k58217bd6__nm_init) }

fn k_strata_kernel_json_de_types_ViewSection_90e174e9_k5995b5b6__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_k5995b5b6() -> Arc<String> { __nm_konst(3613647632341981180u64, "k_strata_kernel_json_de_types_ViewSection_90e174e9_k5995b5b6", k_strata_kernel_json_de_types_ViewSection_90e174e9_k5995b5b6__nm_init) }

fn k_strata_kernel_json_de_types_ViewSection_90e174e9_k5ef92db6__nm_init() -> Arc<String> {
return Arc::new(String::from("query"));
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_k5ef92db6() -> Arc<String> { __nm_konst(17025205753028220382u64, "k_strata_kernel_json_de_types_ViewSection_90e174e9_k5ef92db6", k_strata_kernel_json_de_types_ViewSection_90e174e9_k5ef92db6__nm_init) }

fn k_strata_kernel_json_de_types_ViewSection_90e174e9_k64086b48__nm_init() -> Tstrata_types_Result_f41683d1 {
return Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C1(Arc::new(String::from("invalid length 4, expected struct ViewSection with 8 elements")))) };
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_k64086b48() -> Tstrata_types_Result_f41683d1 { __nm_konst(15680320664971094556u64, "k_strata_kernel_json_de_types_ViewSection_90e174e9_k64086b48", k_strata_kernel_json_de_types_ViewSection_90e174e9_k64086b48__nm_init) }

fn k_strata_kernel_json_de_types_ViewSection_90e174e9_k65da2466__nm_init() -> Tstd_Option_88884a1d {
return Tstd_Option_88884a1d { v: Arc::new(__nm_Tstd_Option_88884a1d::C0) };
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_k65da2466() -> Tstd_Option_88884a1d { __nm_konst(17366520600445477021u64, "k_strata_kernel_json_de_types_ViewSection_90e174e9_k65da2466", k_strata_kernel_json_de_types_ViewSection_90e174e9_k65da2466__nm_init) }

fn k_strata_kernel_json_de_types_ViewSection_90e174e9_k748b902b__nm_init() -> Tstd_Option_32fdea85 {
return Tstd_Option_32fdea85 { v: Arc::new(__nm_Tstd_Option_32fdea85::C0) };
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_k748b902b() -> Tstd_Option_32fdea85 { __nm_konst(2947450987661563707u64, "k_strata_kernel_json_de_types_ViewSection_90e174e9_k748b902b", k_strata_kernel_json_de_types_ViewSection_90e174e9_k748b902b__nm_init) }

fn k_strata_kernel_json_de_types_ViewSection_90e174e9_k9deb301e__nm_init() -> Tstrata_types_Result_82beb061 {
let mut t_0: Tstd_Option_cc8dbedf;
t_0 = Tstd_Option_cc8dbedf { v: Arc::new(__nm_Tstd_Option_cc8dbedf::C0) };
return Tstrata_types_Result_82beb061 { v: Arc::new(__nm_Tstrata_types_Result_82beb061::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_k9deb301e() -> Tstrata_types_Result_82beb061 { __nm_konst(8302014470836404182u64, "k_strata_kernel_json_de_types_ViewSection_90e174e9_k9deb301e", k_strata_kernel_json_de_types_ViewSection_90e174e9_k9deb301e__nm_init) }

fn k_strata_kernel_json_de_types_ViewSection_90e174e9_ka7170872__nm_init() -> Tstd_Option_0636bcbe {
return Tstd_Option_0636bcbe { v: Arc::new(__nm_Tstd_Option_0636bcbe::C0) };
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_ka7170872() -> Tstd_Option_0636bcbe { __nm_konst(8554371968685988754u64, "k_strata_kernel_json_de_types_ViewSection_90e174e9_ka7170872", k_strata_kernel_json_de_types_ViewSection_90e174e9_ka7170872__nm_init) }

fn k_strata_kernel_json_de_types_ViewSection_90e174e9_kaffbfea5__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_kaffbfea5() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(13240340212813877202u64, "k_strata_kernel_json_de_types_ViewSection_90e174e9_kaffbfea5", k_strata_kernel_json_de_types_ViewSection_90e174e9_kaffbfea5__nm_init) }

fn k_strata_kernel_json_de_types_ViewSection_90e174e9_kc767acd4__nm_init() -> Arc<String> {
return Arc::new(String::from("aggregate"));
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_kc767acd4() -> Arc<String> { __nm_konst(7776346617732688349u64, "k_strata_kernel_json_de_types_ViewSection_90e174e9_kc767acd4", k_strata_kernel_json_de_types_ViewSection_90e174e9_kc767acd4__nm_init) }

fn k_strata_kernel_json_de_types_ViewSection_90e174e9_kc767f314__nm_init() -> Tstrata_types_Result_45087c4d {
return Tstrata_types_Result_45087c4d { v: Arc::new(__nm_Tstrata_types_Result_45087c4d::C1(Arc::new(String::from("invalid length 3, expected struct ViewSection with 8 elements")))) };
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_kc767f314() -> Tstrata_types_Result_45087c4d { __nm_konst(17715890012316908544u64, "k_strata_kernel_json_de_types_ViewSection_90e174e9_kc767f314", k_strata_kernel_json_de_types_ViewSection_90e174e9_kc767f314__nm_init) }

fn k_strata_kernel_json_de_types_ViewSection_90e174e9_kca738530__nm_init() -> Tstrata_types_Result_7ce0be6c {
let mut t_0: Tstd_Option_6e9b9f74;
t_0 = Tstd_Option_6e9b9f74 { v: Arc::new(__nm_Tstd_Option_6e9b9f74::C0) };
return Tstrata_types_Result_7ce0be6c { v: Arc::new(__nm_Tstrata_types_Result_7ce0be6c::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_kca738530() -> Tstrata_types_Result_7ce0be6c { __nm_konst(11904106264817710516u64, "k_strata_kernel_json_de_types_ViewSection_90e174e9_kca738530", k_strata_kernel_json_de_types_ViewSection_90e174e9_kca738530__nm_init) }

fn k_strata_kernel_json_de_types_ViewSection_90e174e9_kcdc22a66__nm_init() -> Tstd_Option_aa472b9a {
return Tstd_Option_aa472b9a { v: Arc::new(__nm_Tstd_Option_aa472b9a::C0) };
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_kcdc22a66() -> Tstd_Option_aa472b9a { __nm_konst(8615030307358149203u64, "k_strata_kernel_json_de_types_ViewSection_90e174e9_kcdc22a66", k_strata_kernel_json_de_types_ViewSection_90e174e9_kcdc22a66__nm_init) }

fn k_strata_kernel_json_de_types_ViewSection_90e174e9_kcf8db9de__nm_init() -> Tstrata_types_Result_ac914ddd {
return Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C1(Arc::new(String::from("invalid length 1, expected struct ViewSection with 8 elements")))) };
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_kcf8db9de() -> Tstrata_types_Result_ac914ddd { __nm_konst(750061958225647683u64, "k_strata_kernel_json_de_types_ViewSection_90e174e9_kcf8db9de", k_strata_kernel_json_de_types_ViewSection_90e174e9_kcf8db9de__nm_init) }

fn k_strata_kernel_json_de_types_ViewSection_90e174e9_kd7d4f09c__nm_init() -> Arc<String> {
return Arc::new(String::from("joins"));
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_kd7d4f09c() -> Arc<String> { __nm_konst(2302255057470583702u64, "k_strata_kernel_json_de_types_ViewSection_90e174e9_kd7d4f09c", k_strata_kernel_json_de_types_ViewSection_90e174e9_kd7d4f09c__nm_init) }

fn k_strata_kernel_json_de_types_ViewSection_90e174e9_kdcac9272__nm_init() -> Tstd_Option_bb34ea62 {
return Tstd_Option_bb34ea62 { v: Arc::new(__nm_Tstd_Option_bb34ea62::C0) };
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_kdcac9272() -> Tstd_Option_bb34ea62 { __nm_konst(13232477075716361886u64, "k_strata_kernel_json_de_types_ViewSection_90e174e9_kdcac9272", k_strata_kernel_json_de_types_ViewSection_90e174e9_kdcac9272__nm_init) }

fn k_strata_kernel_json_de_types_ViewSection_90e174e9_ke1d8688c__nm_init() -> Tstrata_types_Result_45087c4d {
return Tstrata_types_Result_45087c4d { v: Arc::new(__nm_Tstrata_types_Result_45087c4d::C1(Arc::new(String::from("missing field `include`")))) };
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_ke1d8688c() -> Tstrata_types_Result_45087c4d { __nm_konst(13152449877740428296u64, "k_strata_kernel_json_de_types_ViewSection_90e174e9_ke1d8688c", k_strata_kernel_json_de_types_ViewSection_90e174e9_ke1d8688c__nm_init) }

fn k_strata_kernel_json_de_types_ViewSection_90e174e9_kef3e9863__nm_init() -> Tstrata_types_Result_f41683d1 {
return Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C1(Arc::new(String::from("missing field `single`")))) };
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_kef3e9863() -> Tstrata_types_Result_f41683d1 { __nm_konst(18438669619288803698u64, "k_strata_kernel_json_de_types_ViewSection_90e174e9_kef3e9863", k_strata_kernel_json_de_types_ViewSection_90e174e9_kef3e9863__nm_init) }

fn k_strata_kernel_json_de_types_ViewSection_90e174e9_kf5afbd1d__nm_init() -> Tstd_Option_0a0e31bb {
return Tstd_Option_0a0e31bb { v: Arc::new(__nm_Tstd_Option_0a0e31bb::C0) };
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_kf5afbd1d() -> Tstd_Option_0a0e31bb { __nm_konst(17669835227060790530u64, "k_strata_kernel_json_de_types_ViewSection_90e174e9_kf5afbd1d", k_strata_kernel_json_de_types_ViewSection_90e174e9_kf5afbd1d__nm_init) }

fn k_strata_kernel_json_de_types_ViewSection_90e174e9_kff211b4b__nm_init() -> Tstrata_types_Result_1a60211b {
return Tstrata_types_Result_1a60211b { v: Arc::new(__nm_Tstrata_types_Result_1a60211b::C1(Arc::new(String::from("missing field `query`")))) };
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_kff211b4b() -> Tstrata_types_Result_1a60211b { __nm_konst(12231256409285227908u64, "k_strata_kernel_json_de_types_ViewSection_90e174e9_kff211b4b", k_strata_kernel_json_de_types_ViewSection_90e174e9_kff211b4b__nm_init) }

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_ef75d7ff {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_1a60211b;
let mut x_15: Tstrata_types_Result_1a60211b;
let mut r_115: Tstrata_types_Result_ef75d7ff;
let mut r_309: Tstrata_types_Result_ef75d7ff;
x_8 = __nm_bofu((((v_7.len() as u64)) as u128));
t_9 = Big::S(0i64);
t_10 = __nm_blt(t_9, x_8.clone());
if (t_10) != 0 {
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: Tstrata_types_Json;
t_11 = Big::S(0i64);
t_12 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_11.clone(), Big::S(0i64))) | (__nm_ble(t_12, t_11.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ViewSection", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_types_QueryId_d198f5ba(t_13);
} else {
r_14 = k_strata_kernel_json_de_types_ViewSection_90e174e9_k266f454f();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1a60211b::C0(__f0) => {
let mut v_16: Tstrata_types_QueryId;
v_16 = __f0;
r_115 = k_strata_kernel_json_de_types_ViewSection_90e174e9_o1(x_8, v_7, v_16);
}
__nm_Tstrata_types_Result_1a60211b::C1(__f0) => {
let mut v_114: Arc<String>;
v_114 = __f0;
r_115 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C1(v_114)) };
}
_ => {
__nm_trap();
}
}
}
r_309 = r_115;
return r_309;
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_o1(mut x_8: Big, mut v_7: Arc<Vec<Tstrata_types_Json>>, mut v_16: Tstrata_types_QueryId) -> Tstrata_types_Result_ef75d7ff {
let mut t_17: Big;
let mut t_18: u8;
let mut r_25: Tstrata_types_Result_ac914ddd;
let mut x_26: Tstrata_types_Result_ac914ddd;
let mut r_113: Tstrata_types_Result_ef75d7ff;
let mut r_115: Tstrata_types_Result_ef75d7ff;
t_17 = Big::S(1i64);
t_18 = __nm_blt(t_17, x_8.clone());
if (t_18) != 0 {
let mut t_19: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_20: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>;
let mut t_21: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>;
let mut t_22: Big;
let mut t_23: Big;
let mut t_24: Tstrata_types_Json;
t_19 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_20 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_key_str_3c875d3e(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) };
t_21 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_f510002f { k_strata_kernel_json_de_types_ArgSource_05524e0e(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>) };
t_22 = Big::S(1i64);
t_23 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_22.clone(), Big::S(0i64))) | (__nm_ble(t_23, t_22.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ViewSection", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_24 = v_7[__nm_ix(((__nm_btos(t_22)) as u64))].clone();
r_25 = k_strata_kernel_json_de_map_124e1bcc_u(t_19, t_20, t_21, t_24);
} else {
r_25 = k_strata_kernel_json_de_types_ViewSection_90e174e9_kcf8db9de();
}
x_26 = r_25;
{ let __nm_s = x_26;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ac914ddd::C0(__f0) => {
let mut v_27: Tstd_Map_be31dcb4;
v_27 = __f0;
r_113 = k_strata_kernel_json_de_types_ViewSection_90e174e9_o2(x_8, v_7, v_16, v_27);
}
__nm_Tstrata_types_Result_ac914ddd::C1(__f0) => {
let mut v_112: Arc<String>;
v_112 = __f0;
r_113 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C1(v_112)) };
}
_ => {
__nm_trap();
}
}
}
r_115 = r_113;
return r_115;
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_o10(mut v_181: Tstrata_types_Json) -> Tstd_Option_aa472b9a {
let mut t_182: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_183: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_052c06a3>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_10ea827d>>>;
let mut t_184: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>;
let mut t_185: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_052c06a3>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_10ea827d>>;
let mut t_186: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_052c06a3>;
let mut t_187: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_10ea827d>;
let mut t_188: Tstrata_types_Result_7ce0be6c;
let mut r_189: Tstd_Option_aa472b9a;
t_182 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_183 = k_strata_kernel_json_de_map_2aa67a03(t_182);
t_184 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_key_str_3c875d3e(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) };
t_185 = (&*(t_183))(t_184);
t_186 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_052c06a3 { k_strata_kernel_json_de_types_RowJoin_534dff22(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_052c06a3>) };
t_187 = (&*(t_185))(t_186);
t_188 = k_strata_kernel_json_de_option_40e8bcde_u(t_187, v_181);
r_189 = Tstd_Option_aa472b9a { v: Arc::new(__nm_Tstd_Option_aa472b9a::C1(t_188)) };
return r_189;
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_o11(mut v_192: Tstrata_types_Result_1a60211b, mut x_191: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_197: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_198: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_192;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1a60211b::C0(__f0) => {
r_197 = x_191;
}
__nm_Tstrata_types_Result_1a60211b::C1(__f0) => {
let mut v_194: Arc<String>;
let mut t_195: Arc<String>;
let mut t_196: Tstd_Tuple2_c93ae201;
v_194 = __f0;
t_195 = k_strata_kernel_json_de_types_ViewSection_90e174e9_k5ef92db6();
t_196 = Tstd_Tuple2_c93ae201 { f_0: t_195, f_1: v_194 };
r_197 = { let mut __t = x_191; let __v = t_196; __nm_push("strata.kernel.json.de.types.ViewSection", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_198 = r_197;
return r_198;
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_o12(mut v_200: Tstrata_types_Result_ac914ddd, mut x_199: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_205: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_206: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_200;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ac914ddd::C0(__f0) => {
r_205 = x_199;
}
__nm_Tstrata_types_Result_ac914ddd::C1(__f0) => {
let mut v_202: Arc<String>;
let mut t_203: Arc<String>;
let mut t_204: Tstd_Tuple2_c93ae201;
v_202 = __f0;
t_203 = k_strata_kernel_json_de_types_ViewSection_90e174e9_k205ee0cd();
t_204 = Tstd_Tuple2_c93ae201 { f_0: t_203, f_1: v_202 };
r_205 = { let mut __t = x_199; let __v = t_204; __nm_push("strata.kernel.json.de.types.ViewSection", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_206 = r_205;
return r_206;
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_o13(mut v_208: Tstrata_types_Result_45087c4d, mut x_207: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_213: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_214: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_208;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_45087c4d::C0(__f0) => {
r_213 = x_207;
}
__nm_Tstrata_types_Result_45087c4d::C1(__f0) => {
let mut v_210: Arc<String>;
let mut t_211: Arc<String>;
let mut t_212: Tstd_Tuple2_c93ae201;
v_210 = __f0;
t_211 = k_strata_kernel_json_de_types_ViewSection_90e174e9_k224af9ee();
t_212 = Tstd_Tuple2_c93ae201 { f_0: t_211, f_1: v_210 };
r_213 = { let mut __t = x_207; let __v = t_212; __nm_push("strata.kernel.json.de.types.ViewSection", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_214 = r_213;
return r_214;
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_o14(mut v_216: Tstrata_types_Result_45087c4d, mut x_215: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_221: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_222: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_216;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_45087c4d::C0(__f0) => {
r_221 = x_215;
}
__nm_Tstrata_types_Result_45087c4d::C1(__f0) => {
let mut v_218: Arc<String>;
let mut t_219: Arc<String>;
let mut t_220: Tstd_Tuple2_c93ae201;
v_218 = __f0;
t_219 = k_strata_kernel_json_de_types_ViewSection_90e174e9_k1090feef();
t_220 = Tstd_Tuple2_c93ae201 { f_0: t_219, f_1: v_218 };
r_221 = { let mut __t = x_215; let __v = t_220; __nm_push("strata.kernel.json.de.types.ViewSection", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_222 = r_221;
return r_222;
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_o15(mut v_224: Tstrata_types_Result_f41683d1, mut x_223: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_229: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_230: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_224;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
r_229 = x_223;
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
let mut v_226: Arc<String>;
let mut t_227: Arc<String>;
let mut t_228: Tstd_Tuple2_c93ae201;
v_226 = __f0;
t_227 = k_strata_kernel_json_de_types_ViewSection_90e174e9_k58217bd6();
t_228 = Tstd_Tuple2_c93ae201 { f_0: t_227, f_1: v_226 };
r_229 = { let mut __t = x_223; let __v = t_228; __nm_push("strata.kernel.json.de.types.ViewSection", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_230 = r_229;
return r_230;
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_o16(mut v_232: Tstrata_types_Result_8a259804, mut x_231: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_237: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_238: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_232;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8a259804::C0(__f0) => {
r_237 = x_231;
}
__nm_Tstrata_types_Result_8a259804::C1(__f0) => {
let mut v_234: Arc<String>;
let mut t_235: Arc<String>;
let mut t_236: Tstd_Tuple2_c93ae201;
v_234 = __f0;
t_235 = k_strata_kernel_json_de_types_ViewSection_90e174e9_kc767acd4();
t_236 = Tstd_Tuple2_c93ae201 { f_0: t_235, f_1: v_234 };
r_237 = { let mut __t = x_231; let __v = t_236; __nm_push("strata.kernel.json.de.types.ViewSection", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_238 = r_237;
return r_238;
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_o17(mut v_240: Tstrata_types_Result_82beb061, mut x_239: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_245: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_246: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_240;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_82beb061::C0(__f0) => {
r_245 = x_239;
}
__nm_Tstrata_types_Result_82beb061::C1(__f0) => {
let mut v_242: Arc<String>;
let mut t_243: Arc<String>;
let mut t_244: Tstd_Tuple2_c93ae201;
v_242 = __f0;
t_243 = k_strata_kernel_json_de_types_ViewSection_90e174e9_k3421ccc1();
t_244 = Tstd_Tuple2_c93ae201 { f_0: t_243, f_1: v_242 };
r_245 = { let mut __t = x_239; let __v = t_244; __nm_push("strata.kernel.json.de.types.ViewSection", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_246 = r_245;
return r_246;
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_o18(mut v_248: Tstrata_types_Result_7ce0be6c, mut x_247: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_253: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_254: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_248;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_7ce0be6c::C0(__f0) => {
r_253 = x_247;
}
__nm_Tstrata_types_Result_7ce0be6c::C1(__f0) => {
let mut v_250: Arc<String>;
let mut t_251: Arc<String>;
let mut t_252: Tstd_Tuple2_c93ae201;
v_250 = __f0;
t_251 = k_strata_kernel_json_de_types_ViewSection_90e174e9_kd7d4f09c();
t_252 = Tstd_Tuple2_c93ae201 { f_0: t_251, f_1: v_250 };
r_253 = { let mut __t = x_247; let __v = t_252; __nm_push("strata.kernel.json.de.types.ViewSection", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_254 = r_253;
return r_254;
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_o19(mut t_258: Tstd_Tuple2_c93ae201, mut v_262: Tstd_Tuple2_c93ae201, mut t_257: Tstd_Option_28373926) -> Tstd_Option_28373926 {
let mut t_263: u8;
let mut r_264: Tstd_Option_28373926;
let mut r_265: Tstd_Option_28373926;
t_263 = __nm_slt(&*{t_258.f_0.clone()}, &*{v_262.f_0});
if (t_263) != 0 {
r_264 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_258)) };
} else {
r_264 = t_257;
}
r_265 = r_264;
return r_265;
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_o2(mut x_8: Big, mut v_7: Arc<Vec<Tstrata_types_Json>>, mut v_16: Tstrata_types_QueryId, mut v_27: Tstd_Map_be31dcb4) -> Tstrata_types_Result_ef75d7ff {
let mut t_28: Big;
let mut t_29: u8;
let mut r_34: Tstrata_types_Result_45087c4d;
let mut x_35: Tstrata_types_Result_45087c4d;
let mut r_111: Tstrata_types_Result_ef75d7ff;
let mut r_113: Tstrata_types_Result_ef75d7ff;
t_28 = Big::S(2i64);
t_29 = __nm_blt(t_28, x_8.clone());
if (t_29) != 0 {
let mut t_30: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_31: Big;
let mut t_32: Big;
let mut t_33: Tstrata_types_Json;
t_30 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_31 = Big::S(2i64);
t_32 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_31.clone(), Big::S(0i64))) | (__nm_ble(t_32, t_31.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ViewSection", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_33 = v_7[__nm_ix(((__nm_btos(t_31)) as u64))].clone();
r_34 = k_strata_kernel_json_de_array_3951d5c8_u(t_30, t_33);
} else {
r_34 = k_strata_kernel_json_de_types_ViewSection_90e174e9_k453d8b76();
}
x_35 = r_34;
{ let __nm_s = x_35;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_45087c4d::C0(__f0) => {
let mut v_36: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_37: Big;
let mut t_38: u8;
let mut r_43: Tstrata_types_Result_45087c4d;
let mut x_44: Tstrata_types_Result_45087c4d;
let mut r_109: Tstrata_types_Result_ef75d7ff;
v_36 = __f0;
t_37 = Big::S(3i64);
t_38 = __nm_blt(t_37, x_8.clone());
if (t_38) != 0 {
let mut t_39: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_40: Big;
let mut t_41: Big;
let mut t_42: Tstrata_types_Json;
t_39 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_40 = Big::S(3i64);
t_41 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_40.clone(), Big::S(0i64))) | (__nm_ble(t_41, t_40.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ViewSection", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_42 = v_7[__nm_ix(((__nm_btos(t_40)) as u64))].clone();
r_43 = k_strata_kernel_json_de_array_3951d5c8_u(t_39, t_42);
} else {
r_43 = k_strata_kernel_json_de_types_ViewSection_90e174e9_kc767f314();
}
x_44 = r_43;
{ let __nm_s = x_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_45087c4d::C0(__f0) => {
let mut v_45: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_46: Big;
let mut t_47: u8;
let mut r_51: Tstrata_types_Result_f41683d1;
let mut x_52: Tstrata_types_Result_f41683d1;
let mut r_107: Tstrata_types_Result_ef75d7ff;
v_45 = __f0;
t_46 = Big::S(4i64);
t_47 = __nm_blt(t_46, x_8.clone());
if (t_47) != 0 {
let mut t_48: Big;
let mut t_49: Big;
let mut t_50: Tstrata_types_Json;
t_48 = Big::S(4i64);
t_49 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_48.clone(), Big::S(0i64))) | (__nm_ble(t_49, t_48.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ViewSection", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_50 = v_7[__nm_ix(((__nm_btos(t_48)) as u64))].clone();
r_51 = k_strata_kernel_json_de_bool_96e37f39(t_50);
} else {
r_51 = k_strata_kernel_json_de_types_ViewSection_90e174e9_k64086b48();
}
x_52 = r_51;
{ let __nm_s = x_52;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
let mut v_53: u8;
let mut t_54: Big;
let mut t_55: u8;
let mut r_60: Tstrata_types_Result_8a259804;
let mut x_61: Tstrata_types_Result_8a259804;
let mut r_105: Tstrata_types_Result_ef75d7ff;
v_53 = __f0;
t_54 = Big::S(5i64);
t_55 = __nm_blt(t_54, x_8.clone());
if (t_55) != 0 {
let mut t_56: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_b92b7ad2>;
let mut t_57: Big;
let mut t_58: Big;
let mut t_59: Tstrata_types_Json;
t_56 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_b92b7ad2 { k_strata_kernel_json_de_types_AggregateId_8cc95ee0(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_b92b7ad2>) };
t_57 = Big::S(5i64);
t_58 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_57.clone(), Big::S(0i64))) | (__nm_ble(t_58, t_57.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ViewSection", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_59 = v_7[__nm_ix(((__nm_btos(t_57)) as u64))].clone();
r_60 = k_strata_kernel_json_de_option_08f50f44_u(t_56, t_59);
} else {
r_60 = k_strata_kernel_json_de_types_ViewSection_90e174e9_k54855178();
}
x_61 = r_60;
{ let __nm_s = x_61;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8a259804::C0(__f0) => {
let mut v_62: Tstd_Option_b8b0810d;
let mut t_63: Big;
let mut t_64: u8;
let mut r_74: Tstrata_types_Result_82beb061;
let mut x_75: Tstrata_types_Result_82beb061;
let mut r_103: Tstrata_types_Result_ef75d7ff;
v_62 = __f0;
t_63 = Big::S(6i64);
t_64 = __nm_blt(t_63, x_8.clone());
if (t_64) != 0 {
let mut t_65: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_66: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_81c9a660>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_100025a7>>>;
let mut t_67: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>;
let mut t_68: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_81c9a660>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_100025a7>>;
let mut t_69: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_81c9a660>;
let mut t_70: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_100025a7>;
let mut t_71: Big;
let mut t_72: Big;
let mut t_73: Tstrata_types_Json;
t_65 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_66 = k_strata_kernel_json_de_map_d0de35a2(t_65);
t_67 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_key_str_3c875d3e(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) };
t_68 = (&*(t_66))(t_67);
t_69 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_81c9a660 { k_strata_kernel_json_de_types_RowMark_0193f7c0(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_81c9a660>) };
t_70 = (&*(t_68))(t_69);
t_71 = Big::S(6i64);
t_72 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_71.clone(), Big::S(0i64))) | (__nm_ble(t_72, t_71.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ViewSection", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_73 = v_7[__nm_ix(((__nm_btos(t_71)) as u64))].clone();
r_74 = k_strata_kernel_json_de_option_a6b7df99_u(t_70, t_73);
} else {
r_74 = k_strata_kernel_json_de_types_ViewSection_90e174e9_k9deb301e();
}
x_75 = r_74;
{ let __nm_s = x_75;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_82beb061::C0(__f0) => {
let mut v_76: Tstd_Option_cc8dbedf;
let mut t_77: Big;
let mut t_78: u8;
let mut r_88: Tstrata_types_Result_7ce0be6c;
let mut x_89: Tstrata_types_Result_7ce0be6c;
let mut r_101: Tstrata_types_Result_ef75d7ff;
v_76 = __f0;
t_77 = Big::S(7i64);
t_78 = __nm_blt(t_77, x_8.clone());
if (t_78) != 0 {
let mut t_79: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_80: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_052c06a3>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_10ea827d>>>;
let mut t_81: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>;
let mut t_82: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_052c06a3>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_10ea827d>>;
let mut t_83: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_052c06a3>;
let mut t_84: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_10ea827d>;
let mut t_85: Big;
let mut t_86: Big;
let mut t_87: Tstrata_types_Json;
t_79 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_80 = k_strata_kernel_json_de_map_2aa67a03(t_79);
t_81 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_key_str_3c875d3e(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) };
t_82 = (&*(t_80))(t_81);
t_83 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_052c06a3 { k_strata_kernel_json_de_types_RowJoin_534dff22(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_052c06a3>) };
t_84 = (&*(t_82))(t_83);
t_85 = Big::S(7i64);
t_86 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_85.clone(), Big::S(0i64))) | (__nm_ble(t_86, t_85.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ViewSection", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_87 = {v_7}[__nm_ix(((__nm_btos(t_85)) as u64))].clone();
r_88 = k_strata_kernel_json_de_option_40e8bcde_u(t_84, t_87);
} else {
r_88 = k_strata_kernel_json_de_types_ViewSection_90e174e9_kca738530();
}
x_89 = r_88;
{ let __nm_s = x_89;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_7ce0be6c::C0(__f0) => {
let mut v_90: Tstd_Option_6e9b9f74;
let mut t_91: Big;
let mut t_92: u8;
let mut r_99: Tstrata_types_Result_ef75d7ff;
v_90 = __f0;
t_91 = Big::S(8i64);
t_92 = __nm_blt(t_91, x_8.clone());
if (t_92) != 0 {
let mut t_93: Arc<String>;
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
let mut t_96: Arc<String>;
let mut t_97: Arc<String>;
t_93 = k_strata_kernel_json_de_types_ViewSection_90e174e9_k56ce8404();
t_94 = __nm_bdec(x_8);
t_95 = __nm_cat(t_93, &*{t_94});
t_96 = k_strata_kernel_json_de_types_ViewSection_90e174e9_k5995b5b6();
t_97 = __nm_cat(t_95, &*{t_96});
r_99 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C1(t_97)) };
} else {
let mut t_98: Tstrata_types_ViewSection;
t_98 = Tstrata_types_ViewSection { f_0: v_16, f_1: v_27, f_2: v_36, f_3: v_45, f_4: v_53, f_5: v_62, f_6: v_76, f_7: v_90 };
r_99 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C0(t_98)) };
}
r_101 = r_99;
}
__nm_Tstrata_types_Result_7ce0be6c::C1(__f0) => {
let mut v_100: Arc<String>;
v_100 = __f0;
r_101 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C1(v_100)) };
}
_ => {
__nm_trap();
}
}
}
r_103 = r_101;
}
__nm_Tstrata_types_Result_82beb061::C1(__f0) => {
let mut v_102: Arc<String>;
v_102 = __f0;
r_103 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C1(v_102)) };
}
_ => {
__nm_trap();
}
}
}
r_105 = r_103;
}
__nm_Tstrata_types_Result_8a259804::C1(__f0) => {
let mut v_104: Arc<String>;
v_104 = __f0;
r_105 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C1(v_104)) };
}
_ => {
__nm_trap();
}
}
}
r_107 = r_105;
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
let mut v_106: Arc<String>;
v_106 = __f0;
r_107 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C1(v_106)) };
}
_ => {
__nm_trap();
}
}
}
r_109 = r_107;
}
__nm_Tstrata_types_Result_45087c4d::C1(__f0) => {
let mut v_108: Arc<String>;
v_108 = __f0;
r_109 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C1(v_108)) };
}
_ => {
__nm_trap();
}
}
}
r_111 = r_109;
}
__nm_Tstrata_types_Result_45087c4d::C1(__f0) => {
let mut v_110: Arc<String>;
v_110 = __f0;
r_111 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C1(v_110)) };
}
_ => {
__nm_trap();
}
}
}
r_113 = r_111;
return r_113;
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_o3(mut v_116: Tstd_Map_3e2222ea) -> Tstrata_types_Result_ef75d7ff {
let mut t_117: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_118: Arc<String>;
let mut t_119: Tstd_Option_3ee93bd4;
let mut r_122: Tstd_Option_88884a1d;
let mut x_123: Tstd_Option_88884a1d;
let mut t_124: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_125: Arc<String>;
let mut t_126: Tstd_Option_3ee93bd4;
let mut r_132: Tstd_Option_bb34ea62;
let mut x_133: Tstd_Option_bb34ea62;
let mut t_134: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_135: Arc<String>;
let mut t_136: Tstd_Option_3ee93bd4;
let mut r_140: Tstd_Option_0636bcbe;
let mut x_141: Tstd_Option_0636bcbe;
let mut t_142: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_143: Arc<String>;
let mut t_144: Tstd_Option_3ee93bd4;
let mut r_148: Tstd_Option_0636bcbe;
let mut x_149: Tstd_Option_0636bcbe;
let mut t_150: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_151: Arc<String>;
let mut t_152: Tstd_Option_3ee93bd4;
let mut r_155: Tstd_Option_32fdea85;
let mut x_156: Tstd_Option_32fdea85;
let mut t_157: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_158: Arc<String>;
let mut t_159: Tstd_Option_3ee93bd4;
let mut r_163: Tstd_Option_10ef3172;
let mut x_164: Tstd_Option_10ef3172;
let mut t_165: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_166: Arc<String>;
let mut t_167: Tstd_Option_3ee93bd4;
let mut r_176: Tstd_Option_0a0e31bb;
let mut x_177: Tstd_Option_0a0e31bb;
let mut t_178: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_179: Arc<String>;
let mut t_180: Tstd_Option_3ee93bd4;
let mut r_189: Tstd_Option_aa472b9a;
let mut x_190: Tstd_Option_aa472b9a;
let mut x_191: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_198: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_199: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_206: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_207: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_214: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_215: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_222: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_223: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_230: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_231: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_238: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_239: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_246: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_247: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_254: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_255: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_256: Tstd_Option_28373926;
let mut t_257: Tstd_Option_28373926;
let mut t_259: u64;
let mut t_260: u64;
let mut r_308: Tstrata_types_Result_ef75d7ff;
let mut r_309: Tstrata_types_Result_ef75d7ff;
t_117 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_118 = k_strata_kernel_json_de_types_ViewSection_90e174e9_k5ef92db6();
t_119 = k_std_map_get_a108ffd7_u(t_117, v_116.clone(), t_118);
{ let __nm_s = t_119;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_122 = k_strata_kernel_json_de_types_ViewSection_90e174e9_k65da2466();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_120: Tstrata_types_Json;
let mut t_121: Tstrata_types_Result_1a60211b;
v_120 = __f0;
t_121 = k_strata_kernel_json_de_types_QueryId_d198f5ba(v_120);
r_122 = Tstd_Option_88884a1d { v: Arc::new(__nm_Tstd_Option_88884a1d::C1(t_121)) };
}
_ => {
__nm_trap();
}
}
}
x_123 = r_122;
t_124 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_125 = k_strata_kernel_json_de_types_ViewSection_90e174e9_k205ee0cd();
t_126 = k_std_map_get_a108ffd7_u(t_124, v_116.clone(), t_125);
{ let __nm_s = t_126;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_132 = k_strata_kernel_json_de_types_ViewSection_90e174e9_kdcac9272();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_127: Tstrata_types_Json;
v_127 = __f0;
r_132 = k_strata_kernel_json_de_types_ViewSection_90e174e9_o5(v_127);
}
_ => {
__nm_trap();
}
}
}
x_133 = r_132;
t_134 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_135 = k_strata_kernel_json_de_types_ViewSection_90e174e9_k224af9ee();
t_136 = k_std_map_get_a108ffd7_u(t_134, v_116.clone(), t_135);
{ let __nm_s = t_136;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_140 = k_strata_kernel_json_de_types_ViewSection_90e174e9_ka7170872();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_137: Tstrata_types_Json;
v_137 = __f0;
r_140 = k_strata_kernel_json_de_types_ViewSection_90e174e9_o6(v_137);
}
_ => {
__nm_trap();
}
}
}
x_141 = r_140;
t_142 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_143 = k_strata_kernel_json_de_types_ViewSection_90e174e9_k1090feef();
t_144 = k_std_map_get_a108ffd7_u(t_142, v_116.clone(), t_143);
{ let __nm_s = t_144;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_148 = k_strata_kernel_json_de_types_ViewSection_90e174e9_ka7170872();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_145: Tstrata_types_Json;
v_145 = __f0;
r_148 = k_strata_kernel_json_de_types_ViewSection_90e174e9_o7(v_145);
}
_ => {
__nm_trap();
}
}
}
x_149 = r_148;
t_150 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_151 = k_strata_kernel_json_de_types_ViewSection_90e174e9_k58217bd6();
t_152 = k_std_map_get_a108ffd7_u(t_150, v_116.clone(), t_151);
{ let __nm_s = t_152;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_155 = k_strata_kernel_json_de_types_ViewSection_90e174e9_k748b902b();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_153: Tstrata_types_Json;
let mut t_154: Tstrata_types_Result_f41683d1;
v_153 = __f0;
t_154 = k_strata_kernel_json_de_bool_96e37f39(v_153);
r_155 = Tstd_Option_32fdea85 { v: Arc::new(__nm_Tstd_Option_32fdea85::C1(t_154)) };
}
_ => {
__nm_trap();
}
}
}
x_156 = r_155;
t_157 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_158 = k_strata_kernel_json_de_types_ViewSection_90e174e9_kc767acd4();
t_159 = k_std_map_get_a108ffd7_u(t_157, v_116.clone(), t_158);
{ let __nm_s = t_159;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_163 = k_strata_kernel_json_de_types_ViewSection_90e174e9_k22a3eb38();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_160: Tstrata_types_Json;
v_160 = __f0;
r_163 = k_strata_kernel_json_de_types_ViewSection_90e174e9_o8(v_160);
}
_ => {
__nm_trap();
}
}
}
x_164 = r_163;
t_165 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_166 = k_strata_kernel_json_de_types_ViewSection_90e174e9_k3421ccc1();
t_167 = k_std_map_get_a108ffd7_u(t_165, v_116.clone(), t_166);
{ let __nm_s = t_167;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_176 = k_strata_kernel_json_de_types_ViewSection_90e174e9_kf5afbd1d();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_168: Tstrata_types_Json;
v_168 = __f0;
r_176 = k_strata_kernel_json_de_types_ViewSection_90e174e9_o9(v_168);
}
_ => {
__nm_trap();
}
}
}
x_177 = r_176;
t_178 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_179 = k_strata_kernel_json_de_types_ViewSection_90e174e9_kd7d4f09c();
t_180 = k_std_map_get_a108ffd7_u(t_178, v_116, t_179);
{ let __nm_s = t_180;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_189 = k_strata_kernel_json_de_types_ViewSection_90e174e9_kcdc22a66();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_181: Tstrata_types_Json;
v_181 = __f0;
r_189 = k_strata_kernel_json_de_types_ViewSection_90e174e9_o10(v_181);
}
_ => {
__nm_trap();
}
}
}
x_190 = r_189;
x_191 = k_strata_kernel_json_de_types_ViewSection_90e174e9_kaffbfea5();
{ let __nm_s = x_123.clone();
match &*__nm_s.v {
__nm_Tstd_Option_88884a1d::C0 => {
r_198 = x_191;
}
__nm_Tstd_Option_88884a1d::C1(__f0) => {
let mut v_192: Tstrata_types_Result_1a60211b;
v_192 = __f0.clone();
r_198 = k_strata_kernel_json_de_types_ViewSection_90e174e9_o11(v_192, x_191);
}
_ => {
__nm_trap();
}
}
}
x_199 = r_198;
{ let __nm_s = x_133.clone();
match &*__nm_s.v {
__nm_Tstd_Option_bb34ea62::C0 => {
r_206 = x_199;
}
__nm_Tstd_Option_bb34ea62::C1(__f0) => {
let mut v_200: Tstrata_types_Result_ac914ddd;
v_200 = __f0.clone();
r_206 = k_strata_kernel_json_de_types_ViewSection_90e174e9_o12(v_200, x_199);
}
_ => {
__nm_trap();
}
}
}
x_207 = r_206;
{ let __nm_s = x_141.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0636bcbe::C0 => {
r_214 = x_207;
}
__nm_Tstd_Option_0636bcbe::C1(__f0) => {
let mut v_208: Tstrata_types_Result_45087c4d;
v_208 = __f0.clone();
r_214 = k_strata_kernel_json_de_types_ViewSection_90e174e9_o13(v_208, x_207);
}
_ => {
__nm_trap();
}
}
}
x_215 = r_214;
{ let __nm_s = x_149.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0636bcbe::C0 => {
r_222 = x_215;
}
__nm_Tstd_Option_0636bcbe::C1(__f0) => {
let mut v_216: Tstrata_types_Result_45087c4d;
v_216 = __f0.clone();
r_222 = k_strata_kernel_json_de_types_ViewSection_90e174e9_o14(v_216, x_215);
}
_ => {
__nm_trap();
}
}
}
x_223 = r_222;
{ let __nm_s = x_156.clone();
match &*__nm_s.v {
__nm_Tstd_Option_32fdea85::C0 => {
r_230 = x_223;
}
__nm_Tstd_Option_32fdea85::C1(__f0) => {
let mut v_224: Tstrata_types_Result_f41683d1;
v_224 = __f0.clone();
r_230 = k_strata_kernel_json_de_types_ViewSection_90e174e9_o15(v_224, x_223);
}
_ => {
__nm_trap();
}
}
}
x_231 = r_230;
{ let __nm_s = x_164.clone();
match &*__nm_s.v {
__nm_Tstd_Option_10ef3172::C0 => {
r_238 = x_231;
}
__nm_Tstd_Option_10ef3172::C1(__f0) => {
let mut v_232: Tstrata_types_Result_8a259804;
v_232 = __f0.clone();
r_238 = k_strata_kernel_json_de_types_ViewSection_90e174e9_o16(v_232, x_231);
}
_ => {
__nm_trap();
}
}
}
x_239 = r_238;
{ let __nm_s = x_177.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0a0e31bb::C0 => {
r_246 = x_239;
}
__nm_Tstd_Option_0a0e31bb::C1(__f0) => {
let mut v_240: Tstrata_types_Result_82beb061;
v_240 = __f0.clone();
r_246 = k_strata_kernel_json_de_types_ViewSection_90e174e9_o17(v_240, x_239);
}
_ => {
__nm_trap();
}
}
}
x_247 = r_246;
{ let __nm_s = x_190.clone();
match &*__nm_s.v {
__nm_Tstd_Option_aa472b9a::C0 => {
r_254 = x_247;
}
__nm_Tstd_Option_aa472b9a::C1(__f0) => {
let mut v_248: Tstrata_types_Result_7ce0be6c;
v_248 = __f0.clone();
r_254 = k_strata_kernel_json_de_types_ViewSection_90e174e9_o18(v_248, x_247);
}
_ => {
__nm_trap();
}
}
}
x_255 = r_254;
t_256 = k_strata_kernel_json_de_types_ViewSection_90e174e9_k186f9e8d();
t_257 = t_256;
t_259 = 0u64;
t_260 = (x_255.len() as u64);
'l_L_261: loop {
__nm_tick("strata.kernel.json.de.types.ViewSection");
let mut t_258: Tstd_Tuple2_c93ae201;
let mut r_265: Tstd_Option_28373926;
if ((((t_259) >= (t_260)) as u8)) != 0 {
break 'l_L_261;
} else {
}
t_258 = x_255[__nm_ix(t_259)].clone();
{ let __nm_s = t_257.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_265 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_258)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_262: Tstd_Tuple2_c93ae201;
v_262 = __f0.clone();
r_265 = k_strata_kernel_json_de_types_ViewSection_90e174e9_o19(t_258, v_262, t_257);
}
_ => {
__nm_trap();
}
}
}
t_257 = r_265;
t_259 = (t_259).wrapping_add(1u64);
}
{ let __nm_s = t_257;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
r_308 = k_strata_kernel_json_de_types_ViewSection_90e174e9_o4(x_123, x_133, x_141, x_149, x_156, x_164, x_177, x_190);
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_307: Tstd_Tuple2_c93ae201;
v_307 = __f0;
r_308 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C1(v_307.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_309 = r_308;
return r_309;
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_o4(mut x_123: Tstd_Option_88884a1d, mut x_133: Tstd_Option_bb34ea62, mut x_141: Tstd_Option_0636bcbe, mut x_149: Tstd_Option_0636bcbe, mut x_156: Tstd_Option_32fdea85, mut x_164: Tstd_Option_10ef3172, mut x_177: Tstd_Option_0a0e31bb, mut x_190: Tstd_Option_aa472b9a) -> Tstrata_types_Result_ef75d7ff {
let mut r_267: Tstrata_types_Result_1a60211b;
let mut r_306: Tstrata_types_Result_ef75d7ff;
let mut r_308: Tstrata_types_Result_ef75d7ff;
{ let __nm_s = x_123;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_88884a1d::C0 => {
r_267 = k_strata_kernel_json_de_types_ViewSection_90e174e9_kff211b4b();
}
__nm_Tstd_Option_88884a1d::C1(__f0) => {
let mut v_266: Tstrata_types_Result_1a60211b;
v_266 = __f0;
r_267 = v_266;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_267;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1a60211b::C0(__f0) => {
let mut v_268: Tstrata_types_QueryId;
let mut r_270: Tstrata_types_Result_ac914ddd;
let mut r_304: Tstrata_types_Result_ef75d7ff;
v_268 = __f0;
{ let __nm_s = x_133;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_bb34ea62::C0 => {
r_270 = k_strata_kernel_json_de_types_ViewSection_90e174e9_k1b406b01();
}
__nm_Tstd_Option_bb34ea62::C1(__f0) => {
let mut v_269: Tstrata_types_Result_ac914ddd;
v_269 = __f0;
r_270 = v_269;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_270;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ac914ddd::C0(__f0) => {
let mut v_271: Tstd_Map_be31dcb4;
let mut r_273: Tstrata_types_Result_45087c4d;
let mut r_302: Tstrata_types_Result_ef75d7ff;
v_271 = __f0;
{ let __nm_s = x_141;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0636bcbe::C0 => {
r_273 = k_strata_kernel_json_de_types_ViewSection_90e174e9_ke1d8688c();
}
__nm_Tstd_Option_0636bcbe::C1(__f0) => {
let mut v_272: Tstrata_types_Result_45087c4d;
v_272 = __f0;
r_273 = v_272;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_273;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_45087c4d::C0(__f0) => {
let mut v_274: Arc<Vec<Tstrata_types_FieldId>>;
let mut r_276: Tstrata_types_Result_45087c4d;
let mut r_300: Tstrata_types_Result_ef75d7ff;
v_274 = __f0;
{ let __nm_s = x_149;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0636bcbe::C0 => {
r_276 = k_strata_kernel_json_de_types_ViewSection_90e174e9_k04124f41();
}
__nm_Tstd_Option_0636bcbe::C1(__f0) => {
let mut v_275: Tstrata_types_Result_45087c4d;
v_275 = __f0;
r_276 = v_275;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_276;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_45087c4d::C0(__f0) => {
let mut v_277: Arc<Vec<Tstrata_types_FieldId>>;
let mut r_279: Tstrata_types_Result_f41683d1;
let mut r_298: Tstrata_types_Result_ef75d7ff;
v_277 = __f0;
{ let __nm_s = x_156;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_32fdea85::C0 => {
r_279 = k_strata_kernel_json_de_types_ViewSection_90e174e9_kef3e9863();
}
__nm_Tstd_Option_32fdea85::C1(__f0) => {
let mut v_278: Tstrata_types_Result_f41683d1;
v_278 = __f0;
r_279 = v_278;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_279;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
let mut v_280: u8;
let mut r_282: Tstrata_types_Result_8a259804;
let mut r_296: Tstrata_types_Result_ef75d7ff;
v_280 = __f0;
{ let __nm_s = x_164;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_10ef3172::C0 => {
r_282 = k_strata_kernel_json_de_types_ViewSection_90e174e9_k54855178();
}
__nm_Tstd_Option_10ef3172::C1(__f0) => {
let mut v_281: Tstrata_types_Result_8a259804;
v_281 = __f0;
r_282 = v_281;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_282;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8a259804::C0(__f0) => {
let mut v_283: Tstd_Option_b8b0810d;
let mut r_285: Tstrata_types_Result_82beb061;
let mut r_294: Tstrata_types_Result_ef75d7ff;
v_283 = __f0;
{ let __nm_s = x_177;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0a0e31bb::C0 => {
r_285 = k_strata_kernel_json_de_types_ViewSection_90e174e9_k9deb301e();
}
__nm_Tstd_Option_0a0e31bb::C1(__f0) => {
let mut v_284: Tstrata_types_Result_82beb061;
v_284 = __f0;
r_285 = v_284;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_285;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_82beb061::C0(__f0) => {
let mut v_286: Tstd_Option_cc8dbedf;
let mut r_288: Tstrata_types_Result_7ce0be6c;
let mut r_292: Tstrata_types_Result_ef75d7ff;
v_286 = __f0;
{ let __nm_s = x_190;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_aa472b9a::C0 => {
r_288 = k_strata_kernel_json_de_types_ViewSection_90e174e9_kca738530();
}
__nm_Tstd_Option_aa472b9a::C1(__f0) => {
let mut v_287: Tstrata_types_Result_7ce0be6c;
v_287 = __f0;
r_288 = v_287;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_288;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_7ce0be6c::C0(__f0) => {
let mut v_289: Tstd_Option_6e9b9f74;
let mut t_290: Tstrata_types_ViewSection;
v_289 = __f0;
t_290 = Tstrata_types_ViewSection { f_0: v_268, f_1: v_271, f_2: v_274, f_3: v_277, f_4: v_280, f_5: v_283, f_6: v_286, f_7: v_289 };
r_292 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C0(t_290)) };
}
__nm_Tstrata_types_Result_7ce0be6c::C1(__f0) => {
let mut v_291: Arc<String>;
v_291 = __f0;
r_292 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C1(v_291)) };
}
_ => {
__nm_trap();
}
}
}
r_294 = r_292;
}
__nm_Tstrata_types_Result_82beb061::C1(__f0) => {
let mut v_293: Arc<String>;
v_293 = __f0;
r_294 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C1(v_293)) };
}
_ => {
__nm_trap();
}
}
}
r_296 = r_294;
}
__nm_Tstrata_types_Result_8a259804::C1(__f0) => {
let mut v_295: Arc<String>;
v_295 = __f0;
r_296 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C1(v_295)) };
}
_ => {
__nm_trap();
}
}
}
r_298 = r_296;
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
let mut v_297: Arc<String>;
v_297 = __f0;
r_298 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C1(v_297)) };
}
_ => {
__nm_trap();
}
}
}
r_300 = r_298;
}
__nm_Tstrata_types_Result_45087c4d::C1(__f0) => {
let mut v_299: Arc<String>;
v_299 = __f0;
r_300 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C1(v_299)) };
}
_ => {
__nm_trap();
}
}
}
r_302 = r_300;
}
__nm_Tstrata_types_Result_45087c4d::C1(__f0) => {
let mut v_301: Arc<String>;
v_301 = __f0;
r_302 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C1(v_301)) };
}
_ => {
__nm_trap();
}
}
}
r_304 = r_302;
}
__nm_Tstrata_types_Result_ac914ddd::C1(__f0) => {
let mut v_303: Arc<String>;
v_303 = __f0;
r_304 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C1(v_303)) };
}
_ => {
__nm_trap();
}
}
}
r_306 = r_304;
}
__nm_Tstrata_types_Result_1a60211b::C1(__f0) => {
let mut v_305: Arc<String>;
v_305 = __f0;
r_306 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C1(v_305)) };
}
_ => {
__nm_trap();
}
}
}
r_308 = r_306;
return r_308;
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_o5(mut v_127: Tstrata_types_Json) -> Tstd_Option_bb34ea62 {
let mut t_128: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_129: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>;
let mut t_130: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>;
let mut t_131: Tstrata_types_Result_ac914ddd;
let mut r_132: Tstd_Option_bb34ea62;
t_128 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_129 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_key_str_3c875d3e(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) };
t_130 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_f510002f { k_strata_kernel_json_de_types_ArgSource_05524e0e(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>) };
t_131 = k_strata_kernel_json_de_map_124e1bcc_u(t_128, t_129, t_130, v_127);
r_132 = Tstd_Option_bb34ea62 { v: Arc::new(__nm_Tstd_Option_bb34ea62::C1(t_131)) };
return r_132;
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_o6(mut v_137: Tstrata_types_Json) -> Tstd_Option_0636bcbe {
let mut t_138: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_139: Tstrata_types_Result_45087c4d;
let mut r_140: Tstd_Option_0636bcbe;
t_138 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_139 = k_strata_kernel_json_de_array_3951d5c8_u(t_138, v_137);
r_140 = Tstd_Option_0636bcbe { v: Arc::new(__nm_Tstd_Option_0636bcbe::C1(t_139)) };
return r_140;
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_o7(mut v_145: Tstrata_types_Json) -> Tstd_Option_0636bcbe {
let mut t_146: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_147: Tstrata_types_Result_45087c4d;
let mut r_148: Tstd_Option_0636bcbe;
t_146 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_147 = k_strata_kernel_json_de_array_3951d5c8_u(t_146, v_145);
r_148 = Tstd_Option_0636bcbe { v: Arc::new(__nm_Tstd_Option_0636bcbe::C1(t_147)) };
return r_148;
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_o8(mut v_160: Tstrata_types_Json) -> Tstd_Option_10ef3172 {
let mut t_161: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_b92b7ad2>;
let mut t_162: Tstrata_types_Result_8a259804;
let mut r_163: Tstd_Option_10ef3172;
t_161 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_b92b7ad2 { k_strata_kernel_json_de_types_AggregateId_8cc95ee0(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_b92b7ad2>) };
t_162 = k_strata_kernel_json_de_option_08f50f44_u(t_161, v_160);
r_163 = Tstd_Option_10ef3172 { v: Arc::new(__nm_Tstd_Option_10ef3172::C1(t_162)) };
return r_163;
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_o9(mut v_168: Tstrata_types_Json) -> Tstd_Option_0a0e31bb {
let mut t_169: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_170: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_81c9a660>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_100025a7>>>;
let mut t_171: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>;
let mut t_172: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_81c9a660>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_100025a7>>;
let mut t_173: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_81c9a660>;
let mut t_174: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_100025a7>;
let mut t_175: Tstrata_types_Result_82beb061;
let mut r_176: Tstd_Option_0a0e31bb;
t_169 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_170 = k_strata_kernel_json_de_map_d0de35a2(t_169);
t_171 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_key_str_3c875d3e(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) };
t_172 = (&*(t_170))(t_171);
t_173 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_81c9a660 { k_strata_kernel_json_de_types_RowMark_0193f7c0(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_81c9a660>) };
t_174 = (&*(t_172))(t_173);
t_175 = k_strata_kernel_json_de_option_a6b7df99_u(t_174, v_168);
r_176 = Tstd_Option_0a0e31bb { v: Arc::new(__nm_Tstd_Option_0a0e31bb::C1(t_175)) };
return r_176;
}

pub fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_6d293c10 {
let mut r_189: Tstrata_types_Result_6d293c10;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_189 = k_strata_kernel_json_de_types_WorkflowDef_60dd6810_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_71: Tstd_Map_3e2222ea;
v_71 = __f0.clone();
r_189 = k_strata_kernel_json_de_types_WorkflowDef_60dd6810_o1(v_71);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k9d196ced();
r_189 = k_strata_kernel_json_de_invalid_9187998c_u(a0, t_0);
}
}
}
return r_189;
}

fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k070f6850__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k070f6850() -> Arc<String> { __nm_konst(7622939230890731044u64, "k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k070f6850", k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k070f6850__nm_init) }

fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k10da7f16__nm_init() -> Arc<String> {
return Arc::new(String::from("transitions"));
}

pub fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k10da7f16() -> Arc<String> { __nm_konst(8739288188618261407u64, "k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k10da7f16", k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k10da7f16__nm_init) }

fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k15388857__nm_init() -> Tstd_Option_ea54bddb {
return Tstd_Option_ea54bddb { v: Arc::new(__nm_Tstd_Option_ea54bddb::C0) };
}

pub fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k15388857() -> Tstd_Option_ea54bddb { __nm_konst(2210011264121551074u64, "k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k15388857", k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k15388857__nm_init) }

fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k167ad6e2__nm_init() -> Tstd_Option_cfd842d4 {
return Tstd_Option_cfd842d4 { v: Arc::new(__nm_Tstd_Option_cfd842d4::C0) };
}

pub fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k167ad6e2() -> Tstd_Option_cfd842d4 { __nm_konst(7449154634736220150u64, "k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k167ad6e2", k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k167ad6e2__nm_init) }

fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k1b39d049__nm_init() -> Arc<String> {
return Arc::new(String::from("object"));
}

pub fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k1b39d049() -> Arc<String> { __nm_konst(8445195897992437439u64, "k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k1b39d049", k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k1b39d049__nm_init) }

fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k1d31308b__nm_init() -> Tstrata_types_Result_8ab5c1dc {
return Tstrata_types_Result_8ab5c1dc { v: Arc::new(__nm_Tstrata_types_Result_8ab5c1dc::C1(Arc::new(String::from("invalid length 3, expected struct WorkflowDef with 5 elements")))) };
}

pub fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k1d31308b() -> Tstrata_types_Result_8ab5c1dc { __nm_konst(3005077139932453460u64, "k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k1d31308b", k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k1d31308b__nm_init) }

fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k36fcce46__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k36fcce46() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(14243446698940819474u64, "k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k36fcce46", k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k36fcce46__nm_init) }

fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k410ffd2a__nm_init() -> Tstrata_types_Result_b458f903 {
return Tstrata_types_Result_b458f903 { v: Arc::new(__nm_Tstrata_types_Result_b458f903::C1(Arc::new(String::from("invalid length 1, expected struct WorkflowDef with 5 elements")))) };
}

pub fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k410ffd2a() -> Tstrata_types_Result_b458f903 { __nm_konst(13257524709007440411u64, "k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k410ffd2a", k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k410ffd2a__nm_init) }

fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k41156454__nm_init() -> Arc<String> {
return Arc::new(String::from("initial"));
}

pub fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k41156454() -> Arc<String> { __nm_konst(8004865888993253238u64, "k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k41156454", k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k41156454__nm_init) }

fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k41f84cdd__nm_init() -> Arc<String> {
return Arc::new(String::from("id"));
}

pub fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k41f84cdd() -> Arc<String> { __nm_konst(16080339635028221619u64, "k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k41f84cdd", k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k41f84cdd__nm_init) }

fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k43a88c50__nm_init() -> Tstrata_types_Result_68a988c6 {
return Tstrata_types_Result_68a988c6 { v: Arc::new(__nm_Tstrata_types_Result_68a988c6::C1(Arc::new(String::from("missing field `transitions`")))) };
}

pub fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k43a88c50() -> Tstrata_types_Result_68a988c6 { __nm_konst(1388466248153704435u64, "k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k43a88c50", k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k43a88c50__nm_init) }

fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k49fc3114__nm_init() -> Tstrata_types_Result_fda84735 {
return Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(Arc::new(String::from("invalid length 2, expected struct WorkflowDef with 5 elements")))) };
}

pub fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k49fc3114() -> Tstrata_types_Result_fda84735 { __nm_konst(12241395594300603416u64, "k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k49fc3114", k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k49fc3114__nm_init) }

fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k4c22d080__nm_init() -> Tstrata_types_Result_fda84735 {
return Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(Arc::new(String::from("missing field `field`")))) };
}

pub fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k4c22d080() -> Tstrata_types_Result_fda84735 { __nm_konst(1242967568608468486u64, "k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k4c22d080", k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k4c22d080__nm_init) }

fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k5321d30e__nm_init() -> Tstrata_types_Result_68a988c6 {
return Tstrata_types_Result_68a988c6 { v: Arc::new(__nm_Tstrata_types_Result_68a988c6::C1(Arc::new(String::from("invalid length 4, expected struct WorkflowDef with 5 elements")))) };
}

pub fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k5321d30e() -> Tstrata_types_Result_68a988c6 { __nm_konst(12096740937002526177u64, "k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k5321d30e", k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k5321d30e__nm_init) }

fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k5db6c7dd__nm_init() -> Tstrata_types_Result_8ab5c1dc {
return Tstrata_types_Result_8ab5c1dc { v: Arc::new(__nm_Tstrata_types_Result_8ab5c1dc::C1(Arc::new(String::from("missing field `initial`")))) };
}

pub fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k5db6c7dd() -> Tstrata_types_Result_8ab5c1dc { __nm_konst(9523462962189514693u64, "k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k5db6c7dd", k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k5db6c7dd__nm_init) }

fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k6cafd88b__nm_init() -> Tstrata_types_Result_d86628b4 {
return Tstrata_types_Result_d86628b4 { v: Arc::new(__nm_Tstrata_types_Result_d86628b4::C1(Arc::new(String::from("invalid length 0, expected struct WorkflowDef with 5 elements")))) };
}

pub fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k6cafd88b() -> Tstrata_types_Result_d86628b4 { __nm_konst(8970819447028853323u64, "k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k6cafd88b", k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k6cafd88b__nm_init) }

fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k8b3a974d__nm_init() -> Tstrata_types_Result_d86628b4 {
return Tstrata_types_Result_d86628b4 { v: Arc::new(__nm_Tstrata_types_Result_d86628b4::C1(Arc::new(String::from("missing field `id`")))) };
}

pub fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k8b3a974d() -> Tstrata_types_Result_d86628b4 { __nm_konst(4142106528975422909u64, "k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k8b3a974d", k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k8b3a974d__nm_init) }

fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k9d196ced__nm_init() -> Arc<String> {
return Arc::new(String::from("struct WorkflowDef"));
}

pub fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k9d196ced() -> Arc<String> { __nm_konst(8733984856729717346u64, "k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k9d196ced", k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k9d196ced__nm_init) }

fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_ka5f8bc8d__nm_init() -> Tstrata_types_Result_b458f903 {
return Tstrata_types_Result_b458f903 { v: Arc::new(__nm_Tstrata_types_Result_b458f903::C1(Arc::new(String::from("missing field `object`")))) };
}

pub fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_ka5f8bc8d() -> Tstrata_types_Result_b458f903 { __nm_konst(14985019317457635020u64, "k_strata_kernel_json_de_types_WorkflowDef_60dd6810_ka5f8bc8d", k_strata_kernel_json_de_types_WorkflowDef_60dd6810_ka5f8bc8d__nm_init) }

fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_kbb51ddf0__nm_init() -> Arc<String> {
return Arc::new(String::from("field"));
}

pub fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_kbb51ddf0() -> Arc<String> { __nm_konst(6204958579861155291u64, "k_strata_kernel_json_de_types_WorkflowDef_60dd6810_kbb51ddf0", k_strata_kernel_json_de_types_WorkflowDef_60dd6810_kbb51ddf0__nm_init) }

fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_kc03f283a__nm_init() -> Tstd_Option_6287af5a {
return Tstd_Option_6287af5a { v: Arc::new(__nm_Tstd_Option_6287af5a::C0) };
}

pub fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_kc03f283a() -> Tstd_Option_6287af5a { __nm_konst(5278442827742088403u64, "k_strata_kernel_json_de_types_WorkflowDef_60dd6810_kc03f283a", k_strata_kernel_json_de_types_WorkflowDef_60dd6810_kc03f283a__nm_init) }

fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_kcce28297__nm_init() -> Tstd_Option_9a7c65ca {
return Tstd_Option_9a7c65ca { v: Arc::new(__nm_Tstd_Option_9a7c65ca::C0) };
}

pub fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_kcce28297() -> Tstd_Option_9a7c65ca { __nm_konst(12192278082151032268u64, "k_strata_kernel_json_de_types_WorkflowDef_60dd6810_kcce28297", k_strata_kernel_json_de_types_WorkflowDef_60dd6810_kcce28297__nm_init) }

fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_kd98e81b3__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_kd98e81b3() -> Arc<String> { __nm_konst(15221261704975420807u64, "k_strata_kernel_json_de_types_WorkflowDef_60dd6810_kd98e81b3", k_strata_kernel_json_de_types_WorkflowDef_60dd6810_kd98e81b3__nm_init) }

fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_ke3693f66__nm_init() -> Tstd_Option_38e008a3 {
return Tstd_Option_38e008a3 { v: Arc::new(__nm_Tstd_Option_38e008a3::C0) };
}

pub fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_ke3693f66() -> Tstd_Option_38e008a3 { __nm_konst(9593964425836722085u64, "k_strata_kernel_json_de_types_WorkflowDef_60dd6810_ke3693f66", k_strata_kernel_json_de_types_WorkflowDef_60dd6810_ke3693f66__nm_init) }

fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_kee2816e0__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_kee2816e0() -> Tstd_Option_28373926 { __nm_konst(6794274181852034732u64, "k_strata_kernel_json_de_types_WorkflowDef_60dd6810_kee2816e0", k_strata_kernel_json_de_types_WorkflowDef_60dd6810_kee2816e0__nm_init) }

pub fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_6d293c10 {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_d86628b4;
let mut x_15: Tstrata_types_Result_d86628b4;
let mut r_70: Tstrata_types_Result_6d293c10;
let mut r_189: Tstrata_types_Result_6d293c10;
x_8 = __nm_bofu((((v_7.len() as u64)) as u128));
t_9 = Big::S(0i64);
t_10 = __nm_blt(t_9, x_8.clone());
if (t_10) != 0 {
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: Tstrata_types_Json;
t_11 = Big::S(0i64);
t_12 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_11.clone(), Big::S(0i64))) | (__nm_ble(t_12, t_11.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.WorkflowDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_types_WorkflowId_4cd8060c(t_13);
} else {
r_14 = k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k6cafd88b();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d86628b4::C0(__f0) => {
let mut v_16: Tstrata_types_WorkflowId;
let mut t_17: Big;
let mut t_18: u8;
let mut r_22: Tstrata_types_Result_b458f903;
let mut x_23: Tstrata_types_Result_b458f903;
let mut r_68: Tstrata_types_Result_6d293c10;
v_16 = __f0;
t_17 = Big::S(1i64);
t_18 = __nm_blt(t_17, x_8.clone());
if (t_18) != 0 {
let mut t_19: Big;
let mut t_20: Big;
let mut t_21: Tstrata_types_Json;
t_19 = Big::S(1i64);
t_20 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_19.clone(), Big::S(0i64))) | (__nm_ble(t_20, t_19.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.WorkflowDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_21 = v_7[__nm_ix(((__nm_btos(t_19)) as u64))].clone();
r_22 = k_strata_kernel_json_de_types_ObjectTypeId_8f337c83(t_21);
} else {
r_22 = k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k410ffd2a();
}
x_23 = r_22;
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
let mut v_24: Tstrata_types_ObjectTypeId;
let mut t_25: Big;
let mut t_26: u8;
let mut r_30: Tstrata_types_Result_fda84735;
let mut x_31: Tstrata_types_Result_fda84735;
let mut r_66: Tstrata_types_Result_6d293c10;
v_24 = __f0;
t_25 = Big::S(2i64);
t_26 = __nm_blt(t_25, x_8.clone());
if (t_26) != 0 {
let mut t_27: Big;
let mut t_28: Big;
let mut t_29: Tstrata_types_Json;
t_27 = Big::S(2i64);
t_28 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_27.clone(), Big::S(0i64))) | (__nm_ble(t_28, t_27.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.WorkflowDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_29 = v_7[__nm_ix(((__nm_btos(t_27)) as u64))].clone();
r_30 = k_strata_kernel_json_de_types_FieldId_b1ab4992(t_29);
} else {
r_30 = k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k49fc3114();
}
x_31 = r_30;
{ let __nm_s = x_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
let mut v_32: Tstrata_types_FieldId;
let mut t_33: Big;
let mut t_34: u8;
let mut r_40: Tstrata_types_Result_8ab5c1dc;
let mut x_41: Tstrata_types_Result_8ab5c1dc;
let mut r_64: Tstrata_types_Result_6d293c10;
v_32 = __f0;
t_33 = Big::S(3i64);
t_34 = __nm_blt(t_33, x_8.clone());
if (t_34) != 0 {
let mut t_35: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_36: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_37: Big;
let mut t_38: Big;
let mut t_39: Tstrata_types_Json;
t_35 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_36 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_37 = Big::S(3i64);
t_38 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_37.clone(), Big::S(0i64))) | (__nm_ble(t_38, t_37.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.WorkflowDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_39 = v_7[__nm_ix(((__nm_btos(t_37)) as u64))].clone();
r_40 = k_strata_kernel_json_de_distinct_set_104bb57d_u(t_35, t_36, t_39);
} else {
r_40 = k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k1d31308b();
}
x_41 = r_40;
{ let __nm_s = x_41;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8ab5c1dc::C0(__f0) => {
let mut v_42: Tstd_Set_284063f7;
let mut t_43: Big;
let mut t_44: u8;
let mut r_49: Tstrata_types_Result_68a988c6;
let mut x_50: Tstrata_types_Result_68a988c6;
let mut r_62: Tstrata_types_Result_6d293c10;
v_42 = __f0;
t_43 = Big::S(4i64);
t_44 = __nm_blt(t_43, x_8.clone());
if (t_44) != 0 {
let mut t_45: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_825d0997>;
let mut t_46: Big;
let mut t_47: Big;
let mut t_48: Tstrata_types_Json;
t_45 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_825d0997 { k_strata_kernel_json_de_types_WorkflowTran_39a378e2(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_825d0997>) };
t_46 = Big::S(4i64);
t_47 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_46.clone(), Big::S(0i64))) | (__nm_ble(t_47, t_46.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.WorkflowDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_48 = {v_7}[__nm_ix(((__nm_btos(t_46)) as u64))].clone();
r_49 = k_strata_kernel_json_de_array_0fe1d799_u(t_45, t_48);
} else {
r_49 = k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k5321d30e();
}
x_50 = r_49;
{ let __nm_s = x_50;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_68a988c6::C0(__f0) => {
let mut v_51: Arc<Vec<Tstrata_types_WorkflowTransition>>;
let mut t_52: Big;
let mut t_53: u8;
let mut r_60: Tstrata_types_Result_6d293c10;
v_51 = __f0;
t_52 = Big::S(5i64);
t_53 = __nm_blt(t_52, x_8.clone());
if (t_53) != 0 {
let mut t_54: Arc<String>;
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
t_54 = k_strata_kernel_json_de_types_WorkflowDef_60dd6810_kd98e81b3();
t_55 = __nm_bdec(x_8);
t_56 = __nm_cat(t_54, &*{t_55});
t_57 = k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k070f6850();
t_58 = __nm_cat(t_56, &*{t_57});
r_60 = Tstrata_types_Result_6d293c10 { v: Arc::new(__nm_Tstrata_types_Result_6d293c10::C1(t_58)) };
} else {
let mut t_59: Tstrata_types_WorkflowDef;
t_59 = Tstrata_types_WorkflowDef { f_0: v_16, f_1: v_24, f_2: v_32, f_3: v_42, f_4: v_51 };
r_60 = Tstrata_types_Result_6d293c10 { v: Arc::new(__nm_Tstrata_types_Result_6d293c10::C0(t_59)) };
}
r_62 = r_60;
}
__nm_Tstrata_types_Result_68a988c6::C1(__f0) => {
let mut v_61: Arc<String>;
v_61 = __f0;
r_62 = Tstrata_types_Result_6d293c10 { v: Arc::new(__nm_Tstrata_types_Result_6d293c10::C1(v_61)) };
}
_ => {
__nm_trap();
}
}
}
r_64 = r_62;
}
__nm_Tstrata_types_Result_8ab5c1dc::C1(__f0) => {
let mut v_63: Arc<String>;
v_63 = __f0;
r_64 = Tstrata_types_Result_6d293c10 { v: Arc::new(__nm_Tstrata_types_Result_6d293c10::C1(v_63)) };
}
_ => {
__nm_trap();
}
}
}
r_66 = r_64;
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
let mut v_65: Arc<String>;
v_65 = __f0;
r_66 = Tstrata_types_Result_6d293c10 { v: Arc::new(__nm_Tstrata_types_Result_6d293c10::C1(v_65)) };
}
_ => {
__nm_trap();
}
}
}
r_68 = r_66;
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_67: Arc<String>;
v_67 = __f0;
r_68 = Tstrata_types_Result_6d293c10 { v: Arc::new(__nm_Tstrata_types_Result_6d293c10::C1(v_67)) };
}
_ => {
__nm_trap();
}
}
}
r_70 = r_68;
}
__nm_Tstrata_types_Result_d86628b4::C1(__f0) => {
let mut v_69: Arc<String>;
v_69 = __f0;
r_70 = Tstrata_types_Result_6d293c10 { v: Arc::new(__nm_Tstrata_types_Result_6d293c10::C1(v_69)) };
}
_ => {
__nm_trap();
}
}
}
r_189 = r_70;
return r_189;
}

pub fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_o1(mut v_71: Tstd_Map_3e2222ea) -> Tstrata_types_Result_6d293c10 {
let mut t_72: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_73: Arc<String>;
let mut t_74: Tstd_Option_3ee93bd4;
let mut r_77: Tstd_Option_9a7c65ca;
let mut x_78: Tstd_Option_9a7c65ca;
let mut t_79: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_80: Arc<String>;
let mut t_81: Tstd_Option_3ee93bd4;
let mut r_84: Tstd_Option_6287af5a;
let mut x_85: Tstd_Option_6287af5a;
let mut t_86: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_87: Arc<String>;
let mut t_88: Tstd_Option_3ee93bd4;
let mut r_91: Tstd_Option_ea54bddb;
let mut x_92: Tstd_Option_ea54bddb;
let mut t_93: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_94: Arc<String>;
let mut t_95: Tstd_Option_3ee93bd4;
let mut r_100: Tstd_Option_cfd842d4;
let mut x_101: Tstd_Option_cfd842d4;
let mut t_102: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_103: Arc<String>;
let mut t_104: Tstd_Option_3ee93bd4;
let mut r_108: Tstd_Option_38e008a3;
let mut x_109: Tstd_Option_38e008a3;
let mut x_110: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_117: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_118: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_125: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_126: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_133: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_134: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_141: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_142: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_149: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_150: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_151: Tstd_Option_28373926;
let mut t_152: Tstd_Option_28373926;
let mut t_154: u64;
let mut t_155: u64;
let mut r_188: Tstrata_types_Result_6d293c10;
let mut r_189: Tstrata_types_Result_6d293c10;
t_72 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_73 = k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k41f84cdd();
t_74 = k_std_map_get_a108ffd7_u(t_72, v_71.clone(), t_73);
{ let __nm_s = t_74;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_77 = k_strata_kernel_json_de_types_WorkflowDef_60dd6810_kcce28297();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_75: Tstrata_types_Json;
let mut t_76: Tstrata_types_Result_d86628b4;
v_75 = __f0;
t_76 = k_strata_kernel_json_de_types_WorkflowId_4cd8060c(v_75);
r_77 = Tstd_Option_9a7c65ca { v: Arc::new(__nm_Tstd_Option_9a7c65ca::C1(t_76)) };
}
_ => {
__nm_trap();
}
}
}
x_78 = r_77;
t_79 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_80 = k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k1b39d049();
t_81 = k_std_map_get_a108ffd7_u(t_79, v_71.clone(), t_80);
{ let __nm_s = t_81;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_84 = k_strata_kernel_json_de_types_WorkflowDef_60dd6810_kc03f283a();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_82: Tstrata_types_Json;
let mut t_83: Tstrata_types_Result_b458f903;
v_82 = __f0;
t_83 = k_strata_kernel_json_de_types_ObjectTypeId_8f337c83(v_82);
r_84 = Tstd_Option_6287af5a { v: Arc::new(__nm_Tstd_Option_6287af5a::C1(t_83)) };
}
_ => {
__nm_trap();
}
}
}
x_85 = r_84;
t_86 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_87 = k_strata_kernel_json_de_types_WorkflowDef_60dd6810_kbb51ddf0();
t_88 = k_std_map_get_a108ffd7_u(t_86, v_71.clone(), t_87);
{ let __nm_s = t_88;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_91 = k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k15388857();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_89: Tstrata_types_Json;
let mut t_90: Tstrata_types_Result_fda84735;
v_89 = __f0;
t_90 = k_strata_kernel_json_de_types_FieldId_b1ab4992(v_89);
r_91 = Tstd_Option_ea54bddb { v: Arc::new(__nm_Tstd_Option_ea54bddb::C1(t_90)) };
}
_ => {
__nm_trap();
}
}
}
x_92 = r_91;
t_93 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_94 = k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k41156454();
t_95 = k_std_map_get_a108ffd7_u(t_93, v_71.clone(), t_94);
{ let __nm_s = t_95;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_100 = k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k167ad6e2();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_96: Tstrata_types_Json;
v_96 = __f0;
r_100 = k_strata_kernel_json_de_types_WorkflowDef_60dd6810_o3(v_96);
}
_ => {
__nm_trap();
}
}
}
x_101 = r_100;
t_102 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_103 = k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k10da7f16();
t_104 = k_std_map_get_a108ffd7_u(t_102, v_71, t_103);
{ let __nm_s = t_104;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_108 = k_strata_kernel_json_de_types_WorkflowDef_60dd6810_ke3693f66();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_105: Tstrata_types_Json;
v_105 = __f0;
r_108 = k_strata_kernel_json_de_types_WorkflowDef_60dd6810_o4(v_105);
}
_ => {
__nm_trap();
}
}
}
x_109 = r_108;
x_110 = k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k36fcce46();
{ let __nm_s = x_78.clone();
match &*__nm_s.v {
__nm_Tstd_Option_9a7c65ca::C0 => {
r_117 = x_110;
}
__nm_Tstd_Option_9a7c65ca::C1(__f0) => {
let mut v_111: Tstrata_types_Result_d86628b4;
v_111 = __f0.clone();
r_117 = k_strata_kernel_json_de_types_WorkflowDef_60dd6810_o5(v_111, x_110);
}
_ => {
__nm_trap();
}
}
}
x_118 = r_117;
{ let __nm_s = x_85.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6287af5a::C0 => {
r_125 = x_118;
}
__nm_Tstd_Option_6287af5a::C1(__f0) => {
let mut v_119: Tstrata_types_Result_b458f903;
v_119 = __f0.clone();
r_125 = k_strata_kernel_json_de_types_WorkflowDef_60dd6810_o6(v_119, x_118);
}
_ => {
__nm_trap();
}
}
}
x_126 = r_125;
{ let __nm_s = x_92.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ea54bddb::C0 => {
r_133 = x_126;
}
__nm_Tstd_Option_ea54bddb::C1(__f0) => {
let mut v_127: Tstrata_types_Result_fda84735;
v_127 = __f0.clone();
r_133 = k_strata_kernel_json_de_types_WorkflowDef_60dd6810_o7(v_127, x_126);
}
_ => {
__nm_trap();
}
}
}
x_134 = r_133;
{ let __nm_s = x_101.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cfd842d4::C0 => {
r_141 = x_134;
}
__nm_Tstd_Option_cfd842d4::C1(__f0) => {
let mut v_135: Tstrata_types_Result_8ab5c1dc;
v_135 = __f0.clone();
r_141 = k_strata_kernel_json_de_types_WorkflowDef_60dd6810_o8(v_135, x_134);
}
_ => {
__nm_trap();
}
}
}
x_142 = r_141;
{ let __nm_s = x_109.clone();
match &*__nm_s.v {
__nm_Tstd_Option_38e008a3::C0 => {
r_149 = x_142;
}
__nm_Tstd_Option_38e008a3::C1(__f0) => {
let mut v_143: Tstrata_types_Result_68a988c6;
v_143 = __f0.clone();
r_149 = k_strata_kernel_json_de_types_WorkflowDef_60dd6810_o9(v_143, x_142);
}
_ => {
__nm_trap();
}
}
}
x_150 = r_149;
t_151 = k_strata_kernel_json_de_types_WorkflowDef_60dd6810_kee2816e0();
t_152 = t_151;
t_154 = 0u64;
t_155 = (x_150.len() as u64);
'l_L_156: loop {
__nm_tick("strata.kernel.json.de.types.WorkflowDef");
let mut t_153: Tstd_Tuple2_c93ae201;
let mut r_160: Tstd_Option_28373926;
if ((((t_154) >= (t_155)) as u8)) != 0 {
break 'l_L_156;
} else {
}
t_153 = x_150[__nm_ix(t_154)].clone();
{ let __nm_s = t_152.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_160 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_153)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_157: Tstd_Tuple2_c93ae201;
v_157 = __f0.clone();
r_160 = k_strata_kernel_json_de_types_WorkflowDef_60dd6810_o10(t_153, v_157, t_152);
}
_ => {
__nm_trap();
}
}
}
t_152 = r_160;
t_154 = (t_154).wrapping_add(1u64);
}
{ let __nm_s = t_152;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
r_188 = k_strata_kernel_json_de_types_WorkflowDef_60dd6810_o2(x_78, x_85, x_92, x_101, x_109);
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_187: Tstd_Tuple2_c93ae201;
v_187 = __f0;
r_188 = Tstrata_types_Result_6d293c10 { v: Arc::new(__nm_Tstrata_types_Result_6d293c10::C1(v_187.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_189 = r_188;
return r_189;
}

pub fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_o10(mut t_153: Tstd_Tuple2_c93ae201, mut v_157: Tstd_Tuple2_c93ae201, mut t_152: Tstd_Option_28373926) -> Tstd_Option_28373926 {
let mut t_158: u8;
let mut r_159: Tstd_Option_28373926;
let mut r_160: Tstd_Option_28373926;
t_158 = __nm_slt(&*{t_153.f_0.clone()}, &*{v_157.f_0});
if (t_158) != 0 {
r_159 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_153)) };
} else {
r_159 = t_152;
}
r_160 = r_159;
return r_160;
}

pub fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_o2(mut x_78: Tstd_Option_9a7c65ca, mut x_85: Tstd_Option_6287af5a, mut x_92: Tstd_Option_ea54bddb, mut x_101: Tstd_Option_cfd842d4, mut x_109: Tstd_Option_38e008a3) -> Tstrata_types_Result_6d293c10 {
let mut r_162: Tstrata_types_Result_d86628b4;
let mut r_186: Tstrata_types_Result_6d293c10;
let mut r_188: Tstrata_types_Result_6d293c10;
{ let __nm_s = x_78;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9a7c65ca::C0 => {
r_162 = k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k8b3a974d();
}
__nm_Tstd_Option_9a7c65ca::C1(__f0) => {
let mut v_161: Tstrata_types_Result_d86628b4;
v_161 = __f0;
r_162 = v_161;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_162;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d86628b4::C0(__f0) => {
let mut v_163: Tstrata_types_WorkflowId;
let mut r_165: Tstrata_types_Result_b458f903;
let mut r_184: Tstrata_types_Result_6d293c10;
v_163 = __f0;
{ let __nm_s = x_85;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6287af5a::C0 => {
r_165 = k_strata_kernel_json_de_types_WorkflowDef_60dd6810_ka5f8bc8d();
}
__nm_Tstd_Option_6287af5a::C1(__f0) => {
let mut v_164: Tstrata_types_Result_b458f903;
v_164 = __f0;
r_165 = v_164;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_165;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
let mut v_166: Tstrata_types_ObjectTypeId;
let mut r_168: Tstrata_types_Result_fda84735;
let mut r_182: Tstrata_types_Result_6d293c10;
v_166 = __f0;
{ let __nm_s = x_92;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ea54bddb::C0 => {
r_168 = k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k4c22d080();
}
__nm_Tstd_Option_ea54bddb::C1(__f0) => {
let mut v_167: Tstrata_types_Result_fda84735;
v_167 = __f0;
r_168 = v_167;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_168;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
let mut v_169: Tstrata_types_FieldId;
let mut r_171: Tstrata_types_Result_8ab5c1dc;
let mut r_180: Tstrata_types_Result_6d293c10;
v_169 = __f0;
{ let __nm_s = x_101;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cfd842d4::C0 => {
r_171 = k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k5db6c7dd();
}
__nm_Tstd_Option_cfd842d4::C1(__f0) => {
let mut v_170: Tstrata_types_Result_8ab5c1dc;
v_170 = __f0;
r_171 = v_170;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_171;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8ab5c1dc::C0(__f0) => {
let mut v_172: Tstd_Set_284063f7;
let mut r_174: Tstrata_types_Result_68a988c6;
let mut r_178: Tstrata_types_Result_6d293c10;
v_172 = __f0;
{ let __nm_s = x_109;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_38e008a3::C0 => {
r_174 = k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k43a88c50();
}
__nm_Tstd_Option_38e008a3::C1(__f0) => {
let mut v_173: Tstrata_types_Result_68a988c6;
v_173 = __f0;
r_174 = v_173;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_174;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_68a988c6::C0(__f0) => {
let mut v_175: Arc<Vec<Tstrata_types_WorkflowTransition>>;
let mut t_176: Tstrata_types_WorkflowDef;
v_175 = __f0;
t_176 = Tstrata_types_WorkflowDef { f_0: v_163, f_1: v_166, f_2: v_169, f_3: v_172, f_4: v_175 };
r_178 = Tstrata_types_Result_6d293c10 { v: Arc::new(__nm_Tstrata_types_Result_6d293c10::C0(t_176)) };
}
__nm_Tstrata_types_Result_68a988c6::C1(__f0) => {
let mut v_177: Arc<String>;
v_177 = __f0;
r_178 = Tstrata_types_Result_6d293c10 { v: Arc::new(__nm_Tstrata_types_Result_6d293c10::C1(v_177)) };
}
_ => {
__nm_trap();
}
}
}
r_180 = r_178;
}
__nm_Tstrata_types_Result_8ab5c1dc::C1(__f0) => {
let mut v_179: Arc<String>;
v_179 = __f0;
r_180 = Tstrata_types_Result_6d293c10 { v: Arc::new(__nm_Tstrata_types_Result_6d293c10::C1(v_179)) };
}
_ => {
__nm_trap();
}
}
}
r_182 = r_180;
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
let mut v_181: Arc<String>;
v_181 = __f0;
r_182 = Tstrata_types_Result_6d293c10 { v: Arc::new(__nm_Tstrata_types_Result_6d293c10::C1(v_181)) };
}
_ => {
__nm_trap();
}
}
}
r_184 = r_182;
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_183: Arc<String>;
v_183 = __f0;
r_184 = Tstrata_types_Result_6d293c10 { v: Arc::new(__nm_Tstrata_types_Result_6d293c10::C1(v_183)) };
}
_ => {
__nm_trap();
}
}
}
r_186 = r_184;
}
__nm_Tstrata_types_Result_d86628b4::C1(__f0) => {
let mut v_185: Arc<String>;
v_185 = __f0;
r_186 = Tstrata_types_Result_6d293c10 { v: Arc::new(__nm_Tstrata_types_Result_6d293c10::C1(v_185)) };
}
_ => {
__nm_trap();
}
}
}
r_188 = r_186;
return r_188;
}

pub fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_o3(mut v_96: Tstrata_types_Json) -> Tstd_Option_cfd842d4 {
let mut t_97: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_98: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_99: Tstrata_types_Result_8ab5c1dc;
let mut r_100: Tstd_Option_cfd842d4;
t_97 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_98 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_99 = k_strata_kernel_json_de_distinct_set_104bb57d_u(t_97, t_98, v_96);
r_100 = Tstd_Option_cfd842d4 { v: Arc::new(__nm_Tstd_Option_cfd842d4::C1(t_99)) };
return r_100;
}

pub fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_o4(mut v_105: Tstrata_types_Json) -> Tstd_Option_38e008a3 {
let mut t_106: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_825d0997>;
let mut t_107: Tstrata_types_Result_68a988c6;
let mut r_108: Tstd_Option_38e008a3;
t_106 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_825d0997 { k_strata_kernel_json_de_types_WorkflowTran_39a378e2(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_825d0997>) };
t_107 = k_strata_kernel_json_de_array_0fe1d799_u(t_106, v_105);
r_108 = Tstd_Option_38e008a3 { v: Arc::new(__nm_Tstd_Option_38e008a3::C1(t_107)) };
return r_108;
}

pub fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_o5(mut v_111: Tstrata_types_Result_d86628b4, mut x_110: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_116: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_117: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_111;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d86628b4::C0(__f0) => {
r_116 = x_110;
}
__nm_Tstrata_types_Result_d86628b4::C1(__f0) => {
let mut v_113: Arc<String>;
let mut t_114: Arc<String>;
let mut t_115: Tstd_Tuple2_c93ae201;
v_113 = __f0;
t_114 = k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k41f84cdd();
t_115 = Tstd_Tuple2_c93ae201 { f_0: t_114, f_1: v_113 };
r_116 = { let mut __t = x_110; let __v = t_115; __nm_push("strata.kernel.json.de.types.WorkflowDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_117 = r_116;
return r_117;
}

pub fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_o6(mut v_119: Tstrata_types_Result_b458f903, mut x_118: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_124: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_125: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_119;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
r_124 = x_118;
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_121: Arc<String>;
let mut t_122: Arc<String>;
let mut t_123: Tstd_Tuple2_c93ae201;
v_121 = __f0;
t_122 = k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k1b39d049();
t_123 = Tstd_Tuple2_c93ae201 { f_0: t_122, f_1: v_121 };
r_124 = { let mut __t = x_118; let __v = t_123; __nm_push("strata.kernel.json.de.types.WorkflowDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_125 = r_124;
return r_125;
}

pub fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_o7(mut v_127: Tstrata_types_Result_fda84735, mut x_126: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_132: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_133: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_127;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
r_132 = x_126;
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
let mut v_129: Arc<String>;
let mut t_130: Arc<String>;
let mut t_131: Tstd_Tuple2_c93ae201;
v_129 = __f0;
t_130 = k_strata_kernel_json_de_types_WorkflowDef_60dd6810_kbb51ddf0();
t_131 = Tstd_Tuple2_c93ae201 { f_0: t_130, f_1: v_129 };
r_132 = { let mut __t = x_126; let __v = t_131; __nm_push("strata.kernel.json.de.types.WorkflowDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_133 = r_132;
return r_133;
}

pub fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_o8(mut v_135: Tstrata_types_Result_8ab5c1dc, mut x_134: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_140: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_141: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_135;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8ab5c1dc::C0(__f0) => {
r_140 = x_134;
}
__nm_Tstrata_types_Result_8ab5c1dc::C1(__f0) => {
let mut v_137: Arc<String>;
let mut t_138: Arc<String>;
let mut t_139: Tstd_Tuple2_c93ae201;
v_137 = __f0;
t_138 = k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k41156454();
t_139 = Tstd_Tuple2_c93ae201 { f_0: t_138, f_1: v_137 };
r_140 = { let mut __t = x_134; let __v = t_139; __nm_push("strata.kernel.json.de.types.WorkflowDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_141 = r_140;
return r_141;
}

pub fn k_strata_kernel_json_de_types_WorkflowDef_60dd6810_o9(mut v_143: Tstrata_types_Result_68a988c6, mut x_142: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_148: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_149: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_143;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_68a988c6::C0(__f0) => {
r_148 = x_142;
}
__nm_Tstrata_types_Result_68a988c6::C1(__f0) => {
let mut v_145: Arc<String>;
let mut t_146: Arc<String>;
let mut t_147: Tstd_Tuple2_c93ae201;
v_145 = __f0;
t_146 = k_strata_kernel_json_de_types_WorkflowDef_60dd6810_k10da7f16();
t_147 = Tstd_Tuple2_c93ae201 { f_0: t_146, f_1: v_145 };
r_148 = { let mut __t = x_142; let __v = t_147; __nm_push("strata.kernel.json.de.types.WorkflowDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_149 = r_148;
return r_149;
}

pub fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_825d0997 {
let mut r_193: Tstrata_types_Result_825d0997;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_193 = k_strata_kernel_json_de_types_WorkflowTran_39a378e2_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_73: Tstd_Map_3e2222ea;
v_73 = __f0.clone();
r_193 = k_strata_kernel_json_de_types_WorkflowTran_39a378e2_o1(v_73);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k3b1d9b23();
r_193 = k_strata_kernel_json_de_invalid_8a9702e8_u(a0, t_0);
}
}
}
return r_193;
}

fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k02f5de98__nm_init() -> Tstrata_types_Result_335fe3b6 {
return Tstrata_types_Result_335fe3b6 { v: Arc::new(__nm_Tstrata_types_Result_335fe3b6::C1(Arc::new(String::from("missing field `set`")))) };
}

pub fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k02f5de98() -> Tstrata_types_Result_335fe3b6 { __nm_konst(5266705629173839781u64, "k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k02f5de98", k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k02f5de98__nm_init) }

fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k0c06577f__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k0c06577f() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(13767680666368230462u64, "k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k0c06577f", k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k0c06577f__nm_init) }

fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k0e166967__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `from`")))) };
}

pub fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k0e166967() -> Tstrata_types_Result_bf59562b { __nm_konst(2124753948704317218u64, "k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k0e166967", k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k0e166967__nm_init) }

fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k1f943ab1__nm_init() -> Tstrata_types_Result_9f986ba3 {
let mut t_0: Tstd_Option_28e54c83;
t_0 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
return Tstrata_types_Result_9f986ba3 { v: Arc::new(__nm_Tstrata_types_Result_9f986ba3::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k1f943ab1() -> Tstrata_types_Result_9f986ba3 { __nm_konst(3941844472868563762u64, "k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k1f943ab1", k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k1f943ab1__nm_init) }

fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k28cc535e__nm_init() -> Arc<String> {
return Arc::new(String::from("guard"));
}

pub fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k28cc535e() -> Arc<String> { __nm_konst(10063465824170519063u64, "k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k28cc535e", k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k28cc535e__nm_init) }

fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k2ee1cc42__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k2ee1cc42() -> Arc<String> { __nm_konst(10857332837967233426u64, "k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k2ee1cc42", k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k2ee1cc42__nm_init) }

fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k3b1d9b23__nm_init() -> Arc<String> {
return Arc::new(String::from("struct WorkflowTransition"));
}

pub fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k3b1d9b23() -> Arc<String> { __nm_konst(8445880437515391860u64, "k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k3b1d9b23", k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k3b1d9b23__nm_init) }

fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k3e951850__nm_init() -> Tstd_Option_a83db5d0 {
return Tstd_Option_a83db5d0 { v: Arc::new(__nm_Tstd_Option_a83db5d0::C0) };
}

pub fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k3e951850() -> Tstd_Option_a83db5d0 { __nm_konst(6671157689767480013u64, "k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k3e951850", k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k3e951850__nm_init) }

fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k4ee1ad2a__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("invalid length 0, expected struct WorkflowTransition with 5 elements")))) };
}

pub fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k4ee1ad2a() -> Tstrata_types_Result_bf59562b { __nm_konst(2538231937486626129u64, "k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k4ee1ad2a", k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k4ee1ad2a__nm_init) }

fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k4fc10710__nm_init() -> Tstrata_types_Result_335fe3b6 {
return Tstrata_types_Result_335fe3b6 { v: Arc::new(__nm_Tstrata_types_Result_335fe3b6::C1(Arc::new(String::from("invalid length 4, expected struct WorkflowTransition with 5 elements")))) };
}

pub fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k4fc10710() -> Tstrata_types_Result_335fe3b6 { __nm_konst(6698543092488367299u64, "k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k4fc10710", k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k4fc10710__nm_init) }

fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k5048641b__nm_init() -> Arc<String> {
return Arc::new(String::from("name"));
}

pub fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k5048641b() -> Arc<String> { __nm_konst(15919874470971077211u64, "k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k5048641b", k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k5048641b__nm_init) }

fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k5f1043c9__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k5f1043c9() -> Arc<String> { __nm_konst(2242908714707369505u64, "k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k5f1043c9", k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k5f1043c9__nm_init) }

fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k84588b9a__nm_init() -> Tstd_Option_f2e77094 {
return Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C0) };
}

pub fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k84588b9a() -> Tstd_Option_f2e77094 { __nm_konst(10991002283867547301u64, "k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k84588b9a", k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k84588b9a__nm_init) }

fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k9aa9b414__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k9aa9b414() -> Tstd_Option_28373926 { __nm_konst(1187991652865058089u64, "k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k9aa9b414", k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k9aa9b414__nm_init) }

fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_kaa158d4b__nm_init() -> Arc<String> {
return Arc::new(String::from("set"));
}

pub fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_kaa158d4b() -> Arc<String> { __nm_konst(7804834972480759035u64, "k_strata_kernel_json_de_types_WorkflowTran_39a378e2_kaa158d4b", k_strata_kernel_json_de_types_WorkflowTran_39a378e2_kaa158d4b__nm_init) }

fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_kcb6473ca__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `name`")))) };
}

pub fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_kcb6473ca() -> Tstrata_types_Result_bf59562b { __nm_konst(8966657398702175414u64, "k_strata_kernel_json_de_types_WorkflowTran_39a378e2_kcb6473ca", k_strata_kernel_json_de_types_WorkflowTran_39a378e2_kcb6473ca__nm_init) }

fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_kd17c8123__nm_init() -> Arc<String> {
return Arc::new(String::from("from"));
}

pub fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_kd17c8123() -> Arc<String> { __nm_konst(3868657040652545075u64, "k_strata_kernel_json_de_types_WorkflowTran_39a378e2_kd17c8123", k_strata_kernel_json_de_types_WorkflowTran_39a378e2_kd17c8123__nm_init) }

fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_kdfd7b078__nm_init() -> Tstd_Option_ac79e080 {
return Tstd_Option_ac79e080 { v: Arc::new(__nm_Tstd_Option_ac79e080::C0) };
}

pub fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_kdfd7b078() -> Tstd_Option_ac79e080 { __nm_konst(14430170716736676304u64, "k_strata_kernel_json_de_types_WorkflowTran_39a378e2_kdfd7b078", k_strata_kernel_json_de_types_WorkflowTran_39a378e2_kdfd7b078__nm_init) }

fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_ke81cfec8__nm_init() -> Arc<String> {
return Arc::new(String::from("to"));
}

pub fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_ke81cfec8() -> Arc<String> { __nm_konst(11245371452917805902u64, "k_strata_kernel_json_de_types_WorkflowTran_39a378e2_ke81cfec8", k_strata_kernel_json_de_types_WorkflowTran_39a378e2_ke81cfec8__nm_init) }

fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_keb281ab8__nm_init() -> Tstrata_types_Result_9f986ba3 {
return Tstrata_types_Result_9f986ba3 { v: Arc::new(__nm_Tstrata_types_Result_9f986ba3::C1(Arc::new(String::from("invalid length 3, expected struct WorkflowTransition with 5 elements")))) };
}

pub fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_keb281ab8() -> Tstrata_types_Result_9f986ba3 { __nm_konst(17367781413016078004u64, "k_strata_kernel_json_de_types_WorkflowTran_39a378e2_keb281ab8", k_strata_kernel_json_de_types_WorkflowTran_39a378e2_keb281ab8__nm_init) }

fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_kf47dfae4__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("invalid length 2, expected struct WorkflowTransition with 5 elements")))) };
}

pub fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_kf47dfae4() -> Tstrata_types_Result_bf59562b { __nm_konst(11357040042961272300u64, "k_strata_kernel_json_de_types_WorkflowTran_39a378e2_kf47dfae4", k_strata_kernel_json_de_types_WorkflowTran_39a378e2_kf47dfae4__nm_init) }

fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_kfc2ea632__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `to`")))) };
}

pub fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_kfc2ea632() -> Tstrata_types_Result_bf59562b { __nm_konst(17105719543510200319u64, "k_strata_kernel_json_de_types_WorkflowTran_39a378e2_kfc2ea632", k_strata_kernel_json_de_types_WorkflowTran_39a378e2_kfc2ea632__nm_init) }

fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_kfdefc5e6__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("invalid length 1, expected struct WorkflowTransition with 5 elements")))) };
}

pub fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_kfdefc5e6() -> Tstrata_types_Result_bf59562b { __nm_konst(11067604528038015968u64, "k_strata_kernel_json_de_types_WorkflowTran_39a378e2_kfdefc5e6", k_strata_kernel_json_de_types_WorkflowTran_39a378e2_kfdefc5e6__nm_init) }

pub fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_825d0997 {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_bf59562b;
let mut x_15: Tstrata_types_Result_bf59562b;
let mut r_72: Tstrata_types_Result_825d0997;
let mut r_193: Tstrata_types_Result_825d0997;
x_8 = __nm_bofu((((v_7.len() as u64)) as u128));
t_9 = Big::S(0i64);
t_10 = __nm_blt(t_9, x_8.clone());
if (t_10) != 0 {
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: Tstrata_types_Json;
t_11 = Big::S(0i64);
t_12 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_11.clone(), Big::S(0i64))) | (__nm_ble(t_12, t_11.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.WorkflowTransition", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_str_172dcb3a(t_13);
} else {
r_14 = k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k4ee1ad2a();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_16: Arc<String>;
let mut t_17: Big;
let mut t_18: u8;
let mut r_22: Tstrata_types_Result_bf59562b;
let mut x_23: Tstrata_types_Result_bf59562b;
let mut r_70: Tstrata_types_Result_825d0997;
v_16 = __f0;
t_17 = Big::S(1i64);
t_18 = __nm_blt(t_17, x_8.clone());
if (t_18) != 0 {
let mut t_19: Big;
let mut t_20: Big;
let mut t_21: Tstrata_types_Json;
t_19 = Big::S(1i64);
t_20 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_19.clone(), Big::S(0i64))) | (__nm_ble(t_20, t_19.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.WorkflowTransition", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_21 = v_7[__nm_ix(((__nm_btos(t_19)) as u64))].clone();
r_22 = k_strata_kernel_json_de_str_172dcb3a(t_21);
} else {
r_22 = k_strata_kernel_json_de_types_WorkflowTran_39a378e2_kfdefc5e6();
}
x_23 = r_22;
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_24: Arc<String>;
let mut t_25: Big;
let mut t_26: u8;
let mut r_30: Tstrata_types_Result_bf59562b;
let mut x_31: Tstrata_types_Result_bf59562b;
let mut r_68: Tstrata_types_Result_825d0997;
v_24 = __f0;
t_25 = Big::S(2i64);
t_26 = __nm_blt(t_25, x_8.clone());
if (t_26) != 0 {
let mut t_27: Big;
let mut t_28: Big;
let mut t_29: Tstrata_types_Json;
t_27 = Big::S(2i64);
t_28 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_27.clone(), Big::S(0i64))) | (__nm_ble(t_28, t_27.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.WorkflowTransition", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_29 = v_7[__nm_ix(((__nm_btos(t_27)) as u64))].clone();
r_30 = k_strata_kernel_json_de_str_172dcb3a(t_29);
} else {
r_30 = k_strata_kernel_json_de_types_WorkflowTran_39a378e2_kf47dfae4();
}
x_31 = r_30;
{ let __nm_s = x_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_32: Arc<String>;
let mut t_33: Big;
let mut t_34: u8;
let mut r_39: Tstrata_types_Result_9f986ba3;
let mut x_40: Tstrata_types_Result_9f986ba3;
let mut r_66: Tstrata_types_Result_825d0997;
v_32 = __f0;
t_33 = Big::S(3i64);
t_34 = __nm_blt(t_33, x_8.clone());
if (t_34) != 0 {
let mut t_35: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>;
let mut t_36: Big;
let mut t_37: Big;
let mut t_38: Tstrata_types_Json;
t_35 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_51e0da99 { k_strata_kernel_json_de_types_Expr_5fe5a722(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>) };
t_36 = Big::S(3i64);
t_37 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_36.clone(), Big::S(0i64))) | (__nm_ble(t_37, t_36.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.WorkflowTransition", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_38 = v_7[__nm_ix(((__nm_btos(t_36)) as u64))].clone();
r_39 = k_strata_kernel_json_de_option_2f131468_u(t_35, t_38);
} else {
r_39 = k_strata_kernel_json_de_types_WorkflowTran_39a378e2_keb281ab8();
}
x_40 = r_39;
{ let __nm_s = x_40;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
let mut v_41: Tstd_Option_28e54c83;
let mut t_42: Big;
let mut t_43: u8;
let mut r_51: Tstrata_types_Result_335fe3b6;
let mut x_52: Tstrata_types_Result_335fe3b6;
let mut r_64: Tstrata_types_Result_825d0997;
v_41 = __f0;
t_42 = Big::S(4i64);
t_43 = __nm_blt(t_42, x_8.clone());
if (t_43) != 0 {
let mut t_44: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_45: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_46: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_fda84735>;
let mut t_47: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>;
let mut t_48: Big;
let mut t_49: Big;
let mut t_50: Tstrata_types_Json;
t_44 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_45 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_46 = k_strata_kernel_json_de_key_10c22a05(t_45);
t_47 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_51e0da99 { k_strata_kernel_json_de_types_Expr_5fe5a722(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>) };
t_48 = Big::S(4i64);
t_49 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_48.clone(), Big::S(0i64))) | (__nm_ble(t_49, t_48.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.WorkflowTransition", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_50 = {v_7}[__nm_ix(((__nm_btos(t_48)) as u64))].clone();
r_51 = k_strata_kernel_json_de_map_394915a8_u(t_44, t_46, t_47, t_50);
} else {
r_51 = k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k4fc10710();
}
x_52 = r_51;
{ let __nm_s = x_52;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_335fe3b6::C0(__f0) => {
let mut v_53: Tstd_Map_43abfc77;
let mut t_54: Big;
let mut t_55: u8;
let mut r_62: Tstrata_types_Result_825d0997;
v_53 = __f0;
t_54 = Big::S(5i64);
t_55 = __nm_blt(t_54, x_8.clone());
if (t_55) != 0 {
let mut t_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
let mut t_59: Arc<String>;
let mut t_60: Arc<String>;
t_56 = k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k5f1043c9();
t_57 = __nm_bdec(x_8);
t_58 = __nm_cat(t_56, &*{t_57});
t_59 = k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k2ee1cc42();
t_60 = __nm_cat(t_58, &*{t_59});
r_62 = Tstrata_types_Result_825d0997 { v: Arc::new(__nm_Tstrata_types_Result_825d0997::C1(t_60)) };
} else {
let mut t_61: Tstrata_types_WorkflowTransition;
t_61 = Tstrata_types_WorkflowTransition { f_0: v_16, f_1: v_24, f_2: v_32, f_3: v_41, f_4: v_53 };
r_62 = Tstrata_types_Result_825d0997 { v: Arc::new(__nm_Tstrata_types_Result_825d0997::C0(t_61)) };
}
r_64 = r_62;
}
__nm_Tstrata_types_Result_335fe3b6::C1(__f0) => {
let mut v_63: Arc<String>;
v_63 = __f0;
r_64 = Tstrata_types_Result_825d0997 { v: Arc::new(__nm_Tstrata_types_Result_825d0997::C1(v_63)) };
}
_ => {
__nm_trap();
}
}
}
r_66 = r_64;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
let mut v_65: Arc<String>;
v_65 = __f0;
r_66 = Tstrata_types_Result_825d0997 { v: Arc::new(__nm_Tstrata_types_Result_825d0997::C1(v_65)) };
}
_ => {
__nm_trap();
}
}
}
r_68 = r_66;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_67: Arc<String>;
v_67 = __f0;
r_68 = Tstrata_types_Result_825d0997 { v: Arc::new(__nm_Tstrata_types_Result_825d0997::C1(v_67)) };
}
_ => {
__nm_trap();
}
}
}
r_70 = r_68;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_69: Arc<String>;
v_69 = __f0;
r_70 = Tstrata_types_Result_825d0997 { v: Arc::new(__nm_Tstrata_types_Result_825d0997::C1(v_69)) };
}
_ => {
__nm_trap();
}
}
}
r_72 = r_70;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_71: Arc<String>;
v_71 = __f0;
r_72 = Tstrata_types_Result_825d0997 { v: Arc::new(__nm_Tstrata_types_Result_825d0997::C1(v_71)) };
}
_ => {
__nm_trap();
}
}
}
r_193 = r_72;
return r_193;
}

pub fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_o1(mut v_73: Tstd_Map_3e2222ea) -> Tstrata_types_Result_825d0997 {
let mut t_74: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_75: Arc<String>;
let mut t_76: Tstd_Option_3ee93bd4;
let mut r_79: Tstd_Option_f2e77094;
let mut x_80: Tstd_Option_f2e77094;
let mut t_81: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_82: Arc<String>;
let mut t_83: Tstd_Option_3ee93bd4;
let mut r_86: Tstd_Option_f2e77094;
let mut x_87: Tstd_Option_f2e77094;
let mut t_88: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_89: Arc<String>;
let mut t_90: Tstd_Option_3ee93bd4;
let mut r_93: Tstd_Option_f2e77094;
let mut x_94: Tstd_Option_f2e77094;
let mut t_95: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_96: Arc<String>;
let mut t_97: Tstd_Option_3ee93bd4;
let mut r_101: Tstd_Option_ac79e080;
let mut x_102: Tstd_Option_ac79e080;
let mut t_103: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_104: Arc<String>;
let mut t_105: Tstd_Option_3ee93bd4;
let mut r_112: Tstd_Option_a83db5d0;
let mut x_113: Tstd_Option_a83db5d0;
let mut x_114: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_121: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_122: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_129: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_130: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_137: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_138: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_145: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_146: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_153: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_154: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_155: Tstd_Option_28373926;
let mut t_156: Tstd_Option_28373926;
let mut t_158: u64;
let mut t_159: u64;
let mut r_192: Tstrata_types_Result_825d0997;
let mut r_193: Tstrata_types_Result_825d0997;
t_74 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_75 = k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k5048641b();
t_76 = k_std_map_get_a108ffd7_u(t_74, v_73.clone(), t_75);
{ let __nm_s = t_76;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_79 = k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k84588b9a();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_77: Tstrata_types_Json;
let mut t_78: Tstrata_types_Result_bf59562b;
v_77 = __f0;
t_78 = k_strata_kernel_json_de_str_172dcb3a(v_77);
r_79 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_78)) };
}
_ => {
__nm_trap();
}
}
}
x_80 = r_79;
t_81 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_82 = k_strata_kernel_json_de_types_WorkflowTran_39a378e2_kd17c8123();
t_83 = k_std_map_get_a108ffd7_u(t_81, v_73.clone(), t_82);
{ let __nm_s = t_83;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_86 = k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k84588b9a();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_84: Tstrata_types_Json;
let mut t_85: Tstrata_types_Result_bf59562b;
v_84 = __f0;
t_85 = k_strata_kernel_json_de_str_172dcb3a(v_84);
r_86 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_85)) };
}
_ => {
__nm_trap();
}
}
}
x_87 = r_86;
t_88 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_89 = k_strata_kernel_json_de_types_WorkflowTran_39a378e2_ke81cfec8();
t_90 = k_std_map_get_a108ffd7_u(t_88, v_73.clone(), t_89);
{ let __nm_s = t_90;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_93 = k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k84588b9a();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_91: Tstrata_types_Json;
let mut t_92: Tstrata_types_Result_bf59562b;
v_91 = __f0;
t_92 = k_strata_kernel_json_de_str_172dcb3a(v_91);
r_93 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_92)) };
}
_ => {
__nm_trap();
}
}
}
x_94 = r_93;
t_95 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_96 = k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k28cc535e();
t_97 = k_std_map_get_a108ffd7_u(t_95, v_73.clone(), t_96);
{ let __nm_s = t_97;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_101 = k_strata_kernel_json_de_types_WorkflowTran_39a378e2_kdfd7b078();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_98: Tstrata_types_Json;
v_98 = __f0;
r_101 = k_strata_kernel_json_de_types_WorkflowTran_39a378e2_o3(v_98);
}
_ => {
__nm_trap();
}
}
}
x_102 = r_101;
t_103 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_104 = k_strata_kernel_json_de_types_WorkflowTran_39a378e2_kaa158d4b();
t_105 = k_std_map_get_a108ffd7_u(t_103, v_73, t_104);
{ let __nm_s = t_105;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_112 = k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k3e951850();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_106: Tstrata_types_Json;
v_106 = __f0;
r_112 = k_strata_kernel_json_de_types_WorkflowTran_39a378e2_o4(v_106);
}
_ => {
__nm_trap();
}
}
}
x_113 = r_112;
x_114 = k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k0c06577f();
{ let __nm_s = x_80.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_121 = x_114;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_115: Tstrata_types_Result_bf59562b;
v_115 = __f0.clone();
r_121 = k_strata_kernel_json_de_types_WorkflowTran_39a378e2_o5(v_115, x_114);
}
_ => {
__nm_trap();
}
}
}
x_122 = r_121;
{ let __nm_s = x_87.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_129 = x_122;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_123: Tstrata_types_Result_bf59562b;
v_123 = __f0.clone();
r_129 = k_strata_kernel_json_de_types_WorkflowTran_39a378e2_o6(v_123, x_122);
}
_ => {
__nm_trap();
}
}
}
x_130 = r_129;
{ let __nm_s = x_94.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_137 = x_130;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_131: Tstrata_types_Result_bf59562b;
v_131 = __f0.clone();
r_137 = k_strata_kernel_json_de_types_WorkflowTran_39a378e2_o7(v_131, x_130);
}
_ => {
__nm_trap();
}
}
}
x_138 = r_137;
{ let __nm_s = x_102.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac79e080::C0 => {
r_145 = x_138;
}
__nm_Tstd_Option_ac79e080::C1(__f0) => {
let mut v_139: Tstrata_types_Result_9f986ba3;
v_139 = __f0.clone();
r_145 = k_strata_kernel_json_de_types_WorkflowTran_39a378e2_o8(v_139, x_138);
}
_ => {
__nm_trap();
}
}
}
x_146 = r_145;
{ let __nm_s = x_113.clone();
match &*__nm_s.v {
__nm_Tstd_Option_a83db5d0::C0 => {
r_153 = x_146;
}
__nm_Tstd_Option_a83db5d0::C1(__f0) => {
let mut v_147: Tstrata_types_Result_335fe3b6;
v_147 = __f0.clone();
r_153 = k_strata_kernel_json_de_types_WorkflowTran_39a378e2_o9(v_147, x_146);
}
_ => {
__nm_trap();
}
}
}
x_154 = r_153;
t_155 = k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k9aa9b414();
t_156 = t_155;
t_158 = 0u64;
t_159 = (x_154.len() as u64);
'l_L_160: loop {
__nm_tick("strata.kernel.json.de.types.WorkflowTransition");
let mut t_157: Tstd_Tuple2_c93ae201;
let mut r_164: Tstd_Option_28373926;
if ((((t_158) >= (t_159)) as u8)) != 0 {
break 'l_L_160;
} else {
}
t_157 = x_154[__nm_ix(t_158)].clone();
{ let __nm_s = t_156.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_164 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_157)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_161: Tstd_Tuple2_c93ae201;
v_161 = __f0.clone();
r_164 = k_strata_kernel_json_de_types_WorkflowTran_39a378e2_o10(t_157, v_161, t_156);
}
_ => {
__nm_trap();
}
}
}
t_156 = r_164;
t_158 = (t_158).wrapping_add(1u64);
}
{ let __nm_s = t_156;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
r_192 = k_strata_kernel_json_de_types_WorkflowTran_39a378e2_o2(x_80, x_87, x_94, x_102, x_113);
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_191: Tstd_Tuple2_c93ae201;
v_191 = __f0;
r_192 = Tstrata_types_Result_825d0997 { v: Arc::new(__nm_Tstrata_types_Result_825d0997::C1(v_191.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_193 = r_192;
return r_193;
}

pub fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_o10(mut t_157: Tstd_Tuple2_c93ae201, mut v_161: Tstd_Tuple2_c93ae201, mut t_156: Tstd_Option_28373926) -> Tstd_Option_28373926 {
let mut t_162: u8;
let mut r_163: Tstd_Option_28373926;
let mut r_164: Tstd_Option_28373926;
t_162 = __nm_slt(&*{t_157.f_0.clone()}, &*{v_161.f_0});
if (t_162) != 0 {
r_163 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_157)) };
} else {
r_163 = t_156;
}
r_164 = r_163;
return r_164;
}

pub fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_o2(mut x_80: Tstd_Option_f2e77094, mut x_87: Tstd_Option_f2e77094, mut x_94: Tstd_Option_f2e77094, mut x_102: Tstd_Option_ac79e080, mut x_113: Tstd_Option_a83db5d0) -> Tstrata_types_Result_825d0997 {
let mut r_166: Tstrata_types_Result_bf59562b;
let mut r_190: Tstrata_types_Result_825d0997;
let mut r_192: Tstrata_types_Result_825d0997;
{ let __nm_s = x_80;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_166 = k_strata_kernel_json_de_types_WorkflowTran_39a378e2_kcb6473ca();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_165: Tstrata_types_Result_bf59562b;
v_165 = __f0;
r_166 = v_165;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_166;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_167: Arc<String>;
let mut r_169: Tstrata_types_Result_bf59562b;
let mut r_188: Tstrata_types_Result_825d0997;
v_167 = __f0;
{ let __nm_s = x_87;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_169 = k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k0e166967();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_168: Tstrata_types_Result_bf59562b;
v_168 = __f0;
r_169 = v_168;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_169;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_170: Arc<String>;
let mut r_172: Tstrata_types_Result_bf59562b;
let mut r_186: Tstrata_types_Result_825d0997;
v_170 = __f0;
{ let __nm_s = x_94;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_172 = k_strata_kernel_json_de_types_WorkflowTran_39a378e2_kfc2ea632();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_171: Tstrata_types_Result_bf59562b;
v_171 = __f0;
r_172 = v_171;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_172;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_173: Arc<String>;
let mut r_175: Tstrata_types_Result_9f986ba3;
let mut r_184: Tstrata_types_Result_825d0997;
v_173 = __f0;
{ let __nm_s = x_102;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac79e080::C0 => {
r_175 = k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k1f943ab1();
}
__nm_Tstd_Option_ac79e080::C1(__f0) => {
let mut v_174: Tstrata_types_Result_9f986ba3;
v_174 = __f0;
r_175 = v_174;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_175;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
let mut v_176: Tstd_Option_28e54c83;
let mut r_178: Tstrata_types_Result_335fe3b6;
let mut r_182: Tstrata_types_Result_825d0997;
v_176 = __f0;
{ let __nm_s = x_113;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a83db5d0::C0 => {
r_178 = k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k02f5de98();
}
__nm_Tstd_Option_a83db5d0::C1(__f0) => {
let mut v_177: Tstrata_types_Result_335fe3b6;
v_177 = __f0;
r_178 = v_177;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_178;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_335fe3b6::C0(__f0) => {
let mut v_179: Tstd_Map_43abfc77;
let mut t_180: Tstrata_types_WorkflowTransition;
v_179 = __f0;
t_180 = Tstrata_types_WorkflowTransition { f_0: v_167, f_1: v_170, f_2: v_173, f_3: v_176, f_4: v_179 };
r_182 = Tstrata_types_Result_825d0997 { v: Arc::new(__nm_Tstrata_types_Result_825d0997::C0(t_180)) };
}
__nm_Tstrata_types_Result_335fe3b6::C1(__f0) => {
let mut v_181: Arc<String>;
v_181 = __f0;
r_182 = Tstrata_types_Result_825d0997 { v: Arc::new(__nm_Tstrata_types_Result_825d0997::C1(v_181)) };
}
_ => {
__nm_trap();
}
}
}
r_184 = r_182;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
let mut v_183: Arc<String>;
v_183 = __f0;
r_184 = Tstrata_types_Result_825d0997 { v: Arc::new(__nm_Tstrata_types_Result_825d0997::C1(v_183)) };
}
_ => {
__nm_trap();
}
}
}
r_186 = r_184;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_185: Arc<String>;
v_185 = __f0;
r_186 = Tstrata_types_Result_825d0997 { v: Arc::new(__nm_Tstrata_types_Result_825d0997::C1(v_185)) };
}
_ => {
__nm_trap();
}
}
}
r_188 = r_186;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_187: Arc<String>;
v_187 = __f0;
r_188 = Tstrata_types_Result_825d0997 { v: Arc::new(__nm_Tstrata_types_Result_825d0997::C1(v_187)) };
}
_ => {
__nm_trap();
}
}
}
r_190 = r_188;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_189: Arc<String>;
v_189 = __f0;
r_190 = Tstrata_types_Result_825d0997 { v: Arc::new(__nm_Tstrata_types_Result_825d0997::C1(v_189)) };
}
_ => {
__nm_trap();
}
}
}
r_192 = r_190;
return r_192;
}

pub fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_o3(mut v_98: Tstrata_types_Json) -> Tstd_Option_ac79e080 {
let mut t_99: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>;
let mut t_100: Tstrata_types_Result_9f986ba3;
let mut r_101: Tstd_Option_ac79e080;
t_99 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_51e0da99 { k_strata_kernel_json_de_types_Expr_5fe5a722(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>) };
t_100 = k_strata_kernel_json_de_option_2f131468_u(t_99, v_98);
r_101 = Tstd_Option_ac79e080 { v: Arc::new(__nm_Tstd_Option_ac79e080::C1(t_100)) };
return r_101;
}

pub fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_o4(mut v_106: Tstrata_types_Json) -> Tstd_Option_a83db5d0 {
let mut t_107: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_108: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_109: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_fda84735>;
let mut t_110: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>;
let mut t_111: Tstrata_types_Result_335fe3b6;
let mut r_112: Tstd_Option_a83db5d0;
t_107 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_108 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_109 = k_strata_kernel_json_de_key_10c22a05(t_108);
t_110 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_51e0da99 { k_strata_kernel_json_de_types_Expr_5fe5a722(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>) };
t_111 = k_strata_kernel_json_de_map_394915a8_u(t_107, t_109, t_110, v_106);
r_112 = Tstd_Option_a83db5d0 { v: Arc::new(__nm_Tstd_Option_a83db5d0::C1(t_111)) };
return r_112;
}

pub fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_o5(mut v_115: Tstrata_types_Result_bf59562b, mut x_114: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_120: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_121: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_115;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_120 = x_114;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_117: Arc<String>;
let mut t_118: Arc<String>;
let mut t_119: Tstd_Tuple2_c93ae201;
v_117 = __f0;
t_118 = k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k5048641b();
t_119 = Tstd_Tuple2_c93ae201 { f_0: t_118, f_1: v_117 };
r_120 = { let mut __t = x_114; let __v = t_119; __nm_push("strata.kernel.json.de.types.WorkflowTransition", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_121 = r_120;
return r_121;
}

pub fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_o6(mut v_123: Tstrata_types_Result_bf59562b, mut x_122: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_128: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_129: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_123;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_128 = x_122;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_125: Arc<String>;
let mut t_126: Arc<String>;
let mut t_127: Tstd_Tuple2_c93ae201;
v_125 = __f0;
t_126 = k_strata_kernel_json_de_types_WorkflowTran_39a378e2_kd17c8123();
t_127 = Tstd_Tuple2_c93ae201 { f_0: t_126, f_1: v_125 };
r_128 = { let mut __t = x_122; let __v = t_127; __nm_push("strata.kernel.json.de.types.WorkflowTransition", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_129 = r_128;
return r_129;
}

pub fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_o7(mut v_131: Tstrata_types_Result_bf59562b, mut x_130: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_136: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_137: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_131;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_136 = x_130;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_133: Arc<String>;
let mut t_134: Arc<String>;
let mut t_135: Tstd_Tuple2_c93ae201;
v_133 = __f0;
t_134 = k_strata_kernel_json_de_types_WorkflowTran_39a378e2_ke81cfec8();
t_135 = Tstd_Tuple2_c93ae201 { f_0: t_134, f_1: v_133 };
r_136 = { let mut __t = x_130; let __v = t_135; __nm_push("strata.kernel.json.de.types.WorkflowTransition", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_137 = r_136;
return r_137;
}

pub fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_o8(mut v_139: Tstrata_types_Result_9f986ba3, mut x_138: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_144: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_145: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_139;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
r_144 = x_138;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
let mut v_141: Arc<String>;
let mut t_142: Arc<String>;
let mut t_143: Tstd_Tuple2_c93ae201;
v_141 = __f0;
t_142 = k_strata_kernel_json_de_types_WorkflowTran_39a378e2_k28cc535e();
t_143 = Tstd_Tuple2_c93ae201 { f_0: t_142, f_1: v_141 };
r_144 = { let mut __t = x_138; let __v = t_143; __nm_push("strata.kernel.json.de.types.WorkflowTransition", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_145 = r_144;
return r_145;
}

pub fn k_strata_kernel_json_de_types_WorkflowTran_39a378e2_o9(mut v_147: Tstrata_types_Result_335fe3b6, mut x_146: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_152: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_153: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_147;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_335fe3b6::C0(__f0) => {
r_152 = x_146;
}
__nm_Tstrata_types_Result_335fe3b6::C1(__f0) => {
let mut v_149: Arc<String>;
let mut t_150: Arc<String>;
let mut t_151: Tstd_Tuple2_c93ae201;
v_149 = __f0;
t_150 = k_strata_kernel_json_de_types_WorkflowTran_39a378e2_kaa158d4b();
t_151 = Tstd_Tuple2_c93ae201 { f_0: t_150, f_1: v_149 };
r_152 = { let mut __t = x_146; let __v = t_151; __nm_push("strata.kernel.json.de.types.WorkflowTransition", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_153 = r_152;
return r_153;
}

