#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
use nms_strata_kernel_debug_cyc::*;
use nms_strata_kernel_json_de::*;
use nms_strata_kernel_json_de_types_1::*;
use nms_strata_kernel_model::*;
use nms_strata_types_1::*;
use nms_strata_types_2::*;

pub fn k_strata_kernel_json_de_types_AgentPolicy_237e5e0a(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_9623d9b1 {
let mut r_94: Tstrata_types_Result_9623d9b1;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_5: Arc<String>;
let mut x_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: u8;
let mut r_22: Tstrata_types_Result_9623d9b1;
v_5 = __f0.clone();
x_6 = v_5;
t_7 = k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k22c78d42();
t_8 = __nm_seq(&*{x_6.clone()}, &*{t_7});
if (t_8) != 0 {
r_22 = k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k47cbd01d();
} else {
let mut t_9: Arc<String>;
let mut t_10: u8;
let mut r_21: Tstrata_types_Result_9623d9b1;
t_9 = k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_kc144bd9c();
t_10 = __nm_seq(&*{x_6.clone()}, &*{t_9});
if (t_10) != 0 {
r_21 = k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_kd356ede0();
} else {
let mut t_11: Arc<String>;
let mut t_12: u8;
let mut r_20: Tstrata_types_Result_9623d9b1;
t_11 = k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k01bb92d7();
t_12 = __nm_seq(&*{x_6.clone()}, &*{t_11});
if (t_12) != 0 {
r_20 = k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_kae5456c5();
} else {
let mut t_13: Arc<String>;
let mut t_14: u8;
let mut r_19: Tstrata_types_Result_9623d9b1;
t_13 = k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k4662ec15();
t_14 = __nm_seq(&*{x_6.clone()}, &*{t_13});
if (t_14) != 0 {
r_19 = k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_kc6d3ae1f();
} else {
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
t_15 = k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k9ddfe1d0();
t_16 = __nm_cat(t_15, &*{x_6});
t_17 = k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k715cf5a3();
t_18 = __nm_cat(t_16, &*{t_17});
r_19 = Tstrata_types_Result_9623d9b1 { v: Arc::new(__nm_Tstrata_types_Result_9623d9b1::C1(t_18)) };
}
r_20 = r_19;
}
r_21 = r_20;
}
r_22 = r_21;
}
r_94 = r_22;
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_25: Tstd_Map_3e2222ea;
let mut t_26: Big;
let mut t_27: Big;
let mut t_28: u8;
let mut r_93: Tstrata_types_Result_9623d9b1;
v_25 = __f0.clone();
t_26 = k_std_map_size_a9803e75(v_25.clone());
t_27 = Big::S(1i64);
t_28 = __nm_beq(t_26, t_27);
if (t_28) != 0 {
let mut t_29: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_30: Big;
let mut t_31: Big;
let mut t_32: Tstd_Tuple2_10f8778a;
let mut t_33: Arc<String>;
let mut t_34: u8;
let mut r_92: Tstrata_types_Result_9623d9b1;
t_29 = k_std_map_entries_cdcfb600(v_25);
t_30 = Big::S(0i64);
t_31 = __nm_bofu((((t_29.len() as u64)) as u128));
if (((__nm_blt(t_30.clone(), Big::S(0i64))) | (__nm_ble(t_31, t_30.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.AgentPolicy", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_32 = {t_29}[__nm_ix(((__nm_btos(t_30)) as u64))].clone();
t_33 = k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k22c78d42();
t_34 = __nm_seq(&*{t_32.f_0.clone()}, &*{t_33});
if (t_34) != 0 {
let mut r_45: Tstrata_types_Result_9623d9b1;
{ let __nm_s = t_32.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_45 = k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k47cbd01d();
}
_ => {
let mut t_36: Arc<String>;
t_36 = k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k20965407();
r_45 = k_strata_kernel_json_de_invalid_d53a81ca_u(t_32.f_1, t_36);
}
}
}
r_92 = r_45;
} else {
let mut t_46: Arc<String>;
let mut t_47: u8;
let mut r_91: Tstrata_types_Result_9623d9b1;
t_46 = k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_kc144bd9c();
t_47 = __nm_seq(&*{t_32.f_0.clone()}, &*{t_46});
if (t_47) != 0 {
let mut r_58: Tstrata_types_Result_9623d9b1;
{ let __nm_s = t_32.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_58 = k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_kd356ede0();
}
_ => {
let mut t_49: Arc<String>;
t_49 = k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k20965407();
r_58 = k_strata_kernel_json_de_invalid_d53a81ca_u(t_32.f_1, t_49);
}
}
}
r_91 = r_58;
} else {
let mut t_59: Arc<String>;
let mut t_60: u8;
let mut r_90: Tstrata_types_Result_9623d9b1;
t_59 = k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k01bb92d7();
t_60 = __nm_seq(&*{t_32.f_0.clone()}, &*{t_59});
if (t_60) != 0 {
let mut r_71: Tstrata_types_Result_9623d9b1;
{ let __nm_s = t_32.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_71 = k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_kae5456c5();
}
_ => {
let mut t_62: Arc<String>;
t_62 = k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k20965407();
r_71 = k_strata_kernel_json_de_invalid_d53a81ca_u(t_32.f_1, t_62);
}
}
}
r_90 = r_71;
} else {
let mut t_72: Arc<String>;
let mut t_73: u8;
let mut r_89: Tstrata_types_Result_9623d9b1;
t_72 = k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k4662ec15();
t_73 = __nm_seq(&*{t_32.f_0.clone()}, &*{t_72});
if (t_73) != 0 {
let mut r_84: Tstrata_types_Result_9623d9b1;
{ let __nm_s = t_32.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_84 = k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_kc6d3ae1f();
}
_ => {
let mut t_75: Arc<String>;
t_75 = k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k20965407();
r_84 = k_strata_kernel_json_de_invalid_d53a81ca_u(t_32.f_1, t_75);
}
}
}
r_89 = r_84;
} else {
let mut t_85: Arc<String>;
let mut t_86: Arc<String>;
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
t_85 = k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k9ddfe1d0();
t_86 = __nm_cat(t_85, &*{t_32.f_0});
t_87 = k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k715cf5a3();
t_88 = __nm_cat(t_86, &*{t_87});
r_89 = Tstrata_types_Result_9623d9b1 { v: Arc::new(__nm_Tstrata_types_Result_9623d9b1::C1(t_88)) };
}
r_90 = r_89;
}
r_91 = r_90;
}
r_92 = r_91;
}
r_93 = r_92;
} else {
r_93 = k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k1fa134f2();
}
r_94 = r_93;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_kb1bf8f5b();
r_94 = k_strata_kernel_json_de_invalid_d53a81ca_u(a0, t_0);
}
}
}
return r_94;
}

fn k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k01bb92d7__nm_init() -> Arc<String> {
return Arc::new(String::from("approval"));
}

pub fn k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k01bb92d7() -> Arc<String> { __nm_konst(2852094445963350249u64, "k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k01bb92d7", k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k01bb92d7__nm_init) }

fn k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k1fa134f2__nm_init() -> Tstrata_types_Result_9623d9b1 {
return Tstrata_types_Result_9623d9b1 { v: Arc::new(__nm_Tstrata_types_Result_9623d9b1::C1(Arc::new(String::from("invalid value: map, expected map with a single key")))) };
}

pub fn k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k1fa134f2() -> Tstrata_types_Result_9623d9b1 { __nm_konst(7633151896096618725u64, "k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k1fa134f2", k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k1fa134f2__nm_init) }

fn k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k20965407__nm_init() -> Arc<String> {
return Arc::new(String::from("unit"));
}

pub fn k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k20965407() -> Arc<String> { __nm_konst(17773256056195621671u64, "k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k20965407", k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k20965407__nm_init) }

fn k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k22c78d42__nm_init() -> Arc<String> {
return Arc::new(String::from("direct"));
}

pub fn k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k22c78d42() -> Arc<String> { __nm_konst(5479627646822672972u64, "k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k22c78d42", k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k22c78d42__nm_init) }

fn k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k4662ec15__nm_init() -> Arc<String> {
return Arc::new(String::from("deny"));
}

pub fn k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k4662ec15() -> Arc<String> { __nm_konst(9470507871576806313u64, "k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k4662ec15", k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k4662ec15__nm_init) }

fn k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k47cbd01d__nm_init() -> Tstrata_types_Result_9623d9b1 {
let mut t_0: Tstrata_types_AgentPolicy;
t_0 = Tstrata_types_AgentPolicy { v: Arc::new(__nm_Tstrata_types_AgentPolicy::C0) };
return Tstrata_types_Result_9623d9b1 { v: Arc::new(__nm_Tstrata_types_Result_9623d9b1::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k47cbd01d() -> Tstrata_types_Result_9623d9b1 { __nm_konst(8844924721729637533u64, "k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k47cbd01d", k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k47cbd01d__nm_init) }

fn k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k715cf5a3__nm_init() -> Arc<String> {
return Arc::new(String::from("`, expected one of `direct`, `preview`, `approval`, `deny`"));
}

pub fn k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k715cf5a3() -> Arc<String> { __nm_konst(13072177707057595417u64, "k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k715cf5a3", k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k715cf5a3__nm_init) }

fn k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k9ddfe1d0__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown variant `"));
}

pub fn k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k9ddfe1d0() -> Arc<String> { __nm_konst(12395444417881590287u64, "k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k9ddfe1d0", k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_k9ddfe1d0__nm_init) }

fn k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_kae5456c5__nm_init() -> Tstrata_types_Result_9623d9b1 {
let mut t_0: Tstrata_types_AgentPolicy;
t_0 = Tstrata_types_AgentPolicy { v: Arc::new(__nm_Tstrata_types_AgentPolicy::C2) };
return Tstrata_types_Result_9623d9b1 { v: Arc::new(__nm_Tstrata_types_Result_9623d9b1::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_kae5456c5() -> Tstrata_types_Result_9623d9b1 { __nm_konst(56177620408969239u64, "k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_kae5456c5", k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_kae5456c5__nm_init) }

fn k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_kb1bf8f5b__nm_init() -> Arc<String> {
return Arc::new(String::from("string or map"));
}

pub fn k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_kb1bf8f5b() -> Arc<String> { __nm_konst(1022387002610264577u64, "k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_kb1bf8f5b", k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_kb1bf8f5b__nm_init) }

fn k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_kc144bd9c__nm_init() -> Arc<String> {
return Arc::new(String::from("preview"));
}

pub fn k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_kc144bd9c() -> Arc<String> { __nm_konst(15334380826256835953u64, "k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_kc144bd9c", k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_kc144bd9c__nm_init) }

fn k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_kc6d3ae1f__nm_init() -> Tstrata_types_Result_9623d9b1 {
let mut t_0: Tstrata_types_AgentPolicy;
t_0 = Tstrata_types_AgentPolicy { v: Arc::new(__nm_Tstrata_types_AgentPolicy::C3) };
return Tstrata_types_Result_9623d9b1 { v: Arc::new(__nm_Tstrata_types_Result_9623d9b1::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_kc6d3ae1f() -> Tstrata_types_Result_9623d9b1 { __nm_konst(314062848043701502u64, "k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_kc6d3ae1f", k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_kc6d3ae1f__nm_init) }

fn k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_kd356ede0__nm_init() -> Tstrata_types_Result_9623d9b1 {
let mut t_0: Tstrata_types_AgentPolicy;
t_0 = Tstrata_types_AgentPolicy { v: Arc::new(__nm_Tstrata_types_AgentPolicy::C1) };
return Tstrata_types_Result_9623d9b1 { v: Arc::new(__nm_Tstrata_types_Result_9623d9b1::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_kd356ede0() -> Tstrata_types_Result_9623d9b1 { __nm_konst(4197022718122872479u64, "k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_kd356ede0", k_strata_kernel_json_de_types_AgentPolicy_237e5e0a_kd356ede0__nm_init) }

pub fn k_strata_kernel_json_de_types_BranchTest_0c47b350(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_4d2fb1e8 {
let mut r_128: Tstrata_types_Result_4d2fb1e8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_5: Arc<String>;
v_5 = __f0.clone();
r_128 = k_strata_kernel_json_de_types_BranchTest_0c47b350_o0(v_5);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_19: Tstd_Map_3e2222ea;
v_19 = __f0.clone();
r_128 = k_strata_kernel_json_de_types_BranchTest_0c47b350_o1(v_19);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_BranchTest_0c47b350_k1cbb451b();
r_128 = k_strata_kernel_json_de_invalid_c58ef647_u(a0, t_0);
}
}
}
return r_128;
}

fn k_strata_kernel_json_de_types_BranchTest_0c47b350_k097e6c50__nm_init() -> Tstrata_types_Result_4d2fb1e8 {
return Tstrata_types_Result_4d2fb1e8 { v: Arc::new(__nm_Tstrata_types_Result_4d2fb1e8::C1(Arc::new(String::from("invalid value: map, expected map with a single key")))) };
}

pub fn k_strata_kernel_json_de_types_BranchTest_0c47b350_k097e6c50() -> Tstrata_types_Result_4d2fb1e8 { __nm_konst(3707415959132822067u64, "k_strata_kernel_json_de_types_BranchTest_0c47b350_k097e6c50", k_strata_kernel_json_de_types_BranchTest_0c47b350_k097e6c50__nm_init) }

fn k_strata_kernel_json_de_types_BranchTest_0c47b350_k1cbb451b__nm_init() -> Arc<String> {
return Arc::new(String::from("string or map"));
}

pub fn k_strata_kernel_json_de_types_BranchTest_0c47b350_k1cbb451b() -> Arc<String> { __nm_konst(728781785203990813u64, "k_strata_kernel_json_de_types_BranchTest_0c47b350_k1cbb451b", k_strata_kernel_json_de_types_BranchTest_0c47b350_k1cbb451b__nm_init) }

fn k_strata_kernel_json_de_types_BranchTest_0c47b350_k22c3726b__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `binding`")))) };
}

pub fn k_strata_kernel_json_de_types_BranchTest_0c47b350_k22c3726b() -> Tstrata_types_Result_bf59562b { __nm_konst(18363555766654189377u64, "k_strata_kernel_json_de_types_BranchTest_0c47b350_k22c3726b", k_strata_kernel_json_de_types_BranchTest_0c47b350_k22c3726b__nm_init) }

fn k_strata_kernel_json_de_types_BranchTest_0c47b350_k47112c57__nm_init() -> Arc<String> {
return Arc::new(String::from("struct variant"));
}

pub fn k_strata_kernel_json_de_types_BranchTest_0c47b350_k47112c57() -> Arc<String> { __nm_konst(13173296871744633252u64, "k_strata_kernel_json_de_types_BranchTest_0c47b350_k47112c57", k_strata_kernel_json_de_types_BranchTest_0c47b350_k47112c57__nm_init) }

fn k_strata_kernel_json_de_types_BranchTest_0c47b350_k4dff8549__nm_init() -> Tstrata_types_Result_51e0da99 {
return Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(Arc::new(String::from("missing field `expr`")))) };
}

pub fn k_strata_kernel_json_de_types_BranchTest_0c47b350_k4dff8549() -> Tstrata_types_Result_51e0da99 { __nm_konst(366525960188682016u64, "k_strata_kernel_json_de_types_BranchTest_0c47b350_k4dff8549", k_strata_kernel_json_de_types_BranchTest_0c47b350_k4dff8549__nm_init) }

fn k_strata_kernel_json_de_types_BranchTest_0c47b350_k58e4863b__nm_init() -> Tstd_Option_3f3ebfd3 {
return Tstd_Option_3f3ebfd3 { v: Arc::new(__nm_Tstd_Option_3f3ebfd3::C0) };
}

pub fn k_strata_kernel_json_de_types_BranchTest_0c47b350_k58e4863b() -> Tstd_Option_3f3ebfd3 { __nm_konst(4876155945556106587u64, "k_strata_kernel_json_de_types_BranchTest_0c47b350_k58e4863b", k_strata_kernel_json_de_types_BranchTest_0c47b350_k58e4863b__nm_init) }

fn k_strata_kernel_json_de_types_BranchTest_0c47b350_k5afbf093__nm_init() -> Arc<String> {
return Arc::new(String::from("expr"));
}

pub fn k_strata_kernel_json_de_types_BranchTest_0c47b350_k5afbf093() -> Arc<String> { __nm_konst(17461743467929760372u64, "k_strata_kernel_json_de_types_BranchTest_0c47b350_k5afbf093", k_strata_kernel_json_de_types_BranchTest_0c47b350_k5afbf093__nm_init) }

fn k_strata_kernel_json_de_types_BranchTest_0c47b350_k74086171__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_BranchTest_0c47b350_k74086171() -> Tstd_Option_28373926 { __nm_konst(2050158005622230727u64, "k_strata_kernel_json_de_types_BranchTest_0c47b350_k74086171", k_strata_kernel_json_de_types_BranchTest_0c47b350_k74086171__nm_init) }

fn k_strata_kernel_json_de_types_BranchTest_0c47b350_k87774d65__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown variant `"));
}

pub fn k_strata_kernel_json_de_types_BranchTest_0c47b350_k87774d65() -> Arc<String> { __nm_konst(17683495192472705727u64, "k_strata_kernel_json_de_types_BranchTest_0c47b350_k87774d65", k_strata_kernel_json_de_types_BranchTest_0c47b350_k87774d65__nm_init) }

fn k_strata_kernel_json_de_types_BranchTest_0c47b350_ka2515051__nm_init() -> Arc<String> {
return Arc::new(String::from("`, expected `Found` or `Condition`"));
}

pub fn k_strata_kernel_json_de_types_BranchTest_0c47b350_ka2515051() -> Arc<String> { __nm_konst(11241640145518411704u64, "k_strata_kernel_json_de_types_BranchTest_0c47b350_ka2515051", k_strata_kernel_json_de_types_BranchTest_0c47b350_ka2515051__nm_init) }

fn k_strata_kernel_json_de_types_BranchTest_0c47b350_kac5e08c2__nm_init() -> Tstrata_types_Result_4d2fb1e8 {
return Tstrata_types_Result_4d2fb1e8 { v: Arc::new(__nm_Tstrata_types_Result_4d2fb1e8::C1(Arc::new(String::from("invalid type: unit variant, expected struct variant")))) };
}

pub fn k_strata_kernel_json_de_types_BranchTest_0c47b350_kac5e08c2() -> Tstrata_types_Result_4d2fb1e8 { __nm_konst(510855135271462421u64, "k_strata_kernel_json_de_types_BranchTest_0c47b350_kac5e08c2", k_strata_kernel_json_de_types_BranchTest_0c47b350_kac5e08c2__nm_init) }

fn k_strata_kernel_json_de_types_BranchTest_0c47b350_kdcb4aa2a__nm_init() -> Arc<String> {
return Arc::new(String::from("binding"));
}

pub fn k_strata_kernel_json_de_types_BranchTest_0c47b350_kdcb4aa2a() -> Arc<String> { __nm_konst(4767406289662399897u64, "k_strata_kernel_json_de_types_BranchTest_0c47b350_kdcb4aa2a", k_strata_kernel_json_de_types_BranchTest_0c47b350_kdcb4aa2a__nm_init) }

fn k_strata_kernel_json_de_types_BranchTest_0c47b350_kdea32f1e__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_BranchTest_0c47b350_kdea32f1e() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(3256803413527895984u64, "k_strata_kernel_json_de_types_BranchTest_0c47b350_kdea32f1e", k_strata_kernel_json_de_types_BranchTest_0c47b350_kdea32f1e__nm_init) }

fn k_strata_kernel_json_de_types_BranchTest_0c47b350_ke3b7562d__nm_init() -> Tstd_Option_f2e77094 {
return Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C0) };
}

pub fn k_strata_kernel_json_de_types_BranchTest_0c47b350_ke3b7562d() -> Tstd_Option_f2e77094 { __nm_konst(6076436470980590683u64, "k_strata_kernel_json_de_types_BranchTest_0c47b350_ke3b7562d", k_strata_kernel_json_de_types_BranchTest_0c47b350_ke3b7562d__nm_init) }

fn k_strata_kernel_json_de_types_BranchTest_0c47b350_keb21b148__nm_init() -> Arc<String> {
return Arc::new(String::from("Condition"));
}

pub fn k_strata_kernel_json_de_types_BranchTest_0c47b350_keb21b148() -> Arc<String> { __nm_konst(6642631179236284728u64, "k_strata_kernel_json_de_types_BranchTest_0c47b350_keb21b148", k_strata_kernel_json_de_types_BranchTest_0c47b350_keb21b148__nm_init) }

fn k_strata_kernel_json_de_types_BranchTest_0c47b350_kf280d9e8__nm_init() -> Arc<String> {
return Arc::new(String::from("Found"));
}

pub fn k_strata_kernel_json_de_types_BranchTest_0c47b350_kf280d9e8() -> Arc<String> { __nm_konst(3425387456657979985u64, "k_strata_kernel_json_de_types_BranchTest_0c47b350_kf280d9e8", k_strata_kernel_json_de_types_BranchTest_0c47b350_kf280d9e8__nm_init) }

pub fn k_strata_kernel_json_de_types_BranchTest_0c47b350_o0(mut v_5: Arc<String>) -> Tstrata_types_Result_4d2fb1e8 {
let mut x_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: u8;
let mut r_16: Tstrata_types_Result_4d2fb1e8;
let mut r_128: Tstrata_types_Result_4d2fb1e8;
x_6 = v_5;
t_7 = k_strata_kernel_json_de_types_BranchTest_0c47b350_kf280d9e8();
t_8 = __nm_seq(&*{x_6.clone()}, &*{t_7});
if (t_8) != 0 {
r_16 = k_strata_kernel_json_de_types_BranchTest_0c47b350_kac5e08c2();
} else {
let mut t_9: Arc<String>;
let mut t_10: u8;
let mut r_15: Tstrata_types_Result_4d2fb1e8;
t_9 = k_strata_kernel_json_de_types_BranchTest_0c47b350_keb21b148();
t_10 = __nm_seq(&*{x_6.clone()}, &*{t_9});
if (t_10) != 0 {
r_15 = k_strata_kernel_json_de_types_BranchTest_0c47b350_kac5e08c2();
} else {
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
t_11 = k_strata_kernel_json_de_types_BranchTest_0c47b350_k87774d65();
t_12 = __nm_cat(t_11, &*{x_6});
t_13 = k_strata_kernel_json_de_types_BranchTest_0c47b350_ka2515051();
t_14 = __nm_cat(t_12, &*{t_13});
r_15 = Tstrata_types_Result_4d2fb1e8 { v: Arc::new(__nm_Tstrata_types_Result_4d2fb1e8::C1(t_14)) };
}
r_16 = r_15;
}
r_128 = r_16;
return r_128;
}

pub fn k_strata_kernel_json_de_types_BranchTest_0c47b350_o1(mut v_19: Tstd_Map_3e2222ea) -> Tstrata_types_Result_4d2fb1e8 {
let mut t_20: Big;
let mut t_21: Big;
let mut t_22: u8;
let mut r_127: Tstrata_types_Result_4d2fb1e8;
let mut r_128: Tstrata_types_Result_4d2fb1e8;
t_20 = k_std_map_size_a9803e75(v_19.clone());
t_21 = Big::S(1i64);
t_22 = __nm_beq(t_20, t_21);
if (t_22) != 0 {
r_127 = k_strata_kernel_json_de_types_BranchTest_0c47b350_o2(v_19);
} else {
r_127 = k_strata_kernel_json_de_types_BranchTest_0c47b350_k097e6c50();
}
r_128 = r_127;
return r_128;
}

pub fn k_strata_kernel_json_de_types_BranchTest_0c47b350_o2(mut v_19: Tstd_Map_3e2222ea) -> Tstrata_types_Result_4d2fb1e8 {
let mut t_23: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_24: Big;
let mut t_25: Big;
let mut t_26: Tstd_Tuple2_10f8778a;
let mut t_27: Arc<String>;
let mut t_28: u8;
let mut r_126: Tstrata_types_Result_4d2fb1e8;
let mut r_127: Tstrata_types_Result_4d2fb1e8;
t_23 = k_std_map_entries_cdcfb600(v_19);
t_24 = Big::S(0i64);
t_25 = __nm_bofu((((t_23.len() as u64)) as u128));
if (((__nm_blt(t_24.clone(), Big::S(0i64))) | (__nm_ble(t_25, t_24.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.BranchTest", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_26 = {t_23}[__nm_ix(((__nm_btos(t_24)) as u64))].clone();
t_27 = k_strata_kernel_json_de_types_BranchTest_0c47b350_kf280d9e8();
t_28 = __nm_seq(&*{t_26.f_0.clone()}, &*{t_27});
if (t_28) != 0 {
r_126 = k_strata_kernel_json_de_types_BranchTest_0c47b350_o3(t_26);
} else {
r_126 = k_strata_kernel_json_de_types_BranchTest_0c47b350_o4(t_26);
}
r_127 = r_126;
return r_127;
}

pub fn k_strata_kernel_json_de_types_BranchTest_0c47b350_o3(mut t_26: Tstd_Tuple2_10f8778a) -> Tstrata_types_Result_4d2fb1e8 {
let mut r_73: Tstrata_types_Result_4d2fb1e8;
let mut r_126: Tstrata_types_Result_4d2fb1e8;
{ let __nm_s = t_26.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_38: Tstd_Map_3e2222ea;
let mut t_39: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_40: Arc<String>;
let mut t_41: Tstd_Option_3ee93bd4;
let mut r_44: Tstd_Option_f2e77094;
let mut x_45: Tstd_Option_f2e77094;
let mut x_46: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_53: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_54: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_55: Tstd_Option_28373926;
let mut t_56: Tstd_Option_28373926;
let mut t_58: u64;
let mut t_59: u64;
let mut r_72: Tstrata_types_Result_4d2fb1e8;
v_38 = __f0.clone();
t_39 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_40 = k_strata_kernel_json_de_types_BranchTest_0c47b350_kdcb4aa2a();
t_41 = k_std_map_get_a108ffd7_u(t_39, v_38, t_40);
{ let __nm_s = t_41;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_44 = k_strata_kernel_json_de_types_BranchTest_0c47b350_ke3b7562d();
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
x_46 = k_strata_kernel_json_de_types_BranchTest_0c47b350_kdea32f1e();
{ let __nm_s = x_45.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_53 = x_46;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_47: Tstrata_types_Result_bf59562b;
let mut r_52: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_47 = __f0.clone();
{ let __nm_s = v_47;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_52 = x_46;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Tstd_Tuple2_c93ae201;
v_49 = __f0;
t_50 = k_strata_kernel_json_de_types_BranchTest_0c47b350_kdcb4aa2a();
t_51 = Tstd_Tuple2_c93ae201 { f_0: t_50, f_1: v_49 };
r_52 = { let mut __t = x_46; let __v = t_51; __nm_push("strata.kernel.json.de.types.BranchTest", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_53 = r_52;
}
_ => {
__nm_trap();
}
}
}
x_54 = r_53;
t_55 = k_strata_kernel_json_de_types_BranchTest_0c47b350_k74086171();
t_56 = t_55;
t_58 = 0u64;
t_59 = (x_54.len() as u64);
'l_L_60: loop {
__nm_tick("strata.kernel.json.de.types.BranchTest");
let mut t_57: Tstd_Tuple2_c93ae201;
let mut r_64: Tstd_Option_28373926;
if ((((t_58) >= (t_59)) as u8)) != 0 {
break 'l_L_60;
} else {
}
t_57 = x_54[__nm_ix(t_58)].clone();
{ let __nm_s = t_56.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_64 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_57)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_61: Tstd_Tuple2_c93ae201;
let mut t_62: u8;
let mut r_63: Tstd_Option_28373926;
v_61 = __f0.clone();
t_62 = __nm_slt(&*{t_57.f_0.clone()}, &*{v_61.f_0});
if (t_62) != 0 {
r_63 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_57)) };
} else {
r_63 = t_56;
}
r_64 = r_63;
}
_ => {
__nm_trap();
}
}
}
t_56 = r_64;
t_58 = (t_58).wrapping_add(1u64);
}
{ let __nm_s = t_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_66: Tstrata_types_Result_bf59562b;
let mut r_70: Tstrata_types_Result_4d2fb1e8;
{ let __nm_s = x_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_66 = k_strata_kernel_json_de_types_BranchTest_0c47b350_k22c3726b();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_65: Tstrata_types_Result_bf59562b;
v_65 = __f0;
r_66 = v_65;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_66;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_67: Arc<String>;
let mut t_68: Tstrata_types_BranchTest;
v_67 = __f0;
t_68 = Tstrata_types_BranchTest { v: Arc::new(__nm_Tstrata_types_BranchTest::C0(v_67)) };
r_70 = Tstrata_types_Result_4d2fb1e8 { v: Arc::new(__nm_Tstrata_types_Result_4d2fb1e8::C0(t_68)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_69: Arc<String>;
v_69 = __f0;
r_70 = Tstrata_types_Result_4d2fb1e8 { v: Arc::new(__nm_Tstrata_types_Result_4d2fb1e8::C1(v_69)) };
}
_ => {
__nm_trap();
}
}
}
r_72 = r_70;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_71: Tstd_Tuple2_c93ae201;
v_71 = __f0;
r_72 = Tstrata_types_Result_4d2fb1e8 { v: Arc::new(__nm_Tstrata_types_Result_4d2fb1e8::C1(v_71.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_73 = r_72;
}
_ => {
let mut t_29: Arc<String>;
t_29 = k_strata_kernel_json_de_types_BranchTest_0c47b350_k47112c57();
r_73 = k_strata_kernel_json_de_invalid_c58ef647_u(t_26.f_1, t_29);
}
}
}
r_126 = r_73;
return r_126;
}

pub fn k_strata_kernel_json_de_types_BranchTest_0c47b350_o4(mut t_26: Tstd_Tuple2_10f8778a) -> Tstrata_types_Result_4d2fb1e8 {
let mut t_74: Arc<String>;
let mut t_75: u8;
let mut r_125: Tstrata_types_Result_4d2fb1e8;
let mut r_126: Tstrata_types_Result_4d2fb1e8;
t_74 = k_strata_kernel_json_de_types_BranchTest_0c47b350_keb21b148();
t_75 = __nm_seq(&*{t_26.f_0.clone()}, &*{t_74});
if (t_75) != 0 {
let mut r_120: Tstrata_types_Result_4d2fb1e8;
{ let __nm_s = t_26.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_85: Tstd_Map_3e2222ea;
let mut t_86: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_87: Arc<String>;
let mut t_88: Tstd_Option_3ee93bd4;
let mut r_91: Tstd_Option_3f3ebfd3;
let mut x_92: Tstd_Option_3f3ebfd3;
let mut x_93: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_100: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_101: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_102: Tstd_Option_28373926;
let mut t_103: Tstd_Option_28373926;
let mut t_105: u64;
let mut t_106: u64;
let mut r_119: Tstrata_types_Result_4d2fb1e8;
v_85 = __f0.clone();
t_86 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_87 = k_strata_kernel_json_de_types_BranchTest_0c47b350_k5afbf093();
t_88 = k_std_map_get_a108ffd7_u(t_86, v_85, t_87);
{ let __nm_s = t_88;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_91 = k_strata_kernel_json_de_types_BranchTest_0c47b350_k58e4863b();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_89: Tstrata_types_Json;
let mut t_90: Tstrata_types_Result_51e0da99;
v_89 = __f0;
t_90 = k_strata_kernel_json_de_types_Expr_5fe5a722(v_89);
r_91 = Tstd_Option_3f3ebfd3 { v: Arc::new(__nm_Tstd_Option_3f3ebfd3::C1(t_90)) };
}
_ => {
__nm_trap();
}
}
}
x_92 = r_91;
x_93 = k_strata_kernel_json_de_types_BranchTest_0c47b350_kdea32f1e();
{ let __nm_s = x_92.clone();
match &*__nm_s.v {
__nm_Tstd_Option_3f3ebfd3::C0 => {
r_100 = x_93;
}
__nm_Tstd_Option_3f3ebfd3::C1(__f0) => {
let mut v_94: Tstrata_types_Result_51e0da99;
let mut r_99: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_94 = __f0.clone();
{ let __nm_s = v_94;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
r_99 = x_93;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_96: Arc<String>;
let mut t_97: Arc<String>;
let mut t_98: Tstd_Tuple2_c93ae201;
v_96 = __f0;
t_97 = k_strata_kernel_json_de_types_BranchTest_0c47b350_k5afbf093();
t_98 = Tstd_Tuple2_c93ae201 { f_0: t_97, f_1: v_96 };
r_99 = { let mut __t = x_93; let __v = t_98; __nm_push("strata.kernel.json.de.types.BranchTest", &mut __t, __v); __t };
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
t_102 = k_strata_kernel_json_de_types_BranchTest_0c47b350_k74086171();
t_103 = t_102;
t_105 = 0u64;
t_106 = (x_101.len() as u64);
'l_L_107: loop {
__nm_tick("strata.kernel.json.de.types.BranchTest");
let mut t_104: Tstd_Tuple2_c93ae201;
let mut r_111: Tstd_Option_28373926;
if ((((t_105) >= (t_106)) as u8)) != 0 {
break 'l_L_107;
} else {
}
t_104 = x_101[__nm_ix(t_105)].clone();
{ let __nm_s = t_103.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_111 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_104)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_108: Tstd_Tuple2_c93ae201;
let mut t_109: u8;
let mut r_110: Tstd_Option_28373926;
v_108 = __f0.clone();
t_109 = __nm_slt(&*{t_104.f_0.clone()}, &*{v_108.f_0});
if (t_109) != 0 {
r_110 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_104)) };
} else {
r_110 = t_103;
}
r_111 = r_110;
}
_ => {
__nm_trap();
}
}
}
t_103 = r_111;
t_105 = (t_105).wrapping_add(1u64);
}
{ let __nm_s = t_103;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_113: Tstrata_types_Result_51e0da99;
let mut r_117: Tstrata_types_Result_4d2fb1e8;
{ let __nm_s = x_92;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3f3ebfd3::C0 => {
r_113 = k_strata_kernel_json_de_types_BranchTest_0c47b350_k4dff8549();
}
__nm_Tstd_Option_3f3ebfd3::C1(__f0) => {
let mut v_112: Tstrata_types_Result_51e0da99;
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
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_114: Tstrata_types_Expr;
let mut t_115: Tstrata_types_BranchTest;
v_114 = __f0;
t_115 = Tstrata_types_BranchTest { v: Arc::new(__nm_Tstrata_types_BranchTest::C1(v_114)) };
r_117 = Tstrata_types_Result_4d2fb1e8 { v: Arc::new(__nm_Tstrata_types_Result_4d2fb1e8::C0(t_115)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_116: Arc<String>;
v_116 = __f0;
r_117 = Tstrata_types_Result_4d2fb1e8 { v: Arc::new(__nm_Tstrata_types_Result_4d2fb1e8::C1(v_116)) };
}
_ => {
__nm_trap();
}
}
}
r_119 = r_117;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_118: Tstd_Tuple2_c93ae201;
v_118 = __f0;
r_119 = Tstrata_types_Result_4d2fb1e8 { v: Arc::new(__nm_Tstrata_types_Result_4d2fb1e8::C1(v_118.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_120 = r_119;
}
_ => {
let mut t_76: Arc<String>;
t_76 = k_strata_kernel_json_de_types_BranchTest_0c47b350_k47112c57();
r_120 = k_strata_kernel_json_de_invalid_c58ef647_u(t_26.f_1, t_76);
}
}
}
r_125 = r_120;
} else {
let mut t_121: Arc<String>;
let mut t_122: Arc<String>;
let mut t_123: Arc<String>;
let mut t_124: Arc<String>;
t_121 = k_strata_kernel_json_de_types_BranchTest_0c47b350_k87774d65();
t_122 = __nm_cat(t_121, &*{t_26.f_0});
t_123 = k_strata_kernel_json_de_types_BranchTest_0c47b350_ka2515051();
t_124 = __nm_cat(t_122, &*{t_123});
r_125 = Tstrata_types_Result_4d2fb1e8 { v: Arc::new(__nm_Tstrata_types_Result_4d2fb1e8::C1(t_124)) };
}
r_126 = r_125;
return r_126;
}

pub fn k_strata_kernel_json_de_types_CapabilityDe_368033a8(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_bc05778e {
let mut r_123: Tstrata_types_Result_bc05778e;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_123 = k_strata_kernel_json_de_types_CapabilityDe_368033a8_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_48: Tstd_Map_3e2222ea;
v_48 = __f0.clone();
r_123 = k_strata_kernel_json_de_types_CapabilityDe_368033a8_o1(v_48);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_CapabilityDe_368033a8_k64fe8695();
r_123 = k_strata_kernel_json_de_invalid_224d2385_u(a0, t_0);
}
}
}
return r_123;
}

fn k_strata_kernel_json_de_types_CapabilityDe_368033a8_k03bd8098__nm_init() -> Arc<String> {
return Arc::new(String::from("id"));
}

pub fn k_strata_kernel_json_de_types_CapabilityDe_368033a8_k03bd8098() -> Arc<String> { __nm_konst(13282553768528812724u64, "k_strata_kernel_json_de_types_CapabilityDe_368033a8_k03bd8098", k_strata_kernel_json_de_types_CapabilityDe_368033a8_k03bd8098__nm_init) }

fn k_strata_kernel_json_de_types_CapabilityDe_368033a8_k17eb7ac0__nm_init() -> Arc<String> {
return Arc::new(String::from("name"));
}

pub fn k_strata_kernel_json_de_types_CapabilityDe_368033a8_k17eb7ac0() -> Arc<String> { __nm_konst(488135963848858054u64, "k_strata_kernel_json_de_types_CapabilityDe_368033a8_k17eb7ac0", k_strata_kernel_json_de_types_CapabilityDe_368033a8_k17eb7ac0__nm_init) }

fn k_strata_kernel_json_de_types_CapabilityDe_368033a8_k33f015d3__nm_init() -> Arc<String> {
return Arc::new(String::from("description"));
}

pub fn k_strata_kernel_json_de_types_CapabilityDe_368033a8_k33f015d3() -> Arc<String> { __nm_konst(1196727390368378543u64, "k_strata_kernel_json_de_types_CapabilityDe_368033a8_k33f015d3", k_strata_kernel_json_de_types_CapabilityDe_368033a8_k33f015d3__nm_init) }

fn k_strata_kernel_json_de_types_CapabilityDe_368033a8_k5eb187e1__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("invalid length 2, expected struct CapabilityDef with 3 elements")))) };
}

pub fn k_strata_kernel_json_de_types_CapabilityDe_368033a8_k5eb187e1() -> Tstrata_types_Result_bf59562b { __nm_konst(7186639686913429394u64, "k_strata_kernel_json_de_types_CapabilityDe_368033a8_k5eb187e1", k_strata_kernel_json_de_types_CapabilityDe_368033a8_k5eb187e1__nm_init) }

fn k_strata_kernel_json_de_types_CapabilityDe_368033a8_k60b4c29d__nm_init() -> Tstrata_types_Result_8b90c127 {
return Tstrata_types_Result_8b90c127 { v: Arc::new(__nm_Tstrata_types_Result_8b90c127::C1(Arc::new(String::from("invalid length 0, expected struct CapabilityDef with 3 elements")))) };
}

pub fn k_strata_kernel_json_de_types_CapabilityDe_368033a8_k60b4c29d() -> Tstrata_types_Result_8b90c127 { __nm_konst(8376571372021196772u64, "k_strata_kernel_json_de_types_CapabilityDe_368033a8_k60b4c29d", k_strata_kernel_json_de_types_CapabilityDe_368033a8_k60b4c29d__nm_init) }

fn k_strata_kernel_json_de_types_CapabilityDe_368033a8_k64fe8695__nm_init() -> Arc<String> {
return Arc::new(String::from("struct CapabilityDef"));
}

pub fn k_strata_kernel_json_de_types_CapabilityDe_368033a8_k64fe8695() -> Arc<String> { __nm_konst(17842811915255587005u64, "k_strata_kernel_json_de_types_CapabilityDe_368033a8_k64fe8695", k_strata_kernel_json_de_types_CapabilityDe_368033a8_k64fe8695__nm_init) }

fn k_strata_kernel_json_de_types_CapabilityDe_368033a8_k73fcd1cf__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `name`")))) };
}

pub fn k_strata_kernel_json_de_types_CapabilityDe_368033a8_k73fcd1cf() -> Tstrata_types_Result_bf59562b { __nm_konst(10004417588803625997u64, "k_strata_kernel_json_de_types_CapabilityDe_368033a8_k73fcd1cf", k_strata_kernel_json_de_types_CapabilityDe_368033a8_k73fcd1cf__nm_init) }

fn k_strata_kernel_json_de_types_CapabilityDe_368033a8_k78857b56__nm_init() -> Tstd_Option_f2e77094 {
return Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C0) };
}

pub fn k_strata_kernel_json_de_types_CapabilityDe_368033a8_k78857b56() -> Tstd_Option_f2e77094 { __nm_konst(17639031688366585082u64, "k_strata_kernel_json_de_types_CapabilityDe_368033a8_k78857b56", k_strata_kernel_json_de_types_CapabilityDe_368033a8_k78857b56__nm_init) }

fn k_strata_kernel_json_de_types_CapabilityDe_368033a8_k7a94b381__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_CapabilityDe_368033a8_k7a94b381() -> Arc<String> { __nm_konst(14404389614096747102u64, "k_strata_kernel_json_de_types_CapabilityDe_368033a8_k7a94b381", k_strata_kernel_json_de_types_CapabilityDe_368033a8_k7a94b381__nm_init) }

fn k_strata_kernel_json_de_types_CapabilityDe_368033a8_ka062190c__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `description`")))) };
}

pub fn k_strata_kernel_json_de_types_CapabilityDe_368033a8_ka062190c() -> Tstrata_types_Result_bf59562b { __nm_konst(12811406170444347179u64, "k_strata_kernel_json_de_types_CapabilityDe_368033a8_ka062190c", k_strata_kernel_json_de_types_CapabilityDe_368033a8_ka062190c__nm_init) }

fn k_strata_kernel_json_de_types_CapabilityDe_368033a8_ka2b8253d__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_CapabilityDe_368033a8_ka2b8253d() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(7163366585049161889u64, "k_strata_kernel_json_de_types_CapabilityDe_368033a8_ka2b8253d", k_strata_kernel_json_de_types_CapabilityDe_368033a8_ka2b8253d__nm_init) }

fn k_strata_kernel_json_de_types_CapabilityDe_368033a8_kb2dfeb50__nm_init() -> Tstd_Option_10686823 {
return Tstd_Option_10686823 { v: Arc::new(__nm_Tstd_Option_10686823::C0) };
}

pub fn k_strata_kernel_json_de_types_CapabilityDe_368033a8_kb2dfeb50() -> Tstd_Option_10686823 { __nm_konst(11281603104307746333u64, "k_strata_kernel_json_de_types_CapabilityDe_368033a8_kb2dfeb50", k_strata_kernel_json_de_types_CapabilityDe_368033a8_kb2dfeb50__nm_init) }

fn k_strata_kernel_json_de_types_CapabilityDe_368033a8_kc6f5f0e8__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_CapabilityDe_368033a8_kc6f5f0e8() -> Tstd_Option_28373926 { __nm_konst(16570851021200054662u64, "k_strata_kernel_json_de_types_CapabilityDe_368033a8_kc6f5f0e8", k_strata_kernel_json_de_types_CapabilityDe_368033a8_kc6f5f0e8__nm_init) }

fn k_strata_kernel_json_de_types_CapabilityDe_368033a8_ke7bae733__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_CapabilityDe_368033a8_ke7bae733() -> Arc<String> { __nm_konst(17601728674035225124u64, "k_strata_kernel_json_de_types_CapabilityDe_368033a8_ke7bae733", k_strata_kernel_json_de_types_CapabilityDe_368033a8_ke7bae733__nm_init) }

fn k_strata_kernel_json_de_types_CapabilityDe_368033a8_kebca03b9__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("invalid length 1, expected struct CapabilityDef with 3 elements")))) };
}

pub fn k_strata_kernel_json_de_types_CapabilityDe_368033a8_kebca03b9() -> Tstrata_types_Result_bf59562b { __nm_konst(12318327715659763091u64, "k_strata_kernel_json_de_types_CapabilityDe_368033a8_kebca03b9", k_strata_kernel_json_de_types_CapabilityDe_368033a8_kebca03b9__nm_init) }

fn k_strata_kernel_json_de_types_CapabilityDe_368033a8_kfc7287e6__nm_init() -> Tstrata_types_Result_8b90c127 {
return Tstrata_types_Result_8b90c127 { v: Arc::new(__nm_Tstrata_types_Result_8b90c127::C1(Arc::new(String::from("missing field `id`")))) };
}

pub fn k_strata_kernel_json_de_types_CapabilityDe_368033a8_kfc7287e6() -> Tstrata_types_Result_8b90c127 { __nm_konst(2648417395492131672u64, "k_strata_kernel_json_de_types_CapabilityDe_368033a8_kfc7287e6", k_strata_kernel_json_de_types_CapabilityDe_368033a8_kfc7287e6__nm_init) }

pub fn k_strata_kernel_json_de_types_CapabilityDe_368033a8_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_bc05778e {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_8b90c127;
let mut x_15: Tstrata_types_Result_8b90c127;
let mut r_47: Tstrata_types_Result_bc05778e;
let mut r_123: Tstrata_types_Result_bc05778e;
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
__nm_fail("strata.kernel.json.de.types.CapabilityDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_types_CapabilityNa_ec380166(t_13);
} else {
r_14 = k_strata_kernel_json_de_types_CapabilityDe_368033a8_k60b4c29d();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8b90c127::C0(__f0) => {
let mut v_16: Tstrata_types_CapabilityName;
let mut t_17: Big;
let mut t_18: u8;
let mut r_22: Tstrata_types_Result_bf59562b;
let mut x_23: Tstrata_types_Result_bf59562b;
let mut r_45: Tstrata_types_Result_bc05778e;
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
__nm_fail("strata.kernel.json.de.types.CapabilityDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_21 = v_7[__nm_ix(((__nm_btos(t_19)) as u64))].clone();
r_22 = k_strata_kernel_json_de_str_172dcb3a(t_21);
} else {
r_22 = k_strata_kernel_json_de_types_CapabilityDe_368033a8_kebca03b9();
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
let mut r_43: Tstrata_types_Result_bc05778e;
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
__nm_fail("strata.kernel.json.de.types.CapabilityDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_29 = {v_7}[__nm_ix(((__nm_btos(t_27)) as u64))].clone();
r_30 = k_strata_kernel_json_de_str_172dcb3a(t_29);
} else {
r_30 = k_strata_kernel_json_de_types_CapabilityDe_368033a8_k5eb187e1();
}
x_31 = r_30;
{ let __nm_s = x_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_32: Arc<String>;
let mut t_33: Big;
let mut t_34: u8;
let mut r_41: Tstrata_types_Result_bc05778e;
v_32 = __f0;
t_33 = Big::S(3i64);
t_34 = __nm_blt(t_33, x_8.clone());
if (t_34) != 0 {
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
t_35 = k_strata_kernel_json_de_types_CapabilityDe_368033a8_ke7bae733();
t_36 = __nm_bdec(x_8);
t_37 = __nm_cat(t_35, &*{t_36});
t_38 = k_strata_kernel_json_de_types_CapabilityDe_368033a8_k7a94b381();
t_39 = __nm_cat(t_37, &*{t_38});
r_41 = Tstrata_types_Result_bc05778e { v: Arc::new(__nm_Tstrata_types_Result_bc05778e::C1(t_39)) };
} else {
let mut t_40: Tstrata_types_CapabilityDef;
t_40 = Tstrata_types_CapabilityDef { f_0: v_16, f_1: v_24, f_2: v_32 };
r_41 = Tstrata_types_Result_bc05778e { v: Arc::new(__nm_Tstrata_types_Result_bc05778e::C0(t_40)) };
}
r_43 = r_41;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_42: Arc<String>;
v_42 = __f0;
r_43 = Tstrata_types_Result_bc05778e { v: Arc::new(__nm_Tstrata_types_Result_bc05778e::C1(v_42)) };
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
r_45 = Tstrata_types_Result_bc05778e { v: Arc::new(__nm_Tstrata_types_Result_bc05778e::C1(v_44)) };
}
_ => {
__nm_trap();
}
}
}
r_47 = r_45;
}
__nm_Tstrata_types_Result_8b90c127::C1(__f0) => {
let mut v_46: Arc<String>;
v_46 = __f0;
r_47 = Tstrata_types_Result_bc05778e { v: Arc::new(__nm_Tstrata_types_Result_bc05778e::C1(v_46)) };
}
_ => {
__nm_trap();
}
}
}
r_123 = r_47;
return r_123;
}

pub fn k_strata_kernel_json_de_types_CapabilityDe_368033a8_o1(mut v_48: Tstd_Map_3e2222ea) -> Tstrata_types_Result_bc05778e {
let mut t_49: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_50: Arc<String>;
let mut t_51: Tstd_Option_3ee93bd4;
let mut r_54: Tstd_Option_10686823;
let mut x_55: Tstd_Option_10686823;
let mut t_56: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_57: Arc<String>;
let mut t_58: Tstd_Option_3ee93bd4;
let mut r_61: Tstd_Option_f2e77094;
let mut x_62: Tstd_Option_f2e77094;
let mut t_63: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_64: Arc<String>;
let mut t_65: Tstd_Option_3ee93bd4;
let mut r_68: Tstd_Option_f2e77094;
let mut x_69: Tstd_Option_f2e77094;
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
let mut r_122: Tstrata_types_Result_bc05778e;
let mut r_123: Tstrata_types_Result_bc05778e;
t_49 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_50 = k_strata_kernel_json_de_types_CapabilityDe_368033a8_k03bd8098();
t_51 = k_std_map_get_a108ffd7_u(t_49, v_48.clone(), t_50);
{ let __nm_s = t_51;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_54 = k_strata_kernel_json_de_types_CapabilityDe_368033a8_kb2dfeb50();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_52: Tstrata_types_Json;
let mut t_53: Tstrata_types_Result_8b90c127;
v_52 = __f0;
t_53 = k_strata_kernel_json_de_types_CapabilityNa_ec380166(v_52);
r_54 = Tstd_Option_10686823 { v: Arc::new(__nm_Tstd_Option_10686823::C1(t_53)) };
}
_ => {
__nm_trap();
}
}
}
x_55 = r_54;
t_56 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_57 = k_strata_kernel_json_de_types_CapabilityDe_368033a8_k17eb7ac0();
t_58 = k_std_map_get_a108ffd7_u(t_56, v_48.clone(), t_57);
{ let __nm_s = t_58;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_61 = k_strata_kernel_json_de_types_CapabilityDe_368033a8_k78857b56();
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
t_64 = k_strata_kernel_json_de_types_CapabilityDe_368033a8_k33f015d3();
t_65 = k_std_map_get_a108ffd7_u(t_63, v_48, t_64);
{ let __nm_s = t_65;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_68 = k_strata_kernel_json_de_types_CapabilityDe_368033a8_k78857b56();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_66: Tstrata_types_Json;
let mut t_67: Tstrata_types_Result_bf59562b;
v_66 = __f0;
t_67 = k_strata_kernel_json_de_str_172dcb3a(v_66);
r_68 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_67)) };
}
_ => {
__nm_trap();
}
}
}
x_69 = r_68;
x_70 = k_strata_kernel_json_de_types_CapabilityDe_368033a8_ka2b8253d();
{ let __nm_s = x_55.clone();
match &*__nm_s.v {
__nm_Tstd_Option_10686823::C0 => {
r_77 = x_70;
}
__nm_Tstd_Option_10686823::C1(__f0) => {
let mut v_71: Tstrata_types_Result_8b90c127;
let mut r_76: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_71 = __f0.clone();
{ let __nm_s = v_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8b90c127::C0(__f0) => {
r_76 = x_70;
}
__nm_Tstrata_types_Result_8b90c127::C1(__f0) => {
let mut v_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Tstd_Tuple2_c93ae201;
v_73 = __f0;
t_74 = k_strata_kernel_json_de_types_CapabilityDe_368033a8_k03bd8098();
t_75 = Tstd_Tuple2_c93ae201 { f_0: t_74, f_1: v_73 };
r_76 = { let mut __t = x_70; let __v = t_75; __nm_push("strata.kernel.json.de.types.CapabilityDef", &mut __t, __v); __t };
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
t_82 = k_strata_kernel_json_de_types_CapabilityDe_368033a8_k17eb7ac0();
t_83 = Tstd_Tuple2_c93ae201 { f_0: t_82, f_1: v_81 };
r_84 = { let mut __t = x_78; let __v = t_83; __nm_push("strata.kernel.json.de.types.CapabilityDef", &mut __t, __v); __t };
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
t_90 = k_strata_kernel_json_de_types_CapabilityDe_368033a8_k33f015d3();
t_91 = Tstd_Tuple2_c93ae201 { f_0: t_90, f_1: v_89 };
r_92 = { let mut __t = x_86; let __v = t_91; __nm_push("strata.kernel.json.de.types.CapabilityDef", &mut __t, __v); __t };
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
t_95 = k_strata_kernel_json_de_types_CapabilityDe_368033a8_kc6f5f0e8();
t_96 = t_95;
t_98 = 0u64;
t_99 = (x_94.len() as u64);
'l_L_100: loop {
__nm_tick("strata.kernel.json.de.types.CapabilityDef");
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
let mut r_106: Tstrata_types_Result_8b90c127;
let mut r_120: Tstrata_types_Result_bc05778e;
{ let __nm_s = x_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_10686823::C0 => {
r_106 = k_strata_kernel_json_de_types_CapabilityDe_368033a8_kfc7287e6();
}
__nm_Tstd_Option_10686823::C1(__f0) => {
let mut v_105: Tstrata_types_Result_8b90c127;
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
__nm_Tstrata_types_Result_8b90c127::C0(__f0) => {
let mut v_107: Tstrata_types_CapabilityName;
let mut r_109: Tstrata_types_Result_bf59562b;
let mut r_118: Tstrata_types_Result_bc05778e;
v_107 = __f0;
{ let __nm_s = x_62;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_109 = k_strata_kernel_json_de_types_CapabilityDe_368033a8_k73fcd1cf();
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
let mut r_112: Tstrata_types_Result_bf59562b;
let mut r_116: Tstrata_types_Result_bc05778e;
v_110 = __f0;
{ let __nm_s = x_69;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_112 = k_strata_kernel_json_de_types_CapabilityDe_368033a8_ka062190c();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_111: Tstrata_types_Result_bf59562b;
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
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_113: Arc<String>;
let mut t_114: Tstrata_types_CapabilityDef;
v_113 = __f0;
t_114 = Tstrata_types_CapabilityDef { f_0: v_107, f_1: v_110, f_2: v_113 };
r_116 = Tstrata_types_Result_bc05778e { v: Arc::new(__nm_Tstrata_types_Result_bc05778e::C0(t_114)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_115: Arc<String>;
v_115 = __f0;
r_116 = Tstrata_types_Result_bc05778e { v: Arc::new(__nm_Tstrata_types_Result_bc05778e::C1(v_115)) };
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
r_118 = Tstrata_types_Result_bc05778e { v: Arc::new(__nm_Tstrata_types_Result_bc05778e::C1(v_117)) };
}
_ => {
__nm_trap();
}
}
}
r_120 = r_118;
}
__nm_Tstrata_types_Result_8b90c127::C1(__f0) => {
let mut v_119: Arc<String>;
v_119 = __f0;
r_120 = Tstrata_types_Result_bc05778e { v: Arc::new(__nm_Tstrata_types_Result_bc05778e::C1(v_119)) };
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
r_122 = Tstrata_types_Result_bc05778e { v: Arc::new(__nm_Tstrata_types_Result_bc05778e::C1(v_121.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_123 = r_122;
return r_123;
}

pub fn k_strata_kernel_json_de_types_CapabilityNa_ec380166(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_8b90c127 {
let mut t_0: Tstrata_types_Result_bf59562b;
let mut r_4: Tstrata_types_Result_8b90c127;
t_0 = k_strata_kernel_json_de_str_172dcb3a(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_1: Arc<String>;
let mut t_2: Tstrata_types_CapabilityName;
v_1 = __f0;
t_2 = Tstrata_types_CapabilityName { f_0: v_1 };
r_4 = Tstrata_types_Result_8b90c127 { v: Arc::new(__nm_Tstrata_types_Result_8b90c127::C0(t_2)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_3: Arc<String>;
v_3 = __f0;
r_4 = Tstrata_types_Result_8b90c127 { v: Arc::new(__nm_Tstrata_types_Result_8b90c127::C1(v_3)) };
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_kernel_json_de_types_HoldRuleId_6078b249(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_d38bb06d {
let mut t_0: Tstrata_types_Result_bf59562b;
let mut r_14: Tstrata_types_Result_d38bb06d;
t_0 = k_strata_kernel_json_de_str_172dcb3a(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_1: Arc<String>;
let mut t_2: Tstrata_types_Result_9aa2e64d;
let mut r_12: Tstrata_types_Result_d38bb06d;
v_1 = __f0;
t_2 = k_strata_kernel_model_HoldRuleId_new_666bcb4e(v_1);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9aa2e64d::C0(__f0) => {
let mut v_3: Tstrata_types_HoldRuleId;
v_3 = __f0;
r_12 = Tstrata_types_Result_d38bb06d { v: Arc::new(__nm_Tstrata_types_Result_d38bb06d::C0(v_3)) };
}
__nm_Tstrata_types_Result_9aa2e64d::C1(__f0) => {
let mut v_4: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
v_4 = __f0;
t_5 = k_strata_kernel_json_de_types_HoldRuleId_6078b249_kae04ef71();
t_6 = __nm_cat(t_5, &*{v_4.f_0});
t_7 = k_strata_kernel_json_de_types_HoldRuleId_6078b249_k68657338();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = __nm_cat(t_8, &*{v_4.f_1});
t_10 = k_strata_kernel_json_de_types_HoldRuleId_6078b249_kfe7865e3();
t_11 = __nm_cat(t_9, &*{t_10});
r_12 = Tstrata_types_Result_d38bb06d { v: Arc::new(__nm_Tstrata_types_Result_d38bb06d::C1(t_11)) };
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
r_14 = Tstrata_types_Result_d38bb06d { v: Arc::new(__nm_Tstrata_types_Result_d38bb06d::C1(v_13)) };
}
_ => {
__nm_trap();
}
}
}
return r_14;
}

fn k_strata_kernel_json_de_types_HoldRuleId_6078b249_k68657338__nm_init() -> Arc<String> {
return Arc::new(String::from(" breaks its "));
}

pub fn k_strata_kernel_json_de_types_HoldRuleId_6078b249_k68657338() -> Arc<String> { __nm_konst(2638974803921679588u64, "k_strata_kernel_json_de_types_HoldRuleId_6078b249_k68657338", k_strata_kernel_json_de_types_HoldRuleId_6078b249_k68657338__nm_init) }

fn k_strata_kernel_json_de_types_HoldRuleId_6078b249_kae04ef71__nm_init() -> Arc<String> {
return Arc::new(String::from("a value of type "));
}

pub fn k_strata_kernel_json_de_types_HoldRuleId_6078b249_kae04ef71() -> Arc<String> { __nm_konst(16922305349108027752u64, "k_strata_kernel_json_de_types_HoldRuleId_6078b249_kae04ef71", k_strata_kernel_json_de_types_HoldRuleId_6078b249_kae04ef71__nm_init) }

fn k_strata_kernel_json_de_types_HoldRuleId_6078b249_kfe7865e3__nm_init() -> Arc<String> {
return Arc::new(String::from(" constraint"));
}

pub fn k_strata_kernel_json_de_types_HoldRuleId_6078b249_kfe7865e3() -> Arc<String> { __nm_konst(15932259664959745708u64, "k_strata_kernel_json_de_types_HoldRuleId_6078b249_kfe7865e3", k_strata_kernel_json_de_types_HoldRuleId_6078b249_kfe7865e3__nm_init) }

pub fn k_strata_kernel_json_de_types_HoldRule_24b0f16b(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_4b667a77 {
let mut r_185: Tstrata_types_Result_4b667a77;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_185 = k_strata_kernel_json_de_types_HoldRule_24b0f16b_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_69: Tstd_Map_3e2222ea;
v_69 = __f0.clone();
r_185 = k_strata_kernel_json_de_types_HoldRule_24b0f16b_o1(v_69);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_HoldRule_24b0f16b_k65f5f01f();
r_185 = k_strata_kernel_json_de_invalid_1d24c125_u(a0, t_0);
}
}
}
return r_185;
}

fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_k227bf111__nm_init() -> Tstrata_types_Result_8b90c127 {
return Tstrata_types_Result_8b90c127 { v: Arc::new(__nm_Tstrata_types_Result_8b90c127::C1(Arc::new(String::from("invalid length 4, expected struct HoldRule with 5 elements")))) };
}

pub fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_k227bf111() -> Tstrata_types_Result_8b90c127 { __nm_konst(9006801153882998658u64, "k_strata_kernel_json_de_types_HoldRule_24b0f16b_k227bf111", k_strata_kernel_json_de_types_HoldRule_24b0f16b_k227bf111__nm_init) }

fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_k24fbefe5__nm_init() -> Tstrata_types_Result_9f986ba3 {
let mut t_0: Tstd_Option_28e54c83;
t_0 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
return Tstrata_types_Result_9f986ba3 { v: Arc::new(__nm_Tstrata_types_Result_9f986ba3::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_k24fbefe5() -> Tstrata_types_Result_9f986ba3 { __nm_konst(6678702908420725008u64, "k_strata_kernel_json_de_types_HoldRule_24b0f16b_k24fbefe5", k_strata_kernel_json_de_types_HoldRule_24b0f16b_k24fbefe5__nm_init) }

fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_k27781752__nm_init() -> Arc<String> {
return Arc::new(String::from("when"));
}

pub fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_k27781752() -> Arc<String> { __nm_konst(3138454325095879545u64, "k_strata_kernel_json_de_types_HoldRule_24b0f16b_k27781752", k_strata_kernel_json_de_types_HoldRule_24b0f16b_k27781752__nm_init) }

fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_k2e7e52b1__nm_init() -> Tstd_Option_a28aaea9 {
return Tstd_Option_a28aaea9 { v: Arc::new(__nm_Tstd_Option_a28aaea9::C0) };
}

pub fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_k2e7e52b1() -> Tstd_Option_a28aaea9 { __nm_konst(4548013490153022477u64, "k_strata_kernel_json_de_types_HoldRule_24b0f16b_k2e7e52b1", k_strata_kernel_json_de_types_HoldRule_24b0f16b_k2e7e52b1__nm_init) }

fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_k39ab53f8__nm_init() -> Tstd_Option_10686823 {
return Tstd_Option_10686823 { v: Arc::new(__nm_Tstd_Option_10686823::C0) };
}

pub fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_k39ab53f8() -> Tstd_Option_10686823 { __nm_konst(14470538218293015547u64, "k_strata_kernel_json_de_types_HoldRule_24b0f16b_k39ab53f8", k_strata_kernel_json_de_types_HoldRule_24b0f16b_k39ab53f8__nm_init) }

fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_k3ef3e4e1__nm_init() -> Tstrata_types_Result_c4d6287a {
return Tstrata_types_Result_c4d6287a { v: Arc::new(__nm_Tstrata_types_Result_c4d6287a::C1(Arc::new(String::from("invalid length 2, expected struct HoldRule with 5 elements")))) };
}

pub fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_k3ef3e4e1() -> Tstrata_types_Result_c4d6287a { __nm_konst(16293876415852020014u64, "k_strata_kernel_json_de_types_HoldRule_24b0f16b_k3ef3e4e1", k_strata_kernel_json_de_types_HoldRule_24b0f16b_k3ef3e4e1__nm_init) }

fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_k400f59fd__nm_init() -> Tstrata_types_Result_8b90c127 {
return Tstrata_types_Result_8b90c127 { v: Arc::new(__nm_Tstrata_types_Result_8b90c127::C1(Arc::new(String::from("missing field `approver`")))) };
}

pub fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_k400f59fd() -> Tstrata_types_Result_8b90c127 { __nm_konst(5962553408047261625u64, "k_strata_kernel_json_de_types_HoldRule_24b0f16b_k400f59fd", k_strata_kernel_json_de_types_HoldRule_24b0f16b_k400f59fd__nm_init) }

fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_k5afb8819__nm_init() -> Tstrata_types_Result_d38bb06d {
return Tstrata_types_Result_d38bb06d { v: Arc::new(__nm_Tstrata_types_Result_d38bb06d::C1(Arc::new(String::from("invalid length 0, expected struct HoldRule with 5 elements")))) };
}

pub fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_k5afb8819() -> Tstrata_types_Result_d38bb06d { __nm_konst(4326036905216941199u64, "k_strata_kernel_json_de_types_HoldRule_24b0f16b_k5afb8819", k_strata_kernel_json_de_types_HoldRule_24b0f16b_k5afb8819__nm_init) }

fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_k65f5f01f__nm_init() -> Arc<String> {
return Arc::new(String::from("struct HoldRule"));
}

pub fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_k65f5f01f() -> Arc<String> { __nm_konst(6699609633601375700u64, "k_strata_kernel_json_de_types_HoldRule_24b0f16b_k65f5f01f", k_strata_kernel_json_de_types_HoldRule_24b0f16b_k65f5f01f__nm_init) }

fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_k6b5f8577__nm_init() -> Arc<String> {
return Arc::new(String::from("target"));
}

pub fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_k6b5f8577() -> Arc<String> { __nm_konst(14557771922122228604u64, "k_strata_kernel_json_de_types_HoldRule_24b0f16b_k6b5f8577", k_strata_kernel_json_de_types_HoldRule_24b0f16b_k6b5f8577__nm_init) }

fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_k6ce307d2__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("invalid length 1, expected struct HoldRule with 5 elements")))) };
}

pub fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_k6ce307d2() -> Tstrata_types_Result_bf59562b { __nm_konst(540371024242489333u64, "k_strata_kernel_json_de_types_HoldRule_24b0f16b_k6ce307d2", k_strata_kernel_json_de_types_HoldRule_24b0f16b_k6ce307d2__nm_init) }

fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_k7779d7f5__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `label`")))) };
}

pub fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_k7779d7f5() -> Tstrata_types_Result_bf59562b { __nm_konst(3676267108308955920u64, "k_strata_kernel_json_de_types_HoldRule_24b0f16b_k7779d7f5", k_strata_kernel_json_de_types_HoldRule_24b0f16b_k7779d7f5__nm_init) }

fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_k785851e7__nm_init() -> Arc<String> {
return Arc::new(String::from("approver"));
}

pub fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_k785851e7() -> Arc<String> { __nm_konst(6438225915978502684u64, "k_strata_kernel_json_de_types_HoldRule_24b0f16b_k785851e7", k_strata_kernel_json_de_types_HoldRule_24b0f16b_k785851e7__nm_init) }

fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_k81401269__nm_init() -> Tstd_Option_ac79e080 {
return Tstd_Option_ac79e080 { v: Arc::new(__nm_Tstd_Option_ac79e080::C0) };
}

pub fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_k81401269() -> Tstd_Option_ac79e080 { __nm_konst(16366271133618617657u64, "k_strata_kernel_json_de_types_HoldRule_24b0f16b_k81401269", k_strata_kernel_json_de_types_HoldRule_24b0f16b_k81401269__nm_init) }

fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_k8764df2f__nm_init() -> Tstrata_types_Result_c4d6287a {
return Tstrata_types_Result_c4d6287a { v: Arc::new(__nm_Tstrata_types_Result_c4d6287a::C1(Arc::new(String::from("missing field `target`")))) };
}

pub fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_k8764df2f() -> Tstrata_types_Result_c4d6287a { __nm_konst(2403997082078648127u64, "k_strata_kernel_json_de_types_HoldRule_24b0f16b_k8764df2f", k_strata_kernel_json_de_types_HoldRule_24b0f16b_k8764df2f__nm_init) }

fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_k8a82e8ec__nm_init() -> Tstrata_types_Result_d38bb06d {
return Tstrata_types_Result_d38bb06d { v: Arc::new(__nm_Tstrata_types_Result_d38bb06d::C1(Arc::new(String::from("missing field `id`")))) };
}

pub fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_k8a82e8ec() -> Tstrata_types_Result_d38bb06d { __nm_konst(16125653414421661479u64, "k_strata_kernel_json_de_types_HoldRule_24b0f16b_k8a82e8ec", k_strata_kernel_json_de_types_HoldRule_24b0f16b_k8a82e8ec__nm_init) }

fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_k90d803e4__nm_init() -> Tstd_Option_eb978f44 {
return Tstd_Option_eb978f44 { v: Arc::new(__nm_Tstd_Option_eb978f44::C0) };
}

pub fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_k90d803e4() -> Tstd_Option_eb978f44 { __nm_konst(4283642688842940118u64, "k_strata_kernel_json_de_types_HoldRule_24b0f16b_k90d803e4", k_strata_kernel_json_de_types_HoldRule_24b0f16b_k90d803e4__nm_init) }

fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_k957cc1ff__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_k957cc1ff() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(99677722024922515u64, "k_strata_kernel_json_de_types_HoldRule_24b0f16b_k957cc1ff", k_strata_kernel_json_de_types_HoldRule_24b0f16b_k957cc1ff__nm_init) }

fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_k959216a1__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_k959216a1() -> Tstd_Option_28373926 { __nm_konst(735131093038711120u64, "k_strata_kernel_json_de_types_HoldRule_24b0f16b_k959216a1", k_strata_kernel_json_de_types_HoldRule_24b0f16b_k959216a1__nm_init) }

fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_kbdfcf852__nm_init() -> Arc<String> {
return Arc::new(String::from("id"));
}

pub fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_kbdfcf852() -> Arc<String> { __nm_konst(15825628988084792201u64, "k_strata_kernel_json_de_types_HoldRule_24b0f16b_kbdfcf852", k_strata_kernel_json_de_types_HoldRule_24b0f16b_kbdfcf852__nm_init) }

fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_kcb060e68__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_kcb060e68() -> Arc<String> { __nm_konst(7101522023936136047u64, "k_strata_kernel_json_de_types_HoldRule_24b0f16b_kcb060e68", k_strata_kernel_json_de_types_HoldRule_24b0f16b_kcb060e68__nm_init) }

fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_kd21ff630__nm_init() -> Tstd_Option_f2e77094 {
return Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C0) };
}

pub fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_kd21ff630() -> Tstd_Option_f2e77094 { __nm_konst(16672546464395474114u64, "k_strata_kernel_json_de_types_HoldRule_24b0f16b_kd21ff630", k_strata_kernel_json_de_types_HoldRule_24b0f16b_kd21ff630__nm_init) }

fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_kdd0cbfe4__nm_init() -> Arc<String> {
return Arc::new(String::from("label"));
}

pub fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_kdd0cbfe4() -> Arc<String> { __nm_konst(514261429784245395u64, "k_strata_kernel_json_de_types_HoldRule_24b0f16b_kdd0cbfe4", k_strata_kernel_json_de_types_HoldRule_24b0f16b_kdd0cbfe4__nm_init) }

fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_kffdc8fa4__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_kffdc8fa4() -> Arc<String> { __nm_konst(13795738356803940102u64, "k_strata_kernel_json_de_types_HoldRule_24b0f16b_kffdc8fa4", k_strata_kernel_json_de_types_HoldRule_24b0f16b_kffdc8fa4__nm_init) }

pub fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_4b667a77 {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_d38bb06d;
let mut x_15: Tstrata_types_Result_d38bb06d;
let mut r_68: Tstrata_types_Result_4b667a77;
let mut r_185: Tstrata_types_Result_4b667a77;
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
__nm_fail("strata.kernel.json.de.types.HoldRule", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_types_HoldRuleId_6078b249(t_13);
} else {
r_14 = k_strata_kernel_json_de_types_HoldRule_24b0f16b_k5afb8819();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d38bb06d::C0(__f0) => {
let mut v_16: Tstrata_types_HoldRuleId;
let mut t_17: Big;
let mut t_18: u8;
let mut r_22: Tstrata_types_Result_bf59562b;
let mut x_23: Tstrata_types_Result_bf59562b;
let mut r_66: Tstrata_types_Result_4b667a77;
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
__nm_fail("strata.kernel.json.de.types.HoldRule", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_21 = v_7[__nm_ix(((__nm_btos(t_19)) as u64))].clone();
r_22 = k_strata_kernel_json_de_str_172dcb3a(t_21);
} else {
r_22 = k_strata_kernel_json_de_types_HoldRule_24b0f16b_k6ce307d2();
}
x_23 = r_22;
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_24: Arc<String>;
let mut t_25: Big;
let mut t_26: u8;
let mut r_30: Tstrata_types_Result_c4d6287a;
let mut x_31: Tstrata_types_Result_c4d6287a;
let mut r_64: Tstrata_types_Result_4b667a77;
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
__nm_fail("strata.kernel.json.de.types.HoldRule", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_29 = v_7[__nm_ix(((__nm_btos(t_27)) as u64))].clone();
r_30 = k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c(t_29);
} else {
r_30 = k_strata_kernel_json_de_types_HoldRule_24b0f16b_k3ef3e4e1();
}
x_31 = r_30;
{ let __nm_s = x_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4d6287a::C0(__f0) => {
let mut v_32: Tstrata_types_HoldTarget;
let mut t_33: Big;
let mut t_34: u8;
let mut r_39: Tstrata_types_Result_9f986ba3;
let mut x_40: Tstrata_types_Result_9f986ba3;
let mut r_62: Tstrata_types_Result_4b667a77;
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
__nm_fail("strata.kernel.json.de.types.HoldRule", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_38 = v_7[__nm_ix(((__nm_btos(t_36)) as u64))].clone();
r_39 = k_strata_kernel_json_de_option_2f131468_u(t_35, t_38);
} else {
r_39 = k_strata_kernel_json_de_types_HoldRule_24b0f16b_k24fbefe5();
}
x_40 = r_39;
{ let __nm_s = x_40;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
let mut v_41: Tstd_Option_28e54c83;
let mut t_42: Big;
let mut t_43: u8;
let mut r_47: Tstrata_types_Result_8b90c127;
let mut x_48: Tstrata_types_Result_8b90c127;
let mut r_60: Tstrata_types_Result_4b667a77;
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
__nm_fail("strata.kernel.json.de.types.HoldRule", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_46 = {v_7}[__nm_ix(((__nm_btos(t_44)) as u64))].clone();
r_47 = k_strata_kernel_json_de_types_CapabilityNa_ec380166(t_46);
} else {
r_47 = k_strata_kernel_json_de_types_HoldRule_24b0f16b_k227bf111();
}
x_48 = r_47;
{ let __nm_s = x_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8b90c127::C0(__f0) => {
let mut v_49: Tstrata_types_CapabilityName;
let mut t_50: Big;
let mut t_51: u8;
let mut r_58: Tstrata_types_Result_4b667a77;
v_49 = __f0;
t_50 = Big::S(5i64);
t_51 = __nm_blt(t_50, x_8.clone());
if (t_51) != 0 {
let mut t_52: Arc<String>;
let mut t_53: Arc<String>;
let mut t_54: Arc<String>;
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
t_52 = k_strata_kernel_json_de_types_HoldRule_24b0f16b_kcb060e68();
t_53 = __nm_bdec(x_8);
t_54 = __nm_cat(t_52, &*{t_53});
t_55 = k_strata_kernel_json_de_types_HoldRule_24b0f16b_kffdc8fa4();
t_56 = __nm_cat(t_54, &*{t_55});
r_58 = Tstrata_types_Result_4b667a77 { v: Arc::new(__nm_Tstrata_types_Result_4b667a77::C1(t_56)) };
} else {
let mut t_57: Tstrata_types_HoldRule;
t_57 = Tstrata_types_HoldRule { f_0: v_16, f_1: v_24, f_2: v_32, f_3: v_41, f_4: v_49 };
r_58 = Tstrata_types_Result_4b667a77 { v: Arc::new(__nm_Tstrata_types_Result_4b667a77::C0(t_57)) };
}
r_60 = r_58;
}
__nm_Tstrata_types_Result_8b90c127::C1(__f0) => {
let mut v_59: Arc<String>;
v_59 = __f0;
r_60 = Tstrata_types_Result_4b667a77 { v: Arc::new(__nm_Tstrata_types_Result_4b667a77::C1(v_59)) };
}
_ => {
__nm_trap();
}
}
}
r_62 = r_60;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
let mut v_61: Arc<String>;
v_61 = __f0;
r_62 = Tstrata_types_Result_4b667a77 { v: Arc::new(__nm_Tstrata_types_Result_4b667a77::C1(v_61)) };
}
_ => {
__nm_trap();
}
}
}
r_64 = r_62;
}
__nm_Tstrata_types_Result_c4d6287a::C1(__f0) => {
let mut v_63: Arc<String>;
v_63 = __f0;
r_64 = Tstrata_types_Result_4b667a77 { v: Arc::new(__nm_Tstrata_types_Result_4b667a77::C1(v_63)) };
}
_ => {
__nm_trap();
}
}
}
r_66 = r_64;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_65: Arc<String>;
v_65 = __f0;
r_66 = Tstrata_types_Result_4b667a77 { v: Arc::new(__nm_Tstrata_types_Result_4b667a77::C1(v_65)) };
}
_ => {
__nm_trap();
}
}
}
r_68 = r_66;
}
__nm_Tstrata_types_Result_d38bb06d::C1(__f0) => {
let mut v_67: Arc<String>;
v_67 = __f0;
r_68 = Tstrata_types_Result_4b667a77 { v: Arc::new(__nm_Tstrata_types_Result_4b667a77::C1(v_67)) };
}
_ => {
__nm_trap();
}
}
}
r_185 = r_68;
return r_185;
}

pub fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_o1(mut v_69: Tstd_Map_3e2222ea) -> Tstrata_types_Result_4b667a77 {
let mut t_70: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_71: Arc<String>;
let mut t_72: Tstd_Option_3ee93bd4;
let mut r_75: Tstd_Option_eb978f44;
let mut x_76: Tstd_Option_eb978f44;
let mut t_77: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_78: Arc<String>;
let mut t_79: Tstd_Option_3ee93bd4;
let mut r_82: Tstd_Option_f2e77094;
let mut x_83: Tstd_Option_f2e77094;
let mut t_84: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_85: Arc<String>;
let mut t_86: Tstd_Option_3ee93bd4;
let mut r_89: Tstd_Option_a28aaea9;
let mut x_90: Tstd_Option_a28aaea9;
let mut t_91: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_92: Arc<String>;
let mut t_93: Tstd_Option_3ee93bd4;
let mut r_97: Tstd_Option_ac79e080;
let mut x_98: Tstd_Option_ac79e080;
let mut t_99: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_100: Arc<String>;
let mut t_101: Tstd_Option_3ee93bd4;
let mut r_104: Tstd_Option_10686823;
let mut x_105: Tstd_Option_10686823;
let mut x_106: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_113: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_114: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_121: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_122: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_129: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_130: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_137: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_138: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_145: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_146: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_147: Tstd_Option_28373926;
let mut t_148: Tstd_Option_28373926;
let mut t_150: u64;
let mut t_151: u64;
let mut r_184: Tstrata_types_Result_4b667a77;
let mut r_185: Tstrata_types_Result_4b667a77;
t_70 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_71 = k_strata_kernel_json_de_types_HoldRule_24b0f16b_kbdfcf852();
t_72 = k_std_map_get_a108ffd7_u(t_70, v_69.clone(), t_71);
{ let __nm_s = t_72;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_75 = k_strata_kernel_json_de_types_HoldRule_24b0f16b_k90d803e4();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_73: Tstrata_types_Json;
let mut t_74: Tstrata_types_Result_d38bb06d;
v_73 = __f0;
t_74 = k_strata_kernel_json_de_types_HoldRuleId_6078b249(v_73);
r_75 = Tstd_Option_eb978f44 { v: Arc::new(__nm_Tstd_Option_eb978f44::C1(t_74)) };
}
_ => {
__nm_trap();
}
}
}
x_76 = r_75;
t_77 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_78 = k_strata_kernel_json_de_types_HoldRule_24b0f16b_kdd0cbfe4();
t_79 = k_std_map_get_a108ffd7_u(t_77, v_69.clone(), t_78);
{ let __nm_s = t_79;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_82 = k_strata_kernel_json_de_types_HoldRule_24b0f16b_kd21ff630();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_80: Tstrata_types_Json;
let mut t_81: Tstrata_types_Result_bf59562b;
v_80 = __f0;
t_81 = k_strata_kernel_json_de_str_172dcb3a(v_80);
r_82 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_81)) };
}
_ => {
__nm_trap();
}
}
}
x_83 = r_82;
t_84 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_85 = k_strata_kernel_json_de_types_HoldRule_24b0f16b_k6b5f8577();
t_86 = k_std_map_get_a108ffd7_u(t_84, v_69.clone(), t_85);
{ let __nm_s = t_86;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_89 = k_strata_kernel_json_de_types_HoldRule_24b0f16b_k2e7e52b1();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_87: Tstrata_types_Json;
let mut t_88: Tstrata_types_Result_c4d6287a;
v_87 = __f0;
t_88 = k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c(v_87);
r_89 = Tstd_Option_a28aaea9 { v: Arc::new(__nm_Tstd_Option_a28aaea9::C1(t_88)) };
}
_ => {
__nm_trap();
}
}
}
x_90 = r_89;
t_91 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_92 = k_strata_kernel_json_de_types_HoldRule_24b0f16b_k27781752();
t_93 = k_std_map_get_a108ffd7_u(t_91, v_69.clone(), t_92);
{ let __nm_s = t_93;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_97 = k_strata_kernel_json_de_types_HoldRule_24b0f16b_k81401269();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_94: Tstrata_types_Json;
v_94 = __f0;
r_97 = k_strata_kernel_json_de_types_HoldRule_24b0f16b_o3(v_94);
}
_ => {
__nm_trap();
}
}
}
x_98 = r_97;
t_99 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_100 = k_strata_kernel_json_de_types_HoldRule_24b0f16b_k785851e7();
t_101 = k_std_map_get_a108ffd7_u(t_99, v_69, t_100);
{ let __nm_s = t_101;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_104 = k_strata_kernel_json_de_types_HoldRule_24b0f16b_k39ab53f8();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_102: Tstrata_types_Json;
let mut t_103: Tstrata_types_Result_8b90c127;
v_102 = __f0;
t_103 = k_strata_kernel_json_de_types_CapabilityNa_ec380166(v_102);
r_104 = Tstd_Option_10686823 { v: Arc::new(__nm_Tstd_Option_10686823::C1(t_103)) };
}
_ => {
__nm_trap();
}
}
}
x_105 = r_104;
x_106 = k_strata_kernel_json_de_types_HoldRule_24b0f16b_k957cc1ff();
{ let __nm_s = x_76.clone();
match &*__nm_s.v {
__nm_Tstd_Option_eb978f44::C0 => {
r_113 = x_106;
}
__nm_Tstd_Option_eb978f44::C1(__f0) => {
let mut v_107: Tstrata_types_Result_d38bb06d;
v_107 = __f0.clone();
r_113 = k_strata_kernel_json_de_types_HoldRule_24b0f16b_o4(v_107, x_106);
}
_ => {
__nm_trap();
}
}
}
x_114 = r_113;
{ let __nm_s = x_83.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_121 = x_114;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_115: Tstrata_types_Result_bf59562b;
v_115 = __f0.clone();
r_121 = k_strata_kernel_json_de_types_HoldRule_24b0f16b_o5(v_115, x_114);
}
_ => {
__nm_trap();
}
}
}
x_122 = r_121;
{ let __nm_s = x_90.clone();
match &*__nm_s.v {
__nm_Tstd_Option_a28aaea9::C0 => {
r_129 = x_122;
}
__nm_Tstd_Option_a28aaea9::C1(__f0) => {
let mut v_123: Tstrata_types_Result_c4d6287a;
v_123 = __f0.clone();
r_129 = k_strata_kernel_json_de_types_HoldRule_24b0f16b_o6(v_123, x_122);
}
_ => {
__nm_trap();
}
}
}
x_130 = r_129;
{ let __nm_s = x_98.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac79e080::C0 => {
r_137 = x_130;
}
__nm_Tstd_Option_ac79e080::C1(__f0) => {
let mut v_131: Tstrata_types_Result_9f986ba3;
v_131 = __f0.clone();
r_137 = k_strata_kernel_json_de_types_HoldRule_24b0f16b_o7(v_131, x_130);
}
_ => {
__nm_trap();
}
}
}
x_138 = r_137;
{ let __nm_s = x_105.clone();
match &*__nm_s.v {
__nm_Tstd_Option_10686823::C0 => {
r_145 = x_138;
}
__nm_Tstd_Option_10686823::C1(__f0) => {
let mut v_139: Tstrata_types_Result_8b90c127;
v_139 = __f0.clone();
r_145 = k_strata_kernel_json_de_types_HoldRule_24b0f16b_o8(v_139, x_138);
}
_ => {
__nm_trap();
}
}
}
x_146 = r_145;
t_147 = k_strata_kernel_json_de_types_HoldRule_24b0f16b_k959216a1();
t_148 = t_147;
t_150 = 0u64;
t_151 = (x_146.len() as u64);
'l_L_152: loop {
__nm_tick("strata.kernel.json.de.types.HoldRule");
let mut t_149: Tstd_Tuple2_c93ae201;
let mut r_156: Tstd_Option_28373926;
if ((((t_150) >= (t_151)) as u8)) != 0 {
break 'l_L_152;
} else {
}
t_149 = x_146[__nm_ix(t_150)].clone();
{ let __nm_s = t_148.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_156 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_149)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_153: Tstd_Tuple2_c93ae201;
v_153 = __f0.clone();
r_156 = k_strata_kernel_json_de_types_HoldRule_24b0f16b_o9(t_149, v_153, t_148);
}
_ => {
__nm_trap();
}
}
}
t_148 = r_156;
t_150 = (t_150).wrapping_add(1u64);
}
{ let __nm_s = t_148;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
r_184 = k_strata_kernel_json_de_types_HoldRule_24b0f16b_o2(x_76, x_83, x_90, x_98, x_105);
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_183: Tstd_Tuple2_c93ae201;
v_183 = __f0;
r_184 = Tstrata_types_Result_4b667a77 { v: Arc::new(__nm_Tstrata_types_Result_4b667a77::C1(v_183.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_185 = r_184;
return r_185;
}

pub fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_o2(mut x_76: Tstd_Option_eb978f44, mut x_83: Tstd_Option_f2e77094, mut x_90: Tstd_Option_a28aaea9, mut x_98: Tstd_Option_ac79e080, mut x_105: Tstd_Option_10686823) -> Tstrata_types_Result_4b667a77 {
let mut r_158: Tstrata_types_Result_d38bb06d;
let mut r_182: Tstrata_types_Result_4b667a77;
let mut r_184: Tstrata_types_Result_4b667a77;
{ let __nm_s = x_76;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_eb978f44::C0 => {
r_158 = k_strata_kernel_json_de_types_HoldRule_24b0f16b_k8a82e8ec();
}
__nm_Tstd_Option_eb978f44::C1(__f0) => {
let mut v_157: Tstrata_types_Result_d38bb06d;
v_157 = __f0;
r_158 = v_157;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_158;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d38bb06d::C0(__f0) => {
let mut v_159: Tstrata_types_HoldRuleId;
let mut r_161: Tstrata_types_Result_bf59562b;
let mut r_180: Tstrata_types_Result_4b667a77;
v_159 = __f0;
{ let __nm_s = x_83;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_161 = k_strata_kernel_json_de_types_HoldRule_24b0f16b_k7779d7f5();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_160: Tstrata_types_Result_bf59562b;
v_160 = __f0;
r_161 = v_160;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_161;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_162: Arc<String>;
let mut r_164: Tstrata_types_Result_c4d6287a;
let mut r_178: Tstrata_types_Result_4b667a77;
v_162 = __f0;
{ let __nm_s = x_90;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a28aaea9::C0 => {
r_164 = k_strata_kernel_json_de_types_HoldRule_24b0f16b_k8764df2f();
}
__nm_Tstd_Option_a28aaea9::C1(__f0) => {
let mut v_163: Tstrata_types_Result_c4d6287a;
v_163 = __f0;
r_164 = v_163;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_164;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4d6287a::C0(__f0) => {
let mut v_165: Tstrata_types_HoldTarget;
let mut r_167: Tstrata_types_Result_9f986ba3;
let mut r_176: Tstrata_types_Result_4b667a77;
v_165 = __f0;
{ let __nm_s = x_98;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac79e080::C0 => {
r_167 = k_strata_kernel_json_de_types_HoldRule_24b0f16b_k24fbefe5();
}
__nm_Tstd_Option_ac79e080::C1(__f0) => {
let mut v_166: Tstrata_types_Result_9f986ba3;
v_166 = __f0;
r_167 = v_166;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_167;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
let mut v_168: Tstd_Option_28e54c83;
let mut r_170: Tstrata_types_Result_8b90c127;
let mut r_174: Tstrata_types_Result_4b667a77;
v_168 = __f0;
{ let __nm_s = x_105;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_10686823::C0 => {
r_170 = k_strata_kernel_json_de_types_HoldRule_24b0f16b_k400f59fd();
}
__nm_Tstd_Option_10686823::C1(__f0) => {
let mut v_169: Tstrata_types_Result_8b90c127;
v_169 = __f0;
r_170 = v_169;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_170;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8b90c127::C0(__f0) => {
let mut v_171: Tstrata_types_CapabilityName;
let mut t_172: Tstrata_types_HoldRule;
v_171 = __f0;
t_172 = Tstrata_types_HoldRule { f_0: v_159, f_1: v_162, f_2: v_165, f_3: v_168, f_4: v_171 };
r_174 = Tstrata_types_Result_4b667a77 { v: Arc::new(__nm_Tstrata_types_Result_4b667a77::C0(t_172)) };
}
__nm_Tstrata_types_Result_8b90c127::C1(__f0) => {
let mut v_173: Arc<String>;
v_173 = __f0;
r_174 = Tstrata_types_Result_4b667a77 { v: Arc::new(__nm_Tstrata_types_Result_4b667a77::C1(v_173)) };
}
_ => {
__nm_trap();
}
}
}
r_176 = r_174;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
let mut v_175: Arc<String>;
v_175 = __f0;
r_176 = Tstrata_types_Result_4b667a77 { v: Arc::new(__nm_Tstrata_types_Result_4b667a77::C1(v_175)) };
}
_ => {
__nm_trap();
}
}
}
r_178 = r_176;
}
__nm_Tstrata_types_Result_c4d6287a::C1(__f0) => {
let mut v_177: Arc<String>;
v_177 = __f0;
r_178 = Tstrata_types_Result_4b667a77 { v: Arc::new(__nm_Tstrata_types_Result_4b667a77::C1(v_177)) };
}
_ => {
__nm_trap();
}
}
}
r_180 = r_178;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_179: Arc<String>;
v_179 = __f0;
r_180 = Tstrata_types_Result_4b667a77 { v: Arc::new(__nm_Tstrata_types_Result_4b667a77::C1(v_179)) };
}
_ => {
__nm_trap();
}
}
}
r_182 = r_180;
}
__nm_Tstrata_types_Result_d38bb06d::C1(__f0) => {
let mut v_181: Arc<String>;
v_181 = __f0;
r_182 = Tstrata_types_Result_4b667a77 { v: Arc::new(__nm_Tstrata_types_Result_4b667a77::C1(v_181)) };
}
_ => {
__nm_trap();
}
}
}
r_184 = r_182;
return r_184;
}

pub fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_o3(mut v_94: Tstrata_types_Json) -> Tstd_Option_ac79e080 {
let mut t_95: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>;
let mut t_96: Tstrata_types_Result_9f986ba3;
let mut r_97: Tstd_Option_ac79e080;
t_95 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_51e0da99 { k_strata_kernel_json_de_types_Expr_5fe5a722(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>) };
t_96 = k_strata_kernel_json_de_option_2f131468_u(t_95, v_94);
r_97 = Tstd_Option_ac79e080 { v: Arc::new(__nm_Tstd_Option_ac79e080::C1(t_96)) };
return r_97;
}

pub fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_o4(mut v_107: Tstrata_types_Result_d38bb06d, mut x_106: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_112: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_113: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_107;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d38bb06d::C0(__f0) => {
r_112 = x_106;
}
__nm_Tstrata_types_Result_d38bb06d::C1(__f0) => {
let mut v_109: Arc<String>;
let mut t_110: Arc<String>;
let mut t_111: Tstd_Tuple2_c93ae201;
v_109 = __f0;
t_110 = k_strata_kernel_json_de_types_HoldRule_24b0f16b_kbdfcf852();
t_111 = Tstd_Tuple2_c93ae201 { f_0: t_110, f_1: v_109 };
r_112 = { let mut __t = x_106; let __v = t_111; __nm_push("strata.kernel.json.de.types.HoldRule", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_113 = r_112;
return r_113;
}

pub fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_o5(mut v_115: Tstrata_types_Result_bf59562b, mut x_114: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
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
t_118 = k_strata_kernel_json_de_types_HoldRule_24b0f16b_kdd0cbfe4();
t_119 = Tstd_Tuple2_c93ae201 { f_0: t_118, f_1: v_117 };
r_120 = { let mut __t = x_114; let __v = t_119; __nm_push("strata.kernel.json.de.types.HoldRule", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_121 = r_120;
return r_121;
}

pub fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_o6(mut v_123: Tstrata_types_Result_c4d6287a, mut x_122: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_128: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_129: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_123;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4d6287a::C0(__f0) => {
r_128 = x_122;
}
__nm_Tstrata_types_Result_c4d6287a::C1(__f0) => {
let mut v_125: Arc<String>;
let mut t_126: Arc<String>;
let mut t_127: Tstd_Tuple2_c93ae201;
v_125 = __f0;
t_126 = k_strata_kernel_json_de_types_HoldRule_24b0f16b_k6b5f8577();
t_127 = Tstd_Tuple2_c93ae201 { f_0: t_126, f_1: v_125 };
r_128 = { let mut __t = x_122; let __v = t_127; __nm_push("strata.kernel.json.de.types.HoldRule", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_129 = r_128;
return r_129;
}

pub fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_o7(mut v_131: Tstrata_types_Result_9f986ba3, mut x_130: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_136: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_137: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_131;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
r_136 = x_130;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
let mut v_133: Arc<String>;
let mut t_134: Arc<String>;
let mut t_135: Tstd_Tuple2_c93ae201;
v_133 = __f0;
t_134 = k_strata_kernel_json_de_types_HoldRule_24b0f16b_k27781752();
t_135 = Tstd_Tuple2_c93ae201 { f_0: t_134, f_1: v_133 };
r_136 = { let mut __t = x_130; let __v = t_135; __nm_push("strata.kernel.json.de.types.HoldRule", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_137 = r_136;
return r_137;
}

pub fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_o8(mut v_139: Tstrata_types_Result_8b90c127, mut x_138: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_144: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_145: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_139;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8b90c127::C0(__f0) => {
r_144 = x_138;
}
__nm_Tstrata_types_Result_8b90c127::C1(__f0) => {
let mut v_141: Arc<String>;
let mut t_142: Arc<String>;
let mut t_143: Tstd_Tuple2_c93ae201;
v_141 = __f0;
t_142 = k_strata_kernel_json_de_types_HoldRule_24b0f16b_k785851e7();
t_143 = Tstd_Tuple2_c93ae201 { f_0: t_142, f_1: v_141 };
r_144 = { let mut __t = x_138; let __v = t_143; __nm_push("strata.kernel.json.de.types.HoldRule", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_145 = r_144;
return r_145;
}

pub fn k_strata_kernel_json_de_types_HoldRule_24b0f16b_o9(mut t_149: Tstd_Tuple2_c93ae201, mut v_153: Tstd_Tuple2_c93ae201, mut t_148: Tstd_Option_28373926) -> Tstd_Option_28373926 {
let mut t_154: u8;
let mut r_155: Tstd_Option_28373926;
let mut r_156: Tstd_Option_28373926;
t_154 = __nm_slt(&*{t_149.f_0.clone()}, &*{v_153.f_0});
if (t_154) != 0 {
r_155 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_149)) };
} else {
r_155 = t_148;
}
r_156 = r_155;
return r_156;
}

pub fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_c4d6287a {
let mut r_179: Tstrata_types_Result_c4d6287a;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_5: Arc<String>;
v_5 = __f0.clone();
r_179 = k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_o0(v_5);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_22: Tstd_Map_3e2222ea;
v_22 = __f0.clone();
r_179 = k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_o1(v_22);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k5c893a0e();
r_179 = k_strata_kernel_json_de_invalid_16cf53c8_u(a0, t_0);
}
}
}
return r_179;
}

fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k1d94d0d9__nm_init() -> Arc<String> {
return Arc::new(String::from("role"));
}

pub fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k1d94d0d9() -> Arc<String> { __nm_konst(14235762296133181976u64, "k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k1d94d0d9", k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k1d94d0d9__nm_init) }

fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k270b8362__nm_init() -> Arc<String> {
return Arc::new(String::from("`, expected one of `Operation`, `Role`, `Setting`"));
}

pub fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k270b8362() -> Arc<String> { __nm_konst(11813667317603793294u64, "k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k270b8362", k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k270b8362__nm_init) }

fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k3fe6e5ac__nm_init() -> Arc<String> {
return Arc::new(String::from("struct variant"));
}

pub fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k3fe6e5ac() -> Arc<String> { __nm_konst(2287390792082660070u64, "k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k3fe6e5ac", k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k3fe6e5ac__nm_init) }

fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k450fb240__nm_init() -> Tstd_Option_7644f3f6 {
return Tstd_Option_7644f3f6 { v: Arc::new(__nm_Tstd_Option_7644f3f6::C0) };
}

pub fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k450fb240() -> Tstd_Option_7644f3f6 { __nm_konst(11485090052397730766u64, "k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k450fb240", k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k450fb240__nm_init) }

fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k54c1a59e__nm_init() -> Arc<String> {
return Arc::new(String::from("Role"));
}

pub fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k54c1a59e() -> Arc<String> { __nm_konst(6169274527166348132u64, "k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k54c1a59e", k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k54c1a59e__nm_init) }

fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k5c893a0e__nm_init() -> Arc<String> {
return Arc::new(String::from("string or map"));
}

pub fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k5c893a0e() -> Arc<String> { __nm_konst(15256047675154651548u64, "k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k5c893a0e", k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k5c893a0e__nm_init) }

fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k60716ae1__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k60716ae1() -> Tstd_Option_28373926 { __nm_konst(9254468833374944839u64, "k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k60716ae1", k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k60716ae1__nm_init) }

fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k62623af8__nm_init() -> Arc<String> {
return Arc::new(String::from("operation"));
}

pub fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k62623af8() -> Arc<String> { __nm_konst(2013854542459765750u64, "k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k62623af8", k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k62623af8__nm_init) }

fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k6aa7a80c__nm_init() -> Arc<String> {
return Arc::new(String::from("Operation"));
}

pub fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k6aa7a80c() -> Arc<String> { __nm_konst(13597910989616256509u64, "k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k6aa7a80c", k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k6aa7a80c__nm_init) }

fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k74ec84e0__nm_init() -> Tstd_Option_89987043 {
return Tstd_Option_89987043 { v: Arc::new(__nm_Tstd_Option_89987043::C0) };
}

pub fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k74ec84e0() -> Tstd_Option_89987043 { __nm_konst(11878963509217814471u64, "k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k74ec84e0", k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k74ec84e0__nm_init) }

fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k7b568fb5__nm_init() -> Tstd_Option_67bee7cd {
return Tstd_Option_67bee7cd { v: Arc::new(__nm_Tstd_Option_67bee7cd::C0) };
}

pub fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k7b568fb5() -> Tstd_Option_67bee7cd { __nm_konst(750905094584775419u64, "k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k7b568fb5", k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k7b568fb5__nm_init) }

fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k8073babd__nm_init() -> Tstrata_types_Result_c4d6287a {
return Tstrata_types_Result_c4d6287a { v: Arc::new(__nm_Tstrata_types_Result_c4d6287a::C1(Arc::new(String::from("invalid type: unit variant, expected struct variant")))) };
}

pub fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k8073babd() -> Tstrata_types_Result_c4d6287a { __nm_konst(9686244823549868190u64, "k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k8073babd", k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k8073babd__nm_init) }

fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k80d989d1__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown variant `"));
}

pub fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k80d989d1() -> Arc<String> { __nm_konst(13763259968350475114u64, "k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k80d989d1", k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k80d989d1__nm_init) }

fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k839a4edd__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k839a4edd() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(590960311509700532u64, "k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k839a4edd", k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k839a4edd__nm_init) }

fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k90238d45__nm_init() -> Arc<String> {
return Arc::new(String::from("Setting"));
}

pub fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k90238d45() -> Arc<String> { __nm_konst(263665396967272735u64, "k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k90238d45", k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k90238d45__nm_init) }

fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_ka0f85fcf__nm_init() -> Tstrata_types_Result_c4d6287a {
return Tstrata_types_Result_c4d6287a { v: Arc::new(__nm_Tstrata_types_Result_c4d6287a::C1(Arc::new(String::from("invalid value: map, expected map with a single key")))) };
}

pub fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_ka0f85fcf() -> Tstrata_types_Result_c4d6287a { __nm_konst(4710007008635533868u64, "k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_ka0f85fcf", k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_ka0f85fcf__nm_init) }

fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_kac3864a9__nm_init() -> Tstrata_types_Result_f42fbd00 {
return Tstrata_types_Result_f42fbd00 { v: Arc::new(__nm_Tstrata_types_Result_f42fbd00::C1(Arc::new(String::from("missing field `operation`")))) };
}

pub fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_kac3864a9() -> Tstrata_types_Result_f42fbd00 { __nm_konst(3099285401751432619u64, "k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_kac3864a9", k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_kac3864a9__nm_init) }

fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_kad46f9ac__nm_init() -> Arc<String> {
return Arc::new(String::from("setting"));
}

pub fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_kad46f9ac() -> Arc<String> { __nm_konst(4486179225279611886u64, "k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_kad46f9ac", k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_kad46f9ac__nm_init) }

fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_kbb7a86de__nm_init() -> Tstrata_types_Result_165047e6 {
return Tstrata_types_Result_165047e6 { v: Arc::new(__nm_Tstrata_types_Result_165047e6::C1(Arc::new(String::from("missing field `role`")))) };
}

pub fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_kbb7a86de() -> Tstrata_types_Result_165047e6 { __nm_konst(13799600309285048083u64, "k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_kbb7a86de", k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_kbb7a86de__nm_init) }

fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_kf3583e00__nm_init() -> Tstrata_types_Result_66e67c25 {
return Tstrata_types_Result_66e67c25 { v: Arc::new(__nm_Tstrata_types_Result_66e67c25::C1(Arc::new(String::from("missing field `setting`")))) };
}

pub fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_kf3583e00() -> Tstrata_types_Result_66e67c25 { __nm_konst(4435988357998337942u64, "k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_kf3583e00", k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_kf3583e00__nm_init) }

pub fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_o0(mut v_5: Arc<String>) -> Tstrata_types_Result_c4d6287a {
let mut x_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: u8;
let mut r_19: Tstrata_types_Result_c4d6287a;
let mut r_179: Tstrata_types_Result_c4d6287a;
x_6 = v_5;
t_7 = k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k6aa7a80c();
t_8 = __nm_seq(&*{x_6.clone()}, &*{t_7});
if (t_8) != 0 {
r_19 = k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k8073babd();
} else {
let mut t_9: Arc<String>;
let mut t_10: u8;
let mut r_18: Tstrata_types_Result_c4d6287a;
t_9 = k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k54c1a59e();
t_10 = __nm_seq(&*{x_6.clone()}, &*{t_9});
if (t_10) != 0 {
r_18 = k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k8073babd();
} else {
let mut t_11: Arc<String>;
let mut t_12: u8;
let mut r_17: Tstrata_types_Result_c4d6287a;
t_11 = k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k90238d45();
t_12 = __nm_seq(&*{x_6.clone()}, &*{t_11});
if (t_12) != 0 {
r_17 = k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k8073babd();
} else {
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
t_13 = k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k80d989d1();
t_14 = __nm_cat(t_13, &*{x_6});
t_15 = k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k270b8362();
t_16 = __nm_cat(t_14, &*{t_15});
r_17 = Tstrata_types_Result_c4d6287a { v: Arc::new(__nm_Tstrata_types_Result_c4d6287a::C1(t_16)) };
}
r_18 = r_17;
}
r_19 = r_18;
}
r_179 = r_19;
return r_179;
}

pub fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_o1(mut v_22: Tstd_Map_3e2222ea) -> Tstrata_types_Result_c4d6287a {
let mut t_23: Big;
let mut t_24: Big;
let mut t_25: u8;
let mut r_178: Tstrata_types_Result_c4d6287a;
let mut r_179: Tstrata_types_Result_c4d6287a;
t_23 = k_std_map_size_a9803e75(v_22.clone());
t_24 = Big::S(1i64);
t_25 = __nm_beq(t_23, t_24);
if (t_25) != 0 {
r_178 = k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_o2(v_22);
} else {
r_178 = k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_ka0f85fcf();
}
r_179 = r_178;
return r_179;
}

pub fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_o2(mut v_22: Tstd_Map_3e2222ea) -> Tstrata_types_Result_c4d6287a {
let mut t_26: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_27: Big;
let mut t_28: Big;
let mut t_29: Tstd_Tuple2_10f8778a;
let mut t_30: Arc<String>;
let mut t_31: u8;
let mut r_177: Tstrata_types_Result_c4d6287a;
let mut r_178: Tstrata_types_Result_c4d6287a;
t_26 = k_std_map_entries_cdcfb600(v_22);
t_27 = Big::S(0i64);
t_28 = __nm_bofu((((t_26.len() as u64)) as u128));
if (((__nm_blt(t_27.clone(), Big::S(0i64))) | (__nm_ble(t_28, t_27.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.HoldTarget", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_29 = {t_26}[__nm_ix(((__nm_btos(t_27)) as u64))].clone();
t_30 = k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k6aa7a80c();
t_31 = __nm_seq(&*{t_29.f_0.clone()}, &*{t_30});
if (t_31) != 0 {
r_177 = k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_o3(t_29);
} else {
r_177 = k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_o4(t_29);
}
r_178 = r_177;
return r_178;
}

pub fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_o3(mut t_29: Tstd_Tuple2_10f8778a) -> Tstrata_types_Result_c4d6287a {
let mut r_76: Tstrata_types_Result_c4d6287a;
let mut r_177: Tstrata_types_Result_c4d6287a;
{ let __nm_s = t_29.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_41: Tstd_Map_3e2222ea;
let mut t_42: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_43: Arc<String>;
let mut t_44: Tstd_Option_3ee93bd4;
let mut r_47: Tstd_Option_7644f3f6;
let mut x_48: Tstd_Option_7644f3f6;
let mut x_49: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_56: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_57: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_58: Tstd_Option_28373926;
let mut t_59: Tstd_Option_28373926;
let mut t_61: u64;
let mut t_62: u64;
let mut r_75: Tstrata_types_Result_c4d6287a;
v_41 = __f0.clone();
t_42 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_43 = k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k62623af8();
t_44 = k_std_map_get_a108ffd7_u(t_42, v_41, t_43);
{ let __nm_s = t_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_47 = k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k450fb240();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_45: Tstrata_types_Json;
let mut t_46: Tstrata_types_Result_f42fbd00;
v_45 = __f0;
t_46 = k_strata_kernel_json_de_types_TenantOperat_fb5a9eaa(v_45);
r_47 = Tstd_Option_7644f3f6 { v: Arc::new(__nm_Tstd_Option_7644f3f6::C1(t_46)) };
}
_ => {
__nm_trap();
}
}
}
x_48 = r_47;
x_49 = k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k839a4edd();
{ let __nm_s = x_48.clone();
match &*__nm_s.v {
__nm_Tstd_Option_7644f3f6::C0 => {
r_56 = x_49;
}
__nm_Tstd_Option_7644f3f6::C1(__f0) => {
let mut v_50: Tstrata_types_Result_f42fbd00;
let mut r_55: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_50 = __f0.clone();
{ let __nm_s = v_50;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f42fbd00::C0(__f0) => {
r_55 = x_49;
}
__nm_Tstrata_types_Result_f42fbd00::C1(__f0) => {
let mut v_52: Arc<String>;
let mut t_53: Arc<String>;
let mut t_54: Tstd_Tuple2_c93ae201;
v_52 = __f0;
t_53 = k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k62623af8();
t_54 = Tstd_Tuple2_c93ae201 { f_0: t_53, f_1: v_52 };
r_55 = { let mut __t = x_49; let __v = t_54; __nm_push("strata.kernel.json.de.types.HoldTarget", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_56 = r_55;
}
_ => {
__nm_trap();
}
}
}
x_57 = r_56;
t_58 = k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k60716ae1();
t_59 = t_58;
t_61 = 0u64;
t_62 = (x_57.len() as u64);
'l_L_63: loop {
__nm_tick("strata.kernel.json.de.types.HoldTarget");
let mut t_60: Tstd_Tuple2_c93ae201;
let mut r_67: Tstd_Option_28373926;
if ((((t_61) >= (t_62)) as u8)) != 0 {
break 'l_L_63;
} else {
}
t_60 = x_57[__nm_ix(t_61)].clone();
{ let __nm_s = t_59.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_67 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_60)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_64: Tstd_Tuple2_c93ae201;
let mut t_65: u8;
let mut r_66: Tstd_Option_28373926;
v_64 = __f0.clone();
t_65 = __nm_slt(&*{t_60.f_0.clone()}, &*{v_64.f_0});
if (t_65) != 0 {
r_66 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_60)) };
} else {
r_66 = t_59;
}
r_67 = r_66;
}
_ => {
__nm_trap();
}
}
}
t_59 = r_67;
t_61 = (t_61).wrapping_add(1u64);
}
{ let __nm_s = t_59;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_69: Tstrata_types_Result_f42fbd00;
let mut r_73: Tstrata_types_Result_c4d6287a;
{ let __nm_s = x_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7644f3f6::C0 => {
r_69 = k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_kac3864a9();
}
__nm_Tstd_Option_7644f3f6::C1(__f0) => {
let mut v_68: Tstrata_types_Result_f42fbd00;
v_68 = __f0;
r_69 = v_68;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_69;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f42fbd00::C0(__f0) => {
let mut v_70: Tstrata_types_TenantOperationId;
let mut t_71: Tstrata_types_HoldTarget;
v_70 = __f0;
t_71 = Tstrata_types_HoldTarget { v: Arc::new(__nm_Tstrata_types_HoldTarget::C0(v_70)) };
r_73 = Tstrata_types_Result_c4d6287a { v: Arc::new(__nm_Tstrata_types_Result_c4d6287a::C0(t_71)) };
}
__nm_Tstrata_types_Result_f42fbd00::C1(__f0) => {
let mut v_72: Arc<String>;
v_72 = __f0;
r_73 = Tstrata_types_Result_c4d6287a { v: Arc::new(__nm_Tstrata_types_Result_c4d6287a::C1(v_72)) };
}
_ => {
__nm_trap();
}
}
}
r_75 = r_73;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_74: Tstd_Tuple2_c93ae201;
v_74 = __f0;
r_75 = Tstrata_types_Result_c4d6287a { v: Arc::new(__nm_Tstrata_types_Result_c4d6287a::C1(v_74.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_76 = r_75;
}
_ => {
let mut t_32: Arc<String>;
t_32 = k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k3fe6e5ac();
r_76 = k_strata_kernel_json_de_invalid_16cf53c8_u(t_29.f_1, t_32);
}
}
}
r_177 = r_76;
return r_177;
}

pub fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_o4(mut t_29: Tstd_Tuple2_10f8778a) -> Tstrata_types_Result_c4d6287a {
let mut t_77: Arc<String>;
let mut t_78: u8;
let mut r_176: Tstrata_types_Result_c4d6287a;
let mut r_177: Tstrata_types_Result_c4d6287a;
t_77 = k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k54c1a59e();
t_78 = __nm_seq(&*{t_29.f_0.clone()}, &*{t_77});
if (t_78) != 0 {
r_176 = k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_o5(t_29);
} else {
r_176 = k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_o6(t_29);
}
r_177 = r_176;
return r_177;
}

pub fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_o5(mut t_29: Tstd_Tuple2_10f8778a) -> Tstrata_types_Result_c4d6287a {
let mut r_123: Tstrata_types_Result_c4d6287a;
let mut r_176: Tstrata_types_Result_c4d6287a;
{ let __nm_s = t_29.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_88: Tstd_Map_3e2222ea;
let mut t_89: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_90: Arc<String>;
let mut t_91: Tstd_Option_3ee93bd4;
let mut r_94: Tstd_Option_89987043;
let mut x_95: Tstd_Option_89987043;
let mut x_96: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_103: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_104: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_105: Tstd_Option_28373926;
let mut t_106: Tstd_Option_28373926;
let mut t_108: u64;
let mut t_109: u64;
let mut r_122: Tstrata_types_Result_c4d6287a;
v_88 = __f0.clone();
t_89 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_90 = k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k1d94d0d9();
t_91 = k_std_map_get_a108ffd7_u(t_89, v_88, t_90);
{ let __nm_s = t_91;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_94 = k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k74ec84e0();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_92: Tstrata_types_Json;
let mut t_93: Tstrata_types_Result_165047e6;
v_92 = __f0;
t_93 = k_strata_kernel_json_de_types_RoleId_69fd356f(v_92);
r_94 = Tstd_Option_89987043 { v: Arc::new(__nm_Tstd_Option_89987043::C1(t_93)) };
}
_ => {
__nm_trap();
}
}
}
x_95 = r_94;
x_96 = k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k839a4edd();
{ let __nm_s = x_95.clone();
match &*__nm_s.v {
__nm_Tstd_Option_89987043::C0 => {
r_103 = x_96;
}
__nm_Tstd_Option_89987043::C1(__f0) => {
let mut v_97: Tstrata_types_Result_165047e6;
let mut r_102: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_97 = __f0.clone();
{ let __nm_s = v_97;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_165047e6::C0(__f0) => {
r_102 = x_96;
}
__nm_Tstrata_types_Result_165047e6::C1(__f0) => {
let mut v_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: Tstd_Tuple2_c93ae201;
v_99 = __f0;
t_100 = k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k1d94d0d9();
t_101 = Tstd_Tuple2_c93ae201 { f_0: t_100, f_1: v_99 };
r_102 = { let mut __t = x_96; let __v = t_101; __nm_push("strata.kernel.json.de.types.HoldTarget", &mut __t, __v); __t };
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
t_105 = k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k60716ae1();
t_106 = t_105;
t_108 = 0u64;
t_109 = (x_104.len() as u64);
'l_L_110: loop {
__nm_tick("strata.kernel.json.de.types.HoldTarget");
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
let mut r_116: Tstrata_types_Result_165047e6;
let mut r_120: Tstrata_types_Result_c4d6287a;
{ let __nm_s = x_95;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_89987043::C0 => {
r_116 = k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_kbb7a86de();
}
__nm_Tstd_Option_89987043::C1(__f0) => {
let mut v_115: Tstrata_types_Result_165047e6;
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
__nm_Tstrata_types_Result_165047e6::C0(__f0) => {
let mut v_117: Tstrata_types_RoleId;
let mut t_118: Tstrata_types_HoldTarget;
v_117 = __f0;
t_118 = Tstrata_types_HoldTarget { v: Arc::new(__nm_Tstrata_types_HoldTarget::C1(v_117)) };
r_120 = Tstrata_types_Result_c4d6287a { v: Arc::new(__nm_Tstrata_types_Result_c4d6287a::C0(t_118)) };
}
__nm_Tstrata_types_Result_165047e6::C1(__f0) => {
let mut v_119: Arc<String>;
v_119 = __f0;
r_120 = Tstrata_types_Result_c4d6287a { v: Arc::new(__nm_Tstrata_types_Result_c4d6287a::C1(v_119)) };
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
r_122 = Tstrata_types_Result_c4d6287a { v: Arc::new(__nm_Tstrata_types_Result_c4d6287a::C1(v_121.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_123 = r_122;
}
_ => {
let mut t_79: Arc<String>;
t_79 = k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k3fe6e5ac();
r_123 = k_strata_kernel_json_de_invalid_16cf53c8_u(t_29.f_1, t_79);
}
}
}
r_176 = r_123;
return r_176;
}

pub fn k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_o6(mut t_29: Tstd_Tuple2_10f8778a) -> Tstrata_types_Result_c4d6287a {
let mut t_124: Arc<String>;
let mut t_125: u8;
let mut r_175: Tstrata_types_Result_c4d6287a;
let mut r_176: Tstrata_types_Result_c4d6287a;
t_124 = k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k90238d45();
t_125 = __nm_seq(&*{t_29.f_0.clone()}, &*{t_124});
if (t_125) != 0 {
let mut r_170: Tstrata_types_Result_c4d6287a;
{ let __nm_s = t_29.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_135: Tstd_Map_3e2222ea;
let mut t_136: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_137: Arc<String>;
let mut t_138: Tstd_Option_3ee93bd4;
let mut r_141: Tstd_Option_67bee7cd;
let mut x_142: Tstd_Option_67bee7cd;
let mut x_143: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_150: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_151: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_152: Tstd_Option_28373926;
let mut t_153: Tstd_Option_28373926;
let mut t_155: u64;
let mut t_156: u64;
let mut r_169: Tstrata_types_Result_c4d6287a;
v_135 = __f0.clone();
t_136 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_137 = k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_kad46f9ac();
t_138 = k_std_map_get_a108ffd7_u(t_136, v_135, t_137);
{ let __nm_s = t_138;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_141 = k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k7b568fb5();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_139: Tstrata_types_Json;
let mut t_140: Tstrata_types_Result_66e67c25;
v_139 = __f0;
t_140 = k_strata_kernel_json_de_types_SettingId_0c9bfdf0(v_139);
r_141 = Tstd_Option_67bee7cd { v: Arc::new(__nm_Tstd_Option_67bee7cd::C1(t_140)) };
}
_ => {
__nm_trap();
}
}
}
x_142 = r_141;
x_143 = k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k839a4edd();
{ let __nm_s = x_142.clone();
match &*__nm_s.v {
__nm_Tstd_Option_67bee7cd::C0 => {
r_150 = x_143;
}
__nm_Tstd_Option_67bee7cd::C1(__f0) => {
let mut v_144: Tstrata_types_Result_66e67c25;
let mut r_149: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_144 = __f0.clone();
{ let __nm_s = v_144;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_66e67c25::C0(__f0) => {
r_149 = x_143;
}
__nm_Tstrata_types_Result_66e67c25::C1(__f0) => {
let mut v_146: Arc<String>;
let mut t_147: Arc<String>;
let mut t_148: Tstd_Tuple2_c93ae201;
v_146 = __f0;
t_147 = k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_kad46f9ac();
t_148 = Tstd_Tuple2_c93ae201 { f_0: t_147, f_1: v_146 };
r_149 = { let mut __t = x_143; let __v = t_148; __nm_push("strata.kernel.json.de.types.HoldTarget", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_150 = r_149;
}
_ => {
__nm_trap();
}
}
}
x_151 = r_150;
t_152 = k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k60716ae1();
t_153 = t_152;
t_155 = 0u64;
t_156 = (x_151.len() as u64);
'l_L_157: loop {
__nm_tick("strata.kernel.json.de.types.HoldTarget");
let mut t_154: Tstd_Tuple2_c93ae201;
let mut r_161: Tstd_Option_28373926;
if ((((t_155) >= (t_156)) as u8)) != 0 {
break 'l_L_157;
} else {
}
t_154 = x_151[__nm_ix(t_155)].clone();
{ let __nm_s = t_153.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_161 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_154)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_158: Tstd_Tuple2_c93ae201;
let mut t_159: u8;
let mut r_160: Tstd_Option_28373926;
v_158 = __f0.clone();
t_159 = __nm_slt(&*{t_154.f_0.clone()}, &*{v_158.f_0});
if (t_159) != 0 {
r_160 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_154)) };
} else {
r_160 = t_153;
}
r_161 = r_160;
}
_ => {
__nm_trap();
}
}
}
t_153 = r_161;
t_155 = (t_155).wrapping_add(1u64);
}
{ let __nm_s = t_153;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_163: Tstrata_types_Result_66e67c25;
let mut r_167: Tstrata_types_Result_c4d6287a;
{ let __nm_s = x_142;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_67bee7cd::C0 => {
r_163 = k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_kf3583e00();
}
__nm_Tstd_Option_67bee7cd::C1(__f0) => {
let mut v_162: Tstrata_types_Result_66e67c25;
v_162 = __f0;
r_163 = v_162;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_163;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_66e67c25::C0(__f0) => {
let mut v_164: Tstrata_types_SettingId;
let mut t_165: Tstrata_types_HoldTarget;
v_164 = __f0;
t_165 = Tstrata_types_HoldTarget { v: Arc::new(__nm_Tstrata_types_HoldTarget::C2(v_164)) };
r_167 = Tstrata_types_Result_c4d6287a { v: Arc::new(__nm_Tstrata_types_Result_c4d6287a::C0(t_165)) };
}
__nm_Tstrata_types_Result_66e67c25::C1(__f0) => {
let mut v_166: Arc<String>;
v_166 = __f0;
r_167 = Tstrata_types_Result_c4d6287a { v: Arc::new(__nm_Tstrata_types_Result_c4d6287a::C1(v_166)) };
}
_ => {
__nm_trap();
}
}
}
r_169 = r_167;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_168: Tstd_Tuple2_c93ae201;
v_168 = __f0;
r_169 = Tstrata_types_Result_c4d6287a { v: Arc::new(__nm_Tstrata_types_Result_c4d6287a::C1(v_168.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_170 = r_169;
}
_ => {
let mut t_126: Arc<String>;
t_126 = k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k3fe6e5ac();
r_170 = k_strata_kernel_json_de_invalid_16cf53c8_u(t_29.f_1, t_126);
}
}
}
r_175 = r_170;
} else {
let mut t_171: Arc<String>;
let mut t_172: Arc<String>;
let mut t_173: Arc<String>;
let mut t_174: Arc<String>;
t_171 = k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k80d989d1();
t_172 = __nm_cat(t_171, &*{t_29.f_0});
t_173 = k_strata_kernel_json_de_types_HoldTarget_0d6d0f8c_k270b8362();
t_174 = __nm_cat(t_172, &*{t_173});
r_175 = Tstrata_types_Result_c4d6287a { v: Arc::new(__nm_Tstrata_types_Result_c4d6287a::C1(t_174)) };
}
r_176 = r_175;
return r_176;
}

pub fn k_strata_kernel_json_de_types_LedgerAmount_f7889eb9(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_d2a36271 {
let mut t_0: Tstrata_types_Result_4dad7280;
let mut r_4: Tstrata_types_Result_d2a36271;
t_0 = k_strata_kernel_json_de_i64_43d11b9f(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_4dad7280::C0(__f0) => {
let mut v_1: i64;
let mut t_2: Tstrata_types_LedgerAmount;
v_1 = __f0;
t_2 = Tstrata_types_LedgerAmount { f_0: v_1 };
r_4 = Tstrata_types_Result_d2a36271 { v: Arc::new(__nm_Tstrata_types_Result_d2a36271::C0(t_2)) };
}
__nm_Tstrata_types_Result_4dad7280::C1(__f0) => {
let mut v_3: Arc<String>;
v_3 = __f0;
r_4 = Tstrata_types_Result_d2a36271 { v: Arc::new(__nm_Tstrata_types_Result_d2a36271::C1(v_3)) };
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_148ccb94 {
let mut r_93: Tstrata_types_Result_148ccb94;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_93 = k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_38: Tstd_Map_3e2222ea;
v_38 = __f0.clone();
r_93 = k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_o1(v_38);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k3049fc48();
r_93 = k_strata_kernel_json_de_invalid_9516ac5f_u(a0, t_0);
}
}
}
return r_93;
}

fn k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k23312497__nm_init() -> Arc<String> {
return Arc::new(String::from("period"));
}

pub fn k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k23312497() -> Arc<String> { __nm_konst(16398493818156416135u64, "k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k23312497", k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k23312497__nm_init) }

fn k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k27640318__nm_init() -> Tstrata_types_Result_248e2173 {
return Tstrata_types_Result_248e2173 { v: Arc::new(__nm_Tstrata_types_Result_248e2173::C1(Arc::new(String::from("invalid length 1, expected struct LedgerExpiry with 2 elements")))) };
}

pub fn k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k27640318() -> Tstrata_types_Result_248e2173 { __nm_konst(8609573260073456640u64, "k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k27640318", k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k27640318__nm_init) }

fn k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k3049fc48__nm_init() -> Arc<String> {
return Arc::new(String::from("struct LedgerExpiry"));
}

pub fn k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k3049fc48() -> Arc<String> { __nm_konst(9511574730895358261u64, "k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k3049fc48", k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k3049fc48__nm_init) }

fn k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k3b4af450__nm_init() -> Arc<String> {
return Arc::new(String::from("periods"));
}

pub fn k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k3b4af450() -> Arc<String> { __nm_konst(10579662951567744406u64, "k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k3b4af450", k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k3b4af450__nm_init) }

fn k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k49424850__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k49424850() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(2745914250202384994u64, "k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k49424850", k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k49424850__nm_init) }

fn k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k65731e20__nm_init() -> Tstrata_types_Result_248e2173 {
return Tstrata_types_Result_248e2173 { v: Arc::new(__nm_Tstrata_types_Result_248e2173::C1(Arc::new(String::from("missing field `periods`")))) };
}

pub fn k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k65731e20() -> Tstrata_types_Result_248e2173 { __nm_konst(11234684070935187143u64, "k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k65731e20", k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k65731e20__nm_init) }

fn k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k78aa73ae__nm_init() -> Tstd_Option_9b2c1158 {
return Tstd_Option_9b2c1158 { v: Arc::new(__nm_Tstd_Option_9b2c1158::C0) };
}

pub fn k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k78aa73ae() -> Tstd_Option_9b2c1158 { __nm_konst(9825684963578968656u64, "k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k78aa73ae", k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k78aa73ae__nm_init) }

fn k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k8fe7a4d7__nm_init() -> Tstrata_types_Result_139d2b3c {
return Tstrata_types_Result_139d2b3c { v: Arc::new(__nm_Tstrata_types_Result_139d2b3c::C1(Arc::new(String::from("invalid length 0, expected struct LedgerExpiry with 2 elements")))) };
}

pub fn k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k8fe7a4d7() -> Tstrata_types_Result_139d2b3c { __nm_konst(16806172122525686309u64, "k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k8fe7a4d7", k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k8fe7a4d7__nm_init) }

fn k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k9fd071ad__nm_init() -> Tstrata_types_Result_139d2b3c {
return Tstrata_types_Result_139d2b3c { v: Arc::new(__nm_Tstrata_types_Result_139d2b3c::C1(Arc::new(String::from("missing field `period`")))) };
}

pub fn k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k9fd071ad() -> Tstrata_types_Result_139d2b3c { __nm_konst(7097814838768759147u64, "k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k9fd071ad", k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k9fd071ad__nm_init) }

fn k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_ka92fc6ad__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_ka92fc6ad() -> Arc<String> { __nm_konst(4411099524484501954u64, "k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_ka92fc6ad", k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_ka92fc6ad__nm_init) }

fn k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_kba1f8e38__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_kba1f8e38() -> Arc<String> { __nm_konst(9481661725078985758u64, "k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_kba1f8e38", k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_kba1f8e38__nm_init) }

fn k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_kd5363dd1__nm_init() -> Tstd_Option_e6fd03ca {
return Tstd_Option_e6fd03ca { v: Arc::new(__nm_Tstd_Option_e6fd03ca::C0) };
}

pub fn k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_kd5363dd1() -> Tstd_Option_e6fd03ca { __nm_konst(6630392747422349831u64, "k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_kd5363dd1", k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_kd5363dd1__nm_init) }

fn k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_kf211c15a__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_kf211c15a() -> Tstd_Option_28373926 { __nm_konst(9242060624142502543u64, "k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_kf211c15a", k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_kf211c15a__nm_init) }

pub fn k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_148ccb94 {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_139d2b3c;
let mut x_15: Tstrata_types_Result_139d2b3c;
let mut r_37: Tstrata_types_Result_148ccb94;
let mut r_93: Tstrata_types_Result_148ccb94;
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
__nm_fail("strata.kernel.json.de.types.LedgerExpiry", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e(t_13);
} else {
r_14 = k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k8fe7a4d7();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_139d2b3c::C0(__f0) => {
let mut v_16: Tstrata_types_LedgerPeriod;
let mut t_17: Big;
let mut t_18: u8;
let mut r_22: Tstrata_types_Result_248e2173;
let mut x_23: Tstrata_types_Result_248e2173;
let mut r_35: Tstrata_types_Result_148ccb94;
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
__nm_fail("strata.kernel.json.de.types.LedgerExpiry", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_21 = {v_7}[__nm_ix(((__nm_btos(t_19)) as u64))].clone();
r_22 = k_strata_kernel_json_de_u32_8630af84(t_21);
} else {
r_22 = k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k27640318();
}
x_23 = r_22;
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_248e2173::C0(__f0) => {
let mut v_24: u32;
let mut t_25: Big;
let mut t_26: u8;
let mut r_33: Tstrata_types_Result_148ccb94;
v_24 = __f0;
t_25 = Big::S(2i64);
t_26 = __nm_blt(t_25, x_8.clone());
if (t_26) != 0 {
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
t_27 = k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_ka92fc6ad();
t_28 = __nm_bdec(x_8);
t_29 = __nm_cat(t_27, &*{t_28});
t_30 = k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_kba1f8e38();
t_31 = __nm_cat(t_29, &*{t_30});
r_33 = Tstrata_types_Result_148ccb94 { v: Arc::new(__nm_Tstrata_types_Result_148ccb94::C1(t_31)) };
} else {
let mut t_32: Tstrata_types_LedgerExpiry;
t_32 = Tstrata_types_LedgerExpiry { f_0: v_16, f_1: v_24 };
r_33 = Tstrata_types_Result_148ccb94 { v: Arc::new(__nm_Tstrata_types_Result_148ccb94::C0(t_32)) };
}
r_35 = r_33;
}
__nm_Tstrata_types_Result_248e2173::C1(__f0) => {
let mut v_34: Arc<String>;
v_34 = __f0;
r_35 = Tstrata_types_Result_148ccb94 { v: Arc::new(__nm_Tstrata_types_Result_148ccb94::C1(v_34)) };
}
_ => {
__nm_trap();
}
}
}
r_37 = r_35;
}
__nm_Tstrata_types_Result_139d2b3c::C1(__f0) => {
let mut v_36: Arc<String>;
v_36 = __f0;
r_37 = Tstrata_types_Result_148ccb94 { v: Arc::new(__nm_Tstrata_types_Result_148ccb94::C1(v_36)) };
}
_ => {
__nm_trap();
}
}
}
r_93 = r_37;
return r_93;
}

pub fn k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_o1(mut v_38: Tstd_Map_3e2222ea) -> Tstrata_types_Result_148ccb94 {
let mut t_39: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_40: Arc<String>;
let mut t_41: Tstd_Option_3ee93bd4;
let mut r_44: Tstd_Option_e6fd03ca;
let mut x_45: Tstd_Option_e6fd03ca;
let mut t_46: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_47: Arc<String>;
let mut t_48: Tstd_Option_3ee93bd4;
let mut r_51: Tstd_Option_9b2c1158;
let mut x_52: Tstd_Option_9b2c1158;
let mut x_53: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_60: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_61: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_68: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_69: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_70: Tstd_Option_28373926;
let mut t_71: Tstd_Option_28373926;
let mut t_73: u64;
let mut t_74: u64;
let mut r_92: Tstrata_types_Result_148ccb94;
let mut r_93: Tstrata_types_Result_148ccb94;
t_39 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_40 = k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k23312497();
t_41 = k_std_map_get_a108ffd7_u(t_39, v_38.clone(), t_40);
{ let __nm_s = t_41;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_44 = k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_kd5363dd1();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_42: Tstrata_types_Json;
let mut t_43: Tstrata_types_Result_139d2b3c;
v_42 = __f0;
t_43 = k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e(v_42);
r_44 = Tstd_Option_e6fd03ca { v: Arc::new(__nm_Tstd_Option_e6fd03ca::C1(t_43)) };
}
_ => {
__nm_trap();
}
}
}
x_45 = r_44;
t_46 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_47 = k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k3b4af450();
t_48 = k_std_map_get_a108ffd7_u(t_46, v_38, t_47);
{ let __nm_s = t_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_51 = k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k78aa73ae();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_49: Tstrata_types_Json;
let mut t_50: Tstrata_types_Result_248e2173;
v_49 = __f0;
t_50 = k_strata_kernel_json_de_u32_8630af84(v_49);
r_51 = Tstd_Option_9b2c1158 { v: Arc::new(__nm_Tstd_Option_9b2c1158::C1(t_50)) };
}
_ => {
__nm_trap();
}
}
}
x_52 = r_51;
x_53 = k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k49424850();
{ let __nm_s = x_45.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e6fd03ca::C0 => {
r_60 = x_53;
}
__nm_Tstd_Option_e6fd03ca::C1(__f0) => {
let mut v_54: Tstrata_types_Result_139d2b3c;
let mut r_59: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_54 = __f0.clone();
{ let __nm_s = v_54;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_139d2b3c::C0(__f0) => {
r_59 = x_53;
}
__nm_Tstrata_types_Result_139d2b3c::C1(__f0) => {
let mut v_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Tstd_Tuple2_c93ae201;
v_56 = __f0;
t_57 = k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k23312497();
t_58 = Tstd_Tuple2_c93ae201 { f_0: t_57, f_1: v_56 };
r_59 = { let mut __t = x_53; let __v = t_58; __nm_push("strata.kernel.json.de.types.LedgerExpiry", &mut __t, __v); __t };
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
__nm_Tstd_Option_9b2c1158::C0 => {
r_68 = x_61;
}
__nm_Tstd_Option_9b2c1158::C1(__f0) => {
let mut v_62: Tstrata_types_Result_248e2173;
let mut r_67: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_62 = __f0.clone();
{ let __nm_s = v_62;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_248e2173::C0(__f0) => {
r_67 = x_61;
}
__nm_Tstrata_types_Result_248e2173::C1(__f0) => {
let mut v_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Tstd_Tuple2_c93ae201;
v_64 = __f0;
t_65 = k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k3b4af450();
t_66 = Tstd_Tuple2_c93ae201 { f_0: t_65, f_1: v_64 };
r_67 = { let mut __t = x_61; let __v = t_66; __nm_push("strata.kernel.json.de.types.LedgerExpiry", &mut __t, __v); __t };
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
t_70 = k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_kf211c15a();
t_71 = t_70;
t_73 = 0u64;
t_74 = (x_69.len() as u64);
'l_L_75: loop {
__nm_tick("strata.kernel.json.de.types.LedgerExpiry");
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
let mut r_81: Tstrata_types_Result_139d2b3c;
let mut r_90: Tstrata_types_Result_148ccb94;
{ let __nm_s = x_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e6fd03ca::C0 => {
r_81 = k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k9fd071ad();
}
__nm_Tstd_Option_e6fd03ca::C1(__f0) => {
let mut v_80: Tstrata_types_Result_139d2b3c;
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
__nm_Tstrata_types_Result_139d2b3c::C0(__f0) => {
let mut v_82: Tstrata_types_LedgerPeriod;
let mut r_84: Tstrata_types_Result_248e2173;
let mut r_88: Tstrata_types_Result_148ccb94;
v_82 = __f0;
{ let __nm_s = x_52;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9b2c1158::C0 => {
r_84 = k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e_k65731e20();
}
__nm_Tstd_Option_9b2c1158::C1(__f0) => {
let mut v_83: Tstrata_types_Result_248e2173;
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
__nm_Tstrata_types_Result_248e2173::C0(__f0) => {
let mut v_85: u32;
let mut t_86: Tstrata_types_LedgerExpiry;
v_85 = __f0;
t_86 = Tstrata_types_LedgerExpiry { f_0: v_82, f_1: v_85 };
r_88 = Tstrata_types_Result_148ccb94 { v: Arc::new(__nm_Tstrata_types_Result_148ccb94::C0(t_86)) };
}
__nm_Tstrata_types_Result_248e2173::C1(__f0) => {
let mut v_87: Arc<String>;
v_87 = __f0;
r_88 = Tstrata_types_Result_148ccb94 { v: Arc::new(__nm_Tstrata_types_Result_148ccb94::C1(v_87)) };
}
_ => {
__nm_trap();
}
}
}
r_90 = r_88;
}
__nm_Tstrata_types_Result_139d2b3c::C1(__f0) => {
let mut v_89: Arc<String>;
v_89 = __f0;
r_90 = Tstrata_types_Result_148ccb94 { v: Arc::new(__nm_Tstrata_types_Result_148ccb94::C1(v_89)) };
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
r_92 = Tstrata_types_Result_148ccb94 { v: Arc::new(__nm_Tstrata_types_Result_148ccb94::C1(v_91.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_93 = r_92;
return r_93;
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_a53cdeae {
let mut r_287: Tstrata_types_Result_a53cdeae;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_287 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_105: Tstd_Map_3e2222ea;
v_105 = __f0.clone();
r_287 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_o3(v_105);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k1d8921fb();
r_287 = k_strata_kernel_json_de_invalid_f4697470_u(a0, t_0);
}
}
}
return r_287;
}

fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k04970850__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k04970850() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(1102128808181066555u64, "k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k04970850", k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k04970850__nm_init) }

fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k1d8921fb__nm_init() -> Arc<String> {
return Arc::new(String::from("struct LedgerLimit"));
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k1d8921fb() -> Arc<String> { __nm_konst(6087604953847388087u64, "k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k1d8921fb", k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k1d8921fb__nm_init) }

fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k206c9305__nm_init() -> Tstrata_types_Result_bf69f343 {
let mut t_0: Tstd_Option_3e83249f;
t_0 = Tstd_Option_3e83249f { v: Arc::new(__nm_Tstd_Option_3e83249f::C0) };
return Tstrata_types_Result_bf69f343 { v: Arc::new(__nm_Tstrata_types_Result_bf69f343::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k206c9305() -> Tstrata_types_Result_bf69f343 { __nm_konst(9332501589661871379u64, "k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k206c9305", k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k206c9305__nm_init) }

fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k2478dcc7__nm_init() -> Tstrata_types_Result_379ec266 {
let mut t_0: Tstd_Option_04403683;
t_0 = Tstd_Option_04403683 { v: Arc::new(__nm_Tstd_Option_04403683::C0) };
return Tstrata_types_Result_379ec266 { v: Arc::new(__nm_Tstrata_types_Result_379ec266::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k2478dcc7() -> Tstrata_types_Result_379ec266 { __nm_konst(4815782812250606184u64, "k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k2478dcc7", k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k2478dcc7__nm_init) }

fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k3d3c32cc__nm_init() -> Tstd_Option_4f463e53 {
return Tstd_Option_4f463e53 { v: Arc::new(__nm_Tstd_Option_4f463e53::C0) };
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k3d3c32cc() -> Tstd_Option_4f463e53 { __nm_konst(16711666243519237577u64, "k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k3d3c32cc", k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k3d3c32cc__nm_init) }

fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k3f2e672a__nm_init() -> Tstd_Option_91fbf40b {
return Tstd_Option_91fbf40b { v: Arc::new(__nm_Tstd_Option_91fbf40b::C0) };
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k3f2e672a() -> Tstd_Option_91fbf40b { __nm_konst(12311862325637481270u64, "k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k3f2e672a", k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k3f2e672a__nm_init) }

fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k444d55b3__nm_init() -> Arc<String> {
return Arc::new(String::from("period_cap"));
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k444d55b3() -> Arc<String> { __nm_konst(11516824242693803223u64, "k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k444d55b3", k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k444d55b3__nm_init) }

fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k44c51761__nm_init() -> Tstrata_types_Result_142d2a70 {
return Tstrata_types_Result_142d2a70 { v: Arc::new(__nm_Tstrata_types_Result_142d2a70::C1(Arc::new(String::from("invalid length 0, expected struct LedgerLimit with 8 elements")))) };
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k44c51761() -> Tstrata_types_Result_142d2a70 { __nm_konst(18384541582523403672u64, "k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k44c51761", k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k44c51761__nm_init) }

fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k46235cce__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k46235cce() -> Arc<String> { __nm_konst(17044653753111525358u64, "k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k46235cce", k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k46235cce__nm_init) }

fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k507b037e__nm_init() -> Tstd_Option_96829bf7 {
return Tstd_Option_96829bf7 { v: Arc::new(__nm_Tstd_Option_96829bf7::C0) };
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k507b037e() -> Tstd_Option_96829bf7 { __nm_konst(9190546496614782280u64, "k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k507b037e", k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k507b037e__nm_init) }

fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k7abb0d8f__nm_init() -> Arc<String> {
return Arc::new(String::from("cap"));
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k7abb0d8f() -> Arc<String> { __nm_konst(2083736964982958888u64, "k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k7abb0d8f", k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k7abb0d8f__nm_init) }

fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k7f887908__nm_init() -> Arc<String> {
return Arc::new(String::from("floor"));
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k7f887908() -> Arc<String> { __nm_konst(10332131089986216698u64, "k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k7f887908", k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k7f887908__nm_init) }

fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k946e888c__nm_init() -> Arc<String> {
return Arc::new(String::from("period"));
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k946e888c() -> Arc<String> { __nm_konst(7395781216365673125u64, "k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k946e888c", k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k946e888c__nm_init) }

fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k98f95857__nm_init() -> Arc<String> {
return Arc::new(String::from("owner"));
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k98f95857() -> Arc<String> { __nm_konst(1726283110305402523u64, "k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k98f95857", k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k98f95857__nm_init) }

fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k9dc4b2e5__nm_init() -> Tstd_Option_39ee0d31 {
return Tstd_Option_39ee0d31 { v: Arc::new(__nm_Tstd_Option_39ee0d31::C0) };
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k9dc4b2e5() -> Tstd_Option_39ee0d31 { __nm_konst(12448350069548209591u64, "k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k9dc4b2e5", k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k9dc4b2e5__nm_init) }

fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_ka733c2d7__nm_init() -> Tstrata_types_Result_4afd8274 {
let mut t_0: Tstd_Option_fa0a2375;
t_0 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C0) };
return Tstrata_types_Result_4afd8274 { v: Arc::new(__nm_Tstrata_types_Result_4afd8274::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_ka733c2d7() -> Tstrata_types_Result_4afd8274 { __nm_konst(11432819648714392804u64, "k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_ka733c2d7", k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_ka733c2d7__nm_init) }

fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kaa486da5__nm_init() -> Tstrata_types_Result_d77d3eb2 {
let mut t_0: Tstd_Option_19a690c6;
t_0 = Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C0) };
return Tstrata_types_Result_d77d3eb2 { v: Arc::new(__nm_Tstrata_types_Result_d77d3eb2::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kaa486da5() -> Tstrata_types_Result_d77d3eb2 { __nm_konst(1956832658522894602u64, "k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kaa486da5", k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kaa486da5__nm_init) }

fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kad0d91bc__nm_init() -> Arc<String> {
return Arc::new(String::from("additions_only"));
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kad0d91bc() -> Arc<String> { __nm_konst(14701164533755546310u64, "k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kad0d91bc", k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kad0d91bc__nm_init) }

fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kb56a0c0c__nm_init() -> Tstd_Option_beb930e1 {
return Tstd_Option_beb930e1 { v: Arc::new(__nm_Tstd_Option_beb930e1::C0) };
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kb56a0c0c() -> Tstd_Option_beb930e1 { __nm_konst(15539161196499886438u64, "k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kb56a0c0c", k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kb56a0c0c__nm_init) }

fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kbee68a87__nm_init() -> Tstrata_types_Result_ea449559 {
let mut t_0: Tstd_Option_eb5e3c8e;
t_0 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C0) };
return Tstrata_types_Result_ea449559 { v: Arc::new(__nm_Tstrata_types_Result_ea449559::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kbee68a87() -> Tstrata_types_Result_ea449559 { __nm_konst(14280935439759523775u64, "k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kbee68a87", k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kbee68a87__nm_init) }

fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kc0ba50b5__nm_init() -> Arc<String> {
return Arc::new(String::from("scope"));
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kc0ba50b5() -> Arc<String> { __nm_konst(15628493786996162093u64, "k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kc0ba50b5", k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kc0ba50b5__nm_init) }

fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kcd0be4e1__nm_init() -> Tstd_Option_0dd7de6c {
return Tstd_Option_0dd7de6c { v: Arc::new(__nm_Tstd_Option_0dd7de6c::C0) };
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kcd0be4e1() -> Tstd_Option_0dd7de6c { __nm_konst(16202050531356055817u64, "k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kcd0be4e1", k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kcd0be4e1__nm_init) }

fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kdefbad29__nm_init() -> Tstrata_types_Result_142d2a70 {
return Tstrata_types_Result_142d2a70 { v: Arc::new(__nm_Tstrata_types_Result_142d2a70::C1(Arc::new(String::from("missing field `unit`")))) };
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kdefbad29() -> Tstrata_types_Result_142d2a70 { __nm_konst(13197511017500207685u64, "k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kdefbad29", k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kdefbad29__nm_init) }

fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_ke8e8c566__nm_init() -> Tstrata_types_Result_73a285da {
let mut t_0: Tstd_Option_dc91a3d8;
t_0 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
return Tstrata_types_Result_73a285da { v: Arc::new(__nm_Tstrata_types_Result_73a285da::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_ke8e8c566() -> Tstrata_types_Result_73a285da { __nm_konst(11287006522456784609u64, "k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_ke8e8c566", k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_ke8e8c566__nm_init) }

fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kebec84db__nm_init() -> Arc<String> {
return Arc::new(String::from("unit"));
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kebec84db() -> Arc<String> { __nm_konst(1981028793301902074u64, "k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kebec84db", k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kebec84db__nm_init) }

fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kf2f890f3__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kf2f890f3() -> Tstd_Option_28373926 { __nm_konst(14426518334174176973u64, "k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kf2f890f3", k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kf2f890f3__nm_init) }

fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kf723b69c__nm_init() -> Tstd_Option_08822b34 {
return Tstd_Option_08822b34 { v: Arc::new(__nm_Tstd_Option_08822b34::C0) };
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kf723b69c() -> Tstd_Option_08822b34 { __nm_konst(9147669537129086971u64, "k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kf723b69c", k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kf723b69c__nm_init) }

fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kfd6fe728__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kfd6fe728() -> Arc<String> { __nm_konst(11439676526018512595u64, "k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kfd6fe728", k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kfd6fe728__nm_init) }

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_a53cdeae {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_142d2a70;
let mut x_15: Tstrata_types_Result_142d2a70;
let mut r_104: Tstrata_types_Result_a53cdeae;
let mut r_287: Tstrata_types_Result_a53cdeae;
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
__nm_fail("strata.kernel.json.de.types.LedgerLimit", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_types_LedgerUnit_ed5ae112(t_13);
} else {
r_14 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k44c51761();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_142d2a70::C0(__f0) => {
let mut v_16: Tstrata_types_LedgerUnit;
v_16 = __f0;
r_104 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_o1(x_8, v_7, v_16);
}
__nm_Tstrata_types_Result_142d2a70::C1(__f0) => {
let mut v_103: Arc<String>;
v_103 = __f0;
r_104 = Tstrata_types_Result_a53cdeae { v: Arc::new(__nm_Tstrata_types_Result_a53cdeae::C1(v_103)) };
}
_ => {
__nm_trap();
}
}
}
r_287 = r_104;
return r_287;
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_o1(mut x_8: Big, mut v_7: Arc<Vec<Tstrata_types_Json>>, mut v_16: Tstrata_types_LedgerUnit) -> Tstrata_types_Result_a53cdeae {
let mut t_17: Big;
let mut t_18: u8;
let mut r_23: Tstrata_types_Result_4afd8274;
let mut x_24: Tstrata_types_Result_4afd8274;
let mut r_102: Tstrata_types_Result_a53cdeae;
let mut r_104: Tstrata_types_Result_a53cdeae;
t_17 = Big::S(1i64);
t_18 = __nm_blt(t_17, x_8.clone());
if (t_18) != 0 {
let mut t_19: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_8ada76f7>;
let mut t_20: Big;
let mut t_21: Big;
let mut t_22: Tstrata_types_Json;
t_19 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_8ada76f7 { k_strata_kernel_json_de_types_LedgerOwner_a69a45a1(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_8ada76f7>) };
t_20 = Big::S(1i64);
t_21 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_20.clone(), Big::S(0i64))) | (__nm_ble(t_21, t_20.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.LedgerLimit", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_22 = v_7[__nm_ix(((__nm_btos(t_20)) as u64))].clone();
r_23 = k_strata_kernel_json_de_option_f7fd77f1_u(t_19, t_22);
} else {
r_23 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_ka733c2d7();
}
x_24 = r_23;
{ let __nm_s = x_24;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_4afd8274::C0(__f0) => {
let mut v_25: Tstd_Option_fa0a2375;
v_25 = __f0;
r_102 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_o2(x_8, v_7, v_16, v_25);
}
__nm_Tstrata_types_Result_4afd8274::C1(__f0) => {
let mut v_101: Arc<String>;
v_101 = __f0;
r_102 = Tstrata_types_Result_a53cdeae { v: Arc::new(__nm_Tstrata_types_Result_a53cdeae::C1(v_101)) };
}
_ => {
__nm_trap();
}
}
}
r_104 = r_102;
return r_104;
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_o10(mut v_156: Tstrata_types_Json) -> Tstd_Option_91fbf40b {
let mut t_157: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_945d017b>;
let mut t_158: Tstrata_types_Result_d77d3eb2;
let mut r_159: Tstd_Option_91fbf40b;
t_157 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_945d017b { k_strata_kernel_json_de_types_LedgerScope_66a39747(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_945d017b>) };
t_158 = k_strata_kernel_json_de_option_07355340_u(t_157, v_156);
r_159 = Tstd_Option_91fbf40b { v: Arc::new(__nm_Tstd_Option_91fbf40b::C1(t_158)) };
return r_159;
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_o11(mut v_164: Tstrata_types_Json) -> Tstd_Option_08822b34 {
let mut t_165: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f41683d1>;
let mut t_166: Tstrata_types_Result_ea449559;
let mut r_167: Tstd_Option_08822b34;
t_165 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_f41683d1 { k_strata_kernel_json_de_bool_96e37f39(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f41683d1>) };
t_166 = k_strata_kernel_json_de_option_7fa39452_u(t_165, v_164);
r_167 = Tstd_Option_08822b34 { v: Arc::new(__nm_Tstd_Option_08822b34::C1(t_166)) };
return r_167;
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_o12(mut v_170: Tstrata_types_Result_142d2a70, mut x_169: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_175: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_176: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_170;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_142d2a70::C0(__f0) => {
r_175 = x_169;
}
__nm_Tstrata_types_Result_142d2a70::C1(__f0) => {
let mut v_172: Arc<String>;
let mut t_173: Arc<String>;
let mut t_174: Tstd_Tuple2_c93ae201;
v_172 = __f0;
t_173 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kebec84db();
t_174 = Tstd_Tuple2_c93ae201 { f_0: t_173, f_1: v_172 };
r_175 = { let mut __t = x_169; let __v = t_174; __nm_push("strata.kernel.json.de.types.LedgerLimit", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_176 = r_175;
return r_176;
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_o13(mut v_178: Tstrata_types_Result_4afd8274, mut x_177: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_183: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_184: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_178;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_4afd8274::C0(__f0) => {
r_183 = x_177;
}
__nm_Tstrata_types_Result_4afd8274::C1(__f0) => {
let mut v_180: Arc<String>;
let mut t_181: Arc<String>;
let mut t_182: Tstd_Tuple2_c93ae201;
v_180 = __f0;
t_181 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k98f95857();
t_182 = Tstd_Tuple2_c93ae201 { f_0: t_181, f_1: v_180 };
r_183 = { let mut __t = x_177; let __v = t_182; __nm_push("strata.kernel.json.de.types.LedgerLimit", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_184 = r_183;
return r_184;
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_o14(mut v_186: Tstrata_types_Result_379ec266, mut x_185: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_191: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_192: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_186;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_379ec266::C0(__f0) => {
r_191 = x_185;
}
__nm_Tstrata_types_Result_379ec266::C1(__f0) => {
let mut v_188: Arc<String>;
let mut t_189: Arc<String>;
let mut t_190: Tstd_Tuple2_c93ae201;
v_188 = __f0;
t_189 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k7f887908();
t_190 = Tstd_Tuple2_c93ae201 { f_0: t_189, f_1: v_188 };
r_191 = { let mut __t = x_185; let __v = t_190; __nm_push("strata.kernel.json.de.types.LedgerLimit", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_192 = r_191;
return r_192;
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_o15(mut v_194: Tstrata_types_Result_379ec266, mut x_193: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_199: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_200: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_194;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_379ec266::C0(__f0) => {
r_199 = x_193;
}
__nm_Tstrata_types_Result_379ec266::C1(__f0) => {
let mut v_196: Arc<String>;
let mut t_197: Arc<String>;
let mut t_198: Tstd_Tuple2_c93ae201;
v_196 = __f0;
t_197 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k7abb0d8f();
t_198 = Tstd_Tuple2_c93ae201 { f_0: t_197, f_1: v_196 };
r_199 = { let mut __t = x_193; let __v = t_198; __nm_push("strata.kernel.json.de.types.LedgerLimit", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_200 = r_199;
return r_200;
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_o16(mut v_202: Tstrata_types_Result_73a285da, mut x_201: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_207: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_208: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_202;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_73a285da::C0(__f0) => {
r_207 = x_201;
}
__nm_Tstrata_types_Result_73a285da::C1(__f0) => {
let mut v_204: Arc<String>;
let mut t_205: Arc<String>;
let mut t_206: Tstd_Tuple2_c93ae201;
v_204 = __f0;
t_205 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k444d55b3();
t_206 = Tstd_Tuple2_c93ae201 { f_0: t_205, f_1: v_204 };
r_207 = { let mut __t = x_201; let __v = t_206; __nm_push("strata.kernel.json.de.types.LedgerLimit", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_208 = r_207;
return r_208;
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_o17(mut v_210: Tstrata_types_Result_bf69f343, mut x_209: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_215: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_216: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_210;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf69f343::C0(__f0) => {
r_215 = x_209;
}
__nm_Tstrata_types_Result_bf69f343::C1(__f0) => {
let mut v_212: Arc<String>;
let mut t_213: Arc<String>;
let mut t_214: Tstd_Tuple2_c93ae201;
v_212 = __f0;
t_213 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k946e888c();
t_214 = Tstd_Tuple2_c93ae201 { f_0: t_213, f_1: v_212 };
r_215 = { let mut __t = x_209; let __v = t_214; __nm_push("strata.kernel.json.de.types.LedgerLimit", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_216 = r_215;
return r_216;
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_o18(mut v_218: Tstrata_types_Result_d77d3eb2, mut x_217: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_223: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_224: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_218;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d77d3eb2::C0(__f0) => {
r_223 = x_217;
}
__nm_Tstrata_types_Result_d77d3eb2::C1(__f0) => {
let mut v_220: Arc<String>;
let mut t_221: Arc<String>;
let mut t_222: Tstd_Tuple2_c93ae201;
v_220 = __f0;
t_221 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kc0ba50b5();
t_222 = Tstd_Tuple2_c93ae201 { f_0: t_221, f_1: v_220 };
r_223 = { let mut __t = x_217; let __v = t_222; __nm_push("strata.kernel.json.de.types.LedgerLimit", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_224 = r_223;
return r_224;
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_o19(mut v_226: Tstrata_types_Result_ea449559, mut x_225: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_231: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_232: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_226;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ea449559::C0(__f0) => {
r_231 = x_225;
}
__nm_Tstrata_types_Result_ea449559::C1(__f0) => {
let mut v_228: Arc<String>;
let mut t_229: Arc<String>;
let mut t_230: Tstd_Tuple2_c93ae201;
v_228 = __f0;
t_229 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kad0d91bc();
t_230 = Tstd_Tuple2_c93ae201 { f_0: t_229, f_1: v_228 };
r_231 = { let mut __t = x_225; let __v = t_230; __nm_push("strata.kernel.json.de.types.LedgerLimit", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_232 = r_231;
return r_232;
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_o2(mut x_8: Big, mut v_7: Arc<Vec<Tstrata_types_Json>>, mut v_16: Tstrata_types_LedgerUnit, mut v_25: Tstd_Option_fa0a2375) -> Tstrata_types_Result_a53cdeae {
let mut t_26: Big;
let mut t_27: u8;
let mut r_32: Tstrata_types_Result_379ec266;
let mut x_33: Tstrata_types_Result_379ec266;
let mut r_100: Tstrata_types_Result_a53cdeae;
let mut r_102: Tstrata_types_Result_a53cdeae;
t_26 = Big::S(2i64);
t_27 = __nm_blt(t_26, x_8.clone());
if (t_27) != 0 {
let mut t_28: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_d2a36271>;
let mut t_29: Big;
let mut t_30: Big;
let mut t_31: Tstrata_types_Json;
t_28 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_d2a36271 { k_strata_kernel_json_de_types_LedgerAmount_f7889eb9(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_d2a36271>) };
t_29 = Big::S(2i64);
t_30 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_29.clone(), Big::S(0i64))) | (__nm_ble(t_30, t_29.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.LedgerLimit", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_31 = v_7[__nm_ix(((__nm_btos(t_29)) as u64))].clone();
r_32 = k_strata_kernel_json_de_option_efb982ab_u(t_28, t_31);
} else {
r_32 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k2478dcc7();
}
x_33 = r_32;
{ let __nm_s = x_33;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_379ec266::C0(__f0) => {
let mut v_34: Tstd_Option_04403683;
let mut t_35: Big;
let mut t_36: u8;
let mut r_41: Tstrata_types_Result_379ec266;
let mut x_42: Tstrata_types_Result_379ec266;
let mut r_98: Tstrata_types_Result_a53cdeae;
v_34 = __f0;
t_35 = Big::S(3i64);
t_36 = __nm_blt(t_35, x_8.clone());
if (t_36) != 0 {
let mut t_37: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_d2a36271>;
let mut t_38: Big;
let mut t_39: Big;
let mut t_40: Tstrata_types_Json;
t_37 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_d2a36271 { k_strata_kernel_json_de_types_LedgerAmount_f7889eb9(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_d2a36271>) };
t_38 = Big::S(3i64);
t_39 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_38.clone(), Big::S(0i64))) | (__nm_ble(t_39, t_38.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.LedgerLimit", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_40 = v_7[__nm_ix(((__nm_btos(t_38)) as u64))].clone();
r_41 = k_strata_kernel_json_de_option_efb982ab_u(t_37, t_40);
} else {
r_41 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k2478dcc7();
}
x_42 = r_41;
{ let __nm_s = x_42;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_379ec266::C0(__f0) => {
let mut v_43: Tstd_Option_04403683;
let mut t_44: Big;
let mut t_45: u8;
let mut r_50: Tstrata_types_Result_73a285da;
let mut x_51: Tstrata_types_Result_73a285da;
let mut r_96: Tstrata_types_Result_a53cdeae;
v_43 = __f0;
t_44 = Big::S(4i64);
t_45 = __nm_blt(t_44, x_8.clone());
if (t_45) != 0 {
let mut t_46: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_e6c1e447>;
let mut t_47: Big;
let mut t_48: Big;
let mut t_49: Tstrata_types_Json;
t_46 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_e6c1e447 { k_strata_kernel_json_de_u64_9b9d55e9(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_e6c1e447>) };
t_47 = Big::S(4i64);
t_48 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_47.clone(), Big::S(0i64))) | (__nm_ble(t_48, t_47.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.LedgerLimit", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_49 = v_7[__nm_ix(((__nm_btos(t_47)) as u64))].clone();
r_50 = k_strata_kernel_json_de_option_986abaeb_u(t_46, t_49);
} else {
r_50 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_ke8e8c566();
}
x_51 = r_50;
{ let __nm_s = x_51;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_73a285da::C0(__f0) => {
let mut v_52: Tstd_Option_dc91a3d8;
let mut t_53: Big;
let mut t_54: u8;
let mut r_59: Tstrata_types_Result_bf69f343;
let mut x_60: Tstrata_types_Result_bf69f343;
let mut r_94: Tstrata_types_Result_a53cdeae;
v_52 = __f0;
t_53 = Big::S(5i64);
t_54 = __nm_blt(t_53, x_8.clone());
if (t_54) != 0 {
let mut t_55: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_139d2b3c>;
let mut t_56: Big;
let mut t_57: Big;
let mut t_58: Tstrata_types_Json;
t_55 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_139d2b3c { k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_139d2b3c>) };
t_56 = Big::S(5i64);
t_57 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_56.clone(), Big::S(0i64))) | (__nm_ble(t_57, t_56.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.LedgerLimit", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_58 = v_7[__nm_ix(((__nm_btos(t_56)) as u64))].clone();
r_59 = k_strata_kernel_json_de_option_0059fa65_u(t_55, t_58);
} else {
r_59 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k206c9305();
}
x_60 = r_59;
{ let __nm_s = x_60;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf69f343::C0(__f0) => {
let mut v_61: Tstd_Option_3e83249f;
let mut t_62: Big;
let mut t_63: u8;
let mut r_68: Tstrata_types_Result_d77d3eb2;
let mut x_69: Tstrata_types_Result_d77d3eb2;
let mut r_92: Tstrata_types_Result_a53cdeae;
v_61 = __f0;
t_62 = Big::S(6i64);
t_63 = __nm_blt(t_62, x_8.clone());
if (t_63) != 0 {
let mut t_64: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_945d017b>;
let mut t_65: Big;
let mut t_66: Big;
let mut t_67: Tstrata_types_Json;
t_64 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_945d017b { k_strata_kernel_json_de_types_LedgerScope_66a39747(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_945d017b>) };
t_65 = Big::S(6i64);
t_66 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_65.clone(), Big::S(0i64))) | (__nm_ble(t_66, t_65.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.LedgerLimit", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_67 = v_7[__nm_ix(((__nm_btos(t_65)) as u64))].clone();
r_68 = k_strata_kernel_json_de_option_07355340_u(t_64, t_67);
} else {
r_68 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kaa486da5();
}
x_69 = r_68;
{ let __nm_s = x_69;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d77d3eb2::C0(__f0) => {
let mut v_70: Tstd_Option_19a690c6;
let mut t_71: Big;
let mut t_72: u8;
let mut r_77: Tstrata_types_Result_ea449559;
let mut x_78: Tstrata_types_Result_ea449559;
let mut r_90: Tstrata_types_Result_a53cdeae;
v_70 = __f0;
t_71 = Big::S(7i64);
t_72 = __nm_blt(t_71, x_8.clone());
if (t_72) != 0 {
let mut t_73: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f41683d1>;
let mut t_74: Big;
let mut t_75: Big;
let mut t_76: Tstrata_types_Json;
t_73 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_f41683d1 { k_strata_kernel_json_de_bool_96e37f39(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f41683d1>) };
t_74 = Big::S(7i64);
t_75 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_74.clone(), Big::S(0i64))) | (__nm_ble(t_75, t_74.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.LedgerLimit", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_76 = {v_7}[__nm_ix(((__nm_btos(t_74)) as u64))].clone();
r_77 = k_strata_kernel_json_de_option_7fa39452_u(t_73, t_76);
} else {
r_77 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kbee68a87();
}
x_78 = r_77;
{ let __nm_s = x_78;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ea449559::C0(__f0) => {
let mut v_79: Tstd_Option_eb5e3c8e;
let mut t_80: Big;
let mut t_81: u8;
let mut r_88: Tstrata_types_Result_a53cdeae;
v_79 = __f0;
t_80 = Big::S(8i64);
t_81 = __nm_blt(t_80, x_8.clone());
if (t_81) != 0 {
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut t_84: Arc<String>;
let mut t_85: Arc<String>;
let mut t_86: Arc<String>;
t_82 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kfd6fe728();
t_83 = __nm_bdec(x_8);
t_84 = __nm_cat(t_82, &*{t_83});
t_85 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k46235cce();
t_86 = __nm_cat(t_84, &*{t_85});
r_88 = Tstrata_types_Result_a53cdeae { v: Arc::new(__nm_Tstrata_types_Result_a53cdeae::C1(t_86)) };
} else {
let mut t_87: Tstrata_types_LedgerLimit;
t_87 = Tstrata_types_LedgerLimit { f_0: v_16, f_1: v_25, f_2: v_34, f_3: v_43, f_4: v_52, f_5: v_61, f_6: v_70, f_7: v_79 };
r_88 = Tstrata_types_Result_a53cdeae { v: Arc::new(__nm_Tstrata_types_Result_a53cdeae::C0(t_87)) };
}
r_90 = r_88;
}
__nm_Tstrata_types_Result_ea449559::C1(__f0) => {
let mut v_89: Arc<String>;
v_89 = __f0;
r_90 = Tstrata_types_Result_a53cdeae { v: Arc::new(__nm_Tstrata_types_Result_a53cdeae::C1(v_89)) };
}
_ => {
__nm_trap();
}
}
}
r_92 = r_90;
}
__nm_Tstrata_types_Result_d77d3eb2::C1(__f0) => {
let mut v_91: Arc<String>;
v_91 = __f0;
r_92 = Tstrata_types_Result_a53cdeae { v: Arc::new(__nm_Tstrata_types_Result_a53cdeae::C1(v_91)) };
}
_ => {
__nm_trap();
}
}
}
r_94 = r_92;
}
__nm_Tstrata_types_Result_bf69f343::C1(__f0) => {
let mut v_93: Arc<String>;
v_93 = __f0;
r_94 = Tstrata_types_Result_a53cdeae { v: Arc::new(__nm_Tstrata_types_Result_a53cdeae::C1(v_93)) };
}
_ => {
__nm_trap();
}
}
}
r_96 = r_94;
}
__nm_Tstrata_types_Result_73a285da::C1(__f0) => {
let mut v_95: Arc<String>;
v_95 = __f0;
r_96 = Tstrata_types_Result_a53cdeae { v: Arc::new(__nm_Tstrata_types_Result_a53cdeae::C1(v_95)) };
}
_ => {
__nm_trap();
}
}
}
r_98 = r_96;
}
__nm_Tstrata_types_Result_379ec266::C1(__f0) => {
let mut v_97: Arc<String>;
v_97 = __f0;
r_98 = Tstrata_types_Result_a53cdeae { v: Arc::new(__nm_Tstrata_types_Result_a53cdeae::C1(v_97)) };
}
_ => {
__nm_trap();
}
}
}
r_100 = r_98;
}
__nm_Tstrata_types_Result_379ec266::C1(__f0) => {
let mut v_99: Arc<String>;
v_99 = __f0;
r_100 = Tstrata_types_Result_a53cdeae { v: Arc::new(__nm_Tstrata_types_Result_a53cdeae::C1(v_99)) };
}
_ => {
__nm_trap();
}
}
}
r_102 = r_100;
return r_102;
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_o20(mut t_236: Tstd_Tuple2_c93ae201, mut v_240: Tstd_Tuple2_c93ae201, mut t_235: Tstd_Option_28373926) -> Tstd_Option_28373926 {
let mut t_241: u8;
let mut r_242: Tstd_Option_28373926;
let mut r_243: Tstd_Option_28373926;
t_241 = __nm_slt(&*{t_236.f_0.clone()}, &*{v_240.f_0});
if (t_241) != 0 {
r_242 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_236)) };
} else {
r_242 = t_235;
}
r_243 = r_242;
return r_243;
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_o3(mut v_105: Tstd_Map_3e2222ea) -> Tstrata_types_Result_a53cdeae {
let mut t_106: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_107: Arc<String>;
let mut t_108: Tstd_Option_3ee93bd4;
let mut r_111: Tstd_Option_4f463e53;
let mut x_112: Tstd_Option_4f463e53;
let mut t_113: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_114: Arc<String>;
let mut t_115: Tstd_Option_3ee93bd4;
let mut r_119: Tstd_Option_0dd7de6c;
let mut x_120: Tstd_Option_0dd7de6c;
let mut t_121: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_122: Arc<String>;
let mut t_123: Tstd_Option_3ee93bd4;
let mut r_127: Tstd_Option_39ee0d31;
let mut x_128: Tstd_Option_39ee0d31;
let mut t_129: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_130: Arc<String>;
let mut t_131: Tstd_Option_3ee93bd4;
let mut r_135: Tstd_Option_39ee0d31;
let mut x_136: Tstd_Option_39ee0d31;
let mut t_137: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_138: Arc<String>;
let mut t_139: Tstd_Option_3ee93bd4;
let mut r_143: Tstd_Option_beb930e1;
let mut x_144: Tstd_Option_beb930e1;
let mut t_145: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_146: Arc<String>;
let mut t_147: Tstd_Option_3ee93bd4;
let mut r_151: Tstd_Option_96829bf7;
let mut x_152: Tstd_Option_96829bf7;
let mut t_153: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_154: Arc<String>;
let mut t_155: Tstd_Option_3ee93bd4;
let mut r_159: Tstd_Option_91fbf40b;
let mut x_160: Tstd_Option_91fbf40b;
let mut t_161: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_162: Arc<String>;
let mut t_163: Tstd_Option_3ee93bd4;
let mut r_167: Tstd_Option_08822b34;
let mut x_168: Tstd_Option_08822b34;
let mut x_169: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_176: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_177: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_184: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_185: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_192: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_193: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_200: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_201: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_208: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_209: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_216: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_217: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_224: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_225: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_232: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_233: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_234: Tstd_Option_28373926;
let mut t_235: Tstd_Option_28373926;
let mut t_237: u64;
let mut t_238: u64;
let mut r_286: Tstrata_types_Result_a53cdeae;
let mut r_287: Tstrata_types_Result_a53cdeae;
t_106 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_107 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kebec84db();
t_108 = k_std_map_get_a108ffd7_u(t_106, v_105.clone(), t_107);
{ let __nm_s = t_108;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_111 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k3d3c32cc();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_109: Tstrata_types_Json;
let mut t_110: Tstrata_types_Result_142d2a70;
v_109 = __f0;
t_110 = k_strata_kernel_json_de_types_LedgerUnit_ed5ae112(v_109);
r_111 = Tstd_Option_4f463e53 { v: Arc::new(__nm_Tstd_Option_4f463e53::C1(t_110)) };
}
_ => {
__nm_trap();
}
}
}
x_112 = r_111;
t_113 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_114 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k98f95857();
t_115 = k_std_map_get_a108ffd7_u(t_113, v_105.clone(), t_114);
{ let __nm_s = t_115;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_119 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kcd0be4e1();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_116: Tstrata_types_Json;
v_116 = __f0;
r_119 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_o5(v_116);
}
_ => {
__nm_trap();
}
}
}
x_120 = r_119;
t_121 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_122 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k7f887908();
t_123 = k_std_map_get_a108ffd7_u(t_121, v_105.clone(), t_122);
{ let __nm_s = t_123;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_127 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k9dc4b2e5();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_124: Tstrata_types_Json;
v_124 = __f0;
r_127 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_o6(v_124);
}
_ => {
__nm_trap();
}
}
}
x_128 = r_127;
t_129 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_130 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k7abb0d8f();
t_131 = k_std_map_get_a108ffd7_u(t_129, v_105.clone(), t_130);
{ let __nm_s = t_131;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_135 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k9dc4b2e5();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_132: Tstrata_types_Json;
v_132 = __f0;
r_135 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_o7(v_132);
}
_ => {
__nm_trap();
}
}
}
x_136 = r_135;
t_137 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_138 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k444d55b3();
t_139 = k_std_map_get_a108ffd7_u(t_137, v_105.clone(), t_138);
{ let __nm_s = t_139;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_143 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kb56a0c0c();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_140: Tstrata_types_Json;
v_140 = __f0;
r_143 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_o8(v_140);
}
_ => {
__nm_trap();
}
}
}
x_144 = r_143;
t_145 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_146 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k946e888c();
t_147 = k_std_map_get_a108ffd7_u(t_145, v_105.clone(), t_146);
{ let __nm_s = t_147;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_151 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k507b037e();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_148: Tstrata_types_Json;
v_148 = __f0;
r_151 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_o9(v_148);
}
_ => {
__nm_trap();
}
}
}
x_152 = r_151;
t_153 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_154 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kc0ba50b5();
t_155 = k_std_map_get_a108ffd7_u(t_153, v_105.clone(), t_154);
{ let __nm_s = t_155;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_159 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k3f2e672a();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_156: Tstrata_types_Json;
v_156 = __f0;
r_159 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_o10(v_156);
}
_ => {
__nm_trap();
}
}
}
x_160 = r_159;
t_161 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_162 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kad0d91bc();
t_163 = k_std_map_get_a108ffd7_u(t_161, v_105, t_162);
{ let __nm_s = t_163;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_167 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kf723b69c();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_164: Tstrata_types_Json;
v_164 = __f0;
r_167 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_o11(v_164);
}
_ => {
__nm_trap();
}
}
}
x_168 = r_167;
x_169 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k04970850();
{ let __nm_s = x_112.clone();
match &*__nm_s.v {
__nm_Tstd_Option_4f463e53::C0 => {
r_176 = x_169;
}
__nm_Tstd_Option_4f463e53::C1(__f0) => {
let mut v_170: Tstrata_types_Result_142d2a70;
v_170 = __f0.clone();
r_176 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_o12(v_170, x_169);
}
_ => {
__nm_trap();
}
}
}
x_177 = r_176;
{ let __nm_s = x_120.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0dd7de6c::C0 => {
r_184 = x_177;
}
__nm_Tstd_Option_0dd7de6c::C1(__f0) => {
let mut v_178: Tstrata_types_Result_4afd8274;
v_178 = __f0.clone();
r_184 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_o13(v_178, x_177);
}
_ => {
__nm_trap();
}
}
}
x_185 = r_184;
{ let __nm_s = x_128.clone();
match &*__nm_s.v {
__nm_Tstd_Option_39ee0d31::C0 => {
r_192 = x_185;
}
__nm_Tstd_Option_39ee0d31::C1(__f0) => {
let mut v_186: Tstrata_types_Result_379ec266;
v_186 = __f0.clone();
r_192 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_o14(v_186, x_185);
}
_ => {
__nm_trap();
}
}
}
x_193 = r_192;
{ let __nm_s = x_136.clone();
match &*__nm_s.v {
__nm_Tstd_Option_39ee0d31::C0 => {
r_200 = x_193;
}
__nm_Tstd_Option_39ee0d31::C1(__f0) => {
let mut v_194: Tstrata_types_Result_379ec266;
v_194 = __f0.clone();
r_200 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_o15(v_194, x_193);
}
_ => {
__nm_trap();
}
}
}
x_201 = r_200;
{ let __nm_s = x_144.clone();
match &*__nm_s.v {
__nm_Tstd_Option_beb930e1::C0 => {
r_208 = x_201;
}
__nm_Tstd_Option_beb930e1::C1(__f0) => {
let mut v_202: Tstrata_types_Result_73a285da;
v_202 = __f0.clone();
r_208 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_o16(v_202, x_201);
}
_ => {
__nm_trap();
}
}
}
x_209 = r_208;
{ let __nm_s = x_152.clone();
match &*__nm_s.v {
__nm_Tstd_Option_96829bf7::C0 => {
r_216 = x_209;
}
__nm_Tstd_Option_96829bf7::C1(__f0) => {
let mut v_210: Tstrata_types_Result_bf69f343;
v_210 = __f0.clone();
r_216 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_o17(v_210, x_209);
}
_ => {
__nm_trap();
}
}
}
x_217 = r_216;
{ let __nm_s = x_160.clone();
match &*__nm_s.v {
__nm_Tstd_Option_91fbf40b::C0 => {
r_224 = x_217;
}
__nm_Tstd_Option_91fbf40b::C1(__f0) => {
let mut v_218: Tstrata_types_Result_d77d3eb2;
v_218 = __f0.clone();
r_224 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_o18(v_218, x_217);
}
_ => {
__nm_trap();
}
}
}
x_225 = r_224;
{ let __nm_s = x_168.clone();
match &*__nm_s.v {
__nm_Tstd_Option_08822b34::C0 => {
r_232 = x_225;
}
__nm_Tstd_Option_08822b34::C1(__f0) => {
let mut v_226: Tstrata_types_Result_ea449559;
v_226 = __f0.clone();
r_232 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_o19(v_226, x_225);
}
_ => {
__nm_trap();
}
}
}
x_233 = r_232;
t_234 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kf2f890f3();
t_235 = t_234;
t_237 = 0u64;
t_238 = (x_233.len() as u64);
'l_L_239: loop {
__nm_tick("strata.kernel.json.de.types.LedgerLimit");
let mut t_236: Tstd_Tuple2_c93ae201;
let mut r_243: Tstd_Option_28373926;
if ((((t_237) >= (t_238)) as u8)) != 0 {
break 'l_L_239;
} else {
}
t_236 = x_233[__nm_ix(t_237)].clone();
{ let __nm_s = t_235.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_243 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_236)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_240: Tstd_Tuple2_c93ae201;
v_240 = __f0.clone();
r_243 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_o20(t_236, v_240, t_235);
}
_ => {
__nm_trap();
}
}
}
t_235 = r_243;
t_237 = (t_237).wrapping_add(1u64);
}
{ let __nm_s = t_235;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
r_286 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_o4(x_112, x_120, x_128, x_136, x_144, x_152, x_160, x_168);
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_285: Tstd_Tuple2_c93ae201;
v_285 = __f0;
r_286 = Tstrata_types_Result_a53cdeae { v: Arc::new(__nm_Tstrata_types_Result_a53cdeae::C1(v_285.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_287 = r_286;
return r_287;
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_o4(mut x_112: Tstd_Option_4f463e53, mut x_120: Tstd_Option_0dd7de6c, mut x_128: Tstd_Option_39ee0d31, mut x_136: Tstd_Option_39ee0d31, mut x_144: Tstd_Option_beb930e1, mut x_152: Tstd_Option_96829bf7, mut x_160: Tstd_Option_91fbf40b, mut x_168: Tstd_Option_08822b34) -> Tstrata_types_Result_a53cdeae {
let mut r_245: Tstrata_types_Result_142d2a70;
let mut r_284: Tstrata_types_Result_a53cdeae;
let mut r_286: Tstrata_types_Result_a53cdeae;
{ let __nm_s = x_112;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4f463e53::C0 => {
r_245 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kdefbad29();
}
__nm_Tstd_Option_4f463e53::C1(__f0) => {
let mut v_244: Tstrata_types_Result_142d2a70;
v_244 = __f0;
r_245 = v_244;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_245;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_142d2a70::C0(__f0) => {
let mut v_246: Tstrata_types_LedgerUnit;
let mut r_248: Tstrata_types_Result_4afd8274;
let mut r_282: Tstrata_types_Result_a53cdeae;
v_246 = __f0;
{ let __nm_s = x_120;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0dd7de6c::C0 => {
r_248 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_ka733c2d7();
}
__nm_Tstd_Option_0dd7de6c::C1(__f0) => {
let mut v_247: Tstrata_types_Result_4afd8274;
v_247 = __f0;
r_248 = v_247;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_248;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_4afd8274::C0(__f0) => {
let mut v_249: Tstd_Option_fa0a2375;
let mut r_251: Tstrata_types_Result_379ec266;
let mut r_280: Tstrata_types_Result_a53cdeae;
v_249 = __f0;
{ let __nm_s = x_128;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_39ee0d31::C0 => {
r_251 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k2478dcc7();
}
__nm_Tstd_Option_39ee0d31::C1(__f0) => {
let mut v_250: Tstrata_types_Result_379ec266;
v_250 = __f0;
r_251 = v_250;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_251;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_379ec266::C0(__f0) => {
let mut v_252: Tstd_Option_04403683;
let mut r_254: Tstrata_types_Result_379ec266;
let mut r_278: Tstrata_types_Result_a53cdeae;
v_252 = __f0;
{ let __nm_s = x_136;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_39ee0d31::C0 => {
r_254 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k2478dcc7();
}
__nm_Tstd_Option_39ee0d31::C1(__f0) => {
let mut v_253: Tstrata_types_Result_379ec266;
v_253 = __f0;
r_254 = v_253;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_254;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_379ec266::C0(__f0) => {
let mut v_255: Tstd_Option_04403683;
let mut r_257: Tstrata_types_Result_73a285da;
let mut r_276: Tstrata_types_Result_a53cdeae;
v_255 = __f0;
{ let __nm_s = x_144;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_beb930e1::C0 => {
r_257 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_ke8e8c566();
}
__nm_Tstd_Option_beb930e1::C1(__f0) => {
let mut v_256: Tstrata_types_Result_73a285da;
v_256 = __f0;
r_257 = v_256;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_257;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_73a285da::C0(__f0) => {
let mut v_258: Tstd_Option_dc91a3d8;
let mut r_260: Tstrata_types_Result_bf69f343;
let mut r_274: Tstrata_types_Result_a53cdeae;
v_258 = __f0;
{ let __nm_s = x_152;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_96829bf7::C0 => {
r_260 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_k206c9305();
}
__nm_Tstd_Option_96829bf7::C1(__f0) => {
let mut v_259: Tstrata_types_Result_bf69f343;
v_259 = __f0;
r_260 = v_259;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_260;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf69f343::C0(__f0) => {
let mut v_261: Tstd_Option_3e83249f;
let mut r_263: Tstrata_types_Result_d77d3eb2;
let mut r_272: Tstrata_types_Result_a53cdeae;
v_261 = __f0;
{ let __nm_s = x_160;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_91fbf40b::C0 => {
r_263 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kaa486da5();
}
__nm_Tstd_Option_91fbf40b::C1(__f0) => {
let mut v_262: Tstrata_types_Result_d77d3eb2;
v_262 = __f0;
r_263 = v_262;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_263;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d77d3eb2::C0(__f0) => {
let mut v_264: Tstd_Option_19a690c6;
let mut r_266: Tstrata_types_Result_ea449559;
let mut r_270: Tstrata_types_Result_a53cdeae;
v_264 = __f0;
{ let __nm_s = x_168;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_08822b34::C0 => {
r_266 = k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_kbee68a87();
}
__nm_Tstd_Option_08822b34::C1(__f0) => {
let mut v_265: Tstrata_types_Result_ea449559;
v_265 = __f0;
r_266 = v_265;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_266;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ea449559::C0(__f0) => {
let mut v_267: Tstd_Option_eb5e3c8e;
let mut t_268: Tstrata_types_LedgerLimit;
v_267 = __f0;
t_268 = Tstrata_types_LedgerLimit { f_0: v_246, f_1: v_249, f_2: v_252, f_3: v_255, f_4: v_258, f_5: v_261, f_6: v_264, f_7: v_267 };
r_270 = Tstrata_types_Result_a53cdeae { v: Arc::new(__nm_Tstrata_types_Result_a53cdeae::C0(t_268)) };
}
__nm_Tstrata_types_Result_ea449559::C1(__f0) => {
let mut v_269: Arc<String>;
v_269 = __f0;
r_270 = Tstrata_types_Result_a53cdeae { v: Arc::new(__nm_Tstrata_types_Result_a53cdeae::C1(v_269)) };
}
_ => {
__nm_trap();
}
}
}
r_272 = r_270;
}
__nm_Tstrata_types_Result_d77d3eb2::C1(__f0) => {
let mut v_271: Arc<String>;
v_271 = __f0;
r_272 = Tstrata_types_Result_a53cdeae { v: Arc::new(__nm_Tstrata_types_Result_a53cdeae::C1(v_271)) };
}
_ => {
__nm_trap();
}
}
}
r_274 = r_272;
}
__nm_Tstrata_types_Result_bf69f343::C1(__f0) => {
let mut v_273: Arc<String>;
v_273 = __f0;
r_274 = Tstrata_types_Result_a53cdeae { v: Arc::new(__nm_Tstrata_types_Result_a53cdeae::C1(v_273)) };
}
_ => {
__nm_trap();
}
}
}
r_276 = r_274;
}
__nm_Tstrata_types_Result_73a285da::C1(__f0) => {
let mut v_275: Arc<String>;
v_275 = __f0;
r_276 = Tstrata_types_Result_a53cdeae { v: Arc::new(__nm_Tstrata_types_Result_a53cdeae::C1(v_275)) };
}
_ => {
__nm_trap();
}
}
}
r_278 = r_276;
}
__nm_Tstrata_types_Result_379ec266::C1(__f0) => {
let mut v_277: Arc<String>;
v_277 = __f0;
r_278 = Tstrata_types_Result_a53cdeae { v: Arc::new(__nm_Tstrata_types_Result_a53cdeae::C1(v_277)) };
}
_ => {
__nm_trap();
}
}
}
r_280 = r_278;
}
__nm_Tstrata_types_Result_379ec266::C1(__f0) => {
let mut v_279: Arc<String>;
v_279 = __f0;
r_280 = Tstrata_types_Result_a53cdeae { v: Arc::new(__nm_Tstrata_types_Result_a53cdeae::C1(v_279)) };
}
_ => {
__nm_trap();
}
}
}
r_282 = r_280;
}
__nm_Tstrata_types_Result_4afd8274::C1(__f0) => {
let mut v_281: Arc<String>;
v_281 = __f0;
r_282 = Tstrata_types_Result_a53cdeae { v: Arc::new(__nm_Tstrata_types_Result_a53cdeae::C1(v_281)) };
}
_ => {
__nm_trap();
}
}
}
r_284 = r_282;
}
__nm_Tstrata_types_Result_142d2a70::C1(__f0) => {
let mut v_283: Arc<String>;
v_283 = __f0;
r_284 = Tstrata_types_Result_a53cdeae { v: Arc::new(__nm_Tstrata_types_Result_a53cdeae::C1(v_283)) };
}
_ => {
__nm_trap();
}
}
}
r_286 = r_284;
return r_286;
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_o5(mut v_116: Tstrata_types_Json) -> Tstd_Option_0dd7de6c {
let mut t_117: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_8ada76f7>;
let mut t_118: Tstrata_types_Result_4afd8274;
let mut r_119: Tstd_Option_0dd7de6c;
t_117 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_8ada76f7 { k_strata_kernel_json_de_types_LedgerOwner_a69a45a1(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_8ada76f7>) };
t_118 = k_strata_kernel_json_de_option_f7fd77f1_u(t_117, v_116);
r_119 = Tstd_Option_0dd7de6c { v: Arc::new(__nm_Tstd_Option_0dd7de6c::C1(t_118)) };
return r_119;
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_o6(mut v_124: Tstrata_types_Json) -> Tstd_Option_39ee0d31 {
let mut t_125: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_d2a36271>;
let mut t_126: Tstrata_types_Result_379ec266;
let mut r_127: Tstd_Option_39ee0d31;
t_125 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_d2a36271 { k_strata_kernel_json_de_types_LedgerAmount_f7889eb9(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_d2a36271>) };
t_126 = k_strata_kernel_json_de_option_efb982ab_u(t_125, v_124);
r_127 = Tstd_Option_39ee0d31 { v: Arc::new(__nm_Tstd_Option_39ee0d31::C1(t_126)) };
return r_127;
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_o7(mut v_132: Tstrata_types_Json) -> Tstd_Option_39ee0d31 {
let mut t_133: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_d2a36271>;
let mut t_134: Tstrata_types_Result_379ec266;
let mut r_135: Tstd_Option_39ee0d31;
t_133 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_d2a36271 { k_strata_kernel_json_de_types_LedgerAmount_f7889eb9(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_d2a36271>) };
t_134 = k_strata_kernel_json_de_option_efb982ab_u(t_133, v_132);
r_135 = Tstd_Option_39ee0d31 { v: Arc::new(__nm_Tstd_Option_39ee0d31::C1(t_134)) };
return r_135;
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_o8(mut v_140: Tstrata_types_Json) -> Tstd_Option_beb930e1 {
let mut t_141: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_e6c1e447>;
let mut t_142: Tstrata_types_Result_73a285da;
let mut r_143: Tstd_Option_beb930e1;
t_141 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_e6c1e447 { k_strata_kernel_json_de_u64_9b9d55e9(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_e6c1e447>) };
t_142 = k_strata_kernel_json_de_option_986abaeb_u(t_141, v_140);
r_143 = Tstd_Option_beb930e1 { v: Arc::new(__nm_Tstd_Option_beb930e1::C1(t_142)) };
return r_143;
}

pub fn k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe_o9(mut v_148: Tstrata_types_Json) -> Tstd_Option_96829bf7 {
let mut t_149: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_139d2b3c>;
let mut t_150: Tstrata_types_Result_bf69f343;
let mut r_151: Tstd_Option_96829bf7;
t_149 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_139d2b3c { k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_139d2b3c>) };
t_150 = k_strata_kernel_json_de_option_0059fa65_u(t_149, v_148);
r_151 = Tstd_Option_96829bf7 { v: Arc::new(__nm_Tstd_Option_96829bf7::C1(t_150)) };
return r_151;
}

pub fn k_strata_kernel_json_de_types_LedgerOwner_a69a45a1(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_8ada76f7 {
let mut r_128: Tstrata_types_Result_8ada76f7;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_5: Arc<String>;
v_5 = __f0.clone();
r_128 = k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_o0(v_5);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_19: Tstd_Map_3e2222ea;
v_19 = __f0.clone();
r_128 = k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_o1(v_19);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_kf7f9eeda();
r_128 = k_strata_kernel_json_de_invalid_f2c737ef_u(a0, t_0);
}
}
}
return r_128;
}

fn k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_k1cdfad07__nm_init() -> Tstd_Option_461003bd {
return Tstd_Option_461003bd { v: Arc::new(__nm_Tstd_Option_461003bd::C0) };
}

pub fn k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_k1cdfad07() -> Tstd_Option_461003bd { __nm_konst(13413258030607188594u64, "k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_k1cdfad07", k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_k1cdfad07__nm_init) }

fn k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_k26cfcf67__nm_init() -> Tstrata_types_Result_8ada76f7 {
return Tstrata_types_Result_8ada76f7 { v: Arc::new(__nm_Tstrata_types_Result_8ada76f7::C1(Arc::new(String::from("invalid type: unit variant, expected struct variant")))) };
}

pub fn k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_k26cfcf67() -> Tstrata_types_Result_8ada76f7 { __nm_konst(11124398109284305136u64, "k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_k26cfcf67", k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_k26cfcf67__nm_init) }

fn k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_k2b0c1cc7__nm_init() -> Tstrata_types_Result_b38893e9 {
return Tstrata_types_Result_b38893e9 { v: Arc::new(__nm_Tstrata_types_Result_b38893e9::C1(Arc::new(String::from("missing field `pool`")))) };
}

pub fn k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_k2b0c1cc7() -> Tstrata_types_Result_b38893e9 { __nm_konst(2352646864959273300u64, "k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_k2b0c1cc7", k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_k2b0c1cc7__nm_init) }

fn k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_k34e931f2__nm_init() -> Tstrata_types_Result_8ada76f7 {
return Tstrata_types_Result_8ada76f7 { v: Arc::new(__nm_Tstrata_types_Result_8ada76f7::C1(Arc::new(String::from("invalid value: map, expected map with a single key")))) };
}

pub fn k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_k34e931f2() -> Tstrata_types_Result_8ada76f7 { __nm_konst(8252773568396679487u64, "k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_k34e931f2", k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_k34e931f2__nm_init) }

fn k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_k4ed411c4__nm_init() -> Tstrata_types_Result_85131fd5 {
return Tstrata_types_Result_85131fd5 { v: Arc::new(__nm_Tstrata_types_Result_85131fd5::C1(Arc::new(String::from("missing field `principal`")))) };
}

pub fn k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_k4ed411c4() -> Tstrata_types_Result_85131fd5 { __nm_konst(9497512202657758293u64, "k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_k4ed411c4", k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_k4ed411c4__nm_init) }

fn k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_k4fc41d4e__nm_init() -> Tstd_Option_59bed068 {
return Tstd_Option_59bed068 { v: Arc::new(__nm_Tstd_Option_59bed068::C0) };
}

pub fn k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_k4fc41d4e() -> Tstd_Option_59bed068 { __nm_konst(10226196342484679586u64, "k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_k4fc41d4e", k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_k4fc41d4e__nm_init) }

fn k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_k55a17b4e__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_k55a17b4e() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(2690491107243611041u64, "k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_k55a17b4e", k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_k55a17b4e__nm_init) }

fn k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_kac2698df__nm_init() -> Arc<String> {
return Arc::new(String::from("principal"));
}

pub fn k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_kac2698df() -> Arc<String> { __nm_konst(13608082319621544333u64, "k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_kac2698df", k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_kac2698df__nm_init) }

fn k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_kafb2c55e__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_kafb2c55e() -> Tstd_Option_28373926 { __nm_konst(6812919523048271157u64, "k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_kafb2c55e", k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_kafb2c55e__nm_init) }

fn k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_kbeb0c01f__nm_init() -> Arc<String> {
return Arc::new(String::from("struct variant"));
}

pub fn k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_kbeb0c01f() -> Arc<String> { __nm_konst(1914371635138123914u64, "k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_kbeb0c01f", k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_kbeb0c01f__nm_init) }

fn k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_kc41fd789__nm_init() -> Arc<String> {
return Arc::new(String::from("pool"));
}

pub fn k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_kc41fd789() -> Arc<String> { __nm_konst(3977647846347728170u64, "k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_kc41fd789", k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_kc41fd789__nm_init) }

fn k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_kedeef731__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown variant `"));
}

pub fn k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_kedeef731() -> Arc<String> { __nm_konst(15686177799733688456u64, "k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_kedeef731", k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_kedeef731__nm_init) }

fn k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_kf7f9eeda__nm_init() -> Arc<String> {
return Arc::new(String::from("string or map"));
}

pub fn k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_kf7f9eeda() -> Arc<String> { __nm_konst(3802705293837899888u64, "k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_kf7f9eeda", k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_kf7f9eeda__nm_init) }

fn k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_kfce2c2c1__nm_init() -> Arc<String> {
return Arc::new(String::from("`, expected `principal` or `pool`"));
}

pub fn k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_kfce2c2c1() -> Arc<String> { __nm_konst(15897013738590599274u64, "k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_kfce2c2c1", k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_kfce2c2c1__nm_init) }

pub fn k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_o0(mut v_5: Arc<String>) -> Tstrata_types_Result_8ada76f7 {
let mut x_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: u8;
let mut r_16: Tstrata_types_Result_8ada76f7;
let mut r_128: Tstrata_types_Result_8ada76f7;
x_6 = v_5;
t_7 = k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_kac2698df();
t_8 = __nm_seq(&*{x_6.clone()}, &*{t_7});
if (t_8) != 0 {
r_16 = k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_k26cfcf67();
} else {
let mut t_9: Arc<String>;
let mut t_10: u8;
let mut r_15: Tstrata_types_Result_8ada76f7;
t_9 = k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_kc41fd789();
t_10 = __nm_seq(&*{x_6.clone()}, &*{t_9});
if (t_10) != 0 {
r_15 = k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_k26cfcf67();
} else {
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
t_11 = k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_kedeef731();
t_12 = __nm_cat(t_11, &*{x_6});
t_13 = k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_kfce2c2c1();
t_14 = __nm_cat(t_12, &*{t_13});
r_15 = Tstrata_types_Result_8ada76f7 { v: Arc::new(__nm_Tstrata_types_Result_8ada76f7::C1(t_14)) };
}
r_16 = r_15;
}
r_128 = r_16;
return r_128;
}

pub fn k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_o1(mut v_19: Tstd_Map_3e2222ea) -> Tstrata_types_Result_8ada76f7 {
let mut t_20: Big;
let mut t_21: Big;
let mut t_22: u8;
let mut r_127: Tstrata_types_Result_8ada76f7;
let mut r_128: Tstrata_types_Result_8ada76f7;
t_20 = k_std_map_size_a9803e75(v_19.clone());
t_21 = Big::S(1i64);
t_22 = __nm_beq(t_20, t_21);
if (t_22) != 0 {
r_127 = k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_o2(v_19);
} else {
r_127 = k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_k34e931f2();
}
r_128 = r_127;
return r_128;
}

pub fn k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_o2(mut v_19: Tstd_Map_3e2222ea) -> Tstrata_types_Result_8ada76f7 {
let mut t_23: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_24: Big;
let mut t_25: Big;
let mut t_26: Tstd_Tuple2_10f8778a;
let mut t_27: Arc<String>;
let mut t_28: u8;
let mut r_126: Tstrata_types_Result_8ada76f7;
let mut r_127: Tstrata_types_Result_8ada76f7;
t_23 = k_std_map_entries_cdcfb600(v_19);
t_24 = Big::S(0i64);
t_25 = __nm_bofu((((t_23.len() as u64)) as u128));
if (((__nm_blt(t_24.clone(), Big::S(0i64))) | (__nm_ble(t_25, t_24.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.LedgerOwner", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_26 = {t_23}[__nm_ix(((__nm_btos(t_24)) as u64))].clone();
t_27 = k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_kac2698df();
t_28 = __nm_seq(&*{t_26.f_0.clone()}, &*{t_27});
if (t_28) != 0 {
r_126 = k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_o3(t_26);
} else {
r_126 = k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_o4(t_26);
}
r_127 = r_126;
return r_127;
}

pub fn k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_o3(mut t_26: Tstd_Tuple2_10f8778a) -> Tstrata_types_Result_8ada76f7 {
let mut r_73: Tstrata_types_Result_8ada76f7;
let mut r_126: Tstrata_types_Result_8ada76f7;
{ let __nm_s = t_26.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_38: Tstd_Map_3e2222ea;
let mut t_39: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_40: Arc<String>;
let mut t_41: Tstd_Option_3ee93bd4;
let mut r_44: Tstd_Option_461003bd;
let mut x_45: Tstd_Option_461003bd;
let mut x_46: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_53: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_54: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_55: Tstd_Option_28373926;
let mut t_56: Tstd_Option_28373926;
let mut t_58: u64;
let mut t_59: u64;
let mut r_72: Tstrata_types_Result_8ada76f7;
v_38 = __f0.clone();
t_39 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_40 = k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_kac2698df();
t_41 = k_std_map_get_a108ffd7_u(t_39, v_38, t_40);
{ let __nm_s = t_41;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_44 = k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_k1cdfad07();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_42: Tstrata_types_Json;
let mut t_43: Tstrata_types_Result_85131fd5;
v_42 = __f0;
t_43 = k_strata_kernel_json_de_types_PrincipalId_a8c1e1a9(v_42);
r_44 = Tstd_Option_461003bd { v: Arc::new(__nm_Tstd_Option_461003bd::C1(t_43)) };
}
_ => {
__nm_trap();
}
}
}
x_45 = r_44;
x_46 = k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_k55a17b4e();
{ let __nm_s = x_45.clone();
match &*__nm_s.v {
__nm_Tstd_Option_461003bd::C0 => {
r_53 = x_46;
}
__nm_Tstd_Option_461003bd::C1(__f0) => {
let mut v_47: Tstrata_types_Result_85131fd5;
let mut r_52: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_47 = __f0.clone();
{ let __nm_s = v_47;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_85131fd5::C0(__f0) => {
r_52 = x_46;
}
__nm_Tstrata_types_Result_85131fd5::C1(__f0) => {
let mut v_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Tstd_Tuple2_c93ae201;
v_49 = __f0;
t_50 = k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_kac2698df();
t_51 = Tstd_Tuple2_c93ae201 { f_0: t_50, f_1: v_49 };
r_52 = { let mut __t = x_46; let __v = t_51; __nm_push("strata.kernel.json.de.types.LedgerOwner", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_53 = r_52;
}
_ => {
__nm_trap();
}
}
}
x_54 = r_53;
t_55 = k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_kafb2c55e();
t_56 = t_55;
t_58 = 0u64;
t_59 = (x_54.len() as u64);
'l_L_60: loop {
__nm_tick("strata.kernel.json.de.types.LedgerOwner");
let mut t_57: Tstd_Tuple2_c93ae201;
let mut r_64: Tstd_Option_28373926;
if ((((t_58) >= (t_59)) as u8)) != 0 {
break 'l_L_60;
} else {
}
t_57 = x_54[__nm_ix(t_58)].clone();
{ let __nm_s = t_56.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_64 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_57)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_61: Tstd_Tuple2_c93ae201;
let mut t_62: u8;
let mut r_63: Tstd_Option_28373926;
v_61 = __f0.clone();
t_62 = __nm_slt(&*{t_57.f_0.clone()}, &*{v_61.f_0});
if (t_62) != 0 {
r_63 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_57)) };
} else {
r_63 = t_56;
}
r_64 = r_63;
}
_ => {
__nm_trap();
}
}
}
t_56 = r_64;
t_58 = (t_58).wrapping_add(1u64);
}
{ let __nm_s = t_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_66: Tstrata_types_Result_85131fd5;
let mut r_70: Tstrata_types_Result_8ada76f7;
{ let __nm_s = x_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_461003bd::C0 => {
r_66 = k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_k4ed411c4();
}
__nm_Tstd_Option_461003bd::C1(__f0) => {
let mut v_65: Tstrata_types_Result_85131fd5;
v_65 = __f0;
r_66 = v_65;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_66;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_85131fd5::C0(__f0) => {
let mut v_67: Tstrata_types_PrincipalId;
let mut t_68: Tstrata_types_LedgerOwner;
v_67 = __f0;
t_68 = Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C0(v_67)) };
r_70 = Tstrata_types_Result_8ada76f7 { v: Arc::new(__nm_Tstrata_types_Result_8ada76f7::C0(t_68)) };
}
__nm_Tstrata_types_Result_85131fd5::C1(__f0) => {
let mut v_69: Arc<String>;
v_69 = __f0;
r_70 = Tstrata_types_Result_8ada76f7 { v: Arc::new(__nm_Tstrata_types_Result_8ada76f7::C1(v_69)) };
}
_ => {
__nm_trap();
}
}
}
r_72 = r_70;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_71: Tstd_Tuple2_c93ae201;
v_71 = __f0;
r_72 = Tstrata_types_Result_8ada76f7 { v: Arc::new(__nm_Tstrata_types_Result_8ada76f7::C1(v_71.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_73 = r_72;
}
_ => {
let mut t_29: Arc<String>;
t_29 = k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_kbeb0c01f();
r_73 = k_strata_kernel_json_de_invalid_f2c737ef_u(t_26.f_1, t_29);
}
}
}
r_126 = r_73;
return r_126;
}

pub fn k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_o4(mut t_26: Tstd_Tuple2_10f8778a) -> Tstrata_types_Result_8ada76f7 {
let mut t_74: Arc<String>;
let mut t_75: u8;
let mut r_125: Tstrata_types_Result_8ada76f7;
let mut r_126: Tstrata_types_Result_8ada76f7;
t_74 = k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_kc41fd789();
t_75 = __nm_seq(&*{t_26.f_0.clone()}, &*{t_74});
if (t_75) != 0 {
let mut r_120: Tstrata_types_Result_8ada76f7;
{ let __nm_s = t_26.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_85: Tstd_Map_3e2222ea;
let mut t_86: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_87: Arc<String>;
let mut t_88: Tstd_Option_3ee93bd4;
let mut r_91: Tstd_Option_59bed068;
let mut x_92: Tstd_Option_59bed068;
let mut x_93: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_100: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_101: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_102: Tstd_Option_28373926;
let mut t_103: Tstd_Option_28373926;
let mut t_105: u64;
let mut t_106: u64;
let mut r_119: Tstrata_types_Result_8ada76f7;
v_85 = __f0.clone();
t_86 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_87 = k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_kc41fd789();
t_88 = k_std_map_get_a108ffd7_u(t_86, v_85, t_87);
{ let __nm_s = t_88;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_91 = k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_k4fc41d4e();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_89: Tstrata_types_Json;
let mut t_90: Tstrata_types_Result_b38893e9;
v_89 = __f0;
t_90 = k_strata_kernel_json_de_types_LedgerPoolNa_975c41be(v_89);
r_91 = Tstd_Option_59bed068 { v: Arc::new(__nm_Tstd_Option_59bed068::C1(t_90)) };
}
_ => {
__nm_trap();
}
}
}
x_92 = r_91;
x_93 = k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_k55a17b4e();
{ let __nm_s = x_92.clone();
match &*__nm_s.v {
__nm_Tstd_Option_59bed068::C0 => {
r_100 = x_93;
}
__nm_Tstd_Option_59bed068::C1(__f0) => {
let mut v_94: Tstrata_types_Result_b38893e9;
let mut r_99: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_94 = __f0.clone();
{ let __nm_s = v_94;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b38893e9::C0(__f0) => {
r_99 = x_93;
}
__nm_Tstrata_types_Result_b38893e9::C1(__f0) => {
let mut v_96: Arc<String>;
let mut t_97: Arc<String>;
let mut t_98: Tstd_Tuple2_c93ae201;
v_96 = __f0;
t_97 = k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_kc41fd789();
t_98 = Tstd_Tuple2_c93ae201 { f_0: t_97, f_1: v_96 };
r_99 = { let mut __t = x_93; let __v = t_98; __nm_push("strata.kernel.json.de.types.LedgerOwner", &mut __t, __v); __t };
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
t_102 = k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_kafb2c55e();
t_103 = t_102;
t_105 = 0u64;
t_106 = (x_101.len() as u64);
'l_L_107: loop {
__nm_tick("strata.kernel.json.de.types.LedgerOwner");
let mut t_104: Tstd_Tuple2_c93ae201;
let mut r_111: Tstd_Option_28373926;
if ((((t_105) >= (t_106)) as u8)) != 0 {
break 'l_L_107;
} else {
}
t_104 = x_101[__nm_ix(t_105)].clone();
{ let __nm_s = t_103.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_111 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_104)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_108: Tstd_Tuple2_c93ae201;
let mut t_109: u8;
let mut r_110: Tstd_Option_28373926;
v_108 = __f0.clone();
t_109 = __nm_slt(&*{t_104.f_0.clone()}, &*{v_108.f_0});
if (t_109) != 0 {
r_110 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_104)) };
} else {
r_110 = t_103;
}
r_111 = r_110;
}
_ => {
__nm_trap();
}
}
}
t_103 = r_111;
t_105 = (t_105).wrapping_add(1u64);
}
{ let __nm_s = t_103;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_113: Tstrata_types_Result_b38893e9;
let mut r_117: Tstrata_types_Result_8ada76f7;
{ let __nm_s = x_92;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_59bed068::C0 => {
r_113 = k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_k2b0c1cc7();
}
__nm_Tstd_Option_59bed068::C1(__f0) => {
let mut v_112: Tstrata_types_Result_b38893e9;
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
__nm_Tstrata_types_Result_b38893e9::C0(__f0) => {
let mut v_114: Tstrata_types_LedgerPoolName;
let mut t_115: Tstrata_types_LedgerOwner;
v_114 = __f0;
t_115 = Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C1(v_114)) };
r_117 = Tstrata_types_Result_8ada76f7 { v: Arc::new(__nm_Tstrata_types_Result_8ada76f7::C0(t_115)) };
}
__nm_Tstrata_types_Result_b38893e9::C1(__f0) => {
let mut v_116: Arc<String>;
v_116 = __f0;
r_117 = Tstrata_types_Result_8ada76f7 { v: Arc::new(__nm_Tstrata_types_Result_8ada76f7::C1(v_116)) };
}
_ => {
__nm_trap();
}
}
}
r_119 = r_117;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_118: Tstd_Tuple2_c93ae201;
v_118 = __f0;
r_119 = Tstrata_types_Result_8ada76f7 { v: Arc::new(__nm_Tstrata_types_Result_8ada76f7::C1(v_118.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_120 = r_119;
}
_ => {
let mut t_76: Arc<String>;
t_76 = k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_kbeb0c01f();
r_120 = k_strata_kernel_json_de_invalid_f2c737ef_u(t_26.f_1, t_76);
}
}
}
r_125 = r_120;
} else {
let mut t_121: Arc<String>;
let mut t_122: Arc<String>;
let mut t_123: Arc<String>;
let mut t_124: Arc<String>;
t_121 = k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_kedeef731();
t_122 = __nm_cat(t_121, &*{t_26.f_0});
t_123 = k_strata_kernel_json_de_types_LedgerOwner_a69a45a1_kfce2c2c1();
t_124 = __nm_cat(t_122, &*{t_123});
r_125 = Tstrata_types_Result_8ada76f7 { v: Arc::new(__nm_Tstrata_types_Result_8ada76f7::C1(t_124)) };
}
r_126 = r_125;
return r_126;
}

pub fn k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_139d2b3c {
let mut r_94: Tstrata_types_Result_139d2b3c;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_5: Arc<String>;
let mut x_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: u8;
let mut r_22: Tstrata_types_Result_139d2b3c;
v_5 = __f0.clone();
x_6 = v_5;
t_7 = k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k68663b45();
t_8 = __nm_seq(&*{x_6.clone()}, &*{t_7});
if (t_8) != 0 {
r_22 = k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_ka0073607();
} else {
let mut t_9: Arc<String>;
let mut t_10: u8;
let mut r_21: Tstrata_types_Result_139d2b3c;
t_9 = k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k76a90a5b();
t_10 = __nm_seq(&*{x_6.clone()}, &*{t_9});
if (t_10) != 0 {
r_21 = k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_kb6a9b96a();
} else {
let mut t_11: Arc<String>;
let mut t_12: u8;
let mut r_20: Tstrata_types_Result_139d2b3c;
t_11 = k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k15d5f947();
t_12 = __nm_seq(&*{x_6.clone()}, &*{t_11});
if (t_12) != 0 {
r_20 = k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_kb379de73();
} else {
let mut t_13: Arc<String>;
let mut t_14: u8;
let mut r_19: Tstrata_types_Result_139d2b3c;
t_13 = k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_kd3a7b855();
t_14 = __nm_seq(&*{x_6.clone()}, &*{t_13});
if (t_14) != 0 {
r_19 = k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k1d1bf9ed();
} else {
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
t_15 = k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k7733d90b();
t_16 = __nm_cat(t_15, &*{x_6});
t_17 = k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k1cf1ebb7();
t_18 = __nm_cat(t_16, &*{t_17});
r_19 = Tstrata_types_Result_139d2b3c { v: Arc::new(__nm_Tstrata_types_Result_139d2b3c::C1(t_18)) };
}
r_20 = r_19;
}
r_21 = r_20;
}
r_22 = r_21;
}
r_94 = r_22;
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_25: Tstd_Map_3e2222ea;
let mut t_26: Big;
let mut t_27: Big;
let mut t_28: u8;
let mut r_93: Tstrata_types_Result_139d2b3c;
v_25 = __f0.clone();
t_26 = k_std_map_size_a9803e75(v_25.clone());
t_27 = Big::S(1i64);
t_28 = __nm_beq(t_26, t_27);
if (t_28) != 0 {
let mut t_29: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_30: Big;
let mut t_31: Big;
let mut t_32: Tstd_Tuple2_10f8778a;
let mut t_33: Arc<String>;
let mut t_34: u8;
let mut r_92: Tstrata_types_Result_139d2b3c;
t_29 = k_std_map_entries_cdcfb600(v_25);
t_30 = Big::S(0i64);
t_31 = __nm_bofu((((t_29.len() as u64)) as u128));
if (((__nm_blt(t_30.clone(), Big::S(0i64))) | (__nm_ble(t_31, t_30.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.LedgerPeriod", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_32 = {t_29}[__nm_ix(((__nm_btos(t_30)) as u64))].clone();
t_33 = k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k68663b45();
t_34 = __nm_seq(&*{t_32.f_0.clone()}, &*{t_33});
if (t_34) != 0 {
let mut r_45: Tstrata_types_Result_139d2b3c;
{ let __nm_s = t_32.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_45 = k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_ka0073607();
}
_ => {
let mut t_36: Arc<String>;
t_36 = k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k45ebfc48();
r_45 = k_strata_kernel_json_de_invalid_f9a69d2f_u(t_32.f_1, t_36);
}
}
}
r_92 = r_45;
} else {
let mut t_46: Arc<String>;
let mut t_47: u8;
let mut r_91: Tstrata_types_Result_139d2b3c;
t_46 = k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k76a90a5b();
t_47 = __nm_seq(&*{t_32.f_0.clone()}, &*{t_46});
if (t_47) != 0 {
let mut r_58: Tstrata_types_Result_139d2b3c;
{ let __nm_s = t_32.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_58 = k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_kb6a9b96a();
}
_ => {
let mut t_49: Arc<String>;
t_49 = k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k45ebfc48();
r_58 = k_strata_kernel_json_de_invalid_f9a69d2f_u(t_32.f_1, t_49);
}
}
}
r_91 = r_58;
} else {
let mut t_59: Arc<String>;
let mut t_60: u8;
let mut r_90: Tstrata_types_Result_139d2b3c;
t_59 = k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k15d5f947();
t_60 = __nm_seq(&*{t_32.f_0.clone()}, &*{t_59});
if (t_60) != 0 {
let mut r_71: Tstrata_types_Result_139d2b3c;
{ let __nm_s = t_32.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_71 = k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_kb379de73();
}
_ => {
let mut t_62: Arc<String>;
t_62 = k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k45ebfc48();
r_71 = k_strata_kernel_json_de_invalid_f9a69d2f_u(t_32.f_1, t_62);
}
}
}
r_90 = r_71;
} else {
let mut t_72: Arc<String>;
let mut t_73: u8;
let mut r_89: Tstrata_types_Result_139d2b3c;
t_72 = k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_kd3a7b855();
t_73 = __nm_seq(&*{t_32.f_0.clone()}, &*{t_72});
if (t_73) != 0 {
let mut r_84: Tstrata_types_Result_139d2b3c;
{ let __nm_s = t_32.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_84 = k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k1d1bf9ed();
}
_ => {
let mut t_75: Arc<String>;
t_75 = k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k45ebfc48();
r_84 = k_strata_kernel_json_de_invalid_f9a69d2f_u(t_32.f_1, t_75);
}
}
}
r_89 = r_84;
} else {
let mut t_85: Arc<String>;
let mut t_86: Arc<String>;
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
t_85 = k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k7733d90b();
t_86 = __nm_cat(t_85, &*{t_32.f_0});
t_87 = k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k1cf1ebb7();
t_88 = __nm_cat(t_86, &*{t_87});
r_89 = Tstrata_types_Result_139d2b3c { v: Arc::new(__nm_Tstrata_types_Result_139d2b3c::C1(t_88)) };
}
r_90 = r_89;
}
r_91 = r_90;
}
r_92 = r_91;
}
r_93 = r_92;
} else {
r_93 = k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k46f8aefd();
}
r_94 = r_93;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k1c072374();
r_94 = k_strata_kernel_json_de_invalid_f9a69d2f_u(a0, t_0);
}
}
}
return r_94;
}

fn k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k15d5f947__nm_init() -> Arc<String> {
return Arc::new(String::from("week"));
}

pub fn k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k15d5f947() -> Arc<String> { __nm_konst(6584605473755547140u64, "k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k15d5f947", k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k15d5f947__nm_init) }

fn k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k1c072374__nm_init() -> Arc<String> {
return Arc::new(String::from("string or map"));
}

pub fn k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k1c072374() -> Arc<String> { __nm_konst(10669895979831949440u64, "k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k1c072374", k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k1c072374__nm_init) }

fn k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k1cf1ebb7__nm_init() -> Arc<String> {
return Arc::new(String::from("`, expected one of `hour`, `day`, `week`, `month`"));
}

pub fn k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k1cf1ebb7() -> Arc<String> { __nm_konst(5699700973832622656u64, "k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k1cf1ebb7", k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k1cf1ebb7__nm_init) }

fn k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k1d1bf9ed__nm_init() -> Tstrata_types_Result_139d2b3c {
let mut t_0: Tstrata_types_LedgerPeriod;
t_0 = Tstrata_types_LedgerPeriod { v: Arc::new(__nm_Tstrata_types_LedgerPeriod::C3) };
return Tstrata_types_Result_139d2b3c { v: Arc::new(__nm_Tstrata_types_Result_139d2b3c::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k1d1bf9ed() -> Tstrata_types_Result_139d2b3c { __nm_konst(2607408538756127081u64, "k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k1d1bf9ed", k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k1d1bf9ed__nm_init) }

fn k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k45ebfc48__nm_init() -> Arc<String> {
return Arc::new(String::from("unit"));
}

pub fn k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k45ebfc48() -> Arc<String> { __nm_konst(15080289814723366787u64, "k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k45ebfc48", k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k45ebfc48__nm_init) }

fn k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k46f8aefd__nm_init() -> Tstrata_types_Result_139d2b3c {
return Tstrata_types_Result_139d2b3c { v: Arc::new(__nm_Tstrata_types_Result_139d2b3c::C1(Arc::new(String::from("invalid value: map, expected map with a single key")))) };
}

pub fn k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k46f8aefd() -> Tstrata_types_Result_139d2b3c { __nm_konst(16566294459789795973u64, "k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k46f8aefd", k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k46f8aefd__nm_init) }

fn k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k68663b45__nm_init() -> Arc<String> {
return Arc::new(String::from("hour"));
}

pub fn k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k68663b45() -> Arc<String> { __nm_konst(10574498024326135936u64, "k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k68663b45", k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k68663b45__nm_init) }

fn k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k76a90a5b__nm_init() -> Arc<String> {
return Arc::new(String::from("day"));
}

pub fn k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k76a90a5b() -> Arc<String> { __nm_konst(5930294147297379191u64, "k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k76a90a5b", k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k76a90a5b__nm_init) }

fn k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k7733d90b__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown variant `"));
}

pub fn k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k7733d90b() -> Arc<String> { __nm_konst(7543318091562669692u64, "k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k7733d90b", k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_k7733d90b__nm_init) }

fn k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_ka0073607__nm_init() -> Tstrata_types_Result_139d2b3c {
let mut t_0: Tstrata_types_LedgerPeriod;
t_0 = Tstrata_types_LedgerPeriod { v: Arc::new(__nm_Tstrata_types_LedgerPeriod::C0) };
return Tstrata_types_Result_139d2b3c { v: Arc::new(__nm_Tstrata_types_Result_139d2b3c::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_ka0073607() -> Tstrata_types_Result_139d2b3c { __nm_konst(8362980144140881357u64, "k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_ka0073607", k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_ka0073607__nm_init) }

fn k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_kb379de73__nm_init() -> Tstrata_types_Result_139d2b3c {
let mut t_0: Tstrata_types_LedgerPeriod;
t_0 = Tstrata_types_LedgerPeriod { v: Arc::new(__nm_Tstrata_types_LedgerPeriod::C2) };
return Tstrata_types_Result_139d2b3c { v: Arc::new(__nm_Tstrata_types_Result_139d2b3c::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_kb379de73() -> Tstrata_types_Result_139d2b3c { __nm_konst(2711134228100040378u64, "k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_kb379de73", k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_kb379de73__nm_init) }

fn k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_kb6a9b96a__nm_init() -> Tstrata_types_Result_139d2b3c {
let mut t_0: Tstrata_types_LedgerPeriod;
t_0 = Tstrata_types_LedgerPeriod { v: Arc::new(__nm_Tstrata_types_LedgerPeriod::C1) };
return Tstrata_types_Result_139d2b3c { v: Arc::new(__nm_Tstrata_types_Result_139d2b3c::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_kb6a9b96a() -> Tstrata_types_Result_139d2b3c { __nm_konst(5918741001200089737u64, "k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_kb6a9b96a", k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_kb6a9b96a__nm_init) }

fn k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_kd3a7b855__nm_init() -> Arc<String> {
return Arc::new(String::from("month"));
}

pub fn k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_kd3a7b855() -> Arc<String> { __nm_konst(2851063145300460429u64, "k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_kd3a7b855", k_strata_kernel_json_de_types_LedgerPeriod_f8a77e3e_kd3a7b855__nm_init) }

pub fn k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_549cf52b {
let mut r_125: Tstrata_types_Result_549cf52b;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_125 = k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_49: Tstd_Map_3e2222ea;
v_49 = __f0.clone();
r_125 = k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_o1(v_49);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k8b4ad11c();
r_125 = k_strata_kernel_json_de_invalid_b80df47b_u(a0, t_0);
}
}
}
return r_125;
}

fn k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k0ac40c8e__nm_init() -> Tstrata_types_Result_f137917c {
let mut t_0: Tstd_Option_be921c6a;
t_0 = Tstd_Option_be921c6a { v: Arc::new(__nm_Tstd_Option_be921c6a::C0) };
return Tstrata_types_Result_f137917c { v: Arc::new(__nm_Tstrata_types_Result_f137917c::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k0ac40c8e() -> Tstrata_types_Result_f137917c { __nm_konst(13587203258377333759u64, "k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k0ac40c8e", k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k0ac40c8e__nm_init) }

fn k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k22de597b__nm_init() -> Tstrata_types_Result_b38893e9 {
return Tstrata_types_Result_b38893e9 { v: Arc::new(__nm_Tstrata_types_Result_b38893e9::C1(Arc::new(String::from("invalid length 0, expected struct LedgerPoolDecl with 3 elements")))) };
}

pub fn k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k22de597b() -> Tstrata_types_Result_b38893e9 { __nm_konst(2934189480234885754u64, "k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k22de597b", k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k22de597b__nm_init) }

fn k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k3295bb97__nm_init() -> Arc<String> {
return Arc::new(String::from("pool"));
}

pub fn k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k3295bb97() -> Arc<String> { __nm_konst(2320539757614086497u64, "k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k3295bb97", k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k3295bb97__nm_init) }

fn k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k361358f2__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `description`")))) };
}

pub fn k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k361358f2() -> Tstrata_types_Result_bf59562b { __nm_konst(16584119674094153736u64, "k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k361358f2", k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k361358f2__nm_init) }

fn k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k4c5e4861__nm_init() -> Arc<String> {
return Arc::new(String::from("description"));
}

pub fn k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k4c5e4861() -> Arc<String> { __nm_konst(2441846959485861515u64, "k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k4c5e4861", k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k4c5e4861__nm_init) }

fn k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k6955e6b1__nm_init() -> Tstd_Option_c546955a {
return Tstd_Option_c546955a { v: Arc::new(__nm_Tstd_Option_c546955a::C0) };
}

pub fn k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k6955e6b1() -> Tstd_Option_c546955a { __nm_konst(8699781352685163080u64, "k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k6955e6b1", k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k6955e6b1__nm_init) }

fn k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k797f1817__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k797f1817() -> Arc<String> { __nm_konst(11919279962595656142u64, "k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k797f1817", k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k797f1817__nm_init) }

fn k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k7a94b6b8__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k7a94b6b8() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(13709740492509417493u64, "k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k7a94b6b8", k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k7a94b6b8__nm_init) }

fn k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k7d21c59c__nm_init() -> Tstd_Option_59bed068 {
return Tstd_Option_59bed068 { v: Arc::new(__nm_Tstd_Option_59bed068::C0) };
}

pub fn k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k7d21c59c() -> Tstd_Option_59bed068 { __nm_konst(5890724876462169455u64, "k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k7d21c59c", k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k7d21c59c__nm_init) }

fn k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k8b4ad11c__nm_init() -> Arc<String> {
return Arc::new(String::from("struct LedgerPoolDecl"));
}

pub fn k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k8b4ad11c() -> Arc<String> { __nm_konst(10853439319673425971u64, "k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k8b4ad11c", k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k8b4ad11c__nm_init) }

fn k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k9764db47__nm_init() -> Arc<String> {
return Arc::new(String::from("parent"));
}

pub fn k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k9764db47() -> Arc<String> { __nm_konst(17404872661840220414u64, "k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k9764db47", k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k9764db47__nm_init) }

fn k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_kb6e526c2__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_kb6e526c2() -> Tstd_Option_28373926 { __nm_konst(4345225323461327611u64, "k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_kb6e526c2", k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_kb6e526c2__nm_init) }

fn k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_kbb31db4e__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_kbb31db4e() -> Arc<String> { __nm_konst(14726844229460758779u64, "k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_kbb31db4e", k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_kbb31db4e__nm_init) }

fn k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_kee1287d3__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("invalid length 1, expected struct LedgerPoolDecl with 3 elements")))) };
}

pub fn k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_kee1287d3() -> Tstrata_types_Result_bf59562b { __nm_konst(10967644867816598910u64, "k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_kee1287d3", k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_kee1287d3__nm_init) }

fn k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_kf3d95282__nm_init() -> Tstrata_types_Result_b38893e9 {
return Tstrata_types_Result_b38893e9 { v: Arc::new(__nm_Tstrata_types_Result_b38893e9::C1(Arc::new(String::from("missing field `pool`")))) };
}

pub fn k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_kf3d95282() -> Tstrata_types_Result_b38893e9 { __nm_konst(13453335111420733141u64, "k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_kf3d95282", k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_kf3d95282__nm_init) }

fn k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_kf6057c1a__nm_init() -> Tstd_Option_f2e77094 {
return Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C0) };
}

pub fn k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_kf6057c1a() -> Tstd_Option_f2e77094 { __nm_konst(7386700431949001525u64, "k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_kf6057c1a", k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_kf6057c1a__nm_init) }

pub fn k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_549cf52b {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_b38893e9;
let mut x_15: Tstrata_types_Result_b38893e9;
let mut r_48: Tstrata_types_Result_549cf52b;
let mut r_125: Tstrata_types_Result_549cf52b;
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
__nm_fail("strata.kernel.json.de.types.LedgerPoolDecl", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_types_LedgerPoolNa_975c41be(t_13);
} else {
r_14 = k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k22de597b();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b38893e9::C0(__f0) => {
let mut v_16: Tstrata_types_LedgerPoolName;
let mut t_17: Big;
let mut t_18: u8;
let mut r_22: Tstrata_types_Result_bf59562b;
let mut x_23: Tstrata_types_Result_bf59562b;
let mut r_46: Tstrata_types_Result_549cf52b;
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
__nm_fail("strata.kernel.json.de.types.LedgerPoolDecl", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_21 = v_7[__nm_ix(((__nm_btos(t_19)) as u64))].clone();
r_22 = k_strata_kernel_json_de_str_172dcb3a(t_21);
} else {
r_22 = k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_kee1287d3();
}
x_23 = r_22;
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_24: Arc<String>;
let mut t_25: Big;
let mut t_26: u8;
let mut r_31: Tstrata_types_Result_f137917c;
let mut x_32: Tstrata_types_Result_f137917c;
let mut r_44: Tstrata_types_Result_549cf52b;
v_24 = __f0;
t_25 = Big::S(2i64);
t_26 = __nm_blt(t_25, x_8.clone());
if (t_26) != 0 {
let mut t_27: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_b38893e9>;
let mut t_28: Big;
let mut t_29: Big;
let mut t_30: Tstrata_types_Json;
t_27 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_b38893e9 { k_strata_kernel_json_de_types_LedgerPoolNa_975c41be(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_b38893e9>) };
t_28 = Big::S(2i64);
t_29 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_28.clone(), Big::S(0i64))) | (__nm_ble(t_29, t_28.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.LedgerPoolDecl", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_30 = {v_7}[__nm_ix(((__nm_btos(t_28)) as u64))].clone();
r_31 = k_strata_kernel_json_de_option_1a54a625_u(t_27, t_30);
} else {
r_31 = k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k0ac40c8e();
}
x_32 = r_31;
{ let __nm_s = x_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f137917c::C0(__f0) => {
let mut v_33: Tstd_Option_be921c6a;
let mut t_34: Big;
let mut t_35: u8;
let mut r_42: Tstrata_types_Result_549cf52b;
v_33 = __f0;
t_34 = Big::S(3i64);
t_35 = __nm_blt(t_34, x_8.clone());
if (t_35) != 0 {
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
t_36 = k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k797f1817();
t_37 = __nm_bdec(x_8);
t_38 = __nm_cat(t_36, &*{t_37});
t_39 = k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_kbb31db4e();
t_40 = __nm_cat(t_38, &*{t_39});
r_42 = Tstrata_types_Result_549cf52b { v: Arc::new(__nm_Tstrata_types_Result_549cf52b::C1(t_40)) };
} else {
let mut t_41: Tstrata_types_LedgerPoolDecl;
t_41 = Tstrata_types_LedgerPoolDecl { f_0: v_16, f_1: v_24, f_2: v_33 };
r_42 = Tstrata_types_Result_549cf52b { v: Arc::new(__nm_Tstrata_types_Result_549cf52b::C0(t_41)) };
}
r_44 = r_42;
}
__nm_Tstrata_types_Result_f137917c::C1(__f0) => {
let mut v_43: Arc<String>;
v_43 = __f0;
r_44 = Tstrata_types_Result_549cf52b { v: Arc::new(__nm_Tstrata_types_Result_549cf52b::C1(v_43)) };
}
_ => {
__nm_trap();
}
}
}
r_46 = r_44;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_45: Arc<String>;
v_45 = __f0;
r_46 = Tstrata_types_Result_549cf52b { v: Arc::new(__nm_Tstrata_types_Result_549cf52b::C1(v_45)) };
}
_ => {
__nm_trap();
}
}
}
r_48 = r_46;
}
__nm_Tstrata_types_Result_b38893e9::C1(__f0) => {
let mut v_47: Arc<String>;
v_47 = __f0;
r_48 = Tstrata_types_Result_549cf52b { v: Arc::new(__nm_Tstrata_types_Result_549cf52b::C1(v_47)) };
}
_ => {
__nm_trap();
}
}
}
r_125 = r_48;
return r_125;
}

pub fn k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_o1(mut v_49: Tstd_Map_3e2222ea) -> Tstrata_types_Result_549cf52b {
let mut t_50: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_51: Arc<String>;
let mut t_52: Tstd_Option_3ee93bd4;
let mut r_55: Tstd_Option_59bed068;
let mut x_56: Tstd_Option_59bed068;
let mut t_57: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_58: Arc<String>;
let mut t_59: Tstd_Option_3ee93bd4;
let mut r_62: Tstd_Option_f2e77094;
let mut x_63: Tstd_Option_f2e77094;
let mut t_64: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_65: Arc<String>;
let mut t_66: Tstd_Option_3ee93bd4;
let mut r_70: Tstd_Option_c546955a;
let mut x_71: Tstd_Option_c546955a;
let mut x_72: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_79: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_80: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_87: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_88: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_95: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_96: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_97: Tstd_Option_28373926;
let mut t_98: Tstd_Option_28373926;
let mut t_100: u64;
let mut t_101: u64;
let mut r_124: Tstrata_types_Result_549cf52b;
let mut r_125: Tstrata_types_Result_549cf52b;
t_50 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_51 = k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k3295bb97();
t_52 = k_std_map_get_a108ffd7_u(t_50, v_49.clone(), t_51);
{ let __nm_s = t_52;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_55 = k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k7d21c59c();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_53: Tstrata_types_Json;
let mut t_54: Tstrata_types_Result_b38893e9;
v_53 = __f0;
t_54 = k_strata_kernel_json_de_types_LedgerPoolNa_975c41be(v_53);
r_55 = Tstd_Option_59bed068 { v: Arc::new(__nm_Tstd_Option_59bed068::C1(t_54)) };
}
_ => {
__nm_trap();
}
}
}
x_56 = r_55;
t_57 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_58 = k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k4c5e4861();
t_59 = k_std_map_get_a108ffd7_u(t_57, v_49.clone(), t_58);
{ let __nm_s = t_59;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_62 = k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_kf6057c1a();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_60: Tstrata_types_Json;
let mut t_61: Tstrata_types_Result_bf59562b;
v_60 = __f0;
t_61 = k_strata_kernel_json_de_str_172dcb3a(v_60);
r_62 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_61)) };
}
_ => {
__nm_trap();
}
}
}
x_63 = r_62;
t_64 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_65 = k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k9764db47();
t_66 = k_std_map_get_a108ffd7_u(t_64, v_49, t_65);
{ let __nm_s = t_66;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_70 = k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k6955e6b1();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_67: Tstrata_types_Json;
let mut t_68: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_b38893e9>;
let mut t_69: Tstrata_types_Result_f137917c;
v_67 = __f0;
t_68 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_b38893e9 { k_strata_kernel_json_de_types_LedgerPoolNa_975c41be(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_b38893e9>) };
t_69 = k_strata_kernel_json_de_option_1a54a625_u(t_68, v_67);
r_70 = Tstd_Option_c546955a { v: Arc::new(__nm_Tstd_Option_c546955a::C1(t_69)) };
}
_ => {
__nm_trap();
}
}
}
x_71 = r_70;
x_72 = k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k7a94b6b8();
{ let __nm_s = x_56.clone();
match &*__nm_s.v {
__nm_Tstd_Option_59bed068::C0 => {
r_79 = x_72;
}
__nm_Tstd_Option_59bed068::C1(__f0) => {
let mut v_73: Tstrata_types_Result_b38893e9;
let mut r_78: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_73 = __f0.clone();
{ let __nm_s = v_73;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b38893e9::C0(__f0) => {
r_78 = x_72;
}
__nm_Tstrata_types_Result_b38893e9::C1(__f0) => {
let mut v_75: Arc<String>;
let mut t_76: Arc<String>;
let mut t_77: Tstd_Tuple2_c93ae201;
v_75 = __f0;
t_76 = k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k3295bb97();
t_77 = Tstd_Tuple2_c93ae201 { f_0: t_76, f_1: v_75 };
r_78 = { let mut __t = x_72; let __v = t_77; __nm_push("strata.kernel.json.de.types.LedgerPoolDecl", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_79 = r_78;
}
_ => {
__nm_trap();
}
}
}
x_80 = r_79;
{ let __nm_s = x_63.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_87 = x_80;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_81: Tstrata_types_Result_bf59562b;
let mut r_86: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_81 = __f0.clone();
{ let __nm_s = v_81;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_86 = x_80;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_83: Arc<String>;
let mut t_84: Arc<String>;
let mut t_85: Tstd_Tuple2_c93ae201;
v_83 = __f0;
t_84 = k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k4c5e4861();
t_85 = Tstd_Tuple2_c93ae201 { f_0: t_84, f_1: v_83 };
r_86 = { let mut __t = x_80; let __v = t_85; __nm_push("strata.kernel.json.de.types.LedgerPoolDecl", &mut __t, __v); __t };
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
{ let __nm_s = x_71.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c546955a::C0 => {
r_95 = x_88;
}
__nm_Tstd_Option_c546955a::C1(__f0) => {
let mut v_89: Tstrata_types_Result_f137917c;
let mut r_94: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_89 = __f0.clone();
{ let __nm_s = v_89;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f137917c::C0(__f0) => {
r_94 = x_88;
}
__nm_Tstrata_types_Result_f137917c::C1(__f0) => {
let mut v_91: Arc<String>;
let mut t_92: Arc<String>;
let mut t_93: Tstd_Tuple2_c93ae201;
v_91 = __f0;
t_92 = k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k9764db47();
t_93 = Tstd_Tuple2_c93ae201 { f_0: t_92, f_1: v_91 };
r_94 = { let mut __t = x_88; let __v = t_93; __nm_push("strata.kernel.json.de.types.LedgerPoolDecl", &mut __t, __v); __t };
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
t_97 = k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_kb6e526c2();
t_98 = t_97;
t_100 = 0u64;
t_101 = (x_96.len() as u64);
'l_L_102: loop {
__nm_tick("strata.kernel.json.de.types.LedgerPoolDecl");
let mut t_99: Tstd_Tuple2_c93ae201;
let mut r_106: Tstd_Option_28373926;
if ((((t_100) >= (t_101)) as u8)) != 0 {
break 'l_L_102;
} else {
}
t_99 = x_96[__nm_ix(t_100)].clone();
{ let __nm_s = t_98.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_106 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_99)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_103: Tstd_Tuple2_c93ae201;
let mut t_104: u8;
let mut r_105: Tstd_Option_28373926;
v_103 = __f0.clone();
t_104 = __nm_slt(&*{t_99.f_0.clone()}, &*{v_103.f_0});
if (t_104) != 0 {
r_105 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_99)) };
} else {
r_105 = t_98;
}
r_106 = r_105;
}
_ => {
__nm_trap();
}
}
}
t_98 = r_106;
t_100 = (t_100).wrapping_add(1u64);
}
{ let __nm_s = t_98;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_108: Tstrata_types_Result_b38893e9;
let mut r_122: Tstrata_types_Result_549cf52b;
{ let __nm_s = x_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_59bed068::C0 => {
r_108 = k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_kf3d95282();
}
__nm_Tstd_Option_59bed068::C1(__f0) => {
let mut v_107: Tstrata_types_Result_b38893e9;
v_107 = __f0;
r_108 = v_107;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_108;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b38893e9::C0(__f0) => {
let mut v_109: Tstrata_types_LedgerPoolName;
let mut r_111: Tstrata_types_Result_bf59562b;
let mut r_120: Tstrata_types_Result_549cf52b;
v_109 = __f0;
{ let __nm_s = x_63;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_111 = k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k361358f2();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_110: Tstrata_types_Result_bf59562b;
v_110 = __f0;
r_111 = v_110;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_111;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_112: Arc<String>;
let mut r_114: Tstrata_types_Result_f137917c;
let mut r_118: Tstrata_types_Result_549cf52b;
v_112 = __f0;
{ let __nm_s = x_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c546955a::C0 => {
r_114 = k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08_k0ac40c8e();
}
__nm_Tstd_Option_c546955a::C1(__f0) => {
let mut v_113: Tstrata_types_Result_f137917c;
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
__nm_Tstrata_types_Result_f137917c::C0(__f0) => {
let mut v_115: Tstd_Option_be921c6a;
let mut t_116: Tstrata_types_LedgerPoolDecl;
v_115 = __f0;
t_116 = Tstrata_types_LedgerPoolDecl { f_0: v_109, f_1: v_112, f_2: v_115 };
r_118 = Tstrata_types_Result_549cf52b { v: Arc::new(__nm_Tstrata_types_Result_549cf52b::C0(t_116)) };
}
__nm_Tstrata_types_Result_f137917c::C1(__f0) => {
let mut v_117: Arc<String>;
v_117 = __f0;
r_118 = Tstrata_types_Result_549cf52b { v: Arc::new(__nm_Tstrata_types_Result_549cf52b::C1(v_117)) };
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
r_120 = Tstrata_types_Result_549cf52b { v: Arc::new(__nm_Tstrata_types_Result_549cf52b::C1(v_119)) };
}
_ => {
__nm_trap();
}
}
}
r_122 = r_120;
}
__nm_Tstrata_types_Result_b38893e9::C1(__f0) => {
let mut v_121: Arc<String>;
v_121 = __f0;
r_122 = Tstrata_types_Result_549cf52b { v: Arc::new(__nm_Tstrata_types_Result_549cf52b::C1(v_121)) };
}
_ => {
__nm_trap();
}
}
}
r_124 = r_122;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_123: Tstd_Tuple2_c93ae201;
v_123 = __f0;
r_124 = Tstrata_types_Result_549cf52b { v: Arc::new(__nm_Tstrata_types_Result_549cf52b::C1(v_123.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_125 = r_124;
return r_125;
}

pub fn k_strata_kernel_json_de_types_LedgerPoolNa_975c41be(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_b38893e9 {
let mut t_0: Tstrata_types_Result_bf59562b;
let mut r_14: Tstrata_types_Result_b38893e9;
t_0 = k_strata_kernel_json_de_str_172dcb3a(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_1: Arc<String>;
let mut t_2: Tstrata_types_Result_6fd7a52f;
let mut r_12: Tstrata_types_Result_b38893e9;
v_1 = __f0;
t_2 = k_strata_kernel_model_LedgerPoolName_new_6ca8aa04(v_1);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6fd7a52f::C0(__f0) => {
let mut v_3: Tstrata_types_LedgerPoolName;
v_3 = __f0;
r_12 = Tstrata_types_Result_b38893e9 { v: Arc::new(__nm_Tstrata_types_Result_b38893e9::C0(v_3)) };
}
__nm_Tstrata_types_Result_6fd7a52f::C1(__f0) => {
let mut v_4: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
v_4 = __f0;
t_5 = k_strata_kernel_json_de_types_LedgerPoolNa_975c41be_k35a21f6f();
t_6 = __nm_cat(t_5, &*{v_4.f_0});
t_7 = k_strata_kernel_json_de_types_LedgerPoolNa_975c41be_k8da3c58b();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = __nm_cat(t_8, &*{v_4.f_1});
t_10 = k_strata_kernel_json_de_types_LedgerPoolNa_975c41be_k143b6b06();
t_11 = __nm_cat(t_9, &*{t_10});
r_12 = Tstrata_types_Result_b38893e9 { v: Arc::new(__nm_Tstrata_types_Result_b38893e9::C1(t_11)) };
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
r_14 = Tstrata_types_Result_b38893e9 { v: Arc::new(__nm_Tstrata_types_Result_b38893e9::C1(v_13)) };
}
_ => {
__nm_trap();
}
}
}
return r_14;
}

fn k_strata_kernel_json_de_types_LedgerPoolNa_975c41be_k143b6b06__nm_init() -> Arc<String> {
return Arc::new(String::from(" constraint"));
}

pub fn k_strata_kernel_json_de_types_LedgerPoolNa_975c41be_k143b6b06() -> Arc<String> { __nm_konst(13515646813492357411u64, "k_strata_kernel_json_de_types_LedgerPoolNa_975c41be_k143b6b06", k_strata_kernel_json_de_types_LedgerPoolNa_975c41be_k143b6b06__nm_init) }

fn k_strata_kernel_json_de_types_LedgerPoolNa_975c41be_k35a21f6f__nm_init() -> Arc<String> {
return Arc::new(String::from("a value of type "));
}

pub fn k_strata_kernel_json_de_types_LedgerPoolNa_975c41be_k35a21f6f() -> Arc<String> { __nm_konst(1928814885454324261u64, "k_strata_kernel_json_de_types_LedgerPoolNa_975c41be_k35a21f6f", k_strata_kernel_json_de_types_LedgerPoolNa_975c41be_k35a21f6f__nm_init) }

fn k_strata_kernel_json_de_types_LedgerPoolNa_975c41be_k8da3c58b__nm_init() -> Arc<String> {
return Arc::new(String::from(" breaks its "));
}

pub fn k_strata_kernel_json_de_types_LedgerPoolNa_975c41be_k8da3c58b() -> Arc<String> { __nm_konst(6789756932906178889u64, "k_strata_kernel_json_de_types_LedgerPoolNa_975c41be_k8da3c58b", k_strata_kernel_json_de_types_LedgerPoolNa_975c41be_k8da3c58b__nm_init) }

pub fn k_strata_kernel_json_de_types_LedgerScope_66a39747(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_945d017b {
let mut t_0: Tstrata_types_Result_bf59562b;
let mut r_14: Tstrata_types_Result_945d017b;
t_0 = k_strata_kernel_json_de_str_172dcb3a(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_1: Arc<String>;
let mut t_2: Tstrata_types_Result_58c12546;
let mut r_12: Tstrata_types_Result_945d017b;
v_1 = __f0;
t_2 = k_strata_kernel_model_LedgerScope_new_ffa48cef(v_1);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_58c12546::C0(__f0) => {
let mut v_3: Tstrata_types_LedgerScope;
v_3 = __f0;
r_12 = Tstrata_types_Result_945d017b { v: Arc::new(__nm_Tstrata_types_Result_945d017b::C0(v_3)) };
}
__nm_Tstrata_types_Result_58c12546::C1(__f0) => {
let mut v_4: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
v_4 = __f0;
t_5 = k_strata_kernel_json_de_types_LedgerScope_66a39747_kaa22f1db();
t_6 = __nm_cat(t_5, &*{v_4.f_0});
t_7 = k_strata_kernel_json_de_types_LedgerScope_66a39747_kc9ebea1b();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = __nm_cat(t_8, &*{v_4.f_1});
t_10 = k_strata_kernel_json_de_types_LedgerScope_66a39747_k70889e8c();
t_11 = __nm_cat(t_9, &*{t_10});
r_12 = Tstrata_types_Result_945d017b { v: Arc::new(__nm_Tstrata_types_Result_945d017b::C1(t_11)) };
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
r_14 = Tstrata_types_Result_945d017b { v: Arc::new(__nm_Tstrata_types_Result_945d017b::C1(v_13)) };
}
_ => {
__nm_trap();
}
}
}
return r_14;
}

fn k_strata_kernel_json_de_types_LedgerScope_66a39747_k70889e8c__nm_init() -> Arc<String> {
return Arc::new(String::from(" constraint"));
}

pub fn k_strata_kernel_json_de_types_LedgerScope_66a39747_k70889e8c() -> Arc<String> { __nm_konst(2236568700247822578u64, "k_strata_kernel_json_de_types_LedgerScope_66a39747_k70889e8c", k_strata_kernel_json_de_types_LedgerScope_66a39747_k70889e8c__nm_init) }

fn k_strata_kernel_json_de_types_LedgerScope_66a39747_kaa22f1db__nm_init() -> Arc<String> {
return Arc::new(String::from("a value of type "));
}

pub fn k_strata_kernel_json_de_types_LedgerScope_66a39747_kaa22f1db() -> Arc<String> { __nm_konst(35587776909601970u64, "k_strata_kernel_json_de_types_LedgerScope_66a39747_kaa22f1db", k_strata_kernel_json_de_types_LedgerScope_66a39747_kaa22f1db__nm_init) }

fn k_strata_kernel_json_de_types_LedgerScope_66a39747_kc9ebea1b__nm_init() -> Arc<String> {
return Arc::new(String::from(" breaks its "));
}

pub fn k_strata_kernel_json_de_types_LedgerScope_66a39747_kc9ebea1b() -> Arc<String> { __nm_konst(10748932461445162035u64, "k_strata_kernel_json_de_types_LedgerScope_66a39747_kc9ebea1b", k_strata_kernel_json_de_types_LedgerScope_66a39747_kc9ebea1b__nm_init) }

pub fn k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_6b6037c7 {
let mut r_97: Tstrata_types_Result_6b6037c7;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_97 = k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_40: Tstd_Map_3e2222ea;
v_40 = __f0.clone();
r_97 = k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_o1(v_40);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_kdad84996();
r_97 = k_strata_kernel_json_de_invalid_78df5ee5_u(a0, t_0);
}
}
}
return r_97;
}

fn k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_k043cac0c__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_k043cac0c() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(10225638406885972780u64, "k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_k043cac0c", k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_k043cac0c__nm_init) }

fn k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_k0d50f554__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_k0d50f554() -> Arc<String> { __nm_konst(11169038971556836666u64, "k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_k0d50f554", k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_k0d50f554__nm_init) }

fn k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_k1fc63457__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_k1fc63457() -> Arc<String> { __nm_konst(13842291563722116278u64, "k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_k1fc63457", k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_k1fc63457__nm_init) }

fn k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_k535592db__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_k535592db() -> Tstd_Option_28373926 { __nm_konst(17074508525138960553u64, "k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_k535592db", k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_k535592db__nm_init) }

fn k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_k6ed7ad10__nm_init() -> Tstd_Option_39ee0d31 {
return Tstd_Option_39ee0d31 { v: Arc::new(__nm_Tstd_Option_39ee0d31::C0) };
}

pub fn k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_k6ed7ad10() -> Tstd_Option_39ee0d31 { __nm_konst(9889450821115653278u64, "k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_k6ed7ad10", k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_k6ed7ad10__nm_init) }

fn k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_kce8ff291__nm_init() -> Arc<String> {
return Arc::new(String::from("max"));
}

pub fn k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_kce8ff291() -> Arc<String> { __nm_konst(8970836832137286431u64, "k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_kce8ff291", k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_kce8ff291__nm_init) }

fn k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_kdad84996__nm_init() -> Arc<String> {
return Arc::new(String::from("struct LedgerTransferLimits"));
}

pub fn k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_kdad84996() -> Arc<String> { __nm_konst(9515082110751151054u64, "k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_kdad84996", k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_kdad84996__nm_init) }

fn k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_ke1162a2f__nm_init() -> Arc<String> {
return Arc::new(String::from("min"));
}

pub fn k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_ke1162a2f() -> Arc<String> { __nm_konst(11233770904908010370u64, "k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_ke1162a2f", k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_ke1162a2f__nm_init) }

fn k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_kfdec7bdf__nm_init() -> Tstrata_types_Result_379ec266 {
let mut t_0: Tstd_Option_04403683;
t_0 = Tstd_Option_04403683 { v: Arc::new(__nm_Tstd_Option_04403683::C0) };
return Tstrata_types_Result_379ec266 { v: Arc::new(__nm_Tstrata_types_Result_379ec266::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_kfdec7bdf() -> Tstrata_types_Result_379ec266 { __nm_konst(14674671016047097486u64, "k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_kfdec7bdf", k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_kfdec7bdf__nm_init) }

pub fn k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_6b6037c7 {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_15: Tstrata_types_Result_379ec266;
let mut x_16: Tstrata_types_Result_379ec266;
let mut r_39: Tstrata_types_Result_6b6037c7;
let mut r_97: Tstrata_types_Result_6b6037c7;
x_8 = __nm_bofu((((v_7.len() as u64)) as u128));
t_9 = Big::S(0i64);
t_10 = __nm_blt(t_9, x_8.clone());
if (t_10) != 0 {
let mut t_11: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_d2a36271>;
let mut t_12: Big;
let mut t_13: Big;
let mut t_14: Tstrata_types_Json;
t_11 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_d2a36271 { k_strata_kernel_json_de_types_LedgerAmount_f7889eb9(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_d2a36271>) };
t_12 = Big::S(0i64);
t_13 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_12.clone(), Big::S(0i64))) | (__nm_ble(t_13, t_12.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.LedgerTransferLimits", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_14 = v_7[__nm_ix(((__nm_btos(t_12)) as u64))].clone();
r_15 = k_strata_kernel_json_de_option_efb982ab_u(t_11, t_14);
} else {
r_15 = k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_kfdec7bdf();
}
x_16 = r_15;
{ let __nm_s = x_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_379ec266::C0(__f0) => {
let mut v_17: Tstd_Option_04403683;
let mut t_18: Big;
let mut t_19: u8;
let mut r_24: Tstrata_types_Result_379ec266;
let mut x_25: Tstrata_types_Result_379ec266;
let mut r_37: Tstrata_types_Result_6b6037c7;
v_17 = __f0;
t_18 = Big::S(1i64);
t_19 = __nm_blt(t_18, x_8.clone());
if (t_19) != 0 {
let mut t_20: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_d2a36271>;
let mut t_21: Big;
let mut t_22: Big;
let mut t_23: Tstrata_types_Json;
t_20 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_d2a36271 { k_strata_kernel_json_de_types_LedgerAmount_f7889eb9(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_d2a36271>) };
t_21 = Big::S(1i64);
t_22 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_21.clone(), Big::S(0i64))) | (__nm_ble(t_22, t_21.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.LedgerTransferLimits", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_23 = {v_7}[__nm_ix(((__nm_btos(t_21)) as u64))].clone();
r_24 = k_strata_kernel_json_de_option_efb982ab_u(t_20, t_23);
} else {
r_24 = k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_kfdec7bdf();
}
x_25 = r_24;
{ let __nm_s = x_25;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_379ec266::C0(__f0) => {
let mut v_26: Tstd_Option_04403683;
let mut t_27: Big;
let mut t_28: u8;
let mut r_35: Tstrata_types_Result_6b6037c7;
v_26 = __f0;
t_27 = Big::S(2i64);
t_28 = __nm_blt(t_27, x_8.clone());
if (t_28) != 0 {
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
t_29 = k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_k0d50f554();
t_30 = __nm_bdec(x_8);
t_31 = __nm_cat(t_29, &*{t_30});
t_32 = k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_k1fc63457();
t_33 = __nm_cat(t_31, &*{t_32});
r_35 = Tstrata_types_Result_6b6037c7 { v: Arc::new(__nm_Tstrata_types_Result_6b6037c7::C1(t_33)) };
} else {
let mut t_34: Tstrata_types_LedgerTransferLimits;
t_34 = Tstrata_types_LedgerTransferLimits { f_0: v_17, f_1: v_26 };
r_35 = Tstrata_types_Result_6b6037c7 { v: Arc::new(__nm_Tstrata_types_Result_6b6037c7::C0(t_34)) };
}
r_37 = r_35;
}
__nm_Tstrata_types_Result_379ec266::C1(__f0) => {
let mut v_36: Arc<String>;
v_36 = __f0;
r_37 = Tstrata_types_Result_6b6037c7 { v: Arc::new(__nm_Tstrata_types_Result_6b6037c7::C1(v_36)) };
}
_ => {
__nm_trap();
}
}
}
r_39 = r_37;
}
__nm_Tstrata_types_Result_379ec266::C1(__f0) => {
let mut v_38: Arc<String>;
v_38 = __f0;
r_39 = Tstrata_types_Result_6b6037c7 { v: Arc::new(__nm_Tstrata_types_Result_6b6037c7::C1(v_38)) };
}
_ => {
__nm_trap();
}
}
}
r_97 = r_39;
return r_97;
}

pub fn k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_o1(mut v_40: Tstd_Map_3e2222ea) -> Tstrata_types_Result_6b6037c7 {
let mut t_41: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_42: Arc<String>;
let mut t_43: Tstd_Option_3ee93bd4;
let mut r_47: Tstd_Option_39ee0d31;
let mut x_48: Tstd_Option_39ee0d31;
let mut t_49: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_50: Arc<String>;
let mut t_51: Tstd_Option_3ee93bd4;
let mut r_55: Tstd_Option_39ee0d31;
let mut x_56: Tstd_Option_39ee0d31;
let mut x_57: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_64: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_65: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_72: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_73: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_74: Tstd_Option_28373926;
let mut t_75: Tstd_Option_28373926;
let mut t_77: u64;
let mut t_78: u64;
let mut r_96: Tstrata_types_Result_6b6037c7;
let mut r_97: Tstrata_types_Result_6b6037c7;
t_41 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_42 = k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_ke1162a2f();
t_43 = k_std_map_get_a108ffd7_u(t_41, v_40.clone(), t_42);
{ let __nm_s = t_43;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_47 = k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_k6ed7ad10();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_44: Tstrata_types_Json;
let mut t_45: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_d2a36271>;
let mut t_46: Tstrata_types_Result_379ec266;
v_44 = __f0;
t_45 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_d2a36271 { k_strata_kernel_json_de_types_LedgerAmount_f7889eb9(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_d2a36271>) };
t_46 = k_strata_kernel_json_de_option_efb982ab_u(t_45, v_44);
r_47 = Tstd_Option_39ee0d31 { v: Arc::new(__nm_Tstd_Option_39ee0d31::C1(t_46)) };
}
_ => {
__nm_trap();
}
}
}
x_48 = r_47;
t_49 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_50 = k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_kce8ff291();
t_51 = k_std_map_get_a108ffd7_u(t_49, v_40, t_50);
{ let __nm_s = t_51;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_55 = k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_k6ed7ad10();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_52: Tstrata_types_Json;
let mut t_53: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_d2a36271>;
let mut t_54: Tstrata_types_Result_379ec266;
v_52 = __f0;
t_53 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_d2a36271 { k_strata_kernel_json_de_types_LedgerAmount_f7889eb9(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_d2a36271>) };
t_54 = k_strata_kernel_json_de_option_efb982ab_u(t_53, v_52);
r_55 = Tstd_Option_39ee0d31 { v: Arc::new(__nm_Tstd_Option_39ee0d31::C1(t_54)) };
}
_ => {
__nm_trap();
}
}
}
x_56 = r_55;
x_57 = k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_k043cac0c();
{ let __nm_s = x_48.clone();
match &*__nm_s.v {
__nm_Tstd_Option_39ee0d31::C0 => {
r_64 = x_57;
}
__nm_Tstd_Option_39ee0d31::C1(__f0) => {
let mut v_58: Tstrata_types_Result_379ec266;
let mut r_63: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_58 = __f0.clone();
{ let __nm_s = v_58;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_379ec266::C0(__f0) => {
r_63 = x_57;
}
__nm_Tstrata_types_Result_379ec266::C1(__f0) => {
let mut v_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Tstd_Tuple2_c93ae201;
v_60 = __f0;
t_61 = k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_ke1162a2f();
t_62 = Tstd_Tuple2_c93ae201 { f_0: t_61, f_1: v_60 };
r_63 = { let mut __t = x_57; let __v = t_62; __nm_push("strata.kernel.json.de.types.LedgerTransferLimits", &mut __t, __v); __t };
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
__nm_Tstd_Option_39ee0d31::C0 => {
r_72 = x_65;
}
__nm_Tstd_Option_39ee0d31::C1(__f0) => {
let mut v_66: Tstrata_types_Result_379ec266;
let mut r_71: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_66 = __f0.clone();
{ let __nm_s = v_66;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_379ec266::C0(__f0) => {
r_71 = x_65;
}
__nm_Tstrata_types_Result_379ec266::C1(__f0) => {
let mut v_68: Arc<String>;
let mut t_69: Arc<String>;
let mut t_70: Tstd_Tuple2_c93ae201;
v_68 = __f0;
t_69 = k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_kce8ff291();
t_70 = Tstd_Tuple2_c93ae201 { f_0: t_69, f_1: v_68 };
r_71 = { let mut __t = x_65; let __v = t_70; __nm_push("strata.kernel.json.de.types.LedgerTransferLimits", &mut __t, __v); __t };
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
t_74 = k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_k535592db();
t_75 = t_74;
t_77 = 0u64;
t_78 = (x_73.len() as u64);
'l_L_79: loop {
__nm_tick("strata.kernel.json.de.types.LedgerTransferLimits");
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
let mut r_85: Tstrata_types_Result_379ec266;
let mut r_94: Tstrata_types_Result_6b6037c7;
{ let __nm_s = x_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_39ee0d31::C0 => {
r_85 = k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_kfdec7bdf();
}
__nm_Tstd_Option_39ee0d31::C1(__f0) => {
let mut v_84: Tstrata_types_Result_379ec266;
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
__nm_Tstrata_types_Result_379ec266::C0(__f0) => {
let mut v_86: Tstd_Option_04403683;
let mut r_88: Tstrata_types_Result_379ec266;
let mut r_92: Tstrata_types_Result_6b6037c7;
v_86 = __f0;
{ let __nm_s = x_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_39ee0d31::C0 => {
r_88 = k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f_kfdec7bdf();
}
__nm_Tstd_Option_39ee0d31::C1(__f0) => {
let mut v_87: Tstrata_types_Result_379ec266;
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
__nm_Tstrata_types_Result_379ec266::C0(__f0) => {
let mut v_89: Tstd_Option_04403683;
let mut t_90: Tstrata_types_LedgerTransferLimits;
v_89 = __f0;
t_90 = Tstrata_types_LedgerTransferLimits { f_0: v_86, f_1: v_89 };
r_92 = Tstrata_types_Result_6b6037c7 { v: Arc::new(__nm_Tstrata_types_Result_6b6037c7::C0(t_90)) };
}
__nm_Tstrata_types_Result_379ec266::C1(__f0) => {
let mut v_91: Arc<String>;
v_91 = __f0;
r_92 = Tstrata_types_Result_6b6037c7 { v: Arc::new(__nm_Tstrata_types_Result_6b6037c7::C1(v_91)) };
}
_ => {
__nm_trap();
}
}
}
r_94 = r_92;
}
__nm_Tstrata_types_Result_379ec266::C1(__f0) => {
let mut v_93: Arc<String>;
v_93 = __f0;
r_94 = Tstrata_types_Result_6b6037c7 { v: Arc::new(__nm_Tstrata_types_Result_6b6037c7::C1(v_93)) };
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
r_96 = Tstrata_types_Result_6b6037c7 { v: Arc::new(__nm_Tstrata_types_Result_6b6037c7::C1(v_95.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_97 = r_96;
return r_97;
}

pub fn k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_0c3b7cdf {
let mut r_157: Tstrata_types_Result_0c3b7cdf;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_157 = k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_60: Tstd_Map_3e2222ea;
v_60 = __f0.clone();
r_157 = k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_o1(v_60);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k7ec2b2bc();
r_157 = k_strata_kernel_json_de_invalid_6810aeeb_u(a0, t_0);
}
}
}
return r_157;
}

fn k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k00377779__nm_init() -> Arc<String> {
return Arc::new(String::from("unit"));
}

pub fn k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k00377779() -> Arc<String> { __nm_konst(14710840953267852549u64, "k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k00377779", k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k00377779__nm_init) }

fn k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k11d010de__nm_init() -> Tstd_Option_246c9930 {
return Tstd_Option_246c9930 { v: Arc::new(__nm_Tstd_Option_246c9930::C0) };
}

pub fn k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k11d010de() -> Tstd_Option_246c9930 { __nm_konst(15718392197130568760u64, "k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k11d010de", k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k11d010de__nm_init) }

fn k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k189154a5__nm_init() -> Tstrata_types_Result_ba2990c1 {
let mut t_0: Tstd_Option_28ed1865;
t_0 = Tstd_Option_28ed1865 { v: Arc::new(__nm_Tstd_Option_28ed1865::C0) };
return Tstrata_types_Result_ba2990c1 { v: Arc::new(__nm_Tstrata_types_Result_ba2990c1::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k189154a5() -> Tstrata_types_Result_ba2990c1 { __nm_konst(3839025800996773808u64, "k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k189154a5", k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k189154a5__nm_init) }

fn k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k28629d4c__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("invalid length 1, expected struct LedgerUnitDecl with 4 elements")))) };
}

pub fn k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k28629d4c() -> Tstrata_types_Result_bf59562b { __nm_konst(9654601076549681423u64, "k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k28629d4c", k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k28629d4c__nm_init) }

fn k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k2a545b98__nm_init() -> Tstrata_types_Result_142d2a70 {
return Tstrata_types_Result_142d2a70 { v: Arc::new(__nm_Tstrata_types_Result_142d2a70::C1(Arc::new(String::from("missing field `unit`")))) };
}

pub fn k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k2a545b98() -> Tstrata_types_Result_142d2a70 { __nm_konst(8658305365734310077u64, "k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k2a545b98", k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k2a545b98__nm_init) }

fn k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k40f3ec70__nm_init() -> Arc<String> {
return Arc::new(String::from("transfer"));
}

pub fn k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k40f3ec70() -> Arc<String> { __nm_konst(8007387180603672251u64, "k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k40f3ec70", k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k40f3ec70__nm_init) }

fn k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k4a6b1c5b__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k4a6b1c5b() -> Arc<String> { __nm_konst(3081539559357538042u64, "k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k4a6b1c5b", k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k4a6b1c5b__nm_init) }

fn k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k4f24766a__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `description`")))) };
}

pub fn k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k4f24766a() -> Tstrata_types_Result_bf59562b { __nm_konst(15339324069570817980u64, "k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k4f24766a", k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k4f24766a__nm_init) }

fn k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k53550b6b__nm_init() -> Tstd_Option_4f463e53 {
return Tstd_Option_4f463e53 { v: Arc::new(__nm_Tstd_Option_4f463e53::C0) };
}

pub fn k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k53550b6b() -> Tstd_Option_4f463e53 { __nm_konst(9187082941901153269u64, "k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k53550b6b", k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k53550b6b__nm_init) }

fn k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k65ffd6a8__nm_init() -> Arc<String> {
return Arc::new(String::from("description"));
}

pub fn k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k65ffd6a8() -> Arc<String> { __nm_konst(2793335121507169362u64, "k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k65ffd6a8", k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k65ffd6a8__nm_init) }

fn k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k69a3848a__nm_init() -> Tstd_Option_a143a82c {
return Tstd_Option_a143a82c { v: Arc::new(__nm_Tstd_Option_a143a82c::C0) };
}

pub fn k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k69a3848a() -> Tstd_Option_a143a82c { __nm_konst(5430661801284583802u64, "k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k69a3848a", k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k69a3848a__nm_init) }

fn k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k69b41636__nm_init() -> Tstrata_types_Result_9dc8eb30 {
let mut t_0: Tstd_Option_eb0c804e;
t_0 = Tstd_Option_eb0c804e { v: Arc::new(__nm_Tstd_Option_eb0c804e::C0) };
return Tstrata_types_Result_9dc8eb30 { v: Arc::new(__nm_Tstrata_types_Result_9dc8eb30::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k69b41636() -> Tstrata_types_Result_9dc8eb30 { __nm_konst(13998023132213775016u64, "k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k69b41636", k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k69b41636__nm_init) }

fn k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k70649fe3__nm_init() -> Arc<String> {
return Arc::new(String::from("expiry"));
}

pub fn k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k70649fe3() -> Arc<String> { __nm_konst(3527167627632536390u64, "k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k70649fe3", k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k70649fe3__nm_init) }

fn k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k7ec2b2bc__nm_init() -> Arc<String> {
return Arc::new(String::from("struct LedgerUnitDecl"));
}

pub fn k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k7ec2b2bc() -> Arc<String> { __nm_konst(1894087313642937877u64, "k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k7ec2b2bc", k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k7ec2b2bc__nm_init) }

fn k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k938908be__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k938908be() -> Arc<String> { __nm_konst(3677465666691494349u64, "k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k938908be", k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k938908be__nm_init) }

fn k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_kbe8b4ada__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_kbe8b4ada() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(3467339883927783351u64, "k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_kbe8b4ada", k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_kbe8b4ada__nm_init) }

fn k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_kc14d25a4__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_kc14d25a4() -> Tstd_Option_28373926 { __nm_konst(14368318979607733517u64, "k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_kc14d25a4", k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_kc14d25a4__nm_init) }

fn k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_kcc79e9cb__nm_init() -> Tstrata_types_Result_142d2a70 {
return Tstrata_types_Result_142d2a70 { v: Arc::new(__nm_Tstrata_types_Result_142d2a70::C1(Arc::new(String::from("invalid length 0, expected struct LedgerUnitDecl with 4 elements")))) };
}

pub fn k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_kcc79e9cb() -> Tstrata_types_Result_142d2a70 { __nm_konst(1125835405268406736u64, "k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_kcc79e9cb", k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_kcc79e9cb__nm_init) }

fn k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_kdf2a3349__nm_init() -> Tstd_Option_f2e77094 {
return Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C0) };
}

pub fn k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_kdf2a3349() -> Tstd_Option_f2e77094 { __nm_konst(8412794891101181795u64, "k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_kdf2a3349", k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_kdf2a3349__nm_init) }

pub fn k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_0c3b7cdf {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_142d2a70;
let mut x_15: Tstrata_types_Result_142d2a70;
let mut r_59: Tstrata_types_Result_0c3b7cdf;
let mut r_157: Tstrata_types_Result_0c3b7cdf;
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
__nm_fail("strata.kernel.json.de.types.LedgerUnitDecl", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_types_LedgerUnit_ed5ae112(t_13);
} else {
r_14 = k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_kcc79e9cb();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_142d2a70::C0(__f0) => {
let mut v_16: Tstrata_types_LedgerUnit;
let mut t_17: Big;
let mut t_18: u8;
let mut r_22: Tstrata_types_Result_bf59562b;
let mut x_23: Tstrata_types_Result_bf59562b;
let mut r_57: Tstrata_types_Result_0c3b7cdf;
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
__nm_fail("strata.kernel.json.de.types.LedgerUnitDecl", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_21 = v_7[__nm_ix(((__nm_btos(t_19)) as u64))].clone();
r_22 = k_strata_kernel_json_de_str_172dcb3a(t_21);
} else {
r_22 = k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k28629d4c();
}
x_23 = r_22;
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_24: Arc<String>;
let mut t_25: Big;
let mut t_26: u8;
let mut r_31: Tstrata_types_Result_ba2990c1;
let mut x_32: Tstrata_types_Result_ba2990c1;
let mut r_55: Tstrata_types_Result_0c3b7cdf;
v_24 = __f0;
t_25 = Big::S(2i64);
t_26 = __nm_blt(t_25, x_8.clone());
if (t_26) != 0 {
let mut t_27: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_148ccb94>;
let mut t_28: Big;
let mut t_29: Big;
let mut t_30: Tstrata_types_Json;
t_27 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_148ccb94 { k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_148ccb94>) };
t_28 = Big::S(2i64);
t_29 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_28.clone(), Big::S(0i64))) | (__nm_ble(t_29, t_28.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.LedgerUnitDecl", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_30 = v_7[__nm_ix(((__nm_btos(t_28)) as u64))].clone();
r_31 = k_strata_kernel_json_de_option_df28f466_u(t_27, t_30);
} else {
r_31 = k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k189154a5();
}
x_32 = r_31;
{ let __nm_s = x_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ba2990c1::C0(__f0) => {
let mut v_33: Tstd_Option_28ed1865;
let mut t_34: Big;
let mut t_35: u8;
let mut r_40: Tstrata_types_Result_9dc8eb30;
let mut x_41: Tstrata_types_Result_9dc8eb30;
let mut r_53: Tstrata_types_Result_0c3b7cdf;
v_33 = __f0;
t_34 = Big::S(3i64);
t_35 = __nm_blt(t_34, x_8.clone());
if (t_35) != 0 {
let mut t_36: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6b6037c7>;
let mut t_37: Big;
let mut t_38: Big;
let mut t_39: Tstrata_types_Json;
t_36 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_6b6037c7 { k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6b6037c7>) };
t_37 = Big::S(3i64);
t_38 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_37.clone(), Big::S(0i64))) | (__nm_ble(t_38, t_37.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.LedgerUnitDecl", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_39 = {v_7}[__nm_ix(((__nm_btos(t_37)) as u64))].clone();
r_40 = k_strata_kernel_json_de_option_48e2d3d9_u(t_36, t_39);
} else {
r_40 = k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k69b41636();
}
x_41 = r_40;
{ let __nm_s = x_41;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9dc8eb30::C0(__f0) => {
let mut v_42: Tstd_Option_eb0c804e;
let mut t_43: Big;
let mut t_44: u8;
let mut r_51: Tstrata_types_Result_0c3b7cdf;
v_42 = __f0;
t_43 = Big::S(4i64);
t_44 = __nm_blt(t_43, x_8.clone());
if (t_44) != 0 {
let mut t_45: Arc<String>;
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
let mut t_48: Arc<String>;
let mut t_49: Arc<String>;
t_45 = k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k4a6b1c5b();
t_46 = __nm_bdec(x_8);
t_47 = __nm_cat(t_45, &*{t_46});
t_48 = k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k938908be();
t_49 = __nm_cat(t_47, &*{t_48});
r_51 = Tstrata_types_Result_0c3b7cdf { v: Arc::new(__nm_Tstrata_types_Result_0c3b7cdf::C1(t_49)) };
} else {
let mut t_50: Tstrata_types_LedgerUnitDecl;
t_50 = Tstrata_types_LedgerUnitDecl { f_0: v_16, f_1: v_24, f_2: v_33, f_3: v_42 };
r_51 = Tstrata_types_Result_0c3b7cdf { v: Arc::new(__nm_Tstrata_types_Result_0c3b7cdf::C0(t_50)) };
}
r_53 = r_51;
}
__nm_Tstrata_types_Result_9dc8eb30::C1(__f0) => {
let mut v_52: Arc<String>;
v_52 = __f0;
r_53 = Tstrata_types_Result_0c3b7cdf { v: Arc::new(__nm_Tstrata_types_Result_0c3b7cdf::C1(v_52)) };
}
_ => {
__nm_trap();
}
}
}
r_55 = r_53;
}
__nm_Tstrata_types_Result_ba2990c1::C1(__f0) => {
let mut v_54: Arc<String>;
v_54 = __f0;
r_55 = Tstrata_types_Result_0c3b7cdf { v: Arc::new(__nm_Tstrata_types_Result_0c3b7cdf::C1(v_54)) };
}
_ => {
__nm_trap();
}
}
}
r_57 = r_55;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_56: Arc<String>;
v_56 = __f0;
r_57 = Tstrata_types_Result_0c3b7cdf { v: Arc::new(__nm_Tstrata_types_Result_0c3b7cdf::C1(v_56)) };
}
_ => {
__nm_trap();
}
}
}
r_59 = r_57;
}
__nm_Tstrata_types_Result_142d2a70::C1(__f0) => {
let mut v_58: Arc<String>;
v_58 = __f0;
r_59 = Tstrata_types_Result_0c3b7cdf { v: Arc::new(__nm_Tstrata_types_Result_0c3b7cdf::C1(v_58)) };
}
_ => {
__nm_trap();
}
}
}
r_157 = r_59;
return r_157;
}

pub fn k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_o1(mut v_60: Tstd_Map_3e2222ea) -> Tstrata_types_Result_0c3b7cdf {
let mut t_61: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_62: Arc<String>;
let mut t_63: Tstd_Option_3ee93bd4;
let mut r_66: Tstd_Option_4f463e53;
let mut x_67: Tstd_Option_4f463e53;
let mut t_68: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_69: Arc<String>;
let mut t_70: Tstd_Option_3ee93bd4;
let mut r_73: Tstd_Option_f2e77094;
let mut x_74: Tstd_Option_f2e77094;
let mut t_75: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_76: Arc<String>;
let mut t_77: Tstd_Option_3ee93bd4;
let mut r_81: Tstd_Option_a143a82c;
let mut x_82: Tstd_Option_a143a82c;
let mut t_83: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_84: Arc<String>;
let mut t_85: Tstd_Option_3ee93bd4;
let mut r_89: Tstd_Option_246c9930;
let mut x_90: Tstd_Option_246c9930;
let mut x_91: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_98: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_99: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_106: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_107: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_114: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_115: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_122: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_123: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_124: Tstd_Option_28373926;
let mut t_125: Tstd_Option_28373926;
let mut t_127: u64;
let mut t_128: u64;
let mut r_156: Tstrata_types_Result_0c3b7cdf;
let mut r_157: Tstrata_types_Result_0c3b7cdf;
t_61 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_62 = k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k00377779();
t_63 = k_std_map_get_a108ffd7_u(t_61, v_60.clone(), t_62);
{ let __nm_s = t_63;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_66 = k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k53550b6b();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_64: Tstrata_types_Json;
let mut t_65: Tstrata_types_Result_142d2a70;
v_64 = __f0;
t_65 = k_strata_kernel_json_de_types_LedgerUnit_ed5ae112(v_64);
r_66 = Tstd_Option_4f463e53 { v: Arc::new(__nm_Tstd_Option_4f463e53::C1(t_65)) };
}
_ => {
__nm_trap();
}
}
}
x_67 = r_66;
t_68 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_69 = k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k65ffd6a8();
t_70 = k_std_map_get_a108ffd7_u(t_68, v_60.clone(), t_69);
{ let __nm_s = t_70;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_73 = k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_kdf2a3349();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_71: Tstrata_types_Json;
let mut t_72: Tstrata_types_Result_bf59562b;
v_71 = __f0;
t_72 = k_strata_kernel_json_de_str_172dcb3a(v_71);
r_73 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_72)) };
}
_ => {
__nm_trap();
}
}
}
x_74 = r_73;
t_75 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_76 = k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k70649fe3();
t_77 = k_std_map_get_a108ffd7_u(t_75, v_60.clone(), t_76);
{ let __nm_s = t_77;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_81 = k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k69a3848a();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_78: Tstrata_types_Json;
let mut t_79: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_148ccb94>;
let mut t_80: Tstrata_types_Result_ba2990c1;
v_78 = __f0;
t_79 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_148ccb94 { k_strata_kernel_json_de_types_LedgerExpiry_0cc8e22e(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_148ccb94>) };
t_80 = k_strata_kernel_json_de_option_df28f466_u(t_79, v_78);
r_81 = Tstd_Option_a143a82c { v: Arc::new(__nm_Tstd_Option_a143a82c::C1(t_80)) };
}
_ => {
__nm_trap();
}
}
}
x_82 = r_81;
t_83 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_84 = k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k40f3ec70();
t_85 = k_std_map_get_a108ffd7_u(t_83, v_60, t_84);
{ let __nm_s = t_85;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_89 = k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k11d010de();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_86: Tstrata_types_Json;
let mut t_87: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6b6037c7>;
let mut t_88: Tstrata_types_Result_9dc8eb30;
v_86 = __f0;
t_87 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_6b6037c7 { k_strata_kernel_json_de_types_LedgerTransf_b90a2c4f(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6b6037c7>) };
t_88 = k_strata_kernel_json_de_option_48e2d3d9_u(t_87, v_86);
r_89 = Tstd_Option_246c9930 { v: Arc::new(__nm_Tstd_Option_246c9930::C1(t_88)) };
}
_ => {
__nm_trap();
}
}
}
x_90 = r_89;
x_91 = k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_kbe8b4ada();
{ let __nm_s = x_67.clone();
match &*__nm_s.v {
__nm_Tstd_Option_4f463e53::C0 => {
r_98 = x_91;
}
__nm_Tstd_Option_4f463e53::C1(__f0) => {
let mut v_92: Tstrata_types_Result_142d2a70;
let mut r_97: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_92 = __f0.clone();
{ let __nm_s = v_92;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_142d2a70::C0(__f0) => {
r_97 = x_91;
}
__nm_Tstrata_types_Result_142d2a70::C1(__f0) => {
let mut v_94: Arc<String>;
let mut t_95: Arc<String>;
let mut t_96: Tstd_Tuple2_c93ae201;
v_94 = __f0;
t_95 = k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k00377779();
t_96 = Tstd_Tuple2_c93ae201 { f_0: t_95, f_1: v_94 };
r_97 = { let mut __t = x_91; let __v = t_96; __nm_push("strata.kernel.json.de.types.LedgerUnitDecl", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_98 = r_97;
}
_ => {
__nm_trap();
}
}
}
x_99 = r_98;
{ let __nm_s = x_74.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_106 = x_99;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_100: Tstrata_types_Result_bf59562b;
let mut r_105: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_100 = __f0.clone();
{ let __nm_s = v_100;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_105 = x_99;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_102: Arc<String>;
let mut t_103: Arc<String>;
let mut t_104: Tstd_Tuple2_c93ae201;
v_102 = __f0;
t_103 = k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k65ffd6a8();
t_104 = Tstd_Tuple2_c93ae201 { f_0: t_103, f_1: v_102 };
r_105 = { let mut __t = x_99; let __v = t_104; __nm_push("strata.kernel.json.de.types.LedgerUnitDecl", &mut __t, __v); __t };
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
{ let __nm_s = x_82.clone();
match &*__nm_s.v {
__nm_Tstd_Option_a143a82c::C0 => {
r_114 = x_107;
}
__nm_Tstd_Option_a143a82c::C1(__f0) => {
let mut v_108: Tstrata_types_Result_ba2990c1;
let mut r_113: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_108 = __f0.clone();
{ let __nm_s = v_108;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ba2990c1::C0(__f0) => {
r_113 = x_107;
}
__nm_Tstrata_types_Result_ba2990c1::C1(__f0) => {
let mut v_110: Arc<String>;
let mut t_111: Arc<String>;
let mut t_112: Tstd_Tuple2_c93ae201;
v_110 = __f0;
t_111 = k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k70649fe3();
t_112 = Tstd_Tuple2_c93ae201 { f_0: t_111, f_1: v_110 };
r_113 = { let mut __t = x_107; let __v = t_112; __nm_push("strata.kernel.json.de.types.LedgerUnitDecl", &mut __t, __v); __t };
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
{ let __nm_s = x_90.clone();
match &*__nm_s.v {
__nm_Tstd_Option_246c9930::C0 => {
r_122 = x_115;
}
__nm_Tstd_Option_246c9930::C1(__f0) => {
let mut v_116: Tstrata_types_Result_9dc8eb30;
let mut r_121: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_116 = __f0.clone();
{ let __nm_s = v_116;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9dc8eb30::C0(__f0) => {
r_121 = x_115;
}
__nm_Tstrata_types_Result_9dc8eb30::C1(__f0) => {
let mut v_118: Arc<String>;
let mut t_119: Arc<String>;
let mut t_120: Tstd_Tuple2_c93ae201;
v_118 = __f0;
t_119 = k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k40f3ec70();
t_120 = Tstd_Tuple2_c93ae201 { f_0: t_119, f_1: v_118 };
r_121 = { let mut __t = x_115; let __v = t_120; __nm_push("strata.kernel.json.de.types.LedgerUnitDecl", &mut __t, __v); __t };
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
t_124 = k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_kc14d25a4();
t_125 = t_124;
t_127 = 0u64;
t_128 = (x_123.len() as u64);
'l_L_129: loop {
__nm_tick("strata.kernel.json.de.types.LedgerUnitDecl");
let mut t_126: Tstd_Tuple2_c93ae201;
let mut r_133: Tstd_Option_28373926;
if ((((t_127) >= (t_128)) as u8)) != 0 {
break 'l_L_129;
} else {
}
t_126 = x_123[__nm_ix(t_127)].clone();
{ let __nm_s = t_125.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_133 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_126)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_130: Tstd_Tuple2_c93ae201;
let mut t_131: u8;
let mut r_132: Tstd_Option_28373926;
v_130 = __f0.clone();
t_131 = __nm_slt(&*{t_126.f_0.clone()}, &*{v_130.f_0});
if (t_131) != 0 {
r_132 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_126)) };
} else {
r_132 = t_125;
}
r_133 = r_132;
}
_ => {
__nm_trap();
}
}
}
t_125 = r_133;
t_127 = (t_127).wrapping_add(1u64);
}
{ let __nm_s = t_125;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
r_156 = k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_o2(x_67, x_74, x_82, x_90);
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_155: Tstd_Tuple2_c93ae201;
v_155 = __f0;
r_156 = Tstrata_types_Result_0c3b7cdf { v: Arc::new(__nm_Tstrata_types_Result_0c3b7cdf::C1(v_155.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_157 = r_156;
return r_157;
}

pub fn k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_o2(mut x_67: Tstd_Option_4f463e53, mut x_74: Tstd_Option_f2e77094, mut x_82: Tstd_Option_a143a82c, mut x_90: Tstd_Option_246c9930) -> Tstrata_types_Result_0c3b7cdf {
let mut r_135: Tstrata_types_Result_142d2a70;
let mut r_154: Tstrata_types_Result_0c3b7cdf;
let mut r_156: Tstrata_types_Result_0c3b7cdf;
{ let __nm_s = x_67;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4f463e53::C0 => {
r_135 = k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k2a545b98();
}
__nm_Tstd_Option_4f463e53::C1(__f0) => {
let mut v_134: Tstrata_types_Result_142d2a70;
v_134 = __f0;
r_135 = v_134;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_135;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_142d2a70::C0(__f0) => {
let mut v_136: Tstrata_types_LedgerUnit;
let mut r_138: Tstrata_types_Result_bf59562b;
let mut r_152: Tstrata_types_Result_0c3b7cdf;
v_136 = __f0;
{ let __nm_s = x_74;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_138 = k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k4f24766a();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_137: Tstrata_types_Result_bf59562b;
v_137 = __f0;
r_138 = v_137;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_138;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_139: Arc<String>;
let mut r_141: Tstrata_types_Result_ba2990c1;
let mut r_150: Tstrata_types_Result_0c3b7cdf;
v_139 = __f0;
{ let __nm_s = x_82;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a143a82c::C0 => {
r_141 = k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k189154a5();
}
__nm_Tstd_Option_a143a82c::C1(__f0) => {
let mut v_140: Tstrata_types_Result_ba2990c1;
v_140 = __f0;
r_141 = v_140;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_141;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ba2990c1::C0(__f0) => {
let mut v_142: Tstd_Option_28ed1865;
let mut r_144: Tstrata_types_Result_9dc8eb30;
let mut r_148: Tstrata_types_Result_0c3b7cdf;
v_142 = __f0;
{ let __nm_s = x_90;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_246c9930::C0 => {
r_144 = k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0_k69b41636();
}
__nm_Tstd_Option_246c9930::C1(__f0) => {
let mut v_143: Tstrata_types_Result_9dc8eb30;
v_143 = __f0;
r_144 = v_143;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_144;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9dc8eb30::C0(__f0) => {
let mut v_145: Tstd_Option_eb0c804e;
let mut t_146: Tstrata_types_LedgerUnitDecl;
v_145 = __f0;
t_146 = Tstrata_types_LedgerUnitDecl { f_0: v_136, f_1: v_139, f_2: v_142, f_3: v_145 };
r_148 = Tstrata_types_Result_0c3b7cdf { v: Arc::new(__nm_Tstrata_types_Result_0c3b7cdf::C0(t_146)) };
}
__nm_Tstrata_types_Result_9dc8eb30::C1(__f0) => {
let mut v_147: Arc<String>;
v_147 = __f0;
r_148 = Tstrata_types_Result_0c3b7cdf { v: Arc::new(__nm_Tstrata_types_Result_0c3b7cdf::C1(v_147)) };
}
_ => {
__nm_trap();
}
}
}
r_150 = r_148;
}
__nm_Tstrata_types_Result_ba2990c1::C1(__f0) => {
let mut v_149: Arc<String>;
v_149 = __f0;
r_150 = Tstrata_types_Result_0c3b7cdf { v: Arc::new(__nm_Tstrata_types_Result_0c3b7cdf::C1(v_149)) };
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
r_152 = Tstrata_types_Result_0c3b7cdf { v: Arc::new(__nm_Tstrata_types_Result_0c3b7cdf::C1(v_151)) };
}
_ => {
__nm_trap();
}
}
}
r_154 = r_152;
}
__nm_Tstrata_types_Result_142d2a70::C1(__f0) => {
let mut v_153: Arc<String>;
v_153 = __f0;
r_154 = Tstrata_types_Result_0c3b7cdf { v: Arc::new(__nm_Tstrata_types_Result_0c3b7cdf::C1(v_153)) };
}
_ => {
__nm_trap();
}
}
}
r_156 = r_154;
return r_156;
}

pub fn k_strata_kernel_json_de_types_OperationSet_ad3b9f00(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_f2a77259 {
let mut r_60: Tstrata_types_Result_f2a77259;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_5: Arc<String>;
let mut x_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: u8;
let mut r_16: Tstrata_types_Result_f2a77259;
v_5 = __f0.clone();
x_6 = v_5;
t_7 = k_strata_kernel_json_de_types_OperationSet_ad3b9f00_k6217c395();
t_8 = __nm_seq(&*{x_6.clone()}, &*{t_7});
if (t_8) != 0 {
r_16 = k_strata_kernel_json_de_types_OperationSet_ad3b9f00_k27f5773b();
} else {
let mut t_9: Arc<String>;
let mut t_10: u8;
let mut r_15: Tstrata_types_Result_f2a77259;
t_9 = k_strata_kernel_json_de_types_OperationSet_ad3b9f00_kd49b0e3a();
t_10 = __nm_seq(&*{x_6.clone()}, &*{t_9});
if (t_10) != 0 {
r_15 = k_strata_kernel_json_de_types_OperationSet_ad3b9f00_kc08bb111();
} else {
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
t_11 = k_strata_kernel_json_de_types_OperationSet_ad3b9f00_k7d8d42ab();
t_12 = __nm_cat(t_11, &*{x_6});
t_13 = k_strata_kernel_json_de_types_OperationSet_ad3b9f00_kb90322ff();
t_14 = __nm_cat(t_12, &*{t_13});
r_15 = Tstrata_types_Result_f2a77259 { v: Arc::new(__nm_Tstrata_types_Result_f2a77259::C1(t_14)) };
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
let mut r_59: Tstrata_types_Result_f2a77259;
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
let mut r_58: Tstrata_types_Result_f2a77259;
t_23 = k_std_map_entries_cdcfb600(v_19);
t_24 = Big::S(0i64);
t_25 = __nm_bofu((((t_23.len() as u64)) as u128));
if (((__nm_blt(t_24.clone(), Big::S(0i64))) | (__nm_ble(t_25, t_24.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.OperationSettingLevel", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_26 = {t_23}[__nm_ix(((__nm_btos(t_24)) as u64))].clone();
t_27 = k_strata_kernel_json_de_types_OperationSet_ad3b9f00_k6217c395();
t_28 = __nm_seq(&*{t_26.f_0.clone()}, &*{t_27});
if (t_28) != 0 {
let mut r_39: Tstrata_types_Result_f2a77259;
{ let __nm_s = t_26.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_39 = k_strata_kernel_json_de_types_OperationSet_ad3b9f00_k27f5773b();
}
_ => {
let mut t_30: Arc<String>;
t_30 = k_strata_kernel_json_de_types_OperationSet_ad3b9f00_k7a0f2c23();
r_39 = k_strata_kernel_json_de_invalid_dce6fdbf_u(t_26.f_1, t_30);
}
}
}
r_58 = r_39;
} else {
let mut t_40: Arc<String>;
let mut t_41: u8;
let mut r_57: Tstrata_types_Result_f2a77259;
t_40 = k_strata_kernel_json_de_types_OperationSet_ad3b9f00_kd49b0e3a();
t_41 = __nm_seq(&*{t_26.f_0.clone()}, &*{t_40});
if (t_41) != 0 {
let mut r_52: Tstrata_types_Result_f2a77259;
{ let __nm_s = t_26.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_52 = k_strata_kernel_json_de_types_OperationSet_ad3b9f00_kc08bb111();
}
_ => {
let mut t_43: Arc<String>;
t_43 = k_strata_kernel_json_de_types_OperationSet_ad3b9f00_k7a0f2c23();
r_52 = k_strata_kernel_json_de_invalid_dce6fdbf_u(t_26.f_1, t_43);
}
}
}
r_57 = r_52;
} else {
let mut t_53: Arc<String>;
let mut t_54: Arc<String>;
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
t_53 = k_strata_kernel_json_de_types_OperationSet_ad3b9f00_k7d8d42ab();
t_54 = __nm_cat(t_53, &*{t_26.f_0});
t_55 = k_strata_kernel_json_de_types_OperationSet_ad3b9f00_kb90322ff();
t_56 = __nm_cat(t_54, &*{t_55});
r_57 = Tstrata_types_Result_f2a77259 { v: Arc::new(__nm_Tstrata_types_Result_f2a77259::C1(t_56)) };
}
r_58 = r_57;
}
r_59 = r_58;
} else {
r_59 = k_strata_kernel_json_de_types_OperationSet_ad3b9f00_kcd126d63();
}
r_60 = r_59;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_OperationSet_ad3b9f00_k99e462f9();
r_60 = k_strata_kernel_json_de_invalid_dce6fdbf_u(a0, t_0);
}
}
}
return r_60;
}

fn k_strata_kernel_json_de_types_OperationSet_ad3b9f00_k27f5773b__nm_init() -> Tstrata_types_Result_f2a77259 {
let mut t_0: Tstrata_types_OperationSettingLevel;
t_0 = Tstrata_types_OperationSettingLevel { v: Arc::new(__nm_Tstrata_types_OperationSettingLevel::C0) };
return Tstrata_types_Result_f2a77259 { v: Arc::new(__nm_Tstrata_types_Result_f2a77259::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_OperationSet_ad3b9f00_k27f5773b() -> Tstrata_types_Result_f2a77259 { __nm_konst(16877038773941203180u64, "k_strata_kernel_json_de_types_OperationSet_ad3b9f00_k27f5773b", k_strata_kernel_json_de_types_OperationSet_ad3b9f00_k27f5773b__nm_init) }

fn k_strata_kernel_json_de_types_OperationSet_ad3b9f00_k6217c395__nm_init() -> Arc<String> {
return Arc::new(String::from("person"));
}

pub fn k_strata_kernel_json_de_types_OperationSet_ad3b9f00_k6217c395() -> Arc<String> { __nm_konst(2659347654941107996u64, "k_strata_kernel_json_de_types_OperationSet_ad3b9f00_k6217c395", k_strata_kernel_json_de_types_OperationSet_ad3b9f00_k6217c395__nm_init) }

fn k_strata_kernel_json_de_types_OperationSet_ad3b9f00_k7a0f2c23__nm_init() -> Arc<String> {
return Arc::new(String::from("unit"));
}

pub fn k_strata_kernel_json_de_types_OperationSet_ad3b9f00_k7a0f2c23() -> Arc<String> { __nm_konst(12794682756945250122u64, "k_strata_kernel_json_de_types_OperationSet_ad3b9f00_k7a0f2c23", k_strata_kernel_json_de_types_OperationSet_ad3b9f00_k7a0f2c23__nm_init) }

fn k_strata_kernel_json_de_types_OperationSet_ad3b9f00_k7d8d42ab__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown variant `"));
}

pub fn k_strata_kernel_json_de_types_OperationSet_ad3b9f00_k7d8d42ab() -> Arc<String> { __nm_konst(12848599500243092093u64, "k_strata_kernel_json_de_types_OperationSet_ad3b9f00_k7d8d42ab", k_strata_kernel_json_de_types_OperationSet_ad3b9f00_k7d8d42ab__nm_init) }

fn k_strata_kernel_json_de_types_OperationSet_ad3b9f00_k99e462f9__nm_init() -> Arc<String> {
return Arc::new(String::from("string or map"));
}

pub fn k_strata_kernel_json_de_types_OperationSet_ad3b9f00_k99e462f9() -> Arc<String> { __nm_konst(3684801442592420591u64, "k_strata_kernel_json_de_types_OperationSet_ad3b9f00_k99e462f9", k_strata_kernel_json_de_types_OperationSet_ad3b9f00_k99e462f9__nm_init) }

fn k_strata_kernel_json_de_types_OperationSet_ad3b9f00_kb90322ff__nm_init() -> Arc<String> {
return Arc::new(String::from("`, expected `person` or `tenant`"));
}

pub fn k_strata_kernel_json_de_types_OperationSet_ad3b9f00_kb90322ff() -> Arc<String> { __nm_konst(2558225956864307206u64, "k_strata_kernel_json_de_types_OperationSet_ad3b9f00_kb90322ff", k_strata_kernel_json_de_types_OperationSet_ad3b9f00_kb90322ff__nm_init) }

fn k_strata_kernel_json_de_types_OperationSet_ad3b9f00_kc08bb111__nm_init() -> Tstrata_types_Result_f2a77259 {
let mut t_0: Tstrata_types_OperationSettingLevel;
t_0 = Tstrata_types_OperationSettingLevel { v: Arc::new(__nm_Tstrata_types_OperationSettingLevel::C1) };
return Tstrata_types_Result_f2a77259 { v: Arc::new(__nm_Tstrata_types_Result_f2a77259::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_OperationSet_ad3b9f00_kc08bb111() -> Tstrata_types_Result_f2a77259 { __nm_konst(2707986618972033960u64, "k_strata_kernel_json_de_types_OperationSet_ad3b9f00_kc08bb111", k_strata_kernel_json_de_types_OperationSet_ad3b9f00_kc08bb111__nm_init) }

fn k_strata_kernel_json_de_types_OperationSet_ad3b9f00_kcd126d63__nm_init() -> Tstrata_types_Result_f2a77259 {
return Tstrata_types_Result_f2a77259 { v: Arc::new(__nm_Tstrata_types_Result_f2a77259::C1(Arc::new(String::from("invalid value: map, expected map with a single key")))) };
}

pub fn k_strata_kernel_json_de_types_OperationSet_ad3b9f00_kcd126d63() -> Tstrata_types_Result_f2a77259 { __nm_konst(11107665792670780876u64, "k_strata_kernel_json_de_types_OperationSet_ad3b9f00_kcd126d63", k_strata_kernel_json_de_types_OperationSet_ad3b9f00_kcd126d63__nm_init) }

fn k_strata_kernel_json_de_types_OperationSet_ad3b9f00_kd49b0e3a__nm_init() -> Arc<String> {
return Arc::new(String::from("tenant"));
}

pub fn k_strata_kernel_json_de_types_OperationSet_ad3b9f00_kd49b0e3a() -> Arc<String> { __nm_konst(1371538097704718900u64, "k_strata_kernel_json_de_types_OperationSet_ad3b9f00_kd49b0e3a", k_strata_kernel_json_de_types_OperationSet_ad3b9f00_kd49b0e3a__nm_init) }

pub fn k_strata_kernel_json_de_types_ProductId_241ad94b(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_ac3bb241 {
let mut t_0: Tstrata_types_Result_bf59562b;
let mut r_14: Tstrata_types_Result_ac3bb241;
t_0 = k_strata_kernel_json_de_str_172dcb3a(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_1: Arc<String>;
let mut t_2: Tstrata_types_Result_5f6c40d2;
let mut r_12: Tstrata_types_Result_ac3bb241;
v_1 = __f0;
t_2 = k_strata_kernel_model_ProductId_new_fad5771e(v_1);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5f6c40d2::C0(__f0) => {
let mut v_3: Tstrata_types_ProductId;
v_3 = __f0;
r_12 = Tstrata_types_Result_ac3bb241 { v: Arc::new(__nm_Tstrata_types_Result_ac3bb241::C0(v_3)) };
}
__nm_Tstrata_types_Result_5f6c40d2::C1(__f0) => {
let mut v_4: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
v_4 = __f0;
t_5 = k_strata_kernel_json_de_types_ProductId_241ad94b_kd56b5f4e();
t_6 = __nm_cat(t_5, &*{v_4.f_0});
t_7 = k_strata_kernel_json_de_types_ProductId_241ad94b_k97448037();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = __nm_cat(t_8, &*{v_4.f_1});
t_10 = k_strata_kernel_json_de_types_ProductId_241ad94b_k6ffe4ecf();
t_11 = __nm_cat(t_9, &*{t_10});
r_12 = Tstrata_types_Result_ac3bb241 { v: Arc::new(__nm_Tstrata_types_Result_ac3bb241::C1(t_11)) };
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
r_14 = Tstrata_types_Result_ac3bb241 { v: Arc::new(__nm_Tstrata_types_Result_ac3bb241::C1(v_13)) };
}
_ => {
__nm_trap();
}
}
}
return r_14;
}

fn k_strata_kernel_json_de_types_ProductId_241ad94b_k6ffe4ecf__nm_init() -> Arc<String> {
return Arc::new(String::from(" constraint"));
}

pub fn k_strata_kernel_json_de_types_ProductId_241ad94b_k6ffe4ecf() -> Arc<String> { __nm_konst(17799258783953334492u64, "k_strata_kernel_json_de_types_ProductId_241ad94b_k6ffe4ecf", k_strata_kernel_json_de_types_ProductId_241ad94b_k6ffe4ecf__nm_init) }

fn k_strata_kernel_json_de_types_ProductId_241ad94b_k97448037__nm_init() -> Arc<String> {
return Arc::new(String::from(" breaks its "));
}

pub fn k_strata_kernel_json_de_types_ProductId_241ad94b_k97448037() -> Arc<String> { __nm_konst(17100806087932432583u64, "k_strata_kernel_json_de_types_ProductId_241ad94b_k97448037", k_strata_kernel_json_de_types_ProductId_241ad94b_k97448037__nm_init) }

fn k_strata_kernel_json_de_types_ProductId_241ad94b_kd56b5f4e__nm_init() -> Arc<String> {
return Arc::new(String::from("a value of type "));
}

pub fn k_strata_kernel_json_de_types_ProductId_241ad94b_kd56b5f4e() -> Arc<String> { __nm_konst(1297662973842009209u64, "k_strata_kernel_json_de_types_ProductId_241ad94b_kd56b5f4e", k_strata_kernel_json_de_types_ProductId_241ad94b_kd56b5f4e__nm_init) }

pub fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_7ab096cd {
let mut r_219: Tstrata_types_Result_7ab096cd;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_219 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_81: Tstd_Map_3e2222ea;
v_81 = __f0.clone();
r_219 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_o1(v_81);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k5191941b();
r_219 = k_strata_kernel_json_de_invalid_195012bc_u(a0, t_0);
}
}
}
return r_219;
}

fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k03c1a85f__nm_init() -> Tstrata_types_Result_b7d14d2c {
return Tstrata_types_Result_b7d14d2c { v: Arc::new(__nm_Tstrata_types_Result_b7d14d2c::C1(Arc::new(String::from("invalid length 2, expected struct SegmentDecl with 6 elements")))) };
}

pub fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k03c1a85f() -> Tstrata_types_Result_b7d14d2c { __nm_konst(5426417714560658390u64, "k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k03c1a85f", k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k03c1a85f__nm_init) }

fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k0596600d__nm_init() -> Arc<String> {
return Arc::new(String::from("refresh_seconds"));
}

pub fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k0596600d() -> Arc<String> { __nm_konst(15281095500430454521u64, "k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k0596600d", k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k0596600d__nm_init) }

fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k0df57e55__nm_init() -> Arc<String> {
return Arc::new(String::from("subject_type"));
}

pub fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k0df57e55() -> Arc<String> { __nm_konst(10377084748159847993u64, "k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k0df57e55", k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k0df57e55__nm_init) }

fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k16cd2c13__nm_init() -> Tstd_Option_f2e77094 {
return Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C0) };
}

pub fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k16cd2c13() -> Tstd_Option_f2e77094 { __nm_konst(16674510961452967024u64, "k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k16cd2c13", k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k16cd2c13__nm_init) }

fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k1d15d2df__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k1d15d2df() -> Arc<String> { __nm_konst(1705857893707055733u64, "k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k1d15d2df", k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k1d15d2df__nm_init) }

fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k2a120f1f__nm_init() -> Tstd_Option_08822b34 {
return Tstd_Option_08822b34 { v: Arc::new(__nm_Tstd_Option_08822b34::C0) };
}

pub fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k2a120f1f() -> Tstd_Option_08822b34 { __nm_konst(3082577861266292939u64, "k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k2a120f1f", k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k2a120f1f__nm_init) }

fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k46b7ec46__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k46b7ec46() -> Tstd_Option_28373926 { __nm_konst(17351859070575467144u64, "k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k46b7ec46", k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k46b7ec46__nm_init) }

fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k47366f15__nm_init() -> Tstd_Option_78d0d399 {
return Tstd_Option_78d0d399 { v: Arc::new(__nm_Tstd_Option_78d0d399::C0) };
}

pub fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k47366f15() -> Tstd_Option_78d0d399 { __nm_konst(15187876662429724527u64, "k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k47366f15", k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k47366f15__nm_init) }

fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k5191941b__nm_init() -> Arc<String> {
return Arc::new(String::from("struct SegmentDecl"));
}

pub fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k5191941b() -> Arc<String> { __nm_konst(1501973035290330115u64, "k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k5191941b", k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k5191941b__nm_init) }

fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k51f3742d__nm_init() -> Tstrata_types_Result_b458f903 {
return Tstrata_types_Result_b458f903 { v: Arc::new(__nm_Tstrata_types_Result_b458f903::C1(Arc::new(String::from("missing field `subject_type`")))) };
}

pub fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k51f3742d() -> Tstrata_types_Result_b458f903 { __nm_konst(2354137437337221374u64, "k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k51f3742d", k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k51f3742d__nm_init) }

fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k65c088cb__nm_init() -> Tstrata_types_Result_ea449559 {
let mut t_0: Tstd_Option_eb5e3c8e;
t_0 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C0) };
return Tstrata_types_Result_ea449559 { v: Arc::new(__nm_Tstrata_types_Result_ea449559::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k65c088cb() -> Tstrata_types_Result_ea449559 { __nm_konst(3083718910574329053u64, "k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k65c088cb", k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k65c088cb__nm_init) }

fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k73438d85__nm_init() -> Tstrata_types_Result_b458f903 {
return Tstrata_types_Result_b458f903 { v: Arc::new(__nm_Tstrata_types_Result_b458f903::C1(Arc::new(String::from("invalid length 1, expected struct SegmentDecl with 6 elements")))) };
}

pub fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k73438d85() -> Tstrata_types_Result_b458f903 { __nm_konst(2513365554350132319u64, "k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k73438d85", k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k73438d85__nm_init) }

fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k7681d0f3__nm_init() -> Tstd_Option_cd06b2a2 {
return Tstd_Option_cd06b2a2 { v: Arc::new(__nm_Tstd_Option_cd06b2a2::C0) };
}

pub fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k7681d0f3() -> Tstd_Option_cd06b2a2 { __nm_konst(16228588377800887925u64, "k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k7681d0f3", k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k7681d0f3__nm_init) }

fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k7934cad5__nm_init() -> Tstrata_types_Result_af9d5fe1 {
let mut t_0: Tstd_Option_e67dac91;
t_0 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
return Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k7934cad5() -> Tstrata_types_Result_af9d5fe1 { __nm_konst(7379537285344201530u64, "k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k7934cad5", k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k7934cad5__nm_init) }

fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k7b9e4e72__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k7b9e4e72() -> Arc<String> { __nm_konst(11120760467736470149u64, "k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k7b9e4e72", k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k7b9e4e72__nm_init) }

fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k7dd1f92a__nm_init() -> Arc<String> {
return Arc::new(String::from("principal_field"));
}

pub fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k7dd1f92a() -> Arc<String> { __nm_konst(122741967902376338u64, "k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k7dd1f92a", k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k7dd1f92a__nm_init) }

fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k80d48f11__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k80d48f11() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(990956739332268827u64, "k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k80d48f11", k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k80d48f11__nm_init) }

fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k9eb03e1e__nm_init() -> Arc<String> {
return Arc::new(String::from("visible_to_members"));
}

pub fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k9eb03e1e() -> Arc<String> { __nm_konst(8733039797791352757u64, "k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k9eb03e1e", k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k9eb03e1e__nm_init) }

fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k9f7b5893__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `name`")))) };
}

pub fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k9f7b5893() -> Tstrata_types_Result_bf59562b { __nm_konst(18230466288027896106u64, "k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k9f7b5893", k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k9f7b5893__nm_init) }

fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_ka9f34cff__nm_init() -> Tstrata_types_Result_b7d14d2c {
return Tstrata_types_Result_b7d14d2c { v: Arc::new(__nm_Tstrata_types_Result_b7d14d2c::C1(Arc::new(String::from("missing field `predicate`")))) };
}

pub fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_ka9f34cff() -> Tstrata_types_Result_b7d14d2c { __nm_konst(14078734428181251702u64, "k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_ka9f34cff", k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_ka9f34cff__nm_init) }

fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_kacae41ce__nm_init() -> Arc<String> {
return Arc::new(String::from("name"));
}

pub fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_kacae41ce() -> Arc<String> { __nm_konst(7151570585941977066u64, "k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_kacae41ce", k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_kacae41ce__nm_init) }

fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_kaf9040c9__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("invalid length 0, expected struct SegmentDecl with 6 elements")))) };
}

pub fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_kaf9040c9() -> Tstrata_types_Result_bf59562b { __nm_konst(10087471867801489464u64, "k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_kaf9040c9", k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_kaf9040c9__nm_init) }

fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_kbebeb8a8__nm_init() -> Arc<String> {
return Arc::new(String::from("predicate"));
}

pub fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_kbebeb8a8() -> Arc<String> { __nm_konst(13273625827709848149u64, "k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_kbebeb8a8", k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_kbebeb8a8__nm_init) }

fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_ke5e6d904__nm_init() -> Tstd_Option_16ac5c2a {
return Tstd_Option_16ac5c2a { v: Arc::new(__nm_Tstd_Option_16ac5c2a::C0) };
}

pub fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_ke5e6d904() -> Tstd_Option_16ac5c2a { __nm_konst(3818091027400338172u64, "k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_ke5e6d904", k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_ke5e6d904__nm_init) }

fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_kf76927db__nm_init() -> Tstd_Option_6287af5a {
return Tstd_Option_6287af5a { v: Arc::new(__nm_Tstd_Option_6287af5a::C0) };
}

pub fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_kf76927db() -> Tstd_Option_6287af5a { __nm_konst(17152778100497530754u64, "k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_kf76927db", k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_kf76927db__nm_init) }

fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_kf90aed81__nm_init() -> Tstrata_types_Result_cb42b998 {
let mut t_0: Tstd_Option_e029f5cd;
t_0 = Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) };
return Tstrata_types_Result_cb42b998 { v: Arc::new(__nm_Tstrata_types_Result_cb42b998::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_kf90aed81() -> Tstrata_types_Result_cb42b998 { __nm_konst(1626478045775151490u64, "k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_kf90aed81", k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_kf90aed81__nm_init) }

pub fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_7ab096cd {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_bf59562b;
let mut x_15: Tstrata_types_Result_bf59562b;
let mut r_80: Tstrata_types_Result_7ab096cd;
let mut r_219: Tstrata_types_Result_7ab096cd;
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
__nm_fail("strata.kernel.json.de.types.SegmentDecl", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_str_172dcb3a(t_13);
} else {
r_14 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_kaf9040c9();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_16: Arc<String>;
let mut t_17: Big;
let mut t_18: u8;
let mut r_22: Tstrata_types_Result_b458f903;
let mut x_23: Tstrata_types_Result_b458f903;
let mut r_78: Tstrata_types_Result_7ab096cd;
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
__nm_fail("strata.kernel.json.de.types.SegmentDecl", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_21 = v_7[__nm_ix(((__nm_btos(t_19)) as u64))].clone();
r_22 = k_strata_kernel_json_de_types_ObjectTypeId_8f337c83(t_21);
} else {
r_22 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k73438d85();
}
x_23 = r_22;
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
let mut v_24: Tstrata_types_ObjectTypeId;
let mut t_25: Big;
let mut t_26: u8;
let mut r_30: Tstrata_types_Result_b7d14d2c;
let mut x_31: Tstrata_types_Result_b7d14d2c;
let mut r_76: Tstrata_types_Result_7ab096cd;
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
__nm_fail("strata.kernel.json.de.types.SegmentDecl", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_29 = v_7[__nm_ix(((__nm_btos(t_27)) as u64))].clone();
r_30 = k_strata_kernel_json_de_types_Expression_51947a3d(t_29);
} else {
r_30 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k03c1a85f();
}
x_31 = r_30;
{ let __nm_s = x_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b7d14d2c::C0(__f0) => {
let mut v_32: Tstrata_types_Expression;
let mut t_33: Big;
let mut t_34: u8;
let mut r_39: Tstrata_types_Result_cb42b998;
let mut x_40: Tstrata_types_Result_cb42b998;
let mut r_74: Tstrata_types_Result_7ab096cd;
v_32 = __f0;
t_33 = Big::S(3i64);
t_34 = __nm_blt(t_33, x_8.clone());
if (t_34) != 0 {
let mut t_35: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_248e2173>;
let mut t_36: Big;
let mut t_37: Big;
let mut t_38: Tstrata_types_Json;
t_35 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_248e2173 { k_strata_kernel_json_de_u32_8630af84(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_248e2173>) };
t_36 = Big::S(3i64);
t_37 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_36.clone(), Big::S(0i64))) | (__nm_ble(t_37, t_36.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.SegmentDecl", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_38 = v_7[__nm_ix(((__nm_btos(t_36)) as u64))].clone();
r_39 = k_strata_kernel_json_de_option_8dbdf0f4_u(t_35, t_38);
} else {
r_39 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_kf90aed81();
}
x_40 = r_39;
{ let __nm_s = x_40;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cb42b998::C0(__f0) => {
let mut v_41: Tstd_Option_e029f5cd;
let mut t_42: Big;
let mut t_43: u8;
let mut r_48: Tstrata_types_Result_af9d5fe1;
let mut x_49: Tstrata_types_Result_af9d5fe1;
let mut r_72: Tstrata_types_Result_7ab096cd;
v_41 = __f0;
t_42 = Big::S(4i64);
t_43 = __nm_blt(t_42, x_8.clone());
if (t_43) != 0 {
let mut t_44: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_45: Big;
let mut t_46: Big;
let mut t_47: Tstrata_types_Json;
t_44 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_45 = Big::S(4i64);
t_46 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_45.clone(), Big::S(0i64))) | (__nm_ble(t_46, t_45.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.SegmentDecl", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_47 = v_7[__nm_ix(((__nm_btos(t_45)) as u64))].clone();
r_48 = k_strata_kernel_json_de_option_4b37a427_u(t_44, t_47);
} else {
r_48 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k7934cad5();
}
x_49 = r_48;
{ let __nm_s = x_49;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
let mut v_50: Tstd_Option_e67dac91;
let mut t_51: Big;
let mut t_52: u8;
let mut r_57: Tstrata_types_Result_ea449559;
let mut x_58: Tstrata_types_Result_ea449559;
let mut r_70: Tstrata_types_Result_7ab096cd;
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
__nm_fail("strata.kernel.json.de.types.SegmentDecl", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_56 = {v_7}[__nm_ix(((__nm_btos(t_54)) as u64))].clone();
r_57 = k_strata_kernel_json_de_option_7fa39452_u(t_53, t_56);
} else {
r_57 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k65c088cb();
}
x_58 = r_57;
{ let __nm_s = x_58;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ea449559::C0(__f0) => {
let mut v_59: Tstd_Option_eb5e3c8e;
let mut t_60: Big;
let mut t_61: u8;
let mut r_68: Tstrata_types_Result_7ab096cd;
v_59 = __f0;
t_60 = Big::S(6i64);
t_61 = __nm_blt(t_60, x_8.clone());
if (t_61) != 0 {
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Arc<String>;
t_62 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k1d15d2df();
t_63 = __nm_bdec(x_8);
t_64 = __nm_cat(t_62, &*{t_63});
t_65 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k7b9e4e72();
t_66 = __nm_cat(t_64, &*{t_65});
r_68 = Tstrata_types_Result_7ab096cd { v: Arc::new(__nm_Tstrata_types_Result_7ab096cd::C1(t_66)) };
} else {
let mut t_67: Tstrata_types_SegmentDecl;
t_67 = Tstrata_types_SegmentDecl { f_0: v_16, f_1: v_24, f_2: v_32, f_3: v_41, f_4: v_50, f_5: v_59 };
r_68 = Tstrata_types_Result_7ab096cd { v: Arc::new(__nm_Tstrata_types_Result_7ab096cd::C0(t_67)) };
}
r_70 = r_68;
}
__nm_Tstrata_types_Result_ea449559::C1(__f0) => {
let mut v_69: Arc<String>;
v_69 = __f0;
r_70 = Tstrata_types_Result_7ab096cd { v: Arc::new(__nm_Tstrata_types_Result_7ab096cd::C1(v_69)) };
}
_ => {
__nm_trap();
}
}
}
r_72 = r_70;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_71: Arc<String>;
v_71 = __f0;
r_72 = Tstrata_types_Result_7ab096cd { v: Arc::new(__nm_Tstrata_types_Result_7ab096cd::C1(v_71)) };
}
_ => {
__nm_trap();
}
}
}
r_74 = r_72;
}
__nm_Tstrata_types_Result_cb42b998::C1(__f0) => {
let mut v_73: Arc<String>;
v_73 = __f0;
r_74 = Tstrata_types_Result_7ab096cd { v: Arc::new(__nm_Tstrata_types_Result_7ab096cd::C1(v_73)) };
}
_ => {
__nm_trap();
}
}
}
r_76 = r_74;
}
__nm_Tstrata_types_Result_b7d14d2c::C1(__f0) => {
let mut v_75: Arc<String>;
v_75 = __f0;
r_76 = Tstrata_types_Result_7ab096cd { v: Arc::new(__nm_Tstrata_types_Result_7ab096cd::C1(v_75)) };
}
_ => {
__nm_trap();
}
}
}
r_78 = r_76;
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_77: Arc<String>;
v_77 = __f0;
r_78 = Tstrata_types_Result_7ab096cd { v: Arc::new(__nm_Tstrata_types_Result_7ab096cd::C1(v_77)) };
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
r_80 = Tstrata_types_Result_7ab096cd { v: Arc::new(__nm_Tstrata_types_Result_7ab096cd::C1(v_79)) };
}
_ => {
__nm_trap();
}
}
}
r_219 = r_80;
return r_219;
}

pub fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_o1(mut v_81: Tstd_Map_3e2222ea) -> Tstrata_types_Result_7ab096cd {
let mut t_82: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_83: Arc<String>;
let mut t_84: Tstd_Option_3ee93bd4;
let mut r_87: Tstd_Option_f2e77094;
let mut x_88: Tstd_Option_f2e77094;
let mut t_89: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_90: Arc<String>;
let mut t_91: Tstd_Option_3ee93bd4;
let mut r_94: Tstd_Option_6287af5a;
let mut x_95: Tstd_Option_6287af5a;
let mut t_96: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_97: Arc<String>;
let mut t_98: Tstd_Option_3ee93bd4;
let mut r_101: Tstd_Option_16ac5c2a;
let mut x_102: Tstd_Option_16ac5c2a;
let mut t_103: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_104: Arc<String>;
let mut t_105: Tstd_Option_3ee93bd4;
let mut r_109: Tstd_Option_78d0d399;
let mut x_110: Tstd_Option_78d0d399;
let mut t_111: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_112: Arc<String>;
let mut t_113: Tstd_Option_3ee93bd4;
let mut r_117: Tstd_Option_cd06b2a2;
let mut x_118: Tstd_Option_cd06b2a2;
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
let mut r_218: Tstrata_types_Result_7ab096cd;
let mut r_219: Tstrata_types_Result_7ab096cd;
t_82 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_83 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_kacae41ce();
t_84 = k_std_map_get_a108ffd7_u(t_82, v_81.clone(), t_83);
{ let __nm_s = t_84;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_87 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k16cd2c13();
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
t_90 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k0df57e55();
t_91 = k_std_map_get_a108ffd7_u(t_89, v_81.clone(), t_90);
{ let __nm_s = t_91;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_94 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_kf76927db();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_92: Tstrata_types_Json;
let mut t_93: Tstrata_types_Result_b458f903;
v_92 = __f0;
t_93 = k_strata_kernel_json_de_types_ObjectTypeId_8f337c83(v_92);
r_94 = Tstd_Option_6287af5a { v: Arc::new(__nm_Tstd_Option_6287af5a::C1(t_93)) };
}
_ => {
__nm_trap();
}
}
}
x_95 = r_94;
t_96 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_97 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_kbebeb8a8();
t_98 = k_std_map_get_a108ffd7_u(t_96, v_81.clone(), t_97);
{ let __nm_s = t_98;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_101 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_ke5e6d904();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_99: Tstrata_types_Json;
let mut t_100: Tstrata_types_Result_b7d14d2c;
v_99 = __f0;
t_100 = k_strata_kernel_json_de_types_Expression_51947a3d(v_99);
r_101 = Tstd_Option_16ac5c2a { v: Arc::new(__nm_Tstd_Option_16ac5c2a::C1(t_100)) };
}
_ => {
__nm_trap();
}
}
}
x_102 = r_101;
t_103 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_104 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k0596600d();
t_105 = k_std_map_get_a108ffd7_u(t_103, v_81.clone(), t_104);
{ let __nm_s = t_105;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_109 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k47366f15();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_106: Tstrata_types_Json;
v_106 = __f0;
r_109 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_o3(v_106);
}
_ => {
__nm_trap();
}
}
}
x_110 = r_109;
t_111 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_112 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k7dd1f92a();
t_113 = k_std_map_get_a108ffd7_u(t_111, v_81.clone(), t_112);
{ let __nm_s = t_113;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_117 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k7681d0f3();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_114: Tstrata_types_Json;
v_114 = __f0;
r_117 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_o4(v_114);
}
_ => {
__nm_trap();
}
}
}
x_118 = r_117;
t_119 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_120 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k9eb03e1e();
t_121 = k_std_map_get_a108ffd7_u(t_119, v_81, t_120);
{ let __nm_s = t_121;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_125 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k2a120f1f();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_122: Tstrata_types_Json;
v_122 = __f0;
r_125 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_o5(v_122);
}
_ => {
__nm_trap();
}
}
}
x_126 = r_125;
x_127 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k80d48f11();
{ let __nm_s = x_88.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_134 = x_127;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_128: Tstrata_types_Result_bf59562b;
v_128 = __f0.clone();
r_134 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_o6(v_128, x_127);
}
_ => {
__nm_trap();
}
}
}
x_135 = r_134;
{ let __nm_s = x_95.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6287af5a::C0 => {
r_142 = x_135;
}
__nm_Tstd_Option_6287af5a::C1(__f0) => {
let mut v_136: Tstrata_types_Result_b458f903;
v_136 = __f0.clone();
r_142 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_o7(v_136, x_135);
}
_ => {
__nm_trap();
}
}
}
x_143 = r_142;
{ let __nm_s = x_102.clone();
match &*__nm_s.v {
__nm_Tstd_Option_16ac5c2a::C0 => {
r_150 = x_143;
}
__nm_Tstd_Option_16ac5c2a::C1(__f0) => {
let mut v_144: Tstrata_types_Result_b7d14d2c;
v_144 = __f0.clone();
r_150 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_o8(v_144, x_143);
}
_ => {
__nm_trap();
}
}
}
x_151 = r_150;
{ let __nm_s = x_110.clone();
match &*__nm_s.v {
__nm_Tstd_Option_78d0d399::C0 => {
r_158 = x_151;
}
__nm_Tstd_Option_78d0d399::C1(__f0) => {
let mut v_152: Tstrata_types_Result_cb42b998;
v_152 = __f0.clone();
r_158 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_o9(v_152, x_151);
}
_ => {
__nm_trap();
}
}
}
x_159 = r_158;
{ let __nm_s = x_118.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cd06b2a2::C0 => {
r_166 = x_159;
}
__nm_Tstd_Option_cd06b2a2::C1(__f0) => {
let mut v_160: Tstrata_types_Result_af9d5fe1;
v_160 = __f0.clone();
r_166 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_o10(v_160, x_159);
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
r_174 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_o11(v_168, x_167);
}
_ => {
__nm_trap();
}
}
}
x_175 = r_174;
t_176 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k46b7ec46();
t_177 = t_176;
t_179 = 0u64;
t_180 = (x_175.len() as u64);
'l_L_181: loop {
__nm_tick("strata.kernel.json.de.types.SegmentDecl");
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
r_185 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_o12(t_178, v_182, t_177);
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
r_218 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_o2(x_88, x_95, x_102, x_110, x_118, x_126);
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_217: Tstd_Tuple2_c93ae201;
v_217 = __f0;
r_218 = Tstrata_types_Result_7ab096cd { v: Arc::new(__nm_Tstrata_types_Result_7ab096cd::C1(v_217.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_219 = r_218;
return r_219;
}

pub fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_o10(mut v_160: Tstrata_types_Result_af9d5fe1, mut x_159: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_165: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_166: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_160;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
r_165 = x_159;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_162: Arc<String>;
let mut t_163: Arc<String>;
let mut t_164: Tstd_Tuple2_c93ae201;
v_162 = __f0;
t_163 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k7dd1f92a();
t_164 = Tstd_Tuple2_c93ae201 { f_0: t_163, f_1: v_162 };
r_165 = { let mut __t = x_159; let __v = t_164; __nm_push("strata.kernel.json.de.types.SegmentDecl", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_166 = r_165;
return r_166;
}

pub fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_o11(mut v_168: Tstrata_types_Result_ea449559, mut x_167: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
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
t_171 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k9eb03e1e();
t_172 = Tstd_Tuple2_c93ae201 { f_0: t_171, f_1: v_170 };
r_173 = { let mut __t = x_167; let __v = t_172; __nm_push("strata.kernel.json.de.types.SegmentDecl", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_174 = r_173;
return r_174;
}

pub fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_o12(mut t_178: Tstd_Tuple2_c93ae201, mut v_182: Tstd_Tuple2_c93ae201, mut t_177: Tstd_Option_28373926) -> Tstd_Option_28373926 {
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

pub fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_o2(mut x_88: Tstd_Option_f2e77094, mut x_95: Tstd_Option_6287af5a, mut x_102: Tstd_Option_16ac5c2a, mut x_110: Tstd_Option_78d0d399, mut x_118: Tstd_Option_cd06b2a2, mut x_126: Tstd_Option_08822b34) -> Tstrata_types_Result_7ab096cd {
let mut r_187: Tstrata_types_Result_bf59562b;
let mut r_216: Tstrata_types_Result_7ab096cd;
let mut r_218: Tstrata_types_Result_7ab096cd;
{ let __nm_s = x_88;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_187 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k9f7b5893();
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
let mut r_190: Tstrata_types_Result_b458f903;
let mut r_214: Tstrata_types_Result_7ab096cd;
v_188 = __f0;
{ let __nm_s = x_95;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6287af5a::C0 => {
r_190 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k51f3742d();
}
__nm_Tstd_Option_6287af5a::C1(__f0) => {
let mut v_189: Tstrata_types_Result_b458f903;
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
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
let mut v_191: Tstrata_types_ObjectTypeId;
let mut r_193: Tstrata_types_Result_b7d14d2c;
let mut r_212: Tstrata_types_Result_7ab096cd;
v_191 = __f0;
{ let __nm_s = x_102;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_16ac5c2a::C0 => {
r_193 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_ka9f34cff();
}
__nm_Tstd_Option_16ac5c2a::C1(__f0) => {
let mut v_192: Tstrata_types_Result_b7d14d2c;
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
__nm_Tstrata_types_Result_b7d14d2c::C0(__f0) => {
let mut v_194: Tstrata_types_Expression;
let mut r_196: Tstrata_types_Result_cb42b998;
let mut r_210: Tstrata_types_Result_7ab096cd;
v_194 = __f0;
{ let __nm_s = x_110;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_78d0d399::C0 => {
r_196 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_kf90aed81();
}
__nm_Tstd_Option_78d0d399::C1(__f0) => {
let mut v_195: Tstrata_types_Result_cb42b998;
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
__nm_Tstrata_types_Result_cb42b998::C0(__f0) => {
let mut v_197: Tstd_Option_e029f5cd;
let mut r_199: Tstrata_types_Result_af9d5fe1;
let mut r_208: Tstrata_types_Result_7ab096cd;
v_197 = __f0;
{ let __nm_s = x_118;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cd06b2a2::C0 => {
r_199 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k7934cad5();
}
__nm_Tstd_Option_cd06b2a2::C1(__f0) => {
let mut v_198: Tstrata_types_Result_af9d5fe1;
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
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
let mut v_200: Tstd_Option_e67dac91;
let mut r_202: Tstrata_types_Result_ea449559;
let mut r_206: Tstrata_types_Result_7ab096cd;
v_200 = __f0;
{ let __nm_s = x_126;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_08822b34::C0 => {
r_202 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k65c088cb();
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
let mut t_204: Tstrata_types_SegmentDecl;
v_203 = __f0;
t_204 = Tstrata_types_SegmentDecl { f_0: v_188, f_1: v_191, f_2: v_194, f_3: v_197, f_4: v_200, f_5: v_203 };
r_206 = Tstrata_types_Result_7ab096cd { v: Arc::new(__nm_Tstrata_types_Result_7ab096cd::C0(t_204)) };
}
__nm_Tstrata_types_Result_ea449559::C1(__f0) => {
let mut v_205: Arc<String>;
v_205 = __f0;
r_206 = Tstrata_types_Result_7ab096cd { v: Arc::new(__nm_Tstrata_types_Result_7ab096cd::C1(v_205)) };
}
_ => {
__nm_trap();
}
}
}
r_208 = r_206;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_207: Arc<String>;
v_207 = __f0;
r_208 = Tstrata_types_Result_7ab096cd { v: Arc::new(__nm_Tstrata_types_Result_7ab096cd::C1(v_207)) };
}
_ => {
__nm_trap();
}
}
}
r_210 = r_208;
}
__nm_Tstrata_types_Result_cb42b998::C1(__f0) => {
let mut v_209: Arc<String>;
v_209 = __f0;
r_210 = Tstrata_types_Result_7ab096cd { v: Arc::new(__nm_Tstrata_types_Result_7ab096cd::C1(v_209)) };
}
_ => {
__nm_trap();
}
}
}
r_212 = r_210;
}
__nm_Tstrata_types_Result_b7d14d2c::C1(__f0) => {
let mut v_211: Arc<String>;
v_211 = __f0;
r_212 = Tstrata_types_Result_7ab096cd { v: Arc::new(__nm_Tstrata_types_Result_7ab096cd::C1(v_211)) };
}
_ => {
__nm_trap();
}
}
}
r_214 = r_212;
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_213: Arc<String>;
v_213 = __f0;
r_214 = Tstrata_types_Result_7ab096cd { v: Arc::new(__nm_Tstrata_types_Result_7ab096cd::C1(v_213)) };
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
r_216 = Tstrata_types_Result_7ab096cd { v: Arc::new(__nm_Tstrata_types_Result_7ab096cd::C1(v_215)) };
}
_ => {
__nm_trap();
}
}
}
r_218 = r_216;
return r_218;
}

pub fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_o3(mut v_106: Tstrata_types_Json) -> Tstd_Option_78d0d399 {
let mut t_107: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_248e2173>;
let mut t_108: Tstrata_types_Result_cb42b998;
let mut r_109: Tstd_Option_78d0d399;
t_107 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_248e2173 { k_strata_kernel_json_de_u32_8630af84(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_248e2173>) };
t_108 = k_strata_kernel_json_de_option_8dbdf0f4_u(t_107, v_106);
r_109 = Tstd_Option_78d0d399 { v: Arc::new(__nm_Tstd_Option_78d0d399::C1(t_108)) };
return r_109;
}

pub fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_o4(mut v_114: Tstrata_types_Json) -> Tstd_Option_cd06b2a2 {
let mut t_115: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_116: Tstrata_types_Result_af9d5fe1;
let mut r_117: Tstd_Option_cd06b2a2;
t_115 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_116 = k_strata_kernel_json_de_option_4b37a427_u(t_115, v_114);
r_117 = Tstd_Option_cd06b2a2 { v: Arc::new(__nm_Tstd_Option_cd06b2a2::C1(t_116)) };
return r_117;
}

pub fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_o5(mut v_122: Tstrata_types_Json) -> Tstd_Option_08822b34 {
let mut t_123: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f41683d1>;
let mut t_124: Tstrata_types_Result_ea449559;
let mut r_125: Tstd_Option_08822b34;
t_123 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_f41683d1 { k_strata_kernel_json_de_bool_96e37f39(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f41683d1>) };
t_124 = k_strata_kernel_json_de_option_7fa39452_u(t_123, v_122);
r_125 = Tstd_Option_08822b34 { v: Arc::new(__nm_Tstd_Option_08822b34::C1(t_124)) };
return r_125;
}

pub fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_o6(mut v_128: Tstrata_types_Result_bf59562b, mut x_127: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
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
t_131 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_kacae41ce();
t_132 = Tstd_Tuple2_c93ae201 { f_0: t_131, f_1: v_130 };
r_133 = { let mut __t = x_127; let __v = t_132; __nm_push("strata.kernel.json.de.types.SegmentDecl", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_134 = r_133;
return r_134;
}

pub fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_o7(mut v_136: Tstrata_types_Result_b458f903, mut x_135: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_141: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_142: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_136;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
r_141 = x_135;
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_138: Arc<String>;
let mut t_139: Arc<String>;
let mut t_140: Tstd_Tuple2_c93ae201;
v_138 = __f0;
t_139 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k0df57e55();
t_140 = Tstd_Tuple2_c93ae201 { f_0: t_139, f_1: v_138 };
r_141 = { let mut __t = x_135; let __v = t_140; __nm_push("strata.kernel.json.de.types.SegmentDecl", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_142 = r_141;
return r_142;
}

pub fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_o8(mut v_144: Tstrata_types_Result_b7d14d2c, mut x_143: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_149: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_150: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_144;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b7d14d2c::C0(__f0) => {
r_149 = x_143;
}
__nm_Tstrata_types_Result_b7d14d2c::C1(__f0) => {
let mut v_146: Arc<String>;
let mut t_147: Arc<String>;
let mut t_148: Tstd_Tuple2_c93ae201;
v_146 = __f0;
t_147 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_kbebeb8a8();
t_148 = Tstd_Tuple2_c93ae201 { f_0: t_147, f_1: v_146 };
r_149 = { let mut __t = x_143; let __v = t_148; __nm_push("strata.kernel.json.de.types.SegmentDecl", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_150 = r_149;
return r_150;
}

pub fn k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_o9(mut v_152: Tstrata_types_Result_cb42b998, mut x_151: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_157: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_158: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_152;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cb42b998::C0(__f0) => {
r_157 = x_151;
}
__nm_Tstrata_types_Result_cb42b998::C1(__f0) => {
let mut v_154: Arc<String>;
let mut t_155: Arc<String>;
let mut t_156: Tstd_Tuple2_c93ae201;
v_154 = __f0;
t_155 = k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc_k0596600d();
t_156 = Tstd_Tuple2_c93ae201 { f_0: t_155, f_1: v_154 };
r_157 = { let mut __t = x_151; let __v = t_156; __nm_push("strata.kernel.json.de.types.SegmentDecl", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_158 = r_157;
return r_158;
}

pub fn k_strata_kernel_json_de_types_SegmentKey_bdeaaf31(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_5974e53d {
let mut t_0: Tstrata_types_Result_bf59562b;
let mut r_14: Tstrata_types_Result_5974e53d;
t_0 = k_strata_kernel_json_de_str_172dcb3a(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_1: Arc<String>;
let mut t_2: Tstrata_types_Result_0056f6ab;
let mut r_12: Tstrata_types_Result_5974e53d;
v_1 = __f0;
t_2 = k_strata_kernel_model_SegmentKey_new_3cf3e904(v_1);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0056f6ab::C0(__f0) => {
let mut v_3: Tstrata_types_SegmentKey;
v_3 = __f0;
r_12 = Tstrata_types_Result_5974e53d { v: Arc::new(__nm_Tstrata_types_Result_5974e53d::C0(v_3)) };
}
__nm_Tstrata_types_Result_0056f6ab::C1(__f0) => {
let mut v_4: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
v_4 = __f0;
t_5 = k_strata_kernel_json_de_types_SegmentKey_bdeaaf31_k803eb679();
t_6 = __nm_cat(t_5, &*{v_4.f_0});
t_7 = k_strata_kernel_json_de_types_SegmentKey_bdeaaf31_k37992bfd();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = __nm_cat(t_8, &*{v_4.f_1});
t_10 = k_strata_kernel_json_de_types_SegmentKey_bdeaaf31_k0aafbc24();
t_11 = __nm_cat(t_9, &*{t_10});
r_12 = Tstrata_types_Result_5974e53d { v: Arc::new(__nm_Tstrata_types_Result_5974e53d::C1(t_11)) };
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
r_14 = Tstrata_types_Result_5974e53d { v: Arc::new(__nm_Tstrata_types_Result_5974e53d::C1(v_13)) };
}
_ => {
__nm_trap();
}
}
}
return r_14;
}

fn k_strata_kernel_json_de_types_SegmentKey_bdeaaf31_k0aafbc24__nm_init() -> Arc<String> {
return Arc::new(String::from(" constraint"));
}

pub fn k_strata_kernel_json_de_types_SegmentKey_bdeaaf31_k0aafbc24() -> Arc<String> { __nm_konst(15748023810943497948u64, "k_strata_kernel_json_de_types_SegmentKey_bdeaaf31_k0aafbc24", k_strata_kernel_json_de_types_SegmentKey_bdeaaf31_k0aafbc24__nm_init) }

fn k_strata_kernel_json_de_types_SegmentKey_bdeaaf31_k37992bfd__nm_init() -> Arc<String> {
return Arc::new(String::from(" breaks its "));
}

pub fn k_strata_kernel_json_de_types_SegmentKey_bdeaaf31_k37992bfd() -> Arc<String> { __nm_konst(3953509436365354350u64, "k_strata_kernel_json_de_types_SegmentKey_bdeaaf31_k37992bfd", k_strata_kernel_json_de_types_SegmentKey_bdeaaf31_k37992bfd__nm_init) }

fn k_strata_kernel_json_de_types_SegmentKey_bdeaaf31_k803eb679__nm_init() -> Arc<String> {
return Arc::new(String::from("a value of type "));
}

pub fn k_strata_kernel_json_de_types_SegmentKey_bdeaaf31_k803eb679() -> Arc<String> { __nm_konst(5446682824168788741u64, "k_strata_kernel_json_de_types_SegmentKey_bdeaaf31_k803eb679", k_strata_kernel_json_de_types_SegmentKey_bdeaaf31_k803eb679__nm_init) }

pub fn k_strata_kernel_json_de_types_SeparationDe_7eddec05(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_b1c04f2e {
let mut r_183: Tstrata_types_Result_b1c04f2e;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_183 = k_strata_kernel_json_de_types_SeparationDe_7eddec05_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_68: Tstd_Map_3e2222ea;
v_68 = __f0.clone();
r_183 = k_strata_kernel_json_de_types_SeparationDe_7eddec05_o1(v_68);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_SeparationDe_7eddec05_k874c9d77();
r_183 = k_strata_kernel_json_de_invalid_d192a202_u(a0, t_0);
}
}
}
return r_183;
}

fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_k0480f1ad__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `right_duty`")))) };
}

pub fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_k0480f1ad() -> Tstrata_types_Result_bf59562b { __nm_konst(6596980978412939574u64, "k_strata_kernel_json_de_types_SeparationDe_7eddec05_k0480f1ad", k_strata_kernel_json_de_types_SeparationDe_7eddec05_k0480f1ad__nm_init) }

fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_k05bed6f5__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("invalid length 2, expected struct SeparationDef with 5 elements")))) };
}

pub fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_k05bed6f5() -> Tstrata_types_Result_bf59562b { __nm_konst(4283196507928730762u64, "k_strata_kernel_json_de_types_SeparationDe_7eddec05_k05bed6f5", k_strata_kernel_json_de_types_SeparationDe_7eddec05_k05bed6f5__nm_init) }

fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_k0f516820__nm_init() -> Tstrata_types_Result_207141a8 {
return Tstrata_types_Result_207141a8 { v: Arc::new(__nm_Tstrata_types_Result_207141a8::C1(Arc::new(String::from("invalid length 0, expected struct SeparationDef with 5 elements")))) };
}

pub fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_k0f516820() -> Tstrata_types_Result_207141a8 { __nm_konst(15896559121460149802u64, "k_strata_kernel_json_de_types_SeparationDe_7eddec05_k0f516820", k_strata_kernel_json_de_types_SeparationDe_7eddec05_k0f516820__nm_init) }

fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_k107313cf__nm_init() -> Tstd_Option_f2e77094 {
return Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C0) };
}

pub fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_k107313cf() -> Tstd_Option_f2e77094 { __nm_konst(12534718266792030476u64, "k_strata_kernel_json_de_types_SeparationDe_7eddec05_k107313cf", k_strata_kernel_json_de_types_SeparationDe_7eddec05_k107313cf__nm_init) }

fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_k2a015f3c__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_k2a015f3c() -> Arc<String> { __nm_konst(2610791932821488464u64, "k_strata_kernel_json_de_types_SeparationDe_7eddec05_k2a015f3c", k_strata_kernel_json_de_types_SeparationDe_7eddec05_k2a015f3c__nm_init) }

fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_k2b80fd83__nm_init() -> Tstd_Option_00d63988 {
return Tstd_Option_00d63988 { v: Arc::new(__nm_Tstd_Option_00d63988::C0) };
}

pub fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_k2b80fd83() -> Tstd_Option_00d63988 { __nm_konst(2050228617878347757u64, "k_strata_kernel_json_de_types_SeparationDe_7eddec05_k2b80fd83", k_strata_kernel_json_de_types_SeparationDe_7eddec05_k2b80fd83__nm_init) }

fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_k2bcdcda9__nm_init() -> Tstrata_types_Result_207141a8 {
return Tstrata_types_Result_207141a8 { v: Arc::new(__nm_Tstrata_types_Result_207141a8::C1(Arc::new(String::from("missing field `id`")))) };
}

pub fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_k2bcdcda9() -> Tstrata_types_Result_207141a8 { __nm_konst(17980468832279703921u64, "k_strata_kernel_json_de_types_SeparationDe_7eddec05_k2bcdcda9", k_strata_kernel_json_de_types_SeparationDe_7eddec05_k2bcdcda9__nm_init) }

fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_k3dfce00c__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_k3dfce00c() -> Tstd_Option_28373926 { __nm_konst(5577606997474980221u64, "k_strata_kernel_json_de_types_SeparationDe_7eddec05_k3dfce00c", k_strata_kernel_json_de_types_SeparationDe_7eddec05_k3dfce00c__nm_init) }

fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_k436dc295__nm_init() -> Tstrata_types_Result_8b90c127 {
return Tstrata_types_Result_8b90c127 { v: Arc::new(__nm_Tstrata_types_Result_8b90c127::C1(Arc::new(String::from("invalid length 3, expected struct SeparationDef with 5 elements")))) };
}

pub fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_k436dc295() -> Tstrata_types_Result_8b90c127 { __nm_konst(7961138860987862857u64, "k_strata_kernel_json_de_types_SeparationDe_7eddec05_k436dc295", k_strata_kernel_json_de_types_SeparationDe_7eddec05_k436dc295__nm_init) }

fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_k48237eb7__nm_init() -> Arc<String> {
return Arc::new(String::from("left_duty"));
}

pub fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_k48237eb7() -> Arc<String> { __nm_konst(17372643553436727949u64, "k_strata_kernel_json_de_types_SeparationDe_7eddec05_k48237eb7", k_strata_kernel_json_de_types_SeparationDe_7eddec05_k48237eb7__nm_init) }

fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_k50b115e4__nm_init() -> Arc<String> {
return Arc::new(String::from("id"));
}

pub fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_k50b115e4() -> Arc<String> { __nm_konst(9680680364100452595u64, "k_strata_kernel_json_de_types_SeparationDe_7eddec05_k50b115e4", k_strata_kernel_json_de_types_SeparationDe_7eddec05_k50b115e4__nm_init) }

fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_k54108e1c__nm_init() -> Tstrata_types_Result_8b90c127 {
return Tstrata_types_Result_8b90c127 { v: Arc::new(__nm_Tstrata_types_Result_8b90c127::C1(Arc::new(String::from("missing field `left`")))) };
}

pub fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_k54108e1c() -> Tstrata_types_Result_8b90c127 { __nm_konst(11171152379535262110u64, "k_strata_kernel_json_de_types_SeparationDe_7eddec05_k54108e1c", k_strata_kernel_json_de_types_SeparationDe_7eddec05_k54108e1c__nm_init) }

fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_k6d7c3474__nm_init() -> Arc<String> {
return Arc::new(String::from("left"));
}

pub fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_k6d7c3474() -> Arc<String> { __nm_konst(5768986011744146857u64, "k_strata_kernel_json_de_types_SeparationDe_7eddec05_k6d7c3474", k_strata_kernel_json_de_types_SeparationDe_7eddec05_k6d7c3474__nm_init) }

fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_k74f157f5__nm_init() -> Tstrata_types_Result_8b90c127 {
return Tstrata_types_Result_8b90c127 { v: Arc::new(__nm_Tstrata_types_Result_8b90c127::C1(Arc::new(String::from("invalid length 1, expected struct SeparationDef with 5 elements")))) };
}

pub fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_k74f157f5() -> Tstrata_types_Result_8b90c127 { __nm_konst(10991066454720253700u64, "k_strata_kernel_json_de_types_SeparationDe_7eddec05_k74f157f5", k_strata_kernel_json_de_types_SeparationDe_7eddec05_k74f157f5__nm_init) }

fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_k79ec9f0d__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_k79ec9f0d() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(7913829617619923502u64, "k_strata_kernel_json_de_types_SeparationDe_7eddec05_k79ec9f0d", k_strata_kernel_json_de_types_SeparationDe_7eddec05_k79ec9f0d__nm_init) }

fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_k874c9d77__nm_init() -> Arc<String> {
return Arc::new(String::from("struct SeparationDef"));
}

pub fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_k874c9d77() -> Arc<String> { __nm_konst(6701093564128566360u64, "k_strata_kernel_json_de_types_SeparationDe_7eddec05_k874c9d77", k_strata_kernel_json_de_types_SeparationDe_7eddec05_k874c9d77__nm_init) }

fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_ka31ff74c__nm_init() -> Arc<String> {
return Arc::new(String::from("right_duty"));
}

pub fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_ka31ff74c() -> Arc<String> { __nm_konst(9372131816215673532u64, "k_strata_kernel_json_de_types_SeparationDe_7eddec05_ka31ff74c", k_strata_kernel_json_de_types_SeparationDe_7eddec05_ka31ff74c__nm_init) }

fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_ka7237158__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_ka7237158() -> Arc<String> { __nm_konst(16119281184463593219u64, "k_strata_kernel_json_de_types_SeparationDe_7eddec05_ka7237158", k_strata_kernel_json_de_types_SeparationDe_7eddec05_ka7237158__nm_init) }

fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_kba8765ac__nm_init() -> Tstd_Option_10686823 {
return Tstd_Option_10686823 { v: Arc::new(__nm_Tstd_Option_10686823::C0) };
}

pub fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_kba8765ac() -> Tstd_Option_10686823 { __nm_konst(15163163555858595866u64, "k_strata_kernel_json_de_types_SeparationDe_7eddec05_kba8765ac", k_strata_kernel_json_de_types_SeparationDe_7eddec05_kba8765ac__nm_init) }

fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_kbef64f68__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("invalid length 4, expected struct SeparationDef with 5 elements")))) };
}

pub fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_kbef64f68() -> Tstrata_types_Result_bf59562b { __nm_konst(13367981983402408777u64, "k_strata_kernel_json_de_types_SeparationDe_7eddec05_kbef64f68", k_strata_kernel_json_de_types_SeparationDe_7eddec05_kbef64f68__nm_init) }

fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_kd0c4c862__nm_init() -> Arc<String> {
return Arc::new(String::from("right"));
}

pub fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_kd0c4c862() -> Arc<String> { __nm_konst(613883173165011652u64, "k_strata_kernel_json_de_types_SeparationDe_7eddec05_kd0c4c862", k_strata_kernel_json_de_types_SeparationDe_7eddec05_kd0c4c862__nm_init) }

fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_kd971d0a7__nm_init() -> Tstrata_types_Result_8b90c127 {
return Tstrata_types_Result_8b90c127 { v: Arc::new(__nm_Tstrata_types_Result_8b90c127::C1(Arc::new(String::from("missing field `right`")))) };
}

pub fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_kd971d0a7() -> Tstrata_types_Result_8b90c127 { __nm_konst(9326935765502748944u64, "k_strata_kernel_json_de_types_SeparationDe_7eddec05_kd971d0a7", k_strata_kernel_json_de_types_SeparationDe_7eddec05_kd971d0a7__nm_init) }

fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_kf1fd8085__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `left_duty`")))) };
}

pub fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_kf1fd8085() -> Tstrata_types_Result_bf59562b { __nm_konst(11847149622497074510u64, "k_strata_kernel_json_de_types_SeparationDe_7eddec05_kf1fd8085", k_strata_kernel_json_de_types_SeparationDe_7eddec05_kf1fd8085__nm_init) }

pub fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_b1c04f2e {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_207141a8;
let mut x_15: Tstrata_types_Result_207141a8;
let mut r_67: Tstrata_types_Result_b1c04f2e;
let mut r_183: Tstrata_types_Result_b1c04f2e;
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
__nm_fail("strata.kernel.json.de.types.SeparationDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_types_SeparationId_4a06b681(t_13);
} else {
r_14 = k_strata_kernel_json_de_types_SeparationDe_7eddec05_k0f516820();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_207141a8::C0(__f0) => {
let mut v_16: Tstrata_types_SeparationId;
let mut t_17: Big;
let mut t_18: u8;
let mut r_22: Tstrata_types_Result_8b90c127;
let mut x_23: Tstrata_types_Result_8b90c127;
let mut r_65: Tstrata_types_Result_b1c04f2e;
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
__nm_fail("strata.kernel.json.de.types.SeparationDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_21 = v_7[__nm_ix(((__nm_btos(t_19)) as u64))].clone();
r_22 = k_strata_kernel_json_de_types_CapabilityNa_ec380166(t_21);
} else {
r_22 = k_strata_kernel_json_de_types_SeparationDe_7eddec05_k74f157f5();
}
x_23 = r_22;
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8b90c127::C0(__f0) => {
let mut v_24: Tstrata_types_CapabilityName;
let mut t_25: Big;
let mut t_26: u8;
let mut r_30: Tstrata_types_Result_bf59562b;
let mut x_31: Tstrata_types_Result_bf59562b;
let mut r_63: Tstrata_types_Result_b1c04f2e;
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
__nm_fail("strata.kernel.json.de.types.SeparationDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_29 = v_7[__nm_ix(((__nm_btos(t_27)) as u64))].clone();
r_30 = k_strata_kernel_json_de_str_172dcb3a(t_29);
} else {
r_30 = k_strata_kernel_json_de_types_SeparationDe_7eddec05_k05bed6f5();
}
x_31 = r_30;
{ let __nm_s = x_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_32: Arc<String>;
let mut t_33: Big;
let mut t_34: u8;
let mut r_38: Tstrata_types_Result_8b90c127;
let mut x_39: Tstrata_types_Result_8b90c127;
let mut r_61: Tstrata_types_Result_b1c04f2e;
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
__nm_fail("strata.kernel.json.de.types.SeparationDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_37 = v_7[__nm_ix(((__nm_btos(t_35)) as u64))].clone();
r_38 = k_strata_kernel_json_de_types_CapabilityNa_ec380166(t_37);
} else {
r_38 = k_strata_kernel_json_de_types_SeparationDe_7eddec05_k436dc295();
}
x_39 = r_38;
{ let __nm_s = x_39;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8b90c127::C0(__f0) => {
let mut v_40: Tstrata_types_CapabilityName;
let mut t_41: Big;
let mut t_42: u8;
let mut r_46: Tstrata_types_Result_bf59562b;
let mut x_47: Tstrata_types_Result_bf59562b;
let mut r_59: Tstrata_types_Result_b1c04f2e;
v_40 = __f0;
t_41 = Big::S(4i64);
t_42 = __nm_blt(t_41, x_8.clone());
if (t_42) != 0 {
let mut t_43: Big;
let mut t_44: Big;
let mut t_45: Tstrata_types_Json;
t_43 = Big::S(4i64);
t_44 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_43.clone(), Big::S(0i64))) | (__nm_ble(t_44, t_43.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.SeparationDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_45 = {v_7}[__nm_ix(((__nm_btos(t_43)) as u64))].clone();
r_46 = k_strata_kernel_json_de_str_172dcb3a(t_45);
} else {
r_46 = k_strata_kernel_json_de_types_SeparationDe_7eddec05_kbef64f68();
}
x_47 = r_46;
{ let __nm_s = x_47;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_48: Arc<String>;
let mut t_49: Big;
let mut t_50: u8;
let mut r_57: Tstrata_types_Result_b1c04f2e;
v_48 = __f0;
t_49 = Big::S(5i64);
t_50 = __nm_blt(t_49, x_8.clone());
if (t_50) != 0 {
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
let mut t_53: Arc<String>;
let mut t_54: Arc<String>;
let mut t_55: Arc<String>;
t_51 = k_strata_kernel_json_de_types_SeparationDe_7eddec05_k2a015f3c();
t_52 = __nm_bdec(x_8);
t_53 = __nm_cat(t_51, &*{t_52});
t_54 = k_strata_kernel_json_de_types_SeparationDe_7eddec05_ka7237158();
t_55 = __nm_cat(t_53, &*{t_54});
r_57 = Tstrata_types_Result_b1c04f2e { v: Arc::new(__nm_Tstrata_types_Result_b1c04f2e::C1(t_55)) };
} else {
let mut t_56: Tstrata_types_SeparationDef;
t_56 = Tstrata_types_SeparationDef { f_0: v_16, f_1: v_24, f_2: v_32, f_3: v_40, f_4: v_48 };
r_57 = Tstrata_types_Result_b1c04f2e { v: Arc::new(__nm_Tstrata_types_Result_b1c04f2e::C0(t_56)) };
}
r_59 = r_57;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_58: Arc<String>;
v_58 = __f0;
r_59 = Tstrata_types_Result_b1c04f2e { v: Arc::new(__nm_Tstrata_types_Result_b1c04f2e::C1(v_58)) };
}
_ => {
__nm_trap();
}
}
}
r_61 = r_59;
}
__nm_Tstrata_types_Result_8b90c127::C1(__f0) => {
let mut v_60: Arc<String>;
v_60 = __f0;
r_61 = Tstrata_types_Result_b1c04f2e { v: Arc::new(__nm_Tstrata_types_Result_b1c04f2e::C1(v_60)) };
}
_ => {
__nm_trap();
}
}
}
r_63 = r_61;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_62: Arc<String>;
v_62 = __f0;
r_63 = Tstrata_types_Result_b1c04f2e { v: Arc::new(__nm_Tstrata_types_Result_b1c04f2e::C1(v_62)) };
}
_ => {
__nm_trap();
}
}
}
r_65 = r_63;
}
__nm_Tstrata_types_Result_8b90c127::C1(__f0) => {
let mut v_64: Arc<String>;
v_64 = __f0;
r_65 = Tstrata_types_Result_b1c04f2e { v: Arc::new(__nm_Tstrata_types_Result_b1c04f2e::C1(v_64)) };
}
_ => {
__nm_trap();
}
}
}
r_67 = r_65;
}
__nm_Tstrata_types_Result_207141a8::C1(__f0) => {
let mut v_66: Arc<String>;
v_66 = __f0;
r_67 = Tstrata_types_Result_b1c04f2e { v: Arc::new(__nm_Tstrata_types_Result_b1c04f2e::C1(v_66)) };
}
_ => {
__nm_trap();
}
}
}
r_183 = r_67;
return r_183;
}

pub fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_o1(mut v_68: Tstd_Map_3e2222ea) -> Tstrata_types_Result_b1c04f2e {
let mut t_69: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_70: Arc<String>;
let mut t_71: Tstd_Option_3ee93bd4;
let mut r_74: Tstd_Option_00d63988;
let mut x_75: Tstd_Option_00d63988;
let mut t_76: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_77: Arc<String>;
let mut t_78: Tstd_Option_3ee93bd4;
let mut r_81: Tstd_Option_10686823;
let mut x_82: Tstd_Option_10686823;
let mut t_83: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_84: Arc<String>;
let mut t_85: Tstd_Option_3ee93bd4;
let mut r_88: Tstd_Option_f2e77094;
let mut x_89: Tstd_Option_f2e77094;
let mut t_90: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_91: Arc<String>;
let mut t_92: Tstd_Option_3ee93bd4;
let mut r_95: Tstd_Option_10686823;
let mut x_96: Tstd_Option_10686823;
let mut t_97: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_98: Arc<String>;
let mut t_99: Tstd_Option_3ee93bd4;
let mut r_102: Tstd_Option_f2e77094;
let mut x_103: Tstd_Option_f2e77094;
let mut x_104: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_111: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_112: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_119: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_120: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_127: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_128: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_135: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_136: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_143: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_144: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_145: Tstd_Option_28373926;
let mut t_146: Tstd_Option_28373926;
let mut t_148: u64;
let mut t_149: u64;
let mut r_182: Tstrata_types_Result_b1c04f2e;
let mut r_183: Tstrata_types_Result_b1c04f2e;
t_69 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_70 = k_strata_kernel_json_de_types_SeparationDe_7eddec05_k50b115e4();
t_71 = k_std_map_get_a108ffd7_u(t_69, v_68.clone(), t_70);
{ let __nm_s = t_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_74 = k_strata_kernel_json_de_types_SeparationDe_7eddec05_k2b80fd83();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_72: Tstrata_types_Json;
let mut t_73: Tstrata_types_Result_207141a8;
v_72 = __f0;
t_73 = k_strata_kernel_json_de_types_SeparationId_4a06b681(v_72);
r_74 = Tstd_Option_00d63988 { v: Arc::new(__nm_Tstd_Option_00d63988::C1(t_73)) };
}
_ => {
__nm_trap();
}
}
}
x_75 = r_74;
t_76 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_77 = k_strata_kernel_json_de_types_SeparationDe_7eddec05_k6d7c3474();
t_78 = k_std_map_get_a108ffd7_u(t_76, v_68.clone(), t_77);
{ let __nm_s = t_78;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_81 = k_strata_kernel_json_de_types_SeparationDe_7eddec05_kba8765ac();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_79: Tstrata_types_Json;
let mut t_80: Tstrata_types_Result_8b90c127;
v_79 = __f0;
t_80 = k_strata_kernel_json_de_types_CapabilityNa_ec380166(v_79);
r_81 = Tstd_Option_10686823 { v: Arc::new(__nm_Tstd_Option_10686823::C1(t_80)) };
}
_ => {
__nm_trap();
}
}
}
x_82 = r_81;
t_83 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_84 = k_strata_kernel_json_de_types_SeparationDe_7eddec05_k48237eb7();
t_85 = k_std_map_get_a108ffd7_u(t_83, v_68.clone(), t_84);
{ let __nm_s = t_85;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_88 = k_strata_kernel_json_de_types_SeparationDe_7eddec05_k107313cf();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_86: Tstrata_types_Json;
let mut t_87: Tstrata_types_Result_bf59562b;
v_86 = __f0;
t_87 = k_strata_kernel_json_de_str_172dcb3a(v_86);
r_88 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_87)) };
}
_ => {
__nm_trap();
}
}
}
x_89 = r_88;
t_90 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_91 = k_strata_kernel_json_de_types_SeparationDe_7eddec05_kd0c4c862();
t_92 = k_std_map_get_a108ffd7_u(t_90, v_68.clone(), t_91);
{ let __nm_s = t_92;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_95 = k_strata_kernel_json_de_types_SeparationDe_7eddec05_kba8765ac();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_93: Tstrata_types_Json;
let mut t_94: Tstrata_types_Result_8b90c127;
v_93 = __f0;
t_94 = k_strata_kernel_json_de_types_CapabilityNa_ec380166(v_93);
r_95 = Tstd_Option_10686823 { v: Arc::new(__nm_Tstd_Option_10686823::C1(t_94)) };
}
_ => {
__nm_trap();
}
}
}
x_96 = r_95;
t_97 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_98 = k_strata_kernel_json_de_types_SeparationDe_7eddec05_ka31ff74c();
t_99 = k_std_map_get_a108ffd7_u(t_97, v_68, t_98);
{ let __nm_s = t_99;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_102 = k_strata_kernel_json_de_types_SeparationDe_7eddec05_k107313cf();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_100: Tstrata_types_Json;
let mut t_101: Tstrata_types_Result_bf59562b;
v_100 = __f0;
t_101 = k_strata_kernel_json_de_str_172dcb3a(v_100);
r_102 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_101)) };
}
_ => {
__nm_trap();
}
}
}
x_103 = r_102;
x_104 = k_strata_kernel_json_de_types_SeparationDe_7eddec05_k79ec9f0d();
{ let __nm_s = x_75.clone();
match &*__nm_s.v {
__nm_Tstd_Option_00d63988::C0 => {
r_111 = x_104;
}
__nm_Tstd_Option_00d63988::C1(__f0) => {
let mut v_105: Tstrata_types_Result_207141a8;
v_105 = __f0.clone();
r_111 = k_strata_kernel_json_de_types_SeparationDe_7eddec05_o3(v_105, x_104);
}
_ => {
__nm_trap();
}
}
}
x_112 = r_111;
{ let __nm_s = x_82.clone();
match &*__nm_s.v {
__nm_Tstd_Option_10686823::C0 => {
r_119 = x_112;
}
__nm_Tstd_Option_10686823::C1(__f0) => {
let mut v_113: Tstrata_types_Result_8b90c127;
v_113 = __f0.clone();
r_119 = k_strata_kernel_json_de_types_SeparationDe_7eddec05_o4(v_113, x_112);
}
_ => {
__nm_trap();
}
}
}
x_120 = r_119;
{ let __nm_s = x_89.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_127 = x_120;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_121: Tstrata_types_Result_bf59562b;
v_121 = __f0.clone();
r_127 = k_strata_kernel_json_de_types_SeparationDe_7eddec05_o5(v_121, x_120);
}
_ => {
__nm_trap();
}
}
}
x_128 = r_127;
{ let __nm_s = x_96.clone();
match &*__nm_s.v {
__nm_Tstd_Option_10686823::C0 => {
r_135 = x_128;
}
__nm_Tstd_Option_10686823::C1(__f0) => {
let mut v_129: Tstrata_types_Result_8b90c127;
v_129 = __f0.clone();
r_135 = k_strata_kernel_json_de_types_SeparationDe_7eddec05_o6(v_129, x_128);
}
_ => {
__nm_trap();
}
}
}
x_136 = r_135;
{ let __nm_s = x_103.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_143 = x_136;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_137: Tstrata_types_Result_bf59562b;
v_137 = __f0.clone();
r_143 = k_strata_kernel_json_de_types_SeparationDe_7eddec05_o7(v_137, x_136);
}
_ => {
__nm_trap();
}
}
}
x_144 = r_143;
t_145 = k_strata_kernel_json_de_types_SeparationDe_7eddec05_k3dfce00c();
t_146 = t_145;
t_148 = 0u64;
t_149 = (x_144.len() as u64);
'l_L_150: loop {
__nm_tick("strata.kernel.json.de.types.SeparationDef");
let mut t_147: Tstd_Tuple2_c93ae201;
let mut r_154: Tstd_Option_28373926;
if ((((t_148) >= (t_149)) as u8)) != 0 {
break 'l_L_150;
} else {
}
t_147 = x_144[__nm_ix(t_148)].clone();
{ let __nm_s = t_146.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_154 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_147)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_151: Tstd_Tuple2_c93ae201;
v_151 = __f0.clone();
r_154 = k_strata_kernel_json_de_types_SeparationDe_7eddec05_o8(t_147, v_151, t_146);
}
_ => {
__nm_trap();
}
}
}
t_146 = r_154;
t_148 = (t_148).wrapping_add(1u64);
}
{ let __nm_s = t_146;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
r_182 = k_strata_kernel_json_de_types_SeparationDe_7eddec05_o2(x_75, x_82, x_89, x_96, x_103);
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_181: Tstd_Tuple2_c93ae201;
v_181 = __f0;
r_182 = Tstrata_types_Result_b1c04f2e { v: Arc::new(__nm_Tstrata_types_Result_b1c04f2e::C1(v_181.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_183 = r_182;
return r_183;
}

pub fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_o2(mut x_75: Tstd_Option_00d63988, mut x_82: Tstd_Option_10686823, mut x_89: Tstd_Option_f2e77094, mut x_96: Tstd_Option_10686823, mut x_103: Tstd_Option_f2e77094) -> Tstrata_types_Result_b1c04f2e {
let mut r_156: Tstrata_types_Result_207141a8;
let mut r_180: Tstrata_types_Result_b1c04f2e;
let mut r_182: Tstrata_types_Result_b1c04f2e;
{ let __nm_s = x_75;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_00d63988::C0 => {
r_156 = k_strata_kernel_json_de_types_SeparationDe_7eddec05_k2bcdcda9();
}
__nm_Tstd_Option_00d63988::C1(__f0) => {
let mut v_155: Tstrata_types_Result_207141a8;
v_155 = __f0;
r_156 = v_155;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_156;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_207141a8::C0(__f0) => {
let mut v_157: Tstrata_types_SeparationId;
let mut r_159: Tstrata_types_Result_8b90c127;
let mut r_178: Tstrata_types_Result_b1c04f2e;
v_157 = __f0;
{ let __nm_s = x_82;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_10686823::C0 => {
r_159 = k_strata_kernel_json_de_types_SeparationDe_7eddec05_k54108e1c();
}
__nm_Tstd_Option_10686823::C1(__f0) => {
let mut v_158: Tstrata_types_Result_8b90c127;
v_158 = __f0;
r_159 = v_158;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_159;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8b90c127::C0(__f0) => {
let mut v_160: Tstrata_types_CapabilityName;
let mut r_162: Tstrata_types_Result_bf59562b;
let mut r_176: Tstrata_types_Result_b1c04f2e;
v_160 = __f0;
{ let __nm_s = x_89;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_162 = k_strata_kernel_json_de_types_SeparationDe_7eddec05_kf1fd8085();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_161: Tstrata_types_Result_bf59562b;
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
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_163: Arc<String>;
let mut r_165: Tstrata_types_Result_8b90c127;
let mut r_174: Tstrata_types_Result_b1c04f2e;
v_163 = __f0;
{ let __nm_s = x_96;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_10686823::C0 => {
r_165 = k_strata_kernel_json_de_types_SeparationDe_7eddec05_kd971d0a7();
}
__nm_Tstd_Option_10686823::C1(__f0) => {
let mut v_164: Tstrata_types_Result_8b90c127;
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
__nm_Tstrata_types_Result_8b90c127::C0(__f0) => {
let mut v_166: Tstrata_types_CapabilityName;
let mut r_168: Tstrata_types_Result_bf59562b;
let mut r_172: Tstrata_types_Result_b1c04f2e;
v_166 = __f0;
{ let __nm_s = x_103;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_168 = k_strata_kernel_json_de_types_SeparationDe_7eddec05_k0480f1ad();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_167: Tstrata_types_Result_bf59562b;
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
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_169: Arc<String>;
let mut t_170: Tstrata_types_SeparationDef;
v_169 = __f0;
t_170 = Tstrata_types_SeparationDef { f_0: v_157, f_1: v_160, f_2: v_163, f_3: v_166, f_4: v_169 };
r_172 = Tstrata_types_Result_b1c04f2e { v: Arc::new(__nm_Tstrata_types_Result_b1c04f2e::C0(t_170)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_171: Arc<String>;
v_171 = __f0;
r_172 = Tstrata_types_Result_b1c04f2e { v: Arc::new(__nm_Tstrata_types_Result_b1c04f2e::C1(v_171)) };
}
_ => {
__nm_trap();
}
}
}
r_174 = r_172;
}
__nm_Tstrata_types_Result_8b90c127::C1(__f0) => {
let mut v_173: Arc<String>;
v_173 = __f0;
r_174 = Tstrata_types_Result_b1c04f2e { v: Arc::new(__nm_Tstrata_types_Result_b1c04f2e::C1(v_173)) };
}
_ => {
__nm_trap();
}
}
}
r_176 = r_174;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_175: Arc<String>;
v_175 = __f0;
r_176 = Tstrata_types_Result_b1c04f2e { v: Arc::new(__nm_Tstrata_types_Result_b1c04f2e::C1(v_175)) };
}
_ => {
__nm_trap();
}
}
}
r_178 = r_176;
}
__nm_Tstrata_types_Result_8b90c127::C1(__f0) => {
let mut v_177: Arc<String>;
v_177 = __f0;
r_178 = Tstrata_types_Result_b1c04f2e { v: Arc::new(__nm_Tstrata_types_Result_b1c04f2e::C1(v_177)) };
}
_ => {
__nm_trap();
}
}
}
r_180 = r_178;
}
__nm_Tstrata_types_Result_207141a8::C1(__f0) => {
let mut v_179: Arc<String>;
v_179 = __f0;
r_180 = Tstrata_types_Result_b1c04f2e { v: Arc::new(__nm_Tstrata_types_Result_b1c04f2e::C1(v_179)) };
}
_ => {
__nm_trap();
}
}
}
r_182 = r_180;
return r_182;
}

pub fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_o3(mut v_105: Tstrata_types_Result_207141a8, mut x_104: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_110: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_111: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_105;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_207141a8::C0(__f0) => {
r_110 = x_104;
}
__nm_Tstrata_types_Result_207141a8::C1(__f0) => {
let mut v_107: Arc<String>;
let mut t_108: Arc<String>;
let mut t_109: Tstd_Tuple2_c93ae201;
v_107 = __f0;
t_108 = k_strata_kernel_json_de_types_SeparationDe_7eddec05_k50b115e4();
t_109 = Tstd_Tuple2_c93ae201 { f_0: t_108, f_1: v_107 };
r_110 = { let mut __t = x_104; let __v = t_109; __nm_push("strata.kernel.json.de.types.SeparationDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_111 = r_110;
return r_111;
}

pub fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_o4(mut v_113: Tstrata_types_Result_8b90c127, mut x_112: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_118: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_119: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_113;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8b90c127::C0(__f0) => {
r_118 = x_112;
}
__nm_Tstrata_types_Result_8b90c127::C1(__f0) => {
let mut v_115: Arc<String>;
let mut t_116: Arc<String>;
let mut t_117: Tstd_Tuple2_c93ae201;
v_115 = __f0;
t_116 = k_strata_kernel_json_de_types_SeparationDe_7eddec05_k6d7c3474();
t_117 = Tstd_Tuple2_c93ae201 { f_0: t_116, f_1: v_115 };
r_118 = { let mut __t = x_112; let __v = t_117; __nm_push("strata.kernel.json.de.types.SeparationDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_119 = r_118;
return r_119;
}

pub fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_o5(mut v_121: Tstrata_types_Result_bf59562b, mut x_120: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_126: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_127: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_121;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_126 = x_120;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_123: Arc<String>;
let mut t_124: Arc<String>;
let mut t_125: Tstd_Tuple2_c93ae201;
v_123 = __f0;
t_124 = k_strata_kernel_json_de_types_SeparationDe_7eddec05_k48237eb7();
t_125 = Tstd_Tuple2_c93ae201 { f_0: t_124, f_1: v_123 };
r_126 = { let mut __t = x_120; let __v = t_125; __nm_push("strata.kernel.json.de.types.SeparationDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_127 = r_126;
return r_127;
}

pub fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_o6(mut v_129: Tstrata_types_Result_8b90c127, mut x_128: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_134: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_135: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_129;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8b90c127::C0(__f0) => {
r_134 = x_128;
}
__nm_Tstrata_types_Result_8b90c127::C1(__f0) => {
let mut v_131: Arc<String>;
let mut t_132: Arc<String>;
let mut t_133: Tstd_Tuple2_c93ae201;
v_131 = __f0;
t_132 = k_strata_kernel_json_de_types_SeparationDe_7eddec05_kd0c4c862();
t_133 = Tstd_Tuple2_c93ae201 { f_0: t_132, f_1: v_131 };
r_134 = { let mut __t = x_128; let __v = t_133; __nm_push("strata.kernel.json.de.types.SeparationDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_135 = r_134;
return r_135;
}

pub fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_o7(mut v_137: Tstrata_types_Result_bf59562b, mut x_136: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_142: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_143: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_137;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_142 = x_136;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_139: Arc<String>;
let mut t_140: Arc<String>;
let mut t_141: Tstd_Tuple2_c93ae201;
v_139 = __f0;
t_140 = k_strata_kernel_json_de_types_SeparationDe_7eddec05_ka31ff74c();
t_141 = Tstd_Tuple2_c93ae201 { f_0: t_140, f_1: v_139 };
r_142 = { let mut __t = x_136; let __v = t_141; __nm_push("strata.kernel.json.de.types.SeparationDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_143 = r_142;
return r_143;
}

pub fn k_strata_kernel_json_de_types_SeparationDe_7eddec05_o8(mut t_147: Tstd_Tuple2_c93ae201, mut v_151: Tstd_Tuple2_c93ae201, mut t_146: Tstd_Option_28373926) -> Tstd_Option_28373926 {
let mut t_152: u8;
let mut r_153: Tstd_Option_28373926;
let mut r_154: Tstd_Option_28373926;
t_152 = __nm_slt(&*{t_147.f_0.clone()}, &*{v_151.f_0});
if (t_152) != 0 {
r_153 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_147)) };
} else {
r_153 = t_146;
}
r_154 = r_153;
return r_154;
}

pub fn k_strata_kernel_json_de_types_SeparationId_4a06b681(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_207141a8 {
let mut t_0: Tstrata_types_Result_bf59562b;
let mut r_14: Tstrata_types_Result_207141a8;
t_0 = k_strata_kernel_json_de_str_172dcb3a(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_1: Arc<String>;
let mut t_2: Tstrata_types_Result_447eb332;
let mut r_12: Tstrata_types_Result_207141a8;
v_1 = __f0;
t_2 = k_strata_kernel_model_SeparationId_new_dced54f1(v_1);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_447eb332::C0(__f0) => {
let mut v_3: Tstrata_types_SeparationId;
v_3 = __f0;
r_12 = Tstrata_types_Result_207141a8 { v: Arc::new(__nm_Tstrata_types_Result_207141a8::C0(v_3)) };
}
__nm_Tstrata_types_Result_447eb332::C1(__f0) => {
let mut v_4: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
v_4 = __f0;
t_5 = k_strata_kernel_json_de_types_SeparationId_4a06b681_k16dba20a();
t_6 = __nm_cat(t_5, &*{v_4.f_0});
t_7 = k_strata_kernel_json_de_types_SeparationId_4a06b681_k78680b1f();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = __nm_cat(t_8, &*{v_4.f_1});
t_10 = k_strata_kernel_json_de_types_SeparationId_4a06b681_ke585eeed();
t_11 = __nm_cat(t_9, &*{t_10});
r_12 = Tstrata_types_Result_207141a8 { v: Arc::new(__nm_Tstrata_types_Result_207141a8::C1(t_11)) };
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
r_14 = Tstrata_types_Result_207141a8 { v: Arc::new(__nm_Tstrata_types_Result_207141a8::C1(v_13)) };
}
_ => {
__nm_trap();
}
}
}
return r_14;
}

fn k_strata_kernel_json_de_types_SeparationId_4a06b681_k16dba20a__nm_init() -> Arc<String> {
return Arc::new(String::from("a value of type "));
}

pub fn k_strata_kernel_json_de_types_SeparationId_4a06b681_k16dba20a() -> Arc<String> { __nm_konst(15910454612620600446u64, "k_strata_kernel_json_de_types_SeparationId_4a06b681_k16dba20a", k_strata_kernel_json_de_types_SeparationId_4a06b681_k16dba20a__nm_init) }

fn k_strata_kernel_json_de_types_SeparationId_4a06b681_k78680b1f__nm_init() -> Arc<String> {
return Arc::new(String::from(" breaks its "));
}

pub fn k_strata_kernel_json_de_types_SeparationId_4a06b681_k78680b1f() -> Arc<String> { __nm_konst(7826662877984547622u64, "k_strata_kernel_json_de_types_SeparationId_4a06b681_k78680b1f", k_strata_kernel_json_de_types_SeparationId_4a06b681_k78680b1f__nm_init) }

fn k_strata_kernel_json_de_types_SeparationId_4a06b681_ke585eeed__nm_init() -> Arc<String> {
return Arc::new(String::from(" constraint"));
}

pub fn k_strata_kernel_json_de_types_SeparationId_4a06b681_ke585eeed() -> Arc<String> { __nm_konst(2261671792932934930u64, "k_strata_kernel_json_de_types_SeparationId_4a06b681_ke585eeed", k_strata_kernel_json_de_types_SeparationId_4a06b681_ke585eeed__nm_init) }

pub fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_e7c89cd1 {
let mut r_200: Tstrata_types_Result_e7c89cd1;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_5: Arc<String>;
v_5 = __f0.clone();
r_200 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_o0(v_5);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_22: Tstd_Map_3e2222ea;
v_22 = __f0.clone();
r_200 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_o1(v_22);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k1264fb0b();
r_200 = k_strata_kernel_json_de_invalid_97a104e7_u(a0, t_0);
}
}
}
return r_200;
}

fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k1264fb0b__nm_init() -> Arc<String> {
return Arc::new(String::from("string or map"));
}

pub fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k1264fb0b() -> Arc<String> { __nm_konst(12735988941186051027u64, "k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k1264fb0b", k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k1264fb0b__nm_init) }

fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k13a14f11__nm_init() -> Arc<String> {
return Arc::new(String::from("closed"));
}

pub fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k13a14f11() -> Arc<String> { __nm_konst(9096151392798795846u64, "k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k13a14f11", k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k13a14f11__nm_init) }

fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k2a175a18__nm_init() -> Tstrata_types_Result_4dad7280 {
return Tstrata_types_Result_4dad7280 { v: Arc::new(__nm_Tstrata_types_Result_4dad7280::C1(Arc::new(String::from("missing field `min`")))) };
}

pub fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k2a175a18() -> Tstrata_types_Result_4dad7280 { __nm_konst(2597959417487720967u64, "k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k2a175a18", k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k2a175a18__nm_init) }

fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k2d8e239c__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k2d8e239c() -> Tstd_Option_28373926 { __nm_konst(7337786810420738737u64, "k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k2d8e239c", k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k2d8e239c__nm_init) }

fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k2de5d862__nm_init() -> Tstd_Option_6287af5a {
return Tstd_Option_6287af5a { v: Arc::new(__nm_Tstd_Option_6287af5a::C0) };
}

pub fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k2de5d862() -> Tstd_Option_6287af5a { __nm_konst(16708863015508748551u64, "k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k2de5d862", k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k2de5d862__nm_init) }

fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k31e8d907__nm_init() -> Tstd_Option_cf33ebb9 {
return Tstd_Option_cf33ebb9 { v: Arc::new(__nm_Tstd_Option_cf33ebb9::C0) };
}

pub fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k31e8d907() -> Tstd_Option_cf33ebb9 { __nm_konst(8674867912352153423u64, "k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k31e8d907", k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k31e8d907__nm_init) }

fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k5a624cd8__nm_init() -> Tstrata_types_Result_e7c89cd1 {
return Tstrata_types_Result_e7c89cd1 { v: Arc::new(__nm_Tstrata_types_Result_e7c89cd1::C1(Arc::new(String::from("invalid type: unit variant, expected struct variant")))) };
}

pub fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k5a624cd8() -> Tstrata_types_Result_e7c89cd1 { __nm_konst(4001545169208970324u64, "k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k5a624cd8", k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k5a624cd8__nm_init) }

fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k72f9c64d__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k72f9c64d() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(16659863292469112510u64, "k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k72f9c64d", k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k72f9c64d__nm_init) }

fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k8922c993__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown variant `"));
}

pub fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k8922c993() -> Arc<String> { __nm_konst(7420122798815475682u64, "k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k8922c993", k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k8922c993__nm_init) }

fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k91c7ccc4__nm_init() -> Arc<String> {
return Arc::new(String::from("reference"));
}

pub fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k91c7ccc4() -> Arc<String> { __nm_konst(16213957208368915200u64, "k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k91c7ccc4", k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k91c7ccc4__nm_init) }

fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k948aa222__nm_init() -> Tstrata_types_Result_e7c89cd1 {
return Tstrata_types_Result_e7c89cd1 { v: Arc::new(__nm_Tstrata_types_Result_e7c89cd1::C1(Arc::new(String::from("invalid value: map, expected map with a single key")))) };
}

pub fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k948aa222() -> Tstrata_types_Result_e7c89cd1 { __nm_konst(859263745876191273u64, "k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k948aa222", k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k948aa222__nm_init) }

fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k9ab499b4__nm_init() -> Arc<String> {
return Arc::new(String::from("range"));
}

pub fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k9ab499b4() -> Arc<String> { __nm_konst(11393181345183226683u64, "k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k9ab499b4", k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k9ab499b4__nm_init) }

fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_ka655162b__nm_init() -> Tstrata_types_Result_b458f903 {
return Tstrata_types_Result_b458f903 { v: Arc::new(__nm_Tstrata_types_Result_b458f903::C1(Arc::new(String::from("missing field `object`")))) };
}

pub fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_ka655162b() -> Tstrata_types_Result_b458f903 { __nm_konst(4264235574808135618u64, "k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_ka655162b", k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_ka655162b__nm_init) }

fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kaff08b63__nm_init() -> Arc<String> {
return Arc::new(String::from("min"));
}

pub fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kaff08b63() -> Arc<String> { __nm_konst(14835696158515673227u64, "k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kaff08b63", k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kaff08b63__nm_init) }

fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kb9fbc31e__nm_init() -> Arc<String> {
return Arc::new(String::from("values"));
}

pub fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kb9fbc31e() -> Arc<String> { __nm_konst(12046138079123710078u64, "k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kb9fbc31e", k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kb9fbc31e__nm_init) }

fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kcefd01f5__nm_init() -> Arc<String> {
return Arc::new(String::from("max"));
}

pub fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kcefd01f5() -> Arc<String> { __nm_konst(9875036458521547950u64, "k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kcefd01f5", k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kcefd01f5__nm_init) }

fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kd2ce7a2c__nm_init() -> Arc<String> {
return Arc::new(String::from("object"));
}

pub fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kd2ce7a2c() -> Arc<String> { __nm_konst(11446254319796921124u64, "k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kd2ce7a2c", k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kd2ce7a2c__nm_init) }

fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kd7992ff8__nm_init() -> Arc<String> {
return Arc::new(String::from("`, expected one of `closed`, `range`, `reference`"));
}

pub fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kd7992ff8() -> Arc<String> { __nm_konst(17042842012692430311u64, "k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kd7992ff8", k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kd7992ff8__nm_init) }

fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kdfef0c40__nm_init() -> Arc<String> {
return Arc::new(String::from("struct variant"));
}

pub fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kdfef0c40() -> Arc<String> { __nm_konst(3196709508734420885u64, "k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kdfef0c40", k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kdfef0c40__nm_init) }

fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_ke0450416__nm_init() -> Tstrata_types_Result_0b843d97 {
return Tstrata_types_Result_0b843d97 { v: Arc::new(__nm_Tstrata_types_Result_0b843d97::C1(Arc::new(String::from("missing field `values`")))) };
}

pub fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_ke0450416() -> Tstrata_types_Result_0b843d97 { __nm_konst(14444992632600018668u64, "k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_ke0450416", k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_ke0450416__nm_init) }

fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kf44ed5bb__nm_init() -> Tstrata_types_Result_4dad7280 {
return Tstrata_types_Result_4dad7280 { v: Arc::new(__nm_Tstrata_types_Result_4dad7280::C1(Arc::new(String::from("missing field `max`")))) };
}

pub fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kf44ed5bb() -> Tstrata_types_Result_4dad7280 { __nm_konst(2423273413106828039u64, "k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kf44ed5bb", k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kf44ed5bb__nm_init) }

fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kffa2cd01__nm_init() -> Tstd_Option_ec5f81d9 {
return Tstd_Option_ec5f81d9 { v: Arc::new(__nm_Tstd_Option_ec5f81d9::C0) };
}

pub fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kffa2cd01() -> Tstd_Option_ec5f81d9 { __nm_konst(17886507159136087856u64, "k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kffa2cd01", k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kffa2cd01__nm_init) }

pub fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_o0(mut v_5: Arc<String>) -> Tstrata_types_Result_e7c89cd1 {
let mut x_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: u8;
let mut r_19: Tstrata_types_Result_e7c89cd1;
let mut r_200: Tstrata_types_Result_e7c89cd1;
x_6 = v_5;
t_7 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k13a14f11();
t_8 = __nm_seq(&*{x_6.clone()}, &*{t_7});
if (t_8) != 0 {
r_19 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k5a624cd8();
} else {
let mut t_9: Arc<String>;
let mut t_10: u8;
let mut r_18: Tstrata_types_Result_e7c89cd1;
t_9 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k9ab499b4();
t_10 = __nm_seq(&*{x_6.clone()}, &*{t_9});
if (t_10) != 0 {
r_18 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k5a624cd8();
} else {
let mut t_11: Arc<String>;
let mut t_12: u8;
let mut r_17: Tstrata_types_Result_e7c89cd1;
t_11 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k91c7ccc4();
t_12 = __nm_seq(&*{x_6.clone()}, &*{t_11});
if (t_12) != 0 {
r_17 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k5a624cd8();
} else {
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
t_13 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k8922c993();
t_14 = __nm_cat(t_13, &*{x_6});
t_15 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kd7992ff8();
t_16 = __nm_cat(t_14, &*{t_15});
r_17 = Tstrata_types_Result_e7c89cd1 { v: Arc::new(__nm_Tstrata_types_Result_e7c89cd1::C1(t_16)) };
}
r_18 = r_17;
}
r_19 = r_18;
}
r_200 = r_19;
return r_200;
}

pub fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_o1(mut v_22: Tstd_Map_3e2222ea) -> Tstrata_types_Result_e7c89cd1 {
let mut t_23: Big;
let mut t_24: Big;
let mut t_25: u8;
let mut r_199: Tstrata_types_Result_e7c89cd1;
let mut r_200: Tstrata_types_Result_e7c89cd1;
t_23 = k_std_map_size_a9803e75(v_22.clone());
t_24 = Big::S(1i64);
t_25 = __nm_beq(t_23, t_24);
if (t_25) != 0 {
r_199 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_o2(v_22);
} else {
r_199 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k948aa222();
}
r_200 = r_199;
return r_200;
}

pub fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_o2(mut v_22: Tstd_Map_3e2222ea) -> Tstrata_types_Result_e7c89cd1 {
let mut t_26: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_27: Big;
let mut t_28: Big;
let mut t_29: Tstd_Tuple2_10f8778a;
let mut t_30: Arc<String>;
let mut t_31: u8;
let mut r_198: Tstrata_types_Result_e7c89cd1;
let mut r_199: Tstrata_types_Result_e7c89cd1;
t_26 = k_std_map_entries_cdcfb600(v_22);
t_27 = Big::S(0i64);
t_28 = __nm_bofu((((t_26.len() as u64)) as u128));
if (((__nm_blt(t_27.clone(), Big::S(0i64))) | (__nm_ble(t_28, t_27.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.SettingAllowed", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_29 = {t_26}[__nm_ix(((__nm_btos(t_27)) as u64))].clone();
t_30 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k13a14f11();
t_31 = __nm_seq(&*{t_29.f_0.clone()}, &*{t_30});
if (t_31) != 0 {
r_198 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_o3(t_29);
} else {
r_198 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_o4(t_29);
}
r_199 = r_198;
return r_199;
}

pub fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_o3(mut t_29: Tstd_Tuple2_10f8778a) -> Tstrata_types_Result_e7c89cd1 {
let mut r_77: Tstrata_types_Result_e7c89cd1;
let mut r_198: Tstrata_types_Result_e7c89cd1;
{ let __nm_s = t_29.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_41: Tstd_Map_3e2222ea;
let mut t_42: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_43: Arc<String>;
let mut t_44: Tstd_Option_3ee93bd4;
let mut r_48: Tstd_Option_cf33ebb9;
let mut x_49: Tstd_Option_cf33ebb9;
let mut x_50: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_57: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_58: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_59: Tstd_Option_28373926;
let mut t_60: Tstd_Option_28373926;
let mut t_62: u64;
let mut t_63: u64;
let mut r_76: Tstrata_types_Result_e7c89cd1;
v_41 = __f0.clone();
t_42 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_43 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kb9fbc31e();
t_44 = k_std_map_get_a108ffd7_u(t_42, v_41, t_43);
{ let __nm_s = t_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_48 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k31e8d907();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_45: Tstrata_types_Json;
let mut t_46: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fb6d630f>;
let mut t_47: Tstrata_types_Result_0b843d97;
v_45 = __f0;
t_46 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fb6d630f { k_strata_kernel_json_de_types_Value_ac36a9ea(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fb6d630f>) };
t_47 = k_strata_kernel_json_de_array_41429bb6_u(t_46, v_45);
r_48 = Tstd_Option_cf33ebb9 { v: Arc::new(__nm_Tstd_Option_cf33ebb9::C1(t_47)) };
}
_ => {
__nm_trap();
}
}
}
x_49 = r_48;
x_50 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k72f9c64d();
{ let __nm_s = x_49.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cf33ebb9::C0 => {
r_57 = x_50;
}
__nm_Tstd_Option_cf33ebb9::C1(__f0) => {
let mut v_51: Tstrata_types_Result_0b843d97;
let mut r_56: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_51 = __f0.clone();
{ let __nm_s = v_51;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0b843d97::C0(__f0) => {
r_56 = x_50;
}
__nm_Tstrata_types_Result_0b843d97::C1(__f0) => {
let mut v_53: Arc<String>;
let mut t_54: Arc<String>;
let mut t_55: Tstd_Tuple2_c93ae201;
v_53 = __f0;
t_54 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kb9fbc31e();
t_55 = Tstd_Tuple2_c93ae201 { f_0: t_54, f_1: v_53 };
r_56 = { let mut __t = x_50; let __v = t_55; __nm_push("strata.kernel.json.de.types.SettingAllowed", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_57 = r_56;
}
_ => {
__nm_trap();
}
}
}
x_58 = r_57;
t_59 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k2d8e239c();
t_60 = t_59;
t_62 = 0u64;
t_63 = (x_58.len() as u64);
'l_L_64: loop {
__nm_tick("strata.kernel.json.de.types.SettingAllowed");
let mut t_61: Tstd_Tuple2_c93ae201;
let mut r_68: Tstd_Option_28373926;
if ((((t_62) >= (t_63)) as u8)) != 0 {
break 'l_L_64;
} else {
}
t_61 = x_58[__nm_ix(t_62)].clone();
{ let __nm_s = t_60.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_68 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_61)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_65: Tstd_Tuple2_c93ae201;
let mut t_66: u8;
let mut r_67: Tstd_Option_28373926;
v_65 = __f0.clone();
t_66 = __nm_slt(&*{t_61.f_0.clone()}, &*{v_65.f_0});
if (t_66) != 0 {
r_67 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_61)) };
} else {
r_67 = t_60;
}
r_68 = r_67;
}
_ => {
__nm_trap();
}
}
}
t_60 = r_68;
t_62 = (t_62).wrapping_add(1u64);
}
{ let __nm_s = t_60;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_70: Tstrata_types_Result_0b843d97;
let mut r_74: Tstrata_types_Result_e7c89cd1;
{ let __nm_s = x_49;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cf33ebb9::C0 => {
r_70 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_ke0450416();
}
__nm_Tstd_Option_cf33ebb9::C1(__f0) => {
let mut v_69: Tstrata_types_Result_0b843d97;
v_69 = __f0;
r_70 = v_69;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_70;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0b843d97::C0(__f0) => {
let mut v_71: Arc<Vec<Tstrata_types_Value>>;
let mut t_72: Tstrata_types_SettingAllowed;
v_71 = __f0;
t_72 = Tstrata_types_SettingAllowed { v: Arc::new(__nm_Tstrata_types_SettingAllowed::C0(v_71)) };
r_74 = Tstrata_types_Result_e7c89cd1 { v: Arc::new(__nm_Tstrata_types_Result_e7c89cd1::C0(t_72)) };
}
__nm_Tstrata_types_Result_0b843d97::C1(__f0) => {
let mut v_73: Arc<String>;
v_73 = __f0;
r_74 = Tstrata_types_Result_e7c89cd1 { v: Arc::new(__nm_Tstrata_types_Result_e7c89cd1::C1(v_73)) };
}
_ => {
__nm_trap();
}
}
}
r_76 = r_74;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_75: Tstd_Tuple2_c93ae201;
v_75 = __f0;
r_76 = Tstrata_types_Result_e7c89cd1 { v: Arc::new(__nm_Tstrata_types_Result_e7c89cd1::C1(v_75.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_77 = r_76;
}
_ => {
let mut t_32: Arc<String>;
t_32 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kdfef0c40();
r_77 = k_strata_kernel_json_de_invalid_97a104e7_u(t_29.f_1, t_32);
}
}
}
r_198 = r_77;
return r_198;
}

pub fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_o4(mut t_29: Tstd_Tuple2_10f8778a) -> Tstrata_types_Result_e7c89cd1 {
let mut t_78: Arc<String>;
let mut t_79: u8;
let mut r_197: Tstrata_types_Result_e7c89cd1;
let mut r_198: Tstrata_types_Result_e7c89cd1;
t_78 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k9ab499b4();
t_79 = __nm_seq(&*{t_29.f_0.clone()}, &*{t_78});
if (t_79) != 0 {
r_197 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_o5(t_29);
} else {
r_197 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_o6(t_29);
}
r_198 = r_197;
return r_198;
}

pub fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_o5(mut t_29: Tstd_Tuple2_10f8778a) -> Tstrata_types_Result_e7c89cd1 {
let mut r_144: Tstrata_types_Result_e7c89cd1;
let mut r_197: Tstrata_types_Result_e7c89cd1;
{ let __nm_s = t_29.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_89: Tstd_Map_3e2222ea;
let mut t_90: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_91: Arc<String>;
let mut t_92: Tstd_Option_3ee93bd4;
let mut r_95: Tstd_Option_ec5f81d9;
let mut x_96: Tstd_Option_ec5f81d9;
let mut t_97: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_98: Arc<String>;
let mut t_99: Tstd_Option_3ee93bd4;
let mut r_102: Tstd_Option_ec5f81d9;
let mut x_103: Tstd_Option_ec5f81d9;
let mut x_104: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_111: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_112: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_119: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_120: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_121: Tstd_Option_28373926;
let mut t_122: Tstd_Option_28373926;
let mut t_124: u64;
let mut t_125: u64;
let mut r_143: Tstrata_types_Result_e7c89cd1;
v_89 = __f0.clone();
t_90 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_91 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kaff08b63();
t_92 = k_std_map_get_a108ffd7_u(t_90, v_89.clone(), t_91);
{ let __nm_s = t_92;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_95 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kffa2cd01();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_93: Tstrata_types_Json;
let mut t_94: Tstrata_types_Result_4dad7280;
v_93 = __f0;
t_94 = k_strata_kernel_json_de_i64_43d11b9f(v_93);
r_95 = Tstd_Option_ec5f81d9 { v: Arc::new(__nm_Tstd_Option_ec5f81d9::C1(t_94)) };
}
_ => {
__nm_trap();
}
}
}
x_96 = r_95;
t_97 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_98 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kcefd01f5();
t_99 = k_std_map_get_a108ffd7_u(t_97, v_89, t_98);
{ let __nm_s = t_99;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_102 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kffa2cd01();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_100: Tstrata_types_Json;
let mut t_101: Tstrata_types_Result_4dad7280;
v_100 = __f0;
t_101 = k_strata_kernel_json_de_i64_43d11b9f(v_100);
r_102 = Tstd_Option_ec5f81d9 { v: Arc::new(__nm_Tstd_Option_ec5f81d9::C1(t_101)) };
}
_ => {
__nm_trap();
}
}
}
x_103 = r_102;
x_104 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k72f9c64d();
{ let __nm_s = x_96.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ec5f81d9::C0 => {
r_111 = x_104;
}
__nm_Tstd_Option_ec5f81d9::C1(__f0) => {
let mut v_105: Tstrata_types_Result_4dad7280;
let mut r_110: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_105 = __f0.clone();
{ let __nm_s = v_105;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_4dad7280::C0(__f0) => {
r_110 = x_104;
}
__nm_Tstrata_types_Result_4dad7280::C1(__f0) => {
let mut v_107: Arc<String>;
let mut t_108: Arc<String>;
let mut t_109: Tstd_Tuple2_c93ae201;
v_107 = __f0;
t_108 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kaff08b63();
t_109 = Tstd_Tuple2_c93ae201 { f_0: t_108, f_1: v_107 };
r_110 = { let mut __t = x_104; let __v = t_109; __nm_push("strata.kernel.json.de.types.SettingAllowed", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_111 = r_110;
}
_ => {
__nm_trap();
}
}
}
x_112 = r_111;
{ let __nm_s = x_103.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ec5f81d9::C0 => {
r_119 = x_112;
}
__nm_Tstd_Option_ec5f81d9::C1(__f0) => {
let mut v_113: Tstrata_types_Result_4dad7280;
let mut r_118: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_113 = __f0.clone();
{ let __nm_s = v_113;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_4dad7280::C0(__f0) => {
r_118 = x_112;
}
__nm_Tstrata_types_Result_4dad7280::C1(__f0) => {
let mut v_115: Arc<String>;
let mut t_116: Arc<String>;
let mut t_117: Tstd_Tuple2_c93ae201;
v_115 = __f0;
t_116 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kcefd01f5();
t_117 = Tstd_Tuple2_c93ae201 { f_0: t_116, f_1: v_115 };
r_118 = { let mut __t = x_112; let __v = t_117; __nm_push("strata.kernel.json.de.types.SettingAllowed", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_119 = r_118;
}
_ => {
__nm_trap();
}
}
}
x_120 = r_119;
t_121 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k2d8e239c();
t_122 = t_121;
t_124 = 0u64;
t_125 = (x_120.len() as u64);
'l_L_126: loop {
__nm_tick("strata.kernel.json.de.types.SettingAllowed");
let mut t_123: Tstd_Tuple2_c93ae201;
let mut r_130: Tstd_Option_28373926;
if ((((t_124) >= (t_125)) as u8)) != 0 {
break 'l_L_126;
} else {
}
t_123 = x_120[__nm_ix(t_124)].clone();
{ let __nm_s = t_122.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_130 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_123)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_127: Tstd_Tuple2_c93ae201;
let mut t_128: u8;
let mut r_129: Tstd_Option_28373926;
v_127 = __f0.clone();
t_128 = __nm_slt(&*{t_123.f_0.clone()}, &*{v_127.f_0});
if (t_128) != 0 {
r_129 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_123)) };
} else {
r_129 = t_122;
}
r_130 = r_129;
}
_ => {
__nm_trap();
}
}
}
t_122 = r_130;
t_124 = (t_124).wrapping_add(1u64);
}
{ let __nm_s = t_122;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_132: Tstrata_types_Result_4dad7280;
let mut r_141: Tstrata_types_Result_e7c89cd1;
{ let __nm_s = x_96;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ec5f81d9::C0 => {
r_132 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k2a175a18();
}
__nm_Tstd_Option_ec5f81d9::C1(__f0) => {
let mut v_131: Tstrata_types_Result_4dad7280;
v_131 = __f0;
r_132 = v_131;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_132;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_4dad7280::C0(__f0) => {
let mut v_133: i64;
let mut r_135: Tstrata_types_Result_4dad7280;
let mut r_139: Tstrata_types_Result_e7c89cd1;
v_133 = __f0;
{ let __nm_s = x_103;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ec5f81d9::C0 => {
r_135 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kf44ed5bb();
}
__nm_Tstd_Option_ec5f81d9::C1(__f0) => {
let mut v_134: Tstrata_types_Result_4dad7280;
v_134 = __f0;
r_135 = v_134;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_135;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_4dad7280::C0(__f0) => {
let mut v_136: i64;
let mut t_137: Tstrata_types_SettingAllowed;
v_136 = __f0;
t_137 = Tstrata_types_SettingAllowed { v: Arc::new(__nm_Tstrata_types_SettingAllowed::C1(v_133, v_136)) };
r_139 = Tstrata_types_Result_e7c89cd1 { v: Arc::new(__nm_Tstrata_types_Result_e7c89cd1::C0(t_137)) };
}
__nm_Tstrata_types_Result_4dad7280::C1(__f0) => {
let mut v_138: Arc<String>;
v_138 = __f0;
r_139 = Tstrata_types_Result_e7c89cd1 { v: Arc::new(__nm_Tstrata_types_Result_e7c89cd1::C1(v_138)) };
}
_ => {
__nm_trap();
}
}
}
r_141 = r_139;
}
__nm_Tstrata_types_Result_4dad7280::C1(__f0) => {
let mut v_140: Arc<String>;
v_140 = __f0;
r_141 = Tstrata_types_Result_e7c89cd1 { v: Arc::new(__nm_Tstrata_types_Result_e7c89cd1::C1(v_140)) };
}
_ => {
__nm_trap();
}
}
}
r_143 = r_141;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_142: Tstd_Tuple2_c93ae201;
v_142 = __f0;
r_143 = Tstrata_types_Result_e7c89cd1 { v: Arc::new(__nm_Tstrata_types_Result_e7c89cd1::C1(v_142.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_144 = r_143;
}
_ => {
let mut t_80: Arc<String>;
t_80 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kdfef0c40();
r_144 = k_strata_kernel_json_de_invalid_97a104e7_u(t_29.f_1, t_80);
}
}
}
r_197 = r_144;
return r_197;
}

pub fn k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_o6(mut t_29: Tstd_Tuple2_10f8778a) -> Tstrata_types_Result_e7c89cd1 {
let mut t_145: Arc<String>;
let mut t_146: u8;
let mut r_196: Tstrata_types_Result_e7c89cd1;
let mut r_197: Tstrata_types_Result_e7c89cd1;
t_145 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k91c7ccc4();
t_146 = __nm_seq(&*{t_29.f_0.clone()}, &*{t_145});
if (t_146) != 0 {
let mut r_191: Tstrata_types_Result_e7c89cd1;
{ let __nm_s = t_29.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_156: Tstd_Map_3e2222ea;
let mut t_157: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_158: Arc<String>;
let mut t_159: Tstd_Option_3ee93bd4;
let mut r_162: Tstd_Option_6287af5a;
let mut x_163: Tstd_Option_6287af5a;
let mut x_164: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_171: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_172: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_173: Tstd_Option_28373926;
let mut t_174: Tstd_Option_28373926;
let mut t_176: u64;
let mut t_177: u64;
let mut r_190: Tstrata_types_Result_e7c89cd1;
v_156 = __f0.clone();
t_157 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_158 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kd2ce7a2c();
t_159 = k_std_map_get_a108ffd7_u(t_157, v_156, t_158);
{ let __nm_s = t_159;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_162 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k2de5d862();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_160: Tstrata_types_Json;
let mut t_161: Tstrata_types_Result_b458f903;
v_160 = __f0;
t_161 = k_strata_kernel_json_de_types_ObjectTypeId_8f337c83(v_160);
r_162 = Tstd_Option_6287af5a { v: Arc::new(__nm_Tstd_Option_6287af5a::C1(t_161)) };
}
_ => {
__nm_trap();
}
}
}
x_163 = r_162;
x_164 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k72f9c64d();
{ let __nm_s = x_163.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6287af5a::C0 => {
r_171 = x_164;
}
__nm_Tstd_Option_6287af5a::C1(__f0) => {
let mut v_165: Tstrata_types_Result_b458f903;
let mut r_170: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_165 = __f0.clone();
{ let __nm_s = v_165;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
r_170 = x_164;
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_167: Arc<String>;
let mut t_168: Arc<String>;
let mut t_169: Tstd_Tuple2_c93ae201;
v_167 = __f0;
t_168 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kd2ce7a2c();
t_169 = Tstd_Tuple2_c93ae201 { f_0: t_168, f_1: v_167 };
r_170 = { let mut __t = x_164; let __v = t_169; __nm_push("strata.kernel.json.de.types.SettingAllowed", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_171 = r_170;
}
_ => {
__nm_trap();
}
}
}
x_172 = r_171;
t_173 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k2d8e239c();
t_174 = t_173;
t_176 = 0u64;
t_177 = (x_172.len() as u64);
'l_L_178: loop {
__nm_tick("strata.kernel.json.de.types.SettingAllowed");
let mut t_175: Tstd_Tuple2_c93ae201;
let mut r_182: Tstd_Option_28373926;
if ((((t_176) >= (t_177)) as u8)) != 0 {
break 'l_L_178;
} else {
}
t_175 = x_172[__nm_ix(t_176)].clone();
{ let __nm_s = t_174.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_182 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_175)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_179: Tstd_Tuple2_c93ae201;
let mut t_180: u8;
let mut r_181: Tstd_Option_28373926;
v_179 = __f0.clone();
t_180 = __nm_slt(&*{t_175.f_0.clone()}, &*{v_179.f_0});
if (t_180) != 0 {
r_181 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_175)) };
} else {
r_181 = t_174;
}
r_182 = r_181;
}
_ => {
__nm_trap();
}
}
}
t_174 = r_182;
t_176 = (t_176).wrapping_add(1u64);
}
{ let __nm_s = t_174;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_184: Tstrata_types_Result_b458f903;
let mut r_188: Tstrata_types_Result_e7c89cd1;
{ let __nm_s = x_163;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6287af5a::C0 => {
r_184 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_ka655162b();
}
__nm_Tstd_Option_6287af5a::C1(__f0) => {
let mut v_183: Tstrata_types_Result_b458f903;
v_183 = __f0;
r_184 = v_183;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_184;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
let mut v_185: Tstrata_types_ObjectTypeId;
let mut t_186: Tstrata_types_SettingAllowed;
v_185 = __f0;
t_186 = Tstrata_types_SettingAllowed { v: Arc::new(__nm_Tstrata_types_SettingAllowed::C2(v_185)) };
r_188 = Tstrata_types_Result_e7c89cd1 { v: Arc::new(__nm_Tstrata_types_Result_e7c89cd1::C0(t_186)) };
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_187: Arc<String>;
v_187 = __f0;
r_188 = Tstrata_types_Result_e7c89cd1 { v: Arc::new(__nm_Tstrata_types_Result_e7c89cd1::C1(v_187)) };
}
_ => {
__nm_trap();
}
}
}
r_190 = r_188;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_189: Tstd_Tuple2_c93ae201;
v_189 = __f0;
r_190 = Tstrata_types_Result_e7c89cd1 { v: Arc::new(__nm_Tstrata_types_Result_e7c89cd1::C1(v_189.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_191 = r_190;
}
_ => {
let mut t_147: Arc<String>;
t_147 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kdfef0c40();
r_191 = k_strata_kernel_json_de_invalid_97a104e7_u(t_29.f_1, t_147);
}
}
}
r_196 = r_191;
} else {
let mut t_192: Arc<String>;
let mut t_193: Arc<String>;
let mut t_194: Arc<String>;
let mut t_195: Arc<String>;
t_192 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_k8922c993();
t_193 = __nm_cat(t_192, &*{t_29.f_0});
t_194 = k_strata_kernel_json_de_types_SettingAllow_3ceff7a7_kd7992ff8();
t_195 = __nm_cat(t_193, &*{t_194});
r_196 = Tstrata_types_Result_e7c89cd1 { v: Arc::new(__nm_Tstrata_types_Result_e7c89cd1::C1(t_195)) };
}
r_197 = r_196;
return r_197;
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_53ab3231 {
let mut r_315: Tstrata_types_Result_53ab3231;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_315 = k_strata_kernel_json_de_types_SettingDef_01548733_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_114: Tstd_Map_3e2222ea;
v_114 = __f0.clone();
r_315 = k_strata_kernel_json_de_types_SettingDef_01548733_o4(v_114);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_SettingDef_01548733_ka7b85d4e();
r_315 = k_strata_kernel_json_de_invalid_1e8884e0_u(a0, t_0);
}
}
}
return r_315;
}

fn k_strata_kernel_json_de_types_SettingDef_01548733_k00dc50b7__nm_init() -> Tstd_Option_f2e77094 {
return Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C0) };
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_k00dc50b7() -> Tstd_Option_f2e77094 { __nm_konst(2205176774793987777u64, "k_strata_kernel_json_de_types_SettingDef_01548733_k00dc50b7", k_strata_kernel_json_de_types_SettingDef_01548733_k00dc50b7__nm_init) }

fn k_strata_kernel_json_de_types_SettingDef_01548733_k028d074a__nm_init() -> Tstd_Option_fdc9bb68 {
return Tstd_Option_fdc9bb68 { v: Arc::new(__nm_Tstd_Option_fdc9bb68::C0) };
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_k028d074a() -> Tstd_Option_fdc9bb68 { __nm_konst(5651525257895796966u64, "k_strata_kernel_json_de_types_SettingDef_01548733_k028d074a", k_strata_kernel_json_de_types_SettingDef_01548733_k028d074a__nm_init) }

fn k_strata_kernel_json_de_types_SettingDef_01548733_k0914748d__nm_init() -> Arc<String> {
return Arc::new(String::from("area"));
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_k0914748d() -> Arc<String> { __nm_konst(867874038422500039u64, "k_strata_kernel_json_de_types_SettingDef_01548733_k0914748d", k_strata_kernel_json_de_types_SettingDef_01548733_k0914748d__nm_init) }

fn k_strata_kernel_json_de_types_SettingDef_01548733_k16effd02__nm_init() -> Tstd_Option_76faab21 {
return Tstd_Option_76faab21 { v: Arc::new(__nm_Tstd_Option_76faab21::C0) };
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_k16effd02() -> Tstd_Option_76faab21 { __nm_konst(1608578174037716158u64, "k_strata_kernel_json_de_types_SettingDef_01548733_k16effd02", k_strata_kernel_json_de_types_SettingDef_01548733_k16effd02__nm_init) }

fn k_strata_kernel_json_de_types_SettingDef_01548733_k1894abb9__nm_init() -> Tstrata_types_Result_5bc38684 {
return Tstrata_types_Result_5bc38684 { v: Arc::new(__nm_Tstrata_types_Result_5bc38684::C1(Arc::new(String::from("invalid length 2, expected struct SettingDef with 9 elements")))) };
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_k1894abb9() -> Tstrata_types_Result_5bc38684 { __nm_konst(1424340442640600832u64, "k_strata_kernel_json_de_types_SettingDef_01548733_k1894abb9", k_strata_kernel_json_de_types_SettingDef_01548733_k1894abb9__nm_init) }

fn k_strata_kernel_json_de_types_SettingDef_01548733_k1ad2b70f__nm_init() -> Arc<String> {
return Arc::new(String::from("type"));
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_k1ad2b70f() -> Arc<String> { __nm_konst(17156762759643344962u64, "k_strata_kernel_json_de_types_SettingDef_01548733_k1ad2b70f", k_strata_kernel_json_de_types_SettingDef_01548733_k1ad2b70f__nm_init) }

fn k_strata_kernel_json_de_types_SettingDef_01548733_k229ff24d__nm_init() -> Tstrata_types_Result_5bc38684 {
return Tstrata_types_Result_5bc38684 { v: Arc::new(__nm_Tstrata_types_Result_5bc38684::C1(Arc::new(String::from("missing field `type`")))) };
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_k229ff24d() -> Tstrata_types_Result_5bc38684 { __nm_konst(16195845637177461842u64, "k_strata_kernel_json_de_types_SettingDef_01548733_k229ff24d", k_strata_kernel_json_de_types_SettingDef_01548733_k229ff24d__nm_init) }

fn k_strata_kernel_json_de_types_SettingDef_01548733_k23c0adc4__nm_init() -> Tstd_Option_ff8e7cb9 {
return Tstd_Option_ff8e7cb9 { v: Arc::new(__nm_Tstd_Option_ff8e7cb9::C0) };
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_k23c0adc4() -> Tstd_Option_ff8e7cb9 { __nm_konst(17725852264733510497u64, "k_strata_kernel_json_de_types_SettingDef_01548733_k23c0adc4", k_strata_kernel_json_de_types_SettingDef_01548733_k23c0adc4__nm_init) }

fn k_strata_kernel_json_de_types_SettingDef_01548733_k380dcc80__nm_init() -> Arc<String> {
return Arc::new(String::from("allowed"));
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_k380dcc80() -> Arc<String> { __nm_konst(12444993333296324680u64, "k_strata_kernel_json_de_types_SettingDef_01548733_k380dcc80", k_strata_kernel_json_de_types_SettingDef_01548733_k380dcc80__nm_init) }

fn k_strata_kernel_json_de_types_SettingDef_01548733_k42bb3c7a__nm_init() -> Tstrata_types_Result_d2fe202b {
let mut t_0: Tstd_Option_ac72a09a;
t_0 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
return Tstrata_types_Result_d2fe202b { v: Arc::new(__nm_Tstrata_types_Result_d2fe202b::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_k42bb3c7a() -> Tstrata_types_Result_d2fe202b { __nm_konst(13046473236916861619u64, "k_strata_kernel_json_de_types_SettingDef_01548733_k42bb3c7a", k_strata_kernel_json_de_types_SettingDef_01548733_k42bb3c7a__nm_init) }

fn k_strata_kernel_json_de_types_SettingDef_01548733_k44c4029e__nm_init() -> Tstd_Option_f843eb18 {
return Tstd_Option_f843eb18 { v: Arc::new(__nm_Tstd_Option_f843eb18::C0) };
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_k44c4029e() -> Tstd_Option_f843eb18 { __nm_konst(8909051137766652376u64, "k_strata_kernel_json_de_types_SettingDef_01548733_k44c4029e", k_strata_kernel_json_de_types_SettingDef_01548733_k44c4029e__nm_init) }

fn k_strata_kernel_json_de_types_SettingDef_01548733_k4ffe06f2__nm_init() -> Tstd_Option_6afa7963 {
return Tstd_Option_6afa7963 { v: Arc::new(__nm_Tstd_Option_6afa7963::C0) };
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_k4ffe06f2() -> Tstd_Option_6afa7963 { __nm_konst(17698278962569225035u64, "k_strata_kernel_json_de_types_SettingDef_01548733_k4ffe06f2", k_strata_kernel_json_de_types_SettingDef_01548733_k4ffe06f2__nm_init) }

fn k_strata_kernel_json_de_types_SettingDef_01548733_k53921c30__nm_init() -> Tstrata_types_Result_66e67c25 {
return Tstrata_types_Result_66e67c25 { v: Arc::new(__nm_Tstrata_types_Result_66e67c25::C1(Arc::new(String::from("invalid length 0, expected struct SettingDef with 9 elements")))) };
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_k53921c30() -> Tstrata_types_Result_66e67c25 { __nm_konst(3261856705296440786u64, "k_strata_kernel_json_de_types_SettingDef_01548733_k53921c30", k_strata_kernel_json_de_types_SettingDef_01548733_k53921c30__nm_init) }

fn k_strata_kernel_json_de_types_SettingDef_01548733_k545d59ea__nm_init() -> Tstrata_types_Result_fb6d630f {
return Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(Arc::new(String::from("invalid length 3, expected struct SettingDef with 9 elements")))) };
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_k545d59ea() -> Tstrata_types_Result_fb6d630f { __nm_konst(11933573773857578833u64, "k_strata_kernel_json_de_types_SettingDef_01548733_k545d59ea", k_strata_kernel_json_de_types_SettingDef_01548733_k545d59ea__nm_init) }

fn k_strata_kernel_json_de_types_SettingDef_01548733_k57be15b7__nm_init() -> Tstd_Option_24d2d269 {
return Tstd_Option_24d2d269 { v: Arc::new(__nm_Tstd_Option_24d2d269::C0) };
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_k57be15b7() -> Tstd_Option_24d2d269 { __nm_konst(17374283231669583711u64, "k_strata_kernel_json_de_types_SettingDef_01548733_k57be15b7", k_strata_kernel_json_de_types_SettingDef_01548733_k57be15b7__nm_init) }

fn k_strata_kernel_json_de_types_SettingDef_01548733_k66af02bf__nm_init() -> Tstrata_types_Result_fb6d630f {
return Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(Arc::new(String::from("missing field `default`")))) };
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_k66af02bf() -> Tstrata_types_Result_fb6d630f { __nm_konst(15195989694049765097u64, "k_strata_kernel_json_de_types_SettingDef_01548733_k66af02bf", k_strata_kernel_json_de_types_SettingDef_01548733_k66af02bf__nm_init) }

fn k_strata_kernel_json_de_types_SettingDef_01548733_k6a0553fb__nm_init() -> Tstrata_types_Result_f6f61b5e {
let mut t_0: Tstd_Option_3c059af0;
t_0 = Tstd_Option_3c059af0 { v: Arc::new(__nm_Tstd_Option_3c059af0::C0) };
return Tstrata_types_Result_f6f61b5e { v: Arc::new(__nm_Tstrata_types_Result_f6f61b5e::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_k6a0553fb() -> Tstrata_types_Result_f6f61b5e { __nm_konst(1722919370650969193u64, "k_strata_kernel_json_de_types_SettingDef_01548733_k6a0553fb", k_strata_kernel_json_de_types_SettingDef_01548733_k6a0553fb__nm_init) }

fn k_strata_kernel_json_de_types_SettingDef_01548733_k6c5ce047__nm_init() -> Arc<String> {
return Arc::new(String::from("id"));
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_k6c5ce047() -> Arc<String> { __nm_konst(13226875810034805145u64, "k_strata_kernel_json_de_types_SettingDef_01548733_k6c5ce047", k_strata_kernel_json_de_types_SettingDef_01548733_k6c5ce047__nm_init) }

fn k_strata_kernel_json_de_types_SettingDef_01548733_k6cab1219__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_k6cab1219() -> Arc<String> { __nm_konst(15256646328282876194u64, "k_strata_kernel_json_de_types_SettingDef_01548733_k6cab1219", k_strata_kernel_json_de_types_SettingDef_01548733_k6cab1219__nm_init) }

fn k_strata_kernel_json_de_types_SettingDef_01548733_k6fd51696__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `label`")))) };
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_k6fd51696() -> Tstrata_types_Result_bf59562b { __nm_konst(8654690624316278006u64, "k_strata_kernel_json_de_types_SettingDef_01548733_k6fd51696", k_strata_kernel_json_de_types_SettingDef_01548733_k6fd51696__nm_init) }

fn k_strata_kernel_json_de_types_SettingDef_01548733_k759de6c0__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_k759de6c0() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(5975065706426445616u64, "k_strata_kernel_json_de_types_SettingDef_01548733_k759de6c0", k_strata_kernel_json_de_types_SettingDef_01548733_k759de6c0__nm_init) }

fn k_strata_kernel_json_de_types_SettingDef_01548733_k770e98e9__nm_init() -> Arc<String> {
return Arc::new(String::from("description"));
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_k770e98e9() -> Arc<String> { __nm_konst(3178421095925219805u64, "k_strata_kernel_json_de_types_SettingDef_01548733_k770e98e9", k_strata_kernel_json_de_types_SettingDef_01548733_k770e98e9__nm_init) }

fn k_strata_kernel_json_de_types_SettingDef_01548733_k7dccc429__nm_init() -> Tstrata_types_Result_66e67c25 {
return Tstrata_types_Result_66e67c25 { v: Arc::new(__nm_Tstrata_types_Result_66e67c25::C1(Arc::new(String::from("missing field `id`")))) };
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_k7dccc429() -> Tstrata_types_Result_66e67c25 { __nm_konst(6846699642093035484u64, "k_strata_kernel_json_de_types_SettingDef_01548733_k7dccc429", k_strata_kernel_json_de_types_SettingDef_01548733_k7dccc429__nm_init) }

fn k_strata_kernel_json_de_types_SettingDef_01548733_k7ec7a6f3__nm_init() -> Tstrata_types_Result_237367ee {
let mut t_0: Tstd_Option_0a901e80;
t_0 = Tstd_Option_0a901e80 { v: Arc::new(__nm_Tstd_Option_0a901e80::C0) };
return Tstrata_types_Result_237367ee { v: Arc::new(__nm_Tstrata_types_Result_237367ee::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_k7ec7a6f3() -> Tstrata_types_Result_237367ee { __nm_konst(10850269779524026786u64, "k_strata_kernel_json_de_types_SettingDef_01548733_k7ec7a6f3", k_strata_kernel_json_de_types_SettingDef_01548733_k7ec7a6f3__nm_init) }

fn k_strata_kernel_json_de_types_SettingDef_01548733_k824c50a1__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_k824c50a1() -> Arc<String> { __nm_konst(12445733118878455280u64, "k_strata_kernel_json_de_types_SettingDef_01548733_k824c50a1", k_strata_kernel_json_de_types_SettingDef_01548733_k824c50a1__nm_init) }

fn k_strata_kernel_json_de_types_SettingDef_01548733_k91a80894__nm_init() -> Tstrata_types_Result_e1ee7947 {
return Tstrata_types_Result_e1ee7947 { v: Arc::new(__nm_Tstrata_types_Result_e1ee7947::C1(Arc::new(String::from("missing field `levels`")))) };
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_k91a80894() -> Tstrata_types_Result_e1ee7947 { __nm_konst(5373140866736155359u64, "k_strata_kernel_json_de_types_SettingDef_01548733_k91a80894", k_strata_kernel_json_de_types_SettingDef_01548733_k91a80894__nm_init) }

fn k_strata_kernel_json_de_types_SettingDef_01548733_ka7b85d4e__nm_init() -> Arc<String> {
return Arc::new(String::from("struct SettingDef"));
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_ka7b85d4e() -> Arc<String> { __nm_konst(14119219293001964513u64, "k_strata_kernel_json_de_types_SettingDef_01548733_ka7b85d4e", k_strata_kernel_json_de_types_SettingDef_01548733_ka7b85d4e__nm_init) }

fn k_strata_kernel_json_de_types_SettingDef_01548733_kab77f61d__nm_init() -> Tstd_Option_67bee7cd {
return Tstd_Option_67bee7cd { v: Arc::new(__nm_Tstd_Option_67bee7cd::C0) };
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_kab77f61d() -> Tstd_Option_67bee7cd { __nm_konst(10589460580219744343u64, "k_strata_kernel_json_de_types_SettingDef_01548733_kab77f61d", k_strata_kernel_json_de_types_SettingDef_01548733_kab77f61d__nm_init) }

fn k_strata_kernel_json_de_types_SettingDef_01548733_kbb7c2ef9__nm_init() -> Arc<String> {
return Arc::new(String::from("locked_by"));
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_kbb7c2ef9() -> Arc<String> { __nm_konst(8376323781645670464u64, "k_strata_kernel_json_de_types_SettingDef_01548733_kbb7c2ef9", k_strata_kernel_json_de_types_SettingDef_01548733_kbb7c2ef9__nm_init) }

fn k_strata_kernel_json_de_types_SettingDef_01548733_kbf1f2892__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("invalid length 1, expected struct SettingDef with 9 elements")))) };
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_kbf1f2892() -> Tstrata_types_Result_bf59562b { __nm_konst(946895761346446595u64, "k_strata_kernel_json_de_types_SettingDef_01548733_kbf1f2892", k_strata_kernel_json_de_types_SettingDef_01548733_kbf1f2892__nm_init) }

fn k_strata_kernel_json_de_types_SettingDef_01548733_kc23e542f__nm_init() -> Arc<String> {
return Arc::new(String::from("default"));
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_kc23e542f() -> Arc<String> { __nm_konst(561969761561467917u64, "k_strata_kernel_json_de_types_SettingDef_01548733_kc23e542f", k_strata_kernel_json_de_types_SettingDef_01548733_kc23e542f__nm_init) }

fn k_strata_kernel_json_de_types_SettingDef_01548733_kd51d3ebe__nm_init() -> Tstrata_types_Result_2267a003 {
let mut t_0: Tstd_Option_94b86190;
t_0 = Tstd_Option_94b86190 { v: Arc::new(__nm_Tstd_Option_94b86190::C0) };
return Tstrata_types_Result_2267a003 { v: Arc::new(__nm_Tstrata_types_Result_2267a003::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_kd51d3ebe() -> Tstrata_types_Result_2267a003 { __nm_konst(11290454320449866068u64, "k_strata_kernel_json_de_types_SettingDef_01548733_kd51d3ebe", k_strata_kernel_json_de_types_SettingDef_01548733_kd51d3ebe__nm_init) }

fn k_strata_kernel_json_de_types_SettingDef_01548733_ke07bc003__nm_init() -> Arc<String> {
return Arc::new(String::from("label"));
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_ke07bc003() -> Arc<String> { __nm_konst(4970155459049766105u64, "k_strata_kernel_json_de_types_SettingDef_01548733_ke07bc003", k_strata_kernel_json_de_types_SettingDef_01548733_ke07bc003__nm_init) }

fn k_strata_kernel_json_de_types_SettingDef_01548733_ke0c3cb1b__nm_init() -> Arc<String> {
return Arc::new(String::from("levels"));
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_ke0c3cb1b() -> Arc<String> { __nm_konst(13571947628754412600u64, "k_strata_kernel_json_de_types_SettingDef_01548733_ke0c3cb1b", k_strata_kernel_json_de_types_SettingDef_01548733_ke0c3cb1b__nm_init) }

fn k_strata_kernel_json_de_types_SettingDef_01548733_ke8d17291__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_ke8d17291() -> Tstd_Option_28373926 { __nm_konst(1907931092863483851u64, "k_strata_kernel_json_de_types_SettingDef_01548733_ke8d17291", k_strata_kernel_json_de_types_SettingDef_01548733_ke8d17291__nm_init) }

fn k_strata_kernel_json_de_types_SettingDef_01548733_ke9aa53c8__nm_init() -> Tstrata_types_Result_e1ee7947 {
return Tstrata_types_Result_e1ee7947 { v: Arc::new(__nm_Tstrata_types_Result_e1ee7947::C1(Arc::new(String::from("invalid length 4, expected struct SettingDef with 9 elements")))) };
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_ke9aa53c8() -> Tstrata_types_Result_e1ee7947 { __nm_konst(15356077236502856815u64, "k_strata_kernel_json_de_types_SettingDef_01548733_ke9aa53c8", k_strata_kernel_json_de_types_SettingDef_01548733_ke9aa53c8__nm_init) }

fn k_strata_kernel_json_de_types_SettingDef_01548733_kecf8ecb9__nm_init() -> Tstd_Option_4a3189df {
return Tstd_Option_4a3189df { v: Arc::new(__nm_Tstd_Option_4a3189df::C0) };
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_kecf8ecb9() -> Tstd_Option_4a3189df { __nm_konst(13487774389239876740u64, "k_strata_kernel_json_de_types_SettingDef_01548733_kecf8ecb9", k_strata_kernel_json_de_types_SettingDef_01548733_kecf8ecb9__nm_init) }

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_53ab3231 {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_66e67c25;
let mut x_15: Tstrata_types_Result_66e67c25;
let mut r_113: Tstrata_types_Result_53ab3231;
let mut r_315: Tstrata_types_Result_53ab3231;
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
__nm_fail("strata.kernel.json.de.types.SettingDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_types_SettingId_0c9bfdf0(t_13);
} else {
r_14 = k_strata_kernel_json_de_types_SettingDef_01548733_k53921c30();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_66e67c25::C0(__f0) => {
let mut v_16: Tstrata_types_SettingId;
v_16 = __f0;
r_113 = k_strata_kernel_json_de_types_SettingDef_01548733_o1(x_8, v_7, v_16);
}
__nm_Tstrata_types_Result_66e67c25::C1(__f0) => {
let mut v_112: Arc<String>;
v_112 = __f0;
r_113 = Tstrata_types_Result_53ab3231 { v: Arc::new(__nm_Tstrata_types_Result_53ab3231::C1(v_112)) };
}
_ => {
__nm_trap();
}
}
}
r_315 = r_113;
return r_315;
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_o1(mut x_8: Big, mut v_7: Arc<Vec<Tstrata_types_Json>>, mut v_16: Tstrata_types_SettingId) -> Tstrata_types_Result_53ab3231 {
let mut t_17: Big;
let mut t_18: u8;
let mut r_22: Tstrata_types_Result_bf59562b;
let mut x_23: Tstrata_types_Result_bf59562b;
let mut r_111: Tstrata_types_Result_53ab3231;
let mut r_113: Tstrata_types_Result_53ab3231;
t_17 = Big::S(1i64);
t_18 = __nm_blt(t_17, x_8.clone());
if (t_18) != 0 {
let mut t_19: Big;
let mut t_20: Big;
let mut t_21: Tstrata_types_Json;
t_19 = Big::S(1i64);
t_20 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_19.clone(), Big::S(0i64))) | (__nm_ble(t_20, t_19.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.SettingDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_21 = v_7[__nm_ix(((__nm_btos(t_19)) as u64))].clone();
r_22 = k_strata_kernel_json_de_str_172dcb3a(t_21);
} else {
r_22 = k_strata_kernel_json_de_types_SettingDef_01548733_kbf1f2892();
}
x_23 = r_22;
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_24: Arc<String>;
v_24 = __f0;
r_111 = k_strata_kernel_json_de_types_SettingDef_01548733_o2(x_8, v_7, v_16, v_24);
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_110: Arc<String>;
v_110 = __f0;
r_111 = Tstrata_types_Result_53ab3231 { v: Arc::new(__nm_Tstrata_types_Result_53ab3231::C1(v_110)) };
}
_ => {
__nm_trap();
}
}
}
r_113 = r_111;
return r_113;
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_o10(mut v_179: Tstrata_types_Json) -> Tstd_Option_ff8e7cb9 {
let mut t_180: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_e7c89cd1>;
let mut t_181: Tstrata_types_Result_2267a003;
let mut r_182: Tstd_Option_ff8e7cb9;
t_180 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_e7c89cd1 { k_strata_kernel_json_de_types_SettingAllow_3ceff7a7(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_e7c89cd1>) };
t_181 = k_strata_kernel_json_de_option_d689a0d1_u(t_180, v_179);
r_182 = Tstd_Option_ff8e7cb9 { v: Arc::new(__nm_Tstd_Option_ff8e7cb9::C1(t_181)) };
return r_182;
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_o11(mut v_185: Tstrata_types_Result_66e67c25, mut x_184: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_190: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_191: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_185;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_66e67c25::C0(__f0) => {
r_190 = x_184;
}
__nm_Tstrata_types_Result_66e67c25::C1(__f0) => {
let mut v_187: Arc<String>;
let mut t_188: Arc<String>;
let mut t_189: Tstd_Tuple2_c93ae201;
v_187 = __f0;
t_188 = k_strata_kernel_json_de_types_SettingDef_01548733_k6c5ce047();
t_189 = Tstd_Tuple2_c93ae201 { f_0: t_188, f_1: v_187 };
r_190 = { let mut __t = x_184; let __v = t_189; __nm_push("strata.kernel.json.de.types.SettingDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_191 = r_190;
return r_191;
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_o12(mut v_193: Tstrata_types_Result_bf59562b, mut x_192: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_198: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_199: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_193;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_198 = x_192;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_195: Arc<String>;
let mut t_196: Arc<String>;
let mut t_197: Tstd_Tuple2_c93ae201;
v_195 = __f0;
t_196 = k_strata_kernel_json_de_types_SettingDef_01548733_ke07bc003();
t_197 = Tstd_Tuple2_c93ae201 { f_0: t_196, f_1: v_195 };
r_198 = { let mut __t = x_192; let __v = t_197; __nm_push("strata.kernel.json.de.types.SettingDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_199 = r_198;
return r_199;
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_o13(mut v_201: Tstrata_types_Result_5bc38684, mut x_200: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_206: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_207: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_201;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5bc38684::C0(__f0) => {
r_206 = x_200;
}
__nm_Tstrata_types_Result_5bc38684::C1(__f0) => {
let mut v_203: Arc<String>;
let mut t_204: Arc<String>;
let mut t_205: Tstd_Tuple2_c93ae201;
v_203 = __f0;
t_204 = k_strata_kernel_json_de_types_SettingDef_01548733_k1ad2b70f();
t_205 = Tstd_Tuple2_c93ae201 { f_0: t_204, f_1: v_203 };
r_206 = { let mut __t = x_200; let __v = t_205; __nm_push("strata.kernel.json.de.types.SettingDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_207 = r_206;
return r_207;
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_o14(mut v_209: Tstrata_types_Result_fb6d630f, mut x_208: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_214: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_215: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_209;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
r_214 = x_208;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
let mut v_211: Arc<String>;
let mut t_212: Arc<String>;
let mut t_213: Tstd_Tuple2_c93ae201;
v_211 = __f0;
t_212 = k_strata_kernel_json_de_types_SettingDef_01548733_kc23e542f();
t_213 = Tstd_Tuple2_c93ae201 { f_0: t_212, f_1: v_211 };
r_214 = { let mut __t = x_208; let __v = t_213; __nm_push("strata.kernel.json.de.types.SettingDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_215 = r_214;
return r_215;
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_o15(mut v_217: Tstrata_types_Result_e1ee7947, mut x_216: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_222: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_223: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_217;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e1ee7947::C0(__f0) => {
r_222 = x_216;
}
__nm_Tstrata_types_Result_e1ee7947::C1(__f0) => {
let mut v_219: Arc<String>;
let mut t_220: Arc<String>;
let mut t_221: Tstd_Tuple2_c93ae201;
v_219 = __f0;
t_220 = k_strata_kernel_json_de_types_SettingDef_01548733_ke0c3cb1b();
t_221 = Tstd_Tuple2_c93ae201 { f_0: t_220, f_1: v_219 };
r_222 = { let mut __t = x_216; let __v = t_221; __nm_push("strata.kernel.json.de.types.SettingDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_223 = r_222;
return r_223;
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_o16(mut v_225: Tstrata_types_Result_237367ee, mut x_224: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_230: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_231: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_225;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_237367ee::C0(__f0) => {
r_230 = x_224;
}
__nm_Tstrata_types_Result_237367ee::C1(__f0) => {
let mut v_227: Arc<String>;
let mut t_228: Arc<String>;
let mut t_229: Tstd_Tuple2_c93ae201;
v_227 = __f0;
t_228 = k_strata_kernel_json_de_types_SettingDef_01548733_kbb7c2ef9();
t_229 = Tstd_Tuple2_c93ae201 { f_0: t_228, f_1: v_227 };
r_230 = { let mut __t = x_224; let __v = t_229; __nm_push("strata.kernel.json.de.types.SettingDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_231 = r_230;
return r_231;
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_o17(mut v_233: Tstrata_types_Result_f6f61b5e, mut x_232: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_238: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_239: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_233;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f6f61b5e::C0(__f0) => {
r_238 = x_232;
}
__nm_Tstrata_types_Result_f6f61b5e::C1(__f0) => {
let mut v_235: Arc<String>;
let mut t_236: Arc<String>;
let mut t_237: Tstd_Tuple2_c93ae201;
v_235 = __f0;
t_236 = k_strata_kernel_json_de_types_SettingDef_01548733_k0914748d();
t_237 = Tstd_Tuple2_c93ae201 { f_0: t_236, f_1: v_235 };
r_238 = { let mut __t = x_232; let __v = t_237; __nm_push("strata.kernel.json.de.types.SettingDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_239 = r_238;
return r_239;
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_o18(mut v_241: Tstrata_types_Result_d2fe202b, mut x_240: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_246: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_247: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_241;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d2fe202b::C0(__f0) => {
r_246 = x_240;
}
__nm_Tstrata_types_Result_d2fe202b::C1(__f0) => {
let mut v_243: Arc<String>;
let mut t_244: Arc<String>;
let mut t_245: Tstd_Tuple2_c93ae201;
v_243 = __f0;
t_244 = k_strata_kernel_json_de_types_SettingDef_01548733_k770e98e9();
t_245 = Tstd_Tuple2_c93ae201 { f_0: t_244, f_1: v_243 };
r_246 = { let mut __t = x_240; let __v = t_245; __nm_push("strata.kernel.json.de.types.SettingDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_247 = r_246;
return r_247;
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_o19(mut v_249: Tstrata_types_Result_2267a003, mut x_248: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_254: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_255: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_249;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_2267a003::C0(__f0) => {
r_254 = x_248;
}
__nm_Tstrata_types_Result_2267a003::C1(__f0) => {
let mut v_251: Arc<String>;
let mut t_252: Arc<String>;
let mut t_253: Tstd_Tuple2_c93ae201;
v_251 = __f0;
t_252 = k_strata_kernel_json_de_types_SettingDef_01548733_k380dcc80();
t_253 = Tstd_Tuple2_c93ae201 { f_0: t_252, f_1: v_251 };
r_254 = { let mut __t = x_248; let __v = t_253; __nm_push("strata.kernel.json.de.types.SettingDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_255 = r_254;
return r_255;
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_o2(mut x_8: Big, mut v_7: Arc<Vec<Tstrata_types_Json>>, mut v_16: Tstrata_types_SettingId, mut v_24: Arc<String>) -> Tstrata_types_Result_53ab3231 {
let mut t_25: Big;
let mut t_26: u8;
let mut r_30: Tstrata_types_Result_5bc38684;
let mut x_31: Tstrata_types_Result_5bc38684;
let mut r_109: Tstrata_types_Result_53ab3231;
let mut r_111: Tstrata_types_Result_53ab3231;
t_25 = Big::S(2i64);
t_26 = __nm_blt(t_25, x_8.clone());
if (t_26) != 0 {
let mut t_27: Big;
let mut t_28: Big;
let mut t_29: Tstrata_types_Json;
t_27 = Big::S(2i64);
t_28 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_27.clone(), Big::S(0i64))) | (__nm_ble(t_28, t_27.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.SettingDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_29 = v_7[__nm_ix(((__nm_btos(t_27)) as u64))].clone();
r_30 = k_strata_kernel_json_de_types_SettingType_e91b6e8a(t_29);
} else {
r_30 = k_strata_kernel_json_de_types_SettingDef_01548733_k1894abb9();
}
x_31 = r_30;
{ let __nm_s = x_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5bc38684::C0(__f0) => {
let mut v_32: Tstrata_types_SettingType;
v_32 = __f0;
r_109 = k_strata_kernel_json_de_types_SettingDef_01548733_o3(x_8, v_7, v_16, v_24, v_32);
}
__nm_Tstrata_types_Result_5bc38684::C1(__f0) => {
let mut v_108: Arc<String>;
v_108 = __f0;
r_109 = Tstrata_types_Result_53ab3231 { v: Arc::new(__nm_Tstrata_types_Result_53ab3231::C1(v_108)) };
}
_ => {
__nm_trap();
}
}
}
r_111 = r_109;
return r_111;
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_o20(mut t_259: Tstd_Tuple2_c93ae201, mut v_263: Tstd_Tuple2_c93ae201, mut t_258: Tstd_Option_28373926) -> Tstd_Option_28373926 {
let mut t_264: u8;
let mut r_265: Tstd_Option_28373926;
let mut r_266: Tstd_Option_28373926;
t_264 = __nm_slt(&*{t_259.f_0.clone()}, &*{v_263.f_0});
if (t_264) != 0 {
r_265 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_259)) };
} else {
r_265 = t_258;
}
r_266 = r_265;
return r_266;
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_o3(mut x_8: Big, mut v_7: Arc<Vec<Tstrata_types_Json>>, mut v_16: Tstrata_types_SettingId, mut v_24: Arc<String>, mut v_32: Tstrata_types_SettingType) -> Tstrata_types_Result_53ab3231 {
let mut t_33: Big;
let mut t_34: u8;
let mut r_38: Tstrata_types_Result_fb6d630f;
let mut x_39: Tstrata_types_Result_fb6d630f;
let mut r_107: Tstrata_types_Result_53ab3231;
let mut r_109: Tstrata_types_Result_53ab3231;
t_33 = Big::S(3i64);
t_34 = __nm_blt(t_33, x_8.clone());
if (t_34) != 0 {
let mut t_35: Big;
let mut t_36: Big;
let mut t_37: Tstrata_types_Json;
t_35 = Big::S(3i64);
t_36 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_35.clone(), Big::S(0i64))) | (__nm_ble(t_36, t_35.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.SettingDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_37 = v_7[__nm_ix(((__nm_btos(t_35)) as u64))].clone();
r_38 = k_strata_kernel_json_de_types_Value_ac36a9ea(t_37);
} else {
r_38 = k_strata_kernel_json_de_types_SettingDef_01548733_k545d59ea();
}
x_39 = r_38;
{ let __nm_s = x_39;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
let mut v_40: Tstrata_types_Value;
let mut t_41: Big;
let mut t_42: u8;
let mut r_48: Tstrata_types_Result_e1ee7947;
let mut x_49: Tstrata_types_Result_e1ee7947;
let mut r_105: Tstrata_types_Result_53ab3231;
v_40 = __f0;
t_41 = Big::S(4i64);
t_42 = __nm_blt(t_41, x_8.clone());
if (t_42) != 0 {
let mut t_43: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>;
let mut t_44: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_cf587d1f>;
let mut t_45: Big;
let mut t_46: Big;
let mut t_47: Tstrata_types_Json;
t_43 = { (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { k_strata_types_SettingLevel_cmp_2e4e54d7(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>) };
t_44 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_cf587d1f { k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_cf587d1f>) };
t_45 = Big::S(4i64);
t_46 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_45.clone(), Big::S(0i64))) | (__nm_ble(t_46, t_45.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.SettingDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_47 = v_7[__nm_ix(((__nm_btos(t_45)) as u64))].clone();
r_48 = k_strata_kernel_json_de_distinct_set_edf3d253_u(t_43, t_44, t_47);
} else {
r_48 = k_strata_kernel_json_de_types_SettingDef_01548733_ke9aa53c8();
}
x_49 = r_48;
{ let __nm_s = x_49;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e1ee7947::C0(__f0) => {
let mut v_50: Tstd_Set_be3942e6;
let mut t_51: Big;
let mut t_52: u8;
let mut r_57: Tstrata_types_Result_237367ee;
let mut x_58: Tstrata_types_Result_237367ee;
let mut r_103: Tstrata_types_Result_53ab3231;
v_50 = __f0;
t_51 = Big::S(5i64);
t_52 = __nm_blt(t_51, x_8.clone());
if (t_52) != 0 {
let mut t_53: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_cf587d1f>;
let mut t_54: Big;
let mut t_55: Big;
let mut t_56: Tstrata_types_Json;
t_53 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_cf587d1f { k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_cf587d1f>) };
t_54 = Big::S(5i64);
t_55 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_54.clone(), Big::S(0i64))) | (__nm_ble(t_55, t_54.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.SettingDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_56 = v_7[__nm_ix(((__nm_btos(t_54)) as u64))].clone();
r_57 = k_strata_kernel_json_de_option_a1058cea_u(t_53, t_56);
} else {
r_57 = k_strata_kernel_json_de_types_SettingDef_01548733_k7ec7a6f3();
}
x_58 = r_57;
{ let __nm_s = x_58;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_237367ee::C0(__f0) => {
let mut v_59: Tstd_Option_0a901e80;
let mut t_60: Big;
let mut t_61: u8;
let mut r_66: Tstrata_types_Result_f6f61b5e;
let mut x_67: Tstrata_types_Result_f6f61b5e;
let mut r_101: Tstrata_types_Result_53ab3231;
v_59 = __f0;
t_60 = Big::S(6i64);
t_61 = __nm_blt(t_60, x_8.clone());
if (t_61) != 0 {
let mut t_62: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ac3bb241>;
let mut t_63: Big;
let mut t_64: Big;
let mut t_65: Tstrata_types_Json;
t_62 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_ac3bb241 { k_strata_kernel_json_de_types_ProductId_241ad94b(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ac3bb241>) };
t_63 = Big::S(6i64);
t_64 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_63.clone(), Big::S(0i64))) | (__nm_ble(t_64, t_63.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.SettingDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_65 = v_7[__nm_ix(((__nm_btos(t_63)) as u64))].clone();
r_66 = k_strata_kernel_json_de_option_45bccea9_u(t_62, t_65);
} else {
r_66 = k_strata_kernel_json_de_types_SettingDef_01548733_k6a0553fb();
}
x_67 = r_66;
{ let __nm_s = x_67;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f6f61b5e::C0(__f0) => {
let mut v_68: Tstd_Option_3c059af0;
let mut t_69: Big;
let mut t_70: u8;
let mut r_75: Tstrata_types_Result_d2fe202b;
let mut x_76: Tstrata_types_Result_d2fe202b;
let mut r_99: Tstrata_types_Result_53ab3231;
v_68 = __f0;
t_69 = Big::S(7i64);
t_70 = __nm_blt(t_69, x_8.clone());
if (t_70) != 0 {
let mut t_71: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_72: Big;
let mut t_73: Big;
let mut t_74: Tstrata_types_Json;
t_71 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_72 = Big::S(7i64);
t_73 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_72.clone(), Big::S(0i64))) | (__nm_ble(t_73, t_72.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.SettingDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_74 = v_7[__nm_ix(((__nm_btos(t_72)) as u64))].clone();
r_75 = k_strata_kernel_json_de_option_67999e6b_u(t_71, t_74);
} else {
r_75 = k_strata_kernel_json_de_types_SettingDef_01548733_k42bb3c7a();
}
x_76 = r_75;
{ let __nm_s = x_76;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d2fe202b::C0(__f0) => {
let mut v_77: Tstd_Option_ac72a09a;
let mut t_78: Big;
let mut t_79: u8;
let mut r_84: Tstrata_types_Result_2267a003;
let mut x_85: Tstrata_types_Result_2267a003;
let mut r_97: Tstrata_types_Result_53ab3231;
v_77 = __f0;
t_78 = Big::S(8i64);
t_79 = __nm_blt(t_78, x_8.clone());
if (t_79) != 0 {
let mut t_80: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_e7c89cd1>;
let mut t_81: Big;
let mut t_82: Big;
let mut t_83: Tstrata_types_Json;
t_80 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_e7c89cd1 { k_strata_kernel_json_de_types_SettingAllow_3ceff7a7(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_e7c89cd1>) };
t_81 = Big::S(8i64);
t_82 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_81.clone(), Big::S(0i64))) | (__nm_ble(t_82, t_81.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.SettingDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_83 = {v_7}[__nm_ix(((__nm_btos(t_81)) as u64))].clone();
r_84 = k_strata_kernel_json_de_option_d689a0d1_u(t_80, t_83);
} else {
r_84 = k_strata_kernel_json_de_types_SettingDef_01548733_kd51d3ebe();
}
x_85 = r_84;
{ let __nm_s = x_85;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_2267a003::C0(__f0) => {
let mut v_86: Tstd_Option_94b86190;
let mut t_87: Big;
let mut t_88: u8;
let mut r_95: Tstrata_types_Result_53ab3231;
v_86 = __f0;
t_87 = Big::S(9i64);
t_88 = __nm_blt(t_87, x_8.clone());
if (t_88) != 0 {
let mut t_89: Arc<String>;
let mut t_90: Arc<String>;
let mut t_91: Arc<String>;
let mut t_92: Arc<String>;
let mut t_93: Arc<String>;
t_89 = k_strata_kernel_json_de_types_SettingDef_01548733_k6cab1219();
t_90 = __nm_bdec(x_8);
t_91 = __nm_cat(t_89, &*{t_90});
t_92 = k_strata_kernel_json_de_types_SettingDef_01548733_k824c50a1();
t_93 = __nm_cat(t_91, &*{t_92});
r_95 = Tstrata_types_Result_53ab3231 { v: Arc::new(__nm_Tstrata_types_Result_53ab3231::C1(t_93)) };
} else {
let mut t_94: Tstrata_types_SettingDef;
t_94 = Tstrata_types_SettingDef { f_0: v_16, f_1: v_24, f_2: v_32, f_3: v_40, f_4: v_50, f_5: v_59, f_6: v_68, f_7: v_77, f_8: v_86 };
r_95 = Tstrata_types_Result_53ab3231 { v: Arc::new(__nm_Tstrata_types_Result_53ab3231::C0(t_94)) };
}
r_97 = r_95;
}
__nm_Tstrata_types_Result_2267a003::C1(__f0) => {
let mut v_96: Arc<String>;
v_96 = __f0;
r_97 = Tstrata_types_Result_53ab3231 { v: Arc::new(__nm_Tstrata_types_Result_53ab3231::C1(v_96)) };
}
_ => {
__nm_trap();
}
}
}
r_99 = r_97;
}
__nm_Tstrata_types_Result_d2fe202b::C1(__f0) => {
let mut v_98: Arc<String>;
v_98 = __f0;
r_99 = Tstrata_types_Result_53ab3231 { v: Arc::new(__nm_Tstrata_types_Result_53ab3231::C1(v_98)) };
}
_ => {
__nm_trap();
}
}
}
r_101 = r_99;
}
__nm_Tstrata_types_Result_f6f61b5e::C1(__f0) => {
let mut v_100: Arc<String>;
v_100 = __f0;
r_101 = Tstrata_types_Result_53ab3231 { v: Arc::new(__nm_Tstrata_types_Result_53ab3231::C1(v_100)) };
}
_ => {
__nm_trap();
}
}
}
r_103 = r_101;
}
__nm_Tstrata_types_Result_237367ee::C1(__f0) => {
let mut v_102: Arc<String>;
v_102 = __f0;
r_103 = Tstrata_types_Result_53ab3231 { v: Arc::new(__nm_Tstrata_types_Result_53ab3231::C1(v_102)) };
}
_ => {
__nm_trap();
}
}
}
r_105 = r_103;
}
__nm_Tstrata_types_Result_e1ee7947::C1(__f0) => {
let mut v_104: Arc<String>;
v_104 = __f0;
r_105 = Tstrata_types_Result_53ab3231 { v: Arc::new(__nm_Tstrata_types_Result_53ab3231::C1(v_104)) };
}
_ => {
__nm_trap();
}
}
}
r_107 = r_105;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
let mut v_106: Arc<String>;
v_106 = __f0;
r_107 = Tstrata_types_Result_53ab3231 { v: Arc::new(__nm_Tstrata_types_Result_53ab3231::C1(v_106)) };
}
_ => {
__nm_trap();
}
}
}
r_109 = r_107;
return r_109;
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_o4(mut v_114: Tstd_Map_3e2222ea) -> Tstrata_types_Result_53ab3231 {
let mut t_115: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_116: Arc<String>;
let mut t_117: Tstd_Option_3ee93bd4;
let mut r_120: Tstd_Option_67bee7cd;
let mut x_121: Tstd_Option_67bee7cd;
let mut t_122: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_123: Arc<String>;
let mut t_124: Tstd_Option_3ee93bd4;
let mut r_127: Tstd_Option_f2e77094;
let mut x_128: Tstd_Option_f2e77094;
let mut t_129: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_130: Arc<String>;
let mut t_131: Tstd_Option_3ee93bd4;
let mut r_134: Tstd_Option_4a3189df;
let mut x_135: Tstd_Option_4a3189df;
let mut t_136: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_137: Arc<String>;
let mut t_138: Tstd_Option_3ee93bd4;
let mut r_141: Tstd_Option_fdc9bb68;
let mut x_142: Tstd_Option_fdc9bb68;
let mut t_143: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_144: Arc<String>;
let mut t_145: Tstd_Option_3ee93bd4;
let mut r_150: Tstd_Option_24d2d269;
let mut x_151: Tstd_Option_24d2d269;
let mut t_152: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_153: Arc<String>;
let mut t_154: Tstd_Option_3ee93bd4;
let mut r_158: Tstd_Option_76faab21;
let mut x_159: Tstd_Option_76faab21;
let mut t_160: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_161: Arc<String>;
let mut t_162: Tstd_Option_3ee93bd4;
let mut r_166: Tstd_Option_f843eb18;
let mut x_167: Tstd_Option_f843eb18;
let mut t_168: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_169: Arc<String>;
let mut t_170: Tstd_Option_3ee93bd4;
let mut r_174: Tstd_Option_6afa7963;
let mut x_175: Tstd_Option_6afa7963;
let mut t_176: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_177: Arc<String>;
let mut t_178: Tstd_Option_3ee93bd4;
let mut r_182: Tstd_Option_ff8e7cb9;
let mut x_183: Tstd_Option_ff8e7cb9;
let mut x_184: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_191: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_192: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_199: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_200: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_207: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_208: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_215: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_216: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_223: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_224: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_231: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_232: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_239: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_240: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_247: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_248: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_255: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_256: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_257: Tstd_Option_28373926;
let mut t_258: Tstd_Option_28373926;
let mut t_260: u64;
let mut t_261: u64;
let mut r_314: Tstrata_types_Result_53ab3231;
let mut r_315: Tstrata_types_Result_53ab3231;
t_115 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_116 = k_strata_kernel_json_de_types_SettingDef_01548733_k6c5ce047();
t_117 = k_std_map_get_a108ffd7_u(t_115, v_114.clone(), t_116);
{ let __nm_s = t_117;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_120 = k_strata_kernel_json_de_types_SettingDef_01548733_kab77f61d();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_118: Tstrata_types_Json;
let mut t_119: Tstrata_types_Result_66e67c25;
v_118 = __f0;
t_119 = k_strata_kernel_json_de_types_SettingId_0c9bfdf0(v_118);
r_120 = Tstd_Option_67bee7cd { v: Arc::new(__nm_Tstd_Option_67bee7cd::C1(t_119)) };
}
_ => {
__nm_trap();
}
}
}
x_121 = r_120;
t_122 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_123 = k_strata_kernel_json_de_types_SettingDef_01548733_ke07bc003();
t_124 = k_std_map_get_a108ffd7_u(t_122, v_114.clone(), t_123);
{ let __nm_s = t_124;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_127 = k_strata_kernel_json_de_types_SettingDef_01548733_k00dc50b7();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_125: Tstrata_types_Json;
let mut t_126: Tstrata_types_Result_bf59562b;
v_125 = __f0;
t_126 = k_strata_kernel_json_de_str_172dcb3a(v_125);
r_127 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_126)) };
}
_ => {
__nm_trap();
}
}
}
x_128 = r_127;
t_129 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_130 = k_strata_kernel_json_de_types_SettingDef_01548733_k1ad2b70f();
t_131 = k_std_map_get_a108ffd7_u(t_129, v_114.clone(), t_130);
{ let __nm_s = t_131;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_134 = k_strata_kernel_json_de_types_SettingDef_01548733_kecf8ecb9();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_132: Tstrata_types_Json;
let mut t_133: Tstrata_types_Result_5bc38684;
v_132 = __f0;
t_133 = k_strata_kernel_json_de_types_SettingType_e91b6e8a(v_132);
r_134 = Tstd_Option_4a3189df { v: Arc::new(__nm_Tstd_Option_4a3189df::C1(t_133)) };
}
_ => {
__nm_trap();
}
}
}
x_135 = r_134;
t_136 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_137 = k_strata_kernel_json_de_types_SettingDef_01548733_kc23e542f();
t_138 = k_std_map_get_a108ffd7_u(t_136, v_114.clone(), t_137);
{ let __nm_s = t_138;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_141 = k_strata_kernel_json_de_types_SettingDef_01548733_k028d074a();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_139: Tstrata_types_Json;
let mut t_140: Tstrata_types_Result_fb6d630f;
v_139 = __f0;
t_140 = k_strata_kernel_json_de_types_Value_ac36a9ea(v_139);
r_141 = Tstd_Option_fdc9bb68 { v: Arc::new(__nm_Tstd_Option_fdc9bb68::C1(t_140)) };
}
_ => {
__nm_trap();
}
}
}
x_142 = r_141;
t_143 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_144 = k_strata_kernel_json_de_types_SettingDef_01548733_ke0c3cb1b();
t_145 = k_std_map_get_a108ffd7_u(t_143, v_114.clone(), t_144);
{ let __nm_s = t_145;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_150 = k_strata_kernel_json_de_types_SettingDef_01548733_k57be15b7();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_146: Tstrata_types_Json;
v_146 = __f0;
r_150 = k_strata_kernel_json_de_types_SettingDef_01548733_o6(v_146);
}
_ => {
__nm_trap();
}
}
}
x_151 = r_150;
t_152 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_153 = k_strata_kernel_json_de_types_SettingDef_01548733_kbb7c2ef9();
t_154 = k_std_map_get_a108ffd7_u(t_152, v_114.clone(), t_153);
{ let __nm_s = t_154;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_158 = k_strata_kernel_json_de_types_SettingDef_01548733_k16effd02();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_155: Tstrata_types_Json;
v_155 = __f0;
r_158 = k_strata_kernel_json_de_types_SettingDef_01548733_o7(v_155);
}
_ => {
__nm_trap();
}
}
}
x_159 = r_158;
t_160 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_161 = k_strata_kernel_json_de_types_SettingDef_01548733_k0914748d();
t_162 = k_std_map_get_a108ffd7_u(t_160, v_114.clone(), t_161);
{ let __nm_s = t_162;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_166 = k_strata_kernel_json_de_types_SettingDef_01548733_k44c4029e();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_163: Tstrata_types_Json;
v_163 = __f0;
r_166 = k_strata_kernel_json_de_types_SettingDef_01548733_o8(v_163);
}
_ => {
__nm_trap();
}
}
}
x_167 = r_166;
t_168 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_169 = k_strata_kernel_json_de_types_SettingDef_01548733_k770e98e9();
t_170 = k_std_map_get_a108ffd7_u(t_168, v_114.clone(), t_169);
{ let __nm_s = t_170;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_174 = k_strata_kernel_json_de_types_SettingDef_01548733_k4ffe06f2();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_171: Tstrata_types_Json;
v_171 = __f0;
r_174 = k_strata_kernel_json_de_types_SettingDef_01548733_o9(v_171);
}
_ => {
__nm_trap();
}
}
}
x_175 = r_174;
t_176 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_177 = k_strata_kernel_json_de_types_SettingDef_01548733_k380dcc80();
t_178 = k_std_map_get_a108ffd7_u(t_176, v_114, t_177);
{ let __nm_s = t_178;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_182 = k_strata_kernel_json_de_types_SettingDef_01548733_k23c0adc4();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_179: Tstrata_types_Json;
v_179 = __f0;
r_182 = k_strata_kernel_json_de_types_SettingDef_01548733_o10(v_179);
}
_ => {
__nm_trap();
}
}
}
x_183 = r_182;
x_184 = k_strata_kernel_json_de_types_SettingDef_01548733_k759de6c0();
{ let __nm_s = x_121.clone();
match &*__nm_s.v {
__nm_Tstd_Option_67bee7cd::C0 => {
r_191 = x_184;
}
__nm_Tstd_Option_67bee7cd::C1(__f0) => {
let mut v_185: Tstrata_types_Result_66e67c25;
v_185 = __f0.clone();
r_191 = k_strata_kernel_json_de_types_SettingDef_01548733_o11(v_185, x_184);
}
_ => {
__nm_trap();
}
}
}
x_192 = r_191;
{ let __nm_s = x_128.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_199 = x_192;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_193: Tstrata_types_Result_bf59562b;
v_193 = __f0.clone();
r_199 = k_strata_kernel_json_de_types_SettingDef_01548733_o12(v_193, x_192);
}
_ => {
__nm_trap();
}
}
}
x_200 = r_199;
{ let __nm_s = x_135.clone();
match &*__nm_s.v {
__nm_Tstd_Option_4a3189df::C0 => {
r_207 = x_200;
}
__nm_Tstd_Option_4a3189df::C1(__f0) => {
let mut v_201: Tstrata_types_Result_5bc38684;
v_201 = __f0.clone();
r_207 = k_strata_kernel_json_de_types_SettingDef_01548733_o13(v_201, x_200);
}
_ => {
__nm_trap();
}
}
}
x_208 = r_207;
{ let __nm_s = x_142.clone();
match &*__nm_s.v {
__nm_Tstd_Option_fdc9bb68::C0 => {
r_215 = x_208;
}
__nm_Tstd_Option_fdc9bb68::C1(__f0) => {
let mut v_209: Tstrata_types_Result_fb6d630f;
v_209 = __f0.clone();
r_215 = k_strata_kernel_json_de_types_SettingDef_01548733_o14(v_209, x_208);
}
_ => {
__nm_trap();
}
}
}
x_216 = r_215;
{ let __nm_s = x_151.clone();
match &*__nm_s.v {
__nm_Tstd_Option_24d2d269::C0 => {
r_223 = x_216;
}
__nm_Tstd_Option_24d2d269::C1(__f0) => {
let mut v_217: Tstrata_types_Result_e1ee7947;
v_217 = __f0.clone();
r_223 = k_strata_kernel_json_de_types_SettingDef_01548733_o15(v_217, x_216);
}
_ => {
__nm_trap();
}
}
}
x_224 = r_223;
{ let __nm_s = x_159.clone();
match &*__nm_s.v {
__nm_Tstd_Option_76faab21::C0 => {
r_231 = x_224;
}
__nm_Tstd_Option_76faab21::C1(__f0) => {
let mut v_225: Tstrata_types_Result_237367ee;
v_225 = __f0.clone();
r_231 = k_strata_kernel_json_de_types_SettingDef_01548733_o16(v_225, x_224);
}
_ => {
__nm_trap();
}
}
}
x_232 = r_231;
{ let __nm_s = x_167.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f843eb18::C0 => {
r_239 = x_232;
}
__nm_Tstd_Option_f843eb18::C1(__f0) => {
let mut v_233: Tstrata_types_Result_f6f61b5e;
v_233 = __f0.clone();
r_239 = k_strata_kernel_json_de_types_SettingDef_01548733_o17(v_233, x_232);
}
_ => {
__nm_trap();
}
}
}
x_240 = r_239;
{ let __nm_s = x_175.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6afa7963::C0 => {
r_247 = x_240;
}
__nm_Tstd_Option_6afa7963::C1(__f0) => {
let mut v_241: Tstrata_types_Result_d2fe202b;
v_241 = __f0.clone();
r_247 = k_strata_kernel_json_de_types_SettingDef_01548733_o18(v_241, x_240);
}
_ => {
__nm_trap();
}
}
}
x_248 = r_247;
{ let __nm_s = x_183.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ff8e7cb9::C0 => {
r_255 = x_248;
}
__nm_Tstd_Option_ff8e7cb9::C1(__f0) => {
let mut v_249: Tstrata_types_Result_2267a003;
v_249 = __f0.clone();
r_255 = k_strata_kernel_json_de_types_SettingDef_01548733_o19(v_249, x_248);
}
_ => {
__nm_trap();
}
}
}
x_256 = r_255;
t_257 = k_strata_kernel_json_de_types_SettingDef_01548733_ke8d17291();
t_258 = t_257;
t_260 = 0u64;
t_261 = (x_256.len() as u64);
'l_L_262: loop {
__nm_tick("strata.kernel.json.de.types.SettingDef");
let mut t_259: Tstd_Tuple2_c93ae201;
let mut r_266: Tstd_Option_28373926;
if ((((t_260) >= (t_261)) as u8)) != 0 {
break 'l_L_262;
} else {
}
t_259 = x_256[__nm_ix(t_260)].clone();
{ let __nm_s = t_258.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_266 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_259)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_263: Tstd_Tuple2_c93ae201;
v_263 = __f0.clone();
r_266 = k_strata_kernel_json_de_types_SettingDef_01548733_o20(t_259, v_263, t_258);
}
_ => {
__nm_trap();
}
}
}
t_258 = r_266;
t_260 = (t_260).wrapping_add(1u64);
}
{ let __nm_s = t_258;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
r_314 = k_strata_kernel_json_de_types_SettingDef_01548733_o5(x_121, x_128, x_135, x_142, x_151, x_159, x_167, x_175, x_183);
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_313: Tstd_Tuple2_c93ae201;
v_313 = __f0;
r_314 = Tstrata_types_Result_53ab3231 { v: Arc::new(__nm_Tstrata_types_Result_53ab3231::C1(v_313.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_315 = r_314;
return r_315;
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_o5(mut x_121: Tstd_Option_67bee7cd, mut x_128: Tstd_Option_f2e77094, mut x_135: Tstd_Option_4a3189df, mut x_142: Tstd_Option_fdc9bb68, mut x_151: Tstd_Option_24d2d269, mut x_159: Tstd_Option_76faab21, mut x_167: Tstd_Option_f843eb18, mut x_175: Tstd_Option_6afa7963, mut x_183: Tstd_Option_ff8e7cb9) -> Tstrata_types_Result_53ab3231 {
let mut r_268: Tstrata_types_Result_66e67c25;
let mut r_312: Tstrata_types_Result_53ab3231;
let mut r_314: Tstrata_types_Result_53ab3231;
{ let __nm_s = x_121;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_67bee7cd::C0 => {
r_268 = k_strata_kernel_json_de_types_SettingDef_01548733_k7dccc429();
}
__nm_Tstd_Option_67bee7cd::C1(__f0) => {
let mut v_267: Tstrata_types_Result_66e67c25;
v_267 = __f0;
r_268 = v_267;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_268;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_66e67c25::C0(__f0) => {
let mut v_269: Tstrata_types_SettingId;
let mut r_271: Tstrata_types_Result_bf59562b;
let mut r_310: Tstrata_types_Result_53ab3231;
v_269 = __f0;
{ let __nm_s = x_128;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_271 = k_strata_kernel_json_de_types_SettingDef_01548733_k6fd51696();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_270: Tstrata_types_Result_bf59562b;
v_270 = __f0;
r_271 = v_270;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_271;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_272: Arc<String>;
let mut r_274: Tstrata_types_Result_5bc38684;
let mut r_308: Tstrata_types_Result_53ab3231;
v_272 = __f0;
{ let __nm_s = x_135;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4a3189df::C0 => {
r_274 = k_strata_kernel_json_de_types_SettingDef_01548733_k229ff24d();
}
__nm_Tstd_Option_4a3189df::C1(__f0) => {
let mut v_273: Tstrata_types_Result_5bc38684;
v_273 = __f0;
r_274 = v_273;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_274;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5bc38684::C0(__f0) => {
let mut v_275: Tstrata_types_SettingType;
let mut r_277: Tstrata_types_Result_fb6d630f;
let mut r_306: Tstrata_types_Result_53ab3231;
v_275 = __f0;
{ let __nm_s = x_142;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fdc9bb68::C0 => {
r_277 = k_strata_kernel_json_de_types_SettingDef_01548733_k66af02bf();
}
__nm_Tstd_Option_fdc9bb68::C1(__f0) => {
let mut v_276: Tstrata_types_Result_fb6d630f;
v_276 = __f0;
r_277 = v_276;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_277;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
let mut v_278: Tstrata_types_Value;
let mut r_280: Tstrata_types_Result_e1ee7947;
let mut r_304: Tstrata_types_Result_53ab3231;
v_278 = __f0;
{ let __nm_s = x_151;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_24d2d269::C0 => {
r_280 = k_strata_kernel_json_de_types_SettingDef_01548733_k91a80894();
}
__nm_Tstd_Option_24d2d269::C1(__f0) => {
let mut v_279: Tstrata_types_Result_e1ee7947;
v_279 = __f0;
r_280 = v_279;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_280;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e1ee7947::C0(__f0) => {
let mut v_281: Tstd_Set_be3942e6;
let mut r_283: Tstrata_types_Result_237367ee;
let mut r_302: Tstrata_types_Result_53ab3231;
v_281 = __f0;
{ let __nm_s = x_159;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_76faab21::C0 => {
r_283 = k_strata_kernel_json_de_types_SettingDef_01548733_k7ec7a6f3();
}
__nm_Tstd_Option_76faab21::C1(__f0) => {
let mut v_282: Tstrata_types_Result_237367ee;
v_282 = __f0;
r_283 = v_282;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_283;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_237367ee::C0(__f0) => {
let mut v_284: Tstd_Option_0a901e80;
let mut r_286: Tstrata_types_Result_f6f61b5e;
let mut r_300: Tstrata_types_Result_53ab3231;
v_284 = __f0;
{ let __nm_s = x_167;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f843eb18::C0 => {
r_286 = k_strata_kernel_json_de_types_SettingDef_01548733_k6a0553fb();
}
__nm_Tstd_Option_f843eb18::C1(__f0) => {
let mut v_285: Tstrata_types_Result_f6f61b5e;
v_285 = __f0;
r_286 = v_285;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_286;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f6f61b5e::C0(__f0) => {
let mut v_287: Tstd_Option_3c059af0;
let mut r_289: Tstrata_types_Result_d2fe202b;
let mut r_298: Tstrata_types_Result_53ab3231;
v_287 = __f0;
{ let __nm_s = x_175;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6afa7963::C0 => {
r_289 = k_strata_kernel_json_de_types_SettingDef_01548733_k42bb3c7a();
}
__nm_Tstd_Option_6afa7963::C1(__f0) => {
let mut v_288: Tstrata_types_Result_d2fe202b;
v_288 = __f0;
r_289 = v_288;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_289;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d2fe202b::C0(__f0) => {
let mut v_290: Tstd_Option_ac72a09a;
let mut r_292: Tstrata_types_Result_2267a003;
let mut r_296: Tstrata_types_Result_53ab3231;
v_290 = __f0;
{ let __nm_s = x_183;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ff8e7cb9::C0 => {
r_292 = k_strata_kernel_json_de_types_SettingDef_01548733_kd51d3ebe();
}
__nm_Tstd_Option_ff8e7cb9::C1(__f0) => {
let mut v_291: Tstrata_types_Result_2267a003;
v_291 = __f0;
r_292 = v_291;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_292;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_2267a003::C0(__f0) => {
let mut v_293: Tstd_Option_94b86190;
let mut t_294: Tstrata_types_SettingDef;
v_293 = __f0;
t_294 = Tstrata_types_SettingDef { f_0: v_269, f_1: v_272, f_2: v_275, f_3: v_278, f_4: v_281, f_5: v_284, f_6: v_287, f_7: v_290, f_8: v_293 };
r_296 = Tstrata_types_Result_53ab3231 { v: Arc::new(__nm_Tstrata_types_Result_53ab3231::C0(t_294)) };
}
__nm_Tstrata_types_Result_2267a003::C1(__f0) => {
let mut v_295: Arc<String>;
v_295 = __f0;
r_296 = Tstrata_types_Result_53ab3231 { v: Arc::new(__nm_Tstrata_types_Result_53ab3231::C1(v_295)) };
}
_ => {
__nm_trap();
}
}
}
r_298 = r_296;
}
__nm_Tstrata_types_Result_d2fe202b::C1(__f0) => {
let mut v_297: Arc<String>;
v_297 = __f0;
r_298 = Tstrata_types_Result_53ab3231 { v: Arc::new(__nm_Tstrata_types_Result_53ab3231::C1(v_297)) };
}
_ => {
__nm_trap();
}
}
}
r_300 = r_298;
}
__nm_Tstrata_types_Result_f6f61b5e::C1(__f0) => {
let mut v_299: Arc<String>;
v_299 = __f0;
r_300 = Tstrata_types_Result_53ab3231 { v: Arc::new(__nm_Tstrata_types_Result_53ab3231::C1(v_299)) };
}
_ => {
__nm_trap();
}
}
}
r_302 = r_300;
}
__nm_Tstrata_types_Result_237367ee::C1(__f0) => {
let mut v_301: Arc<String>;
v_301 = __f0;
r_302 = Tstrata_types_Result_53ab3231 { v: Arc::new(__nm_Tstrata_types_Result_53ab3231::C1(v_301)) };
}
_ => {
__nm_trap();
}
}
}
r_304 = r_302;
}
__nm_Tstrata_types_Result_e1ee7947::C1(__f0) => {
let mut v_303: Arc<String>;
v_303 = __f0;
r_304 = Tstrata_types_Result_53ab3231 { v: Arc::new(__nm_Tstrata_types_Result_53ab3231::C1(v_303)) };
}
_ => {
__nm_trap();
}
}
}
r_306 = r_304;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
let mut v_305: Arc<String>;
v_305 = __f0;
r_306 = Tstrata_types_Result_53ab3231 { v: Arc::new(__nm_Tstrata_types_Result_53ab3231::C1(v_305)) };
}
_ => {
__nm_trap();
}
}
}
r_308 = r_306;
}
__nm_Tstrata_types_Result_5bc38684::C1(__f0) => {
let mut v_307: Arc<String>;
v_307 = __f0;
r_308 = Tstrata_types_Result_53ab3231 { v: Arc::new(__nm_Tstrata_types_Result_53ab3231::C1(v_307)) };
}
_ => {
__nm_trap();
}
}
}
r_310 = r_308;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_309: Arc<String>;
v_309 = __f0;
r_310 = Tstrata_types_Result_53ab3231 { v: Arc::new(__nm_Tstrata_types_Result_53ab3231::C1(v_309)) };
}
_ => {
__nm_trap();
}
}
}
r_312 = r_310;
}
__nm_Tstrata_types_Result_66e67c25::C1(__f0) => {
let mut v_311: Arc<String>;
v_311 = __f0;
r_312 = Tstrata_types_Result_53ab3231 { v: Arc::new(__nm_Tstrata_types_Result_53ab3231::C1(v_311)) };
}
_ => {
__nm_trap();
}
}
}
r_314 = r_312;
return r_314;
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_o6(mut v_146: Tstrata_types_Json) -> Tstd_Option_24d2d269 {
let mut t_147: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>;
let mut t_148: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_cf587d1f>;
let mut t_149: Tstrata_types_Result_e1ee7947;
let mut r_150: Tstd_Option_24d2d269;
t_147 = { (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { k_strata_types_SettingLevel_cmp_2e4e54d7(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>) };
t_148 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_cf587d1f { k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_cf587d1f>) };
t_149 = k_strata_kernel_json_de_distinct_set_edf3d253_u(t_147, t_148, v_146);
r_150 = Tstd_Option_24d2d269 { v: Arc::new(__nm_Tstd_Option_24d2d269::C1(t_149)) };
return r_150;
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_o7(mut v_155: Tstrata_types_Json) -> Tstd_Option_76faab21 {
let mut t_156: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_cf587d1f>;
let mut t_157: Tstrata_types_Result_237367ee;
let mut r_158: Tstd_Option_76faab21;
t_156 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_cf587d1f { k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_cf587d1f>) };
t_157 = k_strata_kernel_json_de_option_a1058cea_u(t_156, v_155);
r_158 = Tstd_Option_76faab21 { v: Arc::new(__nm_Tstd_Option_76faab21::C1(t_157)) };
return r_158;
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_o8(mut v_163: Tstrata_types_Json) -> Tstd_Option_f843eb18 {
let mut t_164: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ac3bb241>;
let mut t_165: Tstrata_types_Result_f6f61b5e;
let mut r_166: Tstd_Option_f843eb18;
t_164 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_ac3bb241 { k_strata_kernel_json_de_types_ProductId_241ad94b(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ac3bb241>) };
t_165 = k_strata_kernel_json_de_option_45bccea9_u(t_164, v_163);
r_166 = Tstd_Option_f843eb18 { v: Arc::new(__nm_Tstd_Option_f843eb18::C1(t_165)) };
return r_166;
}

pub fn k_strata_kernel_json_de_types_SettingDef_01548733_o9(mut v_171: Tstrata_types_Json) -> Tstd_Option_6afa7963 {
let mut t_172: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_173: Tstrata_types_Result_d2fe202b;
let mut r_174: Tstd_Option_6afa7963;
t_172 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_173 = k_strata_kernel_json_de_option_67999e6b_u(t_172, v_171);
r_174 = Tstd_Option_6afa7963 { v: Arc::new(__nm_Tstd_Option_6afa7963::C1(t_173)) };
return r_174;
}

pub fn k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_cf587d1f {
let mut r_94: Tstrata_types_Result_cf587d1f;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_5: Arc<String>;
let mut x_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: u8;
let mut r_22: Tstrata_types_Result_cf587d1f;
v_5 = __f0.clone();
x_6 = v_5;
t_7 = k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_k788975dc();
t_8 = __nm_seq(&*{x_6.clone()}, &*{t_7});
if (t_8) != 0 {
r_22 = k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_kd892a6a7();
} else {
let mut t_9: Arc<String>;
let mut t_10: u8;
let mut r_21: Tstrata_types_Result_cf587d1f;
t_9 = k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_kdaf0fbff();
t_10 = __nm_seq(&*{x_6.clone()}, &*{t_9});
if (t_10) != 0 {
r_21 = k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_kfee07787();
} else {
let mut t_11: Arc<String>;
let mut t_12: u8;
let mut r_20: Tstrata_types_Result_cf587d1f;
t_11 = k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_kb289fe78();
t_12 = __nm_seq(&*{x_6.clone()}, &*{t_11});
if (t_12) != 0 {
r_20 = k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_ka415047e();
} else {
let mut t_13: Arc<String>;
let mut t_14: u8;
let mut r_19: Tstrata_types_Result_cf587d1f;
t_13 = k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_k0298412b();
t_14 = __nm_seq(&*{x_6.clone()}, &*{t_13});
if (t_14) != 0 {
r_19 = k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_kcbfb6ce8();
} else {
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
t_15 = k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_k15aa311f();
t_16 = __nm_cat(t_15, &*{x_6});
t_17 = k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_k0e1ce872();
t_18 = __nm_cat(t_16, &*{t_17});
r_19 = Tstrata_types_Result_cf587d1f { v: Arc::new(__nm_Tstrata_types_Result_cf587d1f::C1(t_18)) };
}
r_20 = r_19;
}
r_21 = r_20;
}
r_22 = r_21;
}
r_94 = r_22;
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_25: Tstd_Map_3e2222ea;
let mut t_26: Big;
let mut t_27: Big;
let mut t_28: u8;
let mut r_93: Tstrata_types_Result_cf587d1f;
v_25 = __f0.clone();
t_26 = k_std_map_size_a9803e75(v_25.clone());
t_27 = Big::S(1i64);
t_28 = __nm_beq(t_26, t_27);
if (t_28) != 0 {
let mut t_29: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_30: Big;
let mut t_31: Big;
let mut t_32: Tstd_Tuple2_10f8778a;
let mut t_33: Arc<String>;
let mut t_34: u8;
let mut r_92: Tstrata_types_Result_cf587d1f;
t_29 = k_std_map_entries_cdcfb600(v_25);
t_30 = Big::S(0i64);
t_31 = __nm_bofu((((t_29.len() as u64)) as u128));
if (((__nm_blt(t_30.clone(), Big::S(0i64))) | (__nm_ble(t_31, t_30.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.SettingLevel", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_32 = {t_29}[__nm_ix(((__nm_btos(t_30)) as u64))].clone();
t_33 = k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_k788975dc();
t_34 = __nm_seq(&*{t_32.f_0.clone()}, &*{t_33});
if (t_34) != 0 {
let mut r_45: Tstrata_types_Result_cf587d1f;
{ let __nm_s = t_32.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_45 = k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_kd892a6a7();
}
_ => {
let mut t_36: Arc<String>;
t_36 = k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_k31bd986c();
r_45 = k_strata_kernel_json_de_invalid_d34f1f74_u(t_32.f_1, t_36);
}
}
}
r_92 = r_45;
} else {
let mut t_46: Arc<String>;
let mut t_47: u8;
let mut r_91: Tstrata_types_Result_cf587d1f;
t_46 = k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_kdaf0fbff();
t_47 = __nm_seq(&*{t_32.f_0.clone()}, &*{t_46});
if (t_47) != 0 {
let mut r_58: Tstrata_types_Result_cf587d1f;
{ let __nm_s = t_32.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_58 = k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_kfee07787();
}
_ => {
let mut t_49: Arc<String>;
t_49 = k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_k31bd986c();
r_58 = k_strata_kernel_json_de_invalid_d34f1f74_u(t_32.f_1, t_49);
}
}
}
r_91 = r_58;
} else {
let mut t_59: Arc<String>;
let mut t_60: u8;
let mut r_90: Tstrata_types_Result_cf587d1f;
t_59 = k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_kb289fe78();
t_60 = __nm_seq(&*{t_32.f_0.clone()}, &*{t_59});
if (t_60) != 0 {
let mut r_71: Tstrata_types_Result_cf587d1f;
{ let __nm_s = t_32.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_71 = k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_ka415047e();
}
_ => {
let mut t_62: Arc<String>;
t_62 = k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_k31bd986c();
r_71 = k_strata_kernel_json_de_invalid_d34f1f74_u(t_32.f_1, t_62);
}
}
}
r_90 = r_71;
} else {
let mut t_72: Arc<String>;
let mut t_73: u8;
let mut r_89: Tstrata_types_Result_cf587d1f;
t_72 = k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_k0298412b();
t_73 = __nm_seq(&*{t_32.f_0.clone()}, &*{t_72});
if (t_73) != 0 {
let mut r_84: Tstrata_types_Result_cf587d1f;
{ let __nm_s = t_32.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_84 = k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_kcbfb6ce8();
}
_ => {
let mut t_75: Arc<String>;
t_75 = k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_k31bd986c();
r_84 = k_strata_kernel_json_de_invalid_d34f1f74_u(t_32.f_1, t_75);
}
}
}
r_89 = r_84;
} else {
let mut t_85: Arc<String>;
let mut t_86: Arc<String>;
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
t_85 = k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_k15aa311f();
t_86 = __nm_cat(t_85, &*{t_32.f_0});
t_87 = k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_k0e1ce872();
t_88 = __nm_cat(t_86, &*{t_87});
r_89 = Tstrata_types_Result_cf587d1f { v: Arc::new(__nm_Tstrata_types_Result_cf587d1f::C1(t_88)) };
}
r_90 = r_89;
}
r_91 = r_90;
}
r_92 = r_91;
}
r_93 = r_92;
} else {
r_93 = k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_k981aad1f();
}
r_94 = r_93;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_ka0eb698c();
r_94 = k_strata_kernel_json_de_invalid_d34f1f74_u(a0, t_0);
}
}
}
return r_94;
}

fn k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_k0298412b__nm_init() -> Arc<String> {
return Arc::new(String::from("person"));
}

pub fn k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_k0298412b() -> Arc<String> { __nm_konst(18122145927870746983u64, "k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_k0298412b", k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_k0298412b__nm_init) }

fn k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_k0e1ce872__nm_init() -> Arc<String> {
return Arc::new(String::from("`, expected one of `platform`, `tenant`, `team`, `person`"));
}

pub fn k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_k0e1ce872() -> Arc<String> { __nm_konst(17692753642693860303u64, "k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_k0e1ce872", k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_k0e1ce872__nm_init) }

fn k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_k15aa311f__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown variant `"));
}

pub fn k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_k15aa311f() -> Arc<String> { __nm_konst(13474960549205594582u64, "k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_k15aa311f", k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_k15aa311f__nm_init) }

fn k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_k31bd986c__nm_init() -> Arc<String> {
return Arc::new(String::from("unit"));
}

pub fn k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_k31bd986c() -> Arc<String> { __nm_konst(5895301521291487199u64, "k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_k31bd986c", k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_k31bd986c__nm_init) }

fn k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_k788975dc__nm_init() -> Arc<String> {
return Arc::new(String::from("platform"));
}

pub fn k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_k788975dc() -> Arc<String> { __nm_konst(8368094940631773541u64, "k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_k788975dc", k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_k788975dc__nm_init) }

fn k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_k981aad1f__nm_init() -> Tstrata_types_Result_cf587d1f {
return Tstrata_types_Result_cf587d1f { v: Arc::new(__nm_Tstrata_types_Result_cf587d1f::C1(Arc::new(String::from("invalid value: map, expected map with a single key")))) };
}

pub fn k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_k981aad1f() -> Tstrata_types_Result_cf587d1f { __nm_konst(5424601896165706407u64, "k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_k981aad1f", k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_k981aad1f__nm_init) }

fn k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_ka0eb698c__nm_init() -> Arc<String> {
return Arc::new(String::from("string or map"));
}

pub fn k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_ka0eb698c() -> Arc<String> { __nm_konst(3836959148679348675u64, "k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_ka0eb698c", k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_ka0eb698c__nm_init) }

fn k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_ka415047e__nm_init() -> Tstrata_types_Result_cf587d1f {
let mut t_0: Tstrata_types_SettingLevel;
t_0 = Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C2) };
return Tstrata_types_Result_cf587d1f { v: Arc::new(__nm_Tstrata_types_Result_cf587d1f::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_ka415047e() -> Tstrata_types_Result_cf587d1f { __nm_konst(549318441341887308u64, "k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_ka415047e", k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_ka415047e__nm_init) }

fn k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_kb289fe78__nm_init() -> Arc<String> {
return Arc::new(String::from("team"));
}

pub fn k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_kb289fe78() -> Arc<String> { __nm_konst(6396636421222701073u64, "k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_kb289fe78", k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_kb289fe78__nm_init) }

fn k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_kcbfb6ce8__nm_init() -> Tstrata_types_Result_cf587d1f {
let mut t_0: Tstrata_types_SettingLevel;
t_0 = Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C3) };
return Tstrata_types_Result_cf587d1f { v: Arc::new(__nm_Tstrata_types_Result_cf587d1f::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_kcbfb6ce8() -> Tstrata_types_Result_cf587d1f { __nm_konst(13241520973951893094u64, "k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_kcbfb6ce8", k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_kcbfb6ce8__nm_init) }

fn k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_kd892a6a7__nm_init() -> Tstrata_types_Result_cf587d1f {
let mut t_0: Tstrata_types_SettingLevel;
t_0 = Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C0) };
return Tstrata_types_Result_cf587d1f { v: Arc::new(__nm_Tstrata_types_Result_cf587d1f::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_kd892a6a7() -> Tstrata_types_Result_cf587d1f { __nm_konst(14885610890523944356u64, "k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_kd892a6a7", k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_kd892a6a7__nm_init) }

fn k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_kdaf0fbff__nm_init() -> Arc<String> {
return Arc::new(String::from("tenant"));
}

pub fn k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_kdaf0fbff() -> Arc<String> { __nm_konst(8318856192321882974u64, "k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_kdaf0fbff", k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_kdaf0fbff__nm_init) }

fn k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_kfee07787__nm_init() -> Tstrata_types_Result_cf587d1f {
let mut t_0: Tstrata_types_SettingLevel;
t_0 = Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C1) };
return Tstrata_types_Result_cf587d1f { v: Arc::new(__nm_Tstrata_types_Result_cf587d1f::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_kfee07787() -> Tstrata_types_Result_cf587d1f { __nm_konst(3773948198409441073u64, "k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_kfee07787", k_strata_kernel_json_de_types_SettingLevel_6b0ab2f5_kfee07787__nm_init) }

pub fn k_strata_kernel_json_de_types_SettingType_e91b6e8a(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_5bc38684 {
let mut t_0: Tstrata_types_Result_bf59562b;
let mut r_14: Tstrata_types_Result_5bc38684;
t_0 = k_strata_kernel_json_de_str_172dcb3a(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_1: Arc<String>;
let mut t_2: Tstrata_types_Result_df43888f;
let mut r_12: Tstrata_types_Result_5bc38684;
v_1 = __f0;
t_2 = k_strata_kernel_model_SettingType_new_38fbcfb4(v_1);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_df43888f::C0(__f0) => {
let mut v_3: Tstrata_types_SettingType;
v_3 = __f0;
r_12 = Tstrata_types_Result_5bc38684 { v: Arc::new(__nm_Tstrata_types_Result_5bc38684::C0(v_3)) };
}
__nm_Tstrata_types_Result_df43888f::C1(__f0) => {
let mut v_4: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
v_4 = __f0;
t_5 = k_strata_kernel_json_de_types_SettingType_e91b6e8a_k1f13b17d();
t_6 = __nm_cat(t_5, &*{v_4.f_0});
t_7 = k_strata_kernel_json_de_types_SettingType_e91b6e8a_k9fcf7103();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = __nm_cat(t_8, &*{v_4.f_1});
t_10 = k_strata_kernel_json_de_types_SettingType_e91b6e8a_k2255b4da();
t_11 = __nm_cat(t_9, &*{t_10});
r_12 = Tstrata_types_Result_5bc38684 { v: Arc::new(__nm_Tstrata_types_Result_5bc38684::C1(t_11)) };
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
r_14 = Tstrata_types_Result_5bc38684 { v: Arc::new(__nm_Tstrata_types_Result_5bc38684::C1(v_13)) };
}
_ => {
__nm_trap();
}
}
}
return r_14;
}

fn k_strata_kernel_json_de_types_SettingType_e91b6e8a_k1f13b17d__nm_init() -> Arc<String> {
return Arc::new(String::from("a value of type "));
}

pub fn k_strata_kernel_json_de_types_SettingType_e91b6e8a_k1f13b17d() -> Arc<String> { __nm_konst(13392465667886110056u64, "k_strata_kernel_json_de_types_SettingType_e91b6e8a_k1f13b17d", k_strata_kernel_json_de_types_SettingType_e91b6e8a_k1f13b17d__nm_init) }

fn k_strata_kernel_json_de_types_SettingType_e91b6e8a_k2255b4da__nm_init() -> Arc<String> {
return Arc::new(String::from(" constraint"));
}

pub fn k_strata_kernel_json_de_types_SettingType_e91b6e8a_k2255b4da() -> Arc<String> { __nm_konst(2363829102357303938u64, "k_strata_kernel_json_de_types_SettingType_e91b6e8a_k2255b4da", k_strata_kernel_json_de_types_SettingType_e91b6e8a_k2255b4da__nm_init) }

fn k_strata_kernel_json_de_types_SettingType_e91b6e8a_k9fcf7103__nm_init() -> Arc<String> {
return Arc::new(String::from(" breaks its "));
}

pub fn k_strata_kernel_json_de_types_SettingType_e91b6e8a_k9fcf7103() -> Arc<String> { __nm_konst(558575985891365473u64, "k_strata_kernel_json_de_types_SettingType_e91b6e8a_k9fcf7103", k_strata_kernel_json_de_types_SettingType_e91b6e8a_k9fcf7103__nm_init) }

pub fn k_strata_kernel_json_de_types_TenantOperat_3276e857(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_d99fd6a3 {
let mut r_145: Tstrata_types_Result_d99fd6a3;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_5: Arc<String>;
v_5 = __f0.clone();
r_145 = k_strata_kernel_json_de_types_TenantOperat_3276e857_o0(v_5);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_22: Tstd_Map_3e2222ea;
v_22 = __f0.clone();
r_145 = k_strata_kernel_json_de_types_TenantOperat_3276e857_o1(v_22);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_TenantOperat_3276e857_k602fa0a3();
r_145 = k_strata_kernel_json_de_invalid_f471538f_u(a0, t_0);
}
}
}
return r_145;
}

fn k_strata_kernel_json_de_types_TenantOperat_3276e857_k0498f2cb__nm_init() -> Tstrata_types_Result_d99fd6a3 {
let mut t_0: Tstrata_types_TenantOperationPostingOwner;
t_0 = Tstrata_types_TenantOperationPostingOwner { v: Arc::new(__nm_Tstrata_types_TenantOperationPostingOwner::C0) };
return Tstrata_types_Result_d99fd6a3 { v: Arc::new(__nm_Tstrata_types_Result_d99fd6a3::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_3276e857_k0498f2cb() -> Tstrata_types_Result_d99fd6a3 { __nm_konst(10871063206122031699u64, "k_strata_kernel_json_de_types_TenantOperat_3276e857_k0498f2cb", k_strata_kernel_json_de_types_TenantOperat_3276e857_k0498f2cb__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_3276e857_k11ba2457__nm_init() -> Tstd_Option_3f3ebfd3 {
return Tstd_Option_3f3ebfd3 { v: Arc::new(__nm_Tstd_Option_3f3ebfd3::C0) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_3276e857_k11ba2457() -> Tstd_Option_3f3ebfd3 { __nm_konst(17305356116024046046u64, "k_strata_kernel_json_de_types_TenantOperat_3276e857_k11ba2457", k_strata_kernel_json_de_types_TenantOperat_3276e857_k11ba2457__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_3276e857_k18b16b75__nm_init() -> Arc<String> {
return Arc::new(String::from("Principal"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_3276e857_k18b16b75() -> Arc<String> { __nm_konst(4004160576156408030u64, "k_strata_kernel_json_de_types_TenantOperat_3276e857_k18b16b75", k_strata_kernel_json_de_types_TenantOperat_3276e857_k18b16b75__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_3276e857_k48a002e9__nm_init() -> Arc<String> {
return Arc::new(String::from("unit"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_3276e857_k48a002e9() -> Arc<String> { __nm_konst(7942893899222644779u64, "k_strata_kernel_json_de_types_TenantOperat_3276e857_k48a002e9", k_strata_kernel_json_de_types_TenantOperat_3276e857_k48a002e9__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_3276e857_k520c1b3b__nm_init() -> Arc<String> {
return Arc::new(String::from("Invoker"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_3276e857_k520c1b3b() -> Arc<String> { __nm_konst(6257331345441563838u64, "k_strata_kernel_json_de_types_TenantOperat_3276e857_k520c1b3b", k_strata_kernel_json_de_types_TenantOperat_3276e857_k520c1b3b__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_3276e857_k590bf42d__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_3276e857_k590bf42d() -> Tstd_Option_28373926 { __nm_konst(190003203651076075u64, "k_strata_kernel_json_de_types_TenantOperat_3276e857_k590bf42d", k_strata_kernel_json_de_types_TenantOperat_3276e857_k590bf42d__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_3276e857_k602fa0a3__nm_init() -> Arc<String> {
return Arc::new(String::from("string or map"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_3276e857_k602fa0a3() -> Arc<String> { __nm_konst(6626055711727321622u64, "k_strata_kernel_json_de_types_TenantOperat_3276e857_k602fa0a3", k_strata_kernel_json_de_types_TenantOperat_3276e857_k602fa0a3__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_3276e857_k626c06e9__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown variant `"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_3276e857_k626c06e9() -> Arc<String> { __nm_konst(1288477358552083485u64, "k_strata_kernel_json_de_types_TenantOperat_3276e857_k626c06e9", k_strata_kernel_json_de_types_TenantOperat_3276e857_k626c06e9__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_3276e857_k7dcbadee__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_TenantOperat_3276e857_k7dcbadee() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(12432503773076410591u64, "k_strata_kernel_json_de_types_TenantOperat_3276e857_k7dcbadee", k_strata_kernel_json_de_types_TenantOperat_3276e857_k7dcbadee__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_3276e857_k86da3d6c__nm_init() -> Tstrata_types_Result_51e0da99 {
return Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(Arc::new(String::from("missing field `principal`")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_3276e857_k86da3d6c() -> Tstrata_types_Result_51e0da99 { __nm_konst(4596030215220729356u64, "k_strata_kernel_json_de_types_TenantOperat_3276e857_k86da3d6c", k_strata_kernel_json_de_types_TenantOperat_3276e857_k86da3d6c__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_3276e857_k8d8640a2__nm_init() -> Arc<String> {
return Arc::new(String::from("`, expected one of `Invoker`, `Pool`, `Principal`"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_3276e857_k8d8640a2() -> Arc<String> { __nm_konst(14897305640230696726u64, "k_strata_kernel_json_de_types_TenantOperat_3276e857_k8d8640a2", k_strata_kernel_json_de_types_TenantOperat_3276e857_k8d8640a2__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_3276e857_k8ec291c6__nm_init() -> Arc<String> {
return Arc::new(String::from("principal"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_3276e857_k8ec291c6() -> Arc<String> { __nm_konst(16454859635381934615u64, "k_strata_kernel_json_de_types_TenantOperat_3276e857_k8ec291c6", k_strata_kernel_json_de_types_TenantOperat_3276e857_k8ec291c6__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_3276e857_k909b7874__nm_init() -> Arc<String> {
return Arc::new(String::from("Pool"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_3276e857_k909b7874() -> Arc<String> { __nm_konst(4365764626889233532u64, "k_strata_kernel_json_de_types_TenantOperat_3276e857_k909b7874", k_strata_kernel_json_de_types_TenantOperat_3276e857_k909b7874__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_3276e857_k9c3ceaf7__nm_init() -> Arc<String> {
return Arc::new(String::from("pool"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_3276e857_k9c3ceaf7() -> Arc<String> { __nm_konst(4592915065011258158u64, "k_strata_kernel_json_de_types_TenantOperat_3276e857_k9c3ceaf7", k_strata_kernel_json_de_types_TenantOperat_3276e857_k9c3ceaf7__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_3276e857_kb7173dfc__nm_init() -> Tstrata_types_Result_d99fd6a3 {
return Tstrata_types_Result_d99fd6a3 { v: Arc::new(__nm_Tstrata_types_Result_d99fd6a3::C1(Arc::new(String::from("invalid value: map, expected map with a single key")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_3276e857_kb7173dfc() -> Tstrata_types_Result_d99fd6a3 { __nm_konst(6578605602622760209u64, "k_strata_kernel_json_de_types_TenantOperat_3276e857_kb7173dfc", k_strata_kernel_json_de_types_TenantOperat_3276e857_kb7173dfc__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_3276e857_kbd1527f5__nm_init() -> Arc<String> {
return Arc::new(String::from("struct variant"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_3276e857_kbd1527f5() -> Arc<String> { __nm_konst(1211413660259788882u64, "k_strata_kernel_json_de_types_TenantOperat_3276e857_kbd1527f5", k_strata_kernel_json_de_types_TenantOperat_3276e857_kbd1527f5__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_3276e857_kbeed405c__nm_init() -> Tstrata_types_Result_d99fd6a3 {
return Tstrata_types_Result_d99fd6a3 { v: Arc::new(__nm_Tstrata_types_Result_d99fd6a3::C1(Arc::new(String::from("invalid type: unit variant, expected struct variant")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_3276e857_kbeed405c() -> Tstrata_types_Result_d99fd6a3 { __nm_konst(2439749599403727978u64, "k_strata_kernel_json_de_types_TenantOperat_3276e857_kbeed405c", k_strata_kernel_json_de_types_TenantOperat_3276e857_kbeed405c__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_3276e857_kc1383a20__nm_init() -> Tstrata_types_Result_b38893e9 {
return Tstrata_types_Result_b38893e9 { v: Arc::new(__nm_Tstrata_types_Result_b38893e9::C1(Arc::new(String::from("missing field `pool`")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_3276e857_kc1383a20() -> Tstrata_types_Result_b38893e9 { __nm_konst(15970249240189489492u64, "k_strata_kernel_json_de_types_TenantOperat_3276e857_kc1383a20", k_strata_kernel_json_de_types_TenantOperat_3276e857_kc1383a20__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_3276e857_kd22c8754__nm_init() -> Tstd_Option_59bed068 {
return Tstd_Option_59bed068 { v: Arc::new(__nm_Tstd_Option_59bed068::C0) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_3276e857_kd22c8754() -> Tstd_Option_59bed068 { __nm_konst(9548556525335623981u64, "k_strata_kernel_json_de_types_TenantOperat_3276e857_kd22c8754", k_strata_kernel_json_de_types_TenantOperat_3276e857_kd22c8754__nm_init) }

pub fn k_strata_kernel_json_de_types_TenantOperat_3276e857_o0(mut v_5: Arc<String>) -> Tstrata_types_Result_d99fd6a3 {
let mut x_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: u8;
let mut r_19: Tstrata_types_Result_d99fd6a3;
let mut r_145: Tstrata_types_Result_d99fd6a3;
x_6 = v_5;
t_7 = k_strata_kernel_json_de_types_TenantOperat_3276e857_k520c1b3b();
t_8 = __nm_seq(&*{x_6.clone()}, &*{t_7});
if (t_8) != 0 {
r_19 = k_strata_kernel_json_de_types_TenantOperat_3276e857_k0498f2cb();
} else {
let mut t_9: Arc<String>;
let mut t_10: u8;
let mut r_18: Tstrata_types_Result_d99fd6a3;
t_9 = k_strata_kernel_json_de_types_TenantOperat_3276e857_k909b7874();
t_10 = __nm_seq(&*{x_6.clone()}, &*{t_9});
if (t_10) != 0 {
r_18 = k_strata_kernel_json_de_types_TenantOperat_3276e857_kbeed405c();
} else {
let mut t_11: Arc<String>;
let mut t_12: u8;
let mut r_17: Tstrata_types_Result_d99fd6a3;
t_11 = k_strata_kernel_json_de_types_TenantOperat_3276e857_k18b16b75();
t_12 = __nm_seq(&*{x_6.clone()}, &*{t_11});
if (t_12) != 0 {
r_17 = k_strata_kernel_json_de_types_TenantOperat_3276e857_kbeed405c();
} else {
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
t_13 = k_strata_kernel_json_de_types_TenantOperat_3276e857_k626c06e9();
t_14 = __nm_cat(t_13, &*{x_6});
t_15 = k_strata_kernel_json_de_types_TenantOperat_3276e857_k8d8640a2();
t_16 = __nm_cat(t_14, &*{t_15});
r_17 = Tstrata_types_Result_d99fd6a3 { v: Arc::new(__nm_Tstrata_types_Result_d99fd6a3::C1(t_16)) };
}
r_18 = r_17;
}
r_19 = r_18;
}
r_145 = r_19;
return r_145;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_3276e857_o1(mut v_22: Tstd_Map_3e2222ea) -> Tstrata_types_Result_d99fd6a3 {
let mut t_23: Big;
let mut t_24: Big;
let mut t_25: u8;
let mut r_144: Tstrata_types_Result_d99fd6a3;
let mut r_145: Tstrata_types_Result_d99fd6a3;
t_23 = k_std_map_size_a9803e75(v_22.clone());
t_24 = Big::S(1i64);
t_25 = __nm_beq(t_23, t_24);
if (t_25) != 0 {
r_144 = k_strata_kernel_json_de_types_TenantOperat_3276e857_o2(v_22);
} else {
r_144 = k_strata_kernel_json_de_types_TenantOperat_3276e857_kb7173dfc();
}
r_145 = r_144;
return r_145;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_3276e857_o2(mut v_22: Tstd_Map_3e2222ea) -> Tstrata_types_Result_d99fd6a3 {
let mut t_26: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_27: Big;
let mut t_28: Big;
let mut t_29: Tstd_Tuple2_10f8778a;
let mut t_30: Arc<String>;
let mut t_31: u8;
let mut r_143: Tstrata_types_Result_d99fd6a3;
let mut r_144: Tstrata_types_Result_d99fd6a3;
t_26 = k_std_map_entries_cdcfb600(v_22);
t_27 = Big::S(0i64);
t_28 = __nm_bofu((((t_26.len() as u64)) as u128));
if (((__nm_blt(t_27.clone(), Big::S(0i64))) | (__nm_ble(t_28, t_27.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.TenantOperationPostingOwner", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_29 = {t_26}[__nm_ix(((__nm_btos(t_27)) as u64))].clone();
t_30 = k_strata_kernel_json_de_types_TenantOperat_3276e857_k520c1b3b();
t_31 = __nm_seq(&*{t_29.f_0.clone()}, &*{t_30});
if (t_31) != 0 {
let mut r_42: Tstrata_types_Result_d99fd6a3;
{ let __nm_s = t_29.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_42 = k_strata_kernel_json_de_types_TenantOperat_3276e857_k0498f2cb();
}
_ => {
let mut t_33: Arc<String>;
t_33 = k_strata_kernel_json_de_types_TenantOperat_3276e857_k48a002e9();
r_42 = k_strata_kernel_json_de_invalid_f471538f_u(t_29.f_1, t_33);
}
}
}
r_143 = r_42;
} else {
r_143 = k_strata_kernel_json_de_types_TenantOperat_3276e857_o3(t_29);
}
r_144 = r_143;
return r_144;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_3276e857_o3(mut t_29: Tstd_Tuple2_10f8778a) -> Tstrata_types_Result_d99fd6a3 {
let mut t_43: Arc<String>;
let mut t_44: u8;
let mut r_142: Tstrata_types_Result_d99fd6a3;
let mut r_143: Tstrata_types_Result_d99fd6a3;
t_43 = k_strata_kernel_json_de_types_TenantOperat_3276e857_k909b7874();
t_44 = __nm_seq(&*{t_29.f_0.clone()}, &*{t_43});
if (t_44) != 0 {
r_142 = k_strata_kernel_json_de_types_TenantOperat_3276e857_o4(t_29);
} else {
r_142 = k_strata_kernel_json_de_types_TenantOperat_3276e857_o5(t_29);
}
r_143 = r_142;
return r_143;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_3276e857_o4(mut t_29: Tstd_Tuple2_10f8778a) -> Tstrata_types_Result_d99fd6a3 {
let mut r_89: Tstrata_types_Result_d99fd6a3;
let mut r_142: Tstrata_types_Result_d99fd6a3;
{ let __nm_s = t_29.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_54: Tstd_Map_3e2222ea;
let mut t_55: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_56: Arc<String>;
let mut t_57: Tstd_Option_3ee93bd4;
let mut r_60: Tstd_Option_59bed068;
let mut x_61: Tstd_Option_59bed068;
let mut x_62: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_69: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_70: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_71: Tstd_Option_28373926;
let mut t_72: Tstd_Option_28373926;
let mut t_74: u64;
let mut t_75: u64;
let mut r_88: Tstrata_types_Result_d99fd6a3;
v_54 = __f0.clone();
t_55 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_56 = k_strata_kernel_json_de_types_TenantOperat_3276e857_k9c3ceaf7();
t_57 = k_std_map_get_a108ffd7_u(t_55, v_54, t_56);
{ let __nm_s = t_57;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_60 = k_strata_kernel_json_de_types_TenantOperat_3276e857_kd22c8754();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_58: Tstrata_types_Json;
let mut t_59: Tstrata_types_Result_b38893e9;
v_58 = __f0;
t_59 = k_strata_kernel_json_de_types_LedgerPoolNa_975c41be(v_58);
r_60 = Tstd_Option_59bed068 { v: Arc::new(__nm_Tstd_Option_59bed068::C1(t_59)) };
}
_ => {
__nm_trap();
}
}
}
x_61 = r_60;
x_62 = k_strata_kernel_json_de_types_TenantOperat_3276e857_k7dcbadee();
{ let __nm_s = x_61.clone();
match &*__nm_s.v {
__nm_Tstd_Option_59bed068::C0 => {
r_69 = x_62;
}
__nm_Tstd_Option_59bed068::C1(__f0) => {
let mut v_63: Tstrata_types_Result_b38893e9;
let mut r_68: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_63 = __f0.clone();
{ let __nm_s = v_63;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b38893e9::C0(__f0) => {
r_68 = x_62;
}
__nm_Tstrata_types_Result_b38893e9::C1(__f0) => {
let mut v_65: Arc<String>;
let mut t_66: Arc<String>;
let mut t_67: Tstd_Tuple2_c93ae201;
v_65 = __f0;
t_66 = k_strata_kernel_json_de_types_TenantOperat_3276e857_k9c3ceaf7();
t_67 = Tstd_Tuple2_c93ae201 { f_0: t_66, f_1: v_65 };
r_68 = { let mut __t = x_62; let __v = t_67; __nm_push("strata.kernel.json.de.types.TenantOperationPostingOwner", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_69 = r_68;
}
_ => {
__nm_trap();
}
}
}
x_70 = r_69;
t_71 = k_strata_kernel_json_de_types_TenantOperat_3276e857_k590bf42d();
t_72 = t_71;
t_74 = 0u64;
t_75 = (x_70.len() as u64);
'l_L_76: loop {
__nm_tick("strata.kernel.json.de.types.TenantOperationPostingOwner");
let mut t_73: Tstd_Tuple2_c93ae201;
let mut r_80: Tstd_Option_28373926;
if ((((t_74) >= (t_75)) as u8)) != 0 {
break 'l_L_76;
} else {
}
t_73 = x_70[__nm_ix(t_74)].clone();
{ let __nm_s = t_72.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_80 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_73)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_77: Tstd_Tuple2_c93ae201;
let mut t_78: u8;
let mut r_79: Tstd_Option_28373926;
v_77 = __f0.clone();
t_78 = __nm_slt(&*{t_73.f_0.clone()}, &*{v_77.f_0});
if (t_78) != 0 {
r_79 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_73)) };
} else {
r_79 = t_72;
}
r_80 = r_79;
}
_ => {
__nm_trap();
}
}
}
t_72 = r_80;
t_74 = (t_74).wrapping_add(1u64);
}
{ let __nm_s = t_72;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_82: Tstrata_types_Result_b38893e9;
let mut r_86: Tstrata_types_Result_d99fd6a3;
{ let __nm_s = x_61;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_59bed068::C0 => {
r_82 = k_strata_kernel_json_de_types_TenantOperat_3276e857_kc1383a20();
}
__nm_Tstd_Option_59bed068::C1(__f0) => {
let mut v_81: Tstrata_types_Result_b38893e9;
v_81 = __f0;
r_82 = v_81;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_82;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b38893e9::C0(__f0) => {
let mut v_83: Tstrata_types_LedgerPoolName;
let mut t_84: Tstrata_types_TenantOperationPostingOwner;
v_83 = __f0;
t_84 = Tstrata_types_TenantOperationPostingOwner { v: Arc::new(__nm_Tstrata_types_TenantOperationPostingOwner::C1(v_83)) };
r_86 = Tstrata_types_Result_d99fd6a3 { v: Arc::new(__nm_Tstrata_types_Result_d99fd6a3::C0(t_84)) };
}
__nm_Tstrata_types_Result_b38893e9::C1(__f0) => {
let mut v_85: Arc<String>;
v_85 = __f0;
r_86 = Tstrata_types_Result_d99fd6a3 { v: Arc::new(__nm_Tstrata_types_Result_d99fd6a3::C1(v_85)) };
}
_ => {
__nm_trap();
}
}
}
r_88 = r_86;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_87: Tstd_Tuple2_c93ae201;
v_87 = __f0;
r_88 = Tstrata_types_Result_d99fd6a3 { v: Arc::new(__nm_Tstrata_types_Result_d99fd6a3::C1(v_87.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_89 = r_88;
}
_ => {
let mut t_45: Arc<String>;
t_45 = k_strata_kernel_json_de_types_TenantOperat_3276e857_kbd1527f5();
r_89 = k_strata_kernel_json_de_invalid_f471538f_u(t_29.f_1, t_45);
}
}
}
r_142 = r_89;
return r_142;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_3276e857_o5(mut t_29: Tstd_Tuple2_10f8778a) -> Tstrata_types_Result_d99fd6a3 {
let mut t_90: Arc<String>;
let mut t_91: u8;
let mut r_141: Tstrata_types_Result_d99fd6a3;
let mut r_142: Tstrata_types_Result_d99fd6a3;
t_90 = k_strata_kernel_json_de_types_TenantOperat_3276e857_k18b16b75();
t_91 = __nm_seq(&*{t_29.f_0.clone()}, &*{t_90});
if (t_91) != 0 {
let mut r_136: Tstrata_types_Result_d99fd6a3;
{ let __nm_s = t_29.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_101: Tstd_Map_3e2222ea;
let mut t_102: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_103: Arc<String>;
let mut t_104: Tstd_Option_3ee93bd4;
let mut r_107: Tstd_Option_3f3ebfd3;
let mut x_108: Tstd_Option_3f3ebfd3;
let mut x_109: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_116: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_117: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_118: Tstd_Option_28373926;
let mut t_119: Tstd_Option_28373926;
let mut t_121: u64;
let mut t_122: u64;
let mut r_135: Tstrata_types_Result_d99fd6a3;
v_101 = __f0.clone();
t_102 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_103 = k_strata_kernel_json_de_types_TenantOperat_3276e857_k8ec291c6();
t_104 = k_std_map_get_a108ffd7_u(t_102, v_101, t_103);
{ let __nm_s = t_104;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_107 = k_strata_kernel_json_de_types_TenantOperat_3276e857_k11ba2457();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_105: Tstrata_types_Json;
let mut t_106: Tstrata_types_Result_51e0da99;
v_105 = __f0;
t_106 = k_strata_kernel_json_de_types_Expr_5fe5a722(v_105);
r_107 = Tstd_Option_3f3ebfd3 { v: Arc::new(__nm_Tstd_Option_3f3ebfd3::C1(t_106)) };
}
_ => {
__nm_trap();
}
}
}
x_108 = r_107;
x_109 = k_strata_kernel_json_de_types_TenantOperat_3276e857_k7dcbadee();
{ let __nm_s = x_108.clone();
match &*__nm_s.v {
__nm_Tstd_Option_3f3ebfd3::C0 => {
r_116 = x_109;
}
__nm_Tstd_Option_3f3ebfd3::C1(__f0) => {
let mut v_110: Tstrata_types_Result_51e0da99;
let mut r_115: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_110 = __f0.clone();
{ let __nm_s = v_110;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
r_115 = x_109;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_112: Arc<String>;
let mut t_113: Arc<String>;
let mut t_114: Tstd_Tuple2_c93ae201;
v_112 = __f0;
t_113 = k_strata_kernel_json_de_types_TenantOperat_3276e857_k8ec291c6();
t_114 = Tstd_Tuple2_c93ae201 { f_0: t_113, f_1: v_112 };
r_115 = { let mut __t = x_109; let __v = t_114; __nm_push("strata.kernel.json.de.types.TenantOperationPostingOwner", &mut __t, __v); __t };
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
t_118 = k_strata_kernel_json_de_types_TenantOperat_3276e857_k590bf42d();
t_119 = t_118;
t_121 = 0u64;
t_122 = (x_117.len() as u64);
'l_L_123: loop {
__nm_tick("strata.kernel.json.de.types.TenantOperationPostingOwner");
let mut t_120: Tstd_Tuple2_c93ae201;
let mut r_127: Tstd_Option_28373926;
if ((((t_121) >= (t_122)) as u8)) != 0 {
break 'l_L_123;
} else {
}
t_120 = x_117[__nm_ix(t_121)].clone();
{ let __nm_s = t_119.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_127 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_120)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_124: Tstd_Tuple2_c93ae201;
let mut t_125: u8;
let mut r_126: Tstd_Option_28373926;
v_124 = __f0.clone();
t_125 = __nm_slt(&*{t_120.f_0.clone()}, &*{v_124.f_0});
if (t_125) != 0 {
r_126 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_120)) };
} else {
r_126 = t_119;
}
r_127 = r_126;
}
_ => {
__nm_trap();
}
}
}
t_119 = r_127;
t_121 = (t_121).wrapping_add(1u64);
}
{ let __nm_s = t_119;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_129: Tstrata_types_Result_51e0da99;
let mut r_133: Tstrata_types_Result_d99fd6a3;
{ let __nm_s = x_108;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3f3ebfd3::C0 => {
r_129 = k_strata_kernel_json_de_types_TenantOperat_3276e857_k86da3d6c();
}
__nm_Tstd_Option_3f3ebfd3::C1(__f0) => {
let mut v_128: Tstrata_types_Result_51e0da99;
v_128 = __f0;
r_129 = v_128;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_129;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_130: Tstrata_types_Expr;
let mut t_131: Tstrata_types_TenantOperationPostingOwner;
v_130 = __f0;
t_131 = Tstrata_types_TenantOperationPostingOwner { v: Arc::new(__nm_Tstrata_types_TenantOperationPostingOwner::C2(v_130)) };
r_133 = Tstrata_types_Result_d99fd6a3 { v: Arc::new(__nm_Tstrata_types_Result_d99fd6a3::C0(t_131)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_132: Arc<String>;
v_132 = __f0;
r_133 = Tstrata_types_Result_d99fd6a3 { v: Arc::new(__nm_Tstrata_types_Result_d99fd6a3::C1(v_132)) };
}
_ => {
__nm_trap();
}
}
}
r_135 = r_133;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_134: Tstd_Tuple2_c93ae201;
v_134 = __f0;
r_135 = Tstrata_types_Result_d99fd6a3 { v: Arc::new(__nm_Tstrata_types_Result_d99fd6a3::C1(v_134.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_136 = r_135;
}
_ => {
let mut t_92: Arc<String>;
t_92 = k_strata_kernel_json_de_types_TenantOperat_3276e857_kbd1527f5();
r_136 = k_strata_kernel_json_de_invalid_f471538f_u(t_29.f_1, t_92);
}
}
}
r_141 = r_136;
} else {
let mut t_137: Arc<String>;
let mut t_138: Arc<String>;
let mut t_139: Arc<String>;
let mut t_140: Arc<String>;
t_137 = k_strata_kernel_json_de_types_TenantOperat_3276e857_k626c06e9();
t_138 = __nm_cat(t_137, &*{t_29.f_0});
t_139 = k_strata_kernel_json_de_types_TenantOperat_3276e857_k8d8640a2();
t_140 = __nm_cat(t_138, &*{t_139});
r_141 = Tstrata_types_Result_d99fd6a3 { v: Arc::new(__nm_Tstrata_types_Result_d99fd6a3::C1(t_140)) };
}
r_142 = r_141;
return r_142;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_da31d824 {
let mut r_1170: Tstrata_types_Result_da31d824;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_5: Arc<String>;
v_5 = __f0.clone();
r_1170 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o0(v_5);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_43: Tstd_Map_3e2222ea;
v_43 = __f0.clone();
r_1170 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o1(v_43);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_kd665f1bb();
r_1170 = k_strata_kernel_json_de_invalid_04f8b46e_u(a0, t_0);
}
}
}
return r_1170;
}

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k024e237b__nm_init() -> Arc<String> {
return Arc::new(String::from("fields"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k024e237b() -> Arc<String> { __nm_konst(14220781130596837256u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_k024e237b", k_strata_kernel_json_de_types_TenantOperat_40999d2d_k024e237b__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k02cdbe52__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `error`")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k02cdbe52() -> Tstrata_types_Result_bf59562b { __nm_konst(2176047816994060812u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_k02cdbe52", k_strata_kernel_json_de_types_TenantOperat_40999d2d_k02cdbe52__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k0534c8cd__nm_init() -> Tstd_Option_a83db5d0 {
return Tstd_Option_a83db5d0 { v: Arc::new(__nm_Tstd_Option_a83db5d0::C0) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k0534c8cd() -> Tstd_Option_a83db5d0 { __nm_konst(15513562790945258777u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_k0534c8cd", k_strata_kernel_json_de_types_TenantOperat_40999d2d_k0534c8cd__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k093ee54e__nm_init() -> Arc<String> {
return Arc::new(String::from("level"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k093ee54e() -> Arc<String> { __nm_konst(14672955511655534968u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_k093ee54e", k_strata_kernel_json_de_types_TenantOperat_40999d2d_k093ee54e__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k14787c5e__nm_init() -> Tstd_Option_d2feeeb0 {
return Tstd_Option_d2feeeb0 { v: Arc::new(__nm_Tstd_Option_d2feeeb0::C0) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k14787c5e() -> Tstd_Option_d2feeeb0 { __nm_konst(2434705381392040024u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_k14787c5e", k_strata_kernel_json_de_types_TenantOperat_40999d2d_k14787c5e__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k2a3ce5dd__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `id`")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k2a3ce5dd() -> Tstrata_types_Result_bf59562b { __nm_konst(551968243023363667u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_k2a3ce5dd", k_strata_kernel_json_de_types_TenantOperat_40999d2d_k2a3ce5dd__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k2d9870b2__nm_init() -> Tstd_Option_49587395 {
return Tstd_Option_49587395 { v: Arc::new(__nm_Tstd_Option_49587395::C0) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k2d9870b2() -> Tstd_Option_49587395 { __nm_konst(3959794385948863052u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_k2d9870b2", k_strata_kernel_json_de_types_TenantOperat_40999d2d_k2d9870b2__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k308190ff__nm_init() -> Arc<String> {
return Arc::new(String::from("FindRecord"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k308190ff() -> Arc<String> { __nm_konst(13366386776098818203u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_k308190ff", k_strata_kernel_json_de_types_TenantOperat_40999d2d_k308190ff__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k32566589__nm_init() -> Arc<String> {
return Arc::new(String::from("object"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k32566589() -> Arc<String> { __nm_konst(18153520245913117105u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_k32566589", k_strata_kernel_json_de_types_TenantOperat_40999d2d_k32566589__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k328166f7__nm_init() -> Tstd_Option_3f3ebfd3 {
return Tstd_Option_3f3ebfd3 { v: Arc::new(__nm_Tstd_Option_3f3ebfd3::C0) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k328166f7() -> Tstd_Option_3f3ebfd3 { __nm_konst(11049767780349104724u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_k328166f7", k_strata_kernel_json_de_types_TenantOperat_40999d2d_k328166f7__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k36a27136__nm_init() -> Tstd_Option_298bcc63 {
return Tstd_Option_298bcc63 { v: Arc::new(__nm_Tstd_Option_298bcc63::C0) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k36a27136() -> Tstd_Option_298bcc63 { __nm_konst(6194764733490463343u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_k36a27136", k_strata_kernel_json_de_types_TenantOperat_40999d2d_k36a27136__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k3c3447f1__nm_init() -> Arc<String> {
return Arc::new(String::from("matched"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k3c3447f1() -> Arc<String> { __nm_konst(5940999819011352551u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_k3c3447f1", k_strata_kernel_json_de_types_TenantOperat_40999d2d_k3c3447f1__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k3ea7da0e__nm_init() -> Arc<String> {
return Arc::new(String::from("reason"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k3ea7da0e() -> Arc<String> { __nm_konst(11545077248401096486u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_k3ea7da0e", k_strata_kernel_json_de_types_TenantOperat_40999d2d_k3ea7da0e__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k3f4d1bbb__nm_init() -> Tstrata_types_Result_51e0da99 {
return Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(Arc::new(String::from("missing field `amount`")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k3f4d1bbb() -> Tstrata_types_Result_51e0da99 { __nm_konst(15664700271990512315u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_k3f4d1bbb", k_strata_kernel_json_de_types_TenantOperat_40999d2d_k3f4d1bbb__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k3f5a22b8__nm_init() -> Arc<String> {
return Arc::new(String::from("PostLedger"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k3f5a22b8() -> Arc<String> { __nm_konst(3496375577587346161u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_k3f5a22b8", k_strata_kernel_json_de_types_TenantOperat_40999d2d_k3f5a22b8__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k46137c1f__nm_init() -> Arc<String> {
return Arc::new(String::from("PostLedgerTransaction"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k46137c1f() -> Arc<String> { __nm_konst(14349839129617988268u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_k46137c1f", k_strata_kernel_json_de_types_TenantOperat_40999d2d_k46137c1f__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k474ddbb9__nm_init() -> Tstrata_types_Result_da31d824 {
return Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(Arc::new(String::from("invalid type: unit variant, expected struct variant")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k474ddbb9() -> Tstrata_types_Result_da31d824 { __nm_konst(13043547343741592393u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_k474ddbb9", k_strata_kernel_json_de_types_TenantOperat_40999d2d_k474ddbb9__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k4a4355c5__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k4a4355c5() -> Tstd_Option_28373926 { __nm_konst(15477470574904743914u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_k4a4355c5", k_strata_kernel_json_de_types_TenantOperat_40999d2d_k4a4355c5__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k4cc6dc4d__nm_init() -> Tstd_Option_f2e77094 {
return Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C0) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k4cc6dc4d() -> Tstd_Option_f2e77094 { __nm_konst(17484994578909469850u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_k4cc6dc4d", k_strata_kernel_json_de_types_TenantOperat_40999d2d_k4cc6dc4d__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k4d17b012__nm_init() -> Arc<String> {
return Arc::new(String::from("CreateRecord"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k4d17b012() -> Arc<String> { __nm_konst(7080420205467243778u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_k4d17b012", k_strata_kernel_json_de_types_TenantOperat_40999d2d_k4d17b012__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k4edb9b1e__nm_init() -> Tstrata_types_Result_d99fd6a3 {
return Tstrata_types_Result_d99fd6a3 { v: Arc::new(__nm_Tstrata_types_Result_d99fd6a3::C1(Arc::new(String::from("missing field `owner`")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k4edb9b1e() -> Tstrata_types_Result_d99fd6a3 { __nm_konst(2227361269909712746u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_k4edb9b1e", k_strata_kernel_json_de_types_TenantOperat_40999d2d_k4edb9b1e__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k533153d0__nm_init() -> Tstrata_types_Result_66e67c25 {
return Tstrata_types_Result_66e67c25 { v: Arc::new(__nm_Tstrata_types_Result_66e67c25::C1(Arc::new(String::from("missing field `setting`")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k533153d0() -> Tstrata_types_Result_66e67c25 { __nm_konst(4224322081966341935u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_k533153d0", k_strata_kernel_json_de_types_TenantOperat_40999d2d_k533153d0__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k53f0a7f1__nm_init() -> Tstrata_types_Result_b458f903 {
return Tstrata_types_Result_b458f903 { v: Arc::new(__nm_Tstrata_types_Result_b458f903::C1(Arc::new(String::from("missing field `object`")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k53f0a7f1() -> Tstrata_types_Result_b458f903 { __nm_konst(16329539250045829345u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_k53f0a7f1", k_strata_kernel_json_de_types_TenantOperat_40999d2d_k53f0a7f1__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k5d3926b2__nm_init() -> Tstrata_types_Result_da31d824 {
return Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(Arc::new(String::from("invalid value: map, expected map with a single key")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k5d3926b2() -> Tstrata_types_Result_da31d824 { __nm_konst(15388048049973688256u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_k5d3926b2", k_strata_kernel_json_de_types_TenantOperat_40999d2d_k5d3926b2__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k6931b8e4__nm_init() -> Tstrata_types_Result_51e0da99 {
return Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(Arc::new(String::from("missing field `record`")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k6931b8e4() -> Tstrata_types_Result_51e0da99 { __nm_konst(8726495854442420652u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_k6931b8e4", k_strata_kernel_json_de_types_TenantOperat_40999d2d_k6931b8e4__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k6b7d0673__nm_init() -> Arc<String> {
return Arc::new(String::from("value"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k6b7d0673() -> Arc<String> { __nm_konst(11662808226116149208u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_k6b7d0673", k_strata_kernel_json_de_types_TenantOperat_40999d2d_k6b7d0673__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k6bebb93c__nm_init() -> Tstrata_types_Result_8a61d177 {
return Tstrata_types_Result_8a61d177 { v: Arc::new(__nm_Tstrata_types_Result_8a61d177::C1(Arc::new(String::from("missing field `legs`")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k6bebb93c() -> Tstrata_types_Result_8a61d177 { __nm_konst(14758459938955480870u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_k6bebb93c", k_strata_kernel_json_de_types_TenantOperat_40999d2d_k6bebb93c__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k6c8f7967__nm_init() -> Tstrata_types_Result_167bf30b {
return Tstrata_types_Result_167bf30b { v: Arc::new(__nm_Tstrata_types_Result_167bf30b::C1(Arc::new(String::from("missing field `matched`")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k6c8f7967() -> Tstrata_types_Result_167bf30b { __nm_konst(8534884376304284146u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_k6c8f7967", k_strata_kernel_json_de_types_TenantOperat_40999d2d_k6c8f7967__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k749c4bdb__nm_init() -> Arc<String> {
return Arc::new(String::from("`, expected one of `CreateRecord`, `UpdateRecord`, `DeleteRecord`, `PostLedger`, `ReverseLedger`, `PostLedgerTransaction`, `ReverseLedgerTransaction`, `FindRecord`, `Branch`, `WriteSetting`"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k749c4bdb() -> Arc<String> { __nm_konst(17629232241602465677u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_k749c4bdb", k_strata_kernel_json_de_types_TenantOperat_40999d2d_k749c4bdb__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k7ae618d1__nm_init() -> Tstrata_types_Result_9f986ba3 {
let mut t_0: Tstd_Option_28e54c83;
t_0 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
return Tstrata_types_Result_9f986ba3 { v: Arc::new(__nm_Tstrata_types_Result_9f986ba3::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k7ae618d1() -> Tstrata_types_Result_9f986ba3 { __nm_konst(8390950125756753565u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_k7ae618d1", k_strata_kernel_json_de_types_TenantOperat_40999d2d_k7ae618d1__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k7bbef3d8__nm_init() -> Tstd_Option_4f463e53 {
return Tstd_Option_4f463e53 { v: Arc::new(__nm_Tstd_Option_4f463e53::C0) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k7bbef3d8() -> Tstd_Option_4f463e53 { __nm_konst(7347361873376239783u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_k7bbef3d8", k_strata_kernel_json_de_types_TenantOperat_40999d2d_k7bbef3d8__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k7d71c81e__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `reason`")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k7d71c81e() -> Tstrata_types_Result_bf59562b { __nm_konst(3852038909252752929u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_k7d71c81e", k_strata_kernel_json_de_types_TenantOperat_40999d2d_k7d71c81e__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8085dbd8__nm_init() -> Tstd_Option_67bee7cd {
return Tstd_Option_67bee7cd { v: Arc::new(__nm_Tstd_Option_67bee7cd::C0) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8085dbd8() -> Tstd_Option_67bee7cd { __nm_konst(16559706972395876383u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8085dbd8", k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8085dbd8__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k828c941f__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `posting`")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k828c941f() -> Tstrata_types_Result_bf59562b { __nm_konst(4708991786768004190u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_k828c941f", k_strata_kernel_json_de_types_TenantOperat_40999d2d_k828c941f__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k85c4fc81__nm_init() -> Arc<String> {
return Arc::new(String::from("DeleteRecord"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k85c4fc81() -> Arc<String> { __nm_konst(6251250122018682017u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_k85c4fc81", k_strata_kernel_json_de_types_TenantOperat_40999d2d_k85c4fc81__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k86510a42__nm_init() -> Tstrata_types_Result_51e0da99 {
return Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(Arc::new(String::from("missing field `reference`")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k86510a42() -> Tstrata_types_Result_51e0da99 { __nm_konst(12793389689483724385u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_k86510a42", k_strata_kernel_json_de_types_TenantOperat_40999d2d_k86510a42__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k86e1a9d7__nm_init() -> Arc<String> {
return Arc::new(String::from("legs"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k86e1a9d7() -> Arc<String> { __nm_konst(9866269304863002579u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_k86e1a9d7", k_strata_kernel_json_de_types_TenantOperat_40999d2d_k86e1a9d7__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8712950c__nm_init() -> Arc<String> {
return Arc::new(String::from("setting"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8712950c() -> Arc<String> { __nm_konst(4058556978914085375u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8712950c", k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8712950c__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8954014c__nm_init() -> Arc<String> {
return Arc::new(String::from("ReverseLedger"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8954014c() -> Arc<String> { __nm_konst(1947605594865851898u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8954014c", k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8954014c__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8a1f0935__nm_init() -> Arc<String> {
return Arc::new(String::from("id"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8a1f0935() -> Arc<String> { __nm_konst(2898952798957198062u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8a1f0935", k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8a1f0935__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8b0afe1e__nm_init() -> Arc<String> {
return Arc::new(String::from("predicate"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8b0afe1e() -> Arc<String> { __nm_konst(12240292596209988529u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8b0afe1e", k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8b0afe1e__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8f7a0889__nm_init() -> Arc<String> {
return Arc::new(String::from("posting"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8f7a0889() -> Arc<String> { __nm_konst(18010967064883234279u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8f7a0889", k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8f7a0889__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k939eb603__nm_init() -> Arc<String> {
return Arc::new(String::from("scope"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k939eb603() -> Arc<String> { __nm_konst(10223692691423493911u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_k939eb603", k_strata_kernel_json_de_types_TenantOperat_40999d2d_k939eb603__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k9d07a436__nm_init() -> Arc<String> {
return Arc::new(String::from("struct variant"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k9d07a436() -> Arc<String> { __nm_konst(1869007398270538645u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_k9d07a436", k_strata_kernel_json_de_types_TenantOperat_40999d2d_k9d07a436__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k9ea60bb1__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `transaction`")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k9ea60bb1() -> Tstrata_types_Result_bf59562b { __nm_konst(1484266730691529518u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_k9ea60bb1", k_strata_kernel_json_de_types_TenantOperat_40999d2d_k9ea60bb1__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k9f44649b__nm_init() -> Arc<String> {
return Arc::new(String::from("UpdateRecord"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_k9f44649b() -> Arc<String> { __nm_konst(15673733775409198290u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_k9f44649b", k_strata_kernel_json_de_types_TenantOperat_40999d2d_k9f44649b__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_ka0c97055__nm_init() -> Tstrata_types_Result_335fe3b6 {
return Tstrata_types_Result_335fe3b6 { v: Arc::new(__nm_Tstrata_types_Result_335fe3b6::C1(Arc::new(String::from("missing field `fields`")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_ka0c97055() -> Tstrata_types_Result_335fe3b6 { __nm_konst(15465322392633597170u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_ka0c97055", k_strata_kernel_json_de_types_TenantOperat_40999d2d_ka0c97055__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_ka48bf00b__nm_init() -> Tstrata_types_Result_51e0da99 {
return Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(Arc::new(String::from("missing field `value`")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_ka48bf00b() -> Tstrata_types_Result_51e0da99 { __nm_konst(18029292200846091665u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_ka48bf00b", k_strata_kernel_json_de_types_TenantOperat_40999d2d_ka48bf00b__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_ka70adb59__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown variant `"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_ka70adb59() -> Arc<String> { __nm_konst(3999942161757288961u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_ka70adb59", k_strata_kernel_json_de_types_TenantOperat_40999d2d_ka70adb59__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_kb0b89f39__nm_init() -> Tstd_Option_2f576959 {
return Tstd_Option_2f576959 { v: Arc::new(__nm_Tstd_Option_2f576959::C0) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_kb0b89f39() -> Tstd_Option_2f576959 { __nm_konst(17595429295774039269u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_kb0b89f39", k_strata_kernel_json_de_types_TenantOperat_40999d2d_kb0b89f39__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_kb6620fe4__nm_init() -> Arc<String> {
return Arc::new(String::from("amount"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_kb6620fe4() -> Arc<String> { __nm_konst(2336052469315400399u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_kb6620fe4", k_strata_kernel_json_de_types_TenantOperat_40999d2d_kb6620fe4__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_kbbb6ce63__nm_init() -> Arc<String> {
return Arc::new(String::from("transaction"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_kbbb6ce63() -> Arc<String> { __nm_konst(15291479772734701783u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_kbbb6ce63", k_strata_kernel_json_de_types_TenantOperat_40999d2d_kbbb6ce63__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_kc25bbca3__nm_init() -> Arc<String> {
return Arc::new(String::from("ReverseLedgerTransaction"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_kc25bbca3() -> Arc<String> { __nm_konst(14882433779112396361u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_kc25bbca3", k_strata_kernel_json_de_types_TenantOperat_40999d2d_kc25bbca3__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_kc279ed4a__nm_init() -> Arc<String> {
return Arc::new(String::from("WriteSetting"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_kc279ed4a() -> Arc<String> { __nm_konst(2901381345553842906u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_kc279ed4a", k_strata_kernel_json_de_types_TenantOperat_40999d2d_kc279ed4a__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_kc81f6713__nm_init() -> Arc<String> {
return Arc::new(String::from("reference"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_kc81f6713() -> Arc<String> { __nm_konst(16518120211973494135u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_kc81f6713", k_strata_kernel_json_de_types_TenantOperat_40999d2d_kc81f6713__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_kc8468e65__nm_init() -> Tstrata_types_Result_51e0da99 {
return Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(Arc::new(String::from("missing field `predicate`")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_kc8468e65() -> Tstrata_types_Result_51e0da99 { __nm_konst(16957669780732509870u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_kc8468e65", k_strata_kernel_json_de_types_TenantOperat_40999d2d_kc8468e65__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_kcdbfda93__nm_init() -> Arc<String> {
return Arc::new(String::from("unmatched"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_kcdbfda93() -> Arc<String> { __nm_konst(4046427276510275318u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_kcdbfda93", k_strata_kernel_json_de_types_TenantOperat_40999d2d_kcdbfda93__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_kd55d1b11__nm_init() -> Arc<String> {
return Arc::new(String::from("error"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_kd55d1b11() -> Arc<String> { __nm_konst(8330054904442370825u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_kd55d1b11", k_strata_kernel_json_de_types_TenantOperat_40999d2d_kd55d1b11__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_kd665f1bb__nm_init() -> Arc<String> {
return Arc::new(String::from("string or map"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_kd665f1bb() -> Arc<String> { __nm_konst(12659729717467643169u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_kd665f1bb", k_strata_kernel_json_de_types_TenantOperat_40999d2d_kd665f1bb__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_kd7d20c8a__nm_init() -> Tstd_Option_ac79e080 {
return Tstd_Option_ac79e080 { v: Arc::new(__nm_Tstd_Option_ac79e080::C0) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_kd7d20c8a() -> Tstd_Option_ac79e080 { __nm_konst(8932405091225043133u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_kd7d20c8a", k_strata_kernel_json_de_types_TenantOperat_40999d2d_kd7d20c8a__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_kda4922e0__nm_init() -> Tstrata_types_Result_167bf30b {
return Tstrata_types_Result_167bf30b { v: Arc::new(__nm_Tstrata_types_Result_167bf30b::C1(Arc::new(String::from("missing field `unmatched`")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_kda4922e0() -> Tstrata_types_Result_167bf30b { __nm_konst(16780085397801121484u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_kda4922e0", k_strata_kernel_json_de_types_TenantOperat_40999d2d_kda4922e0__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_ke13254a8__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_ke13254a8() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(14208655600949187808u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_ke13254a8", k_strata_kernel_json_de_types_TenantOperat_40999d2d_ke13254a8__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_ke3fc44c1__nm_init() -> Arc<String> {
return Arc::new(String::from("unit"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_ke3fc44c1() -> Arc<String> { __nm_konst(9284065323261273150u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_ke3fc44c1", k_strata_kernel_json_de_types_TenantOperat_40999d2d_ke3fc44c1__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_ke4eda6a8__nm_init() -> Arc<String> {
return Arc::new(String::from("Branch"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_ke4eda6a8() -> Arc<String> { __nm_konst(12724910603512938832u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_ke4eda6a8", k_strata_kernel_json_de_types_TenantOperat_40999d2d_ke4eda6a8__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_ke563dee0__nm_init() -> Arc<String> {
return Arc::new(String::from("owner"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_ke563dee0() -> Arc<String> { __nm_konst(3374450713215601404u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_ke563dee0", k_strata_kernel_json_de_types_TenantOperat_40999d2d_ke563dee0__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_ke8395459__nm_init() -> Tstrata_types_Result_f2a77259 {
return Tstrata_types_Result_f2a77259 { v: Arc::new(__nm_Tstrata_types_Result_f2a77259::C1(Arc::new(String::from("missing field `level`")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_ke8395459() -> Tstrata_types_Result_f2a77259 { __nm_konst(7165547731570585238u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_ke8395459", k_strata_kernel_json_de_types_TenantOperat_40999d2d_ke8395459__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_kebcd1d36__nm_init() -> Arc<String> {
return Arc::new(String::from("test"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_kebcd1d36() -> Arc<String> { __nm_konst(15528432998895907776u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_kebcd1d36", k_strata_kernel_json_de_types_TenantOperat_40999d2d_kebcd1d36__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_kedb9ff4e__nm_init() -> Arc<String> {
return Arc::new(String::from("record"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_kedb9ff4e() -> Arc<String> { __nm_konst(1809238513347547053u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_kedb9ff4e", k_strata_kernel_json_de_types_TenantOperat_40999d2d_kedb9ff4e__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_kf5a0a497__nm_init() -> Tstrata_types_Result_142d2a70 {
return Tstrata_types_Result_142d2a70 { v: Arc::new(__nm_Tstrata_types_Result_142d2a70::C1(Arc::new(String::from("missing field `unit`")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_kf5a0a497() -> Tstrata_types_Result_142d2a70 { __nm_konst(10029222793099599856u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_kf5a0a497", k_strata_kernel_json_de_types_TenantOperat_40999d2d_kf5a0a497__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_kf7662173__nm_init() -> Tstrata_types_Result_4d2fb1e8 {
return Tstrata_types_Result_4d2fb1e8 { v: Arc::new(__nm_Tstrata_types_Result_4d2fb1e8::C1(Arc::new(String::from("missing field `test`")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_kf7662173() -> Tstrata_types_Result_4d2fb1e8 { __nm_konst(15764752920945236178u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_kf7662173", k_strata_kernel_json_de_types_TenantOperat_40999d2d_kf7662173__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_kf7710b81__nm_init() -> Tstd_Option_6287af5a {
return Tstd_Option_6287af5a { v: Arc::new(__nm_Tstd_Option_6287af5a::C0) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_kf7710b81() -> Tstd_Option_6287af5a { __nm_konst(9525644625106235464u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_kf7710b81", k_strata_kernel_json_de_types_TenantOperat_40999d2d_kf7710b81__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_kff1000c9__nm_init() -> Tstd_Option_2ef1eb82 {
return Tstd_Option_2ef1eb82 { v: Arc::new(__nm_Tstd_Option_2ef1eb82::C0) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_kff1000c9() -> Tstd_Option_2ef1eb82 { __nm_konst(17394753332270418746u64, "k_strata_kernel_json_de_types_TenantOperat_40999d2d_kff1000c9", k_strata_kernel_json_de_types_TenantOperat_40999d2d_kff1000c9__nm_init) }

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o0(mut v_5: Arc<String>) -> Tstrata_types_Result_da31d824 {
let mut x_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: u8;
let mut r_40: Tstrata_types_Result_da31d824;
let mut r_1170: Tstrata_types_Result_da31d824;
x_6 = v_5;
t_7 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k4d17b012();
t_8 = __nm_seq(&*{x_6.clone()}, &*{t_7});
if (t_8) != 0 {
r_40 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k474ddbb9();
} else {
let mut t_9: Arc<String>;
let mut t_10: u8;
let mut r_39: Tstrata_types_Result_da31d824;
t_9 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k9f44649b();
t_10 = __nm_seq(&*{x_6.clone()}, &*{t_9});
if (t_10) != 0 {
r_39 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k474ddbb9();
} else {
let mut t_11: Arc<String>;
let mut t_12: u8;
let mut r_38: Tstrata_types_Result_da31d824;
t_11 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k85c4fc81();
t_12 = __nm_seq(&*{x_6.clone()}, &*{t_11});
if (t_12) != 0 {
r_38 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k474ddbb9();
} else {
let mut t_13: Arc<String>;
let mut t_14: u8;
let mut r_37: Tstrata_types_Result_da31d824;
t_13 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k3f5a22b8();
t_14 = __nm_seq(&*{x_6.clone()}, &*{t_13});
if (t_14) != 0 {
r_37 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k474ddbb9();
} else {
let mut t_15: Arc<String>;
let mut t_16: u8;
let mut r_36: Tstrata_types_Result_da31d824;
t_15 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8954014c();
t_16 = __nm_seq(&*{x_6.clone()}, &*{t_15});
if (t_16) != 0 {
r_36 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k474ddbb9();
} else {
let mut t_17: Arc<String>;
let mut t_18: u8;
let mut r_35: Tstrata_types_Result_da31d824;
t_17 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k46137c1f();
t_18 = __nm_seq(&*{x_6.clone()}, &*{t_17});
if (t_18) != 0 {
r_35 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k474ddbb9();
} else {
let mut t_19: Arc<String>;
let mut t_20: u8;
let mut r_34: Tstrata_types_Result_da31d824;
t_19 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_kc25bbca3();
t_20 = __nm_seq(&*{x_6.clone()}, &*{t_19});
if (t_20) != 0 {
r_34 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k474ddbb9();
} else {
let mut t_21: Arc<String>;
let mut t_22: u8;
let mut r_33: Tstrata_types_Result_da31d824;
t_21 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k308190ff();
t_22 = __nm_seq(&*{x_6.clone()}, &*{t_21});
if (t_22) != 0 {
r_33 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k474ddbb9();
} else {
let mut t_23: Arc<String>;
let mut t_24: u8;
let mut r_32: Tstrata_types_Result_da31d824;
t_23 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_ke4eda6a8();
t_24 = __nm_seq(&*{x_6.clone()}, &*{t_23});
if (t_24) != 0 {
r_32 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k474ddbb9();
} else {
let mut t_25: Arc<String>;
let mut t_26: u8;
let mut r_31: Tstrata_types_Result_da31d824;
t_25 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_kc279ed4a();
t_26 = __nm_seq(&*{x_6.clone()}, &*{t_25});
if (t_26) != 0 {
r_31 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k474ddbb9();
} else {
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
t_27 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_ka70adb59();
t_28 = __nm_cat(t_27, &*{x_6});
t_29 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k749c4bdb();
t_30 = __nm_cat(t_28, &*{t_29});
r_31 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(t_30)) };
}
r_32 = r_31;
}
r_33 = r_32;
}
r_34 = r_33;
}
r_35 = r_34;
}
r_36 = r_35;
}
r_37 = r_36;
}
r_38 = r_37;
}
r_39 = r_38;
}
r_40 = r_39;
}
r_1170 = r_40;
return r_1170;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o1(mut v_43: Tstd_Map_3e2222ea) -> Tstrata_types_Result_da31d824 {
let mut t_44: Big;
let mut t_45: Big;
let mut t_46: u8;
let mut r_1169: Tstrata_types_Result_da31d824;
let mut r_1170: Tstrata_types_Result_da31d824;
t_44 = k_std_map_size_a9803e75(v_43.clone());
t_45 = Big::S(1i64);
t_46 = __nm_beq(t_44, t_45);
if (t_46) != 0 {
r_1169 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o2(v_43);
} else {
r_1169 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k5d3926b2();
}
r_1170 = r_1169;
return r_1170;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o10(mut t_50: Tstd_Tuple2_10f8778a) -> Tstrata_types_Result_da31d824 {
let mut t_340: Arc<String>;
let mut t_341: u8;
let mut r_1165: Tstrata_types_Result_da31d824;
let mut r_1166: Tstrata_types_Result_da31d824;
t_340 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k3f5a22b8();
t_341 = __nm_seq(&*{t_50.f_0.clone()}, &*{t_340});
if (t_341) != 0 {
r_1165 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o11(t_50);
} else {
r_1165 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o24(t_50);
}
r_1166 = r_1165;
return r_1166;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o11(mut t_50: Tstd_Tuple2_10f8778a) -> Tstrata_types_Result_da31d824 {
let mut r_508: Tstrata_types_Result_da31d824;
let mut r_1165: Tstrata_types_Result_da31d824;
{ let __nm_s = t_50.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_351: Tstd_Map_3e2222ea;
v_351 = __f0.clone();
r_508 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o12(v_351);
}
_ => {
let mut t_342: Arc<String>;
t_342 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k9d07a436();
r_508 = k_strata_kernel_json_de_invalid_04f8b46e_u(t_50.f_1, t_342);
}
}
}
r_1165 = r_508;
return r_1165;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o12(mut v_351: Tstd_Map_3e2222ea) -> Tstrata_types_Result_da31d824 {
let mut t_352: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_353: Arc<String>;
let mut t_354: Tstd_Option_3ee93bd4;
let mut r_357: Tstd_Option_f2e77094;
let mut x_358: Tstd_Option_f2e77094;
let mut t_359: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_360: Arc<String>;
let mut t_361: Tstd_Option_3ee93bd4;
let mut r_364: Tstd_Option_d2feeeb0;
let mut x_365: Tstd_Option_d2feeeb0;
let mut t_366: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_367: Arc<String>;
let mut t_368: Tstd_Option_3ee93bd4;
let mut r_371: Tstd_Option_4f463e53;
let mut x_372: Tstd_Option_4f463e53;
let mut t_373: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_374: Arc<String>;
let mut t_375: Tstd_Option_3ee93bd4;
let mut r_379: Tstd_Option_ac79e080;
let mut x_380: Tstd_Option_ac79e080;
let mut t_381: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_382: Arc<String>;
let mut t_383: Tstd_Option_3ee93bd4;
let mut r_386: Tstd_Option_3f3ebfd3;
let mut x_387: Tstd_Option_3f3ebfd3;
let mut t_388: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_389: Arc<String>;
let mut t_390: Tstd_Option_3ee93bd4;
let mut r_393: Tstd_Option_f2e77094;
let mut x_394: Tstd_Option_f2e77094;
let mut t_395: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_396: Arc<String>;
let mut t_397: Tstd_Option_3ee93bd4;
let mut r_401: Tstd_Option_ac79e080;
let mut x_402: Tstd_Option_ac79e080;
let mut x_403: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_410: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_411: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_418: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_419: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_426: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_427: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_434: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_435: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_442: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_443: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_450: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_451: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_458: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_459: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_460: Tstd_Option_28373926;
let mut t_461: Tstd_Option_28373926;
let mut t_463: u64;
let mut t_464: u64;
let mut r_507: Tstrata_types_Result_da31d824;
let mut r_508: Tstrata_types_Result_da31d824;
t_352 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_353 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8a1f0935();
t_354 = k_std_map_get_a108ffd7_u(t_352, v_351.clone(), t_353);
{ let __nm_s = t_354;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_357 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k4cc6dc4d();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_355: Tstrata_types_Json;
let mut t_356: Tstrata_types_Result_bf59562b;
v_355 = __f0;
t_356 = k_strata_kernel_json_de_str_172dcb3a(v_355);
r_357 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_356)) };
}
_ => {
__nm_trap();
}
}
}
x_358 = r_357;
t_359 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_360 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_ke563dee0();
t_361 = k_std_map_get_a108ffd7_u(t_359, v_351.clone(), t_360);
{ let __nm_s = t_361;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_364 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k14787c5e();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_362: Tstrata_types_Json;
let mut t_363: Tstrata_types_Result_d99fd6a3;
v_362 = __f0;
t_363 = k_strata_kernel_json_de_types_TenantOperat_3276e857(v_362);
r_364 = Tstd_Option_d2feeeb0 { v: Arc::new(__nm_Tstd_Option_d2feeeb0::C1(t_363)) };
}
_ => {
__nm_trap();
}
}
}
x_365 = r_364;
t_366 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_367 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_ke3fc44c1();
t_368 = k_std_map_get_a108ffd7_u(t_366, v_351.clone(), t_367);
{ let __nm_s = t_368;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_371 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k7bbef3d8();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_369: Tstrata_types_Json;
let mut t_370: Tstrata_types_Result_142d2a70;
v_369 = __f0;
t_370 = k_strata_kernel_json_de_types_LedgerUnit_ed5ae112(v_369);
r_371 = Tstd_Option_4f463e53 { v: Arc::new(__nm_Tstd_Option_4f463e53::C1(t_370)) };
}
_ => {
__nm_trap();
}
}
}
x_372 = r_371;
t_373 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_374 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k939eb603();
t_375 = k_std_map_get_a108ffd7_u(t_373, v_351.clone(), t_374);
{ let __nm_s = t_375;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_379 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_kd7d20c8a();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_376: Tstrata_types_Json;
v_376 = __f0;
r_379 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o14(v_376);
}
_ => {
__nm_trap();
}
}
}
x_380 = r_379;
t_381 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_382 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_kb6620fe4();
t_383 = k_std_map_get_a108ffd7_u(t_381, v_351.clone(), t_382);
{ let __nm_s = t_383;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_386 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k328166f7();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_384: Tstrata_types_Json;
let mut t_385: Tstrata_types_Result_51e0da99;
v_384 = __f0;
t_385 = k_strata_kernel_json_de_types_Expr_5fe5a722(v_384);
r_386 = Tstd_Option_3f3ebfd3 { v: Arc::new(__nm_Tstd_Option_3f3ebfd3::C1(t_385)) };
}
_ => {
__nm_trap();
}
}
}
x_387 = r_386;
t_388 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_389 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k3ea7da0e();
t_390 = k_std_map_get_a108ffd7_u(t_388, v_351.clone(), t_389);
{ let __nm_s = t_390;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_393 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k4cc6dc4d();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_391: Tstrata_types_Json;
let mut t_392: Tstrata_types_Result_bf59562b;
v_391 = __f0;
t_392 = k_strata_kernel_json_de_str_172dcb3a(v_391);
r_393 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_392)) };
}
_ => {
__nm_trap();
}
}
}
x_394 = r_393;
t_395 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_396 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_kc81f6713();
t_397 = k_std_map_get_a108ffd7_u(t_395, v_351, t_396);
{ let __nm_s = t_397;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_401 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_kd7d20c8a();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_398: Tstrata_types_Json;
v_398 = __f0;
r_401 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o15(v_398);
}
_ => {
__nm_trap();
}
}
}
x_402 = r_401;
x_403 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_ke13254a8();
{ let __nm_s = x_358.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_410 = x_403;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_404: Tstrata_types_Result_bf59562b;
v_404 = __f0.clone();
r_410 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o16(v_404, x_403);
}
_ => {
__nm_trap();
}
}
}
x_411 = r_410;
{ let __nm_s = x_365.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d2feeeb0::C0 => {
r_418 = x_411;
}
__nm_Tstd_Option_d2feeeb0::C1(__f0) => {
let mut v_412: Tstrata_types_Result_d99fd6a3;
v_412 = __f0.clone();
r_418 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o17(v_412, x_411);
}
_ => {
__nm_trap();
}
}
}
x_419 = r_418;
{ let __nm_s = x_372.clone();
match &*__nm_s.v {
__nm_Tstd_Option_4f463e53::C0 => {
r_426 = x_419;
}
__nm_Tstd_Option_4f463e53::C1(__f0) => {
let mut v_420: Tstrata_types_Result_142d2a70;
v_420 = __f0.clone();
r_426 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o18(v_420, x_419);
}
_ => {
__nm_trap();
}
}
}
x_427 = r_426;
{ let __nm_s = x_380.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac79e080::C0 => {
r_434 = x_427;
}
__nm_Tstd_Option_ac79e080::C1(__f0) => {
let mut v_428: Tstrata_types_Result_9f986ba3;
v_428 = __f0.clone();
r_434 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o19(v_428, x_427);
}
_ => {
__nm_trap();
}
}
}
x_435 = r_434;
{ let __nm_s = x_387.clone();
match &*__nm_s.v {
__nm_Tstd_Option_3f3ebfd3::C0 => {
r_442 = x_435;
}
__nm_Tstd_Option_3f3ebfd3::C1(__f0) => {
let mut v_436: Tstrata_types_Result_51e0da99;
v_436 = __f0.clone();
r_442 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o20(v_436, x_435);
}
_ => {
__nm_trap();
}
}
}
x_443 = r_442;
{ let __nm_s = x_394.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_450 = x_443;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_444: Tstrata_types_Result_bf59562b;
v_444 = __f0.clone();
r_450 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o21(v_444, x_443);
}
_ => {
__nm_trap();
}
}
}
x_451 = r_450;
{ let __nm_s = x_402.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac79e080::C0 => {
r_458 = x_451;
}
__nm_Tstd_Option_ac79e080::C1(__f0) => {
let mut v_452: Tstrata_types_Result_9f986ba3;
v_452 = __f0.clone();
r_458 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o22(v_452, x_451);
}
_ => {
__nm_trap();
}
}
}
x_459 = r_458;
t_460 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k4a4355c5();
t_461 = t_460;
t_463 = 0u64;
t_464 = (x_459.len() as u64);
'l_L_465: loop {
__nm_tick("strata.kernel.json.de.types.TenantOperationStep");
let mut t_462: Tstd_Tuple2_c93ae201;
let mut r_469: Tstd_Option_28373926;
if ((((t_463) >= (t_464)) as u8)) != 0 {
break 'l_L_465;
} else {
}
t_462 = x_459[__nm_ix(t_463)].clone();
{ let __nm_s = t_461.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_469 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_462)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_466: Tstd_Tuple2_c93ae201;
v_466 = __f0.clone();
r_469 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o23(t_462, v_466, t_461);
}
_ => {
__nm_trap();
}
}
}
t_461 = r_469;
t_463 = (t_463).wrapping_add(1u64);
}
{ let __nm_s = t_461;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
r_507 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o13(x_358, x_365, x_372, x_380, x_387, x_394, x_402);
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_506: Tstd_Tuple2_c93ae201;
v_506 = __f0;
r_507 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_506.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_508 = r_507;
return r_508;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o13(mut x_358: Tstd_Option_f2e77094, mut x_365: Tstd_Option_d2feeeb0, mut x_372: Tstd_Option_4f463e53, mut x_380: Tstd_Option_ac79e080, mut x_387: Tstd_Option_3f3ebfd3, mut x_394: Tstd_Option_f2e77094, mut x_402: Tstd_Option_ac79e080) -> Tstrata_types_Result_da31d824 {
let mut r_471: Tstrata_types_Result_bf59562b;
let mut r_505: Tstrata_types_Result_da31d824;
let mut r_507: Tstrata_types_Result_da31d824;
{ let __nm_s = x_358;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_471 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k2a3ce5dd();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_470: Tstrata_types_Result_bf59562b;
v_470 = __f0;
r_471 = v_470;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_471;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_472: Arc<String>;
let mut r_474: Tstrata_types_Result_d99fd6a3;
let mut r_503: Tstrata_types_Result_da31d824;
v_472 = __f0;
{ let __nm_s = x_365;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d2feeeb0::C0 => {
r_474 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k4edb9b1e();
}
__nm_Tstd_Option_d2feeeb0::C1(__f0) => {
let mut v_473: Tstrata_types_Result_d99fd6a3;
v_473 = __f0;
r_474 = v_473;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_474;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d99fd6a3::C0(__f0) => {
let mut v_475: Tstrata_types_TenantOperationPostingOwner;
let mut r_477: Tstrata_types_Result_142d2a70;
let mut r_501: Tstrata_types_Result_da31d824;
v_475 = __f0;
{ let __nm_s = x_372;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4f463e53::C0 => {
r_477 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_kf5a0a497();
}
__nm_Tstd_Option_4f463e53::C1(__f0) => {
let mut v_476: Tstrata_types_Result_142d2a70;
v_476 = __f0;
r_477 = v_476;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_477;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_142d2a70::C0(__f0) => {
let mut v_478: Tstrata_types_LedgerUnit;
let mut r_480: Tstrata_types_Result_9f986ba3;
let mut r_499: Tstrata_types_Result_da31d824;
v_478 = __f0;
{ let __nm_s = x_380;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac79e080::C0 => {
r_480 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k7ae618d1();
}
__nm_Tstd_Option_ac79e080::C1(__f0) => {
let mut v_479: Tstrata_types_Result_9f986ba3;
v_479 = __f0;
r_480 = v_479;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_480;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
let mut v_481: Tstd_Option_28e54c83;
let mut r_483: Tstrata_types_Result_51e0da99;
let mut r_497: Tstrata_types_Result_da31d824;
v_481 = __f0;
{ let __nm_s = x_387;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3f3ebfd3::C0 => {
r_483 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k3f4d1bbb();
}
__nm_Tstd_Option_3f3ebfd3::C1(__f0) => {
let mut v_482: Tstrata_types_Result_51e0da99;
v_482 = __f0;
r_483 = v_482;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_483;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_484: Tstrata_types_Expr;
let mut r_486: Tstrata_types_Result_bf59562b;
let mut r_495: Tstrata_types_Result_da31d824;
v_484 = __f0;
{ let __nm_s = x_394;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_486 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k7d71c81e();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_485: Tstrata_types_Result_bf59562b;
v_485 = __f0;
r_486 = v_485;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_486;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_487: Arc<String>;
let mut r_489: Tstrata_types_Result_9f986ba3;
let mut r_493: Tstrata_types_Result_da31d824;
v_487 = __f0;
{ let __nm_s = x_402;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac79e080::C0 => {
r_489 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k7ae618d1();
}
__nm_Tstd_Option_ac79e080::C1(__f0) => {
let mut v_488: Tstrata_types_Result_9f986ba3;
v_488 = __f0;
r_489 = v_488;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_489;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
let mut v_490: Tstd_Option_28e54c83;
let mut t_491: Tstrata_types_TenantOperationStep;
v_490 = __f0;
t_491 = Tstrata_types_TenantOperationStep { v: Arc::new(__nm_Tstrata_types_TenantOperationStep::C3(v_472, v_475, v_478, v_481, v_484, v_487, v_490)) };
r_493 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C0(t_491)) };
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
let mut v_492: Arc<String>;
v_492 = __f0;
r_493 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_492)) };
}
_ => {
__nm_trap();
}
}
}
r_495 = r_493;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_494: Arc<String>;
v_494 = __f0;
r_495 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_494)) };
}
_ => {
__nm_trap();
}
}
}
r_497 = r_495;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_496: Arc<String>;
v_496 = __f0;
r_497 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_496)) };
}
_ => {
__nm_trap();
}
}
}
r_499 = r_497;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
let mut v_498: Arc<String>;
v_498 = __f0;
r_499 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_498)) };
}
_ => {
__nm_trap();
}
}
}
r_501 = r_499;
}
__nm_Tstrata_types_Result_142d2a70::C1(__f0) => {
let mut v_500: Arc<String>;
v_500 = __f0;
r_501 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_500)) };
}
_ => {
__nm_trap();
}
}
}
r_503 = r_501;
}
__nm_Tstrata_types_Result_d99fd6a3::C1(__f0) => {
let mut v_502: Arc<String>;
v_502 = __f0;
r_503 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_502)) };
}
_ => {
__nm_trap();
}
}
}
r_505 = r_503;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_504: Arc<String>;
v_504 = __f0;
r_505 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_504)) };
}
_ => {
__nm_trap();
}
}
}
r_507 = r_505;
return r_507;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o14(mut v_376: Tstrata_types_Json) -> Tstd_Option_ac79e080 {
let mut t_377: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>;
let mut t_378: Tstrata_types_Result_9f986ba3;
let mut r_379: Tstd_Option_ac79e080;
t_377 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_51e0da99 { k_strata_kernel_json_de_types_Expr_5fe5a722(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>) };
t_378 = k_strata_kernel_json_de_option_2f131468_u(t_377, v_376);
r_379 = Tstd_Option_ac79e080 { v: Arc::new(__nm_Tstd_Option_ac79e080::C1(t_378)) };
return r_379;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o15(mut v_398: Tstrata_types_Json) -> Tstd_Option_ac79e080 {
let mut t_399: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>;
let mut t_400: Tstrata_types_Result_9f986ba3;
let mut r_401: Tstd_Option_ac79e080;
t_399 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_51e0da99 { k_strata_kernel_json_de_types_Expr_5fe5a722(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>) };
t_400 = k_strata_kernel_json_de_option_2f131468_u(t_399, v_398);
r_401 = Tstd_Option_ac79e080 { v: Arc::new(__nm_Tstd_Option_ac79e080::C1(t_400)) };
return r_401;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o16(mut v_404: Tstrata_types_Result_bf59562b, mut x_403: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_409: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_410: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_404;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_409 = x_403;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_406: Arc<String>;
let mut t_407: Arc<String>;
let mut t_408: Tstd_Tuple2_c93ae201;
v_406 = __f0;
t_407 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8a1f0935();
t_408 = Tstd_Tuple2_c93ae201 { f_0: t_407, f_1: v_406 };
r_409 = { let mut __t = x_403; let __v = t_408; __nm_push("strata.kernel.json.de.types.TenantOperationStep", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_410 = r_409;
return r_410;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o17(mut v_412: Tstrata_types_Result_d99fd6a3, mut x_411: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_417: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_418: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_412;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d99fd6a3::C0(__f0) => {
r_417 = x_411;
}
__nm_Tstrata_types_Result_d99fd6a3::C1(__f0) => {
let mut v_414: Arc<String>;
let mut t_415: Arc<String>;
let mut t_416: Tstd_Tuple2_c93ae201;
v_414 = __f0;
t_415 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_ke563dee0();
t_416 = Tstd_Tuple2_c93ae201 { f_0: t_415, f_1: v_414 };
r_417 = { let mut __t = x_411; let __v = t_416; __nm_push("strata.kernel.json.de.types.TenantOperationStep", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_418 = r_417;
return r_418;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o18(mut v_420: Tstrata_types_Result_142d2a70, mut x_419: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_425: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_426: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_420;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_142d2a70::C0(__f0) => {
r_425 = x_419;
}
__nm_Tstrata_types_Result_142d2a70::C1(__f0) => {
let mut v_422: Arc<String>;
let mut t_423: Arc<String>;
let mut t_424: Tstd_Tuple2_c93ae201;
v_422 = __f0;
t_423 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_ke3fc44c1();
t_424 = Tstd_Tuple2_c93ae201 { f_0: t_423, f_1: v_422 };
r_425 = { let mut __t = x_419; let __v = t_424; __nm_push("strata.kernel.json.de.types.TenantOperationStep", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_426 = r_425;
return r_426;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o19(mut v_428: Tstrata_types_Result_9f986ba3, mut x_427: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_433: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_434: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_428;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
r_433 = x_427;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
let mut v_430: Arc<String>;
let mut t_431: Arc<String>;
let mut t_432: Tstd_Tuple2_c93ae201;
v_430 = __f0;
t_431 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k939eb603();
t_432 = Tstd_Tuple2_c93ae201 { f_0: t_431, f_1: v_430 };
r_433 = { let mut __t = x_427; let __v = t_432; __nm_push("strata.kernel.json.de.types.TenantOperationStep", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_434 = r_433;
return r_434;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o2(mut v_43: Tstd_Map_3e2222ea) -> Tstrata_types_Result_da31d824 {
let mut t_47: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_48: Big;
let mut t_49: Big;
let mut t_50: Tstd_Tuple2_10f8778a;
let mut t_51: Arc<String>;
let mut t_52: u8;
let mut r_1168: Tstrata_types_Result_da31d824;
let mut r_1169: Tstrata_types_Result_da31d824;
t_47 = k_std_map_entries_cdcfb600(v_43);
t_48 = Big::S(0i64);
t_49 = __nm_bofu((((t_47.len() as u64)) as u128));
if (((__nm_blt(t_48.clone(), Big::S(0i64))) | (__nm_ble(t_49, t_48.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.TenantOperationStep", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_50 = {t_47}[__nm_ix(((__nm_btos(t_48)) as u64))].clone();
t_51 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k4d17b012();
t_52 = __nm_seq(&*{t_50.f_0.clone()}, &*{t_51});
if (t_52) != 0 {
r_1168 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o3(t_50);
} else {
r_1168 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o4(t_50);
}
r_1169 = r_1168;
return r_1169;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o20(mut v_436: Tstrata_types_Result_51e0da99, mut x_435: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_441: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_442: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_436;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
r_441 = x_435;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_438: Arc<String>;
let mut t_439: Arc<String>;
let mut t_440: Tstd_Tuple2_c93ae201;
v_438 = __f0;
t_439 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_kb6620fe4();
t_440 = Tstd_Tuple2_c93ae201 { f_0: t_439, f_1: v_438 };
r_441 = { let mut __t = x_435; let __v = t_440; __nm_push("strata.kernel.json.de.types.TenantOperationStep", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_442 = r_441;
return r_442;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o21(mut v_444: Tstrata_types_Result_bf59562b, mut x_443: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_449: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_450: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_444;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_449 = x_443;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_446: Arc<String>;
let mut t_447: Arc<String>;
let mut t_448: Tstd_Tuple2_c93ae201;
v_446 = __f0;
t_447 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k3ea7da0e();
t_448 = Tstd_Tuple2_c93ae201 { f_0: t_447, f_1: v_446 };
r_449 = { let mut __t = x_443; let __v = t_448; __nm_push("strata.kernel.json.de.types.TenantOperationStep", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_450 = r_449;
return r_450;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o22(mut v_452: Tstrata_types_Result_9f986ba3, mut x_451: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_457: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_458: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_452;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
r_457 = x_451;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
let mut v_454: Arc<String>;
let mut t_455: Arc<String>;
let mut t_456: Tstd_Tuple2_c93ae201;
v_454 = __f0;
t_455 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_kc81f6713();
t_456 = Tstd_Tuple2_c93ae201 { f_0: t_455, f_1: v_454 };
r_457 = { let mut __t = x_451; let __v = t_456; __nm_push("strata.kernel.json.de.types.TenantOperationStep", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_458 = r_457;
return r_458;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o23(mut t_462: Tstd_Tuple2_c93ae201, mut v_466: Tstd_Tuple2_c93ae201, mut t_461: Tstd_Option_28373926) -> Tstd_Option_28373926 {
let mut t_467: u8;
let mut r_468: Tstd_Option_28373926;
let mut r_469: Tstd_Option_28373926;
t_467 = __nm_slt(&*{t_462.f_0.clone()}, &*{v_466.f_0});
if (t_467) != 0 {
r_468 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_462)) };
} else {
r_468 = t_461;
}
r_469 = r_468;
return r_469;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o24(mut t_50: Tstd_Tuple2_10f8778a) -> Tstrata_types_Result_da31d824 {
let mut t_509: Arc<String>;
let mut t_510: u8;
let mut r_1164: Tstrata_types_Result_da31d824;
let mut r_1165: Tstrata_types_Result_da31d824;
t_509 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8954014c();
t_510 = __nm_seq(&*{t_50.f_0.clone()}, &*{t_509});
if (t_510) != 0 {
r_1164 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o25(t_50);
} else {
r_1164 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o28(t_50);
}
r_1165 = r_1164;
return r_1165;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o25(mut t_50: Tstd_Tuple2_10f8778a) -> Tstrata_types_Result_da31d824 {
let mut r_615: Tstrata_types_Result_da31d824;
let mut r_1164: Tstrata_types_Result_da31d824;
{ let __nm_s = t_50.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_520: Tstd_Map_3e2222ea;
v_520 = __f0.clone();
r_615 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o26(v_520);
}
_ => {
let mut t_511: Arc<String>;
t_511 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k9d07a436();
r_615 = k_strata_kernel_json_de_invalid_04f8b46e_u(t_50.f_1, t_511);
}
}
}
r_1164 = r_615;
return r_1164;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o26(mut v_520: Tstd_Map_3e2222ea) -> Tstrata_types_Result_da31d824 {
let mut t_521: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_522: Arc<String>;
let mut t_523: Tstd_Option_3ee93bd4;
let mut r_526: Tstd_Option_f2e77094;
let mut x_527: Tstd_Option_f2e77094;
let mut t_528: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_529: Arc<String>;
let mut t_530: Tstd_Option_3ee93bd4;
let mut r_533: Tstd_Option_f2e77094;
let mut x_534: Tstd_Option_f2e77094;
let mut t_535: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_536: Arc<String>;
let mut t_537: Tstd_Option_3ee93bd4;
let mut r_540: Tstd_Option_3f3ebfd3;
let mut x_541: Tstd_Option_3f3ebfd3;
let mut t_542: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_543: Arc<String>;
let mut t_544: Tstd_Option_3ee93bd4;
let mut r_547: Tstd_Option_f2e77094;
let mut x_548: Tstd_Option_f2e77094;
let mut x_549: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_556: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_557: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_564: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_565: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_572: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_573: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_580: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_581: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_582: Tstd_Option_28373926;
let mut t_583: Tstd_Option_28373926;
let mut t_585: u64;
let mut t_586: u64;
let mut r_614: Tstrata_types_Result_da31d824;
let mut r_615: Tstrata_types_Result_da31d824;
t_521 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_522 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8a1f0935();
t_523 = k_std_map_get_a108ffd7_u(t_521, v_520.clone(), t_522);
{ let __nm_s = t_523;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_526 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k4cc6dc4d();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_524: Tstrata_types_Json;
let mut t_525: Tstrata_types_Result_bf59562b;
v_524 = __f0;
t_525 = k_strata_kernel_json_de_str_172dcb3a(v_524);
r_526 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_525)) };
}
_ => {
__nm_trap();
}
}
}
x_527 = r_526;
t_528 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_529 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8f7a0889();
t_530 = k_std_map_get_a108ffd7_u(t_528, v_520.clone(), t_529);
{ let __nm_s = t_530;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_533 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k4cc6dc4d();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_531: Tstrata_types_Json;
let mut t_532: Tstrata_types_Result_bf59562b;
v_531 = __f0;
t_532 = k_strata_kernel_json_de_str_172dcb3a(v_531);
r_533 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_532)) };
}
_ => {
__nm_trap();
}
}
}
x_534 = r_533;
t_535 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_536 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_kc81f6713();
t_537 = k_std_map_get_a108ffd7_u(t_535, v_520.clone(), t_536);
{ let __nm_s = t_537;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_540 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k328166f7();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_538: Tstrata_types_Json;
let mut t_539: Tstrata_types_Result_51e0da99;
v_538 = __f0;
t_539 = k_strata_kernel_json_de_types_Expr_5fe5a722(v_538);
r_540 = Tstd_Option_3f3ebfd3 { v: Arc::new(__nm_Tstd_Option_3f3ebfd3::C1(t_539)) };
}
_ => {
__nm_trap();
}
}
}
x_541 = r_540;
t_542 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_543 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k3ea7da0e();
t_544 = k_std_map_get_a108ffd7_u(t_542, v_520, t_543);
{ let __nm_s = t_544;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_547 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k4cc6dc4d();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_545: Tstrata_types_Json;
let mut t_546: Tstrata_types_Result_bf59562b;
v_545 = __f0;
t_546 = k_strata_kernel_json_de_str_172dcb3a(v_545);
r_547 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_546)) };
}
_ => {
__nm_trap();
}
}
}
x_548 = r_547;
x_549 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_ke13254a8();
{ let __nm_s = x_527.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_556 = x_549;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_550: Tstrata_types_Result_bf59562b;
let mut r_555: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_550 = __f0.clone();
{ let __nm_s = v_550;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_555 = x_549;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_552: Arc<String>;
let mut t_553: Arc<String>;
let mut t_554: Tstd_Tuple2_c93ae201;
v_552 = __f0;
t_553 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8a1f0935();
t_554 = Tstd_Tuple2_c93ae201 { f_0: t_553, f_1: v_552 };
r_555 = { let mut __t = x_549; let __v = t_554; __nm_push("strata.kernel.json.de.types.TenantOperationStep", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_556 = r_555;
}
_ => {
__nm_trap();
}
}
}
x_557 = r_556;
{ let __nm_s = x_534.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_564 = x_557;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_558: Tstrata_types_Result_bf59562b;
let mut r_563: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_558 = __f0.clone();
{ let __nm_s = v_558;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_563 = x_557;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_560: Arc<String>;
let mut t_561: Arc<String>;
let mut t_562: Tstd_Tuple2_c93ae201;
v_560 = __f0;
t_561 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8f7a0889();
t_562 = Tstd_Tuple2_c93ae201 { f_0: t_561, f_1: v_560 };
r_563 = { let mut __t = x_557; let __v = t_562; __nm_push("strata.kernel.json.de.types.TenantOperationStep", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_564 = r_563;
}
_ => {
__nm_trap();
}
}
}
x_565 = r_564;
{ let __nm_s = x_541.clone();
match &*__nm_s.v {
__nm_Tstd_Option_3f3ebfd3::C0 => {
r_572 = x_565;
}
__nm_Tstd_Option_3f3ebfd3::C1(__f0) => {
let mut v_566: Tstrata_types_Result_51e0da99;
let mut r_571: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_566 = __f0.clone();
{ let __nm_s = v_566;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
r_571 = x_565;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_568: Arc<String>;
let mut t_569: Arc<String>;
let mut t_570: Tstd_Tuple2_c93ae201;
v_568 = __f0;
t_569 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_kc81f6713();
t_570 = Tstd_Tuple2_c93ae201 { f_0: t_569, f_1: v_568 };
r_571 = { let mut __t = x_565; let __v = t_570; __nm_push("strata.kernel.json.de.types.TenantOperationStep", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_572 = r_571;
}
_ => {
__nm_trap();
}
}
}
x_573 = r_572;
{ let __nm_s = x_548.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_580 = x_573;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_574: Tstrata_types_Result_bf59562b;
let mut r_579: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_574 = __f0.clone();
{ let __nm_s = v_574;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_579 = x_573;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_576: Arc<String>;
let mut t_577: Arc<String>;
let mut t_578: Tstd_Tuple2_c93ae201;
v_576 = __f0;
t_577 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k3ea7da0e();
t_578 = Tstd_Tuple2_c93ae201 { f_0: t_577, f_1: v_576 };
r_579 = { let mut __t = x_573; let __v = t_578; __nm_push("strata.kernel.json.de.types.TenantOperationStep", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_580 = r_579;
}
_ => {
__nm_trap();
}
}
}
x_581 = r_580;
t_582 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k4a4355c5();
t_583 = t_582;
t_585 = 0u64;
t_586 = (x_581.len() as u64);
'l_L_587: loop {
__nm_tick("strata.kernel.json.de.types.TenantOperationStep");
let mut t_584: Tstd_Tuple2_c93ae201;
let mut r_591: Tstd_Option_28373926;
if ((((t_585) >= (t_586)) as u8)) != 0 {
break 'l_L_587;
} else {
}
t_584 = x_581[__nm_ix(t_585)].clone();
{ let __nm_s = t_583.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_591 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_584)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_588: Tstd_Tuple2_c93ae201;
let mut t_589: u8;
let mut r_590: Tstd_Option_28373926;
v_588 = __f0.clone();
t_589 = __nm_slt(&*{t_584.f_0.clone()}, &*{v_588.f_0});
if (t_589) != 0 {
r_590 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_584)) };
} else {
r_590 = t_583;
}
r_591 = r_590;
}
_ => {
__nm_trap();
}
}
}
t_583 = r_591;
t_585 = (t_585).wrapping_add(1u64);
}
{ let __nm_s = t_583;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
r_614 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o27(x_527, x_534, x_541, x_548);
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_613: Tstd_Tuple2_c93ae201;
v_613 = __f0;
r_614 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_613.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_615 = r_614;
return r_615;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o27(mut x_527: Tstd_Option_f2e77094, mut x_534: Tstd_Option_f2e77094, mut x_541: Tstd_Option_3f3ebfd3, mut x_548: Tstd_Option_f2e77094) -> Tstrata_types_Result_da31d824 {
let mut r_593: Tstrata_types_Result_bf59562b;
let mut r_612: Tstrata_types_Result_da31d824;
let mut r_614: Tstrata_types_Result_da31d824;
{ let __nm_s = x_527;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_593 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k2a3ce5dd();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_592: Tstrata_types_Result_bf59562b;
v_592 = __f0;
r_593 = v_592;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_593;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_594: Arc<String>;
let mut r_596: Tstrata_types_Result_bf59562b;
let mut r_610: Tstrata_types_Result_da31d824;
v_594 = __f0;
{ let __nm_s = x_534;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_596 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k828c941f();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_595: Tstrata_types_Result_bf59562b;
v_595 = __f0;
r_596 = v_595;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_596;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_597: Arc<String>;
let mut r_599: Tstrata_types_Result_51e0da99;
let mut r_608: Tstrata_types_Result_da31d824;
v_597 = __f0;
{ let __nm_s = x_541;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3f3ebfd3::C0 => {
r_599 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k86510a42();
}
__nm_Tstd_Option_3f3ebfd3::C1(__f0) => {
let mut v_598: Tstrata_types_Result_51e0da99;
v_598 = __f0;
r_599 = v_598;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_599;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_600: Tstrata_types_Expr;
let mut r_602: Tstrata_types_Result_bf59562b;
let mut r_606: Tstrata_types_Result_da31d824;
v_600 = __f0;
{ let __nm_s = x_548;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_602 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k7d71c81e();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_601: Tstrata_types_Result_bf59562b;
v_601 = __f0;
r_602 = v_601;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_602;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_603: Arc<String>;
let mut t_604: Tstrata_types_TenantOperationStep;
v_603 = __f0;
t_604 = Tstrata_types_TenantOperationStep { v: Arc::new(__nm_Tstrata_types_TenantOperationStep::C4(v_594, v_597, v_600, v_603)) };
r_606 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C0(t_604)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_605: Arc<String>;
v_605 = __f0;
r_606 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_605)) };
}
_ => {
__nm_trap();
}
}
}
r_608 = r_606;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_607: Arc<String>;
v_607 = __f0;
r_608 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_607)) };
}
_ => {
__nm_trap();
}
}
}
r_610 = r_608;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_609: Arc<String>;
v_609 = __f0;
r_610 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_609)) };
}
_ => {
__nm_trap();
}
}
}
r_612 = r_610;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_611: Arc<String>;
v_611 = __f0;
r_612 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_611)) };
}
_ => {
__nm_trap();
}
}
}
r_614 = r_612;
return r_614;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o28(mut t_50: Tstd_Tuple2_10f8778a) -> Tstrata_types_Result_da31d824 {
let mut t_616: Arc<String>;
let mut t_617: u8;
let mut r_1163: Tstrata_types_Result_da31d824;
let mut r_1164: Tstrata_types_Result_da31d824;
t_616 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k46137c1f();
t_617 = __nm_seq(&*{t_50.f_0.clone()}, &*{t_616});
if (t_617) != 0 {
r_1163 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o29(t_50);
} else {
r_1163 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o32(t_50);
}
r_1164 = r_1163;
return r_1164;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o29(mut t_50: Tstd_Tuple2_10f8778a) -> Tstrata_types_Result_da31d824 {
let mut r_724: Tstrata_types_Result_da31d824;
let mut r_1163: Tstrata_types_Result_da31d824;
{ let __nm_s = t_50.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_627: Tstd_Map_3e2222ea;
v_627 = __f0.clone();
r_724 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o30(v_627);
}
_ => {
let mut t_618: Arc<String>;
t_618 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k9d07a436();
r_724 = k_strata_kernel_json_de_invalid_04f8b46e_u(t_50.f_1, t_618);
}
}
}
r_1163 = r_724;
return r_1163;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o3(mut t_50: Tstd_Tuple2_10f8778a) -> Tstrata_types_Result_da31d824 {
let mut r_141: Tstrata_types_Result_da31d824;
let mut r_1168: Tstrata_types_Result_da31d824;
{ let __nm_s = t_50.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_62: Tstd_Map_3e2222ea;
let mut t_63: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_64: Arc<String>;
let mut t_65: Tstd_Option_3ee93bd4;
let mut r_68: Tstd_Option_f2e77094;
let mut x_69: Tstd_Option_f2e77094;
let mut t_70: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_71: Arc<String>;
let mut t_72: Tstd_Option_3ee93bd4;
let mut r_75: Tstd_Option_6287af5a;
let mut x_76: Tstd_Option_6287af5a;
let mut t_77: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_78: Arc<String>;
let mut t_79: Tstd_Option_3ee93bd4;
let mut r_86: Tstd_Option_a83db5d0;
let mut x_87: Tstd_Option_a83db5d0;
let mut x_88: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_95: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_96: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_103: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_104: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_111: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_112: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_113: Tstd_Option_28373926;
let mut t_114: Tstd_Option_28373926;
let mut t_116: u64;
let mut t_117: u64;
let mut r_140: Tstrata_types_Result_da31d824;
v_62 = __f0.clone();
t_63 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_64 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8a1f0935();
t_65 = k_std_map_get_a108ffd7_u(t_63, v_62.clone(), t_64);
{ let __nm_s = t_65;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_68 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k4cc6dc4d();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_66: Tstrata_types_Json;
let mut t_67: Tstrata_types_Result_bf59562b;
v_66 = __f0;
t_67 = k_strata_kernel_json_de_str_172dcb3a(v_66);
r_68 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_67)) };
}
_ => {
__nm_trap();
}
}
}
x_69 = r_68;
t_70 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_71 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k32566589();
t_72 = k_std_map_get_a108ffd7_u(t_70, v_62.clone(), t_71);
{ let __nm_s = t_72;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_75 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_kf7710b81();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_73: Tstrata_types_Json;
let mut t_74: Tstrata_types_Result_b458f903;
v_73 = __f0;
t_74 = k_strata_kernel_json_de_types_ObjectTypeId_8f337c83(v_73);
r_75 = Tstd_Option_6287af5a { v: Arc::new(__nm_Tstd_Option_6287af5a::C1(t_74)) };
}
_ => {
__nm_trap();
}
}
}
x_76 = r_75;
t_77 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_78 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k024e237b();
t_79 = k_std_map_get_a108ffd7_u(t_77, v_62, t_78);
{ let __nm_s = t_79;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_86 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k0534c8cd();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_80: Tstrata_types_Json;
let mut t_81: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_82: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_83: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_fda84735>;
let mut t_84: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>;
let mut t_85: Tstrata_types_Result_335fe3b6;
v_80 = __f0;
t_81 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_82 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_83 = k_strata_kernel_json_de_key_10c22a05(t_82);
t_84 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_51e0da99 { k_strata_kernel_json_de_types_Expr_5fe5a722(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>) };
t_85 = k_strata_kernel_json_de_map_394915a8_u(t_81, t_83, t_84, v_80);
r_86 = Tstd_Option_a83db5d0 { v: Arc::new(__nm_Tstd_Option_a83db5d0::C1(t_85)) };
}
_ => {
__nm_trap();
}
}
}
x_87 = r_86;
x_88 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_ke13254a8();
{ let __nm_s = x_69.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_95 = x_88;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_89: Tstrata_types_Result_bf59562b;
let mut r_94: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_89 = __f0.clone();
{ let __nm_s = v_89;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_94 = x_88;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_91: Arc<String>;
let mut t_92: Arc<String>;
let mut t_93: Tstd_Tuple2_c93ae201;
v_91 = __f0;
t_92 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8a1f0935();
t_93 = Tstd_Tuple2_c93ae201 { f_0: t_92, f_1: v_91 };
r_94 = { let mut __t = x_88; let __v = t_93; __nm_push("strata.kernel.json.de.types.TenantOperationStep", &mut __t, __v); __t };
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
{ let __nm_s = x_76.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6287af5a::C0 => {
r_103 = x_96;
}
__nm_Tstd_Option_6287af5a::C1(__f0) => {
let mut v_97: Tstrata_types_Result_b458f903;
let mut r_102: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_97 = __f0.clone();
{ let __nm_s = v_97;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
r_102 = x_96;
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: Tstd_Tuple2_c93ae201;
v_99 = __f0;
t_100 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k32566589();
t_101 = Tstd_Tuple2_c93ae201 { f_0: t_100, f_1: v_99 };
r_102 = { let mut __t = x_96; let __v = t_101; __nm_push("strata.kernel.json.de.types.TenantOperationStep", &mut __t, __v); __t };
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
{ let __nm_s = x_87.clone();
match &*__nm_s.v {
__nm_Tstd_Option_a83db5d0::C0 => {
r_111 = x_104;
}
__nm_Tstd_Option_a83db5d0::C1(__f0) => {
let mut v_105: Tstrata_types_Result_335fe3b6;
let mut r_110: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_105 = __f0.clone();
{ let __nm_s = v_105;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_335fe3b6::C0(__f0) => {
r_110 = x_104;
}
__nm_Tstrata_types_Result_335fe3b6::C1(__f0) => {
let mut v_107: Arc<String>;
let mut t_108: Arc<String>;
let mut t_109: Tstd_Tuple2_c93ae201;
v_107 = __f0;
t_108 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k024e237b();
t_109 = Tstd_Tuple2_c93ae201 { f_0: t_108, f_1: v_107 };
r_110 = { let mut __t = x_104; let __v = t_109; __nm_push("strata.kernel.json.de.types.TenantOperationStep", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_111 = r_110;
}
_ => {
__nm_trap();
}
}
}
x_112 = r_111;
t_113 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k4a4355c5();
t_114 = t_113;
t_116 = 0u64;
t_117 = (x_112.len() as u64);
'l_L_118: loop {
__nm_tick("strata.kernel.json.de.types.TenantOperationStep");
let mut t_115: Tstd_Tuple2_c93ae201;
let mut r_122: Tstd_Option_28373926;
if ((((t_116) >= (t_117)) as u8)) != 0 {
break 'l_L_118;
} else {
}
t_115 = x_112[__nm_ix(t_116)].clone();
{ let __nm_s = t_114.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_122 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_115)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_119: Tstd_Tuple2_c93ae201;
let mut t_120: u8;
let mut r_121: Tstd_Option_28373926;
v_119 = __f0.clone();
t_120 = __nm_slt(&*{t_115.f_0.clone()}, &*{v_119.f_0});
if (t_120) != 0 {
r_121 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_115)) };
} else {
r_121 = t_114;
}
r_122 = r_121;
}
_ => {
__nm_trap();
}
}
}
t_114 = r_122;
t_116 = (t_116).wrapping_add(1u64);
}
{ let __nm_s = t_114;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_124: Tstrata_types_Result_bf59562b;
let mut r_138: Tstrata_types_Result_da31d824;
{ let __nm_s = x_69;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_124 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k2a3ce5dd();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_123: Tstrata_types_Result_bf59562b;
v_123 = __f0;
r_124 = v_123;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_124;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_125: Arc<String>;
let mut r_127: Tstrata_types_Result_b458f903;
let mut r_136: Tstrata_types_Result_da31d824;
v_125 = __f0;
{ let __nm_s = x_76;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6287af5a::C0 => {
r_127 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k53f0a7f1();
}
__nm_Tstd_Option_6287af5a::C1(__f0) => {
let mut v_126: Tstrata_types_Result_b458f903;
v_126 = __f0;
r_127 = v_126;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_127;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
let mut v_128: Tstrata_types_ObjectTypeId;
let mut r_130: Tstrata_types_Result_335fe3b6;
let mut r_134: Tstrata_types_Result_da31d824;
v_128 = __f0;
{ let __nm_s = x_87;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a83db5d0::C0 => {
r_130 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_ka0c97055();
}
__nm_Tstd_Option_a83db5d0::C1(__f0) => {
let mut v_129: Tstrata_types_Result_335fe3b6;
v_129 = __f0;
r_130 = v_129;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_130;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_335fe3b6::C0(__f0) => {
let mut v_131: Tstd_Map_43abfc77;
let mut t_132: Tstrata_types_TenantOperationStep;
v_131 = __f0;
t_132 = Tstrata_types_TenantOperationStep { v: Arc::new(__nm_Tstrata_types_TenantOperationStep::C0(v_125, v_128, v_131)) };
r_134 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C0(t_132)) };
}
__nm_Tstrata_types_Result_335fe3b6::C1(__f0) => {
let mut v_133: Arc<String>;
v_133 = __f0;
r_134 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_133)) };
}
_ => {
__nm_trap();
}
}
}
r_136 = r_134;
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_135: Arc<String>;
v_135 = __f0;
r_136 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_135)) };
}
_ => {
__nm_trap();
}
}
}
r_138 = r_136;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_137: Arc<String>;
v_137 = __f0;
r_138 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_137)) };
}
_ => {
__nm_trap();
}
}
}
r_140 = r_138;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_139: Tstd_Tuple2_c93ae201;
v_139 = __f0;
r_140 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_139.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_141 = r_140;
}
_ => {
let mut t_53: Arc<String>;
t_53 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k9d07a436();
r_141 = k_strata_kernel_json_de_invalid_04f8b46e_u(t_50.f_1, t_53);
}
}
}
r_1168 = r_141;
return r_1168;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o30(mut v_627: Tstd_Map_3e2222ea) -> Tstrata_types_Result_da31d824 {
let mut t_628: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_629: Arc<String>;
let mut t_630: Tstd_Option_3ee93bd4;
let mut r_633: Tstd_Option_f2e77094;
let mut x_634: Tstd_Option_f2e77094;
let mut t_635: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_636: Arc<String>;
let mut t_637: Tstd_Option_3ee93bd4;
let mut r_641: Tstd_Option_49587395;
let mut x_642: Tstd_Option_49587395;
let mut t_643: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_644: Arc<String>;
let mut t_645: Tstd_Option_3ee93bd4;
let mut r_648: Tstd_Option_f2e77094;
let mut x_649: Tstd_Option_f2e77094;
let mut t_650: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_651: Arc<String>;
let mut t_652: Tstd_Option_3ee93bd4;
let mut r_656: Tstd_Option_ac79e080;
let mut x_657: Tstd_Option_ac79e080;
let mut x_658: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_665: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_666: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_673: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_674: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_681: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_682: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_689: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_690: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_691: Tstd_Option_28373926;
let mut t_692: Tstd_Option_28373926;
let mut t_694: u64;
let mut t_695: u64;
let mut r_723: Tstrata_types_Result_da31d824;
let mut r_724: Tstrata_types_Result_da31d824;
t_628 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_629 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8a1f0935();
t_630 = k_std_map_get_a108ffd7_u(t_628, v_627.clone(), t_629);
{ let __nm_s = t_630;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_633 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k4cc6dc4d();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_631: Tstrata_types_Json;
let mut t_632: Tstrata_types_Result_bf59562b;
v_631 = __f0;
t_632 = k_strata_kernel_json_de_str_172dcb3a(v_631);
r_633 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_632)) };
}
_ => {
__nm_trap();
}
}
}
x_634 = r_633;
t_635 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_636 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k86e1a9d7();
t_637 = k_std_map_get_a108ffd7_u(t_635, v_627.clone(), t_636);
{ let __nm_s = t_637;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_641 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k2d9870b2();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_638: Tstrata_types_Json;
let mut t_639: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_5712cd0c>;
let mut t_640: Tstrata_types_Result_8a61d177;
v_638 = __f0;
t_639 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_5712cd0c { k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_5712cd0c>) };
t_640 = k_strata_kernel_json_de_array_22885ad2_u(t_639, v_638);
r_641 = Tstd_Option_49587395 { v: Arc::new(__nm_Tstd_Option_49587395::C1(t_640)) };
}
_ => {
__nm_trap();
}
}
}
x_642 = r_641;
t_643 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_644 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k3ea7da0e();
t_645 = k_std_map_get_a108ffd7_u(t_643, v_627.clone(), t_644);
{ let __nm_s = t_645;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_648 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k4cc6dc4d();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_646: Tstrata_types_Json;
let mut t_647: Tstrata_types_Result_bf59562b;
v_646 = __f0;
t_647 = k_strata_kernel_json_de_str_172dcb3a(v_646);
r_648 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_647)) };
}
_ => {
__nm_trap();
}
}
}
x_649 = r_648;
t_650 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_651 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_kc81f6713();
t_652 = k_std_map_get_a108ffd7_u(t_650, v_627, t_651);
{ let __nm_s = t_652;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_656 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_kd7d20c8a();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_653: Tstrata_types_Json;
let mut t_654: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>;
let mut t_655: Tstrata_types_Result_9f986ba3;
v_653 = __f0;
t_654 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_51e0da99 { k_strata_kernel_json_de_types_Expr_5fe5a722(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>) };
t_655 = k_strata_kernel_json_de_option_2f131468_u(t_654, v_653);
r_656 = Tstd_Option_ac79e080 { v: Arc::new(__nm_Tstd_Option_ac79e080::C1(t_655)) };
}
_ => {
__nm_trap();
}
}
}
x_657 = r_656;
x_658 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_ke13254a8();
{ let __nm_s = x_634.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_665 = x_658;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_659: Tstrata_types_Result_bf59562b;
let mut r_664: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_659 = __f0.clone();
{ let __nm_s = v_659;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_664 = x_658;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_661: Arc<String>;
let mut t_662: Arc<String>;
let mut t_663: Tstd_Tuple2_c93ae201;
v_661 = __f0;
t_662 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8a1f0935();
t_663 = Tstd_Tuple2_c93ae201 { f_0: t_662, f_1: v_661 };
r_664 = { let mut __t = x_658; let __v = t_663; __nm_push("strata.kernel.json.de.types.TenantOperationStep", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_665 = r_664;
}
_ => {
__nm_trap();
}
}
}
x_666 = r_665;
{ let __nm_s = x_642.clone();
match &*__nm_s.v {
__nm_Tstd_Option_49587395::C0 => {
r_673 = x_666;
}
__nm_Tstd_Option_49587395::C1(__f0) => {
let mut v_667: Tstrata_types_Result_8a61d177;
let mut r_672: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_667 = __f0.clone();
{ let __nm_s = v_667;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8a61d177::C0(__f0) => {
r_672 = x_666;
}
__nm_Tstrata_types_Result_8a61d177::C1(__f0) => {
let mut v_669: Arc<String>;
let mut t_670: Arc<String>;
let mut t_671: Tstd_Tuple2_c93ae201;
v_669 = __f0;
t_670 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k86e1a9d7();
t_671 = Tstd_Tuple2_c93ae201 { f_0: t_670, f_1: v_669 };
r_672 = { let mut __t = x_666; let __v = t_671; __nm_push("strata.kernel.json.de.types.TenantOperationStep", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_673 = r_672;
}
_ => {
__nm_trap();
}
}
}
x_674 = r_673;
{ let __nm_s = x_649.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_681 = x_674;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_675: Tstrata_types_Result_bf59562b;
let mut r_680: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_675 = __f0.clone();
{ let __nm_s = v_675;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_680 = x_674;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_677: Arc<String>;
let mut t_678: Arc<String>;
let mut t_679: Tstd_Tuple2_c93ae201;
v_677 = __f0;
t_678 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k3ea7da0e();
t_679 = Tstd_Tuple2_c93ae201 { f_0: t_678, f_1: v_677 };
r_680 = { let mut __t = x_674; let __v = t_679; __nm_push("strata.kernel.json.de.types.TenantOperationStep", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_681 = r_680;
}
_ => {
__nm_trap();
}
}
}
x_682 = r_681;
{ let __nm_s = x_657.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac79e080::C0 => {
r_689 = x_682;
}
__nm_Tstd_Option_ac79e080::C1(__f0) => {
let mut v_683: Tstrata_types_Result_9f986ba3;
let mut r_688: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_683 = __f0.clone();
{ let __nm_s = v_683;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
r_688 = x_682;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
let mut v_685: Arc<String>;
let mut t_686: Arc<String>;
let mut t_687: Tstd_Tuple2_c93ae201;
v_685 = __f0;
t_686 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_kc81f6713();
t_687 = Tstd_Tuple2_c93ae201 { f_0: t_686, f_1: v_685 };
r_688 = { let mut __t = x_682; let __v = t_687; __nm_push("strata.kernel.json.de.types.TenantOperationStep", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_689 = r_688;
}
_ => {
__nm_trap();
}
}
}
x_690 = r_689;
t_691 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k4a4355c5();
t_692 = t_691;
t_694 = 0u64;
t_695 = (x_690.len() as u64);
'l_L_696: loop {
__nm_tick("strata.kernel.json.de.types.TenantOperationStep");
let mut t_693: Tstd_Tuple2_c93ae201;
let mut r_700: Tstd_Option_28373926;
if ((((t_694) >= (t_695)) as u8)) != 0 {
break 'l_L_696;
} else {
}
t_693 = x_690[__nm_ix(t_694)].clone();
{ let __nm_s = t_692.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_700 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_693)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_697: Tstd_Tuple2_c93ae201;
let mut t_698: u8;
let mut r_699: Tstd_Option_28373926;
v_697 = __f0.clone();
t_698 = __nm_slt(&*{t_693.f_0.clone()}, &*{v_697.f_0});
if (t_698) != 0 {
r_699 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_693)) };
} else {
r_699 = t_692;
}
r_700 = r_699;
}
_ => {
__nm_trap();
}
}
}
t_692 = r_700;
t_694 = (t_694).wrapping_add(1u64);
}
{ let __nm_s = t_692;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
r_723 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o31(x_634, x_642, x_649, x_657);
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_722: Tstd_Tuple2_c93ae201;
v_722 = __f0;
r_723 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_722.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_724 = r_723;
return r_724;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o31(mut x_634: Tstd_Option_f2e77094, mut x_642: Tstd_Option_49587395, mut x_649: Tstd_Option_f2e77094, mut x_657: Tstd_Option_ac79e080) -> Tstrata_types_Result_da31d824 {
let mut r_702: Tstrata_types_Result_bf59562b;
let mut r_721: Tstrata_types_Result_da31d824;
let mut r_723: Tstrata_types_Result_da31d824;
{ let __nm_s = x_634;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_702 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k2a3ce5dd();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_701: Tstrata_types_Result_bf59562b;
v_701 = __f0;
r_702 = v_701;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_702;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_703: Arc<String>;
let mut r_705: Tstrata_types_Result_8a61d177;
let mut r_719: Tstrata_types_Result_da31d824;
v_703 = __f0;
{ let __nm_s = x_642;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_49587395::C0 => {
r_705 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k6bebb93c();
}
__nm_Tstd_Option_49587395::C1(__f0) => {
let mut v_704: Tstrata_types_Result_8a61d177;
v_704 = __f0;
r_705 = v_704;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_705;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8a61d177::C0(__f0) => {
let mut v_706: Arc<Vec<Tstrata_types_TenantOperationLeg>>;
let mut r_708: Tstrata_types_Result_bf59562b;
let mut r_717: Tstrata_types_Result_da31d824;
v_706 = __f0;
{ let __nm_s = x_649;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_708 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k7d71c81e();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_707: Tstrata_types_Result_bf59562b;
v_707 = __f0;
r_708 = v_707;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_708;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_709: Arc<String>;
let mut r_711: Tstrata_types_Result_9f986ba3;
let mut r_715: Tstrata_types_Result_da31d824;
v_709 = __f0;
{ let __nm_s = x_657;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac79e080::C0 => {
r_711 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k7ae618d1();
}
__nm_Tstd_Option_ac79e080::C1(__f0) => {
let mut v_710: Tstrata_types_Result_9f986ba3;
v_710 = __f0;
r_711 = v_710;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_711;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
let mut v_712: Tstd_Option_28e54c83;
let mut t_713: Tstrata_types_TenantOperationStep;
v_712 = __f0;
t_713 = Tstrata_types_TenantOperationStep { v: Arc::new(__nm_Tstrata_types_TenantOperationStep::C5(v_703, v_706, v_709, v_712)) };
r_715 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C0(t_713)) };
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
let mut v_714: Arc<String>;
v_714 = __f0;
r_715 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_714)) };
}
_ => {
__nm_trap();
}
}
}
r_717 = r_715;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_716: Arc<String>;
v_716 = __f0;
r_717 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_716)) };
}
_ => {
__nm_trap();
}
}
}
r_719 = r_717;
}
__nm_Tstrata_types_Result_8a61d177::C1(__f0) => {
let mut v_718: Arc<String>;
v_718 = __f0;
r_719 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_718)) };
}
_ => {
__nm_trap();
}
}
}
r_721 = r_719;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_720: Arc<String>;
v_720 = __f0;
r_721 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_720)) };
}
_ => {
__nm_trap();
}
}
}
r_723 = r_721;
return r_723;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o32(mut t_50: Tstd_Tuple2_10f8778a) -> Tstrata_types_Result_da31d824 {
let mut t_725: Arc<String>;
let mut t_726: u8;
let mut r_1162: Tstrata_types_Result_da31d824;
let mut r_1163: Tstrata_types_Result_da31d824;
t_725 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_kc25bbca3();
t_726 = __nm_seq(&*{t_50.f_0.clone()}, &*{t_725});
if (t_726) != 0 {
r_1162 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o33(t_50);
} else {
r_1162 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o36(t_50);
}
r_1163 = r_1162;
return r_1163;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o33(mut t_50: Tstd_Tuple2_10f8778a) -> Tstrata_types_Result_da31d824 {
let mut r_831: Tstrata_types_Result_da31d824;
let mut r_1162: Tstrata_types_Result_da31d824;
{ let __nm_s = t_50.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_736: Tstd_Map_3e2222ea;
v_736 = __f0.clone();
r_831 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o34(v_736);
}
_ => {
let mut t_727: Arc<String>;
t_727 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k9d07a436();
r_831 = k_strata_kernel_json_de_invalid_04f8b46e_u(t_50.f_1, t_727);
}
}
}
r_1162 = r_831;
return r_1162;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o34(mut v_736: Tstd_Map_3e2222ea) -> Tstrata_types_Result_da31d824 {
let mut t_737: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_738: Arc<String>;
let mut t_739: Tstd_Option_3ee93bd4;
let mut r_742: Tstd_Option_f2e77094;
let mut x_743: Tstd_Option_f2e77094;
let mut t_744: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_745: Arc<String>;
let mut t_746: Tstd_Option_3ee93bd4;
let mut r_749: Tstd_Option_f2e77094;
let mut x_750: Tstd_Option_f2e77094;
let mut t_751: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_752: Arc<String>;
let mut t_753: Tstd_Option_3ee93bd4;
let mut r_756: Tstd_Option_3f3ebfd3;
let mut x_757: Tstd_Option_3f3ebfd3;
let mut t_758: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_759: Arc<String>;
let mut t_760: Tstd_Option_3ee93bd4;
let mut r_763: Tstd_Option_f2e77094;
let mut x_764: Tstd_Option_f2e77094;
let mut x_765: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_772: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_773: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_780: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_781: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_788: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_789: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_796: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_797: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_798: Tstd_Option_28373926;
let mut t_799: Tstd_Option_28373926;
let mut t_801: u64;
let mut t_802: u64;
let mut r_830: Tstrata_types_Result_da31d824;
let mut r_831: Tstrata_types_Result_da31d824;
t_737 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_738 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8a1f0935();
t_739 = k_std_map_get_a108ffd7_u(t_737, v_736.clone(), t_738);
{ let __nm_s = t_739;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_742 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k4cc6dc4d();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_740: Tstrata_types_Json;
let mut t_741: Tstrata_types_Result_bf59562b;
v_740 = __f0;
t_741 = k_strata_kernel_json_de_str_172dcb3a(v_740);
r_742 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_741)) };
}
_ => {
__nm_trap();
}
}
}
x_743 = r_742;
t_744 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_745 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_kbbb6ce63();
t_746 = k_std_map_get_a108ffd7_u(t_744, v_736.clone(), t_745);
{ let __nm_s = t_746;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_749 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k4cc6dc4d();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_747: Tstrata_types_Json;
let mut t_748: Tstrata_types_Result_bf59562b;
v_747 = __f0;
t_748 = k_strata_kernel_json_de_str_172dcb3a(v_747);
r_749 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_748)) };
}
_ => {
__nm_trap();
}
}
}
x_750 = r_749;
t_751 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_752 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_kc81f6713();
t_753 = k_std_map_get_a108ffd7_u(t_751, v_736.clone(), t_752);
{ let __nm_s = t_753;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_756 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k328166f7();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_754: Tstrata_types_Json;
let mut t_755: Tstrata_types_Result_51e0da99;
v_754 = __f0;
t_755 = k_strata_kernel_json_de_types_Expr_5fe5a722(v_754);
r_756 = Tstd_Option_3f3ebfd3 { v: Arc::new(__nm_Tstd_Option_3f3ebfd3::C1(t_755)) };
}
_ => {
__nm_trap();
}
}
}
x_757 = r_756;
t_758 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_759 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k3ea7da0e();
t_760 = k_std_map_get_a108ffd7_u(t_758, v_736, t_759);
{ let __nm_s = t_760;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_763 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k4cc6dc4d();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_761: Tstrata_types_Json;
let mut t_762: Tstrata_types_Result_bf59562b;
v_761 = __f0;
t_762 = k_strata_kernel_json_de_str_172dcb3a(v_761);
r_763 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_762)) };
}
_ => {
__nm_trap();
}
}
}
x_764 = r_763;
x_765 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_ke13254a8();
{ let __nm_s = x_743.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_772 = x_765;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_766: Tstrata_types_Result_bf59562b;
let mut r_771: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_766 = __f0.clone();
{ let __nm_s = v_766;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_771 = x_765;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_768: Arc<String>;
let mut t_769: Arc<String>;
let mut t_770: Tstd_Tuple2_c93ae201;
v_768 = __f0;
t_769 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8a1f0935();
t_770 = Tstd_Tuple2_c93ae201 { f_0: t_769, f_1: v_768 };
r_771 = { let mut __t = x_765; let __v = t_770; __nm_push("strata.kernel.json.de.types.TenantOperationStep", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_772 = r_771;
}
_ => {
__nm_trap();
}
}
}
x_773 = r_772;
{ let __nm_s = x_750.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_780 = x_773;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_774: Tstrata_types_Result_bf59562b;
let mut r_779: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_774 = __f0.clone();
{ let __nm_s = v_774;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_779 = x_773;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_776: Arc<String>;
let mut t_777: Arc<String>;
let mut t_778: Tstd_Tuple2_c93ae201;
v_776 = __f0;
t_777 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_kbbb6ce63();
t_778 = Tstd_Tuple2_c93ae201 { f_0: t_777, f_1: v_776 };
r_779 = { let mut __t = x_773; let __v = t_778; __nm_push("strata.kernel.json.de.types.TenantOperationStep", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_780 = r_779;
}
_ => {
__nm_trap();
}
}
}
x_781 = r_780;
{ let __nm_s = x_757.clone();
match &*__nm_s.v {
__nm_Tstd_Option_3f3ebfd3::C0 => {
r_788 = x_781;
}
__nm_Tstd_Option_3f3ebfd3::C1(__f0) => {
let mut v_782: Tstrata_types_Result_51e0da99;
let mut r_787: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_782 = __f0.clone();
{ let __nm_s = v_782;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
r_787 = x_781;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_784: Arc<String>;
let mut t_785: Arc<String>;
let mut t_786: Tstd_Tuple2_c93ae201;
v_784 = __f0;
t_785 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_kc81f6713();
t_786 = Tstd_Tuple2_c93ae201 { f_0: t_785, f_1: v_784 };
r_787 = { let mut __t = x_781; let __v = t_786; __nm_push("strata.kernel.json.de.types.TenantOperationStep", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_788 = r_787;
}
_ => {
__nm_trap();
}
}
}
x_789 = r_788;
{ let __nm_s = x_764.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_796 = x_789;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_790: Tstrata_types_Result_bf59562b;
let mut r_795: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_790 = __f0.clone();
{ let __nm_s = v_790;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_795 = x_789;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_792: Arc<String>;
let mut t_793: Arc<String>;
let mut t_794: Tstd_Tuple2_c93ae201;
v_792 = __f0;
t_793 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k3ea7da0e();
t_794 = Tstd_Tuple2_c93ae201 { f_0: t_793, f_1: v_792 };
r_795 = { let mut __t = x_789; let __v = t_794; __nm_push("strata.kernel.json.de.types.TenantOperationStep", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_796 = r_795;
}
_ => {
__nm_trap();
}
}
}
x_797 = r_796;
t_798 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k4a4355c5();
t_799 = t_798;
t_801 = 0u64;
t_802 = (x_797.len() as u64);
'l_L_803: loop {
__nm_tick("strata.kernel.json.de.types.TenantOperationStep");
let mut t_800: Tstd_Tuple2_c93ae201;
let mut r_807: Tstd_Option_28373926;
if ((((t_801) >= (t_802)) as u8)) != 0 {
break 'l_L_803;
} else {
}
t_800 = x_797[__nm_ix(t_801)].clone();
{ let __nm_s = t_799.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_807 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_800)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_804: Tstd_Tuple2_c93ae201;
let mut t_805: u8;
let mut r_806: Tstd_Option_28373926;
v_804 = __f0.clone();
t_805 = __nm_slt(&*{t_800.f_0.clone()}, &*{v_804.f_0});
if (t_805) != 0 {
r_806 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_800)) };
} else {
r_806 = t_799;
}
r_807 = r_806;
}
_ => {
__nm_trap();
}
}
}
t_799 = r_807;
t_801 = (t_801).wrapping_add(1u64);
}
{ let __nm_s = t_799;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
r_830 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o35(x_743, x_750, x_757, x_764);
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_829: Tstd_Tuple2_c93ae201;
v_829 = __f0;
r_830 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_829.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_831 = r_830;
return r_831;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o35(mut x_743: Tstd_Option_f2e77094, mut x_750: Tstd_Option_f2e77094, mut x_757: Tstd_Option_3f3ebfd3, mut x_764: Tstd_Option_f2e77094) -> Tstrata_types_Result_da31d824 {
let mut r_809: Tstrata_types_Result_bf59562b;
let mut r_828: Tstrata_types_Result_da31d824;
let mut r_830: Tstrata_types_Result_da31d824;
{ let __nm_s = x_743;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_809 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k2a3ce5dd();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_808: Tstrata_types_Result_bf59562b;
v_808 = __f0;
r_809 = v_808;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_809;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_810: Arc<String>;
let mut r_812: Tstrata_types_Result_bf59562b;
let mut r_826: Tstrata_types_Result_da31d824;
v_810 = __f0;
{ let __nm_s = x_750;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_812 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k9ea60bb1();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_811: Tstrata_types_Result_bf59562b;
v_811 = __f0;
r_812 = v_811;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_812;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_813: Arc<String>;
let mut r_815: Tstrata_types_Result_51e0da99;
let mut r_824: Tstrata_types_Result_da31d824;
v_813 = __f0;
{ let __nm_s = x_757;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3f3ebfd3::C0 => {
r_815 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k86510a42();
}
__nm_Tstd_Option_3f3ebfd3::C1(__f0) => {
let mut v_814: Tstrata_types_Result_51e0da99;
v_814 = __f0;
r_815 = v_814;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_815;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_816: Tstrata_types_Expr;
let mut r_818: Tstrata_types_Result_bf59562b;
let mut r_822: Tstrata_types_Result_da31d824;
v_816 = __f0;
{ let __nm_s = x_764;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_818 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k7d71c81e();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_817: Tstrata_types_Result_bf59562b;
v_817 = __f0;
r_818 = v_817;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_818;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_819: Arc<String>;
let mut t_820: Tstrata_types_TenantOperationStep;
v_819 = __f0;
t_820 = Tstrata_types_TenantOperationStep { v: Arc::new(__nm_Tstrata_types_TenantOperationStep::C6(v_810, v_813, v_816, v_819)) };
r_822 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C0(t_820)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_821: Arc<String>;
v_821 = __f0;
r_822 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_821)) };
}
_ => {
__nm_trap();
}
}
}
r_824 = r_822;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_823: Arc<String>;
v_823 = __f0;
r_824 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_823)) };
}
_ => {
__nm_trap();
}
}
}
r_826 = r_824;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_825: Arc<String>;
v_825 = __f0;
r_826 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_825)) };
}
_ => {
__nm_trap();
}
}
}
r_828 = r_826;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_827: Arc<String>;
v_827 = __f0;
r_828 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_827)) };
}
_ => {
__nm_trap();
}
}
}
r_830 = r_828;
return r_830;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o36(mut t_50: Tstd_Tuple2_10f8778a) -> Tstrata_types_Result_da31d824 {
let mut t_832: Arc<String>;
let mut t_833: u8;
let mut r_1161: Tstrata_types_Result_da31d824;
let mut r_1162: Tstrata_types_Result_da31d824;
t_832 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k308190ff();
t_833 = __nm_seq(&*{t_50.f_0.clone()}, &*{t_832});
if (t_833) != 0 {
r_1161 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o37(t_50);
} else {
r_1161 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o40(t_50);
}
r_1162 = r_1161;
return r_1162;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o37(mut t_50: Tstd_Tuple2_10f8778a) -> Tstrata_types_Result_da31d824 {
let mut r_938: Tstrata_types_Result_da31d824;
let mut r_1161: Tstrata_types_Result_da31d824;
{ let __nm_s = t_50.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_843: Tstd_Map_3e2222ea;
v_843 = __f0.clone();
r_938 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o38(v_843);
}
_ => {
let mut t_834: Arc<String>;
t_834 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k9d07a436();
r_938 = k_strata_kernel_json_de_invalid_04f8b46e_u(t_50.f_1, t_834);
}
}
}
r_1161 = r_938;
return r_1161;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o38(mut v_843: Tstd_Map_3e2222ea) -> Tstrata_types_Result_da31d824 {
let mut t_844: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_845: Arc<String>;
let mut t_846: Tstd_Option_3ee93bd4;
let mut r_849: Tstd_Option_f2e77094;
let mut x_850: Tstd_Option_f2e77094;
let mut t_851: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_852: Arc<String>;
let mut t_853: Tstd_Option_3ee93bd4;
let mut r_856: Tstd_Option_6287af5a;
let mut x_857: Tstd_Option_6287af5a;
let mut t_858: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_859: Arc<String>;
let mut t_860: Tstd_Option_3ee93bd4;
let mut r_863: Tstd_Option_3f3ebfd3;
let mut x_864: Tstd_Option_3f3ebfd3;
let mut t_865: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_866: Arc<String>;
let mut t_867: Tstd_Option_3ee93bd4;
let mut r_870: Tstd_Option_f2e77094;
let mut x_871: Tstd_Option_f2e77094;
let mut x_872: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_879: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_880: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_887: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_888: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_895: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_896: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_903: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_904: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_905: Tstd_Option_28373926;
let mut t_906: Tstd_Option_28373926;
let mut t_908: u64;
let mut t_909: u64;
let mut r_937: Tstrata_types_Result_da31d824;
let mut r_938: Tstrata_types_Result_da31d824;
t_844 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_845 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8a1f0935();
t_846 = k_std_map_get_a108ffd7_u(t_844, v_843.clone(), t_845);
{ let __nm_s = t_846;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_849 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k4cc6dc4d();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_847: Tstrata_types_Json;
let mut t_848: Tstrata_types_Result_bf59562b;
v_847 = __f0;
t_848 = k_strata_kernel_json_de_str_172dcb3a(v_847);
r_849 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_848)) };
}
_ => {
__nm_trap();
}
}
}
x_850 = r_849;
t_851 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_852 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k32566589();
t_853 = k_std_map_get_a108ffd7_u(t_851, v_843.clone(), t_852);
{ let __nm_s = t_853;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_856 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_kf7710b81();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_854: Tstrata_types_Json;
let mut t_855: Tstrata_types_Result_b458f903;
v_854 = __f0;
t_855 = k_strata_kernel_json_de_types_ObjectTypeId_8f337c83(v_854);
r_856 = Tstd_Option_6287af5a { v: Arc::new(__nm_Tstd_Option_6287af5a::C1(t_855)) };
}
_ => {
__nm_trap();
}
}
}
x_857 = r_856;
t_858 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_859 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8b0afe1e();
t_860 = k_std_map_get_a108ffd7_u(t_858, v_843.clone(), t_859);
{ let __nm_s = t_860;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_863 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k328166f7();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_861: Tstrata_types_Json;
let mut t_862: Tstrata_types_Result_51e0da99;
v_861 = __f0;
t_862 = k_strata_kernel_json_de_types_Expr_5fe5a722(v_861);
r_863 = Tstd_Option_3f3ebfd3 { v: Arc::new(__nm_Tstd_Option_3f3ebfd3::C1(t_862)) };
}
_ => {
__nm_trap();
}
}
}
x_864 = r_863;
t_865 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_866 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_kd55d1b11();
t_867 = k_std_map_get_a108ffd7_u(t_865, v_843, t_866);
{ let __nm_s = t_867;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_870 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k4cc6dc4d();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_868: Tstrata_types_Json;
let mut t_869: Tstrata_types_Result_bf59562b;
v_868 = __f0;
t_869 = k_strata_kernel_json_de_str_172dcb3a(v_868);
r_870 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_869)) };
}
_ => {
__nm_trap();
}
}
}
x_871 = r_870;
x_872 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_ke13254a8();
{ let __nm_s = x_850.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_879 = x_872;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_873: Tstrata_types_Result_bf59562b;
let mut r_878: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_873 = __f0.clone();
{ let __nm_s = v_873;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_878 = x_872;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_875: Arc<String>;
let mut t_876: Arc<String>;
let mut t_877: Tstd_Tuple2_c93ae201;
v_875 = __f0;
t_876 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8a1f0935();
t_877 = Tstd_Tuple2_c93ae201 { f_0: t_876, f_1: v_875 };
r_878 = { let mut __t = x_872; let __v = t_877; __nm_push("strata.kernel.json.de.types.TenantOperationStep", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_879 = r_878;
}
_ => {
__nm_trap();
}
}
}
x_880 = r_879;
{ let __nm_s = x_857.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6287af5a::C0 => {
r_887 = x_880;
}
__nm_Tstd_Option_6287af5a::C1(__f0) => {
let mut v_881: Tstrata_types_Result_b458f903;
let mut r_886: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_881 = __f0.clone();
{ let __nm_s = v_881;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
r_886 = x_880;
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_883: Arc<String>;
let mut t_884: Arc<String>;
let mut t_885: Tstd_Tuple2_c93ae201;
v_883 = __f0;
t_884 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k32566589();
t_885 = Tstd_Tuple2_c93ae201 { f_0: t_884, f_1: v_883 };
r_886 = { let mut __t = x_880; let __v = t_885; __nm_push("strata.kernel.json.de.types.TenantOperationStep", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_887 = r_886;
}
_ => {
__nm_trap();
}
}
}
x_888 = r_887;
{ let __nm_s = x_864.clone();
match &*__nm_s.v {
__nm_Tstd_Option_3f3ebfd3::C0 => {
r_895 = x_888;
}
__nm_Tstd_Option_3f3ebfd3::C1(__f0) => {
let mut v_889: Tstrata_types_Result_51e0da99;
let mut r_894: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_889 = __f0.clone();
{ let __nm_s = v_889;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
r_894 = x_888;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_891: Arc<String>;
let mut t_892: Arc<String>;
let mut t_893: Tstd_Tuple2_c93ae201;
v_891 = __f0;
t_892 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8b0afe1e();
t_893 = Tstd_Tuple2_c93ae201 { f_0: t_892, f_1: v_891 };
r_894 = { let mut __t = x_888; let __v = t_893; __nm_push("strata.kernel.json.de.types.TenantOperationStep", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_895 = r_894;
}
_ => {
__nm_trap();
}
}
}
x_896 = r_895;
{ let __nm_s = x_871.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_903 = x_896;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_897: Tstrata_types_Result_bf59562b;
let mut r_902: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_897 = __f0.clone();
{ let __nm_s = v_897;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_902 = x_896;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_899: Arc<String>;
let mut t_900: Arc<String>;
let mut t_901: Tstd_Tuple2_c93ae201;
v_899 = __f0;
t_900 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_kd55d1b11();
t_901 = Tstd_Tuple2_c93ae201 { f_0: t_900, f_1: v_899 };
r_902 = { let mut __t = x_896; let __v = t_901; __nm_push("strata.kernel.json.de.types.TenantOperationStep", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_903 = r_902;
}
_ => {
__nm_trap();
}
}
}
x_904 = r_903;
t_905 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k4a4355c5();
t_906 = t_905;
t_908 = 0u64;
t_909 = (x_904.len() as u64);
'l_L_910: loop {
__nm_tick("strata.kernel.json.de.types.TenantOperationStep");
let mut t_907: Tstd_Tuple2_c93ae201;
let mut r_914: Tstd_Option_28373926;
if ((((t_908) >= (t_909)) as u8)) != 0 {
break 'l_L_910;
} else {
}
t_907 = x_904[__nm_ix(t_908)].clone();
{ let __nm_s = t_906.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_914 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_907)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_911: Tstd_Tuple2_c93ae201;
let mut t_912: u8;
let mut r_913: Tstd_Option_28373926;
v_911 = __f0.clone();
t_912 = __nm_slt(&*{t_907.f_0.clone()}, &*{v_911.f_0});
if (t_912) != 0 {
r_913 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_907)) };
} else {
r_913 = t_906;
}
r_914 = r_913;
}
_ => {
__nm_trap();
}
}
}
t_906 = r_914;
t_908 = (t_908).wrapping_add(1u64);
}
{ let __nm_s = t_906;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
r_937 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o39(x_850, x_857, x_864, x_871);
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_936: Tstd_Tuple2_c93ae201;
v_936 = __f0;
r_937 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_936.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_938 = r_937;
return r_938;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o39(mut x_850: Tstd_Option_f2e77094, mut x_857: Tstd_Option_6287af5a, mut x_864: Tstd_Option_3f3ebfd3, mut x_871: Tstd_Option_f2e77094) -> Tstrata_types_Result_da31d824 {
let mut r_916: Tstrata_types_Result_bf59562b;
let mut r_935: Tstrata_types_Result_da31d824;
let mut r_937: Tstrata_types_Result_da31d824;
{ let __nm_s = x_850;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_916 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k2a3ce5dd();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_915: Tstrata_types_Result_bf59562b;
v_915 = __f0;
r_916 = v_915;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_916;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_917: Arc<String>;
let mut r_919: Tstrata_types_Result_b458f903;
let mut r_933: Tstrata_types_Result_da31d824;
v_917 = __f0;
{ let __nm_s = x_857;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6287af5a::C0 => {
r_919 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k53f0a7f1();
}
__nm_Tstd_Option_6287af5a::C1(__f0) => {
let mut v_918: Tstrata_types_Result_b458f903;
v_918 = __f0;
r_919 = v_918;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_919;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
let mut v_920: Tstrata_types_ObjectTypeId;
let mut r_922: Tstrata_types_Result_51e0da99;
let mut r_931: Tstrata_types_Result_da31d824;
v_920 = __f0;
{ let __nm_s = x_864;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3f3ebfd3::C0 => {
r_922 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_kc8468e65();
}
__nm_Tstd_Option_3f3ebfd3::C1(__f0) => {
let mut v_921: Tstrata_types_Result_51e0da99;
v_921 = __f0;
r_922 = v_921;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_922;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_923: Tstrata_types_Expr;
let mut r_925: Tstrata_types_Result_bf59562b;
let mut r_929: Tstrata_types_Result_da31d824;
v_923 = __f0;
{ let __nm_s = x_871;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_925 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k02cdbe52();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_924: Tstrata_types_Result_bf59562b;
v_924 = __f0;
r_925 = v_924;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_925;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_926: Arc<String>;
let mut t_927: Tstrata_types_TenantOperationStep;
v_926 = __f0;
t_927 = Tstrata_types_TenantOperationStep { v: Arc::new(__nm_Tstrata_types_TenantOperationStep::C7(v_917, v_920, v_923, v_926)) };
r_929 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C0(t_927)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_928: Arc<String>;
v_928 = __f0;
r_929 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_928)) };
}
_ => {
__nm_trap();
}
}
}
r_931 = r_929;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_930: Arc<String>;
v_930 = __f0;
r_931 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_930)) };
}
_ => {
__nm_trap();
}
}
}
r_933 = r_931;
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_932: Arc<String>;
v_932 = __f0;
r_933 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_932)) };
}
_ => {
__nm_trap();
}
}
}
r_935 = r_933;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_934: Arc<String>;
v_934 = __f0;
r_935 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_934)) };
}
_ => {
__nm_trap();
}
}
}
r_937 = r_935;
return r_937;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o4(mut t_50: Tstd_Tuple2_10f8778a) -> Tstrata_types_Result_da31d824 {
let mut t_142: Arc<String>;
let mut t_143: u8;
let mut r_1167: Tstrata_types_Result_da31d824;
let mut r_1168: Tstrata_types_Result_da31d824;
t_142 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k9f44649b();
t_143 = __nm_seq(&*{t_50.f_0.clone()}, &*{t_142});
if (t_143) != 0 {
r_1167 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o5(t_50);
} else {
r_1167 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o8(t_50);
}
r_1168 = r_1167;
return r_1168;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o40(mut t_50: Tstd_Tuple2_10f8778a) -> Tstrata_types_Result_da31d824 {
let mut t_939: Arc<String>;
let mut t_940: u8;
let mut r_1160: Tstrata_types_Result_da31d824;
let mut r_1161: Tstrata_types_Result_da31d824;
t_939 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_ke4eda6a8();
t_940 = __nm_seq(&*{t_50.f_0.clone()}, &*{t_939});
if (t_940) != 0 {
r_1160 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o41(t_50);
} else {
r_1160 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o44(t_50);
}
r_1161 = r_1160;
return r_1161;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o41(mut t_50: Tstd_Tuple2_10f8778a) -> Tstrata_types_Result_da31d824 {
let mut r_1047: Tstrata_types_Result_da31d824;
let mut r_1160: Tstrata_types_Result_da31d824;
{ let __nm_s = t_50.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_950: Tstd_Map_3e2222ea;
v_950 = __f0.clone();
r_1047 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o42(v_950);
}
_ => {
let mut t_941: Arc<String>;
t_941 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k9d07a436();
r_1047 = k_strata_kernel_json_de_invalid_04f8b46e_u(t_50.f_1, t_941);
}
}
}
r_1160 = r_1047;
return r_1160;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o42(mut v_950: Tstd_Map_3e2222ea) -> Tstrata_types_Result_da31d824 {
let mut t_951: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_952: Arc<String>;
let mut t_953: Tstd_Option_3ee93bd4;
let mut r_956: Tstd_Option_f2e77094;
let mut x_957: Tstd_Option_f2e77094;
let mut t_958: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_959: Arc<String>;
let mut t_960: Tstd_Option_3ee93bd4;
let mut r_963: Tstd_Option_298bcc63;
let mut x_964: Tstd_Option_298bcc63;
let mut t_965: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_966: Arc<String>;
let mut t_967: Tstd_Option_3ee93bd4;
let mut r_971: Tstd_Option_2f576959;
let mut x_972: Tstd_Option_2f576959;
let mut t_973: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_974: Arc<String>;
let mut t_975: Tstd_Option_3ee93bd4;
let mut r_979: Tstd_Option_2f576959;
let mut x_980: Tstd_Option_2f576959;
let mut x_981: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_988: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_989: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_996: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_997: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_1004: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_1005: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_1012: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_1013: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_1014: Tstd_Option_28373926;
let mut t_1015: Tstd_Option_28373926;
let mut t_1017: u64;
let mut t_1018: u64;
let mut r_1046: Tstrata_types_Result_da31d824;
let mut r_1047: Tstrata_types_Result_da31d824;
t_951 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_952 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8a1f0935();
t_953 = k_std_map_get_a108ffd7_u(t_951, v_950.clone(), t_952);
{ let __nm_s = t_953;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_956 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k4cc6dc4d();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_954: Tstrata_types_Json;
let mut t_955: Tstrata_types_Result_bf59562b;
v_954 = __f0;
t_955 = k_strata_kernel_json_de_str_172dcb3a(v_954);
r_956 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_955)) };
}
_ => {
__nm_trap();
}
}
}
x_957 = r_956;
t_958 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_959 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_kebcd1d36();
t_960 = k_std_map_get_a108ffd7_u(t_958, v_950.clone(), t_959);
{ let __nm_s = t_960;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_963 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k36a27136();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_961: Tstrata_types_Json;
let mut t_962: Tstrata_types_Result_4d2fb1e8;
v_961 = __f0;
t_962 = k_strata_kernel_json_de_types_BranchTest_0c47b350(v_961);
r_963 = Tstd_Option_298bcc63 { v: Arc::new(__nm_Tstd_Option_298bcc63::C1(t_962)) };
}
_ => {
__nm_trap();
}
}
}
x_964 = r_963;
t_965 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_966 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k3c3447f1();
t_967 = k_std_map_get_a108ffd7_u(t_965, v_950.clone(), t_966);
{ let __nm_s = t_967;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_971 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_kb0b89f39();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_968: Tstrata_types_Json;
let mut t_969: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_da31d824>;
let mut t_970: Tstrata_types_Result_167bf30b;
v_968 = __f0;
t_969 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_da31d824 { k_strata_kernel_json_de_types_TenantOperat_40999d2d(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_da31d824>) };
t_970 = k_strata_kernel_json_de_array_8c558dc0_u(t_969, v_968);
r_971 = Tstd_Option_2f576959 { v: Arc::new(__nm_Tstd_Option_2f576959::C1(t_970)) };
}
_ => {
__nm_trap();
}
}
}
x_972 = r_971;
t_973 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_974 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_kcdbfda93();
t_975 = k_std_map_get_a108ffd7_u(t_973, v_950, t_974);
{ let __nm_s = t_975;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_979 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_kb0b89f39();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_976: Tstrata_types_Json;
let mut t_977: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_da31d824>;
let mut t_978: Tstrata_types_Result_167bf30b;
v_976 = __f0;
t_977 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_da31d824 { k_strata_kernel_json_de_types_TenantOperat_40999d2d(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_da31d824>) };
t_978 = k_strata_kernel_json_de_array_8c558dc0_u(t_977, v_976);
r_979 = Tstd_Option_2f576959 { v: Arc::new(__nm_Tstd_Option_2f576959::C1(t_978)) };
}
_ => {
__nm_trap();
}
}
}
x_980 = r_979;
x_981 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_ke13254a8();
{ let __nm_s = x_957.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_988 = x_981;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_982: Tstrata_types_Result_bf59562b;
let mut r_987: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_982 = __f0.clone();
{ let __nm_s = v_982;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_987 = x_981;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_984: Arc<String>;
let mut t_985: Arc<String>;
let mut t_986: Tstd_Tuple2_c93ae201;
v_984 = __f0;
t_985 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8a1f0935();
t_986 = Tstd_Tuple2_c93ae201 { f_0: t_985, f_1: v_984 };
r_987 = { let mut __t = x_981; let __v = t_986; __nm_push("strata.kernel.json.de.types.TenantOperationStep", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_988 = r_987;
}
_ => {
__nm_trap();
}
}
}
x_989 = r_988;
{ let __nm_s = x_964.clone();
match &*__nm_s.v {
__nm_Tstd_Option_298bcc63::C0 => {
r_996 = x_989;
}
__nm_Tstd_Option_298bcc63::C1(__f0) => {
let mut v_990: Tstrata_types_Result_4d2fb1e8;
let mut r_995: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_990 = __f0.clone();
{ let __nm_s = v_990;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_4d2fb1e8::C0(__f0) => {
r_995 = x_989;
}
__nm_Tstrata_types_Result_4d2fb1e8::C1(__f0) => {
let mut v_992: Arc<String>;
let mut t_993: Arc<String>;
let mut t_994: Tstd_Tuple2_c93ae201;
v_992 = __f0;
t_993 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_kebcd1d36();
t_994 = Tstd_Tuple2_c93ae201 { f_0: t_993, f_1: v_992 };
r_995 = { let mut __t = x_989; let __v = t_994; __nm_push("strata.kernel.json.de.types.TenantOperationStep", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_996 = r_995;
}
_ => {
__nm_trap();
}
}
}
x_997 = r_996;
{ let __nm_s = x_972.clone();
match &*__nm_s.v {
__nm_Tstd_Option_2f576959::C0 => {
r_1004 = x_997;
}
__nm_Tstd_Option_2f576959::C1(__f0) => {
let mut v_998: Tstrata_types_Result_167bf30b;
let mut r_1003: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_998 = __f0.clone();
{ let __nm_s = v_998;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_167bf30b::C0(__f0) => {
r_1003 = x_997;
}
__nm_Tstrata_types_Result_167bf30b::C1(__f0) => {
let mut v_1000: Arc<String>;
let mut t_1001: Arc<String>;
let mut t_1002: Tstd_Tuple2_c93ae201;
v_1000 = __f0;
t_1001 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k3c3447f1();
t_1002 = Tstd_Tuple2_c93ae201 { f_0: t_1001, f_1: v_1000 };
r_1003 = { let mut __t = x_997; let __v = t_1002; __nm_push("strata.kernel.json.de.types.TenantOperationStep", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_1004 = r_1003;
}
_ => {
__nm_trap();
}
}
}
x_1005 = r_1004;
{ let __nm_s = x_980.clone();
match &*__nm_s.v {
__nm_Tstd_Option_2f576959::C0 => {
r_1012 = x_1005;
}
__nm_Tstd_Option_2f576959::C1(__f0) => {
let mut v_1006: Tstrata_types_Result_167bf30b;
let mut r_1011: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_1006 = __f0.clone();
{ let __nm_s = v_1006;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_167bf30b::C0(__f0) => {
r_1011 = x_1005;
}
__nm_Tstrata_types_Result_167bf30b::C1(__f0) => {
let mut v_1008: Arc<String>;
let mut t_1009: Arc<String>;
let mut t_1010: Tstd_Tuple2_c93ae201;
v_1008 = __f0;
t_1009 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_kcdbfda93();
t_1010 = Tstd_Tuple2_c93ae201 { f_0: t_1009, f_1: v_1008 };
r_1011 = { let mut __t = x_1005; let __v = t_1010; __nm_push("strata.kernel.json.de.types.TenantOperationStep", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_1012 = r_1011;
}
_ => {
__nm_trap();
}
}
}
x_1013 = r_1012;
t_1014 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k4a4355c5();
t_1015 = t_1014;
t_1017 = 0u64;
t_1018 = (x_1013.len() as u64);
'l_L_1019: loop {
__nm_tick("strata.kernel.json.de.types.TenantOperationStep");
let mut t_1016: Tstd_Tuple2_c93ae201;
let mut r_1023: Tstd_Option_28373926;
if ((((t_1017) >= (t_1018)) as u8)) != 0 {
break 'l_L_1019;
} else {
}
t_1016 = x_1013[__nm_ix(t_1017)].clone();
{ let __nm_s = t_1015.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_1023 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_1016)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_1020: Tstd_Tuple2_c93ae201;
let mut t_1021: u8;
let mut r_1022: Tstd_Option_28373926;
v_1020 = __f0.clone();
t_1021 = __nm_slt(&*{t_1016.f_0.clone()}, &*{v_1020.f_0});
if (t_1021) != 0 {
r_1022 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_1016)) };
} else {
r_1022 = t_1015;
}
r_1023 = r_1022;
}
_ => {
__nm_trap();
}
}
}
t_1015 = r_1023;
t_1017 = (t_1017).wrapping_add(1u64);
}
{ let __nm_s = t_1015;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
r_1046 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o43(x_957, x_964, x_972, x_980);
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_1045: Tstd_Tuple2_c93ae201;
v_1045 = __f0;
r_1046 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_1045.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_1047 = r_1046;
return r_1047;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o43(mut x_957: Tstd_Option_f2e77094, mut x_964: Tstd_Option_298bcc63, mut x_972: Tstd_Option_2f576959, mut x_980: Tstd_Option_2f576959) -> Tstrata_types_Result_da31d824 {
let mut r_1025: Tstrata_types_Result_bf59562b;
let mut r_1044: Tstrata_types_Result_da31d824;
let mut r_1046: Tstrata_types_Result_da31d824;
{ let __nm_s = x_957;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_1025 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k2a3ce5dd();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_1024: Tstrata_types_Result_bf59562b;
v_1024 = __f0;
r_1025 = v_1024;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1025;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_1026: Arc<String>;
let mut r_1028: Tstrata_types_Result_4d2fb1e8;
let mut r_1042: Tstrata_types_Result_da31d824;
v_1026 = __f0;
{ let __nm_s = x_964;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_298bcc63::C0 => {
r_1028 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_kf7662173();
}
__nm_Tstd_Option_298bcc63::C1(__f0) => {
let mut v_1027: Tstrata_types_Result_4d2fb1e8;
v_1027 = __f0;
r_1028 = v_1027;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1028;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_4d2fb1e8::C0(__f0) => {
let mut v_1029: Tstrata_types_BranchTest;
let mut r_1031: Tstrata_types_Result_167bf30b;
let mut r_1040: Tstrata_types_Result_da31d824;
v_1029 = __f0;
{ let __nm_s = x_972;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2f576959::C0 => {
r_1031 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k6c8f7967();
}
__nm_Tstd_Option_2f576959::C1(__f0) => {
let mut v_1030: Tstrata_types_Result_167bf30b;
v_1030 = __f0;
r_1031 = v_1030;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1031;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_167bf30b::C0(__f0) => {
let mut v_1032: Arc<Vec<Tstrata_types_TenantOperationStep>>;
let mut r_1034: Tstrata_types_Result_167bf30b;
let mut r_1038: Tstrata_types_Result_da31d824;
v_1032 = __f0;
{ let __nm_s = x_980;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2f576959::C0 => {
r_1034 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_kda4922e0();
}
__nm_Tstd_Option_2f576959::C1(__f0) => {
let mut v_1033: Tstrata_types_Result_167bf30b;
v_1033 = __f0;
r_1034 = v_1033;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1034;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_167bf30b::C0(__f0) => {
let mut v_1035: Arc<Vec<Tstrata_types_TenantOperationStep>>;
let mut t_1036: Tstrata_types_TenantOperationStep;
v_1035 = __f0;
t_1036 = Tstrata_types_TenantOperationStep { v: Arc::new(__nm_Tstrata_types_TenantOperationStep::C8(v_1026, v_1029, v_1032, v_1035)) };
r_1038 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C0(t_1036)) };
}
__nm_Tstrata_types_Result_167bf30b::C1(__f0) => {
let mut v_1037: Arc<String>;
v_1037 = __f0;
r_1038 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_1037)) };
}
_ => {
__nm_trap();
}
}
}
r_1040 = r_1038;
}
__nm_Tstrata_types_Result_167bf30b::C1(__f0) => {
let mut v_1039: Arc<String>;
v_1039 = __f0;
r_1040 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_1039)) };
}
_ => {
__nm_trap();
}
}
}
r_1042 = r_1040;
}
__nm_Tstrata_types_Result_4d2fb1e8::C1(__f0) => {
let mut v_1041: Arc<String>;
v_1041 = __f0;
r_1042 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_1041)) };
}
_ => {
__nm_trap();
}
}
}
r_1044 = r_1042;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_1043: Arc<String>;
v_1043 = __f0;
r_1044 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_1043)) };
}
_ => {
__nm_trap();
}
}
}
r_1046 = r_1044;
return r_1046;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o44(mut t_50: Tstd_Tuple2_10f8778a) -> Tstrata_types_Result_da31d824 {
let mut t_1048: Arc<String>;
let mut t_1049: u8;
let mut r_1159: Tstrata_types_Result_da31d824;
let mut r_1160: Tstrata_types_Result_da31d824;
t_1048 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_kc279ed4a();
t_1049 = __nm_seq(&*{t_50.f_0.clone()}, &*{t_1048});
if (t_1049) != 0 {
r_1159 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o45(t_50);
} else {
let mut t_1155: Arc<String>;
let mut t_1156: Arc<String>;
let mut t_1157: Arc<String>;
let mut t_1158: Arc<String>;
t_1155 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_ka70adb59();
t_1156 = __nm_cat(t_1155, &*{t_50.f_0});
t_1157 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k749c4bdb();
t_1158 = __nm_cat(t_1156, &*{t_1157});
r_1159 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(t_1158)) };
}
r_1160 = r_1159;
return r_1160;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o45(mut t_50: Tstd_Tuple2_10f8778a) -> Tstrata_types_Result_da31d824 {
let mut r_1154: Tstrata_types_Result_da31d824;
let mut r_1159: Tstrata_types_Result_da31d824;
{ let __nm_s = t_50.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_1059: Tstd_Map_3e2222ea;
v_1059 = __f0.clone();
r_1154 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o46(v_1059);
}
_ => {
let mut t_1050: Arc<String>;
t_1050 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k9d07a436();
r_1154 = k_strata_kernel_json_de_invalid_04f8b46e_u(t_50.f_1, t_1050);
}
}
}
r_1159 = r_1154;
return r_1159;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o46(mut v_1059: Tstd_Map_3e2222ea) -> Tstrata_types_Result_da31d824 {
let mut t_1060: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1061: Arc<String>;
let mut t_1062: Tstd_Option_3ee93bd4;
let mut r_1065: Tstd_Option_f2e77094;
let mut x_1066: Tstd_Option_f2e77094;
let mut t_1067: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1068: Arc<String>;
let mut t_1069: Tstd_Option_3ee93bd4;
let mut r_1072: Tstd_Option_67bee7cd;
let mut x_1073: Tstd_Option_67bee7cd;
let mut t_1074: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1075: Arc<String>;
let mut t_1076: Tstd_Option_3ee93bd4;
let mut r_1079: Tstd_Option_2ef1eb82;
let mut x_1080: Tstd_Option_2ef1eb82;
let mut t_1081: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1082: Arc<String>;
let mut t_1083: Tstd_Option_3ee93bd4;
let mut r_1086: Tstd_Option_3f3ebfd3;
let mut x_1087: Tstd_Option_3f3ebfd3;
let mut x_1088: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_1095: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_1096: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_1103: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_1104: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_1111: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_1112: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_1119: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_1120: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_1121: Tstd_Option_28373926;
let mut t_1122: Tstd_Option_28373926;
let mut t_1124: u64;
let mut t_1125: u64;
let mut r_1153: Tstrata_types_Result_da31d824;
let mut r_1154: Tstrata_types_Result_da31d824;
t_1060 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1061 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8a1f0935();
t_1062 = k_std_map_get_a108ffd7_u(t_1060, v_1059.clone(), t_1061);
{ let __nm_s = t_1062;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_1065 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k4cc6dc4d();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_1063: Tstrata_types_Json;
let mut t_1064: Tstrata_types_Result_bf59562b;
v_1063 = __f0;
t_1064 = k_strata_kernel_json_de_str_172dcb3a(v_1063);
r_1065 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_1064)) };
}
_ => {
__nm_trap();
}
}
}
x_1066 = r_1065;
t_1067 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1068 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8712950c();
t_1069 = k_std_map_get_a108ffd7_u(t_1067, v_1059.clone(), t_1068);
{ let __nm_s = t_1069;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_1072 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8085dbd8();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_1070: Tstrata_types_Json;
let mut t_1071: Tstrata_types_Result_66e67c25;
v_1070 = __f0;
t_1071 = k_strata_kernel_json_de_types_SettingId_0c9bfdf0(v_1070);
r_1072 = Tstd_Option_67bee7cd { v: Arc::new(__nm_Tstd_Option_67bee7cd::C1(t_1071)) };
}
_ => {
__nm_trap();
}
}
}
x_1073 = r_1072;
t_1074 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1075 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k093ee54e();
t_1076 = k_std_map_get_a108ffd7_u(t_1074, v_1059.clone(), t_1075);
{ let __nm_s = t_1076;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_1079 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_kff1000c9();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_1077: Tstrata_types_Json;
let mut t_1078: Tstrata_types_Result_f2a77259;
v_1077 = __f0;
t_1078 = k_strata_kernel_json_de_types_OperationSet_ad3b9f00(v_1077);
r_1079 = Tstd_Option_2ef1eb82 { v: Arc::new(__nm_Tstd_Option_2ef1eb82::C1(t_1078)) };
}
_ => {
__nm_trap();
}
}
}
x_1080 = r_1079;
t_1081 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1082 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k6b7d0673();
t_1083 = k_std_map_get_a108ffd7_u(t_1081, v_1059, t_1082);
{ let __nm_s = t_1083;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_1086 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k328166f7();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_1084: Tstrata_types_Json;
let mut t_1085: Tstrata_types_Result_51e0da99;
v_1084 = __f0;
t_1085 = k_strata_kernel_json_de_types_Expr_5fe5a722(v_1084);
r_1086 = Tstd_Option_3f3ebfd3 { v: Arc::new(__nm_Tstd_Option_3f3ebfd3::C1(t_1085)) };
}
_ => {
__nm_trap();
}
}
}
x_1087 = r_1086;
x_1088 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_ke13254a8();
{ let __nm_s = x_1066.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_1095 = x_1088;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_1089: Tstrata_types_Result_bf59562b;
let mut r_1094: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_1089 = __f0.clone();
{ let __nm_s = v_1089;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_1094 = x_1088;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_1091: Arc<String>;
let mut t_1092: Arc<String>;
let mut t_1093: Tstd_Tuple2_c93ae201;
v_1091 = __f0;
t_1092 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8a1f0935();
t_1093 = Tstd_Tuple2_c93ae201 { f_0: t_1092, f_1: v_1091 };
r_1094 = { let mut __t = x_1088; let __v = t_1093; __nm_push("strata.kernel.json.de.types.TenantOperationStep", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_1095 = r_1094;
}
_ => {
__nm_trap();
}
}
}
x_1096 = r_1095;
{ let __nm_s = x_1073.clone();
match &*__nm_s.v {
__nm_Tstd_Option_67bee7cd::C0 => {
r_1103 = x_1096;
}
__nm_Tstd_Option_67bee7cd::C1(__f0) => {
let mut v_1097: Tstrata_types_Result_66e67c25;
let mut r_1102: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_1097 = __f0.clone();
{ let __nm_s = v_1097;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_66e67c25::C0(__f0) => {
r_1102 = x_1096;
}
__nm_Tstrata_types_Result_66e67c25::C1(__f0) => {
let mut v_1099: Arc<String>;
let mut t_1100: Arc<String>;
let mut t_1101: Tstd_Tuple2_c93ae201;
v_1099 = __f0;
t_1100 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8712950c();
t_1101 = Tstd_Tuple2_c93ae201 { f_0: t_1100, f_1: v_1099 };
r_1102 = { let mut __t = x_1096; let __v = t_1101; __nm_push("strata.kernel.json.de.types.TenantOperationStep", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_1103 = r_1102;
}
_ => {
__nm_trap();
}
}
}
x_1104 = r_1103;
{ let __nm_s = x_1080.clone();
match &*__nm_s.v {
__nm_Tstd_Option_2ef1eb82::C0 => {
r_1111 = x_1104;
}
__nm_Tstd_Option_2ef1eb82::C1(__f0) => {
let mut v_1105: Tstrata_types_Result_f2a77259;
let mut r_1110: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_1105 = __f0.clone();
{ let __nm_s = v_1105;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f2a77259::C0(__f0) => {
r_1110 = x_1104;
}
__nm_Tstrata_types_Result_f2a77259::C1(__f0) => {
let mut v_1107: Arc<String>;
let mut t_1108: Arc<String>;
let mut t_1109: Tstd_Tuple2_c93ae201;
v_1107 = __f0;
t_1108 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k093ee54e();
t_1109 = Tstd_Tuple2_c93ae201 { f_0: t_1108, f_1: v_1107 };
r_1110 = { let mut __t = x_1104; let __v = t_1109; __nm_push("strata.kernel.json.de.types.TenantOperationStep", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_1111 = r_1110;
}
_ => {
__nm_trap();
}
}
}
x_1112 = r_1111;
{ let __nm_s = x_1087.clone();
match &*__nm_s.v {
__nm_Tstd_Option_3f3ebfd3::C0 => {
r_1119 = x_1112;
}
__nm_Tstd_Option_3f3ebfd3::C1(__f0) => {
let mut v_1113: Tstrata_types_Result_51e0da99;
let mut r_1118: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_1113 = __f0.clone();
{ let __nm_s = v_1113;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
r_1118 = x_1112;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_1115: Arc<String>;
let mut t_1116: Arc<String>;
let mut t_1117: Tstd_Tuple2_c93ae201;
v_1115 = __f0;
t_1116 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k6b7d0673();
t_1117 = Tstd_Tuple2_c93ae201 { f_0: t_1116, f_1: v_1115 };
r_1118 = { let mut __t = x_1112; let __v = t_1117; __nm_push("strata.kernel.json.de.types.TenantOperationStep", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_1119 = r_1118;
}
_ => {
__nm_trap();
}
}
}
x_1120 = r_1119;
t_1121 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k4a4355c5();
t_1122 = t_1121;
t_1124 = 0u64;
t_1125 = (x_1120.len() as u64);
'l_L_1126: loop {
__nm_tick("strata.kernel.json.de.types.TenantOperationStep");
let mut t_1123: Tstd_Tuple2_c93ae201;
let mut r_1130: Tstd_Option_28373926;
if ((((t_1124) >= (t_1125)) as u8)) != 0 {
break 'l_L_1126;
} else {
}
t_1123 = x_1120[__nm_ix(t_1124)].clone();
{ let __nm_s = t_1122.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_1130 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_1123)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_1127: Tstd_Tuple2_c93ae201;
let mut t_1128: u8;
let mut r_1129: Tstd_Option_28373926;
v_1127 = __f0.clone();
t_1128 = __nm_slt(&*{t_1123.f_0.clone()}, &*{v_1127.f_0});
if (t_1128) != 0 {
r_1129 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_1123)) };
} else {
r_1129 = t_1122;
}
r_1130 = r_1129;
}
_ => {
__nm_trap();
}
}
}
t_1122 = r_1130;
t_1124 = (t_1124).wrapping_add(1u64);
}
{ let __nm_s = t_1122;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
r_1153 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o47(x_1066, x_1073, x_1080, x_1087);
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_1152: Tstd_Tuple2_c93ae201;
v_1152 = __f0;
r_1153 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_1152.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_1154 = r_1153;
return r_1154;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o47(mut x_1066: Tstd_Option_f2e77094, mut x_1073: Tstd_Option_67bee7cd, mut x_1080: Tstd_Option_2ef1eb82, mut x_1087: Tstd_Option_3f3ebfd3) -> Tstrata_types_Result_da31d824 {
let mut r_1132: Tstrata_types_Result_bf59562b;
let mut r_1151: Tstrata_types_Result_da31d824;
let mut r_1153: Tstrata_types_Result_da31d824;
{ let __nm_s = x_1066;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_1132 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k2a3ce5dd();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_1131: Tstrata_types_Result_bf59562b;
v_1131 = __f0;
r_1132 = v_1131;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1132;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_1133: Arc<String>;
let mut r_1135: Tstrata_types_Result_66e67c25;
let mut r_1149: Tstrata_types_Result_da31d824;
v_1133 = __f0;
{ let __nm_s = x_1073;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_67bee7cd::C0 => {
r_1135 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k533153d0();
}
__nm_Tstd_Option_67bee7cd::C1(__f0) => {
let mut v_1134: Tstrata_types_Result_66e67c25;
v_1134 = __f0;
r_1135 = v_1134;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1135;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_66e67c25::C0(__f0) => {
let mut v_1136: Tstrata_types_SettingId;
let mut r_1138: Tstrata_types_Result_f2a77259;
let mut r_1147: Tstrata_types_Result_da31d824;
v_1136 = __f0;
{ let __nm_s = x_1080;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2ef1eb82::C0 => {
r_1138 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_ke8395459();
}
__nm_Tstd_Option_2ef1eb82::C1(__f0) => {
let mut v_1137: Tstrata_types_Result_f2a77259;
v_1137 = __f0;
r_1138 = v_1137;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1138;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f2a77259::C0(__f0) => {
let mut v_1139: Tstrata_types_OperationSettingLevel;
let mut r_1141: Tstrata_types_Result_51e0da99;
let mut r_1145: Tstrata_types_Result_da31d824;
v_1139 = __f0;
{ let __nm_s = x_1087;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3f3ebfd3::C0 => {
r_1141 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_ka48bf00b();
}
__nm_Tstd_Option_3f3ebfd3::C1(__f0) => {
let mut v_1140: Tstrata_types_Result_51e0da99;
v_1140 = __f0;
r_1141 = v_1140;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1141;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_1142: Tstrata_types_Expr;
let mut t_1143: Tstrata_types_TenantOperationStep;
v_1142 = __f0;
t_1143 = Tstrata_types_TenantOperationStep { v: Arc::new(__nm_Tstrata_types_TenantOperationStep::C9(v_1133, v_1136, v_1139, v_1142)) };
r_1145 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C0(t_1143)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_1144: Arc<String>;
v_1144 = __f0;
r_1145 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_1144)) };
}
_ => {
__nm_trap();
}
}
}
r_1147 = r_1145;
}
__nm_Tstrata_types_Result_f2a77259::C1(__f0) => {
let mut v_1146: Arc<String>;
v_1146 = __f0;
r_1147 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_1146)) };
}
_ => {
__nm_trap();
}
}
}
r_1149 = r_1147;
}
__nm_Tstrata_types_Result_66e67c25::C1(__f0) => {
let mut v_1148: Arc<String>;
v_1148 = __f0;
r_1149 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_1148)) };
}
_ => {
__nm_trap();
}
}
}
r_1151 = r_1149;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_1150: Arc<String>;
v_1150 = __f0;
r_1151 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_1150)) };
}
_ => {
__nm_trap();
}
}
}
r_1153 = r_1151;
return r_1153;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o5(mut t_50: Tstd_Tuple2_10f8778a) -> Tstrata_types_Result_da31d824 {
let mut r_252: Tstrata_types_Result_da31d824;
let mut r_1167: Tstrata_types_Result_da31d824;
{ let __nm_s = t_50.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_153: Tstd_Map_3e2222ea;
v_153 = __f0.clone();
r_252 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o6(v_153);
}
_ => {
let mut t_144: Arc<String>;
t_144 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k9d07a436();
r_252 = k_strata_kernel_json_de_invalid_04f8b46e_u(t_50.f_1, t_144);
}
}
}
r_1167 = r_252;
return r_1167;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o6(mut v_153: Tstd_Map_3e2222ea) -> Tstrata_types_Result_da31d824 {
let mut t_154: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_155: Arc<String>;
let mut t_156: Tstd_Option_3ee93bd4;
let mut r_159: Tstd_Option_f2e77094;
let mut x_160: Tstd_Option_f2e77094;
let mut t_161: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_162: Arc<String>;
let mut t_163: Tstd_Option_3ee93bd4;
let mut r_166: Tstd_Option_6287af5a;
let mut x_167: Tstd_Option_6287af5a;
let mut t_168: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_169: Arc<String>;
let mut t_170: Tstd_Option_3ee93bd4;
let mut r_173: Tstd_Option_3f3ebfd3;
let mut x_174: Tstd_Option_3f3ebfd3;
let mut t_175: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_176: Arc<String>;
let mut t_177: Tstd_Option_3ee93bd4;
let mut r_184: Tstd_Option_a83db5d0;
let mut x_185: Tstd_Option_a83db5d0;
let mut x_186: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_193: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_194: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_201: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_202: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_209: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_210: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_217: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_218: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_219: Tstd_Option_28373926;
let mut t_220: Tstd_Option_28373926;
let mut t_222: u64;
let mut t_223: u64;
let mut r_251: Tstrata_types_Result_da31d824;
let mut r_252: Tstrata_types_Result_da31d824;
t_154 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_155 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8a1f0935();
t_156 = k_std_map_get_a108ffd7_u(t_154, v_153.clone(), t_155);
{ let __nm_s = t_156;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_159 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k4cc6dc4d();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_157: Tstrata_types_Json;
let mut t_158: Tstrata_types_Result_bf59562b;
v_157 = __f0;
t_158 = k_strata_kernel_json_de_str_172dcb3a(v_157);
r_159 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_158)) };
}
_ => {
__nm_trap();
}
}
}
x_160 = r_159;
t_161 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_162 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k32566589();
t_163 = k_std_map_get_a108ffd7_u(t_161, v_153.clone(), t_162);
{ let __nm_s = t_163;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_166 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_kf7710b81();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_164: Tstrata_types_Json;
let mut t_165: Tstrata_types_Result_b458f903;
v_164 = __f0;
t_165 = k_strata_kernel_json_de_types_ObjectTypeId_8f337c83(v_164);
r_166 = Tstd_Option_6287af5a { v: Arc::new(__nm_Tstd_Option_6287af5a::C1(t_165)) };
}
_ => {
__nm_trap();
}
}
}
x_167 = r_166;
t_168 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_169 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_kedb9ff4e();
t_170 = k_std_map_get_a108ffd7_u(t_168, v_153.clone(), t_169);
{ let __nm_s = t_170;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_173 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k328166f7();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_171: Tstrata_types_Json;
let mut t_172: Tstrata_types_Result_51e0da99;
v_171 = __f0;
t_172 = k_strata_kernel_json_de_types_Expr_5fe5a722(v_171);
r_173 = Tstd_Option_3f3ebfd3 { v: Arc::new(__nm_Tstd_Option_3f3ebfd3::C1(t_172)) };
}
_ => {
__nm_trap();
}
}
}
x_174 = r_173;
t_175 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_176 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k024e237b();
t_177 = k_std_map_get_a108ffd7_u(t_175, v_153, t_176);
{ let __nm_s = t_177;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_184 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k0534c8cd();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_178: Tstrata_types_Json;
let mut t_179: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_180: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_181: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_fda84735>;
let mut t_182: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>;
let mut t_183: Tstrata_types_Result_335fe3b6;
v_178 = __f0;
t_179 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_180 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_181 = k_strata_kernel_json_de_key_10c22a05(t_180);
t_182 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_51e0da99 { k_strata_kernel_json_de_types_Expr_5fe5a722(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>) };
t_183 = k_strata_kernel_json_de_map_394915a8_u(t_179, t_181, t_182, v_178);
r_184 = Tstd_Option_a83db5d0 { v: Arc::new(__nm_Tstd_Option_a83db5d0::C1(t_183)) };
}
_ => {
__nm_trap();
}
}
}
x_185 = r_184;
x_186 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_ke13254a8();
{ let __nm_s = x_160.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_193 = x_186;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_187: Tstrata_types_Result_bf59562b;
let mut r_192: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_187 = __f0.clone();
{ let __nm_s = v_187;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_192 = x_186;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_189: Arc<String>;
let mut t_190: Arc<String>;
let mut t_191: Tstd_Tuple2_c93ae201;
v_189 = __f0;
t_190 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8a1f0935();
t_191 = Tstd_Tuple2_c93ae201 { f_0: t_190, f_1: v_189 };
r_192 = { let mut __t = x_186; let __v = t_191; __nm_push("strata.kernel.json.de.types.TenantOperationStep", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_193 = r_192;
}
_ => {
__nm_trap();
}
}
}
x_194 = r_193;
{ let __nm_s = x_167.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6287af5a::C0 => {
r_201 = x_194;
}
__nm_Tstd_Option_6287af5a::C1(__f0) => {
let mut v_195: Tstrata_types_Result_b458f903;
let mut r_200: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_195 = __f0.clone();
{ let __nm_s = v_195;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
r_200 = x_194;
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_197: Arc<String>;
let mut t_198: Arc<String>;
let mut t_199: Tstd_Tuple2_c93ae201;
v_197 = __f0;
t_198 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k32566589();
t_199 = Tstd_Tuple2_c93ae201 { f_0: t_198, f_1: v_197 };
r_200 = { let mut __t = x_194; let __v = t_199; __nm_push("strata.kernel.json.de.types.TenantOperationStep", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_201 = r_200;
}
_ => {
__nm_trap();
}
}
}
x_202 = r_201;
{ let __nm_s = x_174.clone();
match &*__nm_s.v {
__nm_Tstd_Option_3f3ebfd3::C0 => {
r_209 = x_202;
}
__nm_Tstd_Option_3f3ebfd3::C1(__f0) => {
let mut v_203: Tstrata_types_Result_51e0da99;
let mut r_208: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_203 = __f0.clone();
{ let __nm_s = v_203;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
r_208 = x_202;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_205: Arc<String>;
let mut t_206: Arc<String>;
let mut t_207: Tstd_Tuple2_c93ae201;
v_205 = __f0;
t_206 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_kedb9ff4e();
t_207 = Tstd_Tuple2_c93ae201 { f_0: t_206, f_1: v_205 };
r_208 = { let mut __t = x_202; let __v = t_207; __nm_push("strata.kernel.json.de.types.TenantOperationStep", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_209 = r_208;
}
_ => {
__nm_trap();
}
}
}
x_210 = r_209;
{ let __nm_s = x_185.clone();
match &*__nm_s.v {
__nm_Tstd_Option_a83db5d0::C0 => {
r_217 = x_210;
}
__nm_Tstd_Option_a83db5d0::C1(__f0) => {
let mut v_211: Tstrata_types_Result_335fe3b6;
let mut r_216: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_211 = __f0.clone();
{ let __nm_s = v_211;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_335fe3b6::C0(__f0) => {
r_216 = x_210;
}
__nm_Tstrata_types_Result_335fe3b6::C1(__f0) => {
let mut v_213: Arc<String>;
let mut t_214: Arc<String>;
let mut t_215: Tstd_Tuple2_c93ae201;
v_213 = __f0;
t_214 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k024e237b();
t_215 = Tstd_Tuple2_c93ae201 { f_0: t_214, f_1: v_213 };
r_216 = { let mut __t = x_210; let __v = t_215; __nm_push("strata.kernel.json.de.types.TenantOperationStep", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_217 = r_216;
}
_ => {
__nm_trap();
}
}
}
x_218 = r_217;
t_219 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k4a4355c5();
t_220 = t_219;
t_222 = 0u64;
t_223 = (x_218.len() as u64);
'l_L_224: loop {
__nm_tick("strata.kernel.json.de.types.TenantOperationStep");
let mut t_221: Tstd_Tuple2_c93ae201;
let mut r_228: Tstd_Option_28373926;
if ((((t_222) >= (t_223)) as u8)) != 0 {
break 'l_L_224;
} else {
}
t_221 = x_218[__nm_ix(t_222)].clone();
{ let __nm_s = t_220.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_228 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_221)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_225: Tstd_Tuple2_c93ae201;
let mut t_226: u8;
let mut r_227: Tstd_Option_28373926;
v_225 = __f0.clone();
t_226 = __nm_slt(&*{t_221.f_0.clone()}, &*{v_225.f_0});
if (t_226) != 0 {
r_227 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_221)) };
} else {
r_227 = t_220;
}
r_228 = r_227;
}
_ => {
__nm_trap();
}
}
}
t_220 = r_228;
t_222 = (t_222).wrapping_add(1u64);
}
{ let __nm_s = t_220;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
r_251 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o7(x_160, x_167, x_174, x_185);
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_250: Tstd_Tuple2_c93ae201;
v_250 = __f0;
r_251 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_250.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_252 = r_251;
return r_252;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o7(mut x_160: Tstd_Option_f2e77094, mut x_167: Tstd_Option_6287af5a, mut x_174: Tstd_Option_3f3ebfd3, mut x_185: Tstd_Option_a83db5d0) -> Tstrata_types_Result_da31d824 {
let mut r_230: Tstrata_types_Result_bf59562b;
let mut r_249: Tstrata_types_Result_da31d824;
let mut r_251: Tstrata_types_Result_da31d824;
{ let __nm_s = x_160;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_230 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k2a3ce5dd();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_229: Tstrata_types_Result_bf59562b;
v_229 = __f0;
r_230 = v_229;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_230;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_231: Arc<String>;
let mut r_233: Tstrata_types_Result_b458f903;
let mut r_247: Tstrata_types_Result_da31d824;
v_231 = __f0;
{ let __nm_s = x_167;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6287af5a::C0 => {
r_233 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k53f0a7f1();
}
__nm_Tstd_Option_6287af5a::C1(__f0) => {
let mut v_232: Tstrata_types_Result_b458f903;
v_232 = __f0;
r_233 = v_232;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_233;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
let mut v_234: Tstrata_types_ObjectTypeId;
let mut r_236: Tstrata_types_Result_51e0da99;
let mut r_245: Tstrata_types_Result_da31d824;
v_234 = __f0;
{ let __nm_s = x_174;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3f3ebfd3::C0 => {
r_236 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k6931b8e4();
}
__nm_Tstd_Option_3f3ebfd3::C1(__f0) => {
let mut v_235: Tstrata_types_Result_51e0da99;
v_235 = __f0;
r_236 = v_235;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_236;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_237: Tstrata_types_Expr;
let mut r_239: Tstrata_types_Result_335fe3b6;
let mut r_243: Tstrata_types_Result_da31d824;
v_237 = __f0;
{ let __nm_s = x_185;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a83db5d0::C0 => {
r_239 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_ka0c97055();
}
__nm_Tstd_Option_a83db5d0::C1(__f0) => {
let mut v_238: Tstrata_types_Result_335fe3b6;
v_238 = __f0;
r_239 = v_238;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_239;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_335fe3b6::C0(__f0) => {
let mut v_240: Tstd_Map_43abfc77;
let mut t_241: Tstrata_types_TenantOperationStep;
v_240 = __f0;
t_241 = Tstrata_types_TenantOperationStep { v: Arc::new(__nm_Tstrata_types_TenantOperationStep::C1(v_231, v_234, v_237, v_240)) };
r_243 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C0(t_241)) };
}
__nm_Tstrata_types_Result_335fe3b6::C1(__f0) => {
let mut v_242: Arc<String>;
v_242 = __f0;
r_243 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_242)) };
}
_ => {
__nm_trap();
}
}
}
r_245 = r_243;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_244: Arc<String>;
v_244 = __f0;
r_245 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_244)) };
}
_ => {
__nm_trap();
}
}
}
r_247 = r_245;
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_246: Arc<String>;
v_246 = __f0;
r_247 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_246)) };
}
_ => {
__nm_trap();
}
}
}
r_249 = r_247;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_248: Arc<String>;
v_248 = __f0;
r_249 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_248)) };
}
_ => {
__nm_trap();
}
}
}
r_251 = r_249;
return r_251;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o8(mut t_50: Tstd_Tuple2_10f8778a) -> Tstrata_types_Result_da31d824 {
let mut t_253: Arc<String>;
let mut t_254: u8;
let mut r_1166: Tstrata_types_Result_da31d824;
let mut r_1167: Tstrata_types_Result_da31d824;
t_253 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k85c4fc81();
t_254 = __nm_seq(&*{t_50.f_0.clone()}, &*{t_253});
if (t_254) != 0 {
r_1166 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o9(t_50);
} else {
r_1166 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_o10(t_50);
}
r_1167 = r_1166;
return r_1167;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_40999d2d_o9(mut t_50: Tstd_Tuple2_10f8778a) -> Tstrata_types_Result_da31d824 {
let mut r_339: Tstrata_types_Result_da31d824;
let mut r_1166: Tstrata_types_Result_da31d824;
{ let __nm_s = t_50.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_264: Tstd_Map_3e2222ea;
let mut t_265: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_266: Arc<String>;
let mut t_267: Tstd_Option_3ee93bd4;
let mut r_270: Tstd_Option_f2e77094;
let mut x_271: Tstd_Option_f2e77094;
let mut t_272: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_273: Arc<String>;
let mut t_274: Tstd_Option_3ee93bd4;
let mut r_277: Tstd_Option_6287af5a;
let mut x_278: Tstd_Option_6287af5a;
let mut t_279: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_280: Arc<String>;
let mut t_281: Tstd_Option_3ee93bd4;
let mut r_284: Tstd_Option_3f3ebfd3;
let mut x_285: Tstd_Option_3f3ebfd3;
let mut x_286: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_293: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_294: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_301: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_302: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_309: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_310: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_311: Tstd_Option_28373926;
let mut t_312: Tstd_Option_28373926;
let mut t_314: u64;
let mut t_315: u64;
let mut r_338: Tstrata_types_Result_da31d824;
v_264 = __f0.clone();
t_265 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_266 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8a1f0935();
t_267 = k_std_map_get_a108ffd7_u(t_265, v_264.clone(), t_266);
{ let __nm_s = t_267;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_270 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k4cc6dc4d();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_268: Tstrata_types_Json;
let mut t_269: Tstrata_types_Result_bf59562b;
v_268 = __f0;
t_269 = k_strata_kernel_json_de_str_172dcb3a(v_268);
r_270 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_269)) };
}
_ => {
__nm_trap();
}
}
}
x_271 = r_270;
t_272 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_273 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k32566589();
t_274 = k_std_map_get_a108ffd7_u(t_272, v_264.clone(), t_273);
{ let __nm_s = t_274;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_277 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_kf7710b81();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_275: Tstrata_types_Json;
let mut t_276: Tstrata_types_Result_b458f903;
v_275 = __f0;
t_276 = k_strata_kernel_json_de_types_ObjectTypeId_8f337c83(v_275);
r_277 = Tstd_Option_6287af5a { v: Arc::new(__nm_Tstd_Option_6287af5a::C1(t_276)) };
}
_ => {
__nm_trap();
}
}
}
x_278 = r_277;
t_279 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_280 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_kedb9ff4e();
t_281 = k_std_map_get_a108ffd7_u(t_279, v_264, t_280);
{ let __nm_s = t_281;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_284 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k328166f7();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_282: Tstrata_types_Json;
let mut t_283: Tstrata_types_Result_51e0da99;
v_282 = __f0;
t_283 = k_strata_kernel_json_de_types_Expr_5fe5a722(v_282);
r_284 = Tstd_Option_3f3ebfd3 { v: Arc::new(__nm_Tstd_Option_3f3ebfd3::C1(t_283)) };
}
_ => {
__nm_trap();
}
}
}
x_285 = r_284;
x_286 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_ke13254a8();
{ let __nm_s = x_271.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_293 = x_286;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_287: Tstrata_types_Result_bf59562b;
let mut r_292: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_287 = __f0.clone();
{ let __nm_s = v_287;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_292 = x_286;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_289: Arc<String>;
let mut t_290: Arc<String>;
let mut t_291: Tstd_Tuple2_c93ae201;
v_289 = __f0;
t_290 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k8a1f0935();
t_291 = Tstd_Tuple2_c93ae201 { f_0: t_290, f_1: v_289 };
r_292 = { let mut __t = x_286; let __v = t_291; __nm_push("strata.kernel.json.de.types.TenantOperationStep", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_293 = r_292;
}
_ => {
__nm_trap();
}
}
}
x_294 = r_293;
{ let __nm_s = x_278.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6287af5a::C0 => {
r_301 = x_294;
}
__nm_Tstd_Option_6287af5a::C1(__f0) => {
let mut v_295: Tstrata_types_Result_b458f903;
let mut r_300: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_295 = __f0.clone();
{ let __nm_s = v_295;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
r_300 = x_294;
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_297: Arc<String>;
let mut t_298: Arc<String>;
let mut t_299: Tstd_Tuple2_c93ae201;
v_297 = __f0;
t_298 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k32566589();
t_299 = Tstd_Tuple2_c93ae201 { f_0: t_298, f_1: v_297 };
r_300 = { let mut __t = x_294; let __v = t_299; __nm_push("strata.kernel.json.de.types.TenantOperationStep", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_301 = r_300;
}
_ => {
__nm_trap();
}
}
}
x_302 = r_301;
{ let __nm_s = x_285.clone();
match &*__nm_s.v {
__nm_Tstd_Option_3f3ebfd3::C0 => {
r_309 = x_302;
}
__nm_Tstd_Option_3f3ebfd3::C1(__f0) => {
let mut v_303: Tstrata_types_Result_51e0da99;
let mut r_308: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_303 = __f0.clone();
{ let __nm_s = v_303;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
r_308 = x_302;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_305: Arc<String>;
let mut t_306: Arc<String>;
let mut t_307: Tstd_Tuple2_c93ae201;
v_305 = __f0;
t_306 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_kedb9ff4e();
t_307 = Tstd_Tuple2_c93ae201 { f_0: t_306, f_1: v_305 };
r_308 = { let mut __t = x_302; let __v = t_307; __nm_push("strata.kernel.json.de.types.TenantOperationStep", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_309 = r_308;
}
_ => {
__nm_trap();
}
}
}
x_310 = r_309;
t_311 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k4a4355c5();
t_312 = t_311;
t_314 = 0u64;
t_315 = (x_310.len() as u64);
'l_L_316: loop {
__nm_tick("strata.kernel.json.de.types.TenantOperationStep");
let mut t_313: Tstd_Tuple2_c93ae201;
let mut r_320: Tstd_Option_28373926;
if ((((t_314) >= (t_315)) as u8)) != 0 {
break 'l_L_316;
} else {
}
t_313 = x_310[__nm_ix(t_314)].clone();
{ let __nm_s = t_312.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_320 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_313)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_317: Tstd_Tuple2_c93ae201;
let mut t_318: u8;
let mut r_319: Tstd_Option_28373926;
v_317 = __f0.clone();
t_318 = __nm_slt(&*{t_313.f_0.clone()}, &*{v_317.f_0});
if (t_318) != 0 {
r_319 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_313)) };
} else {
r_319 = t_312;
}
r_320 = r_319;
}
_ => {
__nm_trap();
}
}
}
t_312 = r_320;
t_314 = (t_314).wrapping_add(1u64);
}
{ let __nm_s = t_312;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_322: Tstrata_types_Result_bf59562b;
let mut r_336: Tstrata_types_Result_da31d824;
{ let __nm_s = x_271;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_322 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k2a3ce5dd();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_321: Tstrata_types_Result_bf59562b;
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
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_323: Arc<String>;
let mut r_325: Tstrata_types_Result_b458f903;
let mut r_334: Tstrata_types_Result_da31d824;
v_323 = __f0;
{ let __nm_s = x_278;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6287af5a::C0 => {
r_325 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k53f0a7f1();
}
__nm_Tstd_Option_6287af5a::C1(__f0) => {
let mut v_324: Tstrata_types_Result_b458f903;
v_324 = __f0;
r_325 = v_324;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_325;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
let mut v_326: Tstrata_types_ObjectTypeId;
let mut r_328: Tstrata_types_Result_51e0da99;
let mut r_332: Tstrata_types_Result_da31d824;
v_326 = __f0;
{ let __nm_s = x_285;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3f3ebfd3::C0 => {
r_328 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k6931b8e4();
}
__nm_Tstd_Option_3f3ebfd3::C1(__f0) => {
let mut v_327: Tstrata_types_Result_51e0da99;
v_327 = __f0;
r_328 = v_327;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_328;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_329: Tstrata_types_Expr;
let mut t_330: Tstrata_types_TenantOperationStep;
v_329 = __f0;
t_330 = Tstrata_types_TenantOperationStep { v: Arc::new(__nm_Tstrata_types_TenantOperationStep::C2(v_323, v_326, v_329)) };
r_332 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C0(t_330)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_331: Arc<String>;
v_331 = __f0;
r_332 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_331)) };
}
_ => {
__nm_trap();
}
}
}
r_334 = r_332;
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_333: Arc<String>;
v_333 = __f0;
r_334 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_333)) };
}
_ => {
__nm_trap();
}
}
}
r_336 = r_334;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_335: Arc<String>;
v_335 = __f0;
r_336 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_335)) };
}
_ => {
__nm_trap();
}
}
}
r_338 = r_336;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_337: Tstd_Tuple2_c93ae201;
v_337 = __f0;
r_338 = Tstrata_types_Result_da31d824 { v: Arc::new(__nm_Tstrata_types_Result_da31d824::C1(v_337.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_339 = r_338;
}
_ => {
let mut t_255: Arc<String>;
t_255 = k_strata_kernel_json_de_types_TenantOperat_40999d2d_k9d07a436();
r_339 = k_strata_kernel_json_de_invalid_04f8b46e_u(t_50.f_1, t_255);
}
}
}
r_1166 = r_339;
return r_1166;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_4fc89e9d(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_cedd4f5b {
let mut r_153: Tstrata_types_Result_cedd4f5b;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_153 = k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_58: Tstd_Map_3e2222ea;
v_58 = __f0.clone();
r_153 = k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_o1(v_58);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k55d0cc98();
r_153 = k_strata_kernel_json_de_invalid_3a034c81_u(a0, t_0);
}
}
}
return r_153;
}

fn k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k0570bffc__nm_init() -> Arc<String> {
return Arc::new(String::from("error"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k0570bffc() -> Arc<String> { __nm_konst(14085348268058149770u64, "k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k0570bffc", k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k0570bffc__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k1c1b2f7f__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k1c1b2f7f() -> Arc<String> { __nm_konst(10913866174577329744u64, "k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k1c1b2f7f", k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k1c1b2f7f__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k2129f9a8__nm_init() -> Tstd_Option_f2e77094 {
return Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C0) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k2129f9a8() -> Tstd_Option_f2e77094 { __nm_konst(3512108734548477004u64, "k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k2129f9a8", k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k2129f9a8__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k27cbc2a7__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `error`")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k27cbc2a7() -> Tstrata_types_Result_bf59562b { __nm_konst(1634086183645137791u64, "k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k27cbc2a7", k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k27cbc2a7__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k2cd39e15__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("invalid length 2, expected struct TenantOperationCondition with 4 elements")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k2cd39e15() -> Tstrata_types_Result_bf59562b { __nm_konst(13627964145385462174u64, "k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k2cd39e15", k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k2cd39e15__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k55d0cc98__nm_init() -> Arc<String> {
return Arc::new(String::from("struct TenantOperationCondition"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k55d0cc98() -> Arc<String> { __nm_konst(16228554396816511329u64, "k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k55d0cc98", k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k55d0cc98__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k8aea954d__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k8aea954d() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(12309721076002719443u64, "k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k8aea954d", k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k8aea954d__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k8f83b159__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `id`")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k8f83b159() -> Tstrata_types_Result_bf59562b { __nm_konst(3592966360867269778u64, "k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k8f83b159", k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k8f83b159__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k996ae4ff__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("invalid length 0, expected struct TenantOperationCondition with 4 elements")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k996ae4ff() -> Tstrata_types_Result_bf59562b { __nm_konst(15674420867032275328u64, "k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k996ae4ff", k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k996ae4ff__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_ka0ad9877__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_ka0ad9877() -> Tstd_Option_28373926 { __nm_konst(17300543139968380550u64, "k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_ka0ad9877", k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_ka0ad9877__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_ka26f2e0c__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `message`")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_ka26f2e0c() -> Tstrata_types_Result_bf59562b { __nm_konst(1035080561836418449u64, "k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_ka26f2e0c", k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_ka26f2e0c__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_ka93139be__nm_init() -> Arc<String> {
return Arc::new(String::from("message"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_ka93139be() -> Arc<String> { __nm_konst(10879602578301522956u64, "k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_ka93139be", k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_ka93139be__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_kc2e8233a__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_kc2e8233a() -> Arc<String> { __nm_konst(4303046484013492469u64, "k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_kc2e8233a", k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_kc2e8233a__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_kc46f5dfc__nm_init() -> Arc<String> {
return Arc::new(String::from("expr"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_kc46f5dfc() -> Arc<String> { __nm_konst(6125909719028183721u64, "k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_kc46f5dfc", k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_kc46f5dfc__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_kd7406faf__nm_init() -> Tstrata_types_Result_51e0da99 {
return Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(Arc::new(String::from("missing field `expr`")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_kd7406faf() -> Tstrata_types_Result_51e0da99 { __nm_konst(16179693155776165145u64, "k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_kd7406faf", k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_kd7406faf__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_kd81a4790__nm_init() -> Tstd_Option_3f3ebfd3 {
return Tstd_Option_3f3ebfd3 { v: Arc::new(__nm_Tstd_Option_3f3ebfd3::C0) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_kd81a4790() -> Tstd_Option_3f3ebfd3 { __nm_konst(8608162939506749783u64, "k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_kd81a4790", k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_kd81a4790__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_kd9bf1316__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("invalid length 3, expected struct TenantOperationCondition with 4 elements")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_kd9bf1316() -> Tstrata_types_Result_bf59562b { __nm_konst(7135570305354610280u64, "k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_kd9bf1316", k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_kd9bf1316__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_ke67abf1a__nm_init() -> Tstrata_types_Result_51e0da99 {
return Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(Arc::new(String::from("invalid length 1, expected struct TenantOperationCondition with 4 elements")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_ke67abf1a() -> Tstrata_types_Result_51e0da99 { __nm_konst(14125792298100860176u64, "k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_ke67abf1a", k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_ke67abf1a__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_kf4326c4e__nm_init() -> Arc<String> {
return Arc::new(String::from("id"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_kf4326c4e() -> Arc<String> { __nm_konst(239451532109241382u64, "k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_kf4326c4e", k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_kf4326c4e__nm_init) }

pub fn k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_cedd4f5b {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_bf59562b;
let mut x_15: Tstrata_types_Result_bf59562b;
let mut r_57: Tstrata_types_Result_cedd4f5b;
let mut r_153: Tstrata_types_Result_cedd4f5b;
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
__nm_fail("strata.kernel.json.de.types.TenantOperationCondition", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_str_172dcb3a(t_13);
} else {
r_14 = k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k996ae4ff();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_16: Arc<String>;
let mut t_17: Big;
let mut t_18: u8;
let mut r_22: Tstrata_types_Result_51e0da99;
let mut x_23: Tstrata_types_Result_51e0da99;
let mut r_55: Tstrata_types_Result_cedd4f5b;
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
__nm_fail("strata.kernel.json.de.types.TenantOperationCondition", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_21 = v_7[__nm_ix(((__nm_btos(t_19)) as u64))].clone();
r_22 = k_strata_kernel_json_de_types_Expr_5fe5a722(t_21);
} else {
r_22 = k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_ke67abf1a();
}
x_23 = r_22;
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_24: Tstrata_types_Expr;
let mut t_25: Big;
let mut t_26: u8;
let mut r_30: Tstrata_types_Result_bf59562b;
let mut x_31: Tstrata_types_Result_bf59562b;
let mut r_53: Tstrata_types_Result_cedd4f5b;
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
__nm_fail("strata.kernel.json.de.types.TenantOperationCondition", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_29 = v_7[__nm_ix(((__nm_btos(t_27)) as u64))].clone();
r_30 = k_strata_kernel_json_de_str_172dcb3a(t_29);
} else {
r_30 = k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k2cd39e15();
}
x_31 = r_30;
{ let __nm_s = x_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_32: Arc<String>;
let mut t_33: Big;
let mut t_34: u8;
let mut r_38: Tstrata_types_Result_bf59562b;
let mut x_39: Tstrata_types_Result_bf59562b;
let mut r_51: Tstrata_types_Result_cedd4f5b;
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
__nm_fail("strata.kernel.json.de.types.TenantOperationCondition", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_37 = {v_7}[__nm_ix(((__nm_btos(t_35)) as u64))].clone();
r_38 = k_strata_kernel_json_de_str_172dcb3a(t_37);
} else {
r_38 = k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_kd9bf1316();
}
x_39 = r_38;
{ let __nm_s = x_39;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_40: Arc<String>;
let mut t_41: Big;
let mut t_42: u8;
let mut r_49: Tstrata_types_Result_cedd4f5b;
v_40 = __f0;
t_41 = Big::S(4i64);
t_42 = __nm_blt(t_41, x_8.clone());
if (t_42) != 0 {
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
t_43 = k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_kc2e8233a();
t_44 = __nm_bdec(x_8);
t_45 = __nm_cat(t_43, &*{t_44});
t_46 = k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k1c1b2f7f();
t_47 = __nm_cat(t_45, &*{t_46});
r_49 = Tstrata_types_Result_cedd4f5b { v: Arc::new(__nm_Tstrata_types_Result_cedd4f5b::C1(t_47)) };
} else {
let mut t_48: Tstrata_types_TenantOperationCondition;
t_48 = Tstrata_types_TenantOperationCondition { f_0: v_16, f_1: v_24, f_2: v_32, f_3: v_40 };
r_49 = Tstrata_types_Result_cedd4f5b { v: Arc::new(__nm_Tstrata_types_Result_cedd4f5b::C0(t_48)) };
}
r_51 = r_49;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_50: Arc<String>;
v_50 = __f0;
r_51 = Tstrata_types_Result_cedd4f5b { v: Arc::new(__nm_Tstrata_types_Result_cedd4f5b::C1(v_50)) };
}
_ => {
__nm_trap();
}
}
}
r_53 = r_51;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_52: Arc<String>;
v_52 = __f0;
r_53 = Tstrata_types_Result_cedd4f5b { v: Arc::new(__nm_Tstrata_types_Result_cedd4f5b::C1(v_52)) };
}
_ => {
__nm_trap();
}
}
}
r_55 = r_53;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_54: Arc<String>;
v_54 = __f0;
r_55 = Tstrata_types_Result_cedd4f5b { v: Arc::new(__nm_Tstrata_types_Result_cedd4f5b::C1(v_54)) };
}
_ => {
__nm_trap();
}
}
}
r_57 = r_55;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_56: Arc<String>;
v_56 = __f0;
r_57 = Tstrata_types_Result_cedd4f5b { v: Arc::new(__nm_Tstrata_types_Result_cedd4f5b::C1(v_56)) };
}
_ => {
__nm_trap();
}
}
}
r_153 = r_57;
return r_153;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_o1(mut v_58: Tstd_Map_3e2222ea) -> Tstrata_types_Result_cedd4f5b {
let mut t_59: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_60: Arc<String>;
let mut t_61: Tstd_Option_3ee93bd4;
let mut r_64: Tstd_Option_f2e77094;
let mut x_65: Tstd_Option_f2e77094;
let mut t_66: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_67: Arc<String>;
let mut t_68: Tstd_Option_3ee93bd4;
let mut r_71: Tstd_Option_3f3ebfd3;
let mut x_72: Tstd_Option_3f3ebfd3;
let mut t_73: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_74: Arc<String>;
let mut t_75: Tstd_Option_3ee93bd4;
let mut r_78: Tstd_Option_f2e77094;
let mut x_79: Tstd_Option_f2e77094;
let mut t_80: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_81: Arc<String>;
let mut t_82: Tstd_Option_3ee93bd4;
let mut r_85: Tstd_Option_f2e77094;
let mut x_86: Tstd_Option_f2e77094;
let mut x_87: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_94: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_95: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_102: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_103: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_110: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_111: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_118: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_119: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_120: Tstd_Option_28373926;
let mut t_121: Tstd_Option_28373926;
let mut t_123: u64;
let mut t_124: u64;
let mut r_152: Tstrata_types_Result_cedd4f5b;
let mut r_153: Tstrata_types_Result_cedd4f5b;
t_59 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_60 = k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_kf4326c4e();
t_61 = k_std_map_get_a108ffd7_u(t_59, v_58.clone(), t_60);
{ let __nm_s = t_61;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_64 = k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k2129f9a8();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_62: Tstrata_types_Json;
let mut t_63: Tstrata_types_Result_bf59562b;
v_62 = __f0;
t_63 = k_strata_kernel_json_de_str_172dcb3a(v_62);
r_64 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_63)) };
}
_ => {
__nm_trap();
}
}
}
x_65 = r_64;
t_66 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_67 = k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_kc46f5dfc();
t_68 = k_std_map_get_a108ffd7_u(t_66, v_58.clone(), t_67);
{ let __nm_s = t_68;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_71 = k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_kd81a4790();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_69: Tstrata_types_Json;
let mut t_70: Tstrata_types_Result_51e0da99;
v_69 = __f0;
t_70 = k_strata_kernel_json_de_types_Expr_5fe5a722(v_69);
r_71 = Tstd_Option_3f3ebfd3 { v: Arc::new(__nm_Tstd_Option_3f3ebfd3::C1(t_70)) };
}
_ => {
__nm_trap();
}
}
}
x_72 = r_71;
t_73 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_74 = k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k0570bffc();
t_75 = k_std_map_get_a108ffd7_u(t_73, v_58.clone(), t_74);
{ let __nm_s = t_75;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_78 = k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k2129f9a8();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_76: Tstrata_types_Json;
let mut t_77: Tstrata_types_Result_bf59562b;
v_76 = __f0;
t_77 = k_strata_kernel_json_de_str_172dcb3a(v_76);
r_78 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_77)) };
}
_ => {
__nm_trap();
}
}
}
x_79 = r_78;
t_80 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_81 = k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_ka93139be();
t_82 = k_std_map_get_a108ffd7_u(t_80, v_58, t_81);
{ let __nm_s = t_82;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_85 = k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k2129f9a8();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_83: Tstrata_types_Json;
let mut t_84: Tstrata_types_Result_bf59562b;
v_83 = __f0;
t_84 = k_strata_kernel_json_de_str_172dcb3a(v_83);
r_85 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_84)) };
}
_ => {
__nm_trap();
}
}
}
x_86 = r_85;
x_87 = k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k8aea954d();
{ let __nm_s = x_65.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_94 = x_87;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_88: Tstrata_types_Result_bf59562b;
let mut r_93: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_88 = __f0.clone();
{ let __nm_s = v_88;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_93 = x_87;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_90: Arc<String>;
let mut t_91: Arc<String>;
let mut t_92: Tstd_Tuple2_c93ae201;
v_90 = __f0;
t_91 = k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_kf4326c4e();
t_92 = Tstd_Tuple2_c93ae201 { f_0: t_91, f_1: v_90 };
r_93 = { let mut __t = x_87; let __v = t_92; __nm_push("strata.kernel.json.de.types.TenantOperationCondition", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_94 = r_93;
}
_ => {
__nm_trap();
}
}
}
x_95 = r_94;
{ let __nm_s = x_72.clone();
match &*__nm_s.v {
__nm_Tstd_Option_3f3ebfd3::C0 => {
r_102 = x_95;
}
__nm_Tstd_Option_3f3ebfd3::C1(__f0) => {
let mut v_96: Tstrata_types_Result_51e0da99;
let mut r_101: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_96 = __f0.clone();
{ let __nm_s = v_96;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
r_101 = x_95;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_98: Arc<String>;
let mut t_99: Arc<String>;
let mut t_100: Tstd_Tuple2_c93ae201;
v_98 = __f0;
t_99 = k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_kc46f5dfc();
t_100 = Tstd_Tuple2_c93ae201 { f_0: t_99, f_1: v_98 };
r_101 = { let mut __t = x_95; let __v = t_100; __nm_push("strata.kernel.json.de.types.TenantOperationCondition", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_102 = r_101;
}
_ => {
__nm_trap();
}
}
}
x_103 = r_102;
{ let __nm_s = x_79.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_110 = x_103;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_104: Tstrata_types_Result_bf59562b;
let mut r_109: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_104 = __f0.clone();
{ let __nm_s = v_104;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_109 = x_103;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_106: Arc<String>;
let mut t_107: Arc<String>;
let mut t_108: Tstd_Tuple2_c93ae201;
v_106 = __f0;
t_107 = k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k0570bffc();
t_108 = Tstd_Tuple2_c93ae201 { f_0: t_107, f_1: v_106 };
r_109 = { let mut __t = x_103; let __v = t_108; __nm_push("strata.kernel.json.de.types.TenantOperationCondition", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_110 = r_109;
}
_ => {
__nm_trap();
}
}
}
x_111 = r_110;
{ let __nm_s = x_86.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_118 = x_111;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_112: Tstrata_types_Result_bf59562b;
let mut r_117: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_112 = __f0.clone();
{ let __nm_s = v_112;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_117 = x_111;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_114: Arc<String>;
let mut t_115: Arc<String>;
let mut t_116: Tstd_Tuple2_c93ae201;
v_114 = __f0;
t_115 = k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_ka93139be();
t_116 = Tstd_Tuple2_c93ae201 { f_0: t_115, f_1: v_114 };
r_117 = { let mut __t = x_111; let __v = t_116; __nm_push("strata.kernel.json.de.types.TenantOperationCondition", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_118 = r_117;
}
_ => {
__nm_trap();
}
}
}
x_119 = r_118;
t_120 = k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_ka0ad9877();
t_121 = t_120;
t_123 = 0u64;
t_124 = (x_119.len() as u64);
'l_L_125: loop {
__nm_tick("strata.kernel.json.de.types.TenantOperationCondition");
let mut t_122: Tstd_Tuple2_c93ae201;
let mut r_129: Tstd_Option_28373926;
if ((((t_123) >= (t_124)) as u8)) != 0 {
break 'l_L_125;
} else {
}
t_122 = x_119[__nm_ix(t_123)].clone();
{ let __nm_s = t_121.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_129 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_122)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_126: Tstd_Tuple2_c93ae201;
let mut t_127: u8;
let mut r_128: Tstd_Option_28373926;
v_126 = __f0.clone();
t_127 = __nm_slt(&*{t_122.f_0.clone()}, &*{v_126.f_0});
if (t_127) != 0 {
r_128 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_122)) };
} else {
r_128 = t_121;
}
r_129 = r_128;
}
_ => {
__nm_trap();
}
}
}
t_121 = r_129;
t_123 = (t_123).wrapping_add(1u64);
}
{ let __nm_s = t_121;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
r_152 = k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_o2(x_65, x_72, x_79, x_86);
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_151: Tstd_Tuple2_c93ae201;
v_151 = __f0;
r_152 = Tstrata_types_Result_cedd4f5b { v: Arc::new(__nm_Tstrata_types_Result_cedd4f5b::C1(v_151.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_153 = r_152;
return r_153;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_o2(mut x_65: Tstd_Option_f2e77094, mut x_72: Tstd_Option_3f3ebfd3, mut x_79: Tstd_Option_f2e77094, mut x_86: Tstd_Option_f2e77094) -> Tstrata_types_Result_cedd4f5b {
let mut r_131: Tstrata_types_Result_bf59562b;
let mut r_150: Tstrata_types_Result_cedd4f5b;
let mut r_152: Tstrata_types_Result_cedd4f5b;
{ let __nm_s = x_65;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_131 = k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k8f83b159();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_130: Tstrata_types_Result_bf59562b;
v_130 = __f0;
r_131 = v_130;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_131;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_132: Arc<String>;
let mut r_134: Tstrata_types_Result_51e0da99;
let mut r_148: Tstrata_types_Result_cedd4f5b;
v_132 = __f0;
{ let __nm_s = x_72;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3f3ebfd3::C0 => {
r_134 = k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_kd7406faf();
}
__nm_Tstd_Option_3f3ebfd3::C1(__f0) => {
let mut v_133: Tstrata_types_Result_51e0da99;
v_133 = __f0;
r_134 = v_133;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_134;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_135: Tstrata_types_Expr;
let mut r_137: Tstrata_types_Result_bf59562b;
let mut r_146: Tstrata_types_Result_cedd4f5b;
v_135 = __f0;
{ let __nm_s = x_79;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_137 = k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_k27cbc2a7();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_136: Tstrata_types_Result_bf59562b;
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
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_138: Arc<String>;
let mut r_140: Tstrata_types_Result_bf59562b;
let mut r_144: Tstrata_types_Result_cedd4f5b;
v_138 = __f0;
{ let __nm_s = x_86;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_140 = k_strata_kernel_json_de_types_TenantOperat_4fc89e9d_ka26f2e0c();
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
let mut t_142: Tstrata_types_TenantOperationCondition;
v_141 = __f0;
t_142 = Tstrata_types_TenantOperationCondition { f_0: v_132, f_1: v_135, f_2: v_138, f_3: v_141 };
r_144 = Tstrata_types_Result_cedd4f5b { v: Arc::new(__nm_Tstrata_types_Result_cedd4f5b::C0(t_142)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_143: Arc<String>;
v_143 = __f0;
r_144 = Tstrata_types_Result_cedd4f5b { v: Arc::new(__nm_Tstrata_types_Result_cedd4f5b::C1(v_143)) };
}
_ => {
__nm_trap();
}
}
}
r_146 = r_144;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_145: Arc<String>;
v_145 = __f0;
r_146 = Tstrata_types_Result_cedd4f5b { v: Arc::new(__nm_Tstrata_types_Result_cedd4f5b::C1(v_145)) };
}
_ => {
__nm_trap();
}
}
}
r_148 = r_146;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_147: Arc<String>;
v_147 = __f0;
r_148 = Tstrata_types_Result_cedd4f5b { v: Arc::new(__nm_Tstrata_types_Result_cedd4f5b::C1(v_147)) };
}
_ => {
__nm_trap();
}
}
}
r_150 = r_148;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_149: Arc<String>;
v_149 = __f0;
r_150 = Tstrata_types_Result_cedd4f5b { v: Arc::new(__nm_Tstrata_types_Result_cedd4f5b::C1(v_149)) };
}
_ => {
__nm_trap();
}
}
}
r_152 = r_150;
return r_152;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_7390145a(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_ca9d6d17 {
let mut r_125: Tstrata_types_Result_ca9d6d17;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_125 = k_strata_kernel_json_de_types_TenantOperat_7390145a_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_49: Tstd_Map_3e2222ea;
v_49 = __f0.clone();
r_125 = k_strata_kernel_json_de_types_TenantOperat_7390145a_o1(v_49);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_TenantOperat_7390145a_kda00c71e();
r_125 = k_strata_kernel_json_de_invalid_38b6f33a_u(a0, t_0);
}
}
}
return r_125;
}

fn k_strata_kernel_json_de_types_TenantOperat_7390145a_k08b5ff5e__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_7390145a_k08b5ff5e() -> Arc<String> { __nm_konst(4137148066550563594u64, "k_strata_kernel_json_de_types_TenantOperat_7390145a_k08b5ff5e", k_strata_kernel_json_de_types_TenantOperat_7390145a_k08b5ff5e__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_7390145a_k29c2c5a9__nm_init() -> Tstrata_types_Result_b458f903 {
return Tstrata_types_Result_b458f903 { v: Arc::new(__nm_Tstrata_types_Result_b458f903::C1(Arc::new(String::from("missing field `object`")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_7390145a_k29c2c5a9() -> Tstrata_types_Result_b458f903 { __nm_konst(13493223365356293046u64, "k_strata_kernel_json_de_types_TenantOperat_7390145a_k29c2c5a9", k_strata_kernel_json_de_types_TenantOperat_7390145a_k29c2c5a9__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_7390145a_k4a123c69__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_TenantOperat_7390145a_k4a123c69() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(8140431022963714923u64, "k_strata_kernel_json_de_types_TenantOperat_7390145a_k4a123c69", k_strata_kernel_json_de_types_TenantOperat_7390145a_k4a123c69__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_7390145a_k66101411__nm_init() -> Tstd_Option_6287af5a {
return Tstd_Option_6287af5a { v: Arc::new(__nm_Tstd_Option_6287af5a::C0) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_7390145a_k66101411() -> Tstd_Option_6287af5a { __nm_konst(2840687964278850562u64, "k_strata_kernel_json_de_types_TenantOperat_7390145a_k66101411", k_strata_kernel_json_de_types_TenantOperat_7390145a_k66101411__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_7390145a_k680f09ea__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_7390145a_k680f09ea() -> Tstd_Option_28373926 { __nm_konst(2605668259629837809u64, "k_strata_kernel_json_de_types_TenantOperat_7390145a_k680f09ea", k_strata_kernel_json_de_types_TenantOperat_7390145a_k680f09ea__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_7390145a_k866f0cfa__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `input`")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_7390145a_k866f0cfa() -> Tstrata_types_Result_bf59562b { __nm_konst(18430253888017280685u64, "k_strata_kernel_json_de_types_TenantOperat_7390145a_k866f0cfa", k_strata_kernel_json_de_types_TenantOperat_7390145a_k866f0cfa__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_7390145a_k9907644e__nm_init() -> Arc<String> {
return Arc::new(String::from("self_action"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_7390145a_k9907644e() -> Arc<String> { __nm_konst(5436237435227550828u64, "k_strata_kernel_json_de_types_TenantOperat_7390145a_k9907644e", k_strata_kernel_json_de_types_TenantOperat_7390145a_k9907644e__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_7390145a_k9db835f2__nm_init() -> Tstd_Option_f2e77094 {
return Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C0) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_7390145a_k9db835f2() -> Tstd_Option_f2e77094 { __nm_konst(2002389473373494204u64, "k_strata_kernel_json_de_types_TenantOperat_7390145a_k9db835f2", k_strata_kernel_json_de_types_TenantOperat_7390145a_k9db835f2__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_7390145a_kbc3a3fb2__nm_init() -> Arc<String> {
return Arc::new(String::from("object"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_7390145a_kbc3a3fb2() -> Arc<String> { __nm_konst(14086559571858023513u64, "k_strata_kernel_json_de_types_TenantOperat_7390145a_kbc3a3fb2", k_strata_kernel_json_de_types_TenantOperat_7390145a_kbc3a3fb2__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_7390145a_kc0e716d5__nm_init() -> Tstd_Option_cd06b2a2 {
return Tstd_Option_cd06b2a2 { v: Arc::new(__nm_Tstd_Option_cd06b2a2::C0) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_7390145a_kc0e716d5() -> Tstd_Option_cd06b2a2 { __nm_konst(14624645396467085490u64, "k_strata_kernel_json_de_types_TenantOperat_7390145a_kc0e716d5", k_strata_kernel_json_de_types_TenantOperat_7390145a_kc0e716d5__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_7390145a_kc629c980__nm_init() -> Arc<String> {
return Arc::new(String::from("input"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_7390145a_kc629c980() -> Arc<String> { __nm_konst(627540876368695180u64, "k_strata_kernel_json_de_types_TenantOperat_7390145a_kc629c980", k_strata_kernel_json_de_types_TenantOperat_7390145a_kc629c980__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_7390145a_kd2dcd914__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_7390145a_kd2dcd914() -> Arc<String> { __nm_konst(2918676811302957323u64, "k_strata_kernel_json_de_types_TenantOperat_7390145a_kd2dcd914", k_strata_kernel_json_de_types_TenantOperat_7390145a_kd2dcd914__nm_init) }

pub fn k_strata_kernel_json_de_types_TenantOperat_7390145a_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_ca9d6d17 {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_b458f903;
let mut x_15: Tstrata_types_Result_b458f903;
let mut r_48: Tstrata_types_Result_ca9d6d17;
let mut r_125: Tstrata_types_Result_ca9d6d17;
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
__nm_fail("strata.kernel.json.de.types.TenantOperationSubject", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_types_ObjectTypeId_8f337c83(t_13);
} else {
r_14 = k_strata_kernel_json_de_types_TenantOperat_7390145a_k79a66a9f();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
let mut v_16: Tstrata_types_ObjectTypeId;
let mut t_17: Big;
let mut t_18: u8;
let mut r_22: Tstrata_types_Result_bf59562b;
let mut x_23: Tstrata_types_Result_bf59562b;
let mut r_46: Tstrata_types_Result_ca9d6d17;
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
__nm_fail("strata.kernel.json.de.types.TenantOperationSubject", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_21 = v_7[__nm_ix(((__nm_btos(t_19)) as u64))].clone();
r_22 = k_strata_kernel_json_de_str_172dcb3a(t_21);
} else {
r_22 = k_strata_kernel_json_de_types_TenantOperat_7390145a_k4f11ac74();
}
x_23 = r_22;
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_24: Arc<String>;
let mut t_25: Big;
let mut t_26: u8;
let mut r_31: Tstrata_types_Result_af9d5fe1;
let mut x_32: Tstrata_types_Result_af9d5fe1;
let mut r_44: Tstrata_types_Result_ca9d6d17;
v_24 = __f0;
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
__nm_fail("strata.kernel.json.de.types.TenantOperationSubject", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_30 = {v_7}[__nm_ix(((__nm_btos(t_28)) as u64))].clone();
r_31 = k_strata_kernel_json_de_option_4b37a427_u(t_27, t_30);
} else {
r_31 = k_strata_kernel_json_de_types_TenantOperat_7390145a_k00088125();
}
x_32 = r_31;
{ let __nm_s = x_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
let mut v_33: Tstd_Option_e67dac91;
let mut t_34: Big;
let mut t_35: u8;
let mut r_42: Tstrata_types_Result_ca9d6d17;
v_33 = __f0;
t_34 = Big::S(3i64);
t_35 = __nm_blt(t_34, x_8.clone());
if (t_35) != 0 {
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
t_36 = k_strata_kernel_json_de_types_TenantOperat_7390145a_kd2dcd914();
t_37 = __nm_bdec(x_8);
t_38 = __nm_cat(t_36, &*{t_37});
t_39 = k_strata_kernel_json_de_types_TenantOperat_7390145a_k08b5ff5e();
t_40 = __nm_cat(t_38, &*{t_39});
r_42 = Tstrata_types_Result_ca9d6d17 { v: Arc::new(__nm_Tstrata_types_Result_ca9d6d17::C1(t_40)) };
} else {
let mut t_41: Tstrata_types_TenantOperationSubject;
t_41 = Tstrata_types_TenantOperationSubject { f_0: v_16, f_1: v_24, f_2: v_33 };
r_42 = Tstrata_types_Result_ca9d6d17 { v: Arc::new(__nm_Tstrata_types_Result_ca9d6d17::C0(t_41)) };
}
r_44 = r_42;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_43: Arc<String>;
v_43 = __f0;
r_44 = Tstrata_types_Result_ca9d6d17 { v: Arc::new(__nm_Tstrata_types_Result_ca9d6d17::C1(v_43)) };
}
_ => {
__nm_trap();
}
}
}
r_46 = r_44;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_45: Arc<String>;
v_45 = __f0;
r_46 = Tstrata_types_Result_ca9d6d17 { v: Arc::new(__nm_Tstrata_types_Result_ca9d6d17::C1(v_45)) };
}
_ => {
__nm_trap();
}
}
}
r_48 = r_46;
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_47: Arc<String>;
v_47 = __f0;
r_48 = Tstrata_types_Result_ca9d6d17 { v: Arc::new(__nm_Tstrata_types_Result_ca9d6d17::C1(v_47)) };
}
_ => {
__nm_trap();
}
}
}
r_125 = r_48;
return r_125;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_7390145a_o1(mut v_49: Tstd_Map_3e2222ea) -> Tstrata_types_Result_ca9d6d17 {
let mut t_50: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_51: Arc<String>;
let mut t_52: Tstd_Option_3ee93bd4;
let mut r_55: Tstd_Option_6287af5a;
let mut x_56: Tstd_Option_6287af5a;
let mut t_57: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_58: Arc<String>;
let mut t_59: Tstd_Option_3ee93bd4;
let mut r_62: Tstd_Option_f2e77094;
let mut x_63: Tstd_Option_f2e77094;
let mut t_64: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_65: Arc<String>;
let mut t_66: Tstd_Option_3ee93bd4;
let mut r_70: Tstd_Option_cd06b2a2;
let mut x_71: Tstd_Option_cd06b2a2;
let mut x_72: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_79: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_80: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_87: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_88: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_95: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_96: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_97: Tstd_Option_28373926;
let mut t_98: Tstd_Option_28373926;
let mut t_100: u64;
let mut t_101: u64;
let mut r_124: Tstrata_types_Result_ca9d6d17;
let mut r_125: Tstrata_types_Result_ca9d6d17;
t_50 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_51 = k_strata_kernel_json_de_types_TenantOperat_7390145a_kbc3a3fb2();
t_52 = k_std_map_get_a108ffd7_u(t_50, v_49.clone(), t_51);
{ let __nm_s = t_52;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_55 = k_strata_kernel_json_de_types_TenantOperat_7390145a_k66101411();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_53: Tstrata_types_Json;
let mut t_54: Tstrata_types_Result_b458f903;
v_53 = __f0;
t_54 = k_strata_kernel_json_de_types_ObjectTypeId_8f337c83(v_53);
r_55 = Tstd_Option_6287af5a { v: Arc::new(__nm_Tstd_Option_6287af5a::C1(t_54)) };
}
_ => {
__nm_trap();
}
}
}
x_56 = r_55;
t_57 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_58 = k_strata_kernel_json_de_types_TenantOperat_7390145a_kc629c980();
t_59 = k_std_map_get_a108ffd7_u(t_57, v_49.clone(), t_58);
{ let __nm_s = t_59;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_62 = k_strata_kernel_json_de_types_TenantOperat_7390145a_k9db835f2();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_60: Tstrata_types_Json;
let mut t_61: Tstrata_types_Result_bf59562b;
v_60 = __f0;
t_61 = k_strata_kernel_json_de_str_172dcb3a(v_60);
r_62 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_61)) };
}
_ => {
__nm_trap();
}
}
}
x_63 = r_62;
t_64 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_65 = k_strata_kernel_json_de_types_TenantOperat_7390145a_k9907644e();
t_66 = k_std_map_get_a108ffd7_u(t_64, v_49, t_65);
{ let __nm_s = t_66;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_70 = k_strata_kernel_json_de_types_TenantOperat_7390145a_kc0e716d5();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_67: Tstrata_types_Json;
let mut t_68: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_69: Tstrata_types_Result_af9d5fe1;
v_67 = __f0;
t_68 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_69 = k_strata_kernel_json_de_option_4b37a427_u(t_68, v_67);
r_70 = Tstd_Option_cd06b2a2 { v: Arc::new(__nm_Tstd_Option_cd06b2a2::C1(t_69)) };
}
_ => {
__nm_trap();
}
}
}
x_71 = r_70;
x_72 = k_strata_kernel_json_de_types_TenantOperat_7390145a_k4a123c69();
{ let __nm_s = x_56.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6287af5a::C0 => {
r_79 = x_72;
}
__nm_Tstd_Option_6287af5a::C1(__f0) => {
let mut v_73: Tstrata_types_Result_b458f903;
let mut r_78: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_73 = __f0.clone();
{ let __nm_s = v_73;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
r_78 = x_72;
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_75: Arc<String>;
let mut t_76: Arc<String>;
let mut t_77: Tstd_Tuple2_c93ae201;
v_75 = __f0;
t_76 = k_strata_kernel_json_de_types_TenantOperat_7390145a_kbc3a3fb2();
t_77 = Tstd_Tuple2_c93ae201 { f_0: t_76, f_1: v_75 };
r_78 = { let mut __t = x_72; let __v = t_77; __nm_push("strata.kernel.json.de.types.TenantOperationSubject", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_79 = r_78;
}
_ => {
__nm_trap();
}
}
}
x_80 = r_79;
{ let __nm_s = x_63.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_87 = x_80;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_81: Tstrata_types_Result_bf59562b;
let mut r_86: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_81 = __f0.clone();
{ let __nm_s = v_81;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_86 = x_80;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_83: Arc<String>;
let mut t_84: Arc<String>;
let mut t_85: Tstd_Tuple2_c93ae201;
v_83 = __f0;
t_84 = k_strata_kernel_json_de_types_TenantOperat_7390145a_kc629c980();
t_85 = Tstd_Tuple2_c93ae201 { f_0: t_84, f_1: v_83 };
r_86 = { let mut __t = x_80; let __v = t_85; __nm_push("strata.kernel.json.de.types.TenantOperationSubject", &mut __t, __v); __t };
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
{ let __nm_s = x_71.clone();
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
t_92 = k_strata_kernel_json_de_types_TenantOperat_7390145a_k9907644e();
t_93 = Tstd_Tuple2_c93ae201 { f_0: t_92, f_1: v_91 };
r_94 = { let mut __t = x_88; let __v = t_93; __nm_push("strata.kernel.json.de.types.TenantOperationSubject", &mut __t, __v); __t };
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
t_97 = k_strata_kernel_json_de_types_TenantOperat_7390145a_k680f09ea();
t_98 = t_97;
t_100 = 0u64;
t_101 = (x_96.len() as u64);
'l_L_102: loop {
__nm_tick("strata.kernel.json.de.types.TenantOperationSubject");
let mut t_99: Tstd_Tuple2_c93ae201;
let mut r_106: Tstd_Option_28373926;
if ((((t_100) >= (t_101)) as u8)) != 0 {
break 'l_L_102;
} else {
}
t_99 = x_96[__nm_ix(t_100)].clone();
{ let __nm_s = t_98.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_106 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_99)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_103: Tstd_Tuple2_c93ae201;
let mut t_104: u8;
let mut r_105: Tstd_Option_28373926;
v_103 = __f0.clone();
t_104 = __nm_slt(&*{t_99.f_0.clone()}, &*{v_103.f_0});
if (t_104) != 0 {
r_105 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_99)) };
} else {
r_105 = t_98;
}
r_106 = r_105;
}
_ => {
__nm_trap();
}
}
}
t_98 = r_106;
t_100 = (t_100).wrapping_add(1u64);
}
{ let __nm_s = t_98;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_108: Tstrata_types_Result_b458f903;
let mut r_122: Tstrata_types_Result_ca9d6d17;
{ let __nm_s = x_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6287af5a::C0 => {
r_108 = k_strata_kernel_json_de_types_TenantOperat_7390145a_k29c2c5a9();
}
__nm_Tstd_Option_6287af5a::C1(__f0) => {
let mut v_107: Tstrata_types_Result_b458f903;
v_107 = __f0;
r_108 = v_107;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_108;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
let mut v_109: Tstrata_types_ObjectTypeId;
let mut r_111: Tstrata_types_Result_bf59562b;
let mut r_120: Tstrata_types_Result_ca9d6d17;
v_109 = __f0;
{ let __nm_s = x_63;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_111 = k_strata_kernel_json_de_types_TenantOperat_7390145a_k866f0cfa();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_110: Tstrata_types_Result_bf59562b;
v_110 = __f0;
r_111 = v_110;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_111;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_112: Arc<String>;
let mut r_114: Tstrata_types_Result_af9d5fe1;
let mut r_118: Tstrata_types_Result_ca9d6d17;
v_112 = __f0;
{ let __nm_s = x_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cd06b2a2::C0 => {
r_114 = k_strata_kernel_json_de_types_TenantOperat_7390145a_k00088125();
}
__nm_Tstd_Option_cd06b2a2::C1(__f0) => {
let mut v_113: Tstrata_types_Result_af9d5fe1;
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
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
let mut v_115: Tstd_Option_e67dac91;
let mut t_116: Tstrata_types_TenantOperationSubject;
v_115 = __f0;
t_116 = Tstrata_types_TenantOperationSubject { f_0: v_109, f_1: v_112, f_2: v_115 };
r_118 = Tstrata_types_Result_ca9d6d17 { v: Arc::new(__nm_Tstrata_types_Result_ca9d6d17::C0(t_116)) };
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_117: Arc<String>;
v_117 = __f0;
r_118 = Tstrata_types_Result_ca9d6d17 { v: Arc::new(__nm_Tstrata_types_Result_ca9d6d17::C1(v_117)) };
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
r_120 = Tstrata_types_Result_ca9d6d17 { v: Arc::new(__nm_Tstrata_types_Result_ca9d6d17::C1(v_119)) };
}
_ => {
__nm_trap();
}
}
}
r_122 = r_120;
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_121: Arc<String>;
v_121 = __f0;
r_122 = Tstrata_types_Result_ca9d6d17 { v: Arc::new(__nm_Tstrata_types_Result_ca9d6d17::C1(v_121)) };
}
_ => {
__nm_trap();
}
}
}
r_124 = r_122;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_123: Tstd_Tuple2_c93ae201;
v_123 = __f0;
r_124 = Tstrata_types_Result_ca9d6d17 { v: Arc::new(__nm_Tstrata_types_Result_ca9d6d17::C1(v_123.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_125 = r_124;
return r_125;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_775f5f87(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_ff1d8be6 {
let mut r_283: Tstrata_types_Result_ff1d8be6;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_283 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_103: Tstd_Map_3e2222ea;
v_103 = __f0.clone();
r_283 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_o3(v_103);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_kdb1fa18d();
r_283 = k_strata_kernel_json_de_invalid_96c1b647_u(a0, t_0);
}
}
}
return r_283;
}

fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_k01a9ac94__nm_init() -> Tstd_Option_c0385737 {
return Tstd_Option_c0385737 { v: Arc::new(__nm_Tstd_Option_c0385737::C0) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_k01a9ac94() -> Tstd_Option_c0385737 { __nm_konst(1176567989451222574u64, "k_strata_kernel_json_de_types_TenantOperat_775f5f87_k01a9ac94", k_strata_kernel_json_de_types_TenantOperat_775f5f87_k01a9ac94__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_k0cfcebf0__nm_init() -> Arc<String> {
return Arc::new(String::from("conditions"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_k0cfcebf0() -> Arc<String> { __nm_konst(6574482536515490507u64, "k_strata_kernel_json_de_types_TenantOperat_775f5f87_k0cfcebf0", k_strata_kernel_json_de_types_TenantOperat_775f5f87_k0cfcebf0__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_k0f0f92af__nm_init() -> Tstd_Option_78b57157 {
return Tstd_Option_78b57157 { v: Arc::new(__nm_Tstd_Option_78b57157::C0) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_k0f0f92af() -> Tstd_Option_78b57157 { __nm_konst(6064636634448948762u64, "k_strata_kernel_json_de_types_TenantOperat_775f5f87_k0f0f92af", k_strata_kernel_json_de_types_TenantOperat_775f5f87_k0f0f92af__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_k123e5f6f__nm_init() -> Tstrata_types_Result_167bf30b {
return Tstrata_types_Result_167bf30b { v: Arc::new(__nm_Tstrata_types_Result_167bf30b::C1(Arc::new(String::from("missing field `steps`")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_k123e5f6f() -> Tstrata_types_Result_167bf30b { __nm_konst(5532595376155778452u64, "k_strata_kernel_json_de_types_TenantOperat_775f5f87_k123e5f6f", k_strata_kernel_json_de_types_TenantOperat_775f5f87_k123e5f6f__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_k22bee17a__nm_init() -> Arc<String> {
return Arc::new(String::from("subject"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_k22bee17a() -> Arc<String> { __nm_konst(1268146829515835486u64, "k_strata_kernel_json_de_types_TenantOperat_775f5f87_k22bee17a", k_strata_kernel_json_de_types_TenantOperat_775f5f87_k22bee17a__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_k2302d9aa__nm_init() -> Tstrata_types_Result_ede2cbba {
return Tstrata_types_Result_ede2cbba { v: Arc::new(__nm_Tstrata_types_Result_ede2cbba::C1(Arc::new(String::from("missing field `invokers`")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_k2302d9aa() -> Tstrata_types_Result_ede2cbba { __nm_konst(3761769299112328094u64, "k_strata_kernel_json_de_types_TenantOperat_775f5f87_k2302d9aa", k_strata_kernel_json_de_types_TenantOperat_775f5f87_k2302d9aa__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_k2303b45c__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_k2303b45c() -> Tstd_Option_28373926 { __nm_konst(13037530903634158404u64, "k_strata_kernel_json_de_types_TenantOperat_775f5f87_k2303b45c", k_strata_kernel_json_de_types_TenantOperat_775f5f87_k2303b45c__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_k3a46f302__nm_init() -> Arc<String> {
return Arc::new(String::from("agent_policy"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_k3a46f302() -> Arc<String> { __nm_konst(4541652958356279728u64, "k_strata_kernel_json_de_types_TenantOperat_775f5f87_k3a46f302", k_strata_kernel_json_de_types_TenantOperat_775f5f87_k3a46f302__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_k3c6adbc3__nm_init() -> Arc<String> {
return Arc::new(String::from("id"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_k3c6adbc3() -> Arc<String> { __nm_konst(11705543078738914175u64, "k_strata_kernel_json_de_types_TenantOperat_775f5f87_k3c6adbc3", k_strata_kernel_json_de_types_TenantOperat_775f5f87_k3c6adbc3__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_k41132992__nm_init() -> Arc<String> {
return Arc::new(String::from("label"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_k41132992() -> Arc<String> { __nm_konst(7414159401329407709u64, "k_strata_kernel_json_de_types_TenantOperat_775f5f87_k41132992", k_strata_kernel_json_de_types_TenantOperat_775f5f87_k41132992__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_k44aded22__nm_init() -> Arc<String> {
return Arc::new(String::from("steps"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_k44aded22() -> Arc<String> { __nm_konst(10821615413205664743u64, "k_strata_kernel_json_de_types_TenantOperat_775f5f87_k44aded22", k_strata_kernel_json_de_types_TenantOperat_775f5f87_k44aded22__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_k53c22ae4__nm_init() -> Arc<String> {
return Arc::new(String::from("invokers"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_k53c22ae4() -> Arc<String> { __nm_konst(15627050801862771456u64, "k_strata_kernel_json_de_types_TenantOperat_775f5f87_k53c22ae4", k_strata_kernel_json_de_types_TenantOperat_775f5f87_k53c22ae4__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_k596fca38__nm_init() -> Tstrata_types_Result_f42fbd00 {
return Tstrata_types_Result_f42fbd00 { v: Arc::new(__nm_Tstrata_types_Result_f42fbd00::C1(Arc::new(String::from("missing field `id`")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_k596fca38() -> Tstrata_types_Result_f42fbd00 { __nm_konst(4480345636841259218u64, "k_strata_kernel_json_de_types_TenantOperat_775f5f87_k596fca38", k_strata_kernel_json_de_types_TenantOperat_775f5f87_k596fca38__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_k682875db__nm_init() -> Tstrata_types_Result_a0cd9406 {
let mut t_0: Tstd_Option_36a743c9;
t_0 = Tstd_Option_36a743c9 { v: Arc::new(__nm_Tstd_Option_36a743c9::C0) };
return Tstrata_types_Result_a0cd9406 { v: Arc::new(__nm_Tstrata_types_Result_a0cd9406::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_k682875db() -> Tstrata_types_Result_a0cd9406 { __nm_konst(6949601697945486321u64, "k_strata_kernel_json_de_types_TenantOperat_775f5f87_k682875db", k_strata_kernel_json_de_types_TenantOperat_775f5f87_k682875db__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_k6ead946c__nm_init() -> Tstd_Option_b2c30a6d {
return Tstd_Option_b2c30a6d { v: Arc::new(__nm_Tstd_Option_b2c30a6d::C0) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_k6ead946c() -> Tstd_Option_b2c30a6d { __nm_konst(16117228074441466527u64, "k_strata_kernel_json_de_types_TenantOperat_775f5f87_k6ead946c", k_strata_kernel_json_de_types_TenantOperat_775f5f87_k6ead946c__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_k76372441__nm_init() -> Tstd_Option_19fe1e67 {
return Tstd_Option_19fe1e67 { v: Arc::new(__nm_Tstd_Option_19fe1e67::C0) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_k76372441() -> Tstd_Option_19fe1e67 { __nm_konst(12484150910599395415u64, "k_strata_kernel_json_de_types_TenantOperat_775f5f87_k76372441", k_strata_kernel_json_de_types_TenantOperat_775f5f87_k76372441__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_ka861c747__nm_init() -> Tstrata_types_Result_b596d992 {
return Tstrata_types_Result_b596d992 { v: Arc::new(__nm_Tstrata_types_Result_b596d992::C1(Arc::new(String::from("missing field `conditions`")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_ka861c747() -> Tstrata_types_Result_b596d992 { __nm_konst(17504751727451049333u64, "k_strata_kernel_json_de_types_TenantOperat_775f5f87_ka861c747", k_strata_kernel_json_de_types_TenantOperat_775f5f87_ka861c747__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_ka8b6afff__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_ka8b6afff() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(15498880360939727553u64, "k_strata_kernel_json_de_types_TenantOperat_775f5f87_ka8b6afff", k_strata_kernel_json_de_types_TenantOperat_775f5f87_ka8b6afff__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_kaa76c351__nm_init() -> Tstd_Option_2f576959 {
return Tstd_Option_2f576959 { v: Arc::new(__nm_Tstd_Option_2f576959::C0) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_kaa76c351() -> Tstd_Option_2f576959 { __nm_konst(7757209194279009384u64, "k_strata_kernel_json_de_types_TenantOperat_775f5f87_kaa76c351", k_strata_kernel_json_de_types_TenantOperat_775f5f87_kaa76c351__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_kc6d9aa1c__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `label`")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_kc6d9aa1c() -> Tstrata_types_Result_bf59562b { __nm_konst(1425412370414099137u64, "k_strata_kernel_json_de_types_TenantOperat_775f5f87_kc6d9aa1c", k_strata_kernel_json_de_types_TenantOperat_775f5f87_kc6d9aa1c__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_kc7d575bd__nm_init() -> Tstd_Option_7644f3f6 {
return Tstd_Option_7644f3f6 { v: Arc::new(__nm_Tstd_Option_7644f3f6::C0) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_kc7d575bd() -> Tstd_Option_7644f3f6 { __nm_konst(18226245021662061105u64, "k_strata_kernel_json_de_types_TenantOperat_775f5f87_kc7d575bd", k_strata_kernel_json_de_types_TenantOperat_775f5f87_kc7d575bd__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_kce66309a__nm_init() -> Tstd_Option_506cf41f {
return Tstd_Option_506cf41f { v: Arc::new(__nm_Tstd_Option_506cf41f::C0) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_kce66309a() -> Tstd_Option_506cf41f { __nm_konst(14280539337178487357u64, "k_strata_kernel_json_de_types_TenantOperat_775f5f87_kce66309a", k_strata_kernel_json_de_types_TenantOperat_775f5f87_kce66309a__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_kcfdddb84__nm_init() -> Tstd_Option_f2e77094 {
return Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C0) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_kcfdddb84() -> Tstd_Option_f2e77094 { __nm_konst(6685963184952835682u64, "k_strata_kernel_json_de_types_TenantOperat_775f5f87_kcfdddb84", k_strata_kernel_json_de_types_TenantOperat_775f5f87_kcfdddb84__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_kdebcedce__nm_init() -> Arc<String> {
return Arc::new(String::from("inputs"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_kdebcedce() -> Arc<String> { __nm_konst(14682704940315501816u64, "k_strata_kernel_json_de_types_TenantOperat_775f5f87_kdebcedce", k_strata_kernel_json_de_types_TenantOperat_775f5f87_kdebcedce__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_kf4d86f8b__nm_init() -> Tstrata_types_Result_bce979f9 {
return Tstrata_types_Result_bce979f9 { v: Arc::new(__nm_Tstrata_types_Result_bce979f9::C1(Arc::new(String::from("missing field `inputs`")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_kf4d86f8b() -> Tstrata_types_Result_bce979f9 { __nm_konst(18129123083858068172u64, "k_strata_kernel_json_de_types_TenantOperat_775f5f87_kf4d86f8b", k_strata_kernel_json_de_types_TenantOperat_775f5f87_kf4d86f8b__nm_init) }

pub fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_ff1d8be6 {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_f42fbd00;
let mut x_15: Tstrata_types_Result_f42fbd00;
let mut r_102: Tstrata_types_Result_ff1d8be6;
let mut r_283: Tstrata_types_Result_ff1d8be6;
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
__nm_fail("strata.kernel.json.de.types.TenantOperationDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_types_TenantOperat_fb5a9eaa(t_13);
} else {
r_14 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_k8c3a1739();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f42fbd00::C0(__f0) => {
let mut v_16: Tstrata_types_TenantOperationId;
v_16 = __f0;
r_102 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_o1(x_8, v_7, v_16);
}
__nm_Tstrata_types_Result_f42fbd00::C1(__f0) => {
let mut v_101: Arc<String>;
v_101 = __f0;
r_102 = Tstrata_types_Result_ff1d8be6 { v: Arc::new(__nm_Tstrata_types_Result_ff1d8be6::C1(v_101)) };
}
_ => {
__nm_trap();
}
}
}
r_283 = r_102;
return r_283;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_o1(mut x_8: Big, mut v_7: Arc<Vec<Tstrata_types_Json>>, mut v_16: Tstrata_types_TenantOperationId) -> Tstrata_types_Result_ff1d8be6 {
let mut t_17: Big;
let mut t_18: u8;
let mut r_22: Tstrata_types_Result_bf59562b;
let mut x_23: Tstrata_types_Result_bf59562b;
let mut r_100: Tstrata_types_Result_ff1d8be6;
let mut r_102: Tstrata_types_Result_ff1d8be6;
t_17 = Big::S(1i64);
t_18 = __nm_blt(t_17, x_8.clone());
if (t_18) != 0 {
let mut t_19: Big;
let mut t_20: Big;
let mut t_21: Tstrata_types_Json;
t_19 = Big::S(1i64);
t_20 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_19.clone(), Big::S(0i64))) | (__nm_ble(t_20, t_19.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.TenantOperationDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_21 = v_7[__nm_ix(((__nm_btos(t_19)) as u64))].clone();
r_22 = k_strata_kernel_json_de_str_172dcb3a(t_21);
} else {
r_22 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_k097625c4();
}
x_23 = r_22;
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_24: Arc<String>;
v_24 = __f0;
r_100 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_o2(x_8, v_7, v_16, v_24);
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_99: Arc<String>;
v_99 = __f0;
r_100 = Tstrata_types_Result_ff1d8be6 { v: Arc::new(__nm_Tstrata_types_Result_ff1d8be6::C1(v_99)) };
}
_ => {
__nm_trap();
}
}
}
r_102 = r_100;
return r_102;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_o10(mut v_166: Tstrata_types_Result_f42fbd00, mut x_165: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_171: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_172: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_166;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f42fbd00::C0(__f0) => {
r_171 = x_165;
}
__nm_Tstrata_types_Result_f42fbd00::C1(__f0) => {
let mut v_168: Arc<String>;
let mut t_169: Arc<String>;
let mut t_170: Tstd_Tuple2_c93ae201;
v_168 = __f0;
t_169 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_k3c6adbc3();
t_170 = Tstd_Tuple2_c93ae201 { f_0: t_169, f_1: v_168 };
r_171 = { let mut __t = x_165; let __v = t_170; __nm_push("strata.kernel.json.de.types.TenantOperationDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_172 = r_171;
return r_172;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_o11(mut v_174: Tstrata_types_Result_bf59562b, mut x_173: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_179: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_180: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_174;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_179 = x_173;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_176: Arc<String>;
let mut t_177: Arc<String>;
let mut t_178: Tstd_Tuple2_c93ae201;
v_176 = __f0;
t_177 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_k41132992();
t_178 = Tstd_Tuple2_c93ae201 { f_0: t_177, f_1: v_176 };
r_179 = { let mut __t = x_173; let __v = t_178; __nm_push("strata.kernel.json.de.types.TenantOperationDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_180 = r_179;
return r_180;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_o12(mut v_182: Tstrata_types_Result_bce979f9, mut x_181: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_187: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_188: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_182;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bce979f9::C0(__f0) => {
r_187 = x_181;
}
__nm_Tstrata_types_Result_bce979f9::C1(__f0) => {
let mut v_184: Arc<String>;
let mut t_185: Arc<String>;
let mut t_186: Tstd_Tuple2_c93ae201;
v_184 = __f0;
t_185 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_kdebcedce();
t_186 = Tstd_Tuple2_c93ae201 { f_0: t_185, f_1: v_184 };
r_187 = { let mut __t = x_181; let __v = t_186; __nm_push("strata.kernel.json.de.types.TenantOperationDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_188 = r_187;
return r_188;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_o13(mut v_190: Tstrata_types_Result_ede2cbba, mut x_189: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_195: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_196: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_190;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ede2cbba::C0(__f0) => {
r_195 = x_189;
}
__nm_Tstrata_types_Result_ede2cbba::C1(__f0) => {
let mut v_192: Arc<String>;
let mut t_193: Arc<String>;
let mut t_194: Tstd_Tuple2_c93ae201;
v_192 = __f0;
t_193 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_k53c22ae4();
t_194 = Tstd_Tuple2_c93ae201 { f_0: t_193, f_1: v_192 };
r_195 = { let mut __t = x_189; let __v = t_194; __nm_push("strata.kernel.json.de.types.TenantOperationDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_196 = r_195;
return r_196;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_o14(mut v_198: Tstrata_types_Result_a0cd9406, mut x_197: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_203: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_204: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_198;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a0cd9406::C0(__f0) => {
r_203 = x_197;
}
__nm_Tstrata_types_Result_a0cd9406::C1(__f0) => {
let mut v_200: Arc<String>;
let mut t_201: Arc<String>;
let mut t_202: Tstd_Tuple2_c93ae201;
v_200 = __f0;
t_201 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_k22bee17a();
t_202 = Tstd_Tuple2_c93ae201 { f_0: t_201, f_1: v_200 };
r_203 = { let mut __t = x_197; let __v = t_202; __nm_push("strata.kernel.json.de.types.TenantOperationDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_204 = r_203;
return r_204;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_o15(mut v_206: Tstrata_types_Result_b596d992, mut x_205: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_211: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_212: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_206;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b596d992::C0(__f0) => {
r_211 = x_205;
}
__nm_Tstrata_types_Result_b596d992::C1(__f0) => {
let mut v_208: Arc<String>;
let mut t_209: Arc<String>;
let mut t_210: Tstd_Tuple2_c93ae201;
v_208 = __f0;
t_209 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_k0cfcebf0();
t_210 = Tstd_Tuple2_c93ae201 { f_0: t_209, f_1: v_208 };
r_211 = { let mut __t = x_205; let __v = t_210; __nm_push("strata.kernel.json.de.types.TenantOperationDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_212 = r_211;
return r_212;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_o16(mut v_214: Tstrata_types_Result_167bf30b, mut x_213: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_219: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_220: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_214;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_167bf30b::C0(__f0) => {
r_219 = x_213;
}
__nm_Tstrata_types_Result_167bf30b::C1(__f0) => {
let mut v_216: Arc<String>;
let mut t_217: Arc<String>;
let mut t_218: Tstd_Tuple2_c93ae201;
v_216 = __f0;
t_217 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_k44aded22();
t_218 = Tstd_Tuple2_c93ae201 { f_0: t_217, f_1: v_216 };
r_219 = { let mut __t = x_213; let __v = t_218; __nm_push("strata.kernel.json.de.types.TenantOperationDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_220 = r_219;
return r_220;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_o17(mut v_222: Tstrata_types_Result_57d588d1, mut x_221: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_227: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_228: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_222;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_57d588d1::C0(__f0) => {
r_227 = x_221;
}
__nm_Tstrata_types_Result_57d588d1::C1(__f0) => {
let mut v_224: Arc<String>;
let mut t_225: Arc<String>;
let mut t_226: Tstd_Tuple2_c93ae201;
v_224 = __f0;
t_225 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_k3a46f302();
t_226 = Tstd_Tuple2_c93ae201 { f_0: t_225, f_1: v_224 };
r_227 = { let mut __t = x_221; let __v = t_226; __nm_push("strata.kernel.json.de.types.TenantOperationDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_228 = r_227;
return r_228;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_o18(mut t_232: Tstd_Tuple2_c93ae201, mut v_236: Tstd_Tuple2_c93ae201, mut t_231: Tstd_Option_28373926) -> Tstd_Option_28373926 {
let mut t_237: u8;
let mut r_238: Tstd_Option_28373926;
let mut r_239: Tstd_Option_28373926;
t_237 = __nm_slt(&*{t_232.f_0.clone()}, &*{v_236.f_0});
if (t_237) != 0 {
r_238 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_232)) };
} else {
r_238 = t_231;
}
r_239 = r_238;
return r_239;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_o2(mut x_8: Big, mut v_7: Arc<Vec<Tstrata_types_Json>>, mut v_16: Tstrata_types_TenantOperationId, mut v_24: Arc<String>) -> Tstrata_types_Result_ff1d8be6 {
let mut t_25: Big;
let mut t_26: u8;
let mut r_31: Tstrata_types_Result_bce979f9;
let mut x_32: Tstrata_types_Result_bce979f9;
let mut r_98: Tstrata_types_Result_ff1d8be6;
let mut r_100: Tstrata_types_Result_ff1d8be6;
t_25 = Big::S(2i64);
t_26 = __nm_blt(t_25, x_8.clone());
if (t_26) != 0 {
let mut t_27: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6dd79cf4>;
let mut t_28: Big;
let mut t_29: Big;
let mut t_30: Tstrata_types_Json;
t_27 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_6dd79cf4 { k_strata_kernel_json_de_types_TenantOperat_6fcee2d4(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6dd79cf4>) };
t_28 = Big::S(2i64);
t_29 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_28.clone(), Big::S(0i64))) | (__nm_ble(t_29, t_28.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.TenantOperationDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_30 = v_7[__nm_ix(((__nm_btos(t_28)) as u64))].clone();
r_31 = k_strata_kernel_json_de_array_8d382415_u(t_27, t_30);
} else {
r_31 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_k60fb8c5a();
}
x_32 = r_31;
{ let __nm_s = x_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bce979f9::C0(__f0) => {
let mut v_33: Arc<Vec<Tstrata_types_TenantOperationInput>>;
let mut t_34: Big;
let mut t_35: u8;
let mut r_39: Tstrata_types_Result_ede2cbba;
let mut x_40: Tstrata_types_Result_ede2cbba;
let mut r_96: Tstrata_types_Result_ff1d8be6;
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
__nm_fail("strata.kernel.json.de.types.TenantOperationDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_38 = v_7[__nm_ix(((__nm_btos(t_36)) as u64))].clone();
r_39 = k_strata_kernel_json_de_types_TenantOperat_f6247bce(t_38);
} else {
r_39 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_k6f85296e();
}
x_40 = r_39;
{ let __nm_s = x_40;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ede2cbba::C0(__f0) => {
let mut v_41: Tstrata_types_TenantOperationInvokers;
let mut t_42: Big;
let mut t_43: u8;
let mut r_48: Tstrata_types_Result_a0cd9406;
let mut x_49: Tstrata_types_Result_a0cd9406;
let mut r_94: Tstrata_types_Result_ff1d8be6;
v_41 = __f0;
t_42 = Big::S(4i64);
t_43 = __nm_blt(t_42, x_8.clone());
if (t_43) != 0 {
let mut t_44: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ca9d6d17>;
let mut t_45: Big;
let mut t_46: Big;
let mut t_47: Tstrata_types_Json;
t_44 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_ca9d6d17 { k_strata_kernel_json_de_types_TenantOperat_7390145a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ca9d6d17>) };
t_45 = Big::S(4i64);
t_46 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_45.clone(), Big::S(0i64))) | (__nm_ble(t_46, t_45.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.TenantOperationDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_47 = v_7[__nm_ix(((__nm_btos(t_45)) as u64))].clone();
r_48 = k_strata_kernel_json_de_option_818e5e55_u(t_44, t_47);
} else {
r_48 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_k9bf92c3b();
}
x_49 = r_48;
{ let __nm_s = x_49;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a0cd9406::C0(__f0) => {
let mut v_50: Tstd_Option_36a743c9;
let mut t_51: Big;
let mut t_52: u8;
let mut r_57: Tstrata_types_Result_b596d992;
let mut x_58: Tstrata_types_Result_b596d992;
let mut r_92: Tstrata_types_Result_ff1d8be6;
v_50 = __f0;
t_51 = Big::S(5i64);
t_52 = __nm_blt(t_51, x_8.clone());
if (t_52) != 0 {
let mut t_53: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_cedd4f5b>;
let mut t_54: Big;
let mut t_55: Big;
let mut t_56: Tstrata_types_Json;
t_53 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_cedd4f5b { k_strata_kernel_json_de_types_TenantOperat_4fc89e9d(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_cedd4f5b>) };
t_54 = Big::S(5i64);
t_55 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_54.clone(), Big::S(0i64))) | (__nm_ble(t_55, t_54.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.TenantOperationDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_56 = v_7[__nm_ix(((__nm_btos(t_54)) as u64))].clone();
r_57 = k_strata_kernel_json_de_array_36743d40_u(t_53, t_56);
} else {
r_57 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_k982f0682();
}
x_58 = r_57;
{ let __nm_s = x_58;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b596d992::C0(__f0) => {
let mut v_59: Arc<Vec<Tstrata_types_TenantOperationCondition>>;
let mut t_60: Big;
let mut t_61: u8;
let mut r_66: Tstrata_types_Result_167bf30b;
let mut x_67: Tstrata_types_Result_167bf30b;
let mut r_90: Tstrata_types_Result_ff1d8be6;
v_59 = __f0;
t_60 = Big::S(6i64);
t_61 = __nm_blt(t_60, x_8.clone());
if (t_61) != 0 {
let mut t_62: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_da31d824>;
let mut t_63: Big;
let mut t_64: Big;
let mut t_65: Tstrata_types_Json;
t_62 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_da31d824 { k_strata_kernel_json_de_types_TenantOperat_40999d2d(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_da31d824>) };
t_63 = Big::S(6i64);
t_64 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_63.clone(), Big::S(0i64))) | (__nm_ble(t_64, t_63.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.TenantOperationDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_65 = v_7[__nm_ix(((__nm_btos(t_63)) as u64))].clone();
r_66 = k_strata_kernel_json_de_array_8c558dc0_u(t_62, t_65);
} else {
r_66 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_kaaa88186();
}
x_67 = r_66;
{ let __nm_s = x_67;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_167bf30b::C0(__f0) => {
let mut v_68: Arc<Vec<Tstrata_types_TenantOperationStep>>;
let mut t_69: Big;
let mut t_70: u8;
let mut r_75: Tstrata_types_Result_57d588d1;
let mut x_76: Tstrata_types_Result_57d588d1;
let mut r_88: Tstrata_types_Result_ff1d8be6;
v_68 = __f0;
t_69 = Big::S(7i64);
t_70 = __nm_blt(t_69, x_8.clone());
if (t_70) != 0 {
let mut t_71: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_9623d9b1>;
let mut t_72: Big;
let mut t_73: Big;
let mut t_74: Tstrata_types_Json;
t_71 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_9623d9b1 { k_strata_kernel_json_de_types_AgentPolicy_237e5e0a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_9623d9b1>) };
t_72 = Big::S(7i64);
t_73 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_72.clone(), Big::S(0i64))) | (__nm_ble(t_73, t_72.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.TenantOperationDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_74 = {v_7}[__nm_ix(((__nm_btos(t_72)) as u64))].clone();
r_75 = k_strata_kernel_json_de_option_c37d9fcd_u(t_71, t_74);
} else {
r_75 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_k83ceeb3e();
}
x_76 = r_75;
{ let __nm_s = x_76;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_57d588d1::C0(__f0) => {
let mut v_77: Tstd_Option_f2a84d40;
let mut t_78: Big;
let mut t_79: u8;
let mut r_86: Tstrata_types_Result_ff1d8be6;
v_77 = __f0;
t_78 = Big::S(8i64);
t_79 = __nm_blt(t_78, x_8.clone());
if (t_79) != 0 {
let mut t_80: Arc<String>;
let mut t_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut t_84: Arc<String>;
t_80 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_ke2cbba54();
t_81 = __nm_bdec(x_8);
t_82 = __nm_cat(t_80, &*{t_81});
t_83 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_kd98c6c91();
t_84 = __nm_cat(t_82, &*{t_83});
r_86 = Tstrata_types_Result_ff1d8be6 { v: Arc::new(__nm_Tstrata_types_Result_ff1d8be6::C1(t_84)) };
} else {
let mut t_85: Tstrata_types_TenantOperationDef;
t_85 = Tstrata_types_TenantOperationDef { f_0: v_16, f_1: v_24, f_2: v_33, f_3: v_41, f_4: v_50, f_5: v_59, f_6: v_68, f_7: v_77 };
r_86 = Tstrata_types_Result_ff1d8be6 { v: Arc::new(__nm_Tstrata_types_Result_ff1d8be6::C0(t_85)) };
}
r_88 = r_86;
}
__nm_Tstrata_types_Result_57d588d1::C1(__f0) => {
let mut v_87: Arc<String>;
v_87 = __f0;
r_88 = Tstrata_types_Result_ff1d8be6 { v: Arc::new(__nm_Tstrata_types_Result_ff1d8be6::C1(v_87)) };
}
_ => {
__nm_trap();
}
}
}
r_90 = r_88;
}
__nm_Tstrata_types_Result_167bf30b::C1(__f0) => {
let mut v_89: Arc<String>;
v_89 = __f0;
r_90 = Tstrata_types_Result_ff1d8be6 { v: Arc::new(__nm_Tstrata_types_Result_ff1d8be6::C1(v_89)) };
}
_ => {
__nm_trap();
}
}
}
r_92 = r_90;
}
__nm_Tstrata_types_Result_b596d992::C1(__f0) => {
let mut v_91: Arc<String>;
v_91 = __f0;
r_92 = Tstrata_types_Result_ff1d8be6 { v: Arc::new(__nm_Tstrata_types_Result_ff1d8be6::C1(v_91)) };
}
_ => {
__nm_trap();
}
}
}
r_94 = r_92;
}
__nm_Tstrata_types_Result_a0cd9406::C1(__f0) => {
let mut v_93: Arc<String>;
v_93 = __f0;
r_94 = Tstrata_types_Result_ff1d8be6 { v: Arc::new(__nm_Tstrata_types_Result_ff1d8be6::C1(v_93)) };
}
_ => {
__nm_trap();
}
}
}
r_96 = r_94;
}
__nm_Tstrata_types_Result_ede2cbba::C1(__f0) => {
let mut v_95: Arc<String>;
v_95 = __f0;
r_96 = Tstrata_types_Result_ff1d8be6 { v: Arc::new(__nm_Tstrata_types_Result_ff1d8be6::C1(v_95)) };
}
_ => {
__nm_trap();
}
}
}
r_98 = r_96;
}
__nm_Tstrata_types_Result_bce979f9::C1(__f0) => {
let mut v_97: Arc<String>;
v_97 = __f0;
r_98 = Tstrata_types_Result_ff1d8be6 { v: Arc::new(__nm_Tstrata_types_Result_ff1d8be6::C1(v_97)) };
}
_ => {
__nm_trap();
}
}
}
r_100 = r_98;
return r_100;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_o3(mut v_103: Tstd_Map_3e2222ea) -> Tstrata_types_Result_ff1d8be6 {
let mut t_104: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_105: Arc<String>;
let mut t_106: Tstd_Option_3ee93bd4;
let mut r_109: Tstd_Option_7644f3f6;
let mut x_110: Tstd_Option_7644f3f6;
let mut t_111: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_112: Arc<String>;
let mut t_113: Tstd_Option_3ee93bd4;
let mut r_116: Tstd_Option_f2e77094;
let mut x_117: Tstd_Option_f2e77094;
let mut t_118: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_119: Arc<String>;
let mut t_120: Tstd_Option_3ee93bd4;
let mut r_124: Tstd_Option_506cf41f;
let mut x_125: Tstd_Option_506cf41f;
let mut t_126: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_127: Arc<String>;
let mut t_128: Tstd_Option_3ee93bd4;
let mut r_131: Tstd_Option_c0385737;
let mut x_132: Tstd_Option_c0385737;
let mut t_133: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_134: Arc<String>;
let mut t_135: Tstd_Option_3ee93bd4;
let mut r_139: Tstd_Option_b2c30a6d;
let mut x_140: Tstd_Option_b2c30a6d;
let mut t_141: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_142: Arc<String>;
let mut t_143: Tstd_Option_3ee93bd4;
let mut r_147: Tstd_Option_19fe1e67;
let mut x_148: Tstd_Option_19fe1e67;
let mut t_149: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_150: Arc<String>;
let mut t_151: Tstd_Option_3ee93bd4;
let mut r_155: Tstd_Option_2f576959;
let mut x_156: Tstd_Option_2f576959;
let mut t_157: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_158: Arc<String>;
let mut t_159: Tstd_Option_3ee93bd4;
let mut r_163: Tstd_Option_78b57157;
let mut x_164: Tstd_Option_78b57157;
let mut x_165: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_172: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_173: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_180: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_181: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_188: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_189: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_196: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_197: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_204: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_205: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_212: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_213: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_220: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_221: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_228: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_229: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_230: Tstd_Option_28373926;
let mut t_231: Tstd_Option_28373926;
let mut t_233: u64;
let mut t_234: u64;
let mut r_282: Tstrata_types_Result_ff1d8be6;
let mut r_283: Tstrata_types_Result_ff1d8be6;
t_104 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_105 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_k3c6adbc3();
t_106 = k_std_map_get_a108ffd7_u(t_104, v_103.clone(), t_105);
{ let __nm_s = t_106;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_109 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_kc7d575bd();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_107: Tstrata_types_Json;
let mut t_108: Tstrata_types_Result_f42fbd00;
v_107 = __f0;
t_108 = k_strata_kernel_json_de_types_TenantOperat_fb5a9eaa(v_107);
r_109 = Tstd_Option_7644f3f6 { v: Arc::new(__nm_Tstd_Option_7644f3f6::C1(t_108)) };
}
_ => {
__nm_trap();
}
}
}
x_110 = r_109;
t_111 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_112 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_k41132992();
t_113 = k_std_map_get_a108ffd7_u(t_111, v_103.clone(), t_112);
{ let __nm_s = t_113;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_116 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_kcfdddb84();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_114: Tstrata_types_Json;
let mut t_115: Tstrata_types_Result_bf59562b;
v_114 = __f0;
t_115 = k_strata_kernel_json_de_str_172dcb3a(v_114);
r_116 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_115)) };
}
_ => {
__nm_trap();
}
}
}
x_117 = r_116;
t_118 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_119 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_kdebcedce();
t_120 = k_std_map_get_a108ffd7_u(t_118, v_103.clone(), t_119);
{ let __nm_s = t_120;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_124 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_kce66309a();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_121: Tstrata_types_Json;
v_121 = __f0;
r_124 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_o5(v_121);
}
_ => {
__nm_trap();
}
}
}
x_125 = r_124;
t_126 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_127 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_k53c22ae4();
t_128 = k_std_map_get_a108ffd7_u(t_126, v_103.clone(), t_127);
{ let __nm_s = t_128;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_131 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_k01a9ac94();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_129: Tstrata_types_Json;
let mut t_130: Tstrata_types_Result_ede2cbba;
v_129 = __f0;
t_130 = k_strata_kernel_json_de_types_TenantOperat_f6247bce(v_129);
r_131 = Tstd_Option_c0385737 { v: Arc::new(__nm_Tstd_Option_c0385737::C1(t_130)) };
}
_ => {
__nm_trap();
}
}
}
x_132 = r_131;
t_133 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_134 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_k22bee17a();
t_135 = k_std_map_get_a108ffd7_u(t_133, v_103.clone(), t_134);
{ let __nm_s = t_135;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_139 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_k6ead946c();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_136: Tstrata_types_Json;
v_136 = __f0;
r_139 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_o6(v_136);
}
_ => {
__nm_trap();
}
}
}
x_140 = r_139;
t_141 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_142 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_k0cfcebf0();
t_143 = k_std_map_get_a108ffd7_u(t_141, v_103.clone(), t_142);
{ let __nm_s = t_143;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_147 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_k76372441();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_144: Tstrata_types_Json;
v_144 = __f0;
r_147 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_o7(v_144);
}
_ => {
__nm_trap();
}
}
}
x_148 = r_147;
t_149 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_150 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_k44aded22();
t_151 = k_std_map_get_a108ffd7_u(t_149, v_103.clone(), t_150);
{ let __nm_s = t_151;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_155 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_kaa76c351();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_152: Tstrata_types_Json;
v_152 = __f0;
r_155 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_o8(v_152);
}
_ => {
__nm_trap();
}
}
}
x_156 = r_155;
t_157 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_158 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_k3a46f302();
t_159 = k_std_map_get_a108ffd7_u(t_157, v_103, t_158);
{ let __nm_s = t_159;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_163 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_k0f0f92af();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_160: Tstrata_types_Json;
v_160 = __f0;
r_163 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_o9(v_160);
}
_ => {
__nm_trap();
}
}
}
x_164 = r_163;
x_165 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_ka8b6afff();
{ let __nm_s = x_110.clone();
match &*__nm_s.v {
__nm_Tstd_Option_7644f3f6::C0 => {
r_172 = x_165;
}
__nm_Tstd_Option_7644f3f6::C1(__f0) => {
let mut v_166: Tstrata_types_Result_f42fbd00;
v_166 = __f0.clone();
r_172 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_o10(v_166, x_165);
}
_ => {
__nm_trap();
}
}
}
x_173 = r_172;
{ let __nm_s = x_117.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_180 = x_173;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_174: Tstrata_types_Result_bf59562b;
v_174 = __f0.clone();
r_180 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_o11(v_174, x_173);
}
_ => {
__nm_trap();
}
}
}
x_181 = r_180;
{ let __nm_s = x_125.clone();
match &*__nm_s.v {
__nm_Tstd_Option_506cf41f::C0 => {
r_188 = x_181;
}
__nm_Tstd_Option_506cf41f::C1(__f0) => {
let mut v_182: Tstrata_types_Result_bce979f9;
v_182 = __f0.clone();
r_188 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_o12(v_182, x_181);
}
_ => {
__nm_trap();
}
}
}
x_189 = r_188;
{ let __nm_s = x_132.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c0385737::C0 => {
r_196 = x_189;
}
__nm_Tstd_Option_c0385737::C1(__f0) => {
let mut v_190: Tstrata_types_Result_ede2cbba;
v_190 = __f0.clone();
r_196 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_o13(v_190, x_189);
}
_ => {
__nm_trap();
}
}
}
x_197 = r_196;
{ let __nm_s = x_140.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b2c30a6d::C0 => {
r_204 = x_197;
}
__nm_Tstd_Option_b2c30a6d::C1(__f0) => {
let mut v_198: Tstrata_types_Result_a0cd9406;
v_198 = __f0.clone();
r_204 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_o14(v_198, x_197);
}
_ => {
__nm_trap();
}
}
}
x_205 = r_204;
{ let __nm_s = x_148.clone();
match &*__nm_s.v {
__nm_Tstd_Option_19fe1e67::C0 => {
r_212 = x_205;
}
__nm_Tstd_Option_19fe1e67::C1(__f0) => {
let mut v_206: Tstrata_types_Result_b596d992;
v_206 = __f0.clone();
r_212 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_o15(v_206, x_205);
}
_ => {
__nm_trap();
}
}
}
x_213 = r_212;
{ let __nm_s = x_156.clone();
match &*__nm_s.v {
__nm_Tstd_Option_2f576959::C0 => {
r_220 = x_213;
}
__nm_Tstd_Option_2f576959::C1(__f0) => {
let mut v_214: Tstrata_types_Result_167bf30b;
v_214 = __f0.clone();
r_220 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_o16(v_214, x_213);
}
_ => {
__nm_trap();
}
}
}
x_221 = r_220;
{ let __nm_s = x_164.clone();
match &*__nm_s.v {
__nm_Tstd_Option_78b57157::C0 => {
r_228 = x_221;
}
__nm_Tstd_Option_78b57157::C1(__f0) => {
let mut v_222: Tstrata_types_Result_57d588d1;
v_222 = __f0.clone();
r_228 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_o17(v_222, x_221);
}
_ => {
__nm_trap();
}
}
}
x_229 = r_228;
t_230 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_k2303b45c();
t_231 = t_230;
t_233 = 0u64;
t_234 = (x_229.len() as u64);
'l_L_235: loop {
__nm_tick("strata.kernel.json.de.types.TenantOperationDef");
let mut t_232: Tstd_Tuple2_c93ae201;
let mut r_239: Tstd_Option_28373926;
if ((((t_233) >= (t_234)) as u8)) != 0 {
break 'l_L_235;
} else {
}
t_232 = x_229[__nm_ix(t_233)].clone();
{ let __nm_s = t_231.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_239 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_232)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_236: Tstd_Tuple2_c93ae201;
v_236 = __f0.clone();
r_239 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_o18(t_232, v_236, t_231);
}
_ => {
__nm_trap();
}
}
}
t_231 = r_239;
t_233 = (t_233).wrapping_add(1u64);
}
{ let __nm_s = t_231;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
r_282 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_o4(x_110, x_117, x_125, x_132, x_140, x_148, x_156, x_164);
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_281: Tstd_Tuple2_c93ae201;
v_281 = __f0;
r_282 = Tstrata_types_Result_ff1d8be6 { v: Arc::new(__nm_Tstrata_types_Result_ff1d8be6::C1(v_281.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_283 = r_282;
return r_283;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_o4(mut x_110: Tstd_Option_7644f3f6, mut x_117: Tstd_Option_f2e77094, mut x_125: Tstd_Option_506cf41f, mut x_132: Tstd_Option_c0385737, mut x_140: Tstd_Option_b2c30a6d, mut x_148: Tstd_Option_19fe1e67, mut x_156: Tstd_Option_2f576959, mut x_164: Tstd_Option_78b57157) -> Tstrata_types_Result_ff1d8be6 {
let mut r_241: Tstrata_types_Result_f42fbd00;
let mut r_280: Tstrata_types_Result_ff1d8be6;
let mut r_282: Tstrata_types_Result_ff1d8be6;
{ let __nm_s = x_110;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7644f3f6::C0 => {
r_241 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_k596fca38();
}
__nm_Tstd_Option_7644f3f6::C1(__f0) => {
let mut v_240: Tstrata_types_Result_f42fbd00;
v_240 = __f0;
r_241 = v_240;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_241;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f42fbd00::C0(__f0) => {
let mut v_242: Tstrata_types_TenantOperationId;
let mut r_244: Tstrata_types_Result_bf59562b;
let mut r_278: Tstrata_types_Result_ff1d8be6;
v_242 = __f0;
{ let __nm_s = x_117;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_244 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_kc6d9aa1c();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_243: Tstrata_types_Result_bf59562b;
v_243 = __f0;
r_244 = v_243;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_244;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_245: Arc<String>;
let mut r_247: Tstrata_types_Result_bce979f9;
let mut r_276: Tstrata_types_Result_ff1d8be6;
v_245 = __f0;
{ let __nm_s = x_125;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_506cf41f::C0 => {
r_247 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_kf4d86f8b();
}
__nm_Tstd_Option_506cf41f::C1(__f0) => {
let mut v_246: Tstrata_types_Result_bce979f9;
v_246 = __f0;
r_247 = v_246;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_247;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bce979f9::C0(__f0) => {
let mut v_248: Arc<Vec<Tstrata_types_TenantOperationInput>>;
let mut r_250: Tstrata_types_Result_ede2cbba;
let mut r_274: Tstrata_types_Result_ff1d8be6;
v_248 = __f0;
{ let __nm_s = x_132;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c0385737::C0 => {
r_250 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_k2302d9aa();
}
__nm_Tstd_Option_c0385737::C1(__f0) => {
let mut v_249: Tstrata_types_Result_ede2cbba;
v_249 = __f0;
r_250 = v_249;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_250;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ede2cbba::C0(__f0) => {
let mut v_251: Tstrata_types_TenantOperationInvokers;
let mut r_253: Tstrata_types_Result_a0cd9406;
let mut r_272: Tstrata_types_Result_ff1d8be6;
v_251 = __f0;
{ let __nm_s = x_140;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b2c30a6d::C0 => {
r_253 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_k682875db();
}
__nm_Tstd_Option_b2c30a6d::C1(__f0) => {
let mut v_252: Tstrata_types_Result_a0cd9406;
v_252 = __f0;
r_253 = v_252;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_253;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a0cd9406::C0(__f0) => {
let mut v_254: Tstd_Option_36a743c9;
let mut r_256: Tstrata_types_Result_b596d992;
let mut r_270: Tstrata_types_Result_ff1d8be6;
v_254 = __f0;
{ let __nm_s = x_148;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_19fe1e67::C0 => {
r_256 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_ka861c747();
}
__nm_Tstd_Option_19fe1e67::C1(__f0) => {
let mut v_255: Tstrata_types_Result_b596d992;
v_255 = __f0;
r_256 = v_255;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_256;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b596d992::C0(__f0) => {
let mut v_257: Arc<Vec<Tstrata_types_TenantOperationCondition>>;
let mut r_259: Tstrata_types_Result_167bf30b;
let mut r_268: Tstrata_types_Result_ff1d8be6;
v_257 = __f0;
{ let __nm_s = x_156;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2f576959::C0 => {
r_259 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_k123e5f6f();
}
__nm_Tstd_Option_2f576959::C1(__f0) => {
let mut v_258: Tstrata_types_Result_167bf30b;
v_258 = __f0;
r_259 = v_258;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_259;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_167bf30b::C0(__f0) => {
let mut v_260: Arc<Vec<Tstrata_types_TenantOperationStep>>;
let mut r_262: Tstrata_types_Result_57d588d1;
let mut r_266: Tstrata_types_Result_ff1d8be6;
v_260 = __f0;
{ let __nm_s = x_164;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_78b57157::C0 => {
r_262 = k_strata_kernel_json_de_types_TenantOperat_775f5f87_k83ceeb3e();
}
__nm_Tstd_Option_78b57157::C1(__f0) => {
let mut v_261: Tstrata_types_Result_57d588d1;
v_261 = __f0;
r_262 = v_261;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_262;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_57d588d1::C0(__f0) => {
let mut v_263: Tstd_Option_f2a84d40;
let mut t_264: Tstrata_types_TenantOperationDef;
v_263 = __f0;
t_264 = Tstrata_types_TenantOperationDef { f_0: v_242, f_1: v_245, f_2: v_248, f_3: v_251, f_4: v_254, f_5: v_257, f_6: v_260, f_7: v_263 };
r_266 = Tstrata_types_Result_ff1d8be6 { v: Arc::new(__nm_Tstrata_types_Result_ff1d8be6::C0(t_264)) };
}
__nm_Tstrata_types_Result_57d588d1::C1(__f0) => {
let mut v_265: Arc<String>;
v_265 = __f0;
r_266 = Tstrata_types_Result_ff1d8be6 { v: Arc::new(__nm_Tstrata_types_Result_ff1d8be6::C1(v_265)) };
}
_ => {
__nm_trap();
}
}
}
r_268 = r_266;
}
__nm_Tstrata_types_Result_167bf30b::C1(__f0) => {
let mut v_267: Arc<String>;
v_267 = __f0;
r_268 = Tstrata_types_Result_ff1d8be6 { v: Arc::new(__nm_Tstrata_types_Result_ff1d8be6::C1(v_267)) };
}
_ => {
__nm_trap();
}
}
}
r_270 = r_268;
}
__nm_Tstrata_types_Result_b596d992::C1(__f0) => {
let mut v_269: Arc<String>;
v_269 = __f0;
r_270 = Tstrata_types_Result_ff1d8be6 { v: Arc::new(__nm_Tstrata_types_Result_ff1d8be6::C1(v_269)) };
}
_ => {
__nm_trap();
}
}
}
r_272 = r_270;
}
__nm_Tstrata_types_Result_a0cd9406::C1(__f0) => {
let mut v_271: Arc<String>;
v_271 = __f0;
r_272 = Tstrata_types_Result_ff1d8be6 { v: Arc::new(__nm_Tstrata_types_Result_ff1d8be6::C1(v_271)) };
}
_ => {
__nm_trap();
}
}
}
r_274 = r_272;
}
__nm_Tstrata_types_Result_ede2cbba::C1(__f0) => {
let mut v_273: Arc<String>;
v_273 = __f0;
r_274 = Tstrata_types_Result_ff1d8be6 { v: Arc::new(__nm_Tstrata_types_Result_ff1d8be6::C1(v_273)) };
}
_ => {
__nm_trap();
}
}
}
r_276 = r_274;
}
__nm_Tstrata_types_Result_bce979f9::C1(__f0) => {
let mut v_275: Arc<String>;
v_275 = __f0;
r_276 = Tstrata_types_Result_ff1d8be6 { v: Arc::new(__nm_Tstrata_types_Result_ff1d8be6::C1(v_275)) };
}
_ => {
__nm_trap();
}
}
}
r_278 = r_276;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_277: Arc<String>;
v_277 = __f0;
r_278 = Tstrata_types_Result_ff1d8be6 { v: Arc::new(__nm_Tstrata_types_Result_ff1d8be6::C1(v_277)) };
}
_ => {
__nm_trap();
}
}
}
r_280 = r_278;
}
__nm_Tstrata_types_Result_f42fbd00::C1(__f0) => {
let mut v_279: Arc<String>;
v_279 = __f0;
r_280 = Tstrata_types_Result_ff1d8be6 { v: Arc::new(__nm_Tstrata_types_Result_ff1d8be6::C1(v_279)) };
}
_ => {
__nm_trap();
}
}
}
r_282 = r_280;
return r_282;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_o5(mut v_121: Tstrata_types_Json) -> Tstd_Option_506cf41f {
let mut t_122: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6dd79cf4>;
let mut t_123: Tstrata_types_Result_bce979f9;
let mut r_124: Tstd_Option_506cf41f;
t_122 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_6dd79cf4 { k_strata_kernel_json_de_types_TenantOperat_6fcee2d4(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6dd79cf4>) };
t_123 = k_strata_kernel_json_de_array_8d382415_u(t_122, v_121);
r_124 = Tstd_Option_506cf41f { v: Arc::new(__nm_Tstd_Option_506cf41f::C1(t_123)) };
return r_124;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_o6(mut v_136: Tstrata_types_Json) -> Tstd_Option_b2c30a6d {
let mut t_137: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ca9d6d17>;
let mut t_138: Tstrata_types_Result_a0cd9406;
let mut r_139: Tstd_Option_b2c30a6d;
t_137 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_ca9d6d17 { k_strata_kernel_json_de_types_TenantOperat_7390145a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ca9d6d17>) };
t_138 = k_strata_kernel_json_de_option_818e5e55_u(t_137, v_136);
r_139 = Tstd_Option_b2c30a6d { v: Arc::new(__nm_Tstd_Option_b2c30a6d::C1(t_138)) };
return r_139;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_o7(mut v_144: Tstrata_types_Json) -> Tstd_Option_19fe1e67 {
let mut t_145: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_cedd4f5b>;
let mut t_146: Tstrata_types_Result_b596d992;
let mut r_147: Tstd_Option_19fe1e67;
t_145 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_cedd4f5b { k_strata_kernel_json_de_types_TenantOperat_4fc89e9d(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_cedd4f5b>) };
t_146 = k_strata_kernel_json_de_array_36743d40_u(t_145, v_144);
r_147 = Tstd_Option_19fe1e67 { v: Arc::new(__nm_Tstd_Option_19fe1e67::C1(t_146)) };
return r_147;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_o8(mut v_152: Tstrata_types_Json) -> Tstd_Option_2f576959 {
let mut t_153: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_da31d824>;
let mut t_154: Tstrata_types_Result_167bf30b;
let mut r_155: Tstd_Option_2f576959;
t_153 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_da31d824 { k_strata_kernel_json_de_types_TenantOperat_40999d2d(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_da31d824>) };
t_154 = k_strata_kernel_json_de_array_8c558dc0_u(t_153, v_152);
r_155 = Tstd_Option_2f576959 { v: Arc::new(__nm_Tstd_Option_2f576959::C1(t_154)) };
return r_155;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_775f5f87_o9(mut v_160: Tstrata_types_Json) -> Tstd_Option_78b57157 {
let mut t_161: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_9623d9b1>;
let mut t_162: Tstrata_types_Result_57d588d1;
let mut r_163: Tstd_Option_78b57157;
t_161 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_9623d9b1 { k_strata_kernel_json_de_types_AgentPolicy_237e5e0a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_9623d9b1>) };
t_162 = k_strata_kernel_json_de_option_c37d9fcd_u(t_161, v_160);
r_163 = Tstd_Option_78b57157 { v: Arc::new(__nm_Tstd_Option_78b57157::C1(t_162)) };
return r_163;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_5712cd0c {
let mut r_155: Tstrata_types_Result_5712cd0c;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_155 = k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_59: Tstd_Map_3e2222ea;
v_59 = __f0.clone();
r_155 = k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_o1(v_59);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_kebe87dba();
r_155 = k_strata_kernel_json_de_invalid_5cc463eb_u(a0, t_0);
}
}
}
return r_155;
}

fn k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k0103df00__nm_init() -> Arc<String> {
return Arc::new(String::from("scope"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k0103df00() -> Arc<String> { __nm_konst(5070541635465806829u64, "k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k0103df00", k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k0103df00__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k026d61ed__nm_init() -> Tstrata_types_Result_d99fd6a3 {
return Tstrata_types_Result_d99fd6a3 { v: Arc::new(__nm_Tstrata_types_Result_d99fd6a3::C1(Arc::new(String::from("missing field `owner`")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k026d61ed() -> Tstrata_types_Result_d99fd6a3 { __nm_konst(10972541619937327262u64, "k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k026d61ed", k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k026d61ed__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k04b11565__nm_init() -> Tstrata_types_Result_51e0da99 {
return Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(Arc::new(String::from("missing field `amount`")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k04b11565() -> Tstrata_types_Result_51e0da99 { __nm_konst(11583685899559152216u64, "k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k04b11565", k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k04b11565__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k177d089f__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k177d089f() -> Arc<String> { __nm_konst(9971131923282639838u64, "k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k177d089f", k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k177d089f__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k1fc63960__nm_init() -> Tstd_Option_4f463e53 {
return Tstd_Option_4f463e53 { v: Arc::new(__nm_Tstd_Option_4f463e53::C0) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k1fc63960() -> Tstd_Option_4f463e53 { __nm_konst(254384422491115339u64, "k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k1fc63960", k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k1fc63960__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k282746aa__nm_init() -> Tstrata_types_Result_9f986ba3 {
let mut t_0: Tstd_Option_28e54c83;
t_0 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
return Tstrata_types_Result_9f986ba3 { v: Arc::new(__nm_Tstrata_types_Result_9f986ba3::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k282746aa() -> Tstrata_types_Result_9f986ba3 { __nm_konst(16167256956442714028u64, "k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k282746aa", k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k282746aa__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k364c6b6a__nm_init() -> Tstd_Option_ac79e080 {
return Tstd_Option_ac79e080 { v: Arc::new(__nm_Tstd_Option_ac79e080::C0) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k364c6b6a() -> Tstd_Option_ac79e080 { __nm_konst(11789807463568222735u64, "k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k364c6b6a", k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k364c6b6a__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k40b9c93d__nm_init() -> Tstd_Option_3f3ebfd3 {
return Tstd_Option_3f3ebfd3 { v: Arc::new(__nm_Tstd_Option_3f3ebfd3::C0) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k40b9c93d() -> Tstd_Option_3f3ebfd3 { __nm_konst(15956222109528902261u64, "k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k40b9c93d", k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k40b9c93d__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k41438ba8__nm_init() -> Tstrata_types_Result_142d2a70 {
return Tstrata_types_Result_142d2a70 { v: Arc::new(__nm_Tstrata_types_Result_142d2a70::C1(Arc::new(String::from("invalid length 1, expected struct TenantOperationLeg with 4 elements")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k41438ba8() -> Tstrata_types_Result_142d2a70 { __nm_konst(5042934787447141393u64, "k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k41438ba8", k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k41438ba8__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k50808a21__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k50808a21() -> Tstd_Option_28373926 { __nm_konst(14305852477926070979u64, "k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k50808a21", k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k50808a21__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k702da9ae__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k702da9ae() -> Arc<String> { __nm_konst(4828486443707418284u64, "k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k702da9ae", k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k702da9ae__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k8b056d47__nm_init() -> Tstrata_types_Result_142d2a70 {
return Tstrata_types_Result_142d2a70 { v: Arc::new(__nm_Tstrata_types_Result_142d2a70::C1(Arc::new(String::from("missing field `unit`")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k8b056d47() -> Tstrata_types_Result_142d2a70 { __nm_konst(12389584108867289871u64, "k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k8b056d47", k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k8b056d47__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k90257468__nm_init() -> Tstd_Option_d2feeeb0 {
return Tstd_Option_d2feeeb0 { v: Arc::new(__nm_Tstd_Option_d2feeeb0::C0) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k90257468() -> Tstd_Option_d2feeeb0 { __nm_konst(10502249638857964380u64, "k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k90257468", k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k90257468__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k915f2893__nm_init() -> Arc<String> {
return Arc::new(String::from("owner"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k915f2893() -> Arc<String> { __nm_konst(6947604758766601808u64, "k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k915f2893", k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k915f2893__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k94731eb6__nm_init() -> Tstrata_types_Result_d99fd6a3 {
return Tstrata_types_Result_d99fd6a3 { v: Arc::new(__nm_Tstrata_types_Result_d99fd6a3::C1(Arc::new(String::from("invalid length 0, expected struct TenantOperationLeg with 4 elements")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k94731eb6() -> Tstrata_types_Result_d99fd6a3 { __nm_konst(17473061861049464407u64, "k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k94731eb6", k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k94731eb6__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_kb0d111f9__nm_init() -> Arc<String> {
return Arc::new(String::from("unit"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_kb0d111f9() -> Arc<String> { __nm_konst(1731065009787621169u64, "k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_kb0d111f9", k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_kb0d111f9__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_kbc68a21a__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_kbc68a21a() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(5072684041398486859u64, "k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_kbc68a21a", k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_kbc68a21a__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_kd8ec7703__nm_init() -> Arc<String> {
return Arc::new(String::from("amount"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_kd8ec7703() -> Arc<String> { __nm_konst(13498962352992728301u64, "k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_kd8ec7703", k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_kd8ec7703__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_kebe87dba__nm_init() -> Arc<String> {
return Arc::new(String::from("struct TenantOperationLeg"));
}

pub fn k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_kebe87dba() -> Arc<String> { __nm_konst(16764549005315580026u64, "k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_kebe87dba", k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_kebe87dba__nm_init) }

fn k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_kf44239e2__nm_init() -> Tstrata_types_Result_51e0da99 {
return Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(Arc::new(String::from("invalid length 3, expected struct TenantOperationLeg with 4 elements")))) };
}

pub fn k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_kf44239e2() -> Tstrata_types_Result_51e0da99 { __nm_konst(5434753293689347880u64, "k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_kf44239e2", k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_kf44239e2__nm_init) }

pub fn k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_5712cd0c {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_d99fd6a3;
let mut x_15: Tstrata_types_Result_d99fd6a3;
let mut r_58: Tstrata_types_Result_5712cd0c;
let mut r_155: Tstrata_types_Result_5712cd0c;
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
__nm_fail("strata.kernel.json.de.types.TenantOperationLeg", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_types_TenantOperat_3276e857(t_13);
} else {
r_14 = k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k94731eb6();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d99fd6a3::C0(__f0) => {
let mut v_16: Tstrata_types_TenantOperationPostingOwner;
let mut t_17: Big;
let mut t_18: u8;
let mut r_22: Tstrata_types_Result_142d2a70;
let mut x_23: Tstrata_types_Result_142d2a70;
let mut r_56: Tstrata_types_Result_5712cd0c;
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
__nm_fail("strata.kernel.json.de.types.TenantOperationLeg", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_21 = v_7[__nm_ix(((__nm_btos(t_19)) as u64))].clone();
r_22 = k_strata_kernel_json_de_types_LedgerUnit_ed5ae112(t_21);
} else {
r_22 = k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k41438ba8();
}
x_23 = r_22;
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_142d2a70::C0(__f0) => {
let mut v_24: Tstrata_types_LedgerUnit;
let mut t_25: Big;
let mut t_26: u8;
let mut r_31: Tstrata_types_Result_9f986ba3;
let mut x_32: Tstrata_types_Result_9f986ba3;
let mut r_54: Tstrata_types_Result_5712cd0c;
v_24 = __f0;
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
__nm_fail("strata.kernel.json.de.types.TenantOperationLeg", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_30 = v_7[__nm_ix(((__nm_btos(t_28)) as u64))].clone();
r_31 = k_strata_kernel_json_de_option_2f131468_u(t_27, t_30);
} else {
r_31 = k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k282746aa();
}
x_32 = r_31;
{ let __nm_s = x_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
let mut v_33: Tstd_Option_28e54c83;
let mut t_34: Big;
let mut t_35: u8;
let mut r_39: Tstrata_types_Result_51e0da99;
let mut x_40: Tstrata_types_Result_51e0da99;
let mut r_52: Tstrata_types_Result_5712cd0c;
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
__nm_fail("strata.kernel.json.de.types.TenantOperationLeg", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_38 = {v_7}[__nm_ix(((__nm_btos(t_36)) as u64))].clone();
r_39 = k_strata_kernel_json_de_types_Expr_5fe5a722(t_38);
} else {
r_39 = k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_kf44239e2();
}
x_40 = r_39;
{ let __nm_s = x_40;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_41: Tstrata_types_Expr;
let mut t_42: Big;
let mut t_43: u8;
let mut r_50: Tstrata_types_Result_5712cd0c;
v_41 = __f0;
t_42 = Big::S(4i64);
t_43 = __nm_blt(t_42, x_8.clone());
if (t_43) != 0 {
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
let mut t_48: Arc<String>;
t_44 = k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k702da9ae();
t_45 = __nm_bdec(x_8);
t_46 = __nm_cat(t_44, &*{t_45});
t_47 = k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k177d089f();
t_48 = __nm_cat(t_46, &*{t_47});
r_50 = Tstrata_types_Result_5712cd0c { v: Arc::new(__nm_Tstrata_types_Result_5712cd0c::C1(t_48)) };
} else {
let mut t_49: Tstrata_types_TenantOperationLeg;
t_49 = Tstrata_types_TenantOperationLeg { f_0: v_16, f_1: v_24, f_2: v_33, f_3: v_41 };
r_50 = Tstrata_types_Result_5712cd0c { v: Arc::new(__nm_Tstrata_types_Result_5712cd0c::C0(t_49)) };
}
r_52 = r_50;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_51: Arc<String>;
v_51 = __f0;
r_52 = Tstrata_types_Result_5712cd0c { v: Arc::new(__nm_Tstrata_types_Result_5712cd0c::C1(v_51)) };
}
_ => {
__nm_trap();
}
}
}
r_54 = r_52;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
let mut v_53: Arc<String>;
v_53 = __f0;
r_54 = Tstrata_types_Result_5712cd0c { v: Arc::new(__nm_Tstrata_types_Result_5712cd0c::C1(v_53)) };
}
_ => {
__nm_trap();
}
}
}
r_56 = r_54;
}
__nm_Tstrata_types_Result_142d2a70::C1(__f0) => {
let mut v_55: Arc<String>;
v_55 = __f0;
r_56 = Tstrata_types_Result_5712cd0c { v: Arc::new(__nm_Tstrata_types_Result_5712cd0c::C1(v_55)) };
}
_ => {
__nm_trap();
}
}
}
r_58 = r_56;
}
__nm_Tstrata_types_Result_d99fd6a3::C1(__f0) => {
let mut v_57: Arc<String>;
v_57 = __f0;
r_58 = Tstrata_types_Result_5712cd0c { v: Arc::new(__nm_Tstrata_types_Result_5712cd0c::C1(v_57)) };
}
_ => {
__nm_trap();
}
}
}
r_155 = r_58;
return r_155;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_o1(mut v_59: Tstd_Map_3e2222ea) -> Tstrata_types_Result_5712cd0c {
let mut t_60: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_61: Arc<String>;
let mut t_62: Tstd_Option_3ee93bd4;
let mut r_65: Tstd_Option_d2feeeb0;
let mut x_66: Tstd_Option_d2feeeb0;
let mut t_67: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_68: Arc<String>;
let mut t_69: Tstd_Option_3ee93bd4;
let mut r_72: Tstd_Option_4f463e53;
let mut x_73: Tstd_Option_4f463e53;
let mut t_74: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_75: Arc<String>;
let mut t_76: Tstd_Option_3ee93bd4;
let mut r_80: Tstd_Option_ac79e080;
let mut x_81: Tstd_Option_ac79e080;
let mut t_82: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_83: Arc<String>;
let mut t_84: Tstd_Option_3ee93bd4;
let mut r_87: Tstd_Option_3f3ebfd3;
let mut x_88: Tstd_Option_3f3ebfd3;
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
let mut r_154: Tstrata_types_Result_5712cd0c;
let mut r_155: Tstrata_types_Result_5712cd0c;
t_60 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_61 = k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k915f2893();
t_62 = k_std_map_get_a108ffd7_u(t_60, v_59.clone(), t_61);
{ let __nm_s = t_62;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_65 = k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k90257468();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_63: Tstrata_types_Json;
let mut t_64: Tstrata_types_Result_d99fd6a3;
v_63 = __f0;
t_64 = k_strata_kernel_json_de_types_TenantOperat_3276e857(v_63);
r_65 = Tstd_Option_d2feeeb0 { v: Arc::new(__nm_Tstd_Option_d2feeeb0::C1(t_64)) };
}
_ => {
__nm_trap();
}
}
}
x_66 = r_65;
t_67 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_68 = k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_kb0d111f9();
t_69 = k_std_map_get_a108ffd7_u(t_67, v_59.clone(), t_68);
{ let __nm_s = t_69;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_72 = k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k1fc63960();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_70: Tstrata_types_Json;
let mut t_71: Tstrata_types_Result_142d2a70;
v_70 = __f0;
t_71 = k_strata_kernel_json_de_types_LedgerUnit_ed5ae112(v_70);
r_72 = Tstd_Option_4f463e53 { v: Arc::new(__nm_Tstd_Option_4f463e53::C1(t_71)) };
}
_ => {
__nm_trap();
}
}
}
x_73 = r_72;
t_74 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_75 = k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k0103df00();
t_76 = k_std_map_get_a108ffd7_u(t_74, v_59.clone(), t_75);
{ let __nm_s = t_76;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_80 = k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k364c6b6a();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_77: Tstrata_types_Json;
let mut t_78: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>;
let mut t_79: Tstrata_types_Result_9f986ba3;
v_77 = __f0;
t_78 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_51e0da99 { k_strata_kernel_json_de_types_Expr_5fe5a722(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>) };
t_79 = k_strata_kernel_json_de_option_2f131468_u(t_78, v_77);
r_80 = Tstd_Option_ac79e080 { v: Arc::new(__nm_Tstd_Option_ac79e080::C1(t_79)) };
}
_ => {
__nm_trap();
}
}
}
x_81 = r_80;
t_82 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_83 = k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_kd8ec7703();
t_84 = k_std_map_get_a108ffd7_u(t_82, v_59, t_83);
{ let __nm_s = t_84;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_87 = k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k40b9c93d();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_85: Tstrata_types_Json;
let mut t_86: Tstrata_types_Result_51e0da99;
v_85 = __f0;
t_86 = k_strata_kernel_json_de_types_Expr_5fe5a722(v_85);
r_87 = Tstd_Option_3f3ebfd3 { v: Arc::new(__nm_Tstd_Option_3f3ebfd3::C1(t_86)) };
}
_ => {
__nm_trap();
}
}
}
x_88 = r_87;
x_89 = k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_kbc68a21a();
{ let __nm_s = x_66.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d2feeeb0::C0 => {
r_96 = x_89;
}
__nm_Tstd_Option_d2feeeb0::C1(__f0) => {
let mut v_90: Tstrata_types_Result_d99fd6a3;
let mut r_95: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_90 = __f0.clone();
{ let __nm_s = v_90;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d99fd6a3::C0(__f0) => {
r_95 = x_89;
}
__nm_Tstrata_types_Result_d99fd6a3::C1(__f0) => {
let mut v_92: Arc<String>;
let mut t_93: Arc<String>;
let mut t_94: Tstd_Tuple2_c93ae201;
v_92 = __f0;
t_93 = k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k915f2893();
t_94 = Tstd_Tuple2_c93ae201 { f_0: t_93, f_1: v_92 };
r_95 = { let mut __t = x_89; let __v = t_94; __nm_push("strata.kernel.json.de.types.TenantOperationLeg", &mut __t, __v); __t };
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
__nm_Tstd_Option_4f463e53::C0 => {
r_104 = x_97;
}
__nm_Tstd_Option_4f463e53::C1(__f0) => {
let mut v_98: Tstrata_types_Result_142d2a70;
let mut r_103: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_98 = __f0.clone();
{ let __nm_s = v_98;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_142d2a70::C0(__f0) => {
r_103 = x_97;
}
__nm_Tstrata_types_Result_142d2a70::C1(__f0) => {
let mut v_100: Arc<String>;
let mut t_101: Arc<String>;
let mut t_102: Tstd_Tuple2_c93ae201;
v_100 = __f0;
t_101 = k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_kb0d111f9();
t_102 = Tstd_Tuple2_c93ae201 { f_0: t_101, f_1: v_100 };
r_103 = { let mut __t = x_97; let __v = t_102; __nm_push("strata.kernel.json.de.types.TenantOperationLeg", &mut __t, __v); __t };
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
__nm_Tstd_Option_ac79e080::C0 => {
r_112 = x_105;
}
__nm_Tstd_Option_ac79e080::C1(__f0) => {
let mut v_106: Tstrata_types_Result_9f986ba3;
let mut r_111: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_106 = __f0.clone();
{ let __nm_s = v_106;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
r_111 = x_105;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
let mut v_108: Arc<String>;
let mut t_109: Arc<String>;
let mut t_110: Tstd_Tuple2_c93ae201;
v_108 = __f0;
t_109 = k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k0103df00();
t_110 = Tstd_Tuple2_c93ae201 { f_0: t_109, f_1: v_108 };
r_111 = { let mut __t = x_105; let __v = t_110; __nm_push("strata.kernel.json.de.types.TenantOperationLeg", &mut __t, __v); __t };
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
__nm_Tstd_Option_3f3ebfd3::C0 => {
r_120 = x_113;
}
__nm_Tstd_Option_3f3ebfd3::C1(__f0) => {
let mut v_114: Tstrata_types_Result_51e0da99;
let mut r_119: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_114 = __f0.clone();
{ let __nm_s = v_114;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
r_119 = x_113;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_116: Arc<String>;
let mut t_117: Arc<String>;
let mut t_118: Tstd_Tuple2_c93ae201;
v_116 = __f0;
t_117 = k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_kd8ec7703();
t_118 = Tstd_Tuple2_c93ae201 { f_0: t_117, f_1: v_116 };
r_119 = { let mut __t = x_113; let __v = t_118; __nm_push("strata.kernel.json.de.types.TenantOperationLeg", &mut __t, __v); __t };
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
t_122 = k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k50808a21();
t_123 = t_122;
t_125 = 0u64;
t_126 = (x_121.len() as u64);
'l_L_127: loop {
__nm_tick("strata.kernel.json.de.types.TenantOperationLeg");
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
r_154 = k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_o2(x_66, x_73, x_81, x_88);
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_153: Tstd_Tuple2_c93ae201;
v_153 = __f0;
r_154 = Tstrata_types_Result_5712cd0c { v: Arc::new(__nm_Tstrata_types_Result_5712cd0c::C1(v_153.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_155 = r_154;
return r_155;
}

pub fn k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_o2(mut x_66: Tstd_Option_d2feeeb0, mut x_73: Tstd_Option_4f463e53, mut x_81: Tstd_Option_ac79e080, mut x_88: Tstd_Option_3f3ebfd3) -> Tstrata_types_Result_5712cd0c {
let mut r_133: Tstrata_types_Result_d99fd6a3;
let mut r_152: Tstrata_types_Result_5712cd0c;
let mut r_154: Tstrata_types_Result_5712cd0c;
{ let __nm_s = x_66;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d2feeeb0::C0 => {
r_133 = k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k026d61ed();
}
__nm_Tstd_Option_d2feeeb0::C1(__f0) => {
let mut v_132: Tstrata_types_Result_d99fd6a3;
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
__nm_Tstrata_types_Result_d99fd6a3::C0(__f0) => {
let mut v_134: Tstrata_types_TenantOperationPostingOwner;
let mut r_136: Tstrata_types_Result_142d2a70;
let mut r_150: Tstrata_types_Result_5712cd0c;
v_134 = __f0;
{ let __nm_s = x_73;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4f463e53::C0 => {
r_136 = k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k8b056d47();
}
__nm_Tstd_Option_4f463e53::C1(__f0) => {
let mut v_135: Tstrata_types_Result_142d2a70;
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
__nm_Tstrata_types_Result_142d2a70::C0(__f0) => {
let mut v_137: Tstrata_types_LedgerUnit;
let mut r_139: Tstrata_types_Result_9f986ba3;
let mut r_148: Tstrata_types_Result_5712cd0c;
v_137 = __f0;
{ let __nm_s = x_81;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac79e080::C0 => {
r_139 = k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k282746aa();
}
__nm_Tstd_Option_ac79e080::C1(__f0) => {
let mut v_138: Tstrata_types_Result_9f986ba3;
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
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
let mut v_140: Tstd_Option_28e54c83;
let mut r_142: Tstrata_types_Result_51e0da99;
let mut r_146: Tstrata_types_Result_5712cd0c;
v_140 = __f0;
{ let __nm_s = x_88;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3f3ebfd3::C0 => {
r_142 = k_strata_kernel_json_de_types_TenantOperat_ccfcd1b5_k04b11565();
}
__nm_Tstd_Option_3f3ebfd3::C1(__f0) => {
let mut v_141: Tstrata_types_Result_51e0da99;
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
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_143: Tstrata_types_Expr;
let mut t_144: Tstrata_types_TenantOperationLeg;
v_143 = __f0;
t_144 = Tstrata_types_TenantOperationLeg { f_0: v_134, f_1: v_137, f_2: v_140, f_3: v_143 };
r_146 = Tstrata_types_Result_5712cd0c { v: Arc::new(__nm_Tstrata_types_Result_5712cd0c::C0(t_144)) };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_145: Arc<String>;
v_145 = __f0;
r_146 = Tstrata_types_Result_5712cd0c { v: Arc::new(__nm_Tstrata_types_Result_5712cd0c::C1(v_145)) };
}
_ => {
__nm_trap();
}
}
}
r_148 = r_146;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
let mut v_147: Arc<String>;
v_147 = __f0;
r_148 = Tstrata_types_Result_5712cd0c { v: Arc::new(__nm_Tstrata_types_Result_5712cd0c::C1(v_147)) };
}
_ => {
__nm_trap();
}
}
}
r_150 = r_148;
}
__nm_Tstrata_types_Result_142d2a70::C1(__f0) => {
let mut v_149: Arc<String>;
v_149 = __f0;
r_150 = Tstrata_types_Result_5712cd0c { v: Arc::new(__nm_Tstrata_types_Result_5712cd0c::C1(v_149)) };
}
_ => {
__nm_trap();
}
}
}
r_152 = r_150;
}
__nm_Tstrata_types_Result_d99fd6a3::C1(__f0) => {
let mut v_151: Arc<String>;
v_151 = __f0;
r_152 = Tstrata_types_Result_5712cd0c { v: Arc::new(__nm_Tstrata_types_Result_5712cd0c::C1(v_151)) };
}
_ => {
__nm_trap();
}
}
}
r_154 = r_152;
return r_154;
}

pub fn k_strata_kernel_json_de_types_UiAuth_6b736923(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_4e50a10e {
let mut r_60: Tstrata_types_Result_4e50a10e;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_5: Arc<String>;
let mut x_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: u8;
let mut r_16: Tstrata_types_Result_4e50a10e;
v_5 = __f0.clone();
x_6 = v_5;
t_7 = k_strata_kernel_json_de_types_UiAuth_6b736923_ka313e18e();
t_8 = __nm_seq(&*{x_6.clone()}, &*{t_7});
if (t_8) != 0 {
r_16 = k_strata_kernel_json_de_types_UiAuth_6b736923_k9f051cf9();
} else {
let mut t_9: Arc<String>;
let mut t_10: u8;
let mut r_15: Tstrata_types_Result_4e50a10e;
t_9 = k_strata_kernel_json_de_types_UiAuth_6b736923_k9f621e32();
t_10 = __nm_seq(&*{x_6.clone()}, &*{t_9});
if (t_10) != 0 {
r_15 = k_strata_kernel_json_de_types_UiAuth_6b736923_k346ba38f();
} else {
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
t_11 = k_strata_kernel_json_de_types_UiAuth_6b736923_k4496a1ff();
t_12 = __nm_cat(t_11, &*{x_6});
t_13 = k_strata_kernel_json_de_types_UiAuth_6b736923_k5e35b5e2();
t_14 = __nm_cat(t_12, &*{t_13});
r_15 = Tstrata_types_Result_4e50a10e { v: Arc::new(__nm_Tstrata_types_Result_4e50a10e::C1(t_14)) };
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
let mut r_59: Tstrata_types_Result_4e50a10e;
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
let mut r_58: Tstrata_types_Result_4e50a10e;
t_23 = k_std_map_entries_cdcfb600(v_19);
t_24 = Big::S(0i64);
t_25 = __nm_bofu((((t_23.len() as u64)) as u128));
if (((__nm_blt(t_24.clone(), Big::S(0i64))) | (__nm_ble(t_25, t_24.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiAuth", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_26 = {t_23}[__nm_ix(((__nm_btos(t_24)) as u64))].clone();
t_27 = k_strata_kernel_json_de_types_UiAuth_6b736923_ka313e18e();
t_28 = __nm_seq(&*{t_26.f_0.clone()}, &*{t_27});
if (t_28) != 0 {
let mut r_39: Tstrata_types_Result_4e50a10e;
{ let __nm_s = t_26.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_39 = k_strata_kernel_json_de_types_UiAuth_6b736923_k9f051cf9();
}
_ => {
let mut t_30: Arc<String>;
t_30 = k_strata_kernel_json_de_types_UiAuth_6b736923_kcc98102b();
r_39 = k_strata_kernel_json_de_invalid_e917f706_u(t_26.f_1, t_30);
}
}
}
r_58 = r_39;
} else {
let mut t_40: Arc<String>;
let mut t_41: u8;
let mut r_57: Tstrata_types_Result_4e50a10e;
t_40 = k_strata_kernel_json_de_types_UiAuth_6b736923_k9f621e32();
t_41 = __nm_seq(&*{t_26.f_0.clone()}, &*{t_40});
if (t_41) != 0 {
let mut r_52: Tstrata_types_Result_4e50a10e;
{ let __nm_s = t_26.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_52 = k_strata_kernel_json_de_types_UiAuth_6b736923_k346ba38f();
}
_ => {
let mut t_43: Arc<String>;
t_43 = k_strata_kernel_json_de_types_UiAuth_6b736923_kcc98102b();
r_52 = k_strata_kernel_json_de_invalid_e917f706_u(t_26.f_1, t_43);
}
}
}
r_57 = r_52;
} else {
let mut t_53: Arc<String>;
let mut t_54: Arc<String>;
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
t_53 = k_strata_kernel_json_de_types_UiAuth_6b736923_k4496a1ff();
t_54 = __nm_cat(t_53, &*{t_26.f_0});
t_55 = k_strata_kernel_json_de_types_UiAuth_6b736923_k5e35b5e2();
t_56 = __nm_cat(t_54, &*{t_55});
r_57 = Tstrata_types_Result_4e50a10e { v: Arc::new(__nm_Tstrata_types_Result_4e50a10e::C1(t_56)) };
}
r_58 = r_57;
}
r_59 = r_58;
} else {
r_59 = k_strata_kernel_json_de_types_UiAuth_6b736923_k98e9de49();
}
r_60 = r_59;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_UiAuth_6b736923_k1b8ae414();
r_60 = k_strata_kernel_json_de_invalid_e917f706_u(a0, t_0);
}
}
}
return r_60;
}

fn k_strata_kernel_json_de_types_UiAuth_6b736923_k1b8ae414__nm_init() -> Arc<String> {
return Arc::new(String::from("string or map"));
}

pub fn k_strata_kernel_json_de_types_UiAuth_6b736923_k1b8ae414() -> Arc<String> { __nm_konst(7990570233533392937u64, "k_strata_kernel_json_de_types_UiAuth_6b736923_k1b8ae414", k_strata_kernel_json_de_types_UiAuth_6b736923_k1b8ae414__nm_init) }

fn k_strata_kernel_json_de_types_UiAuth_6b736923_k346ba38f__nm_init() -> Tstrata_types_Result_4e50a10e {
let mut t_0: Tstrata_types_UiAuth;
t_0 = Tstrata_types_UiAuth { v: Arc::new(__nm_Tstrata_types_UiAuth::C1) };
return Tstrata_types_Result_4e50a10e { v: Arc::new(__nm_Tstrata_types_Result_4e50a10e::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiAuth_6b736923_k346ba38f() -> Tstrata_types_Result_4e50a10e { __nm_konst(8516836046061583727u64, "k_strata_kernel_json_de_types_UiAuth_6b736923_k346ba38f", k_strata_kernel_json_de_types_UiAuth_6b736923_k346ba38f__nm_init) }

fn k_strata_kernel_json_de_types_UiAuth_6b736923_k4496a1ff__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown variant `"));
}

pub fn k_strata_kernel_json_de_types_UiAuth_6b736923_k4496a1ff() -> Arc<String> { __nm_konst(14784419420983300227u64, "k_strata_kernel_json_de_types_UiAuth_6b736923_k4496a1ff", k_strata_kernel_json_de_types_UiAuth_6b736923_k4496a1ff__nm_init) }

fn k_strata_kernel_json_de_types_UiAuth_6b736923_k5e35b5e2__nm_init() -> Arc<String> {
return Arc::new(String::from("`, expected `anyone` or `session`"));
}

pub fn k_strata_kernel_json_de_types_UiAuth_6b736923_k5e35b5e2() -> Arc<String> { __nm_konst(15187589717136103641u64, "k_strata_kernel_json_de_types_UiAuth_6b736923_k5e35b5e2", k_strata_kernel_json_de_types_UiAuth_6b736923_k5e35b5e2__nm_init) }

fn k_strata_kernel_json_de_types_UiAuth_6b736923_k98e9de49__nm_init() -> Tstrata_types_Result_4e50a10e {
return Tstrata_types_Result_4e50a10e { v: Arc::new(__nm_Tstrata_types_Result_4e50a10e::C1(Arc::new(String::from("invalid value: map, expected map with a single key")))) };
}

pub fn k_strata_kernel_json_de_types_UiAuth_6b736923_k98e9de49() -> Tstrata_types_Result_4e50a10e { __nm_konst(6209354773244928141u64, "k_strata_kernel_json_de_types_UiAuth_6b736923_k98e9de49", k_strata_kernel_json_de_types_UiAuth_6b736923_k98e9de49__nm_init) }

fn k_strata_kernel_json_de_types_UiAuth_6b736923_k9f051cf9__nm_init() -> Tstrata_types_Result_4e50a10e {
let mut t_0: Tstrata_types_UiAuth;
t_0 = Tstrata_types_UiAuth { v: Arc::new(__nm_Tstrata_types_UiAuth::C0) };
return Tstrata_types_Result_4e50a10e { v: Arc::new(__nm_Tstrata_types_Result_4e50a10e::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiAuth_6b736923_k9f051cf9() -> Tstrata_types_Result_4e50a10e { __nm_konst(3680249751542515598u64, "k_strata_kernel_json_de_types_UiAuth_6b736923_k9f051cf9", k_strata_kernel_json_de_types_UiAuth_6b736923_k9f051cf9__nm_init) }

fn k_strata_kernel_json_de_types_UiAuth_6b736923_k9f621e32__nm_init() -> Arc<String> {
return Arc::new(String::from("session"));
}

pub fn k_strata_kernel_json_de_types_UiAuth_6b736923_k9f621e32() -> Arc<String> { __nm_konst(12767199802955837180u64, "k_strata_kernel_json_de_types_UiAuth_6b736923_k9f621e32", k_strata_kernel_json_de_types_UiAuth_6b736923_k9f621e32__nm_init) }

fn k_strata_kernel_json_de_types_UiAuth_6b736923_ka313e18e__nm_init() -> Arc<String> {
return Arc::new(String::from("anyone"));
}

pub fn k_strata_kernel_json_de_types_UiAuth_6b736923_ka313e18e() -> Arc<String> { __nm_konst(4834172773838609729u64, "k_strata_kernel_json_de_types_UiAuth_6b736923_ka313e18e", k_strata_kernel_json_de_types_UiAuth_6b736923_ka313e18e__nm_init) }

fn k_strata_kernel_json_de_types_UiAuth_6b736923_kcc98102b__nm_init() -> Arc<String> {
return Arc::new(String::from("unit"));
}

pub fn k_strata_kernel_json_de_types_UiAuth_6b736923_kcc98102b() -> Arc<String> { __nm_konst(13719483324575093501u64, "k_strata_kernel_json_de_types_UiAuth_6b736923_kcc98102b", k_strata_kernel_json_de_types_UiAuth_6b736923_kcc98102b__nm_init) }

fn k_strata_kernel_json_de_types_UiControl_a058f67c_k0c24c572__nm_init() -> Tstrata_types_Result_aa077a26 {
let mut t_0: Tstrata_types_UiControl;
t_0 = Tstrata_types_UiControl { v: Arc::new(__nm_Tstrata_types_UiControl::C5) };
return Tstrata_types_Result_aa077a26 { v: Arc::new(__nm_Tstrata_types_Result_aa077a26::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiControl_a058f67c_k0c24c572() -> Tstrata_types_Result_aa077a26 { __nm_konst(14548592315095111039u64, "k_strata_kernel_json_de_types_UiControl_a058f67c_k0c24c572", k_strata_kernel_json_de_types_UiControl_a058f67c_k0c24c572__nm_init) }

fn k_strata_kernel_json_de_types_UiControl_a058f67c_k3174e84f__nm_init() -> Tstrata_types_Result_aa077a26 {
let mut t_0: Tstrata_types_UiControl;
t_0 = Tstrata_types_UiControl { v: Arc::new(__nm_Tstrata_types_UiControl::C3) };
return Tstrata_types_Result_aa077a26 { v: Arc::new(__nm_Tstrata_types_Result_aa077a26::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiControl_a058f67c_k3174e84f() -> Tstrata_types_Result_aa077a26 { __nm_konst(8085969420501842293u64, "k_strata_kernel_json_de_types_UiControl_a058f67c_k3174e84f", k_strata_kernel_json_de_types_UiControl_a058f67c_k3174e84f__nm_init) }

fn k_strata_kernel_json_de_types_UiControl_a058f67c_k32842f82__nm_init() -> Arc<String> {
return Arc::new(String::from("unit"));
}

pub fn k_strata_kernel_json_de_types_UiControl_a058f67c_k32842f82() -> Arc<String> { __nm_konst(5689552819491372115u64, "k_strata_kernel_json_de_types_UiControl_a058f67c_k32842f82", k_strata_kernel_json_de_types_UiControl_a058f67c_k32842f82__nm_init) }

fn k_strata_kernel_json_de_types_UiControl_a058f67c_k32af4b94__nm_init() -> Arc<String> {
return Arc::new(String::from("textarea"));
}

pub fn k_strata_kernel_json_de_types_UiControl_a058f67c_k32af4b94() -> Arc<String> { __nm_konst(4082455561042847839u64, "k_strata_kernel_json_de_types_UiControl_a058f67c_k32af4b94", k_strata_kernel_json_de_types_UiControl_a058f67c_k32af4b94__nm_init) }

fn k_strata_kernel_json_de_types_UiControl_a058f67c_k339090dd__nm_init() -> Tstrata_types_Result_aa077a26 {
let mut t_0: Tstrata_types_UiControl;
t_0 = Tstrata_types_UiControl { v: Arc::new(__nm_Tstrata_types_UiControl::C1) };
return Tstrata_types_Result_aa077a26 { v: Arc::new(__nm_Tstrata_types_Result_aa077a26::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiControl_a058f67c_k339090dd() -> Tstrata_types_Result_aa077a26 { __nm_konst(17853766310736494642u64, "k_strata_kernel_json_de_types_UiControl_a058f67c_k339090dd", k_strata_kernel_json_de_types_UiControl_a058f67c_k339090dd__nm_init) }

fn k_strata_kernel_json_de_types_UiControl_a058f67c_k3ac3259b__nm_init() -> Tstrata_types_Result_aa077a26 {
let mut t_0: Tstrata_types_UiControl;
t_0 = Tstrata_types_UiControl { v: Arc::new(__nm_Tstrata_types_UiControl::C2) };
return Tstrata_types_Result_aa077a26 { v: Arc::new(__nm_Tstrata_types_Result_aa077a26::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiControl_a058f67c_k3ac3259b() -> Tstrata_types_Result_aa077a26 { __nm_konst(7315853432964134143u64, "k_strata_kernel_json_de_types_UiControl_a058f67c_k3ac3259b", k_strata_kernel_json_de_types_UiControl_a058f67c_k3ac3259b__nm_init) }

fn k_strata_kernel_json_de_types_UiControl_a058f67c_k451c7560__nm_init() -> Arc<String> {
return Arc::new(String::from("password"));
}

pub fn k_strata_kernel_json_de_types_UiControl_a058f67c_k451c7560() -> Arc<String> { __nm_konst(10982841461334066372u64, "k_strata_kernel_json_de_types_UiControl_a058f67c_k451c7560", k_strata_kernel_json_de_types_UiControl_a058f67c_k451c7560__nm_init) }

fn k_strata_kernel_json_de_types_UiControl_a058f67c_k49cb5af7__nm_init() -> Arc<String> {
return Arc::new(String::from("string or map"));
}

pub fn k_strata_kernel_json_de_types_UiControl_a058f67c_k49cb5af7() -> Arc<String> { __nm_konst(7754713429002015962u64, "k_strata_kernel_json_de_types_UiControl_a058f67c_k49cb5af7", k_strata_kernel_json_de_types_UiControl_a058f67c_k49cb5af7__nm_init) }

fn k_strata_kernel_json_de_types_UiControl_a058f67c_k6ac0f822__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown variant `"));
}

pub fn k_strata_kernel_json_de_types_UiControl_a058f67c_k6ac0f822() -> Arc<String> { __nm_konst(14507131187254787743u64, "k_strata_kernel_json_de_types_UiControl_a058f67c_k6ac0f822", k_strata_kernel_json_de_types_UiControl_a058f67c_k6ac0f822__nm_init) }

fn k_strata_kernel_json_de_types_UiControl_a058f67c_k80906d93__nm_init() -> Arc<String> {
return Arc::new(String::from("radio"));
}

pub fn k_strata_kernel_json_de_types_UiControl_a058f67c_k80906d93() -> Arc<String> { __nm_konst(4240539921220147445u64, "k_strata_kernel_json_de_types_UiControl_a058f67c_k80906d93", k_strata_kernel_json_de_types_UiControl_a058f67c_k80906d93__nm_init) }

fn k_strata_kernel_json_de_types_UiControl_a058f67c_k865c50f1__nm_init() -> Tstrata_types_Result_aa077a26 {
let mut t_0: Tstrata_types_UiControl;
t_0 = Tstrata_types_UiControl { v: Arc::new(__nm_Tstrata_types_UiControl::C7) };
return Tstrata_types_Result_aa077a26 { v: Arc::new(__nm_Tstrata_types_Result_aa077a26::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiControl_a058f67c_k865c50f1() -> Tstrata_types_Result_aa077a26 { __nm_konst(9451060786471218127u64, "k_strata_kernel_json_de_types_UiControl_a058f67c_k865c50f1", k_strata_kernel_json_de_types_UiControl_a058f67c_k865c50f1__nm_init) }

fn k_strata_kernel_json_de_types_UiControl_a058f67c_k885e00af__nm_init() -> Tstrata_types_Result_aa077a26 {
return Tstrata_types_Result_aa077a26 { v: Arc::new(__nm_Tstrata_types_Result_aa077a26::C1(Arc::new(String::from("invalid value: map, expected map with a single key")))) };
}

pub fn k_strata_kernel_json_de_types_UiControl_a058f67c_k885e00af() -> Tstrata_types_Result_aa077a26 { __nm_konst(7376133484033529914u64, "k_strata_kernel_json_de_types_UiControl_a058f67c_k885e00af", k_strata_kernel_json_de_types_UiControl_a058f67c_k885e00af__nm_init) }

fn k_strata_kernel_json_de_types_UiControl_a058f67c_k91b7cee2__nm_init() -> Arc<String> {
return Arc::new(String::from("`, expected one of `text`, `textarea`, `password`, `checkbox`, `select`, `radio`, `date`, `number`"));
}

pub fn k_strata_kernel_json_de_types_UiControl_a058f67c_k91b7cee2() -> Arc<String> { __nm_konst(9355105714469692209u64, "k_strata_kernel_json_de_types_UiControl_a058f67c_k91b7cee2", k_strata_kernel_json_de_types_UiControl_a058f67c_k91b7cee2__nm_init) }

fn k_strata_kernel_json_de_types_UiControl_a058f67c_kac398506__nm_init() -> Arc<String> {
return Arc::new(String::from("text"));
}

pub fn k_strata_kernel_json_de_types_UiControl_a058f67c_kac398506() -> Arc<String> { __nm_konst(12355667456639837996u64, "k_strata_kernel_json_de_types_UiControl_a058f67c_kac398506", k_strata_kernel_json_de_types_UiControl_a058f67c_kac398506__nm_init) }

fn k_strata_kernel_json_de_types_UiControl_a058f67c_kaebcccd0__nm_init() -> Arc<String> {
return Arc::new(String::from("number"));
}

pub fn k_strata_kernel_json_de_types_UiControl_a058f67c_kaebcccd0() -> Arc<String> { __nm_konst(7345553035323728201u64, "k_strata_kernel_json_de_types_UiControl_a058f67c_kaebcccd0", k_strata_kernel_json_de_types_UiControl_a058f67c_kaebcccd0__nm_init) }

fn k_strata_kernel_json_de_types_UiControl_a058f67c_kb190ea55__nm_init() -> Tstrata_types_Result_aa077a26 {
let mut t_0: Tstrata_types_UiControl;
t_0 = Tstrata_types_UiControl { v: Arc::new(__nm_Tstrata_types_UiControl::C6) };
return Tstrata_types_Result_aa077a26 { v: Arc::new(__nm_Tstrata_types_Result_aa077a26::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiControl_a058f67c_kb190ea55() -> Tstrata_types_Result_aa077a26 { __nm_konst(15775642949694063508u64, "k_strata_kernel_json_de_types_UiControl_a058f67c_kb190ea55", k_strata_kernel_json_de_types_UiControl_a058f67c_kb190ea55__nm_init) }

fn k_strata_kernel_json_de_types_UiControl_a058f67c_kbe98f6aa__nm_init() -> Arc<String> {
return Arc::new(String::from("select"));
}

pub fn k_strata_kernel_json_de_types_UiControl_a058f67c_kbe98f6aa() -> Arc<String> { __nm_konst(6514239880070462580u64, "k_strata_kernel_json_de_types_UiControl_a058f67c_kbe98f6aa", k_strata_kernel_json_de_types_UiControl_a058f67c_kbe98f6aa__nm_init) }

fn k_strata_kernel_json_de_types_UiControl_a058f67c_kd4c4c3fb__nm_init() -> Arc<String> {
return Arc::new(String::from("checkbox"));
}

pub fn k_strata_kernel_json_de_types_UiControl_a058f67c_kd4c4c3fb() -> Arc<String> { __nm_konst(659941843932912892u64, "k_strata_kernel_json_de_types_UiControl_a058f67c_kd4c4c3fb", k_strata_kernel_json_de_types_UiControl_a058f67c_kd4c4c3fb__nm_init) }

fn k_strata_kernel_json_de_types_UiControl_a058f67c_kd9cdd23b__nm_init() -> Tstrata_types_Result_aa077a26 {
let mut t_0: Tstrata_types_UiControl;
t_0 = Tstrata_types_UiControl { v: Arc::new(__nm_Tstrata_types_UiControl::C4) };
return Tstrata_types_Result_aa077a26 { v: Arc::new(__nm_Tstrata_types_Result_aa077a26::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiControl_a058f67c_kd9cdd23b() -> Tstrata_types_Result_aa077a26 { __nm_konst(2705832236449337052u64, "k_strata_kernel_json_de_types_UiControl_a058f67c_kd9cdd23b", k_strata_kernel_json_de_types_UiControl_a058f67c_kd9cdd23b__nm_init) }

fn k_strata_kernel_json_de_types_UiControl_a058f67c_kecefc048__nm_init() -> Tstrata_types_Result_aa077a26 {
let mut t_0: Tstrata_types_UiControl;
t_0 = Tstrata_types_UiControl { v: Arc::new(__nm_Tstrata_types_UiControl::C0) };
return Tstrata_types_Result_aa077a26 { v: Arc::new(__nm_Tstrata_types_Result_aa077a26::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiControl_a058f67c_kecefc048() -> Tstrata_types_Result_aa077a26 { __nm_konst(11018706823794488374u64, "k_strata_kernel_json_de_types_UiControl_a058f67c_kecefc048", k_strata_kernel_json_de_types_UiControl_a058f67c_kecefc048__nm_init) }

fn k_strata_kernel_json_de_types_UiControl_a058f67c_kfcdcd20b__nm_init() -> Arc<String> {
return Arc::new(String::from("date"));
}

pub fn k_strata_kernel_json_de_types_UiControl_a058f67c_kfcdcd20b() -> Arc<String> { __nm_konst(8995889503214685913u64, "k_strata_kernel_json_de_types_UiControl_a058f67c_kfcdcd20b", k_strata_kernel_json_de_types_UiControl_a058f67c_kfcdcd20b__nm_init) }

pub fn k_strata_kernel_json_de_types_UiControl_a058f67c_o0(mut v_5: Arc<String>) -> Tstrata_types_Result_aa077a26 {
let mut x_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: u8;
let mut r_34: Tstrata_types_Result_aa077a26;
let mut r_162: Tstrata_types_Result_aa077a26;
x_6 = v_5;
t_7 = k_strata_kernel_json_de_types_UiControl_a058f67c_kac398506();
t_8 = __nm_seq(&*{x_6.clone()}, &*{t_7});
if (t_8) != 0 {
r_34 = k_strata_kernel_json_de_types_UiControl_a058f67c_kecefc048();
} else {
let mut t_9: Arc<String>;
let mut t_10: u8;
let mut r_33: Tstrata_types_Result_aa077a26;
t_9 = k_strata_kernel_json_de_types_UiControl_a058f67c_k32af4b94();
t_10 = __nm_seq(&*{x_6.clone()}, &*{t_9});
if (t_10) != 0 {
r_33 = k_strata_kernel_json_de_types_UiControl_a058f67c_k339090dd();
} else {
let mut t_11: Arc<String>;
let mut t_12: u8;
let mut r_32: Tstrata_types_Result_aa077a26;
t_11 = k_strata_kernel_json_de_types_UiControl_a058f67c_k451c7560();
t_12 = __nm_seq(&*{x_6.clone()}, &*{t_11});
if (t_12) != 0 {
r_32 = k_strata_kernel_json_de_types_UiControl_a058f67c_k3ac3259b();
} else {
let mut t_13: Arc<String>;
let mut t_14: u8;
let mut r_31: Tstrata_types_Result_aa077a26;
t_13 = k_strata_kernel_json_de_types_UiControl_a058f67c_kd4c4c3fb();
t_14 = __nm_seq(&*{x_6.clone()}, &*{t_13});
if (t_14) != 0 {
r_31 = k_strata_kernel_json_de_types_UiControl_a058f67c_k3174e84f();
} else {
let mut t_15: Arc<String>;
let mut t_16: u8;
let mut r_30: Tstrata_types_Result_aa077a26;
t_15 = k_strata_kernel_json_de_types_UiControl_a058f67c_kbe98f6aa();
t_16 = __nm_seq(&*{x_6.clone()}, &*{t_15});
if (t_16) != 0 {
r_30 = k_strata_kernel_json_de_types_UiControl_a058f67c_kd9cdd23b();
} else {
let mut t_17: Arc<String>;
let mut t_18: u8;
let mut r_29: Tstrata_types_Result_aa077a26;
t_17 = k_strata_kernel_json_de_types_UiControl_a058f67c_k80906d93();
t_18 = __nm_seq(&*{x_6.clone()}, &*{t_17});
if (t_18) != 0 {
r_29 = k_strata_kernel_json_de_types_UiControl_a058f67c_k0c24c572();
} else {
let mut t_19: Arc<String>;
let mut t_20: u8;
let mut r_28: Tstrata_types_Result_aa077a26;
t_19 = k_strata_kernel_json_de_types_UiControl_a058f67c_kfcdcd20b();
t_20 = __nm_seq(&*{x_6.clone()}, &*{t_19});
if (t_20) != 0 {
r_28 = k_strata_kernel_json_de_types_UiControl_a058f67c_kb190ea55();
} else {
let mut t_21: Arc<String>;
let mut t_22: u8;
let mut r_27: Tstrata_types_Result_aa077a26;
t_21 = k_strata_kernel_json_de_types_UiControl_a058f67c_kaebcccd0();
t_22 = __nm_seq(&*{x_6.clone()}, &*{t_21});
if (t_22) != 0 {
r_27 = k_strata_kernel_json_de_types_UiControl_a058f67c_k865c50f1();
} else {
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
t_23 = k_strata_kernel_json_de_types_UiControl_a058f67c_k6ac0f822();
t_24 = __nm_cat(t_23, &*{x_6});
t_25 = k_strata_kernel_json_de_types_UiControl_a058f67c_k91b7cee2();
t_26 = __nm_cat(t_24, &*{t_25});
r_27 = Tstrata_types_Result_aa077a26 { v: Arc::new(__nm_Tstrata_types_Result_aa077a26::C1(t_26)) };
}
r_28 = r_27;
}
r_29 = r_28;
}
r_30 = r_29;
}
r_31 = r_30;
}
r_32 = r_31;
}
r_33 = r_32;
}
r_34 = r_33;
}
r_162 = r_34;
return r_162;
}

fn k_strata_kernel_json_de_types_UiElement_fd3dc8e9_k0a7a35fe__nm_init() -> Arc<String> {
return Arc::new(String::from("Action"));
}

pub fn k_strata_kernel_json_de_types_UiElement_fd3dc8e9_k0a7a35fe() -> Arc<String> { __nm_konst(9665314519190266660u64, "k_strata_kernel_json_de_types_UiElement_fd3dc8e9_k0a7a35fe", k_strata_kernel_json_de_types_UiElement_fd3dc8e9_k0a7a35fe__nm_init) }

fn k_strata_kernel_json_de_types_UiElement_fd3dc8e9_k390e1415__nm_init() -> Tstrata_types_Result_27f18560 {
return Tstrata_types_Result_27f18560 { v: Arc::new(__nm_Tstrata_types_Result_27f18560::C1(Arc::new(String::from("invalid type: unit variant, expected newtype variant")))) };
}

pub fn k_strata_kernel_json_de_types_UiElement_fd3dc8e9_k390e1415() -> Tstrata_types_Result_27f18560 { __nm_konst(12101575745506927938u64, "k_strata_kernel_json_de_types_UiElement_fd3dc8e9_k390e1415", k_strata_kernel_json_de_types_UiElement_fd3dc8e9_k390e1415__nm_init) }

fn k_strata_kernel_json_de_types_UiElement_fd3dc8e9_k560dd0af__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown variant `"));
}

pub fn k_strata_kernel_json_de_types_UiElement_fd3dc8e9_k560dd0af() -> Arc<String> { __nm_konst(10409086398649606908u64, "k_strata_kernel_json_de_types_UiElement_fd3dc8e9_k560dd0af", k_strata_kernel_json_de_types_UiElement_fd3dc8e9_k560dd0af__nm_init) }

fn k_strata_kernel_json_de_types_UiElement_fd3dc8e9_k96b5abf6__nm_init() -> Tstrata_types_Result_27f18560 {
return Tstrata_types_Result_27f18560 { v: Arc::new(__nm_Tstrata_types_Result_27f18560::C1(Arc::new(String::from("invalid value: map, expected map with a single key")))) };
}

pub fn k_strata_kernel_json_de_types_UiElement_fd3dc8e9_k96b5abf6() -> Tstrata_types_Result_27f18560 { __nm_konst(3071356535565416750u64, "k_strata_kernel_json_de_types_UiElement_fd3dc8e9_k96b5abf6", k_strata_kernel_json_de_types_UiElement_fd3dc8e9_k96b5abf6__nm_init) }

fn k_strata_kernel_json_de_types_UiElement_fd3dc8e9_kac68f993__nm_init() -> Arc<String> {
return Arc::new(String::from("string or map"));
}

pub fn k_strata_kernel_json_de_types_UiElement_fd3dc8e9_kac68f993() -> Arc<String> { __nm_konst(14069880937085889323u64, "k_strata_kernel_json_de_types_UiElement_fd3dc8e9_kac68f993", k_strata_kernel_json_de_types_UiElement_fd3dc8e9_kac68f993__nm_init) }

fn k_strata_kernel_json_de_types_UiElement_fd3dc8e9_kb1eba82d__nm_init() -> Arc<String> {
return Arc::new(String::from("ErrorMessage"));
}

pub fn k_strata_kernel_json_de_types_UiElement_fd3dc8e9_kb1eba82d() -> Arc<String> { __nm_konst(5514375313945169016u64, "k_strata_kernel_json_de_types_UiElement_fd3dc8e9_kb1eba82d", k_strata_kernel_json_de_types_UiElement_fd3dc8e9_kb1eba82d__nm_init) }

fn k_strata_kernel_json_de_types_UiElement_fd3dc8e9_kd267b33b__nm_init() -> Arc<String> {
return Arc::new(String::from("Presentation"));
}

pub fn k_strata_kernel_json_de_types_UiElement_fd3dc8e9_kd267b33b() -> Arc<String> { __nm_konst(7149692081210137543u64, "k_strata_kernel_json_de_types_UiElement_fd3dc8e9_kd267b33b", k_strata_kernel_json_de_types_UiElement_fd3dc8e9_kd267b33b__nm_init) }

fn k_strata_kernel_json_de_types_UiElement_fd3dc8e9_kd5a17faf__nm_init() -> Arc<String> {
return Arc::new(String::from("Form"));
}

pub fn k_strata_kernel_json_de_types_UiElement_fd3dc8e9_kd5a17faf() -> Arc<String> { __nm_konst(5539958548347500993u64, "k_strata_kernel_json_de_types_UiElement_fd3dc8e9_kd5a17faf", k_strata_kernel_json_de_types_UiElement_fd3dc8e9_kd5a17faf__nm_init) }

fn k_strata_kernel_json_de_types_UiElement_fd3dc8e9_kd8ce2de9__nm_init() -> Arc<String> {
return Arc::new(String::from("LiveBinding"));
}

pub fn k_strata_kernel_json_de_types_UiElement_fd3dc8e9_kd8ce2de9() -> Arc<String> { __nm_konst(17224783605797900306u64, "k_strata_kernel_json_de_types_UiElement_fd3dc8e9_kd8ce2de9", k_strata_kernel_json_de_types_UiElement_fd3dc8e9_kd8ce2de9__nm_init) }

fn k_strata_kernel_json_de_types_UiElement_fd3dc8e9_kedf8f0af__nm_init() -> Arc<String> {
return Arc::new(String::from("Screen"));
}

pub fn k_strata_kernel_json_de_types_UiElement_fd3dc8e9_kedf8f0af() -> Arc<String> { __nm_konst(5558430438342625584u64, "k_strata_kernel_json_de_types_UiElement_fd3dc8e9_kedf8f0af", k_strata_kernel_json_de_types_UiElement_fd3dc8e9_kedf8f0af__nm_init) }

fn k_strata_kernel_json_de_types_UiElement_fd3dc8e9_kf78ab7f6__nm_init() -> Arc<String> {
return Arc::new(String::from("`, expected one of `Screen`, `Form`, `Action`, `LiveBinding`, `ErrorMessage`, `Presentation`"));
}

pub fn k_strata_kernel_json_de_types_UiElement_fd3dc8e9_kf78ab7f6() -> Arc<String> { __nm_konst(12610009430636388047u64, "k_strata_kernel_json_de_types_UiElement_fd3dc8e9_kf78ab7f6", k_strata_kernel_json_de_types_UiElement_fd3dc8e9_kf78ab7f6__nm_init) }

pub fn k_strata_kernel_json_de_types_UiElement_fd3dc8e9_o0(mut v_5: Arc<String>) -> Tstrata_types_Result_27f18560 {
let mut x_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: u8;
let mut r_28: Tstrata_types_Result_27f18560;
let mut r_92: Tstrata_types_Result_27f18560;
x_6 = v_5;
t_7 = k_strata_kernel_json_de_types_UiElement_fd3dc8e9_kedf8f0af();
t_8 = __nm_seq(&*{x_6.clone()}, &*{t_7});
if (t_8) != 0 {
r_28 = k_strata_kernel_json_de_types_UiElement_fd3dc8e9_k390e1415();
} else {
let mut t_9: Arc<String>;
let mut t_10: u8;
let mut r_27: Tstrata_types_Result_27f18560;
t_9 = k_strata_kernel_json_de_types_UiElement_fd3dc8e9_kd5a17faf();
t_10 = __nm_seq(&*{x_6.clone()}, &*{t_9});
if (t_10) != 0 {
r_27 = k_strata_kernel_json_de_types_UiElement_fd3dc8e9_k390e1415();
} else {
let mut t_11: Arc<String>;
let mut t_12: u8;
let mut r_26: Tstrata_types_Result_27f18560;
t_11 = k_strata_kernel_json_de_types_UiElement_fd3dc8e9_k0a7a35fe();
t_12 = __nm_seq(&*{x_6.clone()}, &*{t_11});
if (t_12) != 0 {
r_26 = k_strata_kernel_json_de_types_UiElement_fd3dc8e9_k390e1415();
} else {
let mut t_13: Arc<String>;
let mut t_14: u8;
let mut r_25: Tstrata_types_Result_27f18560;
t_13 = k_strata_kernel_json_de_types_UiElement_fd3dc8e9_kd8ce2de9();
t_14 = __nm_seq(&*{x_6.clone()}, &*{t_13});
if (t_14) != 0 {
r_25 = k_strata_kernel_json_de_types_UiElement_fd3dc8e9_k390e1415();
} else {
let mut t_15: Arc<String>;
let mut t_16: u8;
let mut r_24: Tstrata_types_Result_27f18560;
t_15 = k_strata_kernel_json_de_types_UiElement_fd3dc8e9_kb1eba82d();
t_16 = __nm_seq(&*{x_6.clone()}, &*{t_15});
if (t_16) != 0 {
r_24 = k_strata_kernel_json_de_types_UiElement_fd3dc8e9_k390e1415();
} else {
let mut t_17: Arc<String>;
let mut t_18: u8;
let mut r_23: Tstrata_types_Result_27f18560;
t_17 = k_strata_kernel_json_de_types_UiElement_fd3dc8e9_kd267b33b();
t_18 = __nm_seq(&*{x_6.clone()}, &*{t_17});
if (t_18) != 0 {
r_23 = k_strata_kernel_json_de_types_UiElement_fd3dc8e9_k390e1415();
} else {
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
t_19 = k_strata_kernel_json_de_types_UiElement_fd3dc8e9_k560dd0af();
t_20 = __nm_cat(t_19, &*{x_6});
t_21 = k_strata_kernel_json_de_types_UiElement_fd3dc8e9_kf78ab7f6();
t_22 = __nm_cat(t_20, &*{t_21});
r_23 = Tstrata_types_Result_27f18560 { v: Arc::new(__nm_Tstrata_types_Result_27f18560::C1(t_22)) };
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
r_92 = r_28;
return r_92;
}

fn k_strata_kernel_json_de_types_UiField_f181ada9_k01daef16__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_UiField_f181ada9_k01daef16() -> Arc<String> { __nm_konst(4229923714377243514u64, "k_strata_kernel_json_de_types_UiField_f181ada9_k01daef16", k_strata_kernel_json_de_types_UiField_f181ada9_k01daef16__nm_init) }

fn k_strata_kernel_json_de_types_UiField_f181ada9_k0b94ee77__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("invalid length 1, expected struct UiField with 6 elements")))) };
}

pub fn k_strata_kernel_json_de_types_UiField_f181ada9_k0b94ee77() -> Tstrata_types_Result_bf59562b { __nm_konst(2825167899907701956u64, "k_strata_kernel_json_de_types_UiField_f181ada9_k0b94ee77", k_strata_kernel_json_de_types_UiField_f181ada9_k0b94ee77__nm_init) }

fn k_strata_kernel_json_de_types_UiField_f181ada9_k56b7b7c7__nm_init() -> Tstrata_types_Result_afffb1c3 {
let mut t_0: Tstd_Option_7b468963;
t_0 = Tstd_Option_7b468963 { v: Arc::new(__nm_Tstd_Option_7b468963::C0) };
return Tstrata_types_Result_afffb1c3 { v: Arc::new(__nm_Tstrata_types_Result_afffb1c3::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiField_f181ada9_k56b7b7c7() -> Tstrata_types_Result_afffb1c3 { __nm_konst(1405093120489225209u64, "k_strata_kernel_json_de_types_UiField_f181ada9_k56b7b7c7", k_strata_kernel_json_de_types_UiField_f181ada9_k56b7b7c7__nm_init) }

fn k_strata_kernel_json_de_types_UiField_f181ada9_k623a8171__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("invalid length 0, expected struct UiField with 6 elements")))) };
}

pub fn k_strata_kernel_json_de_types_UiField_f181ada9_k623a8171() -> Tstrata_types_Result_bf59562b { __nm_konst(17387151629148883740u64, "k_strata_kernel_json_de_types_UiField_f181ada9_k623a8171", k_strata_kernel_json_de_types_UiField_f181ada9_k623a8171__nm_init) }

fn k_strata_kernel_json_de_types_UiField_f181ada9_k8938029e__nm_init() -> Tstrata_types_Result_ea449559 {
let mut t_0: Tstd_Option_eb5e3c8e;
t_0 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C0) };
return Tstrata_types_Result_ea449559 { v: Arc::new(__nm_Tstrata_types_Result_ea449559::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiField_f181ada9_k8938029e() -> Tstrata_types_Result_ea449559 { __nm_konst(7443988487959737826u64, "k_strata_kernel_json_de_types_UiField_f181ada9_k8938029e", k_strata_kernel_json_de_types_UiField_f181ada9_k8938029e__nm_init) }

fn k_strata_kernel_json_de_types_UiField_f181ada9_kd37eb98d__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("invalid length 2, expected struct UiField with 6 elements")))) };
}

pub fn k_strata_kernel_json_de_types_UiField_f181ada9_kd37eb98d() -> Tstrata_types_Result_bf59562b { __nm_konst(9605384739155924044u64, "k_strata_kernel_json_de_types_UiField_f181ada9_kd37eb98d", k_strata_kernel_json_de_types_UiField_f181ada9_kd37eb98d__nm_init) }

fn k_strata_kernel_json_de_types_UiField_f181ada9_kee294bb7__nm_init() -> Tstrata_types_Result_aa077a26 {
return Tstrata_types_Result_aa077a26 { v: Arc::new(__nm_Tstrata_types_Result_aa077a26::C1(Arc::new(String::from("invalid length 3, expected struct UiField with 6 elements")))) };
}

pub fn k_strata_kernel_json_de_types_UiField_f181ada9_kee294bb7() -> Tstrata_types_Result_aa077a26 { __nm_konst(3839049625132920176u64, "k_strata_kernel_json_de_types_UiField_f181ada9_kee294bb7", k_strata_kernel_json_de_types_UiField_f181ada9_kee294bb7__nm_init) }

fn k_strata_kernel_json_de_types_UiField_f181ada9_kf3d2f87b__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_UiField_f181ada9_kf3d2f87b() -> Arc<String> { __nm_konst(5890189171740025668u64, "k_strata_kernel_json_de_types_UiField_f181ada9_kf3d2f87b", k_strata_kernel_json_de_types_UiField_f181ada9_kf3d2f87b__nm_init) }

fn k_strata_kernel_json_de_types_UiField_f181ada9_kfbb28990__nm_init() -> Arc<String> {
return Arc::new(String::from("struct UiField"));
}

pub fn k_strata_kernel_json_de_types_UiField_f181ada9_kfbb28990() -> Arc<String> { __nm_konst(12795194688261309648u64, "k_strata_kernel_json_de_types_UiField_f181ada9_kfbb28990", k_strata_kernel_json_de_types_UiField_f181ada9_kfbb28990__nm_init) }

fn k_strata_kernel_json_de_types_UiForm_1a23d899_k03030a58__nm_init() -> Tstrata_types_Result_142da949 {
return Tstrata_types_Result_142da949 { v: Arc::new(__nm_Tstrata_types_Result_142da949::C1(Arc::new(String::from("invalid length 5, expected struct UiForm with 7 elements")))) };
}

pub fn k_strata_kernel_json_de_types_UiForm_1a23d899_k03030a58() -> Tstrata_types_Result_142da949 { __nm_konst(683285828072019786u64, "k_strata_kernel_json_de_types_UiForm_1a23d899_k03030a58", k_strata_kernel_json_de_types_UiForm_1a23d899_k03030a58__nm_init) }

fn k_strata_kernel_json_de_types_UiForm_1a23d899_k15c468b0__nm_init() -> Tstrata_types_Result_15a1e09a {
return Tstrata_types_Result_15a1e09a { v: Arc::new(__nm_Tstrata_types_Result_15a1e09a::C1(Arc::new(String::from("invalid length 2, expected struct UiForm with 7 elements")))) };
}

pub fn k_strata_kernel_json_de_types_UiForm_1a23d899_k15c468b0() -> Tstrata_types_Result_15a1e09a { __nm_konst(2344589810321189779u64, "k_strata_kernel_json_de_types_UiForm_1a23d899_k15c468b0", k_strata_kernel_json_de_types_UiForm_1a23d899_k15c468b0__nm_init) }

fn k_strata_kernel_json_de_types_UiForm_1a23d899_k2c44b936__nm_init() -> Tstrata_types_Result_76e994c5 {
let mut t_0: Tstd_Option_8bca4f8a;
t_0 = Tstd_Option_8bca4f8a { v: Arc::new(__nm_Tstd_Option_8bca4f8a::C0) };
return Tstrata_types_Result_76e994c5 { v: Arc::new(__nm_Tstrata_types_Result_76e994c5::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiForm_1a23d899_k2c44b936() -> Tstrata_types_Result_76e994c5 { __nm_konst(15110129342064343491u64, "k_strata_kernel_json_de_types_UiForm_1a23d899_k2c44b936", k_strata_kernel_json_de_types_UiForm_1a23d899_k2c44b936__nm_init) }

fn k_strata_kernel_json_de_types_UiForm_1a23d899_k2ca6d81e__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_UiForm_1a23d899_k2ca6d81e() -> Arc<String> { __nm_konst(2537539000554991045u64, "k_strata_kernel_json_de_types_UiForm_1a23d899_k2ca6d81e", k_strata_kernel_json_de_types_UiForm_1a23d899_k2ca6d81e__nm_init) }

fn k_strata_kernel_json_de_types_UiForm_1a23d899_k304fa8db__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("invalid length 3, expected struct UiForm with 7 elements")))) };
}

pub fn k_strata_kernel_json_de_types_UiForm_1a23d899_k304fa8db() -> Tstrata_types_Result_bf59562b { __nm_konst(10177579856617874411u64, "k_strata_kernel_json_de_types_UiForm_1a23d899_k304fa8db", k_strata_kernel_json_de_types_UiForm_1a23d899_k304fa8db__nm_init) }

fn k_strata_kernel_json_de_types_UiForm_1a23d899_k464c30e7__nm_init() -> Tstrata_types_Result_f42fbd00 {
return Tstrata_types_Result_f42fbd00 { v: Arc::new(__nm_Tstrata_types_Result_f42fbd00::C1(Arc::new(String::from("invalid length 1, expected struct UiForm with 7 elements")))) };
}

pub fn k_strata_kernel_json_de_types_UiForm_1a23d899_k464c30e7() -> Tstrata_types_Result_f42fbd00 { __nm_konst(2479582138123581871u64, "k_strata_kernel_json_de_types_UiForm_1a23d899_k464c30e7", k_strata_kernel_json_de_types_UiForm_1a23d899_k464c30e7__nm_init) }

fn k_strata_kernel_json_de_types_UiForm_1a23d899_k6a1ee298__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("invalid length 0, expected struct UiForm with 7 elements")))) };
}

pub fn k_strata_kernel_json_de_types_UiForm_1a23d899_k6a1ee298() -> Tstrata_types_Result_bf59562b { __nm_konst(13338053082332129443u64, "k_strata_kernel_json_de_types_UiForm_1a23d899_k6a1ee298", k_strata_kernel_json_de_types_UiForm_1a23d899_k6a1ee298__nm_init) }

fn k_strata_kernel_json_de_types_UiForm_1a23d899_k71c61848__nm_init() -> Arc<String> {
return Arc::new(String::from("struct UiForm"));
}

pub fn k_strata_kernel_json_de_types_UiForm_1a23d899_k71c61848() -> Arc<String> { __nm_konst(17610351509585916196u64, "k_strata_kernel_json_de_types_UiForm_1a23d899_k71c61848", k_strata_kernel_json_de_types_UiForm_1a23d899_k71c61848__nm_init) }

fn k_strata_kernel_json_de_types_UiForm_1a23d899_k76489a4c__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_UiForm_1a23d899_k76489a4c() -> Arc<String> { __nm_konst(16177195309554387066u64, "k_strata_kernel_json_de_types_UiForm_1a23d899_k76489a4c", k_strata_kernel_json_de_types_UiForm_1a23d899_k76489a4c__nm_init) }

fn k_strata_kernel_json_de_types_UiForm_1a23d899_keceba859__nm_init() -> Tstrata_types_Result_edda9cb5 {
return Tstrata_types_Result_edda9cb5 { v: Arc::new(__nm_Tstrata_types_Result_edda9cb5::C1(Arc::new(String::from("invalid length 4, expected struct UiForm with 7 elements")))) };
}

pub fn k_strata_kernel_json_de_types_UiForm_1a23d899_keceba859() -> Tstrata_types_Result_edda9cb5 { __nm_konst(18354920106667441929u64, "k_strata_kernel_json_de_types_UiForm_1a23d899_keceba859", k_strata_kernel_json_de_types_UiForm_1a23d899_keceba859__nm_init) }

pub fn k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_f3efb59b {
let mut r_94: Tstrata_types_Result_f3efb59b;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_5: Arc<String>;
let mut x_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: u8;
let mut r_22: Tstrata_types_Result_f3efb59b;
v_5 = __f0.clone();
x_6 = v_5;
t_7 = k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k76043919();
t_8 = __nm_seq(&*{x_6.clone()}, &*{t_7});
if (t_8) != 0 {
r_22 = k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k4493fe34();
} else {
let mut t_9: Arc<String>;
let mut t_10: u8;
let mut r_21: Tstrata_types_Result_f3efb59b;
t_9 = k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_ka22b23a2();
t_10 = __nm_seq(&*{x_6.clone()}, &*{t_9});
if (t_10) != 0 {
r_21 = k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k851088dd();
} else {
let mut t_11: Arc<String>;
let mut t_12: u8;
let mut r_20: Tstrata_types_Result_f3efb59b;
t_11 = k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_kfc57f2fe();
t_12 = __nm_seq(&*{x_6.clone()}, &*{t_11});
if (t_12) != 0 {
r_20 = k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k118ed678();
} else {
let mut t_13: Arc<String>;
let mut t_14: u8;
let mut r_19: Tstrata_types_Result_f3efb59b;
t_13 = k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k6417629f();
t_14 = __nm_seq(&*{x_6.clone()}, &*{t_13});
if (t_14) != 0 {
r_19 = k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k0f801e7c();
} else {
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
t_15 = k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_kf2855c35();
t_16 = __nm_cat(t_15, &*{x_6});
t_17 = k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_kb81fd89d();
t_18 = __nm_cat(t_16, &*{t_17});
r_19 = Tstrata_types_Result_f3efb59b { v: Arc::new(__nm_Tstrata_types_Result_f3efb59b::C1(t_18)) };
}
r_20 = r_19;
}
r_21 = r_20;
}
r_22 = r_21;
}
r_94 = r_22;
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_25: Tstd_Map_3e2222ea;
let mut t_26: Big;
let mut t_27: Big;
let mut t_28: u8;
let mut r_93: Tstrata_types_Result_f3efb59b;
v_25 = __f0.clone();
t_26 = k_std_map_size_a9803e75(v_25.clone());
t_27 = Big::S(1i64);
t_28 = __nm_beq(t_26, t_27);
if (t_28) != 0 {
let mut t_29: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_30: Big;
let mut t_31: Big;
let mut t_32: Tstd_Tuple2_10f8778a;
let mut t_33: Arc<String>;
let mut t_34: u8;
let mut r_92: Tstrata_types_Result_f3efb59b;
t_29 = k_std_map_entries_cdcfb600(v_25);
t_30 = Big::S(0i64);
t_31 = __nm_bofu((((t_29.len() as u64)) as u128));
if (((__nm_blt(t_30.clone(), Big::S(0i64))) | (__nm_ble(t_31, t_30.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiScreenKind", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_32 = {t_29}[__nm_ix(((__nm_btos(t_30)) as u64))].clone();
t_33 = k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k76043919();
t_34 = __nm_seq(&*{t_32.f_0.clone()}, &*{t_33});
if (t_34) != 0 {
let mut r_45: Tstrata_types_Result_f3efb59b;
{ let __nm_s = t_32.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_45 = k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k4493fe34();
}
_ => {
let mut t_36: Arc<String>;
t_36 = k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k47f499dd();
r_45 = k_strata_kernel_json_de_invalid_e3551a02_u(t_32.f_1, t_36);
}
}
}
r_92 = r_45;
} else {
let mut t_46: Arc<String>;
let mut t_47: u8;
let mut r_91: Tstrata_types_Result_f3efb59b;
t_46 = k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_ka22b23a2();
t_47 = __nm_seq(&*{t_32.f_0.clone()}, &*{t_46});
if (t_47) != 0 {
let mut r_58: Tstrata_types_Result_f3efb59b;
{ let __nm_s = t_32.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_58 = k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k851088dd();
}
_ => {
let mut t_49: Arc<String>;
t_49 = k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k47f499dd();
r_58 = k_strata_kernel_json_de_invalid_e3551a02_u(t_32.f_1, t_49);
}
}
}
r_91 = r_58;
} else {
let mut t_59: Arc<String>;
let mut t_60: u8;
let mut r_90: Tstrata_types_Result_f3efb59b;
t_59 = k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_kfc57f2fe();
t_60 = __nm_seq(&*{t_32.f_0.clone()}, &*{t_59});
if (t_60) != 0 {
let mut r_71: Tstrata_types_Result_f3efb59b;
{ let __nm_s = t_32.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_71 = k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k118ed678();
}
_ => {
let mut t_62: Arc<String>;
t_62 = k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k47f499dd();
r_71 = k_strata_kernel_json_de_invalid_e3551a02_u(t_32.f_1, t_62);
}
}
}
r_90 = r_71;
} else {
let mut t_72: Arc<String>;
let mut t_73: u8;
let mut r_89: Tstrata_types_Result_f3efb59b;
t_72 = k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k6417629f();
t_73 = __nm_seq(&*{t_32.f_0.clone()}, &*{t_72});
if (t_73) != 0 {
let mut r_84: Tstrata_types_Result_f3efb59b;
{ let __nm_s = t_32.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_84 = k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k0f801e7c();
}
_ => {
let mut t_75: Arc<String>;
t_75 = k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k47f499dd();
r_84 = k_strata_kernel_json_de_invalid_e3551a02_u(t_32.f_1, t_75);
}
}
}
r_89 = r_84;
} else {
let mut t_85: Arc<String>;
let mut t_86: Arc<String>;
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
t_85 = k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_kf2855c35();
t_86 = __nm_cat(t_85, &*{t_32.f_0});
t_87 = k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_kb81fd89d();
t_88 = __nm_cat(t_86, &*{t_87});
r_89 = Tstrata_types_Result_f3efb59b { v: Arc::new(__nm_Tstrata_types_Result_f3efb59b::C1(t_88)) };
}
r_90 = r_89;
}
r_91 = r_90;
}
r_92 = r_91;
}
r_93 = r_92;
} else {
r_93 = k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_ke929b393();
}
r_94 = r_93;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k8942ce6f();
r_94 = k_strata_kernel_json_de_invalid_e3551a02_u(a0, t_0);
}
}
}
return r_94;
}

fn k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k0f801e7c__nm_init() -> Tstrata_types_Result_f3efb59b {
let mut t_0: Tstrata_types_UiScreenKind;
t_0 = Tstrata_types_UiScreenKind { v: Arc::new(__nm_Tstrata_types_UiScreenKind::C3) };
return Tstrata_types_Result_f3efb59b { v: Arc::new(__nm_Tstrata_types_Result_f3efb59b::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k0f801e7c() -> Tstrata_types_Result_f3efb59b { __nm_konst(10609028210551600681u64, "k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k0f801e7c", k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k0f801e7c__nm_init) }

fn k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k118ed678__nm_init() -> Tstrata_types_Result_f3efb59b {
let mut t_0: Tstrata_types_UiScreenKind;
t_0 = Tstrata_types_UiScreenKind { v: Arc::new(__nm_Tstrata_types_UiScreenKind::C2) };
return Tstrata_types_Result_f3efb59b { v: Arc::new(__nm_Tstrata_types_Result_f3efb59b::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k118ed678() -> Tstrata_types_Result_f3efb59b { __nm_konst(8611102697289089506u64, "k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k118ed678", k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k118ed678__nm_init) }

fn k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k4493fe34__nm_init() -> Tstrata_types_Result_f3efb59b {
let mut t_0: Tstrata_types_UiScreenKind;
t_0 = Tstrata_types_UiScreenKind { v: Arc::new(__nm_Tstrata_types_UiScreenKind::C0) };
return Tstrata_types_Result_f3efb59b { v: Arc::new(__nm_Tstrata_types_Result_f3efb59b::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k4493fe34() -> Tstrata_types_Result_f3efb59b { __nm_konst(7225400609308371344u64, "k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k4493fe34", k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k4493fe34__nm_init) }

fn k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k47f499dd__nm_init() -> Arc<String> {
return Arc::new(String::from("unit"));
}

pub fn k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k47f499dd() -> Arc<String> { __nm_konst(11260505003048042672u64, "k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k47f499dd", k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k47f499dd__nm_init) }

fn k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k6417629f__nm_init() -> Arc<String> {
return Arc::new(String::from("settings"));
}

pub fn k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k6417629f() -> Arc<String> { __nm_konst(4052253271666958007u64, "k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k6417629f", k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k6417629f__nm_init) }

fn k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k76043919__nm_init() -> Arc<String> {
return Arc::new(String::from("list"));
}

pub fn k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k76043919() -> Arc<String> { __nm_konst(3361094319056405814u64, "k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k76043919", k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k76043919__nm_init) }

fn k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k851088dd__nm_init() -> Tstrata_types_Result_f3efb59b {
let mut t_0: Tstrata_types_UiScreenKind;
t_0 = Tstrata_types_UiScreenKind { v: Arc::new(__nm_Tstrata_types_UiScreenKind::C1) };
return Tstrata_types_Result_f3efb59b { v: Arc::new(__nm_Tstrata_types_Result_f3efb59b::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k851088dd() -> Tstrata_types_Result_f3efb59b { __nm_konst(13688250079641463245u64, "k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k851088dd", k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k851088dd__nm_init) }

fn k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k8942ce6f__nm_init() -> Arc<String> {
return Arc::new(String::from("string or map"));
}

pub fn k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k8942ce6f() -> Arc<String> { __nm_konst(10765047712959284440u64, "k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k8942ce6f", k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_k8942ce6f__nm_init) }

fn k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_ka22b23a2__nm_init() -> Arc<String> {
return Arc::new(String::from("detail"));
}

pub fn k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_ka22b23a2() -> Arc<String> { __nm_konst(3739011427739809057u64, "k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_ka22b23a2", k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_ka22b23a2__nm_init) }

fn k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_kb81fd89d__nm_init() -> Arc<String> {
return Arc::new(String::from("`, expected one of `list`, `detail`, `editor`, `settings`"));
}

pub fn k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_kb81fd89d() -> Arc<String> { __nm_konst(13640797820469611698u64, "k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_kb81fd89d", k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_kb81fd89d__nm_init) }

fn k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_ke929b393__nm_init() -> Tstrata_types_Result_f3efb59b {
return Tstrata_types_Result_f3efb59b { v: Arc::new(__nm_Tstrata_types_Result_f3efb59b::C1(Arc::new(String::from("invalid value: map, expected map with a single key")))) };
}

pub fn k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_ke929b393() -> Tstrata_types_Result_f3efb59b { __nm_konst(2122918640655784368u64, "k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_ke929b393", k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_ke929b393__nm_init) }

fn k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_kf2855c35__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown variant `"));
}

pub fn k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_kf2855c35() -> Arc<String> { __nm_konst(5481563646646275167u64, "k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_kf2855c35", k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_kf2855c35__nm_init) }

fn k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_kfc57f2fe__nm_init() -> Arc<String> {
return Arc::new(String::from("editor"));
}

pub fn k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_kfc57f2fe() -> Arc<String> { __nm_konst(1997825024867993003u64, "k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_kfc57f2fe", k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5_kfc57f2fe__nm_init) }

pub fn k_strata_kernel_json_de_types_UiScreen_01398b7d(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_1e248a9b {
let mut r_215: Tstrata_types_Result_1e248a9b;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_215 = k_strata_kernel_json_de_types_UiScreen_01398b7d_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_79: Tstd_Map_3e2222ea;
v_79 = __f0.clone();
r_215 = k_strata_kernel_json_de_types_UiScreen_01398b7d_o1(v_79);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_UiScreen_01398b7d_k3adf9f83();
r_215 = k_strata_kernel_json_de_invalid_2bfbccb1_u(a0, t_0);
}
}
}
return r_215;
}

fn k_strata_kernel_json_de_types_UiScreen_01398b7d_k01b1bf6c__nm_init() -> Tstd_Option_bf58d6ad {
return Tstd_Option_bf58d6ad { v: Arc::new(__nm_Tstd_Option_bf58d6ad::C0) };
}

pub fn k_strata_kernel_json_de_types_UiScreen_01398b7d_k01b1bf6c() -> Tstd_Option_bf58d6ad { __nm_konst(9097200186940008078u64, "k_strata_kernel_json_de_types_UiScreen_01398b7d_k01b1bf6c", k_strata_kernel_json_de_types_UiScreen_01398b7d_k01b1bf6c__nm_init) }

fn k_strata_kernel_json_de_types_UiScreen_01398b7d_k0a3a9c6c__nm_init() -> Arc<String> {
return Arc::new(String::from("query"));
}

pub fn k_strata_kernel_json_de_types_UiScreen_01398b7d_k0a3a9c6c() -> Arc<String> { __nm_konst(6564480937223678098u64, "k_strata_kernel_json_de_types_UiScreen_01398b7d_k0a3a9c6c", k_strata_kernel_json_de_types_UiScreen_01398b7d_k0a3a9c6c__nm_init) }

fn k_strata_kernel_json_de_types_UiScreen_01398b7d_k3adf9f83__nm_init() -> Arc<String> {
return Arc::new(String::from("struct UiScreen"));
}

pub fn k_strata_kernel_json_de_types_UiScreen_01398b7d_k3adf9f83() -> Arc<String> { __nm_konst(4690741488885928555u64, "k_strata_kernel_json_de_types_UiScreen_01398b7d_k3adf9f83", k_strata_kernel_json_de_types_UiScreen_01398b7d_k3adf9f83__nm_init) }

fn k_strata_kernel_json_de_types_UiScreen_01398b7d_k4a826277__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_UiScreen_01398b7d_k4a826277() -> Arc<String> { __nm_konst(3325144951395737237u64, "k_strata_kernel_json_de_types_UiScreen_01398b7d_k4a826277", k_strata_kernel_json_de_types_UiScreen_01398b7d_k4a826277__nm_init) }

fn k_strata_kernel_json_de_types_UiScreen_01398b7d_k5841dafd__nm_init() -> Arc<String> {
return Arc::new(String::from("view"));
}

pub fn k_strata_kernel_json_de_types_UiScreen_01398b7d_k5841dafd() -> Arc<String> { __nm_konst(8890590151968746858u64, "k_strata_kernel_json_de_types_UiScreen_01398b7d_k5841dafd", k_strata_kernel_json_de_types_UiScreen_01398b7d_k5841dafd__nm_init) }

fn k_strata_kernel_json_de_types_UiScreen_01398b7d_k5a31fe8e__nm_init() -> Arc<String> {
return Arc::new(String::from("route"));
}

pub fn k_strata_kernel_json_de_types_UiScreen_01398b7d_k5a31fe8e() -> Arc<String> { __nm_konst(5928149859357824360u64, "k_strata_kernel_json_de_types_UiScreen_01398b7d_k5a31fe8e", k_strata_kernel_json_de_types_UiScreen_01398b7d_k5a31fe8e__nm_init) }

fn k_strata_kernel_json_de_types_UiScreen_01398b7d_k619c8c0d__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("invalid length 2, expected struct UiScreen with 6 elements")))) };
}

pub fn k_strata_kernel_json_de_types_UiScreen_01398b7d_k619c8c0d() -> Tstrata_types_Result_bf59562b { __nm_konst(1287392852348584113u64, "k_strata_kernel_json_de_types_UiScreen_01398b7d_k619c8c0d", k_strata_kernel_json_de_types_UiScreen_01398b7d_k619c8c0d__nm_init) }

fn k_strata_kernel_json_de_types_UiScreen_01398b7d_k627095eb__nm_init() -> Tstrata_types_Result_8e211b41 {
return Tstrata_types_Result_8e211b41 { v: Arc::new(__nm_Tstrata_types_Result_8e211b41::C1(Arc::new(String::from("missing field `view`")))) };
}

pub fn k_strata_kernel_json_de_types_UiScreen_01398b7d_k627095eb() -> Tstrata_types_Result_8e211b41 { __nm_konst(17211216997625270732u64, "k_strata_kernel_json_de_types_UiScreen_01398b7d_k627095eb", k_strata_kernel_json_de_types_UiScreen_01398b7d_k627095eb__nm_init) }

fn k_strata_kernel_json_de_types_UiScreen_01398b7d_k6cc7b099__nm_init() -> Tstrata_types_Result_8e211b41 {
return Tstrata_types_Result_8e211b41 { v: Arc::new(__nm_Tstrata_types_Result_8e211b41::C1(Arc::new(String::from("invalid length 1, expected struct UiScreen with 6 elements")))) };
}

pub fn k_strata_kernel_json_de_types_UiScreen_01398b7d_k6cc7b099() -> Tstrata_types_Result_8e211b41 { __nm_konst(401996935647426425u64, "k_strata_kernel_json_de_types_UiScreen_01398b7d_k6cc7b099", k_strata_kernel_json_de_types_UiScreen_01398b7d_k6cc7b099__nm_init) }

fn k_strata_kernel_json_de_types_UiScreen_01398b7d_k759a8dc6__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_UiScreen_01398b7d_k759a8dc6() -> Tstd_Option_28373926 { __nm_konst(8434158544685745833u64, "k_strata_kernel_json_de_types_UiScreen_01398b7d_k759a8dc6", k_strata_kernel_json_de_types_UiScreen_01398b7d_k759a8dc6__nm_init) }

fn k_strata_kernel_json_de_types_UiScreen_01398b7d_k77847fbf__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `title`")))) };
}

pub fn k_strata_kernel_json_de_types_UiScreen_01398b7d_k77847fbf() -> Tstrata_types_Result_bf59562b { __nm_konst(13383796102824778013u64, "k_strata_kernel_json_de_types_UiScreen_01398b7d_k77847fbf", k_strata_kernel_json_de_types_UiScreen_01398b7d_k77847fbf__nm_init) }

fn k_strata_kernel_json_de_types_UiScreen_01398b7d_k83abed12__nm_init() -> Arc<String> {
return Arc::new(String::from("auth"));
}

pub fn k_strata_kernel_json_de_types_UiScreen_01398b7d_k83abed12() -> Arc<String> { __nm_konst(7421247065688411596u64, "k_strata_kernel_json_de_types_UiScreen_01398b7d_k83abed12", k_strata_kernel_json_de_types_UiScreen_01398b7d_k83abed12__nm_init) }

fn k_strata_kernel_json_de_types_UiScreen_01398b7d_k8a09e3c9__nm_init() -> Tstd_Option_603483f8 {
return Tstd_Option_603483f8 { v: Arc::new(__nm_Tstd_Option_603483f8::C0) };
}

pub fn k_strata_kernel_json_de_types_UiScreen_01398b7d_k8a09e3c9() -> Tstd_Option_603483f8 { __nm_konst(5281673189981294020u64, "k_strata_kernel_json_de_types_UiScreen_01398b7d_k8a09e3c9", k_strata_kernel_json_de_types_UiScreen_01398b7d_k8a09e3c9__nm_init) }

fn k_strata_kernel_json_de_types_UiScreen_01398b7d_k8b5cd888__nm_init() -> Arc<String> {
return Arc::new(String::from("title"));
}

pub fn k_strata_kernel_json_de_types_UiScreen_01398b7d_k8b5cd888() -> Arc<String> { __nm_konst(14038511741648883586u64, "k_strata_kernel_json_de_types_UiScreen_01398b7d_k8b5cd888", k_strata_kernel_json_de_types_UiScreen_01398b7d_k8b5cd888__nm_init) }

fn k_strata_kernel_json_de_types_UiScreen_01398b7d_k977d6409__nm_init() -> Tstrata_types_Result_4e50a10e {
return Tstrata_types_Result_4e50a10e { v: Arc::new(__nm_Tstrata_types_Result_4e50a10e::C1(Arc::new(String::from("missing field `auth`")))) };
}

pub fn k_strata_kernel_json_de_types_UiScreen_01398b7d_k977d6409() -> Tstrata_types_Result_4e50a10e { __nm_konst(3076540158783119083u64, "k_strata_kernel_json_de_types_UiScreen_01398b7d_k977d6409", k_strata_kernel_json_de_types_UiScreen_01398b7d_k977d6409__nm_init) }

fn k_strata_kernel_json_de_types_UiScreen_01398b7d_k998dbf4c__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("invalid length 0, expected struct UiScreen with 6 elements")))) };
}

pub fn k_strata_kernel_json_de_types_UiScreen_01398b7d_k998dbf4c() -> Tstrata_types_Result_bf59562b { __nm_konst(14423610405690236189u64, "k_strata_kernel_json_de_types_UiScreen_01398b7d_k998dbf4c", k_strata_kernel_json_de_types_UiScreen_01398b7d_k998dbf4c__nm_init) }

fn k_strata_kernel_json_de_types_UiScreen_01398b7d_ka035eef6__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_UiScreen_01398b7d_ka035eef6() -> Arc<String> { __nm_konst(7993600818393708058u64, "k_strata_kernel_json_de_types_UiScreen_01398b7d_ka035eef6", k_strata_kernel_json_de_types_UiScreen_01398b7d_ka035eef6__nm_init) }

fn k_strata_kernel_json_de_types_UiScreen_01398b7d_ka20cd328__nm_init() -> Tstrata_types_Result_f3efb59b {
return Tstrata_types_Result_f3efb59b { v: Arc::new(__nm_Tstrata_types_Result_f3efb59b::C1(Arc::new(String::from("missing field `kind`")))) };
}

pub fn k_strata_kernel_json_de_types_UiScreen_01398b7d_ka20cd328() -> Tstrata_types_Result_f3efb59b { __nm_konst(4224873732034748591u64, "k_strata_kernel_json_de_types_UiScreen_01398b7d_ka20cd328", k_strata_kernel_json_de_types_UiScreen_01398b7d_ka20cd328__nm_init) }

fn k_strata_kernel_json_de_types_UiScreen_01398b7d_ka64a217a__nm_init() -> Tstrata_types_Result_4e50a10e {
return Tstrata_types_Result_4e50a10e { v: Arc::new(__nm_Tstrata_types_Result_4e50a10e::C1(Arc::new(String::from("invalid length 4, expected struct UiScreen with 6 elements")))) };
}

pub fn k_strata_kernel_json_de_types_UiScreen_01398b7d_ka64a217a() -> Tstrata_types_Result_4e50a10e { __nm_konst(7418660332423576954u64, "k_strata_kernel_json_de_types_UiScreen_01398b7d_ka64a217a", k_strata_kernel_json_de_types_UiScreen_01398b7d_ka64a217a__nm_init) }

fn k_strata_kernel_json_de_types_UiScreen_01398b7d_kb74270ff__nm_init() -> Arc<String> {
return Arc::new(String::from("kind"));
}

pub fn k_strata_kernel_json_de_types_UiScreen_01398b7d_kb74270ff() -> Arc<String> { __nm_konst(3537667521890494128u64, "k_strata_kernel_json_de_types_UiScreen_01398b7d_kb74270ff", k_strata_kernel_json_de_types_UiScreen_01398b7d_kb74270ff__nm_init) }

fn k_strata_kernel_json_de_types_UiScreen_01398b7d_kbafaf199__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_UiScreen_01398b7d_kbafaf199() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(376187465898008047u64, "k_strata_kernel_json_de_types_UiScreen_01398b7d_kbafaf199", k_strata_kernel_json_de_types_UiScreen_01398b7d_kbafaf199__nm_init) }

fn k_strata_kernel_json_de_types_UiScreen_01398b7d_kd06c513b__nm_init() -> Tstrata_types_Result_f3efb59b {
return Tstrata_types_Result_f3efb59b { v: Arc::new(__nm_Tstrata_types_Result_f3efb59b::C1(Arc::new(String::from("invalid length 3, expected struct UiScreen with 6 elements")))) };
}

pub fn k_strata_kernel_json_de_types_UiScreen_01398b7d_kd06c513b() -> Tstrata_types_Result_f3efb59b { __nm_konst(8521305521256683168u64, "k_strata_kernel_json_de_types_UiScreen_01398b7d_kd06c513b", k_strata_kernel_json_de_types_UiScreen_01398b7d_kd06c513b__nm_init) }

fn k_strata_kernel_json_de_types_UiScreen_01398b7d_ke6316d0f__nm_init() -> Tstrata_types_Result_e190b6db {
return Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(Arc::new(String::from("missing field `query`")))) };
}

pub fn k_strata_kernel_json_de_types_UiScreen_01398b7d_ke6316d0f() -> Tstrata_types_Result_e190b6db { __nm_konst(13699139304739406084u64, "k_strata_kernel_json_de_types_UiScreen_01398b7d_ke6316d0f", k_strata_kernel_json_de_types_UiScreen_01398b7d_ke6316d0f__nm_init) }

fn k_strata_kernel_json_de_types_UiScreen_01398b7d_ke8d56c2f__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `route`")))) };
}

pub fn k_strata_kernel_json_de_types_UiScreen_01398b7d_ke8d56c2f() -> Tstrata_types_Result_bf59562b { __nm_konst(9164323604072509483u64, "k_strata_kernel_json_de_types_UiScreen_01398b7d_ke8d56c2f", k_strata_kernel_json_de_types_UiScreen_01398b7d_ke8d56c2f__nm_init) }

fn k_strata_kernel_json_de_types_UiScreen_01398b7d_kee72ee70__nm_init() -> Tstd_Option_f2e77094 {
return Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C0) };
}

pub fn k_strata_kernel_json_de_types_UiScreen_01398b7d_kee72ee70() -> Tstd_Option_f2e77094 { __nm_konst(4004680975939780827u64, "k_strata_kernel_json_de_types_UiScreen_01398b7d_kee72ee70", k_strata_kernel_json_de_types_UiScreen_01398b7d_kee72ee70__nm_init) }

fn k_strata_kernel_json_de_types_UiScreen_01398b7d_kf0b8dc64__nm_init() -> Tstd_Option_c11b6f35 {
return Tstd_Option_c11b6f35 { v: Arc::new(__nm_Tstd_Option_c11b6f35::C0) };
}

pub fn k_strata_kernel_json_de_types_UiScreen_01398b7d_kf0b8dc64() -> Tstd_Option_c11b6f35 { __nm_konst(7970229431380887277u64, "k_strata_kernel_json_de_types_UiScreen_01398b7d_kf0b8dc64", k_strata_kernel_json_de_types_UiScreen_01398b7d_kf0b8dc64__nm_init) }

fn k_strata_kernel_json_de_types_UiScreen_01398b7d_kf6771b82__nm_init() -> Tstd_Option_734a12ff {
return Tstd_Option_734a12ff { v: Arc::new(__nm_Tstd_Option_734a12ff::C0) };
}

pub fn k_strata_kernel_json_de_types_UiScreen_01398b7d_kf6771b82() -> Tstd_Option_734a12ff { __nm_konst(7670213714284884775u64, "k_strata_kernel_json_de_types_UiScreen_01398b7d_kf6771b82", k_strata_kernel_json_de_types_UiScreen_01398b7d_kf6771b82__nm_init) }

fn k_strata_kernel_json_de_types_UiScreen_01398b7d_kfc091d25__nm_init() -> Tstrata_types_Result_e190b6db {
return Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(Arc::new(String::from("invalid length 5, expected struct UiScreen with 6 elements")))) };
}

pub fn k_strata_kernel_json_de_types_UiScreen_01398b7d_kfc091d25() -> Tstrata_types_Result_e190b6db { __nm_konst(13053760448331328636u64, "k_strata_kernel_json_de_types_UiScreen_01398b7d_kfc091d25", k_strata_kernel_json_de_types_UiScreen_01398b7d_kfc091d25__nm_init) }

pub fn k_strata_kernel_json_de_types_UiScreen_01398b7d_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_1e248a9b {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_bf59562b;
let mut x_15: Tstrata_types_Result_bf59562b;
let mut r_78: Tstrata_types_Result_1e248a9b;
let mut r_215: Tstrata_types_Result_1e248a9b;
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
__nm_fail("strata.kernel.json.de.types.UiScreen", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_str_172dcb3a(t_13);
} else {
r_14 = k_strata_kernel_json_de_types_UiScreen_01398b7d_k998dbf4c();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_16: Arc<String>;
let mut t_17: Big;
let mut t_18: u8;
let mut r_22: Tstrata_types_Result_8e211b41;
let mut x_23: Tstrata_types_Result_8e211b41;
let mut r_76: Tstrata_types_Result_1e248a9b;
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
__nm_fail("strata.kernel.json.de.types.UiScreen", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_21 = v_7[__nm_ix(((__nm_btos(t_19)) as u64))].clone();
r_22 = k_strata_kernel_json_de_types_ViewId_13e3fb26(t_21);
} else {
r_22 = k_strata_kernel_json_de_types_UiScreen_01398b7d_k6cc7b099();
}
x_23 = r_22;
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8e211b41::C0(__f0) => {
let mut v_24: Tstrata_types_ViewId;
let mut t_25: Big;
let mut t_26: u8;
let mut r_30: Tstrata_types_Result_bf59562b;
let mut x_31: Tstrata_types_Result_bf59562b;
let mut r_74: Tstrata_types_Result_1e248a9b;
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
__nm_fail("strata.kernel.json.de.types.UiScreen", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_29 = v_7[__nm_ix(((__nm_btos(t_27)) as u64))].clone();
r_30 = k_strata_kernel_json_de_str_172dcb3a(t_29);
} else {
r_30 = k_strata_kernel_json_de_types_UiScreen_01398b7d_k619c8c0d();
}
x_31 = r_30;
{ let __nm_s = x_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_32: Arc<String>;
let mut t_33: Big;
let mut t_34: u8;
let mut r_38: Tstrata_types_Result_f3efb59b;
let mut x_39: Tstrata_types_Result_f3efb59b;
let mut r_72: Tstrata_types_Result_1e248a9b;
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
__nm_fail("strata.kernel.json.de.types.UiScreen", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_37 = v_7[__nm_ix(((__nm_btos(t_35)) as u64))].clone();
r_38 = k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5(t_37);
} else {
r_38 = k_strata_kernel_json_de_types_UiScreen_01398b7d_kd06c513b();
}
x_39 = r_38;
{ let __nm_s = x_39;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f3efb59b::C0(__f0) => {
let mut v_40: Tstrata_types_UiScreenKind;
let mut t_41: Big;
let mut t_42: u8;
let mut r_46: Tstrata_types_Result_4e50a10e;
let mut x_47: Tstrata_types_Result_4e50a10e;
let mut r_70: Tstrata_types_Result_1e248a9b;
v_40 = __f0;
t_41 = Big::S(4i64);
t_42 = __nm_blt(t_41, x_8.clone());
if (t_42) != 0 {
let mut t_43: Big;
let mut t_44: Big;
let mut t_45: Tstrata_types_Json;
t_43 = Big::S(4i64);
t_44 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_43.clone(), Big::S(0i64))) | (__nm_ble(t_44, t_43.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiScreen", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_45 = v_7[__nm_ix(((__nm_btos(t_43)) as u64))].clone();
r_46 = k_strata_kernel_json_de_types_UiAuth_6b736923(t_45);
} else {
r_46 = k_strata_kernel_json_de_types_UiScreen_01398b7d_ka64a217a();
}
x_47 = r_46;
{ let __nm_s = x_47;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_4e50a10e::C0(__f0) => {
let mut v_48: Tstrata_types_UiAuth;
let mut t_49: Big;
let mut t_50: u8;
let mut r_55: Tstrata_types_Result_e190b6db;
let mut x_56: Tstrata_types_Result_e190b6db;
let mut r_68: Tstrata_types_Result_1e248a9b;
v_48 = __f0;
t_49 = Big::S(5i64);
t_50 = __nm_blt(t_49, x_8.clone());
if (t_50) != 0 {
let mut t_51: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_52: Big;
let mut t_53: Big;
let mut t_54: Tstrata_types_Json;
t_51 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_52 = Big::S(5i64);
t_53 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_52.clone(), Big::S(0i64))) | (__nm_ble(t_53, t_52.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UiScreen", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_54 = {v_7}[__nm_ix(((__nm_btos(t_52)) as u64))].clone();
r_55 = k_strata_kernel_json_de_array_ebc5802f_u(t_51, t_54);
} else {
r_55 = k_strata_kernel_json_de_types_UiScreen_01398b7d_kfc091d25();
}
x_56 = r_55;
{ let __nm_s = x_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e190b6db::C0(__f0) => {
let mut v_57: Arc<Vec<Arc<String>>>;
let mut t_58: Big;
let mut t_59: u8;
let mut r_66: Tstrata_types_Result_1e248a9b;
v_57 = __f0;
t_58 = Big::S(6i64);
t_59 = __nm_blt(t_58, x_8.clone());
if (t_59) != 0 {
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
t_60 = k_strata_kernel_json_de_types_UiScreen_01398b7d_k4a826277();
t_61 = __nm_bdec(x_8);
t_62 = __nm_cat(t_60, &*{t_61});
t_63 = k_strata_kernel_json_de_types_UiScreen_01398b7d_ka035eef6();
t_64 = __nm_cat(t_62, &*{t_63});
r_66 = Tstrata_types_Result_1e248a9b { v: Arc::new(__nm_Tstrata_types_Result_1e248a9b::C1(t_64)) };
} else {
let mut t_65: Tstrata_types_UiScreen;
t_65 = Tstrata_types_UiScreen { f_0: v_16, f_1: v_24, f_2: v_32, f_3: v_40, f_4: v_48, f_5: v_57 };
r_66 = Tstrata_types_Result_1e248a9b { v: Arc::new(__nm_Tstrata_types_Result_1e248a9b::C0(t_65)) };
}
r_68 = r_66;
}
__nm_Tstrata_types_Result_e190b6db::C1(__f0) => {
let mut v_67: Arc<String>;
v_67 = __f0;
r_68 = Tstrata_types_Result_1e248a9b { v: Arc::new(__nm_Tstrata_types_Result_1e248a9b::C1(v_67)) };
}
_ => {
__nm_trap();
}
}
}
r_70 = r_68;
}
__nm_Tstrata_types_Result_4e50a10e::C1(__f0) => {
let mut v_69: Arc<String>;
v_69 = __f0;
r_70 = Tstrata_types_Result_1e248a9b { v: Arc::new(__nm_Tstrata_types_Result_1e248a9b::C1(v_69)) };
}
_ => {
__nm_trap();
}
}
}
r_72 = r_70;
}
__nm_Tstrata_types_Result_f3efb59b::C1(__f0) => {
let mut v_71: Arc<String>;
v_71 = __f0;
r_72 = Tstrata_types_Result_1e248a9b { v: Arc::new(__nm_Tstrata_types_Result_1e248a9b::C1(v_71)) };
}
_ => {
__nm_trap();
}
}
}
r_74 = r_72;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_73: Arc<String>;
v_73 = __f0;
r_74 = Tstrata_types_Result_1e248a9b { v: Arc::new(__nm_Tstrata_types_Result_1e248a9b::C1(v_73)) };
}
_ => {
__nm_trap();
}
}
}
r_76 = r_74;
}
__nm_Tstrata_types_Result_8e211b41::C1(__f0) => {
let mut v_75: Arc<String>;
v_75 = __f0;
r_76 = Tstrata_types_Result_1e248a9b { v: Arc::new(__nm_Tstrata_types_Result_1e248a9b::C1(v_75)) };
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
r_78 = Tstrata_types_Result_1e248a9b { v: Arc::new(__nm_Tstrata_types_Result_1e248a9b::C1(v_77)) };
}
_ => {
__nm_trap();
}
}
}
r_215 = r_78;
return r_215;
}

pub fn k_strata_kernel_json_de_types_UiScreen_01398b7d_o1(mut v_79: Tstd_Map_3e2222ea) -> Tstrata_types_Result_1e248a9b {
let mut t_80: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_81: Arc<String>;
let mut t_82: Tstd_Option_3ee93bd4;
let mut r_85: Tstd_Option_f2e77094;
let mut x_86: Tstd_Option_f2e77094;
let mut t_87: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_88: Arc<String>;
let mut t_89: Tstd_Option_3ee93bd4;
let mut r_92: Tstd_Option_734a12ff;
let mut x_93: Tstd_Option_734a12ff;
let mut t_94: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_95: Arc<String>;
let mut t_96: Tstd_Option_3ee93bd4;
let mut r_99: Tstd_Option_f2e77094;
let mut x_100: Tstd_Option_f2e77094;
let mut t_101: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_102: Arc<String>;
let mut t_103: Tstd_Option_3ee93bd4;
let mut r_106: Tstd_Option_bf58d6ad;
let mut x_107: Tstd_Option_bf58d6ad;
let mut t_108: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_109: Arc<String>;
let mut t_110: Tstd_Option_3ee93bd4;
let mut r_113: Tstd_Option_c11b6f35;
let mut x_114: Tstd_Option_c11b6f35;
let mut t_115: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_116: Arc<String>;
let mut t_117: Tstd_Option_3ee93bd4;
let mut r_121: Tstd_Option_603483f8;
let mut x_122: Tstd_Option_603483f8;
let mut x_123: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_130: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_131: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_138: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_139: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_146: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_147: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_154: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_155: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_162: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_163: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_170: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_171: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_172: Tstd_Option_28373926;
let mut t_173: Tstd_Option_28373926;
let mut t_175: u64;
let mut t_176: u64;
let mut r_214: Tstrata_types_Result_1e248a9b;
let mut r_215: Tstrata_types_Result_1e248a9b;
t_80 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_81 = k_strata_kernel_json_de_types_UiScreen_01398b7d_k5a31fe8e();
t_82 = k_std_map_get_a108ffd7_u(t_80, v_79.clone(), t_81);
{ let __nm_s = t_82;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_85 = k_strata_kernel_json_de_types_UiScreen_01398b7d_kee72ee70();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_83: Tstrata_types_Json;
let mut t_84: Tstrata_types_Result_bf59562b;
v_83 = __f0;
t_84 = k_strata_kernel_json_de_str_172dcb3a(v_83);
r_85 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_84)) };
}
_ => {
__nm_trap();
}
}
}
x_86 = r_85;
t_87 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_88 = k_strata_kernel_json_de_types_UiScreen_01398b7d_k5841dafd();
t_89 = k_std_map_get_a108ffd7_u(t_87, v_79.clone(), t_88);
{ let __nm_s = t_89;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_92 = k_strata_kernel_json_de_types_UiScreen_01398b7d_kf6771b82();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_90: Tstrata_types_Json;
let mut t_91: Tstrata_types_Result_8e211b41;
v_90 = __f0;
t_91 = k_strata_kernel_json_de_types_ViewId_13e3fb26(v_90);
r_92 = Tstd_Option_734a12ff { v: Arc::new(__nm_Tstd_Option_734a12ff::C1(t_91)) };
}
_ => {
__nm_trap();
}
}
}
x_93 = r_92;
t_94 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_95 = k_strata_kernel_json_de_types_UiScreen_01398b7d_k8b5cd888();
t_96 = k_std_map_get_a108ffd7_u(t_94, v_79.clone(), t_95);
{ let __nm_s = t_96;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_99 = k_strata_kernel_json_de_types_UiScreen_01398b7d_kee72ee70();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_97: Tstrata_types_Json;
let mut t_98: Tstrata_types_Result_bf59562b;
v_97 = __f0;
t_98 = k_strata_kernel_json_de_str_172dcb3a(v_97);
r_99 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_98)) };
}
_ => {
__nm_trap();
}
}
}
x_100 = r_99;
t_101 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_102 = k_strata_kernel_json_de_types_UiScreen_01398b7d_kb74270ff();
t_103 = k_std_map_get_a108ffd7_u(t_101, v_79.clone(), t_102);
{ let __nm_s = t_103;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_106 = k_strata_kernel_json_de_types_UiScreen_01398b7d_k01b1bf6c();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_104: Tstrata_types_Json;
let mut t_105: Tstrata_types_Result_f3efb59b;
v_104 = __f0;
t_105 = k_strata_kernel_json_de_types_UiScreenKind_9bcc69f5(v_104);
r_106 = Tstd_Option_bf58d6ad { v: Arc::new(__nm_Tstd_Option_bf58d6ad::C1(t_105)) };
}
_ => {
__nm_trap();
}
}
}
x_107 = r_106;
t_108 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_109 = k_strata_kernel_json_de_types_UiScreen_01398b7d_k83abed12();
t_110 = k_std_map_get_a108ffd7_u(t_108, v_79.clone(), t_109);
{ let __nm_s = t_110;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_113 = k_strata_kernel_json_de_types_UiScreen_01398b7d_kf0b8dc64();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_111: Tstrata_types_Json;
let mut t_112: Tstrata_types_Result_4e50a10e;
v_111 = __f0;
t_112 = k_strata_kernel_json_de_types_UiAuth_6b736923(v_111);
r_113 = Tstd_Option_c11b6f35 { v: Arc::new(__nm_Tstd_Option_c11b6f35::C1(t_112)) };
}
_ => {
__nm_trap();
}
}
}
x_114 = r_113;
t_115 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_116 = k_strata_kernel_json_de_types_UiScreen_01398b7d_k0a3a9c6c();
t_117 = k_std_map_get_a108ffd7_u(t_115, v_79, t_116);
{ let __nm_s = t_117;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_121 = k_strata_kernel_json_de_types_UiScreen_01398b7d_k8a09e3c9();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_118: Tstrata_types_Json;
v_118 = __f0;
r_121 = k_strata_kernel_json_de_types_UiScreen_01398b7d_o3(v_118);
}
_ => {
__nm_trap();
}
}
}
x_122 = r_121;
x_123 = k_strata_kernel_json_de_types_UiScreen_01398b7d_kbafaf199();
{ let __nm_s = x_86.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_130 = x_123;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_124: Tstrata_types_Result_bf59562b;
v_124 = __f0.clone();
r_130 = k_strata_kernel_json_de_types_UiScreen_01398b7d_o4(v_124, x_123);
}
_ => {
__nm_trap();
}
}
}
x_131 = r_130;
{ let __nm_s = x_93.clone();
match &*__nm_s.v {
__nm_Tstd_Option_734a12ff::C0 => {
r_138 = x_131;
}
__nm_Tstd_Option_734a12ff::C1(__f0) => {
let mut v_132: Tstrata_types_Result_8e211b41;
v_132 = __f0.clone();
r_138 = k_strata_kernel_json_de_types_UiScreen_01398b7d_o5(v_132, x_131);
}
_ => {
__nm_trap();
}
}
}
x_139 = r_138;
{ let __nm_s = x_100.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_146 = x_139;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_140: Tstrata_types_Result_bf59562b;
v_140 = __f0.clone();
r_146 = k_strata_kernel_json_de_types_UiScreen_01398b7d_o6(v_140, x_139);
}
_ => {
__nm_trap();
}
}
}
x_147 = r_146;
{ let __nm_s = x_107.clone();
match &*__nm_s.v {
__nm_Tstd_Option_bf58d6ad::C0 => {
r_154 = x_147;
}
__nm_Tstd_Option_bf58d6ad::C1(__f0) => {
let mut v_148: Tstrata_types_Result_f3efb59b;
v_148 = __f0.clone();
r_154 = k_strata_kernel_json_de_types_UiScreen_01398b7d_o7(v_148, x_147);
}
_ => {
__nm_trap();
}
}
}
x_155 = r_154;
{ let __nm_s = x_114.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c11b6f35::C0 => {
r_162 = x_155;
}
__nm_Tstd_Option_c11b6f35::C1(__f0) => {
let mut v_156: Tstrata_types_Result_4e50a10e;
v_156 = __f0.clone();
r_162 = k_strata_kernel_json_de_types_UiScreen_01398b7d_o8(v_156, x_155);
}
_ => {
__nm_trap();
}
}
}
x_163 = r_162;
{ let __nm_s = x_122.clone();
match &*__nm_s.v {
__nm_Tstd_Option_603483f8::C0 => {
r_170 = x_163;
}
__nm_Tstd_Option_603483f8::C1(__f0) => {
let mut v_164: Tstrata_types_Result_e190b6db;
v_164 = __f0.clone();
r_170 = k_strata_kernel_json_de_types_UiScreen_01398b7d_o9(v_164, x_163);
}
_ => {
__nm_trap();
}
}
}
x_171 = r_170;
t_172 = k_strata_kernel_json_de_types_UiScreen_01398b7d_k759a8dc6();
t_173 = t_172;
t_175 = 0u64;
t_176 = (x_171.len() as u64);
'l_L_177: loop {
__nm_tick("strata.kernel.json.de.types.UiScreen");
let mut t_174: Tstd_Tuple2_c93ae201;
let mut r_181: Tstd_Option_28373926;
if ((((t_175) >= (t_176)) as u8)) != 0 {
break 'l_L_177;
} else {
}
t_174 = x_171[__nm_ix(t_175)].clone();
{ let __nm_s = t_173.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_181 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_174)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_178: Tstd_Tuple2_c93ae201;
v_178 = __f0.clone();
r_181 = k_strata_kernel_json_de_types_UiScreen_01398b7d_o10(t_174, v_178, t_173);
}
_ => {
__nm_trap();
}
}
}
t_173 = r_181;
t_175 = (t_175).wrapping_add(1u64);
}
{ let __nm_s = t_173;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
r_214 = k_strata_kernel_json_de_types_UiScreen_01398b7d_o2(x_86, x_93, x_100, x_107, x_114, x_122);
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_213: Tstd_Tuple2_c93ae201;
v_213 = __f0;
r_214 = Tstrata_types_Result_1e248a9b { v: Arc::new(__nm_Tstrata_types_Result_1e248a9b::C1(v_213.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_215 = r_214;
return r_215;
}

pub fn k_strata_kernel_json_de_types_UiScreen_01398b7d_o10(mut t_174: Tstd_Tuple2_c93ae201, mut v_178: Tstd_Tuple2_c93ae201, mut t_173: Tstd_Option_28373926) -> Tstd_Option_28373926 {
let mut t_179: u8;
let mut r_180: Tstd_Option_28373926;
let mut r_181: Tstd_Option_28373926;
t_179 = __nm_slt(&*{t_174.f_0.clone()}, &*{v_178.f_0});
if (t_179) != 0 {
r_180 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_174)) };
} else {
r_180 = t_173;
}
r_181 = r_180;
return r_181;
}

pub fn k_strata_kernel_json_de_types_UiScreen_01398b7d_o2(mut x_86: Tstd_Option_f2e77094, mut x_93: Tstd_Option_734a12ff, mut x_100: Tstd_Option_f2e77094, mut x_107: Tstd_Option_bf58d6ad, mut x_114: Tstd_Option_c11b6f35, mut x_122: Tstd_Option_603483f8) -> Tstrata_types_Result_1e248a9b {
let mut r_183: Tstrata_types_Result_bf59562b;
let mut r_212: Tstrata_types_Result_1e248a9b;
let mut r_214: Tstrata_types_Result_1e248a9b;
{ let __nm_s = x_86;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_183 = k_strata_kernel_json_de_types_UiScreen_01398b7d_ke8d56c2f();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_182: Tstrata_types_Result_bf59562b;
v_182 = __f0;
r_183 = v_182;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_183;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_184: Arc<String>;
let mut r_186: Tstrata_types_Result_8e211b41;
let mut r_210: Tstrata_types_Result_1e248a9b;
v_184 = __f0;
{ let __nm_s = x_93;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_734a12ff::C0 => {
r_186 = k_strata_kernel_json_de_types_UiScreen_01398b7d_k627095eb();
}
__nm_Tstd_Option_734a12ff::C1(__f0) => {
let mut v_185: Tstrata_types_Result_8e211b41;
v_185 = __f0;
r_186 = v_185;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_186;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8e211b41::C0(__f0) => {
let mut v_187: Tstrata_types_ViewId;
let mut r_189: Tstrata_types_Result_bf59562b;
let mut r_208: Tstrata_types_Result_1e248a9b;
v_187 = __f0;
{ let __nm_s = x_100;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_189 = k_strata_kernel_json_de_types_UiScreen_01398b7d_k77847fbf();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_188: Tstrata_types_Result_bf59562b;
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
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_190: Arc<String>;
let mut r_192: Tstrata_types_Result_f3efb59b;
let mut r_206: Tstrata_types_Result_1e248a9b;
v_190 = __f0;
{ let __nm_s = x_107;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_bf58d6ad::C0 => {
r_192 = k_strata_kernel_json_de_types_UiScreen_01398b7d_ka20cd328();
}
__nm_Tstd_Option_bf58d6ad::C1(__f0) => {
let mut v_191: Tstrata_types_Result_f3efb59b;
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
__nm_Tstrata_types_Result_f3efb59b::C0(__f0) => {
let mut v_193: Tstrata_types_UiScreenKind;
let mut r_195: Tstrata_types_Result_4e50a10e;
let mut r_204: Tstrata_types_Result_1e248a9b;
v_193 = __f0;
{ let __nm_s = x_114;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c11b6f35::C0 => {
r_195 = k_strata_kernel_json_de_types_UiScreen_01398b7d_k977d6409();
}
__nm_Tstd_Option_c11b6f35::C1(__f0) => {
let mut v_194: Tstrata_types_Result_4e50a10e;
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
__nm_Tstrata_types_Result_4e50a10e::C0(__f0) => {
let mut v_196: Tstrata_types_UiAuth;
let mut r_198: Tstrata_types_Result_e190b6db;
let mut r_202: Tstrata_types_Result_1e248a9b;
v_196 = __f0;
{ let __nm_s = x_122;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_603483f8::C0 => {
r_198 = k_strata_kernel_json_de_types_UiScreen_01398b7d_ke6316d0f();
}
__nm_Tstd_Option_603483f8::C1(__f0) => {
let mut v_197: Tstrata_types_Result_e190b6db;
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
__nm_Tstrata_types_Result_e190b6db::C0(__f0) => {
let mut v_199: Arc<Vec<Arc<String>>>;
let mut t_200: Tstrata_types_UiScreen;
v_199 = __f0;
t_200 = Tstrata_types_UiScreen { f_0: v_184, f_1: v_187, f_2: v_190, f_3: v_193, f_4: v_196, f_5: v_199 };
r_202 = Tstrata_types_Result_1e248a9b { v: Arc::new(__nm_Tstrata_types_Result_1e248a9b::C0(t_200)) };
}
__nm_Tstrata_types_Result_e190b6db::C1(__f0) => {
let mut v_201: Arc<String>;
v_201 = __f0;
r_202 = Tstrata_types_Result_1e248a9b { v: Arc::new(__nm_Tstrata_types_Result_1e248a9b::C1(v_201)) };
}
_ => {
__nm_trap();
}
}
}
r_204 = r_202;
}
__nm_Tstrata_types_Result_4e50a10e::C1(__f0) => {
let mut v_203: Arc<String>;
v_203 = __f0;
r_204 = Tstrata_types_Result_1e248a9b { v: Arc::new(__nm_Tstrata_types_Result_1e248a9b::C1(v_203)) };
}
_ => {
__nm_trap();
}
}
}
r_206 = r_204;
}
__nm_Tstrata_types_Result_f3efb59b::C1(__f0) => {
let mut v_205: Arc<String>;
v_205 = __f0;
r_206 = Tstrata_types_Result_1e248a9b { v: Arc::new(__nm_Tstrata_types_Result_1e248a9b::C1(v_205)) };
}
_ => {
__nm_trap();
}
}
}
r_208 = r_206;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_207: Arc<String>;
v_207 = __f0;
r_208 = Tstrata_types_Result_1e248a9b { v: Arc::new(__nm_Tstrata_types_Result_1e248a9b::C1(v_207)) };
}
_ => {
__nm_trap();
}
}
}
r_210 = r_208;
}
__nm_Tstrata_types_Result_8e211b41::C1(__f0) => {
let mut v_209: Arc<String>;
v_209 = __f0;
r_210 = Tstrata_types_Result_1e248a9b { v: Arc::new(__nm_Tstrata_types_Result_1e248a9b::C1(v_209)) };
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
r_212 = Tstrata_types_Result_1e248a9b { v: Arc::new(__nm_Tstrata_types_Result_1e248a9b::C1(v_211)) };
}
_ => {
__nm_trap();
}
}
}
r_214 = r_212;
return r_214;
}

pub fn k_strata_kernel_json_de_types_UiScreen_01398b7d_o3(mut v_118: Tstrata_types_Json) -> Tstd_Option_603483f8 {
let mut t_119: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_120: Tstrata_types_Result_e190b6db;
let mut r_121: Tstd_Option_603483f8;
t_119 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_120 = k_strata_kernel_json_de_array_ebc5802f_u(t_119, v_118);
r_121 = Tstd_Option_603483f8 { v: Arc::new(__nm_Tstd_Option_603483f8::C1(t_120)) };
return r_121;
}

pub fn k_strata_kernel_json_de_types_UiScreen_01398b7d_o4(mut v_124: Tstrata_types_Result_bf59562b, mut x_123: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_129: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_130: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_124;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_129 = x_123;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_126: Arc<String>;
let mut t_127: Arc<String>;
let mut t_128: Tstd_Tuple2_c93ae201;
v_126 = __f0;
t_127 = k_strata_kernel_json_de_types_UiScreen_01398b7d_k5a31fe8e();
t_128 = Tstd_Tuple2_c93ae201 { f_0: t_127, f_1: v_126 };
r_129 = { let mut __t = x_123; let __v = t_128; __nm_push("strata.kernel.json.de.types.UiScreen", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_130 = r_129;
return r_130;
}

pub fn k_strata_kernel_json_de_types_UiScreen_01398b7d_o5(mut v_132: Tstrata_types_Result_8e211b41, mut x_131: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_137: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_138: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_132;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8e211b41::C0(__f0) => {
r_137 = x_131;
}
__nm_Tstrata_types_Result_8e211b41::C1(__f0) => {
let mut v_134: Arc<String>;
let mut t_135: Arc<String>;
let mut t_136: Tstd_Tuple2_c93ae201;
v_134 = __f0;
t_135 = k_strata_kernel_json_de_types_UiScreen_01398b7d_k5841dafd();
t_136 = Tstd_Tuple2_c93ae201 { f_0: t_135, f_1: v_134 };
r_137 = { let mut __t = x_131; let __v = t_136; __nm_push("strata.kernel.json.de.types.UiScreen", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_138 = r_137;
return r_138;
}

pub fn k_strata_kernel_json_de_types_UiScreen_01398b7d_o6(mut v_140: Tstrata_types_Result_bf59562b, mut x_139: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_145: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_146: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_140;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_145 = x_139;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_142: Arc<String>;
let mut t_143: Arc<String>;
let mut t_144: Tstd_Tuple2_c93ae201;
v_142 = __f0;
t_143 = k_strata_kernel_json_de_types_UiScreen_01398b7d_k8b5cd888();
t_144 = Tstd_Tuple2_c93ae201 { f_0: t_143, f_1: v_142 };
r_145 = { let mut __t = x_139; let __v = t_144; __nm_push("strata.kernel.json.de.types.UiScreen", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_146 = r_145;
return r_146;
}

pub fn k_strata_kernel_json_de_types_UiScreen_01398b7d_o7(mut v_148: Tstrata_types_Result_f3efb59b, mut x_147: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_153: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_154: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_148;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f3efb59b::C0(__f0) => {
r_153 = x_147;
}
__nm_Tstrata_types_Result_f3efb59b::C1(__f0) => {
let mut v_150: Arc<String>;
let mut t_151: Arc<String>;
let mut t_152: Tstd_Tuple2_c93ae201;
v_150 = __f0;
t_151 = k_strata_kernel_json_de_types_UiScreen_01398b7d_kb74270ff();
t_152 = Tstd_Tuple2_c93ae201 { f_0: t_151, f_1: v_150 };
r_153 = { let mut __t = x_147; let __v = t_152; __nm_push("strata.kernel.json.de.types.UiScreen", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_154 = r_153;
return r_154;
}

pub fn k_strata_kernel_json_de_types_UiScreen_01398b7d_o8(mut v_156: Tstrata_types_Result_4e50a10e, mut x_155: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_161: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_162: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_156;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_4e50a10e::C0(__f0) => {
r_161 = x_155;
}
__nm_Tstrata_types_Result_4e50a10e::C1(__f0) => {
let mut v_158: Arc<String>;
let mut t_159: Arc<String>;
let mut t_160: Tstd_Tuple2_c93ae201;
v_158 = __f0;
t_159 = k_strata_kernel_json_de_types_UiScreen_01398b7d_k83abed12();
t_160 = Tstd_Tuple2_c93ae201 { f_0: t_159, f_1: v_158 };
r_161 = { let mut __t = x_155; let __v = t_160; __nm_push("strata.kernel.json.de.types.UiScreen", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_162 = r_161;
return r_162;
}

pub fn k_strata_kernel_json_de_types_UiScreen_01398b7d_o9(mut v_164: Tstrata_types_Result_e190b6db, mut x_163: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_169: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_170: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_164;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e190b6db::C0(__f0) => {
r_169 = x_163;
}
__nm_Tstrata_types_Result_e190b6db::C1(__f0) => {
let mut v_166: Arc<String>;
let mut t_167: Arc<String>;
let mut t_168: Tstd_Tuple2_c93ae201;
v_166 = __f0;
t_167 = k_strata_kernel_json_de_types_UiScreen_01398b7d_k0a3a9c6c();
t_168 = Tstd_Tuple2_c93ae201 { f_0: t_167, f_1: v_166 };
r_169 = { let mut __t = x_163; let __v = t_168; __nm_push("strata.kernel.json.de.types.UiScreen", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_170 = r_169;
return r_170;
}

pub fn k_strata_kernel_json_de_types_ViewId_13e3fb26(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_8e211b41 {
let mut t_0: Tstrata_types_Result_bf59562b;
let mut r_14: Tstrata_types_Result_8e211b41;
t_0 = k_strata_kernel_json_de_str_172dcb3a(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_1: Arc<String>;
let mut t_2: Tstrata_types_Result_b9edf8d0;
let mut r_12: Tstrata_types_Result_8e211b41;
v_1 = __f0;
t_2 = k_strata_kernel_model_ViewId_new_6587dc4d(v_1);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b9edf8d0::C0(__f0) => {
let mut v_3: Tstrata_types_ViewId;
v_3 = __f0;
r_12 = Tstrata_types_Result_8e211b41 { v: Arc::new(__nm_Tstrata_types_Result_8e211b41::C0(v_3)) };
}
__nm_Tstrata_types_Result_b9edf8d0::C1(__f0) => {
let mut v_4: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
v_4 = __f0;
t_5 = k_strata_kernel_json_de_types_ViewId_13e3fb26_k3bdf0d74();
t_6 = __nm_cat(t_5, &*{v_4.f_0});
t_7 = k_strata_kernel_json_de_types_ViewId_13e3fb26_k1eb6790e();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = __nm_cat(t_8, &*{v_4.f_1});
t_10 = k_strata_kernel_json_de_types_ViewId_13e3fb26_k6bb63759();
t_11 = __nm_cat(t_9, &*{t_10});
r_12 = Tstrata_types_Result_8e211b41 { v: Arc::new(__nm_Tstrata_types_Result_8e211b41::C1(t_11)) };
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
r_14 = Tstrata_types_Result_8e211b41 { v: Arc::new(__nm_Tstrata_types_Result_8e211b41::C1(v_13)) };
}
_ => {
__nm_trap();
}
}
}
return r_14;
}

fn k_strata_kernel_json_de_types_ViewId_13e3fb26_k1eb6790e__nm_init() -> Arc<String> {
return Arc::new(String::from(" breaks its "));
}

pub fn k_strata_kernel_json_de_types_ViewId_13e3fb26_k1eb6790e() -> Arc<String> { __nm_konst(5397775867256288435u64, "k_strata_kernel_json_de_types_ViewId_13e3fb26_k1eb6790e", k_strata_kernel_json_de_types_ViewId_13e3fb26_k1eb6790e__nm_init) }

fn k_strata_kernel_json_de_types_ViewId_13e3fb26_k3bdf0d74__nm_init() -> Arc<String> {
return Arc::new(String::from("a value of type "));
}

pub fn k_strata_kernel_json_de_types_ViewId_13e3fb26_k3bdf0d74() -> Arc<String> { __nm_konst(7072223129743964138u64, "k_strata_kernel_json_de_types_ViewId_13e3fb26_k3bdf0d74", k_strata_kernel_json_de_types_ViewId_13e3fb26_k3bdf0d74__nm_init) }

fn k_strata_kernel_json_de_types_ViewId_13e3fb26_k6bb63759__nm_init() -> Arc<String> {
return Arc::new(String::from(" constraint"));
}

pub fn k_strata_kernel_json_de_types_ViewId_13e3fb26_k6bb63759() -> Arc<String> { __nm_konst(14902627194473617533u64, "k_strata_kernel_json_de_types_ViewId_13e3fb26_k6bb63759", k_strata_kernel_json_de_types_ViewId_13e3fb26_k6bb63759__nm_init) }

