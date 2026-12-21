#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
use nms_std_array::*;
use nms_std_char_cyc_1::*;
use nms_std_char_cyc_2::*;
use nms_std_char_cyc_3::*;
use nms_std_cmp::*;
use nms_std_eq::*;
use nms_std_set::*;
use nms_std_utf8::*;
use nms_strata_kernel_debug_cyc::*;
use nms_strata_kernel_json_de::*;
use nms_strata_kernel_json_de_types_1::*;
use nms_strata_kernel_json_de_types_2::*;
use nms_strata_kernel_model::*;
use nms_strata_types_1::*;
use nms_strata_types_2::*;

pub fn k_strata_kernel_json_de_types_Action_64bc68af(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_5e924abe {
let mut r_68: Tstrata_types_Result_5e924abe;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_2: Arc<String>;
let mut x_3: Arc<String>;
let mut t_4: u8;
let mut r_15: Tstrata_types_Result_5e924abe;
v_2 = __f0.clone();
x_3 = v_2;
t_4 = __nm_seq(&*{x_3.as_str()}, &*{"Read"});
if (t_4) != 0 {
r_15 = k_strata_kernel_json_de_types_Action_64bc68af_kc42327da();
} else {
let mut t_5: u8;
let mut r_14: Tstrata_types_Result_5e924abe;
t_5 = __nm_seq(&*{x_3.as_str()}, &*{"Create"});
if (t_5) != 0 {
r_14 = k_strata_kernel_json_de_types_Action_64bc68af_k4f26d23e();
} else {
let mut t_6: u8;
let mut r_13: Tstrata_types_Result_5e924abe;
t_6 = __nm_seq(&*{x_3.as_str()}, &*{"Update"});
if (t_6) != 0 {
r_13 = k_strata_kernel_json_de_types_Action_64bc68af_kaacd4579();
} else {
let mut t_7: u8;
let mut r_12: Tstrata_types_Result_5e924abe;
t_7 = __nm_seq(&*{x_3.as_str()}, &*{"Delete"});
if (t_7) != 0 {
r_12 = k_strata_kernel_json_de_types_Action_64bc68af_k49882dd5();
} else {
let mut t_8: u8;
let mut r_11: Tstrata_types_Result_5e924abe;
t_8 = __nm_seq(&*{x_3.as_str()}, &*{"Manage"});
if (t_8) != 0 {
r_11 = k_strata_kernel_json_de_types_Action_64bc68af_kf11552a5();
} else {
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
t_9 = __nm_cat(__nm_t8145eac8b439b158(), &*{x_3});
t_10 = __nm_cat(t_9, &*{"`, expected one of `Read`, `Create`, `Update`, `Delete`, `Manage`"});
r_11 = Tstrata_types_Result_5e924abe { v: Arc::new(__nm_Tstrata_types_Result_5e924abe::C1(t_10)) };
}
r_12 = r_11;
}
r_13 = r_12;
}
r_14 = r_13;
}
r_15 = r_14;
}
r_68 = r_15;
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_17: Tstd_Map_3e2222ea;
let mut t_18: Big;
let mut t_19: Big;
let mut t_20: u8;
let mut r_67: Tstrata_types_Result_5e924abe;
v_17 = __f0.clone();
t_18 = k_std_map_size_a9803e75(v_17.clone());
t_19 = Big::S(1i64);
t_20 = __nm_beq(t_18, t_19);
if (t_20) != 0 {
let mut t_21: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_22: Big;
let mut t_23: Big;
let mut t_24: Tstd_Tuple2_10f8778a;
let mut t_25: u8;
let mut r_66: Tstrata_types_Result_5e924abe;
t_21 = k_std_map_entries_cdcfb600(v_17);
t_22 = Big::S(0i64);
t_23 = __nm_bofu((((t_21.len() as u64)) as u128));
if (((__nm_blt(t_22.clone(), Big::S(0i64))) | (__nm_ble(t_23, t_22.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.Action", &*{"array: out of bounds"});
} else {
}
t_24 = {t_21}[__nm_ix(((__nm_btos(t_22)) as u64))].clone();
t_25 = __nm_seq(&*{t_24.f_0.as_str()}, &*{"Read"});
if (t_25) != 0 {
let mut r_31: Tstrata_types_Result_5e924abe;
{ let __nm_s = t_24.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_31 = k_strata_kernel_json_de_types_Action_64bc68af_kc42327da();
}
_ => {
r_31 = k_strata_kernel_json_de_invalid_52d07b2b_u(t_24.f_1, __nm_tdf174922d38a9e92());
}
}
}
r_66 = r_31;
} else {
let mut t_32: u8;
let mut r_65: Tstrata_types_Result_5e924abe;
t_32 = __nm_seq(&*{t_24.f_0.as_str()}, &*{"Create"});
if (t_32) != 0 {
let mut r_38: Tstrata_types_Result_5e924abe;
{ let __nm_s = t_24.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_38 = k_strata_kernel_json_de_types_Action_64bc68af_k4f26d23e();
}
_ => {
r_38 = k_strata_kernel_json_de_invalid_52d07b2b_u(t_24.f_1, __nm_tdf174922d38a9e92());
}
}
}
r_65 = r_38;
} else {
let mut t_39: u8;
let mut r_64: Tstrata_types_Result_5e924abe;
t_39 = __nm_seq(&*{t_24.f_0.as_str()}, &*{"Update"});
if (t_39) != 0 {
let mut r_45: Tstrata_types_Result_5e924abe;
{ let __nm_s = t_24.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_45 = k_strata_kernel_json_de_types_Action_64bc68af_kaacd4579();
}
_ => {
r_45 = k_strata_kernel_json_de_invalid_52d07b2b_u(t_24.f_1, __nm_tdf174922d38a9e92());
}
}
}
r_64 = r_45;
} else {
let mut t_46: u8;
let mut r_63: Tstrata_types_Result_5e924abe;
t_46 = __nm_seq(&*{t_24.f_0.as_str()}, &*{"Delete"});
if (t_46) != 0 {
let mut r_52: Tstrata_types_Result_5e924abe;
{ let __nm_s = t_24.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_52 = k_strata_kernel_json_de_types_Action_64bc68af_k49882dd5();
}
_ => {
r_52 = k_strata_kernel_json_de_invalid_52d07b2b_u(t_24.f_1, __nm_tdf174922d38a9e92());
}
}
}
r_63 = r_52;
} else {
let mut t_53: u8;
let mut r_62: Tstrata_types_Result_5e924abe;
t_53 = __nm_seq(&*{t_24.f_0.as_str()}, &*{"Manage"});
if (t_53) != 0 {
let mut r_59: Tstrata_types_Result_5e924abe;
{ let __nm_s = t_24.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_59 = k_strata_kernel_json_de_types_Action_64bc68af_kf11552a5();
}
_ => {
r_59 = k_strata_kernel_json_de_invalid_52d07b2b_u(t_24.f_1, __nm_tdf174922d38a9e92());
}
}
}
r_62 = r_59;
} else {
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
t_60 = __nm_cat(__nm_t8145eac8b439b158(), &*{t_24.f_0});
t_61 = __nm_cat(t_60, &*{"`, expected one of `Read`, `Create`, `Update`, `Delete`, `Manage`"});
r_62 = Tstrata_types_Result_5e924abe { v: Arc::new(__nm_Tstrata_types_Result_5e924abe::C1(t_61)) };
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
} else {
r_67 = k_strata_kernel_json_de_types_Action_64bc68af_kc5c87dc4();
}
r_68 = r_67;
}
_ => {
r_68 = k_strata_kernel_json_de_invalid_52d07b2b_u(a0, __nm_t433218495f2dcbde());
}
}
}
return r_68;
}

fn k_strata_kernel_json_de_types_Action_64bc68af_k49882dd5__nm_init() -> Tstrata_types_Result_5e924abe {
let mut t_0: Tstrata_types_Action;
t_0 = __nm_c37854f3762555568();
return Tstrata_types_Result_5e924abe { v: Arc::new(__nm_Tstrata_types_Result_5e924abe::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_Action_64bc68af_k49882dd5() -> Tstrata_types_Result_5e924abe { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_Action_64bc68af_k49882dd5, k_strata_kernel_json_de_types_Action_64bc68af_k49882dd5__nm_init)) }

fn k_strata_kernel_json_de_types_Action_64bc68af_k4f26d23e__nm_init() -> Tstrata_types_Result_5e924abe {
let mut t_0: Tstrata_types_Action;
t_0 = __nm_cd7e907b0be59c8de();
return Tstrata_types_Result_5e924abe { v: Arc::new(__nm_Tstrata_types_Result_5e924abe::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_Action_64bc68af_k4f26d23e() -> Tstrata_types_Result_5e924abe { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_Action_64bc68af_k4f26d23e, k_strata_kernel_json_de_types_Action_64bc68af_k4f26d23e__nm_init)) }

fn k_strata_kernel_json_de_types_Action_64bc68af_kaacd4579__nm_init() -> Tstrata_types_Result_5e924abe {
let mut t_0: Tstrata_types_Action;
t_0 = __nm_cf4f789ea8d153cdf();
return Tstrata_types_Result_5e924abe { v: Arc::new(__nm_Tstrata_types_Result_5e924abe::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_Action_64bc68af_kaacd4579() -> Tstrata_types_Result_5e924abe { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_Action_64bc68af_kaacd4579, k_strata_kernel_json_de_types_Action_64bc68af_kaacd4579__nm_init)) }

fn k_strata_kernel_json_de_types_Action_64bc68af_kc42327da__nm_init() -> Tstrata_types_Result_5e924abe {
let mut t_0: Tstrata_types_Action;
t_0 = __nm_cd8553772cad69445();
return Tstrata_types_Result_5e924abe { v: Arc::new(__nm_Tstrata_types_Result_5e924abe::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_Action_64bc68af_kc42327da() -> Tstrata_types_Result_5e924abe { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_Action_64bc68af_kc42327da, k_strata_kernel_json_de_types_Action_64bc68af_kc42327da__nm_init)) }

fn k_strata_kernel_json_de_types_Action_64bc68af_kc5c87dc4__nm_init() -> Tstrata_types_Result_5e924abe {
return Tstrata_types_Result_5e924abe { v: Arc::new(__nm_Tstrata_types_Result_5e924abe::C1(__nm_tb0520e1a5a85dd8e())) };
}

pub fn k_strata_kernel_json_de_types_Action_64bc68af_kc5c87dc4() -> Tstrata_types_Result_5e924abe { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_Action_64bc68af_kc5c87dc4, k_strata_kernel_json_de_types_Action_64bc68af_kc5c87dc4__nm_init)) }

fn k_strata_kernel_json_de_types_Action_64bc68af_kf11552a5__nm_init() -> Tstrata_types_Result_5e924abe {
let mut t_0: Tstrata_types_Action;
t_0 = __nm_c8d067e32915063b8();
return Tstrata_types_Result_5e924abe { v: Arc::new(__nm_Tstrata_types_Result_5e924abe::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_Action_64bc68af_kf11552a5() -> Tstrata_types_Result_5e924abe { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_Action_64bc68af_kf11552a5, k_strata_kernel_json_de_types_Action_64bc68af_kf11552a5__nm_init)) }

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_090e02c8 {
let mut r_319: Tstrata_types_Result_090e02c8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_3: Arc<Vec<Tstrata_types_Json>>;
v_3 = __f0.clone();
r_319 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o0(v_3);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_118: Tstd_Map_3e2222ea;
v_118 = __f0.clone();
r_319 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o5(v_118);
}
_ => {
r_319 = k_strata_kernel_json_de_invalid_da98bf17_u(a0, __nm_te2ccc53d2c9bff97());
}
}
}
return r_319;
}

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k1e7cacef__nm_init() -> Tstrata_types_Result_b92b7ad2 {
return Tstrata_types_Result_b92b7ad2 { v: Arc::new(__nm_Tstrata_types_Result_b92b7ad2::C1(__nm_tc7767cca0977c447())) };
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k1e7cacef() -> Tstrata_types_Result_b92b7ad2 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k1e7cacef, k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k1e7cacef__nm_init)) }

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k2fb22998__nm_init() -> Tstrata_types_Result_6fef6581 {
let mut t_0: Tstd_Option_d2b846bf;
t_0 = __nm_c5345d20e97004160();
return Tstrata_types_Result_6fef6581 { v: Arc::new(__nm_Tstrata_types_Result_6fef6581::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k2fb22998() -> Tstrata_types_Result_6fef6581 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k2fb22998, k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k2fb22998__nm_init)) }

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k409790ce__nm_init() -> Tstrata_types_Result_d3d5c62b {
return Tstrata_types_Result_d3d5c62b { v: Arc::new(__nm_Tstrata_types_Result_d3d5c62b::C1(__nm_te6f22651150b4177())) };
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k409790ce() -> Tstrata_types_Result_d3d5c62b { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k409790ce, k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k409790ce__nm_init)) }

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k5ae61c76__nm_init() -> Tstrata_types_Result_248e2173 {
return Tstrata_types_Result_248e2173 { v: Arc::new(__nm_Tstrata_types_Result_248e2173::C1(__nm_te1e456b831e8978e())) };
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k5ae61c76() -> Tstrata_types_Result_248e2173 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k5ae61c76, k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k5ae61c76__nm_init)) }

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k6910f983__nm_init() -> Tstrata_types_Result_cb42b998 {
let mut t_0: Tstd_Option_e029f5cd;
t_0 = __nm_c7b2276ccfbf317bf();
return Tstrata_types_Result_cb42b998 { v: Arc::new(__nm_Tstrata_types_Result_cb42b998::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k6910f983() -> Tstrata_types_Result_cb42b998 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k6910f983, k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k6910f983__nm_init)) }

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k8593bdf0__nm_init() -> Tstrata_types_Result_af9d5fe1 {
let mut t_0: Tstd_Option_e67dac91;
t_0 = __nm_c7d08040f59e2978b();
return Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k8593bdf0() -> Tstrata_types_Result_af9d5fe1 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k8593bdf0, k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k8593bdf0__nm_init)) }

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k88ce5e02__nm_init() -> Tstrata_types_Result_248e2173 {
return Tstrata_types_Result_248e2173 { v: Arc::new(__nm_Tstrata_types_Result_248e2173::C1(__nm_td9ffd4d1b98e3413())) };
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k88ce5e02() -> Tstrata_types_Result_248e2173 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k88ce5e02, k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k88ce5e02__nm_init)) }

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k9c72fa5d__nm_init() -> Tstrata_types_Result_b92b7ad2 {
return Tstrata_types_Result_b92b7ad2 { v: Arc::new(__nm_Tstrata_types_Result_b92b7ad2::C1(__nm_tecc58eeb14bc3d1c())) };
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k9c72fa5d() -> Tstrata_types_Result_b92b7ad2 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k9c72fa5d, k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k9c72fa5d__nm_init)) }

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kb72de8aa__nm_init() -> Tstrata_types_Result_f41683d1 {
return Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C1(__nm_t3d0e99ffb0fc9c95())) };
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kb72de8aa() -> Tstrata_types_Result_f41683d1 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kb72de8aa, k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kb72de8aa__nm_init)) }

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kb9009bdd__nm_init() -> Tstrata_types_Result_a2423d7d {
let mut t_0: Tstd_Option_2ff8609c;
t_0 = __nm_c25ed20748078e4a5();
return Tstrata_types_Result_a2423d7d { v: Arc::new(__nm_Tstrata_types_Result_a2423d7d::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kb9009bdd() -> Tstrata_types_Result_a2423d7d { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kb9009bdd, k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kb9009bdd__nm_init)) }

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kc8a98bce__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kc8a98bce() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kc8a98bce, k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kc8a98bce__nm_init)) }

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kd362a328__nm_init() -> Tstrata_types_Result_f41683d1 {
return Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C1(__nm_t1a6fd7165f60f84a())) };
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kd362a328() -> Tstrata_types_Result_f41683d1 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kd362a328, k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kd362a328__nm_init)) }

fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kf5534fdb__nm_init() -> Tstrata_types_Result_d3d5c62b {
return Tstrata_types_Result_d3d5c62b { v: Arc::new(__nm_Tstrata_types_Result_d3d5c62b::C1(__nm_t25958ba7e5a35633())) };
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kf5534fdb() -> Tstrata_types_Result_d3d5c62b { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kf5534fdb, k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kf5534fdb__nm_init)) }

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o0(mut v_3: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_090e02c8 {
let mut x_4: Big;
let mut t_5: Big;
let mut t_6: u8;
let mut r_10: Tstrata_types_Result_b92b7ad2;
let mut x_11: Tstrata_types_Result_b92b7ad2;
let mut r_117: Tstrata_types_Result_090e02c8;
let mut r_319: Tstrata_types_Result_090e02c8;
x_4 = __nm_bofu((((v_3.len() as u64)) as u128));
t_5 = Big::S(0i64);
t_6 = __nm_blt(t_5, x_4.clone());
if (t_6) != 0 {
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: Tstrata_types_Json;
t_7 = Big::S(0i64);
t_8 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_7.clone(), Big::S(0i64))) | (__nm_ble(t_8, t_7.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.AggregateDef", &*{"array: out of bounds"});
} else {
}
t_9 = v_3[__nm_ix(((__nm_btos(t_7)) as u64))].clone();
r_10 = k_strata_kernel_json_de_types_AggregateId_8cc95ee0(t_9);
} else {
r_10 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k9c72fa5d();
}
x_11 = r_10;
{ let __nm_s = x_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b92b7ad2::C0(__f0) => {
let mut v_12: Tstrata_types_AggregateId;
v_12 = __f0;
r_117 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o1(x_4, v_3, v_12);
}
__nm_Tstrata_types_Result_b92b7ad2::C1(__f0) => {
let mut v_116: Arc<String>;
v_116 = __f0;
r_117 = Tstrata_types_Result_090e02c8 { v: Arc::new(__nm_Tstrata_types_Result_090e02c8::C1(v_116)) };
}
_ => {
__nm_trap();
}
}
}
r_319 = r_117;
return r_319;
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o1(mut x_4: Big, mut v_3: Arc<Vec<Tstrata_types_Json>>, mut v_12: Tstrata_types_AggregateId) -> Tstrata_types_Result_090e02c8 {
let mut t_13: Big;
let mut t_14: u8;
let mut r_18: Tstrata_types_Result_d3d5c62b;
let mut x_19: Tstrata_types_Result_d3d5c62b;
let mut r_115: Tstrata_types_Result_090e02c8;
let mut r_117: Tstrata_types_Result_090e02c8;
t_13 = Big::S(1i64);
t_14 = __nm_blt(t_13, x_4.clone());
if (t_14) != 0 {
let mut t_15: Big;
let mut t_16: Big;
let mut t_17: Tstrata_types_Json;
t_15 = Big::S(1i64);
t_16 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_15.clone(), Big::S(0i64))) | (__nm_ble(t_16, t_15.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.AggregateDef", &*{"array: out of bounds"});
} else {
}
t_17 = v_3[__nm_ix(((__nm_btos(t_15)) as u64))].clone();
r_18 = k_strata_kernel_json_de_types_AggregateKin_1ce56349(t_17);
} else {
r_18 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kf5534fdb();
}
x_19 = r_18;
{ let __nm_s = x_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d3d5c62b::C0(__f0) => {
let mut v_20: Tstrata_types_AggregateKind;
v_20 = __f0;
r_115 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o2(x_4, v_3, v_12, v_20);
}
__nm_Tstrata_types_Result_d3d5c62b::C1(__f0) => {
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

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o10(mut v_154: Tstrata_types_Json) -> Tstd_Option_78d0d399 {
let mut t_155: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_248e2173>;
let mut t_156: Tstrata_types_Result_cb42b998;
let mut r_157: Tstd_Option_78d0d399;
t_155 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_248e2173 { k_strata_kernel_json_de_u32_8630af84(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_248e2173>) };
t_156 = k_strata_kernel_json_de_option_8dbdf0f4_u(t_155, v_154);
r_157 = Tstd_Option_78d0d399 { v: Arc::new(__nm_Tstd_Option_78d0d399::C1(t_156)) };
return r_157;
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o11(mut v_173: Tstrata_types_Json) -> Tstd_Option_18833224 {
let mut t_174: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_45844d2c>;
let mut t_175: Tstrata_types_Result_6fef6581;
let mut r_176: Tstd_Option_18833224;
t_174 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_45844d2c { k_strata_kernel_json_de_types_TimeBucket_3c4baba3(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_45844d2c>) };
t_175 = k_strata_kernel_json_de_option_7e289bf7_u(t_174, v_173);
r_176 = Tstd_Option_18833224 { v: Arc::new(__nm_Tstd_Option_18833224::C1(t_175)) };
return r_176;
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o12(mut v_180: Tstrata_types_Json) -> Tstd_Option_78ae85ed {
let mut t_181: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_92771fe4>;
let mut t_182: Tstrata_types_Result_a2423d7d;
let mut r_183: Tstd_Option_78ae85ed;
t_181 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_92771fe4 { k_strata_kernel_json_de_types_SummaryDecl_befe78fd(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_92771fe4>) };
t_182 = k_strata_kernel_json_de_option_f4878172_u(t_181, v_180);
r_183 = Tstd_Option_78ae85ed { v: Arc::new(__nm_Tstd_Option_78ae85ed::C1(t_182)) };
return r_183;
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o13(mut v_186: Tstrata_types_Result_b92b7ad2, mut x_185: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_190: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_191: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_186;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b92b7ad2::C0(__f0) => {
r_190 = x_185;
}
__nm_Tstrata_types_Result_b92b7ad2::C1(__f0) => {
let mut v_188: Arc<String>;
let mut t_189: Tstd_Tuple2_c93ae201;
v_188 = __f0;
t_189 = Tstd_Tuple2_c93ae201 { f_0: __nm_tfde4253a55b7c4de(), f_1: v_188 };
r_190 = { let mut __t = x_185; let __v = t_189; __nm_push("strata.kernel.json.de.types.AggregateDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_191 = r_190;
return r_191;
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o14(mut v_193: Tstrata_types_Result_d3d5c62b, mut x_192: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_197: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_198: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_193;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d3d5c62b::C0(__f0) => {
r_197 = x_192;
}
__nm_Tstrata_types_Result_d3d5c62b::C1(__f0) => {
let mut v_195: Arc<String>;
let mut t_196: Tstd_Tuple2_c93ae201;
v_195 = __f0;
t_196 = Tstd_Tuple2_c93ae201 { f_0: __nm_t08f0939b59186bba(), f_1: v_195 };
r_197 = { let mut __t = x_192; let __v = t_196; __nm_push("strata.kernel.json.de.types.AggregateDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_198 = r_197;
return r_198;
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o15(mut v_200: Tstrata_types_Result_af9d5fe1, mut x_199: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_204: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_205: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_200;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
r_204 = x_199;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_202: Arc<String>;
let mut t_203: Tstd_Tuple2_c93ae201;
v_202 = __f0;
t_203 = Tstd_Tuple2_c93ae201 { f_0: __nm_t9314295f797c7411(), f_1: v_202 };
r_204 = { let mut __t = x_199; let __v = t_203; __nm_push("strata.kernel.json.de.types.AggregateDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_205 = r_204;
return r_205;
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o16(mut v_207: Tstrata_types_Result_af9d5fe1, mut x_206: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_211: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_212: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_207;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
r_211 = x_206;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_209: Arc<String>;
let mut t_210: Tstd_Tuple2_c93ae201;
v_209 = __f0;
t_210 = Tstd_Tuple2_c93ae201 { f_0: __nm_t4598f97d3fb2b494(), f_1: v_209 };
r_211 = { let mut __t = x_206; let __v = t_210; __nm_push("strata.kernel.json.de.types.AggregateDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_212 = r_211;
return r_212;
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o17(mut v_214: Tstrata_types_Result_af9d5fe1, mut x_213: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_218: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_219: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_214;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
r_218 = x_213;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_216: Arc<String>;
let mut t_217: Tstd_Tuple2_c93ae201;
v_216 = __f0;
t_217 = Tstd_Tuple2_c93ae201 { f_0: __nm_td022ee7d29a2ba41(), f_1: v_216 };
r_218 = { let mut __t = x_213; let __v = t_217; __nm_push("strata.kernel.json.de.types.AggregateDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_219 = r_218;
return r_219;
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o18(mut v_221: Tstrata_types_Result_cb42b998, mut x_220: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_225: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_226: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_221;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cb42b998::C0(__f0) => {
r_225 = x_220;
}
__nm_Tstrata_types_Result_cb42b998::C1(__f0) => {
let mut v_223: Arc<String>;
let mut t_224: Tstd_Tuple2_c93ae201;
v_223 = __f0;
t_224 = Tstd_Tuple2_c93ae201 { f_0: __nm_t6ddbb70841566b0d(), f_1: v_223 };
r_225 = { let mut __t = x_220; let __v = t_224; __nm_push("strata.kernel.json.de.types.AggregateDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_226 = r_225;
return r_226;
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o19(mut v_228: Tstrata_types_Result_f41683d1, mut x_227: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_232: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_233: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_228;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
r_232 = x_227;
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
let mut v_230: Arc<String>;
let mut t_231: Tstd_Tuple2_c93ae201;
v_230 = __f0;
t_231 = Tstd_Tuple2_c93ae201 { f_0: __nm_t5c2699dfcb53362e(), f_1: v_230 };
r_232 = { let mut __t = x_227; let __v = t_231; __nm_push("strata.kernel.json.de.types.AggregateDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_233 = r_232;
return r_233;
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o2(mut x_4: Big, mut v_3: Arc<Vec<Tstrata_types_Json>>, mut v_12: Tstrata_types_AggregateId, mut v_20: Tstrata_types_AggregateKind) -> Tstrata_types_Result_090e02c8 {
let mut t_21: Big;
let mut t_22: u8;
let mut r_27: Tstrata_types_Result_af9d5fe1;
let mut x_28: Tstrata_types_Result_af9d5fe1;
let mut r_113: Tstrata_types_Result_090e02c8;
let mut r_115: Tstrata_types_Result_090e02c8;
t_21 = Big::S(2i64);
t_22 = __nm_blt(t_21, x_4.clone());
if (t_22) != 0 {
let mut t_23: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_24: Big;
let mut t_25: Big;
let mut t_26: Tstrata_types_Json;
t_23 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_24 = Big::S(2i64);
t_25 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_24.clone(), Big::S(0i64))) | (__nm_ble(t_25, t_24.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.AggregateDef", &*{"array: out of bounds"});
} else {
}
t_26 = v_3[__nm_ix(((__nm_btos(t_24)) as u64))].clone();
r_27 = k_strata_kernel_json_de_option_4b37a427_u(t_23, t_26);
} else {
r_27 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k8593bdf0();
}
x_28 = r_27;
{ let __nm_s = x_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
let mut v_29: Tstd_Option_e67dac91;
v_29 = __f0;
r_113 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o3(x_4, v_3, v_12, v_20, v_29);
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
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
return r_115;
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o20(mut v_235: Tstrata_types_Result_248e2173, mut x_234: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_239: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_240: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_235;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_248e2173::C0(__f0) => {
r_239 = x_234;
}
__nm_Tstrata_types_Result_248e2173::C1(__f0) => {
let mut v_237: Arc<String>;
let mut t_238: Tstd_Tuple2_c93ae201;
v_237 = __f0;
t_238 = Tstd_Tuple2_c93ae201 { f_0: __nm_t091fd52a74634f64(), f_1: v_237 };
r_239 = { let mut __t = x_234; let __v = t_238; __nm_push("strata.kernel.json.de.types.AggregateDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_240 = r_239;
return r_240;
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o21(mut v_242: Tstrata_types_Result_6fef6581, mut x_241: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_246: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_247: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_242;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6fef6581::C0(__f0) => {
r_246 = x_241;
}
__nm_Tstrata_types_Result_6fef6581::C1(__f0) => {
let mut v_244: Arc<String>;
let mut t_245: Tstd_Tuple2_c93ae201;
v_244 = __f0;
t_245 = Tstd_Tuple2_c93ae201 { f_0: __nm_t3aa5b753ed597178(), f_1: v_244 };
r_246 = { let mut __t = x_241; let __v = t_245; __nm_push("strata.kernel.json.de.types.AggregateDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_247 = r_246;
return r_247;
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o22(mut v_249: Tstrata_types_Result_a2423d7d, mut x_248: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_253: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_254: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_249;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a2423d7d::C0(__f0) => {
r_253 = x_248;
}
__nm_Tstrata_types_Result_a2423d7d::C1(__f0) => {
let mut v_251: Arc<String>;
let mut t_252: Tstd_Tuple2_c93ae201;
v_251 = __f0;
t_252 = Tstd_Tuple2_c93ae201 { f_0: __nm_t58711169396ded5c(), f_1: v_251 };
r_253 = { let mut __t = x_248; let __v = t_252; __nm_push("strata.kernel.json.de.types.AggregateDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_254 = r_253;
return r_254;
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o23(mut t_258: Tstd_Tuple2_c93ae201, mut v_262: Tstd_Tuple2_c93ae201, mut t_257: Tstd_Option_28373926) -> Tstd_Option_28373926 {
let mut t_263: u8;
let mut r_264: Tstd_Option_28373926;
let mut r_265: Tstd_Option_28373926;
t_263 = __nm_slt(&*{t_258.f_0.as_str()}, &*{v_262.f_0});
if (t_263) != 0 {
r_264 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_258)) };
} else {
r_264 = t_257;
}
r_265 = r_264;
return r_265;
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o3(mut x_4: Big, mut v_3: Arc<Vec<Tstrata_types_Json>>, mut v_12: Tstrata_types_AggregateId, mut v_20: Tstrata_types_AggregateKind, mut v_29: Tstd_Option_e67dac91) -> Tstrata_types_Result_090e02c8 {
let mut t_30: Big;
let mut t_31: u8;
let mut r_36: Tstrata_types_Result_af9d5fe1;
let mut x_37: Tstrata_types_Result_af9d5fe1;
let mut r_111: Tstrata_types_Result_090e02c8;
let mut r_113: Tstrata_types_Result_090e02c8;
t_30 = Big::S(3i64);
t_31 = __nm_blt(t_30, x_4.clone());
if (t_31) != 0 {
let mut t_32: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_33: Big;
let mut t_34: Big;
let mut t_35: Tstrata_types_Json;
t_32 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_33 = Big::S(3i64);
t_34 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_33.clone(), Big::S(0i64))) | (__nm_ble(t_34, t_33.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.AggregateDef", &*{"array: out of bounds"});
} else {
}
t_35 = v_3[__nm_ix(((__nm_btos(t_33)) as u64))].clone();
r_36 = k_strata_kernel_json_de_option_4b37a427_u(t_32, t_35);
} else {
r_36 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k8593bdf0();
}
x_37 = r_36;
{ let __nm_s = x_37;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
let mut v_38: Tstd_Option_e67dac91;
v_38 = __f0;
r_111 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o4(x_4, v_3, v_12, v_20, v_29, v_38);
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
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
return r_113;
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o4(mut x_4: Big, mut v_3: Arc<Vec<Tstrata_types_Json>>, mut v_12: Tstrata_types_AggregateId, mut v_20: Tstrata_types_AggregateKind, mut v_29: Tstd_Option_e67dac91, mut v_38: Tstd_Option_e67dac91) -> Tstrata_types_Result_090e02c8 {
let mut t_39: Big;
let mut t_40: u8;
let mut r_45: Tstrata_types_Result_af9d5fe1;
let mut x_46: Tstrata_types_Result_af9d5fe1;
let mut r_109: Tstrata_types_Result_090e02c8;
let mut r_111: Tstrata_types_Result_090e02c8;
t_39 = Big::S(4i64);
t_40 = __nm_blt(t_39, x_4.clone());
if (t_40) != 0 {
let mut t_41: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_42: Big;
let mut t_43: Big;
let mut t_44: Tstrata_types_Json;
t_41 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_42 = Big::S(4i64);
t_43 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_42.clone(), Big::S(0i64))) | (__nm_ble(t_43, t_42.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.AggregateDef", &*{"array: out of bounds"});
} else {
}
t_44 = v_3[__nm_ix(((__nm_btos(t_42)) as u64))].clone();
r_45 = k_strata_kernel_json_de_option_4b37a427_u(t_41, t_44);
} else {
r_45 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k8593bdf0();
}
x_46 = r_45;
{ let __nm_s = x_46;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
let mut v_47: Tstd_Option_e67dac91;
let mut t_48: Big;
let mut t_49: u8;
let mut r_54: Tstrata_types_Result_cb42b998;
let mut x_55: Tstrata_types_Result_cb42b998;
let mut r_107: Tstrata_types_Result_090e02c8;
v_47 = __f0;
t_48 = Big::S(5i64);
t_49 = __nm_blt(t_48, x_4.clone());
if (t_49) != 0 {
let mut t_50: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_248e2173>;
let mut t_51: Big;
let mut t_52: Big;
let mut t_53: Tstrata_types_Json;
t_50 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_248e2173 { k_strata_kernel_json_de_u32_8630af84(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_248e2173>) };
t_51 = Big::S(5i64);
t_52 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_51.clone(), Big::S(0i64))) | (__nm_ble(t_52, t_51.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.AggregateDef", &*{"array: out of bounds"});
} else {
}
t_53 = v_3[__nm_ix(((__nm_btos(t_51)) as u64))].clone();
r_54 = k_strata_kernel_json_de_option_8dbdf0f4_u(t_50, t_53);
} else {
r_54 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k6910f983();
}
x_55 = r_54;
{ let __nm_s = x_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cb42b998::C0(__f0) => {
let mut v_56: Tstd_Option_e029f5cd;
let mut t_57: Big;
let mut t_58: u8;
let mut r_62: Tstrata_types_Result_f41683d1;
let mut x_63: Tstrata_types_Result_f41683d1;
let mut r_105: Tstrata_types_Result_090e02c8;
v_56 = __f0;
t_57 = Big::S(6i64);
t_58 = __nm_blt(t_57, x_4.clone());
if (t_58) != 0 {
let mut t_59: Big;
let mut t_60: Big;
let mut t_61: Tstrata_types_Json;
t_59 = Big::S(6i64);
t_60 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_59.clone(), Big::S(0i64))) | (__nm_ble(t_60, t_59.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.AggregateDef", &*{"array: out of bounds"});
} else {
}
t_61 = v_3[__nm_ix(((__nm_btos(t_59)) as u64))].clone();
r_62 = k_strata_kernel_json_de_bool_96e37f39(t_61);
} else {
r_62 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kd362a328();
}
x_63 = r_62;
{ let __nm_s = x_63;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
let mut v_64: u8;
let mut t_65: Big;
let mut t_66: u8;
let mut r_70: Tstrata_types_Result_248e2173;
let mut x_71: Tstrata_types_Result_248e2173;
let mut r_103: Tstrata_types_Result_090e02c8;
v_64 = __f0;
t_65 = Big::S(7i64);
t_66 = __nm_blt(t_65, x_4.clone());
if (t_66) != 0 {
let mut t_67: Big;
let mut t_68: Big;
let mut t_69: Tstrata_types_Json;
t_67 = Big::S(7i64);
t_68 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_67.clone(), Big::S(0i64))) | (__nm_ble(t_68, t_67.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.AggregateDef", &*{"array: out of bounds"});
} else {
}
t_69 = v_3[__nm_ix(((__nm_btos(t_67)) as u64))].clone();
r_70 = k_strata_kernel_json_de_u32_8630af84(t_69);
} else {
r_70 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k5ae61c76();
}
x_71 = r_70;
{ let __nm_s = x_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_248e2173::C0(__f0) => {
let mut v_72: u32;
let mut t_73: Big;
let mut t_74: u8;
let mut r_79: Tstrata_types_Result_6fef6581;
let mut x_80: Tstrata_types_Result_6fef6581;
let mut r_101: Tstrata_types_Result_090e02c8;
v_72 = __f0;
t_73 = Big::S(8i64);
t_74 = __nm_blt(t_73, x_4.clone());
if (t_74) != 0 {
let mut t_75: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_45844d2c>;
let mut t_76: Big;
let mut t_77: Big;
let mut t_78: Tstrata_types_Json;
t_75 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_45844d2c { k_strata_kernel_json_de_types_TimeBucket_3c4baba3(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_45844d2c>) };
t_76 = Big::S(8i64);
t_77 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_76.clone(), Big::S(0i64))) | (__nm_ble(t_77, t_76.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.AggregateDef", &*{"array: out of bounds"});
} else {
}
t_78 = v_3[__nm_ix(((__nm_btos(t_76)) as u64))].clone();
r_79 = k_strata_kernel_json_de_option_7e289bf7_u(t_75, t_78);
} else {
r_79 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k2fb22998();
}
x_80 = r_79;
{ let __nm_s = x_80;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6fef6581::C0(__f0) => {
let mut v_81: Tstd_Option_d2b846bf;
let mut t_82: Big;
let mut t_83: u8;
let mut r_88: Tstrata_types_Result_a2423d7d;
let mut x_89: Tstrata_types_Result_a2423d7d;
let mut r_99: Tstrata_types_Result_090e02c8;
v_81 = __f0;
t_82 = Big::S(9i64);
t_83 = __nm_blt(t_82, x_4.clone());
if (t_83) != 0 {
let mut t_84: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_92771fe4>;
let mut t_85: Big;
let mut t_86: Big;
let mut t_87: Tstrata_types_Json;
t_84 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_92771fe4 { k_strata_kernel_json_de_types_SummaryDecl_befe78fd(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_92771fe4>) };
t_85 = Big::S(9i64);
t_86 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_85.clone(), Big::S(0i64))) | (__nm_ble(t_86, t_85.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.AggregateDef", &*{"array: out of bounds"});
} else {
}
t_87 = {v_3}[__nm_ix(((__nm_btos(t_85)) as u64))].clone();
r_88 = k_strata_kernel_json_de_option_f4878172_u(t_84, t_87);
} else {
r_88 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kb9009bdd();
}
x_89 = r_88;
{ let __nm_s = x_89;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a2423d7d::C0(__f0) => {
let mut v_90: Tstd_Option_2ff8609c;
let mut t_91: Big;
let mut t_92: u8;
let mut r_97: Tstrata_types_Result_090e02c8;
v_90 = __f0;
t_91 = Big::S(10i64);
t_92 = __nm_blt(t_91, x_4.clone());
if (t_92) != 0 {
let mut t_93: Arc<String>;
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
t_93 = __nm_bdec(x_4);
t_94 = __nm_cat(__nm_t48d9220caae0810f(), &*{t_93});
t_95 = __nm_cat(t_94, &*{", expected fewer elements in array"});
r_97 = Tstrata_types_Result_090e02c8 { v: Arc::new(__nm_Tstrata_types_Result_090e02c8::C1(t_95)) };
} else {
let mut t_96: Tstrata_types_AggregateDef;
t_96 = Tstrata_types_AggregateDef { f_0: v_12, f_1: v_20, f_2: v_29, f_3: v_38, f_4: v_47, f_5: v_56, f_6: v_64, f_7: v_72, f_8: v_81, f_9: v_90 };
r_97 = Tstrata_types_Result_090e02c8 { v: Arc::new(__nm_Tstrata_types_Result_090e02c8::C0(t_96)) };
}
r_99 = r_97;
}
__nm_Tstrata_types_Result_a2423d7d::C1(__f0) => {
let mut v_98: Arc<String>;
v_98 = __f0;
r_99 = Tstrata_types_Result_090e02c8 { v: Arc::new(__nm_Tstrata_types_Result_090e02c8::C1(v_98)) };
}
_ => {
__nm_trap();
}
}
}
r_101 = r_99;
}
__nm_Tstrata_types_Result_6fef6581::C1(__f0) => {
let mut v_100: Arc<String>;
v_100 = __f0;
r_101 = Tstrata_types_Result_090e02c8 { v: Arc::new(__nm_Tstrata_types_Result_090e02c8::C1(v_100)) };
}
_ => {
__nm_trap();
}
}
}
r_103 = r_101;
}
__nm_Tstrata_types_Result_248e2173::C1(__f0) => {
let mut v_102: Arc<String>;
v_102 = __f0;
r_103 = Tstrata_types_Result_090e02c8 { v: Arc::new(__nm_Tstrata_types_Result_090e02c8::C1(v_102)) };
}
_ => {
__nm_trap();
}
}
}
r_105 = r_103;
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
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
__nm_Tstrata_types_Result_cb42b998::C1(__f0) => {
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
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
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
return r_111;
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o5(mut v_118: Tstd_Map_3e2222ea) -> Tstrata_types_Result_090e02c8 {
let mut t_119: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_120: Tstd_Option_3ee93bd4;
let mut r_123: Tstd_Option_b1cf306a;
let mut x_124: Tstd_Option_b1cf306a;
let mut t_125: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_126: Tstd_Option_3ee93bd4;
let mut r_129: Tstd_Option_56bfc1f8;
let mut x_130: Tstd_Option_56bfc1f8;
let mut t_131: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_132: Tstd_Option_3ee93bd4;
let mut r_136: Tstd_Option_cd06b2a2;
let mut x_137: Tstd_Option_cd06b2a2;
let mut t_138: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_139: Tstd_Option_3ee93bd4;
let mut r_143: Tstd_Option_cd06b2a2;
let mut x_144: Tstd_Option_cd06b2a2;
let mut t_145: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_146: Tstd_Option_3ee93bd4;
let mut r_150: Tstd_Option_cd06b2a2;
let mut x_151: Tstd_Option_cd06b2a2;
let mut t_152: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_153: Tstd_Option_3ee93bd4;
let mut r_157: Tstd_Option_78d0d399;
let mut x_158: Tstd_Option_78d0d399;
let mut t_159: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_160: Tstd_Option_3ee93bd4;
let mut r_163: Tstd_Option_32fdea85;
let mut x_164: Tstd_Option_32fdea85;
let mut t_165: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_166: Tstd_Option_3ee93bd4;
let mut r_169: Tstd_Option_9b2c1158;
let mut x_170: Tstd_Option_9b2c1158;
let mut t_171: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_172: Tstd_Option_3ee93bd4;
let mut r_176: Tstd_Option_18833224;
let mut x_177: Tstd_Option_18833224;
let mut t_178: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_179: Tstd_Option_3ee93bd4;
let mut r_183: Tstd_Option_78ae85ed;
let mut x_184: Tstd_Option_78ae85ed;
let mut x_185: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_191: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_192: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_198: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_199: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_205: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_206: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_212: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_213: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_219: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_220: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_226: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_227: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_233: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_234: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_240: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_241: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_247: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_248: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_254: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_255: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_256: Tstd_Option_28373926;
let mut t_257: Tstd_Option_28373926;
let mut t_259: u64;
let mut t_260: u64;
let mut r_318: Tstrata_types_Result_090e02c8;
let mut r_319: Tstrata_types_Result_090e02c8;
t_119 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_120 = k_std_map_get_a108ffd7_u(t_119, v_118.clone(), __nm_tfde4253a55b7c4de());
{ let __nm_s = t_120;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_123 = __nm_c153b740d7c8ca5aa();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_121: Tstrata_types_Json;
let mut t_122: Tstrata_types_Result_b92b7ad2;
v_121 = __f0;
t_122 = k_strata_kernel_json_de_types_AggregateId_8cc95ee0(v_121);
r_123 = Tstd_Option_b1cf306a { v: Arc::new(__nm_Tstd_Option_b1cf306a::C1(t_122)) };
}
_ => {
__nm_trap();
}
}
}
x_124 = r_123;
t_125 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_126 = k_std_map_get_a108ffd7_u(t_125, v_118.clone(), __nm_t08f0939b59186bba());
{ let __nm_s = t_126;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_129 = __nm_c0cc2444225195cca();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_127: Tstrata_types_Json;
let mut t_128: Tstrata_types_Result_d3d5c62b;
v_127 = __f0;
t_128 = k_strata_kernel_json_de_types_AggregateKin_1ce56349(v_127);
r_129 = Tstd_Option_56bfc1f8 { v: Arc::new(__nm_Tstd_Option_56bfc1f8::C1(t_128)) };
}
_ => {
__nm_trap();
}
}
}
x_130 = r_129;
t_131 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_132 = k_std_map_get_a108ffd7_u(t_131, v_118.clone(), __nm_t9314295f797c7411());
{ let __nm_s = t_132;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_136 = __nm_c4f26bc2c330a73a8();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_133: Tstrata_types_Json;
v_133 = __f0;
r_136 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o7(v_133);
}
_ => {
__nm_trap();
}
}
}
x_137 = r_136;
t_138 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_139 = k_std_map_get_a108ffd7_u(t_138, v_118.clone(), __nm_t4598f97d3fb2b494());
{ let __nm_s = t_139;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_143 = __nm_c4f26bc2c330a73a8();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_140: Tstrata_types_Json;
v_140 = __f0;
r_143 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o8(v_140);
}
_ => {
__nm_trap();
}
}
}
x_144 = r_143;
t_145 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_146 = k_std_map_get_a108ffd7_u(t_145, v_118.clone(), __nm_td022ee7d29a2ba41());
{ let __nm_s = t_146;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_150 = __nm_c4f26bc2c330a73a8();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_147: Tstrata_types_Json;
v_147 = __f0;
r_150 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o9(v_147);
}
_ => {
__nm_trap();
}
}
}
x_151 = r_150;
t_152 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_153 = k_std_map_get_a108ffd7_u(t_152, v_118.clone(), __nm_t6ddbb70841566b0d());
{ let __nm_s = t_153;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_157 = __nm_ce7554af0ee394747();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_154: Tstrata_types_Json;
v_154 = __f0;
r_157 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o10(v_154);
}
_ => {
__nm_trap();
}
}
}
x_158 = r_157;
t_159 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_160 = k_std_map_get_a108ffd7_u(t_159, v_118.clone(), __nm_t5c2699dfcb53362e());
{ let __nm_s = t_160;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_163 = __nm_c67a5766cf8b0094b();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_161: Tstrata_types_Json;
let mut t_162: Tstrata_types_Result_f41683d1;
v_161 = __f0;
t_162 = k_strata_kernel_json_de_bool_96e37f39(v_161);
r_163 = Tstd_Option_32fdea85 { v: Arc::new(__nm_Tstd_Option_32fdea85::C1(t_162)) };
}
_ => {
__nm_trap();
}
}
}
x_164 = r_163;
t_165 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_166 = k_std_map_get_a108ffd7_u(t_165, v_118.clone(), __nm_t091fd52a74634f64());
{ let __nm_s = t_166;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_169 = __nm_c4ddfc779afd4e3d6();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_167: Tstrata_types_Json;
let mut t_168: Tstrata_types_Result_248e2173;
v_167 = __f0;
t_168 = k_strata_kernel_json_de_u32_8630af84(v_167);
r_169 = Tstd_Option_9b2c1158 { v: Arc::new(__nm_Tstd_Option_9b2c1158::C1(t_168)) };
}
_ => {
__nm_trap();
}
}
}
x_170 = r_169;
t_171 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_172 = k_std_map_get_a108ffd7_u(t_171, v_118.clone(), __nm_t3aa5b753ed597178());
{ let __nm_s = t_172;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_176 = __nm_c787778787a8e995e();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_173: Tstrata_types_Json;
v_173 = __f0;
r_176 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o11(v_173);
}
_ => {
__nm_trap();
}
}
}
x_177 = r_176;
t_178 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_179 = k_std_map_get_a108ffd7_u(t_178, v_118, __nm_t58711169396ded5c());
{ let __nm_s = t_179;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_183 = __nm_c9f508d93c86dee33();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_180: Tstrata_types_Json;
v_180 = __f0;
r_183 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o12(v_180);
}
_ => {
__nm_trap();
}
}
}
x_184 = r_183;
x_185 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kc8a98bce();
{ let __nm_s = x_124.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b1cf306a::C0 => {
r_191 = x_185;
}
__nm_Tstd_Option_b1cf306a::C1(__f0) => {
let mut v_186: Tstrata_types_Result_b92b7ad2;
v_186 = __f0.clone();
r_191 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o13(v_186, x_185);
}
_ => {
__nm_trap();
}
}
}
x_192 = r_191;
{ let __nm_s = x_130.clone();
match &*__nm_s.v {
__nm_Tstd_Option_56bfc1f8::C0 => {
r_198 = x_192;
}
__nm_Tstd_Option_56bfc1f8::C1(__f0) => {
let mut v_193: Tstrata_types_Result_d3d5c62b;
v_193 = __f0.clone();
r_198 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o14(v_193, x_192);
}
_ => {
__nm_trap();
}
}
}
x_199 = r_198;
{ let __nm_s = x_137.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cd06b2a2::C0 => {
r_205 = x_199;
}
__nm_Tstd_Option_cd06b2a2::C1(__f0) => {
let mut v_200: Tstrata_types_Result_af9d5fe1;
v_200 = __f0.clone();
r_205 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o15(v_200, x_199);
}
_ => {
__nm_trap();
}
}
}
x_206 = r_205;
{ let __nm_s = x_144.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cd06b2a2::C0 => {
r_212 = x_206;
}
__nm_Tstd_Option_cd06b2a2::C1(__f0) => {
let mut v_207: Tstrata_types_Result_af9d5fe1;
v_207 = __f0.clone();
r_212 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o16(v_207, x_206);
}
_ => {
__nm_trap();
}
}
}
x_213 = r_212;
{ let __nm_s = x_151.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cd06b2a2::C0 => {
r_219 = x_213;
}
__nm_Tstd_Option_cd06b2a2::C1(__f0) => {
let mut v_214: Tstrata_types_Result_af9d5fe1;
v_214 = __f0.clone();
r_219 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o17(v_214, x_213);
}
_ => {
__nm_trap();
}
}
}
x_220 = r_219;
{ let __nm_s = x_158.clone();
match &*__nm_s.v {
__nm_Tstd_Option_78d0d399::C0 => {
r_226 = x_220;
}
__nm_Tstd_Option_78d0d399::C1(__f0) => {
let mut v_221: Tstrata_types_Result_cb42b998;
v_221 = __f0.clone();
r_226 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o18(v_221, x_220);
}
_ => {
__nm_trap();
}
}
}
x_227 = r_226;
{ let __nm_s = x_164.clone();
match &*__nm_s.v {
__nm_Tstd_Option_32fdea85::C0 => {
r_233 = x_227;
}
__nm_Tstd_Option_32fdea85::C1(__f0) => {
let mut v_228: Tstrata_types_Result_f41683d1;
v_228 = __f0.clone();
r_233 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o19(v_228, x_227);
}
_ => {
__nm_trap();
}
}
}
x_234 = r_233;
{ let __nm_s = x_170.clone();
match &*__nm_s.v {
__nm_Tstd_Option_9b2c1158::C0 => {
r_240 = x_234;
}
__nm_Tstd_Option_9b2c1158::C1(__f0) => {
let mut v_235: Tstrata_types_Result_248e2173;
v_235 = __f0.clone();
r_240 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o20(v_235, x_234);
}
_ => {
__nm_trap();
}
}
}
x_241 = r_240;
{ let __nm_s = x_177.clone();
match &*__nm_s.v {
__nm_Tstd_Option_18833224::C0 => {
r_247 = x_241;
}
__nm_Tstd_Option_18833224::C1(__f0) => {
let mut v_242: Tstrata_types_Result_6fef6581;
v_242 = __f0.clone();
r_247 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o21(v_242, x_241);
}
_ => {
__nm_trap();
}
}
}
x_248 = r_247;
{ let __nm_s = x_184.clone();
match &*__nm_s.v {
__nm_Tstd_Option_78ae85ed::C0 => {
r_254 = x_248;
}
__nm_Tstd_Option_78ae85ed::C1(__f0) => {
let mut v_249: Tstrata_types_Result_a2423d7d;
v_249 = __f0.clone();
r_254 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o22(v_249, x_248);
}
_ => {
__nm_trap();
}
}
}
x_255 = r_254;
t_256 = __nm_c144fb41293019ffb();
t_257 = t_256;
t_259 = 0u64;
t_260 = (x_255.len() as u64);
'l_L_261: loop {
__nm_tick("strata.kernel.json.de.types.AggregateDef");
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
r_265 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o23(t_258, v_262, t_257);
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
r_318 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o6(x_124, x_130, x_137, x_144, x_151, x_158, x_164, x_170, x_177, x_184);
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_317: Tstd_Tuple2_c93ae201;
v_317 = __f0;
r_318 = Tstrata_types_Result_090e02c8 { v: Arc::new(__nm_Tstrata_types_Result_090e02c8::C1(v_317.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_319 = r_318;
return r_319;
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o6(mut x_124: Tstd_Option_b1cf306a, mut x_130: Tstd_Option_56bfc1f8, mut x_137: Tstd_Option_cd06b2a2, mut x_144: Tstd_Option_cd06b2a2, mut x_151: Tstd_Option_cd06b2a2, mut x_158: Tstd_Option_78d0d399, mut x_164: Tstd_Option_32fdea85, mut x_170: Tstd_Option_9b2c1158, mut x_177: Tstd_Option_18833224, mut x_184: Tstd_Option_78ae85ed) -> Tstrata_types_Result_090e02c8 {
let mut r_267: Tstrata_types_Result_b92b7ad2;
let mut r_316: Tstrata_types_Result_090e02c8;
let mut r_318: Tstrata_types_Result_090e02c8;
{ let __nm_s = x_124;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b1cf306a::C0 => {
r_267 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k1e7cacef();
}
__nm_Tstd_Option_b1cf306a::C1(__f0) => {
let mut v_266: Tstrata_types_Result_b92b7ad2;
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
__nm_Tstrata_types_Result_b92b7ad2::C0(__f0) => {
let mut v_268: Tstrata_types_AggregateId;
let mut r_270: Tstrata_types_Result_d3d5c62b;
let mut r_314: Tstrata_types_Result_090e02c8;
v_268 = __f0;
{ let __nm_s = x_130;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_56bfc1f8::C0 => {
r_270 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k409790ce();
}
__nm_Tstd_Option_56bfc1f8::C1(__f0) => {
let mut v_269: Tstrata_types_Result_d3d5c62b;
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
__nm_Tstrata_types_Result_d3d5c62b::C0(__f0) => {
let mut v_271: Tstrata_types_AggregateKind;
let mut r_273: Tstrata_types_Result_af9d5fe1;
let mut r_312: Tstrata_types_Result_090e02c8;
v_271 = __f0;
{ let __nm_s = x_137;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cd06b2a2::C0 => {
r_273 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k8593bdf0();
}
__nm_Tstd_Option_cd06b2a2::C1(__f0) => {
let mut v_272: Tstrata_types_Result_af9d5fe1;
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
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
let mut v_274: Tstd_Option_e67dac91;
let mut r_276: Tstrata_types_Result_af9d5fe1;
let mut r_310: Tstrata_types_Result_090e02c8;
v_274 = __f0;
{ let __nm_s = x_144;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cd06b2a2::C0 => {
r_276 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k8593bdf0();
}
__nm_Tstd_Option_cd06b2a2::C1(__f0) => {
let mut v_275: Tstrata_types_Result_af9d5fe1;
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
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
let mut v_277: Tstd_Option_e67dac91;
let mut r_279: Tstrata_types_Result_af9d5fe1;
let mut r_308: Tstrata_types_Result_090e02c8;
v_277 = __f0;
{ let __nm_s = x_151;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cd06b2a2::C0 => {
r_279 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k8593bdf0();
}
__nm_Tstd_Option_cd06b2a2::C1(__f0) => {
let mut v_278: Tstrata_types_Result_af9d5fe1;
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
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
let mut v_280: Tstd_Option_e67dac91;
let mut r_282: Tstrata_types_Result_cb42b998;
let mut r_306: Tstrata_types_Result_090e02c8;
v_280 = __f0;
{ let __nm_s = x_158;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_78d0d399::C0 => {
r_282 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k6910f983();
}
__nm_Tstd_Option_78d0d399::C1(__f0) => {
let mut v_281: Tstrata_types_Result_cb42b998;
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
__nm_Tstrata_types_Result_cb42b998::C0(__f0) => {
let mut v_283: Tstd_Option_e029f5cd;
let mut r_285: Tstrata_types_Result_f41683d1;
let mut r_304: Tstrata_types_Result_090e02c8;
v_283 = __f0;
{ let __nm_s = x_164;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_32fdea85::C0 => {
r_285 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kb72de8aa();
}
__nm_Tstd_Option_32fdea85::C1(__f0) => {
let mut v_284: Tstrata_types_Result_f41683d1;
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
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
let mut v_286: u8;
let mut r_288: Tstrata_types_Result_248e2173;
let mut r_302: Tstrata_types_Result_090e02c8;
v_286 = __f0;
{ let __nm_s = x_170;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9b2c1158::C0 => {
r_288 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k88ce5e02();
}
__nm_Tstd_Option_9b2c1158::C1(__f0) => {
let mut v_287: Tstrata_types_Result_248e2173;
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
__nm_Tstrata_types_Result_248e2173::C0(__f0) => {
let mut v_289: u32;
let mut r_291: Tstrata_types_Result_6fef6581;
let mut r_300: Tstrata_types_Result_090e02c8;
v_289 = __f0;
{ let __nm_s = x_177;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_18833224::C0 => {
r_291 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k2fb22998();
}
__nm_Tstd_Option_18833224::C1(__f0) => {
let mut v_290: Tstrata_types_Result_6fef6581;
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
__nm_Tstrata_types_Result_6fef6581::C0(__f0) => {
let mut v_292: Tstd_Option_d2b846bf;
let mut r_294: Tstrata_types_Result_a2423d7d;
let mut r_298: Tstrata_types_Result_090e02c8;
v_292 = __f0;
{ let __nm_s = x_184;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_78ae85ed::C0 => {
r_294 = k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kb9009bdd();
}
__nm_Tstd_Option_78ae85ed::C1(__f0) => {
let mut v_293: Tstrata_types_Result_a2423d7d;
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
__nm_Tstrata_types_Result_a2423d7d::C0(__f0) => {
let mut v_295: Tstd_Option_2ff8609c;
let mut t_296: Tstrata_types_AggregateDef;
v_295 = __f0;
t_296 = Tstrata_types_AggregateDef { f_0: v_268, f_1: v_271, f_2: v_274, f_3: v_277, f_4: v_280, f_5: v_283, f_6: v_286, f_7: v_289, f_8: v_292, f_9: v_295 };
r_298 = Tstrata_types_Result_090e02c8 { v: Arc::new(__nm_Tstrata_types_Result_090e02c8::C0(t_296)) };
}
__nm_Tstrata_types_Result_a2423d7d::C1(__f0) => {
let mut v_297: Arc<String>;
v_297 = __f0;
r_298 = Tstrata_types_Result_090e02c8 { v: Arc::new(__nm_Tstrata_types_Result_090e02c8::C1(v_297)) };
}
_ => {
__nm_trap();
}
}
}
r_300 = r_298;
}
__nm_Tstrata_types_Result_6fef6581::C1(__f0) => {
let mut v_299: Arc<String>;
v_299 = __f0;
r_300 = Tstrata_types_Result_090e02c8 { v: Arc::new(__nm_Tstrata_types_Result_090e02c8::C1(v_299)) };
}
_ => {
__nm_trap();
}
}
}
r_302 = r_300;
}
__nm_Tstrata_types_Result_248e2173::C1(__f0) => {
let mut v_301: Arc<String>;
v_301 = __f0;
r_302 = Tstrata_types_Result_090e02c8 { v: Arc::new(__nm_Tstrata_types_Result_090e02c8::C1(v_301)) };
}
_ => {
__nm_trap();
}
}
}
r_304 = r_302;
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
let mut v_303: Arc<String>;
v_303 = __f0;
r_304 = Tstrata_types_Result_090e02c8 { v: Arc::new(__nm_Tstrata_types_Result_090e02c8::C1(v_303)) };
}
_ => {
__nm_trap();
}
}
}
r_306 = r_304;
}
__nm_Tstrata_types_Result_cb42b998::C1(__f0) => {
let mut v_305: Arc<String>;
v_305 = __f0;
r_306 = Tstrata_types_Result_090e02c8 { v: Arc::new(__nm_Tstrata_types_Result_090e02c8::C1(v_305)) };
}
_ => {
__nm_trap();
}
}
}
r_308 = r_306;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_307: Arc<String>;
v_307 = __f0;
r_308 = Tstrata_types_Result_090e02c8 { v: Arc::new(__nm_Tstrata_types_Result_090e02c8::C1(v_307)) };
}
_ => {
__nm_trap();
}
}
}
r_310 = r_308;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_309: Arc<String>;
v_309 = __f0;
r_310 = Tstrata_types_Result_090e02c8 { v: Arc::new(__nm_Tstrata_types_Result_090e02c8::C1(v_309)) };
}
_ => {
__nm_trap();
}
}
}
r_312 = r_310;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_311: Arc<String>;
v_311 = __f0;
r_312 = Tstrata_types_Result_090e02c8 { v: Arc::new(__nm_Tstrata_types_Result_090e02c8::C1(v_311)) };
}
_ => {
__nm_trap();
}
}
}
r_314 = r_312;
}
__nm_Tstrata_types_Result_d3d5c62b::C1(__f0) => {
let mut v_313: Arc<String>;
v_313 = __f0;
r_314 = Tstrata_types_Result_090e02c8 { v: Arc::new(__nm_Tstrata_types_Result_090e02c8::C1(v_313)) };
}
_ => {
__nm_trap();
}
}
}
r_316 = r_314;
}
__nm_Tstrata_types_Result_b92b7ad2::C1(__f0) => {
let mut v_315: Arc<String>;
v_315 = __f0;
r_316 = Tstrata_types_Result_090e02c8 { v: Arc::new(__nm_Tstrata_types_Result_090e02c8::C1(v_315)) };
}
_ => {
__nm_trap();
}
}
}
r_318 = r_316;
return r_318;
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o7(mut v_133: Tstrata_types_Json) -> Tstd_Option_cd06b2a2 {
let mut t_134: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_135: Tstrata_types_Result_af9d5fe1;
let mut r_136: Tstd_Option_cd06b2a2;
t_134 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_135 = k_strata_kernel_json_de_option_4b37a427_u(t_134, v_133);
r_136 = Tstd_Option_cd06b2a2 { v: Arc::new(__nm_Tstd_Option_cd06b2a2::C1(t_135)) };
return r_136;
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o8(mut v_140: Tstrata_types_Json) -> Tstd_Option_cd06b2a2 {
let mut t_141: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_142: Tstrata_types_Result_af9d5fe1;
let mut r_143: Tstd_Option_cd06b2a2;
t_141 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_142 = k_strata_kernel_json_de_option_4b37a427_u(t_141, v_140);
r_143 = Tstd_Option_cd06b2a2 { v: Arc::new(__nm_Tstd_Option_cd06b2a2::C1(t_142)) };
return r_143;
}

pub fn k_strata_kernel_json_de_types_AggregateDef_bcf3175e_o9(mut v_147: Tstrata_types_Json) -> Tstd_Option_cd06b2a2 {
let mut t_148: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_149: Tstrata_types_Result_af9d5fe1;
let mut r_150: Tstd_Option_cd06b2a2;
t_148 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_149 = k_strata_kernel_json_de_option_4b37a427_u(t_148, v_147);
r_150 = Tstd_Option_cd06b2a2 { v: Arc::new(__nm_Tstd_Option_cd06b2a2::C1(t_149)) };
return r_150;
}

pub fn k_strata_kernel_json_de_types_AggregateKin_1ce56349(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_d3d5c62b {
let mut r_78: Tstrata_types_Result_d3d5c62b;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_2: Arc<String>;
let mut x_3: Arc<String>;
let mut t_4: u8;
let mut r_17: Tstrata_types_Result_d3d5c62b;
v_2 = __f0.clone();
x_3 = v_2;
t_4 = __nm_seq(&*{x_3.as_str()}, &*{"count"});
if (t_4) != 0 {
r_17 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_k6da8b5a0();
} else {
let mut t_5: u8;
let mut r_16: Tstrata_types_Result_d3d5c62b;
t_5 = __nm_seq(&*{x_3.as_str()}, &*{"sum"});
if (t_5) != 0 {
r_16 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_k2aad82a1();
} else {
let mut t_6: u8;
let mut r_15: Tstrata_types_Result_d3d5c62b;
t_6 = __nm_seq(&*{x_3.as_str()}, &*{"average"});
if (t_6) != 0 {
r_15 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_k47cf3c90();
} else {
let mut t_7: u8;
let mut r_14: Tstrata_types_Result_d3d5c62b;
t_7 = __nm_seq(&*{x_3.as_str()}, &*{"minimum"});
if (t_7) != 0 {
r_14 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_k39fe85f7();
} else {
let mut t_8: u8;
let mut r_13: Tstrata_types_Result_d3d5c62b;
t_8 = __nm_seq(&*{x_3.as_str()}, &*{"maximum"});
if (t_8) != 0 {
r_13 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_k14466bab();
} else {
let mut t_9: u8;
let mut r_12: Tstrata_types_Result_d3d5c62b;
t_9 = __nm_seq(&*{x_3.as_str()}, &*{"top"});
if (t_9) != 0 {
r_12 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_k1b210aee();
} else {
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
t_10 = __nm_cat(__nm_t8145eac8b439b158(), &*{x_3});
t_11 = __nm_cat(t_10, &*{"`, expected one of `count`, `sum`, `average`, `minimum`, `maximum`, `top`"});
r_12 = Tstrata_types_Result_d3d5c62b { v: Arc::new(__nm_Tstrata_types_Result_d3d5c62b::C1(t_11)) };
}
r_13 = r_12;
}
r_14 = r_13;
}
r_15 = r_14;
}
r_16 = r_15;
}
r_17 = r_16;
}
r_78 = r_17;
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_19: Tstd_Map_3e2222ea;
let mut t_20: Big;
let mut t_21: Big;
let mut t_22: u8;
let mut r_77: Tstrata_types_Result_d3d5c62b;
v_19 = __f0.clone();
t_20 = k_std_map_size_a9803e75(v_19.clone());
t_21 = Big::S(1i64);
t_22 = __nm_beq(t_20, t_21);
if (t_22) != 0 {
let mut t_23: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_24: Big;
let mut t_25: Big;
let mut t_26: Tstd_Tuple2_10f8778a;
let mut t_27: u8;
let mut r_76: Tstrata_types_Result_d3d5c62b;
t_23 = k_std_map_entries_cdcfb600(v_19);
t_24 = Big::S(0i64);
t_25 = __nm_bofu((((t_23.len() as u64)) as u128));
if (((__nm_blt(t_24.clone(), Big::S(0i64))) | (__nm_ble(t_25, t_24.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.AggregateKind", &*{"array: out of bounds"});
} else {
}
t_26 = {t_23}[__nm_ix(((__nm_btos(t_24)) as u64))].clone();
t_27 = __nm_seq(&*{t_26.f_0.as_str()}, &*{"count"});
if (t_27) != 0 {
let mut r_33: Tstrata_types_Result_d3d5c62b;
{ let __nm_s = t_26.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_33 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_k6da8b5a0();
}
_ => {
r_33 = k_strata_kernel_json_de_invalid_dcd8944e_u(t_26.f_1, __nm_tdf174922d38a9e92());
}
}
}
r_76 = r_33;
} else {
let mut t_34: u8;
let mut r_75: Tstrata_types_Result_d3d5c62b;
t_34 = __nm_seq(&*{t_26.f_0.as_str()}, &*{"sum"});
if (t_34) != 0 {
let mut r_40: Tstrata_types_Result_d3d5c62b;
{ let __nm_s = t_26.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_40 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_k2aad82a1();
}
_ => {
r_40 = k_strata_kernel_json_de_invalid_dcd8944e_u(t_26.f_1, __nm_tdf174922d38a9e92());
}
}
}
r_75 = r_40;
} else {
let mut t_41: u8;
let mut r_74: Tstrata_types_Result_d3d5c62b;
t_41 = __nm_seq(&*{t_26.f_0.as_str()}, &*{"average"});
if (t_41) != 0 {
let mut r_47: Tstrata_types_Result_d3d5c62b;
{ let __nm_s = t_26.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_47 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_k47cf3c90();
}
_ => {
r_47 = k_strata_kernel_json_de_invalid_dcd8944e_u(t_26.f_1, __nm_tdf174922d38a9e92());
}
}
}
r_74 = r_47;
} else {
let mut t_48: u8;
let mut r_73: Tstrata_types_Result_d3d5c62b;
t_48 = __nm_seq(&*{t_26.f_0.as_str()}, &*{"minimum"});
if (t_48) != 0 {
let mut r_54: Tstrata_types_Result_d3d5c62b;
{ let __nm_s = t_26.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_54 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_k39fe85f7();
}
_ => {
r_54 = k_strata_kernel_json_de_invalid_dcd8944e_u(t_26.f_1, __nm_tdf174922d38a9e92());
}
}
}
r_73 = r_54;
} else {
let mut t_55: u8;
let mut r_72: Tstrata_types_Result_d3d5c62b;
t_55 = __nm_seq(&*{t_26.f_0.as_str()}, &*{"maximum"});
if (t_55) != 0 {
let mut r_61: Tstrata_types_Result_d3d5c62b;
{ let __nm_s = t_26.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_61 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_k14466bab();
}
_ => {
r_61 = k_strata_kernel_json_de_invalid_dcd8944e_u(t_26.f_1, __nm_tdf174922d38a9e92());
}
}
}
r_72 = r_61;
} else {
let mut t_62: u8;
let mut r_71: Tstrata_types_Result_d3d5c62b;
t_62 = __nm_seq(&*{t_26.f_0.as_str()}, &*{"top"});
if (t_62) != 0 {
let mut r_68: Tstrata_types_Result_d3d5c62b;
{ let __nm_s = t_26.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_68 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_k1b210aee();
}
_ => {
r_68 = k_strata_kernel_json_de_invalid_dcd8944e_u(t_26.f_1, __nm_tdf174922d38a9e92());
}
}
}
r_71 = r_68;
} else {
let mut t_69: Arc<String>;
let mut t_70: Arc<String>;
t_69 = __nm_cat(__nm_t8145eac8b439b158(), &*{t_26.f_0});
t_70 = __nm_cat(t_69, &*{"`, expected one of `count`, `sum`, `average`, `minimum`, `maximum`, `top`"});
r_71 = Tstrata_types_Result_d3d5c62b { v: Arc::new(__nm_Tstrata_types_Result_d3d5c62b::C1(t_70)) };
}
r_72 = r_71;
}
r_73 = r_72;
}
r_74 = r_73;
}
r_75 = r_74;
}
r_76 = r_75;
}
r_77 = r_76;
} else {
r_77 = k_strata_kernel_json_de_types_AggregateKin_1ce56349_k5627824e();
}
r_78 = r_77;
}
_ => {
r_78 = k_strata_kernel_json_de_invalid_dcd8944e_u(a0, __nm_t433218495f2dcbde());
}
}
}
return r_78;
}

fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_k14466bab__nm_init() -> Tstrata_types_Result_d3d5c62b {
let mut t_0: Tstrata_types_AggregateKind;
t_0 = __nm_c1b809acdb377caad();
return Tstrata_types_Result_d3d5c62b { v: Arc::new(__nm_Tstrata_types_Result_d3d5c62b::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_k14466bab() -> Tstrata_types_Result_d3d5c62b { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_AggregateKin_1ce56349_k14466bab, k_strata_kernel_json_de_types_AggregateKin_1ce56349_k14466bab__nm_init)) }

fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_k1b210aee__nm_init() -> Tstrata_types_Result_d3d5c62b {
let mut t_0: Tstrata_types_AggregateKind;
t_0 = __nm_c48fc97941fbd1c29();
return Tstrata_types_Result_d3d5c62b { v: Arc::new(__nm_Tstrata_types_Result_d3d5c62b::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_k1b210aee() -> Tstrata_types_Result_d3d5c62b { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_AggregateKin_1ce56349_k1b210aee, k_strata_kernel_json_de_types_AggregateKin_1ce56349_k1b210aee__nm_init)) }

fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_k2aad82a1__nm_init() -> Tstrata_types_Result_d3d5c62b {
let mut t_0: Tstrata_types_AggregateKind;
t_0 = __nm_c68a0f66f1af65e40();
return Tstrata_types_Result_d3d5c62b { v: Arc::new(__nm_Tstrata_types_Result_d3d5c62b::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_k2aad82a1() -> Tstrata_types_Result_d3d5c62b { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_AggregateKin_1ce56349_k2aad82a1, k_strata_kernel_json_de_types_AggregateKin_1ce56349_k2aad82a1__nm_init)) }

fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_k39fe85f7__nm_init() -> Tstrata_types_Result_d3d5c62b {
let mut t_0: Tstrata_types_AggregateKind;
t_0 = __nm_c34e51c2a2ce15b84();
return Tstrata_types_Result_d3d5c62b { v: Arc::new(__nm_Tstrata_types_Result_d3d5c62b::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_k39fe85f7() -> Tstrata_types_Result_d3d5c62b { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_AggregateKin_1ce56349_k39fe85f7, k_strata_kernel_json_de_types_AggregateKin_1ce56349_k39fe85f7__nm_init)) }

fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_k47cf3c90__nm_init() -> Tstrata_types_Result_d3d5c62b {
let mut t_0: Tstrata_types_AggregateKind;
t_0 = __nm_c5acfd7b5b8a6bf0e();
return Tstrata_types_Result_d3d5c62b { v: Arc::new(__nm_Tstrata_types_Result_d3d5c62b::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_k47cf3c90() -> Tstrata_types_Result_d3d5c62b { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_AggregateKin_1ce56349_k47cf3c90, k_strata_kernel_json_de_types_AggregateKin_1ce56349_k47cf3c90__nm_init)) }

fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_k5627824e__nm_init() -> Tstrata_types_Result_d3d5c62b {
return Tstrata_types_Result_d3d5c62b { v: Arc::new(__nm_Tstrata_types_Result_d3d5c62b::C1(__nm_tb0520e1a5a85dd8e())) };
}

pub fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_k5627824e() -> Tstrata_types_Result_d3d5c62b { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_AggregateKin_1ce56349_k5627824e, k_strata_kernel_json_de_types_AggregateKin_1ce56349_k5627824e__nm_init)) }

fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_k6da8b5a0__nm_init() -> Tstrata_types_Result_d3d5c62b {
let mut t_0: Tstrata_types_AggregateKind;
t_0 = __nm_ca6ced5531917543d();
return Tstrata_types_Result_d3d5c62b { v: Arc::new(__nm_Tstrata_types_Result_d3d5c62b::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_AggregateKin_1ce56349_k6da8b5a0() -> Tstrata_types_Result_d3d5c62b { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_AggregateKin_1ce56349_k6da8b5a0, k_strata_kernel_json_de_types_AggregateKin_1ce56349_k6da8b5a0__nm_init)) }

pub fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_aa535bda {
let mut r_111: Tstrata_types_Result_aa535bda;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_3: Arc<Vec<Tstrata_types_Json>>;
v_3 = __f0.clone();
r_111 = k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_o0(v_3);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_42: Tstd_Map_3e2222ea;
v_42 = __f0.clone();
r_111 = k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_o1(v_42);
}
_ => {
r_111 = k_strata_kernel_json_de_invalid_a494eb36_u(a0, __nm_t15fa2a28dd9ec0ef());
}
}
}
return r_111;
}

fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k2275b030__nm_init() -> Tstrata_types_Result_51e0da99 {
return Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(__nm_t23be2c3acf8a9348())) };
}

pub fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k2275b030() -> Tstrata_types_Result_51e0da99 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k2275b030, k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k2275b030__nm_init)) }

fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k2d1c1889__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k2d1c1889() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k2d1c1889, k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k2d1c1889__nm_init)) }

fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k6dccbdb6__nm_init() -> Tstrata_types_Result_0b3adb3f {
return Tstrata_types_Result_0b3adb3f { v: Arc::new(__nm_Tstrata_types_Result_0b3adb3f::C1(__nm_td82a524216cefb20())) };
}

pub fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k6dccbdb6() -> Tstrata_types_Result_0b3adb3f { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k6dccbdb6, k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k6dccbdb6__nm_init)) }

fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k91cc0b9f__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(__nm_t7aae0c8594a563b5())) };
}

pub fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k91cc0b9f() -> Tstrata_types_Result_bf59562b { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k91cc0b9f, k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k91cc0b9f__nm_init)) }

fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_ka5424b7b__nm_init() -> Tstrata_types_Result_0b3adb3f {
return Tstrata_types_Result_0b3adb3f { v: Arc::new(__nm_Tstrata_types_Result_0b3adb3f::C1(__nm_tc7767cca0977c447())) };
}

pub fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_ka5424b7b() -> Tstrata_types_Result_0b3adb3f { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_ka5424b7b, k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_ka5424b7b__nm_init)) }

fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kc23ca501__nm_init() -> Tstrata_types_Result_51e0da99 {
return Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(__nm_te38a639468ae3981())) };
}

pub fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kc23ca501() -> Tstrata_types_Result_51e0da99 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kc23ca501, k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kc23ca501__nm_init)) }

fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kef59077f__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(__nm_t1b4348f92b7eb981())) };
}

pub fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kef59077f() -> Tstrata_types_Result_bf59562b { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kef59077f, k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kef59077f__nm_init)) }

pub fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_o0(mut v_3: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_aa535bda {
let mut x_4: Big;
let mut t_5: Big;
let mut t_6: u8;
let mut r_10: Tstrata_types_Result_0b3adb3f;
let mut x_11: Tstrata_types_Result_0b3adb3f;
let mut r_41: Tstrata_types_Result_aa535bda;
let mut r_111: Tstrata_types_Result_aa535bda;
x_4 = __nm_bofu((((v_3.len() as u64)) as u128));
t_5 = Big::S(0i64);
t_6 = __nm_blt(t_5, x_4.clone());
if (t_6) != 0 {
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: Tstrata_types_Json;
t_7 = Big::S(0i64);
t_8 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_7.clone(), Big::S(0i64))) | (__nm_ble(t_8, t_7.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ConstraintDef", &*{"array: out of bounds"});
} else {
}
t_9 = v_3[__nm_ix(((__nm_btos(t_7)) as u64))].clone();
r_10 = k_strata_kernel_json_de_types_ConstraintId_3c4020f7(t_9);
} else {
r_10 = k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k6dccbdb6();
}
x_11 = r_10;
{ let __nm_s = x_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0b3adb3f::C0(__f0) => {
let mut v_12: Tstrata_types_ConstraintId;
let mut t_13: Big;
let mut t_14: u8;
let mut r_18: Tstrata_types_Result_51e0da99;
let mut x_19: Tstrata_types_Result_51e0da99;
let mut r_39: Tstrata_types_Result_aa535bda;
v_12 = __f0;
t_13 = Big::S(1i64);
t_14 = __nm_blt(t_13, x_4.clone());
if (t_14) != 0 {
let mut t_15: Big;
let mut t_16: Big;
let mut t_17: Tstrata_types_Json;
t_15 = Big::S(1i64);
t_16 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_15.clone(), Big::S(0i64))) | (__nm_ble(t_16, t_15.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ConstraintDef", &*{"array: out of bounds"});
} else {
}
t_17 = v_3[__nm_ix(((__nm_btos(t_15)) as u64))].clone();
r_18 = k_strata_kernel_json_de_types_Expr_5fe5a722(t_17);
} else {
r_18 = k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kc23ca501();
}
x_19 = r_18;
{ let __nm_s = x_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_20: Tstrata_types_Expr;
let mut t_21: Big;
let mut t_22: u8;
let mut r_26: Tstrata_types_Result_bf59562b;
let mut x_27: Tstrata_types_Result_bf59562b;
let mut r_37: Tstrata_types_Result_aa535bda;
v_20 = __f0;
t_21 = Big::S(2i64);
t_22 = __nm_blt(t_21, x_4.clone());
if (t_22) != 0 {
let mut t_23: Big;
let mut t_24: Big;
let mut t_25: Tstrata_types_Json;
t_23 = Big::S(2i64);
t_24 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_23.clone(), Big::S(0i64))) | (__nm_ble(t_24, t_23.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ConstraintDef", &*{"array: out of bounds"});
} else {
}
t_25 = {v_3}[__nm_ix(((__nm_btos(t_23)) as u64))].clone();
r_26 = k_strata_kernel_json_de_str_172dcb3a(t_25);
} else {
r_26 = k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k91cc0b9f();
}
x_27 = r_26;
{ let __nm_s = x_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_28: Arc<String>;
let mut t_29: Big;
let mut t_30: u8;
let mut r_35: Tstrata_types_Result_aa535bda;
v_28 = __f0;
t_29 = Big::S(3i64);
t_30 = __nm_blt(t_29, x_4.clone());
if (t_30) != 0 {
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
t_31 = __nm_bdec(x_4);
t_32 = __nm_cat(__nm_t48d9220caae0810f(), &*{t_31});
t_33 = __nm_cat(t_32, &*{", expected fewer elements in array"});
r_35 = Tstrata_types_Result_aa535bda { v: Arc::new(__nm_Tstrata_types_Result_aa535bda::C1(t_33)) };
} else {
let mut t_34: Tstrata_types_ConstraintDef;
t_34 = Tstrata_types_ConstraintDef { f_0: v_12, f_1: v_20, f_2: v_28 };
r_35 = Tstrata_types_Result_aa535bda { v: Arc::new(__nm_Tstrata_types_Result_aa535bda::C0(t_34)) };
}
r_37 = r_35;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_36: Arc<String>;
v_36 = __f0;
r_37 = Tstrata_types_Result_aa535bda { v: Arc::new(__nm_Tstrata_types_Result_aa535bda::C1(v_36)) };
}
_ => {
__nm_trap();
}
}
}
r_39 = r_37;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_38: Arc<String>;
v_38 = __f0;
r_39 = Tstrata_types_Result_aa535bda { v: Arc::new(__nm_Tstrata_types_Result_aa535bda::C1(v_38)) };
}
_ => {
__nm_trap();
}
}
}
r_41 = r_39;
}
__nm_Tstrata_types_Result_0b3adb3f::C1(__f0) => {
let mut v_40: Arc<String>;
v_40 = __f0;
r_41 = Tstrata_types_Result_aa535bda { v: Arc::new(__nm_Tstrata_types_Result_aa535bda::C1(v_40)) };
}
_ => {
__nm_trap();
}
}
}
r_111 = r_41;
return r_111;
}

pub fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_o1(mut v_42: Tstd_Map_3e2222ea) -> Tstrata_types_Result_aa535bda {
let mut t_43: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_44: Tstd_Option_3ee93bd4;
let mut r_47: Tstd_Option_972df788;
let mut x_48: Tstd_Option_972df788;
let mut t_49: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_50: Tstd_Option_3ee93bd4;
let mut r_53: Tstd_Option_3f3ebfd3;
let mut x_54: Tstd_Option_3f3ebfd3;
let mut t_55: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_56: Tstd_Option_3ee93bd4;
let mut r_59: Tstd_Option_f2e77094;
let mut x_60: Tstd_Option_f2e77094;
let mut x_61: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_67: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_68: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_74: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_75: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_81: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_82: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_83: Tstd_Option_28373926;
let mut t_84: Tstd_Option_28373926;
let mut t_86: u64;
let mut t_87: u64;
let mut r_110: Tstrata_types_Result_aa535bda;
let mut r_111: Tstrata_types_Result_aa535bda;
t_43 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_44 = k_std_map_get_a108ffd7_u(t_43, v_42.clone(), __nm_tfde4253a55b7c4de());
{ let __nm_s = t_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_47 = __nm_c047909ac39820e66();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_45: Tstrata_types_Json;
let mut t_46: Tstrata_types_Result_0b3adb3f;
v_45 = __f0;
t_46 = k_strata_kernel_json_de_types_ConstraintId_3c4020f7(v_45);
r_47 = Tstd_Option_972df788 { v: Arc::new(__nm_Tstd_Option_972df788::C1(t_46)) };
}
_ => {
__nm_trap();
}
}
}
x_48 = r_47;
t_49 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_50 = k_std_map_get_a108ffd7_u(t_49, v_42.clone(), __nm_tfb4ab9dc95bbb5e5());
{ let __nm_s = t_50;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_53 = __nm_caed0da2a3331d3ab();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_51: Tstrata_types_Json;
let mut t_52: Tstrata_types_Result_51e0da99;
v_51 = __f0;
t_52 = k_strata_kernel_json_de_types_Expr_5fe5a722(v_51);
r_53 = Tstd_Option_3f3ebfd3 { v: Arc::new(__nm_Tstd_Option_3f3ebfd3::C1(t_52)) };
}
_ => {
__nm_trap();
}
}
}
x_54 = r_53;
t_55 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_56 = k_std_map_get_a108ffd7_u(t_55, v_42, __nm_tb1535ee18e138d45());
{ let __nm_s = t_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_59 = __nm_c148df0f59dc6190c();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_57: Tstrata_types_Json;
let mut t_58: Tstrata_types_Result_bf59562b;
v_57 = __f0;
t_58 = k_strata_kernel_json_de_str_172dcb3a(v_57);
r_59 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_58)) };
}
_ => {
__nm_trap();
}
}
}
x_60 = r_59;
x_61 = k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k2d1c1889();
{ let __nm_s = x_48.clone();
match &*__nm_s.v {
__nm_Tstd_Option_972df788::C0 => {
r_67 = x_61;
}
__nm_Tstd_Option_972df788::C1(__f0) => {
let mut v_62: Tstrata_types_Result_0b3adb3f;
let mut r_66: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_62 = __f0.clone();
{ let __nm_s = v_62;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0b3adb3f::C0(__f0) => {
r_66 = x_61;
}
__nm_Tstrata_types_Result_0b3adb3f::C1(__f0) => {
let mut v_64: Arc<String>;
let mut t_65: Tstd_Tuple2_c93ae201;
v_64 = __f0;
t_65 = Tstd_Tuple2_c93ae201 { f_0: __nm_tfde4253a55b7c4de(), f_1: v_64 };
r_66 = { let mut __t = x_61; let __v = t_65; __nm_push("strata.kernel.json.de.types.ConstraintDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_67 = r_66;
}
_ => {
__nm_trap();
}
}
}
x_68 = r_67;
{ let __nm_s = x_54.clone();
match &*__nm_s.v {
__nm_Tstd_Option_3f3ebfd3::C0 => {
r_74 = x_68;
}
__nm_Tstd_Option_3f3ebfd3::C1(__f0) => {
let mut v_69: Tstrata_types_Result_51e0da99;
let mut r_73: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_69 = __f0.clone();
{ let __nm_s = v_69;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
r_73 = x_68;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_71: Arc<String>;
let mut t_72: Tstd_Tuple2_c93ae201;
v_71 = __f0;
t_72 = Tstd_Tuple2_c93ae201 { f_0: __nm_tfb4ab9dc95bbb5e5(), f_1: v_71 };
r_73 = { let mut __t = x_68; let __v = t_72; __nm_push("strata.kernel.json.de.types.ConstraintDef", &mut __t, __v); __t };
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
{ let __nm_s = x_60.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_81 = x_75;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_76: Tstrata_types_Result_bf59562b;
let mut r_80: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_76 = __f0.clone();
{ let __nm_s = v_76;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_80 = x_75;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_78: Arc<String>;
let mut t_79: Tstd_Tuple2_c93ae201;
v_78 = __f0;
t_79 = Tstd_Tuple2_c93ae201 { f_0: __nm_tb1535ee18e138d45(), f_1: v_78 };
r_80 = { let mut __t = x_75; let __v = t_79; __nm_push("strata.kernel.json.de.types.ConstraintDef", &mut __t, __v); __t };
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
t_83 = __nm_c144fb41293019ffb();
t_84 = t_83;
t_86 = 0u64;
t_87 = (x_82.len() as u64);
'l_L_88: loop {
__nm_tick("strata.kernel.json.de.types.ConstraintDef");
let mut t_85: Tstd_Tuple2_c93ae201;
let mut r_92: Tstd_Option_28373926;
if ((((t_86) >= (t_87)) as u8)) != 0 {
break 'l_L_88;
} else {
}
t_85 = x_82[__nm_ix(t_86)].clone();
{ let __nm_s = t_84.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_92 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_85)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_89: Tstd_Tuple2_c93ae201;
let mut t_90: u8;
let mut r_91: Tstd_Option_28373926;
v_89 = __f0.clone();
t_90 = __nm_slt(&*{t_85.f_0.as_str()}, &*{v_89.f_0});
if (t_90) != 0 {
r_91 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_85)) };
} else {
r_91 = t_84;
}
r_92 = r_91;
}
_ => {
__nm_trap();
}
}
}
t_84 = r_92;
t_86 = (t_86).wrapping_add(1u64);
}
{ let __nm_s = t_84;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_94: Tstrata_types_Result_0b3adb3f;
let mut r_108: Tstrata_types_Result_aa535bda;
{ let __nm_s = x_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_972df788::C0 => {
r_94 = k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_ka5424b7b();
}
__nm_Tstd_Option_972df788::C1(__f0) => {
let mut v_93: Tstrata_types_Result_0b3adb3f;
v_93 = __f0;
r_94 = v_93;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_94;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0b3adb3f::C0(__f0) => {
let mut v_95: Tstrata_types_ConstraintId;
let mut r_97: Tstrata_types_Result_51e0da99;
let mut r_106: Tstrata_types_Result_aa535bda;
v_95 = __f0;
{ let __nm_s = x_54;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3f3ebfd3::C0 => {
r_97 = k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k2275b030();
}
__nm_Tstd_Option_3f3ebfd3::C1(__f0) => {
let mut v_96: Tstrata_types_Result_51e0da99;
v_96 = __f0;
r_97 = v_96;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_97;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_98: Tstrata_types_Expr;
let mut r_100: Tstrata_types_Result_bf59562b;
let mut r_104: Tstrata_types_Result_aa535bda;
v_98 = __f0;
{ let __nm_s = x_60;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_100 = k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kef59077f();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_99: Tstrata_types_Result_bf59562b;
v_99 = __f0;
r_100 = v_99;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_100;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_101: Arc<String>;
let mut t_102: Tstrata_types_ConstraintDef;
v_101 = __f0;
t_102 = Tstrata_types_ConstraintDef { f_0: v_95, f_1: v_98, f_2: v_101 };
r_104 = Tstrata_types_Result_aa535bda { v: Arc::new(__nm_Tstrata_types_Result_aa535bda::C0(t_102)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_103: Arc<String>;
v_103 = __f0;
r_104 = Tstrata_types_Result_aa535bda { v: Arc::new(__nm_Tstrata_types_Result_aa535bda::C1(v_103)) };
}
_ => {
__nm_trap();
}
}
}
r_106 = r_104;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_105: Arc<String>;
v_105 = __f0;
r_106 = Tstrata_types_Result_aa535bda { v: Arc::new(__nm_Tstrata_types_Result_aa535bda::C1(v_105)) };
}
_ => {
__nm_trap();
}
}
}
r_108 = r_106;
}
__nm_Tstrata_types_Result_0b3adb3f::C1(__f0) => {
let mut v_107: Arc<String>;
v_107 = __f0;
r_108 = Tstrata_types_Result_aa535bda { v: Arc::new(__nm_Tstrata_types_Result_aa535bda::C1(v_107)) };
}
_ => {
__nm_trap();
}
}
}
r_110 = r_108;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_109: Tstd_Tuple2_c93ae201;
v_109 = __f0;
r_110 = Tstrata_types_Result_aa535bda { v: Arc::new(__nm_Tstrata_types_Result_aa535bda::C1(v_109.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_111 = r_110;
return r_111;
}

pub fn k_strata_kernel_json_de_types_ConstraintId_3c4020f7(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_0b3adb3f {
let mut t_0: Tstrata_types_Result_bf59562b;
let mut r_11: Tstrata_types_Result_0b3adb3f;
t_0 = k_strata_kernel_json_de_str_172dcb3a(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_1: Arc<String>;
let mut t_2: Tstrata_types_Result_5163a08d;
let mut r_9: Tstrata_types_Result_0b3adb3f;
v_1 = __f0;
t_2 = k_strata_kernel_model_ConstraintId_new_f3b1e0fa(v_1);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5163a08d::C0(__f0) => {
let mut v_3: Tstrata_types_ConstraintId;
v_3 = __f0;
r_9 = Tstrata_types_Result_0b3adb3f { v: Arc::new(__nm_Tstrata_types_Result_0b3adb3f::C0(v_3)) };
}
__nm_Tstrata_types_Result_5163a08d::C1(__f0) => {
let mut v_4: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
v_4 = __f0;
t_5 = __nm_cat(__nm_tecb33fca1e10cfc7(), &*{v_4.f_0});
t_6 = __nm_cat(t_5, &*{" breaks its "});
t_7 = __nm_cat(t_6, &*{v_4.f_1});
t_8 = __nm_cat(t_7, &*{" constraint"});
r_9 = Tstrata_types_Result_0b3adb3f { v: Arc::new(__nm_Tstrata_types_Result_0b3adb3f::C1(t_8)) };
}
_ => {
__nm_trap();
}
}
}
r_11 = r_9;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_10: Arc<String>;
v_10 = __f0;
r_11 = Tstrata_types_Result_0b3adb3f { v: Arc::new(__nm_Tstrata_types_Result_0b3adb3f::C1(v_10)) };
}
_ => {
__nm_trap();
}
}
}
return r_11;
}

pub fn k_strata_kernel_json_de_types_DataSubject_cdd0d3c1(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_1a5dca73 {
let mut r_70: Tstrata_types_Result_1a5dca73;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_2: Arc<String>;
let mut x_3: Arc<String>;
let mut t_4: u8;
let mut r_9: Tstrata_types_Result_1a5dca73;
v_2 = __f0.clone();
x_3 = v_2;
t_4 = __nm_seq(&*{x_3.as_str()}, &*{"Creator"});
if (t_4) != 0 {
r_9 = k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k6f5ff759();
} else {
let mut t_5: u8;
let mut r_8: Tstrata_types_Result_1a5dca73;
t_5 = __nm_seq(&*{x_3.as_str()}, &*{"Field"});
if (t_5) != 0 {
r_8 = k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k53c6ba25();
} else {
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
t_6 = __nm_cat(__nm_t8145eac8b439b158(), &*{x_3});
t_7 = __nm_cat(t_6, &*{"`, expected `Creator` or `Field`"});
r_8 = Tstrata_types_Result_1a5dca73 { v: Arc::new(__nm_Tstrata_types_Result_1a5dca73::C1(t_7)) };
}
r_9 = r_8;
}
r_70 = r_9;
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_11: Tstd_Map_3e2222ea;
let mut t_12: Big;
let mut t_13: Big;
let mut t_14: u8;
let mut r_69: Tstrata_types_Result_1a5dca73;
v_11 = __f0.clone();
t_12 = k_std_map_size_a9803e75(v_11.clone());
t_13 = Big::S(1i64);
t_14 = __nm_beq(t_12, t_13);
if (t_14) != 0 {
let mut t_15: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_16: Big;
let mut t_17: Big;
let mut t_18: Tstd_Tuple2_10f8778a;
let mut t_19: u8;
let mut r_68: Tstrata_types_Result_1a5dca73;
t_15 = k_std_map_entries_cdcfb600(v_11);
t_16 = Big::S(0i64);
t_17 = __nm_bofu((((t_15.len() as u64)) as u128));
if (((__nm_blt(t_16.clone(), Big::S(0i64))) | (__nm_ble(t_17, t_16.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.DataSubject", &*{"array: out of bounds"});
} else {
}
t_18 = {t_15}[__nm_ix(((__nm_btos(t_16)) as u64))].clone();
t_19 = __nm_seq(&*{t_18.f_0.as_str()}, &*{"Creator"});
if (t_19) != 0 {
let mut r_25: Tstrata_types_Result_1a5dca73;
{ let __nm_s = t_18.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_25 = k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k6f5ff759();
}
_ => {
r_25 = k_strata_kernel_json_de_invalid_f33ec1a8_u(t_18.f_1, __nm_tdf174922d38a9e92());
}
}
}
r_68 = r_25;
} else {
let mut t_26: u8;
let mut r_67: Tstrata_types_Result_1a5dca73;
t_26 = __nm_seq(&*{t_18.f_0.as_str()}, &*{"Field"});
if (t_26) != 0 {
let mut r_64: Tstrata_types_Result_1a5dca73;
{ let __nm_s = t_18.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_31: Tstd_Map_3e2222ea;
let mut t_32: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_33: Tstd_Option_3ee93bd4;
let mut r_36: Tstd_Option_ea54bddb;
let mut x_37: Tstd_Option_ea54bddb;
let mut x_38: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_44: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_45: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_46: Tstd_Option_28373926;
let mut t_47: Tstd_Option_28373926;
let mut t_49: u64;
let mut t_50: u64;
let mut r_63: Tstrata_types_Result_1a5dca73;
v_31 = __f0.clone();
t_32 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_33 = k_std_map_get_a108ffd7_u(t_32, v_31, __nm_t9314295f797c7411());
{ let __nm_s = t_33;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_36 = __nm_c8ea61105535806c6();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_34: Tstrata_types_Json;
let mut t_35: Tstrata_types_Result_fda84735;
v_34 = __f0;
t_35 = k_strata_kernel_json_de_types_FieldId_b1ab4992(v_34);
r_36 = Tstd_Option_ea54bddb { v: Arc::new(__nm_Tstd_Option_ea54bddb::C1(t_35)) };
}
_ => {
__nm_trap();
}
}
}
x_37 = r_36;
x_38 = k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_kcf154977();
{ let __nm_s = x_37.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ea54bddb::C0 => {
r_44 = x_38;
}
__nm_Tstd_Option_ea54bddb::C1(__f0) => {
let mut v_39: Tstrata_types_Result_fda84735;
let mut r_43: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_39 = __f0.clone();
{ let __nm_s = v_39;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
r_43 = x_38;
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
let mut v_41: Arc<String>;
let mut t_42: Tstd_Tuple2_c93ae201;
v_41 = __f0;
t_42 = Tstd_Tuple2_c93ae201 { f_0: __nm_t9314295f797c7411(), f_1: v_41 };
r_43 = { let mut __t = x_38; let __v = t_42; __nm_push("strata.kernel.json.de.types.DataSubject", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_44 = r_43;
}
_ => {
__nm_trap();
}
}
}
x_45 = r_44;
t_46 = __nm_c144fb41293019ffb();
t_47 = t_46;
t_49 = 0u64;
t_50 = (x_45.len() as u64);
'l_L_51: loop {
__nm_tick("strata.kernel.json.de.types.DataSubject");
let mut t_48: Tstd_Tuple2_c93ae201;
let mut r_55: Tstd_Option_28373926;
if ((((t_49) >= (t_50)) as u8)) != 0 {
break 'l_L_51;
} else {
}
t_48 = x_45[__nm_ix(t_49)].clone();
{ let __nm_s = t_47.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_55 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_48)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_52: Tstd_Tuple2_c93ae201;
let mut t_53: u8;
let mut r_54: Tstd_Option_28373926;
v_52 = __f0.clone();
t_53 = __nm_slt(&*{t_48.f_0.as_str()}, &*{v_52.f_0});
if (t_53) != 0 {
r_54 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_48)) };
} else {
r_54 = t_47;
}
r_55 = r_54;
}
_ => {
__nm_trap();
}
}
}
t_47 = r_55;
t_49 = (t_49).wrapping_add(1u64);
}
{ let __nm_s = t_47;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_57: Tstrata_types_Result_fda84735;
let mut r_61: Tstrata_types_Result_1a5dca73;
{ let __nm_s = x_37;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ea54bddb::C0 => {
r_57 = k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k3c480960();
}
__nm_Tstd_Option_ea54bddb::C1(__f0) => {
let mut v_56: Tstrata_types_Result_fda84735;
v_56 = __f0;
r_57 = v_56;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_57;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
let mut v_58: Tstrata_types_FieldId;
let mut t_59: Tstrata_types_DataSubject;
v_58 = __f0;
t_59 = Tstrata_types_DataSubject { v: Arc::new(__nm_Tstrata_types_DataSubject::C1(v_58)) };
r_61 = Tstrata_types_Result_1a5dca73 { v: Arc::new(__nm_Tstrata_types_Result_1a5dca73::C0(t_59)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
let mut v_60: Arc<String>;
v_60 = __f0;
r_61 = Tstrata_types_Result_1a5dca73 { v: Arc::new(__nm_Tstrata_types_Result_1a5dca73::C1(v_60)) };
}
_ => {
__nm_trap();
}
}
}
r_63 = r_61;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_62: Tstd_Tuple2_c93ae201;
v_62 = __f0;
r_63 = Tstrata_types_Result_1a5dca73 { v: Arc::new(__nm_Tstrata_types_Result_1a5dca73::C1(v_62.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_64 = r_63;
}
_ => {
r_64 = k_strata_kernel_json_de_invalid_f33ec1a8_u(t_18.f_1, __nm_t0028962f4666dbd0());
}
}
}
r_67 = r_64;
} else {
let mut t_65: Arc<String>;
let mut t_66: Arc<String>;
t_65 = __nm_cat(__nm_t8145eac8b439b158(), &*{t_18.f_0});
t_66 = __nm_cat(t_65, &*{"`, expected `Creator` or `Field`"});
r_67 = Tstrata_types_Result_1a5dca73 { v: Arc::new(__nm_Tstrata_types_Result_1a5dca73::C1(t_66)) };
}
r_68 = r_67;
}
r_69 = r_68;
} else {
r_69 = k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_kf78b7f7f();
}
r_70 = r_69;
}
_ => {
r_70 = k_strata_kernel_json_de_invalid_f33ec1a8_u(a0, __nm_t433218495f2dcbde());
}
}
}
return r_70;
}

fn k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k3c480960__nm_init() -> Tstrata_types_Result_fda84735 {
return Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(__nm_te14da5a8a3fdd277())) };
}

pub fn k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k3c480960() -> Tstrata_types_Result_fda84735 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k3c480960, k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k3c480960__nm_init)) }

fn k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k53c6ba25__nm_init() -> Tstrata_types_Result_1a5dca73 {
return Tstrata_types_Result_1a5dca73 { v: Arc::new(__nm_Tstrata_types_Result_1a5dca73::C1(__nm_t92f13af8cbebf301())) };
}

pub fn k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k53c6ba25() -> Tstrata_types_Result_1a5dca73 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k53c6ba25, k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k53c6ba25__nm_init)) }

fn k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k6f5ff759__nm_init() -> Tstrata_types_Result_1a5dca73 {
let mut t_0: Tstrata_types_DataSubject;
t_0 = __nm_ceb05edfd31290cd3();
return Tstrata_types_Result_1a5dca73 { v: Arc::new(__nm_Tstrata_types_Result_1a5dca73::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k6f5ff759() -> Tstrata_types_Result_1a5dca73 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k6f5ff759, k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k6f5ff759__nm_init)) }

fn k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_kcf154977__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_kcf154977() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_kcf154977, k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_kcf154977__nm_init)) }

fn k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_kf78b7f7f__nm_init() -> Tstrata_types_Result_1a5dca73 {
return Tstrata_types_Result_1a5dca73 { v: Arc::new(__nm_Tstrata_types_Result_1a5dca73::C1(__nm_tb0520e1a5a85dd8e())) };
}

pub fn k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_kf78b7f7f() -> Tstrata_types_Result_1a5dca73 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_kf78b7f7f, k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_kf78b7f7f__nm_init)) }

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_b40d4cc9 {
let mut r_317: Tstrata_types_Result_b40d4cc9;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_3: Arc<Vec<Tstrata_types_Json>>;
v_3 = __f0.clone();
r_317 = k_strata_kernel_json_de_types_FieldDef_b629df55_o0(v_3);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_117: Tstd_Map_3e2222ea;
v_117 = __f0.clone();
r_317 = k_strata_kernel_json_de_types_FieldDef_b629df55_o5(v_117);
}
_ => {
r_317 = k_strata_kernel_json_de_invalid_7c37e24e_u(a0, __nm_teac0804f4a502ccb());
}
}
}
return r_317;
}

fn k_strata_kernel_json_de_types_FieldDef_b629df55_k015123db__nm_init() -> Tstrata_types_Result_9bdaa3c9 {
let mut t_0: Tstd_Option_256324a5;
t_0 = __nm_c0c70941ebc9111a9();
return Tstrata_types_Result_9bdaa3c9 { v: Arc::new(__nm_Tstrata_types_Result_9bdaa3c9::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_k015123db() -> Tstrata_types_Result_9bdaa3c9 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_FieldDef_b629df55_k015123db, k_strata_kernel_json_de_types_FieldDef_b629df55_k015123db__nm_init)) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_k022ad80c__nm_init() -> Tstrata_types_Result_f41683d1 {
return Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C1(__nm_t068f0a7ed8361bd3())) };
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_k022ad80c() -> Tstrata_types_Result_f41683d1 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_FieldDef_b629df55_k022ad80c, k_strata_kernel_json_de_types_FieldDef_b629df55_k022ad80c__nm_init)) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_k0b15f787__nm_init() -> Tstrata_types_Result_9f986ba3 {
return Tstrata_types_Result_9f986ba3 { v: Arc::new(__nm_Tstrata_types_Result_9f986ba3::C1(__nm_td8b117c35c1afc34())) };
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_k0b15f787() -> Tstrata_types_Result_9f986ba3 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_FieldDef_b629df55_k0b15f787, k_strata_kernel_json_de_types_FieldDef_b629df55_k0b15f787__nm_init)) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_k26b28352__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_k26b28352() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_FieldDef_b629df55_k26b28352, k_strata_kernel_json_de_types_FieldDef_b629df55_k26b28352__nm_init)) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_k32b2102f__nm_init() -> Tstrata_types_Result_1042a4df {
return Tstrata_types_Result_1042a4df { v: Arc::new(__nm_Tstrata_types_Result_1042a4df::C1(__nm_t6c63e3abc2afa4d9())) };
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_k32b2102f() -> Tstrata_types_Result_1042a4df { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_FieldDef_b629df55_k32b2102f, k_strata_kernel_json_de_types_FieldDef_b629df55_k32b2102f__nm_init)) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_k3826a223__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(__nm_td8b5d4beaed4cdb4())) };
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_k3826a223() -> Tstrata_types_Result_bf59562b { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_FieldDef_b629df55_k3826a223, k_strata_kernel_json_de_types_FieldDef_b629df55_k3826a223__nm_init)) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_k5d50384f__nm_init() -> Tstrata_types_Result_f41683d1 {
return Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C1(__nm_t0822f7151675acc7())) };
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_k5d50384f() -> Tstrata_types_Result_f41683d1 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_FieldDef_b629df55_k5d50384f, k_strata_kernel_json_de_types_FieldDef_b629df55_k5d50384f__nm_init)) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_k6bf04e1f__nm_init() -> Tstrata_types_Result_1042a4df {
return Tstrata_types_Result_1042a4df { v: Arc::new(__nm_Tstrata_types_Result_1042a4df::C1(__nm_t8cfc77e752e73129())) };
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_k6bf04e1f() -> Tstrata_types_Result_1042a4df { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_FieldDef_b629df55_k6bf04e1f, k_strata_kernel_json_de_types_FieldDef_b629df55_k6bf04e1f__nm_init)) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_k6f25423b__nm_init() -> Tstrata_types_Result_fda84735 {
return Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(__nm_tc7767cca0977c447())) };
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_k6f25423b() -> Tstrata_types_Result_fda84735 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_FieldDef_b629df55_k6f25423b, k_strata_kernel_json_de_types_FieldDef_b629df55_k6f25423b__nm_init)) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_k742e329d__nm_init() -> Tstrata_types_Result_9f986ba3 {
let mut t_0: Tstd_Option_28e54c83;
t_0 = __nm_c1cb97e7aea4839a7();
return Tstrata_types_Result_9f986ba3 { v: Arc::new(__nm_Tstrata_types_Result_9f986ba3::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_k742e329d() -> Tstrata_types_Result_9f986ba3 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_FieldDef_b629df55_k742e329d, k_strata_kernel_json_de_types_FieldDef_b629df55_k742e329d__nm_init)) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_k84a8c168__nm_init() -> Tstrata_types_Result_fda84735 {
return Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(__nm_t0972914bacde1a28())) };
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_k84a8c168() -> Tstrata_types_Result_fda84735 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_FieldDef_b629df55_k84a8c168, k_strata_kernel_json_de_types_FieldDef_b629df55_k84a8c168__nm_init)) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_k95cda044__nm_init() -> Tstrata_types_Result_f41683d1 {
return Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C1(__nm_t4ed8d0606d93fae9())) };
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_k95cda044() -> Tstrata_types_Result_f41683d1 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_FieldDef_b629df55_k95cda044, k_strata_kernel_json_de_types_FieldDef_b629df55_k95cda044__nm_init)) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_ka014034a__nm_init() -> Tstrata_types_Result_40bdbe92 {
let mut t_0: Tstd_Option_d492c3dc;
t_0 = __nm_cc5c4fd67eee07975();
return Tstrata_types_Result_40bdbe92 { v: Arc::new(__nm_Tstrata_types_Result_40bdbe92::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_ka014034a() -> Tstrata_types_Result_40bdbe92 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_FieldDef_b629df55_ka014034a, k_strata_kernel_json_de_types_FieldDef_b629df55_ka014034a__nm_init)) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_ke1ef5f1e__nm_init() -> Tstrata_types_Result_f41683d1 {
return Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C1(__nm_t352ad1b9619cd17d())) };
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_ke1ef5f1e() -> Tstrata_types_Result_f41683d1 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_FieldDef_b629df55_ke1ef5f1e, k_strata_kernel_json_de_types_FieldDef_b629df55_ke1ef5f1e__nm_init)) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_kecc4f566__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(__nm_t71c26546aa007f41())) };
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_kecc4f566() -> Tstrata_types_Result_bf59562b { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_FieldDef_b629df55_kecc4f566, k_strata_kernel_json_de_types_FieldDef_b629df55_kecc4f566__nm_init)) }

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_o0(mut v_3: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_b40d4cc9 {
let mut x_4: Big;
let mut t_5: Big;
let mut t_6: u8;
let mut r_10: Tstrata_types_Result_fda84735;
let mut x_11: Tstrata_types_Result_fda84735;
let mut r_116: Tstrata_types_Result_b40d4cc9;
let mut r_317: Tstrata_types_Result_b40d4cc9;
x_4 = __nm_bofu((((v_3.len() as u64)) as u128));
t_5 = Big::S(0i64);
t_6 = __nm_blt(t_5, x_4.clone());
if (t_6) != 0 {
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: Tstrata_types_Json;
t_7 = Big::S(0i64);
t_8 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_7.clone(), Big::S(0i64))) | (__nm_ble(t_8, t_7.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.FieldDef", &*{"array: out of bounds"});
} else {
}
t_9 = v_3[__nm_ix(((__nm_btos(t_7)) as u64))].clone();
r_10 = k_strata_kernel_json_de_types_FieldId_b1ab4992(t_9);
} else {
r_10 = k_strata_kernel_json_de_types_FieldDef_b629df55_k84a8c168();
}
x_11 = r_10;
{ let __nm_s = x_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
let mut v_12: Tstrata_types_FieldId;
v_12 = __f0;
r_116 = k_strata_kernel_json_de_types_FieldDef_b629df55_o1(x_4, v_3, v_12);
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
let mut v_115: Arc<String>;
v_115 = __f0;
r_116 = Tstrata_types_Result_b40d4cc9 { v: Arc::new(__nm_Tstrata_types_Result_b40d4cc9::C1(v_115)) };
}
_ => {
__nm_trap();
}
}
}
r_317 = r_116;
return r_317;
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_o1(mut x_4: Big, mut v_3: Arc<Vec<Tstrata_types_Json>>, mut v_12: Tstrata_types_FieldId) -> Tstrata_types_Result_b40d4cc9 {
let mut t_13: Big;
let mut t_14: u8;
let mut r_18: Tstrata_types_Result_bf59562b;
let mut x_19: Tstrata_types_Result_bf59562b;
let mut r_114: Tstrata_types_Result_b40d4cc9;
let mut r_116: Tstrata_types_Result_b40d4cc9;
t_13 = Big::S(1i64);
t_14 = __nm_blt(t_13, x_4.clone());
if (t_14) != 0 {
let mut t_15: Big;
let mut t_16: Big;
let mut t_17: Tstrata_types_Json;
t_15 = Big::S(1i64);
t_16 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_15.clone(), Big::S(0i64))) | (__nm_ble(t_16, t_15.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.FieldDef", &*{"array: out of bounds"});
} else {
}
t_17 = v_3[__nm_ix(((__nm_btos(t_15)) as u64))].clone();
r_18 = k_strata_kernel_json_de_str_172dcb3a(t_17);
} else {
r_18 = k_strata_kernel_json_de_types_FieldDef_b629df55_kecc4f566();
}
x_19 = r_18;
{ let __nm_s = x_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_20: Arc<String>;
v_20 = __f0;
r_114 = k_strata_kernel_json_de_types_FieldDef_b629df55_o2(x_4, v_3, v_12, v_20);
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_113: Arc<String>;
v_113 = __f0;
r_114 = Tstrata_types_Result_b40d4cc9 { v: Arc::new(__nm_Tstrata_types_Result_b40d4cc9::C1(v_113)) };
}
_ => {
__nm_trap();
}
}
}
r_116 = r_114;
return r_116;
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_o10(mut v_171: Tstrata_types_Json) -> Tstd_Option_d5eaeb63 {
let mut t_172: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6e967904>;
let mut t_173: Tstrata_types_Result_9bdaa3c9;
let mut r_174: Tstd_Option_d5eaeb63;
t_172 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_6e967904 { k_strata_kernel_json_de_types_Normalisatio_b07758c1(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6e967904>) };
t_173 = k_strata_kernel_json_de_option_ed26a6fa_u(t_172, v_171);
r_174 = Tstd_Option_d5eaeb63 { v: Arc::new(__nm_Tstd_Option_d5eaeb63::C1(t_173)) };
return r_174;
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_o11(mut v_178: Tstrata_types_Json) -> Tstd_Option_ac79e080 {
let mut t_179: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>;
let mut t_180: Tstrata_types_Result_9f986ba3;
let mut r_181: Tstd_Option_ac79e080;
t_179 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_51e0da99 { k_strata_kernel_json_de_types_Expr_5fe5a722(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>) };
t_180 = k_strata_kernel_json_de_option_2f131468_u(t_179, v_178);
r_181 = Tstd_Option_ac79e080 { v: Arc::new(__nm_Tstd_Option_ac79e080::C1(t_180)) };
return r_181;
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_o12(mut v_184: Tstrata_types_Result_fda84735, mut x_183: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_188: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_189: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_184;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
r_188 = x_183;
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
let mut v_186: Arc<String>;
let mut t_187: Tstd_Tuple2_c93ae201;
v_186 = __f0;
t_187 = Tstd_Tuple2_c93ae201 { f_0: __nm_tfde4253a55b7c4de(), f_1: v_186 };
r_188 = { let mut __t = x_183; let __v = t_187; __nm_push("strata.kernel.json.de.types.FieldDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_189 = r_188;
return r_189;
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_o13(mut v_191: Tstrata_types_Result_bf59562b, mut x_190: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_195: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_196: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_191;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_195 = x_190;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_193: Arc<String>;
let mut t_194: Tstd_Tuple2_c93ae201;
v_193 = __f0;
t_194 = Tstd_Tuple2_c93ae201 { f_0: __nm_t3f7e4ecaad55dada(), f_1: v_193 };
r_195 = { let mut __t = x_190; let __v = t_194; __nm_push("strata.kernel.json.de.types.FieldDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_196 = r_195;
return r_196;
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_o14(mut v_198: Tstrata_types_Result_1042a4df, mut x_197: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_202: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_203: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_198;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1042a4df::C0(__f0) => {
r_202 = x_197;
}
__nm_Tstrata_types_Result_1042a4df::C1(__f0) => {
let mut v_200: Arc<String>;
let mut t_201: Tstd_Tuple2_c93ae201;
v_200 = __f0;
t_201 = Tstd_Tuple2_c93ae201 { f_0: __nm_ta50ddc87433ae1e0(), f_1: v_200 };
r_202 = { let mut __t = x_197; let __v = t_201; __nm_push("strata.kernel.json.de.types.FieldDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_203 = r_202;
return r_203;
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_o15(mut v_205: Tstrata_types_Result_f41683d1, mut x_204: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_209: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_210: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_205;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
r_209 = x_204;
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
let mut v_207: Arc<String>;
let mut t_208: Tstd_Tuple2_c93ae201;
v_207 = __f0;
t_208 = Tstd_Tuple2_c93ae201 { f_0: __nm_tbccf9675ddb4e96c(), f_1: v_207 };
r_209 = { let mut __t = x_204; let __v = t_208; __nm_push("strata.kernel.json.de.types.FieldDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_210 = r_209;
return r_210;
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_o16(mut v_212: Tstrata_types_Result_f41683d1, mut x_211: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_216: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_217: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_212;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
r_216 = x_211;
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
let mut v_214: Arc<String>;
let mut t_215: Tstd_Tuple2_c93ae201;
v_214 = __f0;
t_215 = Tstd_Tuple2_c93ae201 { f_0: __nm_ta60ad34fac54a77b(), f_1: v_214 };
r_216 = { let mut __t = x_211; let __v = t_215; __nm_push("strata.kernel.json.de.types.FieldDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_217 = r_216;
return r_217;
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_o17(mut v_219: Tstrata_types_Result_9f986ba3, mut x_218: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_223: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_224: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_219;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
r_223 = x_218;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
let mut v_221: Arc<String>;
let mut t_222: Tstd_Tuple2_c93ae201;
v_221 = __f0;
t_222 = Tstd_Tuple2_c93ae201 { f_0: __nm_ta47c8abb316740f1(), f_1: v_221 };
r_223 = { let mut __t = x_218; let __v = t_222; __nm_push("strata.kernel.json.de.types.FieldDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_224 = r_223;
return r_224;
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_o18(mut v_226: Tstrata_types_Result_9f986ba3, mut x_225: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_230: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_231: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_226;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
r_230 = x_225;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
let mut v_228: Arc<String>;
let mut t_229: Tstd_Tuple2_c93ae201;
v_228 = __f0;
t_229 = Tstd_Tuple2_c93ae201 { f_0: __nm_t2a76eab95a78aef3(), f_1: v_228 };
r_230 = { let mut __t = x_225; let __v = t_229; __nm_push("strata.kernel.json.de.types.FieldDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_231 = r_230;
return r_231;
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_o19(mut v_233: Tstrata_types_Result_40bdbe92, mut x_232: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_237: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_238: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_233;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_40bdbe92::C0(__f0) => {
r_237 = x_232;
}
__nm_Tstrata_types_Result_40bdbe92::C1(__f0) => {
let mut v_235: Arc<String>;
let mut t_236: Tstd_Tuple2_c93ae201;
v_235 = __f0;
t_236 = Tstd_Tuple2_c93ae201 { f_0: __nm_t2161c7a6ad8315e4(), f_1: v_235 };
r_237 = { let mut __t = x_232; let __v = t_236; __nm_push("strata.kernel.json.de.types.FieldDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_238 = r_237;
return r_238;
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_o2(mut x_4: Big, mut v_3: Arc<Vec<Tstrata_types_Json>>, mut v_12: Tstrata_types_FieldId, mut v_20: Arc<String>) -> Tstrata_types_Result_b40d4cc9 {
let mut t_21: Big;
let mut t_22: u8;
let mut r_26: Tstrata_types_Result_1042a4df;
let mut x_27: Tstrata_types_Result_1042a4df;
let mut r_112: Tstrata_types_Result_b40d4cc9;
let mut r_114: Tstrata_types_Result_b40d4cc9;
t_21 = Big::S(2i64);
t_22 = __nm_blt(t_21, x_4.clone());
if (t_22) != 0 {
let mut t_23: Big;
let mut t_24: Big;
let mut t_25: Tstrata_types_Json;
t_23 = Big::S(2i64);
t_24 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_23.clone(), Big::S(0i64))) | (__nm_ble(t_24, t_23.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.FieldDef", &*{"array: out of bounds"});
} else {
}
t_25 = v_3[__nm_ix(((__nm_btos(t_23)) as u64))].clone();
r_26 = k_strata_kernel_json_de_types_FieldType_931525e5(t_25);
} else {
r_26 = k_strata_kernel_json_de_types_FieldDef_b629df55_k6bf04e1f();
}
x_27 = r_26;
{ let __nm_s = x_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1042a4df::C0(__f0) => {
let mut v_28: Tstrata_types_FieldType;
v_28 = __f0;
r_112 = k_strata_kernel_json_de_types_FieldDef_b629df55_o3(x_4, v_3, v_12, v_20, v_28);
}
__nm_Tstrata_types_Result_1042a4df::C1(__f0) => {
let mut v_111: Arc<String>;
v_111 = __f0;
r_112 = Tstrata_types_Result_b40d4cc9 { v: Arc::new(__nm_Tstrata_types_Result_b40d4cc9::C1(v_111)) };
}
_ => {
__nm_trap();
}
}
}
r_114 = r_112;
return r_114;
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_o20(mut v_240: Tstrata_types_Result_9bdaa3c9, mut x_239: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_244: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_245: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_240;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9bdaa3c9::C0(__f0) => {
r_244 = x_239;
}
__nm_Tstrata_types_Result_9bdaa3c9::C1(__f0) => {
let mut v_242: Arc<String>;
let mut t_243: Tstd_Tuple2_c93ae201;
v_242 = __f0;
t_243 = Tstd_Tuple2_c93ae201 { f_0: __nm_t58fc7e9a57781487(), f_1: v_242 };
r_244 = { let mut __t = x_239; let __v = t_243; __nm_push("strata.kernel.json.de.types.FieldDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_245 = r_244;
return r_245;
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_o21(mut v_247: Tstrata_types_Result_9f986ba3, mut x_246: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_251: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_252: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_247;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
r_251 = x_246;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
let mut v_249: Arc<String>;
let mut t_250: Tstd_Tuple2_c93ae201;
v_249 = __f0;
t_250 = Tstd_Tuple2_c93ae201 { f_0: __nm_t5e9f61855bce3250(), f_1: v_249 };
r_251 = { let mut __t = x_246; let __v = t_250; __nm_push("strata.kernel.json.de.types.FieldDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_252 = r_251;
return r_252;
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_o22(mut t_256: Tstd_Tuple2_c93ae201, mut v_260: Tstd_Tuple2_c93ae201, mut t_255: Tstd_Option_28373926) -> Tstd_Option_28373926 {
let mut t_261: u8;
let mut r_262: Tstd_Option_28373926;
let mut r_263: Tstd_Option_28373926;
t_261 = __nm_slt(&*{t_256.f_0.as_str()}, &*{v_260.f_0});
if (t_261) != 0 {
r_262 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_256)) };
} else {
r_262 = t_255;
}
r_263 = r_262;
return r_263;
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_o3(mut x_4: Big, mut v_3: Arc<Vec<Tstrata_types_Json>>, mut v_12: Tstrata_types_FieldId, mut v_20: Arc<String>, mut v_28: Tstrata_types_FieldType) -> Tstrata_types_Result_b40d4cc9 {
let mut t_29: Big;
let mut t_30: u8;
let mut r_34: Tstrata_types_Result_f41683d1;
let mut x_35: Tstrata_types_Result_f41683d1;
let mut r_110: Tstrata_types_Result_b40d4cc9;
let mut r_112: Tstrata_types_Result_b40d4cc9;
t_29 = Big::S(3i64);
t_30 = __nm_blt(t_29, x_4.clone());
if (t_30) != 0 {
let mut t_31: Big;
let mut t_32: Big;
let mut t_33: Tstrata_types_Json;
t_31 = Big::S(3i64);
t_32 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_31.clone(), Big::S(0i64))) | (__nm_ble(t_32, t_31.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.FieldDef", &*{"array: out of bounds"});
} else {
}
t_33 = v_3[__nm_ix(((__nm_btos(t_31)) as u64))].clone();
r_34 = k_strata_kernel_json_de_bool_96e37f39(t_33);
} else {
r_34 = k_strata_kernel_json_de_types_FieldDef_b629df55_ke1ef5f1e();
}
x_35 = r_34;
{ let __nm_s = x_35;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
let mut v_36: u8;
v_36 = __f0;
r_110 = k_strata_kernel_json_de_types_FieldDef_b629df55_o4(x_4, v_3, v_12, v_20, v_28, v_36);
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
let mut v_109: Arc<String>;
v_109 = __f0;
r_110 = Tstrata_types_Result_b40d4cc9 { v: Arc::new(__nm_Tstrata_types_Result_b40d4cc9::C1(v_109)) };
}
_ => {
__nm_trap();
}
}
}
r_112 = r_110;
return r_112;
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_o4(mut x_4: Big, mut v_3: Arc<Vec<Tstrata_types_Json>>, mut v_12: Tstrata_types_FieldId, mut v_20: Arc<String>, mut v_28: Tstrata_types_FieldType, mut v_36: u8) -> Tstrata_types_Result_b40d4cc9 {
let mut t_37: Big;
let mut t_38: u8;
let mut r_42: Tstrata_types_Result_f41683d1;
let mut x_43: Tstrata_types_Result_f41683d1;
let mut r_108: Tstrata_types_Result_b40d4cc9;
let mut r_110: Tstrata_types_Result_b40d4cc9;
t_37 = Big::S(4i64);
t_38 = __nm_blt(t_37, x_4.clone());
if (t_38) != 0 {
let mut t_39: Big;
let mut t_40: Big;
let mut t_41: Tstrata_types_Json;
t_39 = Big::S(4i64);
t_40 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_39.clone(), Big::S(0i64))) | (__nm_ble(t_40, t_39.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.FieldDef", &*{"array: out of bounds"});
} else {
}
t_41 = v_3[__nm_ix(((__nm_btos(t_39)) as u64))].clone();
r_42 = k_strata_kernel_json_de_bool_96e37f39(t_41);
} else {
r_42 = k_strata_kernel_json_de_types_FieldDef_b629df55_k5d50384f();
}
x_43 = r_42;
{ let __nm_s = x_43;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
let mut v_44: u8;
let mut t_45: Big;
let mut t_46: u8;
let mut r_51: Tstrata_types_Result_9f986ba3;
let mut x_52: Tstrata_types_Result_9f986ba3;
let mut r_106: Tstrata_types_Result_b40d4cc9;
v_44 = __f0;
t_45 = Big::S(5i64);
t_46 = __nm_blt(t_45, x_4.clone());
if (t_46) != 0 {
let mut t_47: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>;
let mut t_48: Big;
let mut t_49: Big;
let mut t_50: Tstrata_types_Json;
t_47 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_51e0da99 { k_strata_kernel_json_de_types_Expr_5fe5a722(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>) };
t_48 = Big::S(5i64);
t_49 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_48.clone(), Big::S(0i64))) | (__nm_ble(t_49, t_48.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.FieldDef", &*{"array: out of bounds"});
} else {
}
t_50 = v_3[__nm_ix(((__nm_btos(t_48)) as u64))].clone();
r_51 = k_strata_kernel_json_de_option_2f131468_u(t_47, t_50);
} else {
r_51 = k_strata_kernel_json_de_types_FieldDef_b629df55_k0b15f787();
}
x_52 = r_51;
{ let __nm_s = x_52;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
let mut v_53: Tstd_Option_28e54c83;
let mut t_54: Big;
let mut t_55: u8;
let mut r_60: Tstrata_types_Result_9f986ba3;
let mut x_61: Tstrata_types_Result_9f986ba3;
let mut r_104: Tstrata_types_Result_b40d4cc9;
v_53 = __f0;
t_54 = Big::S(6i64);
t_55 = __nm_blt(t_54, x_4.clone());
if (t_55) != 0 {
let mut t_56: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>;
let mut t_57: Big;
let mut t_58: Big;
let mut t_59: Tstrata_types_Json;
t_56 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_51e0da99 { k_strata_kernel_json_de_types_Expr_5fe5a722(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>) };
t_57 = Big::S(6i64);
t_58 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_57.clone(), Big::S(0i64))) | (__nm_ble(t_58, t_57.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.FieldDef", &*{"array: out of bounds"});
} else {
}
t_59 = v_3[__nm_ix(((__nm_btos(t_57)) as u64))].clone();
r_60 = k_strata_kernel_json_de_option_2f131468_u(t_56, t_59);
} else {
r_60 = k_strata_kernel_json_de_types_FieldDef_b629df55_k742e329d();
}
x_61 = r_60;
{ let __nm_s = x_61;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
let mut v_62: Tstd_Option_28e54c83;
let mut t_63: Big;
let mut t_64: u8;
let mut r_69: Tstrata_types_Result_40bdbe92;
let mut x_70: Tstrata_types_Result_40bdbe92;
let mut r_102: Tstrata_types_Result_b40d4cc9;
v_62 = __f0;
t_63 = Big::S(7i64);
t_64 = __nm_blt(t_63, x_4.clone());
if (t_64) != 0 {
let mut t_65: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_3dd5866d>;
let mut t_66: Big;
let mut t_67: Big;
let mut t_68: Tstrata_types_Json;
t_65 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_3dd5866d { k_strata_kernel_json_de_types_PersonalDecl_e0a78a41(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_3dd5866d>) };
t_66 = Big::S(7i64);
t_67 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_66.clone(), Big::S(0i64))) | (__nm_ble(t_67, t_66.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.FieldDef", &*{"array: out of bounds"});
} else {
}
t_68 = v_3[__nm_ix(((__nm_btos(t_66)) as u64))].clone();
r_69 = k_strata_kernel_json_de_option_47d4e2be_u(t_65, t_68);
} else {
r_69 = k_strata_kernel_json_de_types_FieldDef_b629df55_ka014034a();
}
x_70 = r_69;
{ let __nm_s = x_70;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_40bdbe92::C0(__f0) => {
let mut v_71: Tstd_Option_d492c3dc;
let mut t_72: Big;
let mut t_73: u8;
let mut r_78: Tstrata_types_Result_9bdaa3c9;
let mut x_79: Tstrata_types_Result_9bdaa3c9;
let mut r_100: Tstrata_types_Result_b40d4cc9;
v_71 = __f0;
t_72 = Big::S(8i64);
t_73 = __nm_blt(t_72, x_4.clone());
if (t_73) != 0 {
let mut t_74: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6e967904>;
let mut t_75: Big;
let mut t_76: Big;
let mut t_77: Tstrata_types_Json;
t_74 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_6e967904 { k_strata_kernel_json_de_types_Normalisatio_b07758c1(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6e967904>) };
t_75 = Big::S(8i64);
t_76 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_75.clone(), Big::S(0i64))) | (__nm_ble(t_76, t_75.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.FieldDef", &*{"array: out of bounds"});
} else {
}
t_77 = v_3[__nm_ix(((__nm_btos(t_75)) as u64))].clone();
r_78 = k_strata_kernel_json_de_option_ed26a6fa_u(t_74, t_77);
} else {
r_78 = k_strata_kernel_json_de_types_FieldDef_b629df55_k015123db();
}
x_79 = r_78;
{ let __nm_s = x_79;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9bdaa3c9::C0(__f0) => {
let mut v_80: Tstd_Option_256324a5;
let mut t_81: Big;
let mut t_82: u8;
let mut r_87: Tstrata_types_Result_9f986ba3;
let mut x_88: Tstrata_types_Result_9f986ba3;
let mut r_98: Tstrata_types_Result_b40d4cc9;
v_80 = __f0;
t_81 = Big::S(9i64);
t_82 = __nm_blt(t_81, x_4.clone());
if (t_82) != 0 {
let mut t_83: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>;
let mut t_84: Big;
let mut t_85: Big;
let mut t_86: Tstrata_types_Json;
t_83 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_51e0da99 { k_strata_kernel_json_de_types_Expr_5fe5a722(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>) };
t_84 = Big::S(9i64);
t_85 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_84.clone(), Big::S(0i64))) | (__nm_ble(t_85, t_84.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.FieldDef", &*{"array: out of bounds"});
} else {
}
t_86 = {v_3}[__nm_ix(((__nm_btos(t_84)) as u64))].clone();
r_87 = k_strata_kernel_json_de_option_2f131468_u(t_83, t_86);
} else {
r_87 = k_strata_kernel_json_de_types_FieldDef_b629df55_k742e329d();
}
x_88 = r_87;
{ let __nm_s = x_88;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
let mut v_89: Tstd_Option_28e54c83;
let mut t_90: Big;
let mut t_91: u8;
let mut r_96: Tstrata_types_Result_b40d4cc9;
v_89 = __f0;
t_90 = Big::S(10i64);
t_91 = __nm_blt(t_90, x_4.clone());
if (t_91) != 0 {
let mut t_92: Arc<String>;
let mut t_93: Arc<String>;
let mut t_94: Arc<String>;
t_92 = __nm_bdec(x_4);
t_93 = __nm_cat(__nm_t48d9220caae0810f(), &*{t_92});
t_94 = __nm_cat(t_93, &*{", expected fewer elements in array"});
r_96 = Tstrata_types_Result_b40d4cc9 { v: Arc::new(__nm_Tstrata_types_Result_b40d4cc9::C1(t_94)) };
} else {
let mut t_95: Tstrata_types_FieldDef;
t_95 = Tstrata_types_FieldDef { f_0: v_12, f_1: v_20, f_2: v_28, f_3: v_36, f_4: v_44, f_5: v_53, f_6: v_62, f_7: v_71, f_8: v_80, f_9: v_89 };
r_96 = Tstrata_types_Result_b40d4cc9 { v: Arc::new(__nm_Tstrata_types_Result_b40d4cc9::C0(t_95)) };
}
r_98 = r_96;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
let mut v_97: Arc<String>;
v_97 = __f0;
r_98 = Tstrata_types_Result_b40d4cc9 { v: Arc::new(__nm_Tstrata_types_Result_b40d4cc9::C1(v_97)) };
}
_ => {
__nm_trap();
}
}
}
r_100 = r_98;
}
__nm_Tstrata_types_Result_9bdaa3c9::C1(__f0) => {
let mut v_99: Arc<String>;
v_99 = __f0;
r_100 = Tstrata_types_Result_b40d4cc9 { v: Arc::new(__nm_Tstrata_types_Result_b40d4cc9::C1(v_99)) };
}
_ => {
__nm_trap();
}
}
}
r_102 = r_100;
}
__nm_Tstrata_types_Result_40bdbe92::C1(__f0) => {
let mut v_101: Arc<String>;
v_101 = __f0;
r_102 = Tstrata_types_Result_b40d4cc9 { v: Arc::new(__nm_Tstrata_types_Result_b40d4cc9::C1(v_101)) };
}
_ => {
__nm_trap();
}
}
}
r_104 = r_102;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
let mut v_103: Arc<String>;
v_103 = __f0;
r_104 = Tstrata_types_Result_b40d4cc9 { v: Arc::new(__nm_Tstrata_types_Result_b40d4cc9::C1(v_103)) };
}
_ => {
__nm_trap();
}
}
}
r_106 = r_104;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
let mut v_105: Arc<String>;
v_105 = __f0;
r_106 = Tstrata_types_Result_b40d4cc9 { v: Arc::new(__nm_Tstrata_types_Result_b40d4cc9::C1(v_105)) };
}
_ => {
__nm_trap();
}
}
}
r_108 = r_106;
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
let mut v_107: Arc<String>;
v_107 = __f0;
r_108 = Tstrata_types_Result_b40d4cc9 { v: Arc::new(__nm_Tstrata_types_Result_b40d4cc9::C1(v_107)) };
}
_ => {
__nm_trap();
}
}
}
r_110 = r_108;
return r_110;
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_o5(mut v_117: Tstd_Map_3e2222ea) -> Tstrata_types_Result_b40d4cc9 {
let mut t_118: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_119: Tstd_Option_3ee93bd4;
let mut r_122: Tstd_Option_ea54bddb;
let mut x_123: Tstd_Option_ea54bddb;
let mut t_124: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_125: Tstd_Option_3ee93bd4;
let mut r_128: Tstd_Option_f2e77094;
let mut x_129: Tstd_Option_f2e77094;
let mut t_130: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_131: Tstd_Option_3ee93bd4;
let mut r_134: Tstd_Option_0b398a7f;
let mut x_135: Tstd_Option_0b398a7f;
let mut t_136: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_137: Tstd_Option_3ee93bd4;
let mut r_140: Tstd_Option_32fdea85;
let mut x_141: Tstd_Option_32fdea85;
let mut t_142: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_143: Tstd_Option_3ee93bd4;
let mut r_146: Tstd_Option_32fdea85;
let mut x_147: Tstd_Option_32fdea85;
let mut t_148: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_149: Tstd_Option_3ee93bd4;
let mut r_153: Tstd_Option_ac79e080;
let mut x_154: Tstd_Option_ac79e080;
let mut t_155: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_156: Tstd_Option_3ee93bd4;
let mut r_160: Tstd_Option_ac79e080;
let mut x_161: Tstd_Option_ac79e080;
let mut t_162: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_163: Tstd_Option_3ee93bd4;
let mut r_167: Tstd_Option_bee9d41f;
let mut x_168: Tstd_Option_bee9d41f;
let mut t_169: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_170: Tstd_Option_3ee93bd4;
let mut r_174: Tstd_Option_d5eaeb63;
let mut x_175: Tstd_Option_d5eaeb63;
let mut t_176: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_177: Tstd_Option_3ee93bd4;
let mut r_181: Tstd_Option_ac79e080;
let mut x_182: Tstd_Option_ac79e080;
let mut x_183: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_189: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_190: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_196: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_197: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_203: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_204: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_210: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_211: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_217: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_218: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_224: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_225: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_231: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_232: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_238: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_239: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_245: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_246: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_252: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_253: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_254: Tstd_Option_28373926;
let mut t_255: Tstd_Option_28373926;
let mut t_257: u64;
let mut t_258: u64;
let mut r_316: Tstrata_types_Result_b40d4cc9;
let mut r_317: Tstrata_types_Result_b40d4cc9;
t_118 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_119 = k_std_map_get_a108ffd7_u(t_118, v_117.clone(), __nm_tfde4253a55b7c4de());
{ let __nm_s = t_119;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_122 = __nm_c8ea61105535806c6();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_120: Tstrata_types_Json;
let mut t_121: Tstrata_types_Result_fda84735;
v_120 = __f0;
t_121 = k_strata_kernel_json_de_types_FieldId_b1ab4992(v_120);
r_122 = Tstd_Option_ea54bddb { v: Arc::new(__nm_Tstd_Option_ea54bddb::C1(t_121)) };
}
_ => {
__nm_trap();
}
}
}
x_123 = r_122;
t_124 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_125 = k_std_map_get_a108ffd7_u(t_124, v_117.clone(), __nm_t3f7e4ecaad55dada());
{ let __nm_s = t_125;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_128 = __nm_c148df0f59dc6190c();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_126: Tstrata_types_Json;
let mut t_127: Tstrata_types_Result_bf59562b;
v_126 = __f0;
t_127 = k_strata_kernel_json_de_str_172dcb3a(v_126);
r_128 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_127)) };
}
_ => {
__nm_trap();
}
}
}
x_129 = r_128;
t_130 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_131 = k_std_map_get_a108ffd7_u(t_130, v_117.clone(), __nm_ta50ddc87433ae1e0());
{ let __nm_s = t_131;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_134 = __nm_ca403c0c2c8b9247d();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_132: Tstrata_types_Json;
let mut t_133: Tstrata_types_Result_1042a4df;
v_132 = __f0;
t_133 = k_strata_kernel_json_de_types_FieldType_931525e5(v_132);
r_134 = Tstd_Option_0b398a7f { v: Arc::new(__nm_Tstd_Option_0b398a7f::C1(t_133)) };
}
_ => {
__nm_trap();
}
}
}
x_135 = r_134;
t_136 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_137 = k_std_map_get_a108ffd7_u(t_136, v_117.clone(), __nm_tbccf9675ddb4e96c());
{ let __nm_s = t_137;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_140 = __nm_c67a5766cf8b0094b();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_138: Tstrata_types_Json;
let mut t_139: Tstrata_types_Result_f41683d1;
v_138 = __f0;
t_139 = k_strata_kernel_json_de_bool_96e37f39(v_138);
r_140 = Tstd_Option_32fdea85 { v: Arc::new(__nm_Tstd_Option_32fdea85::C1(t_139)) };
}
_ => {
__nm_trap();
}
}
}
x_141 = r_140;
t_142 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_143 = k_std_map_get_a108ffd7_u(t_142, v_117.clone(), __nm_ta60ad34fac54a77b());
{ let __nm_s = t_143;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_146 = __nm_c67a5766cf8b0094b();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_144: Tstrata_types_Json;
let mut t_145: Tstrata_types_Result_f41683d1;
v_144 = __f0;
t_145 = k_strata_kernel_json_de_bool_96e37f39(v_144);
r_146 = Tstd_Option_32fdea85 { v: Arc::new(__nm_Tstd_Option_32fdea85::C1(t_145)) };
}
_ => {
__nm_trap();
}
}
}
x_147 = r_146;
t_148 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_149 = k_std_map_get_a108ffd7_u(t_148, v_117.clone(), __nm_ta47c8abb316740f1());
{ let __nm_s = t_149;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_153 = __nm_c2c20d611f64605f5();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_150: Tstrata_types_Json;
v_150 = __f0;
r_153 = k_strata_kernel_json_de_types_FieldDef_b629df55_o7(v_150);
}
_ => {
__nm_trap();
}
}
}
x_154 = r_153;
t_155 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_156 = k_std_map_get_a108ffd7_u(t_155, v_117.clone(), __nm_t2a76eab95a78aef3());
{ let __nm_s = t_156;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_160 = __nm_c2c20d611f64605f5();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_157: Tstrata_types_Json;
v_157 = __f0;
r_160 = k_strata_kernel_json_de_types_FieldDef_b629df55_o8(v_157);
}
_ => {
__nm_trap();
}
}
}
x_161 = r_160;
t_162 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_163 = k_std_map_get_a108ffd7_u(t_162, v_117.clone(), __nm_t2161c7a6ad8315e4());
{ let __nm_s = t_163;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_167 = __nm_c8e6e865b00ecaceb();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_164: Tstrata_types_Json;
v_164 = __f0;
r_167 = k_strata_kernel_json_de_types_FieldDef_b629df55_o9(v_164);
}
_ => {
__nm_trap();
}
}
}
x_168 = r_167;
t_169 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_170 = k_std_map_get_a108ffd7_u(t_169, v_117.clone(), __nm_t58fc7e9a57781487());
{ let __nm_s = t_170;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_174 = __nm_c6c92fc132d9035b2();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_171: Tstrata_types_Json;
v_171 = __f0;
r_174 = k_strata_kernel_json_de_types_FieldDef_b629df55_o10(v_171);
}
_ => {
__nm_trap();
}
}
}
x_175 = r_174;
t_176 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_177 = k_std_map_get_a108ffd7_u(t_176, v_117, __nm_t5e9f61855bce3250());
{ let __nm_s = t_177;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_181 = __nm_c2c20d611f64605f5();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_178: Tstrata_types_Json;
v_178 = __f0;
r_181 = k_strata_kernel_json_de_types_FieldDef_b629df55_o11(v_178);
}
_ => {
__nm_trap();
}
}
}
x_182 = r_181;
x_183 = k_strata_kernel_json_de_types_FieldDef_b629df55_k26b28352();
{ let __nm_s = x_123.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ea54bddb::C0 => {
r_189 = x_183;
}
__nm_Tstd_Option_ea54bddb::C1(__f0) => {
let mut v_184: Tstrata_types_Result_fda84735;
v_184 = __f0.clone();
r_189 = k_strata_kernel_json_de_types_FieldDef_b629df55_o12(v_184, x_183);
}
_ => {
__nm_trap();
}
}
}
x_190 = r_189;
{ let __nm_s = x_129.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_196 = x_190;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_191: Tstrata_types_Result_bf59562b;
v_191 = __f0.clone();
r_196 = k_strata_kernel_json_de_types_FieldDef_b629df55_o13(v_191, x_190);
}
_ => {
__nm_trap();
}
}
}
x_197 = r_196;
{ let __nm_s = x_135.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0b398a7f::C0 => {
r_203 = x_197;
}
__nm_Tstd_Option_0b398a7f::C1(__f0) => {
let mut v_198: Tstrata_types_Result_1042a4df;
v_198 = __f0.clone();
r_203 = k_strata_kernel_json_de_types_FieldDef_b629df55_o14(v_198, x_197);
}
_ => {
__nm_trap();
}
}
}
x_204 = r_203;
{ let __nm_s = x_141.clone();
match &*__nm_s.v {
__nm_Tstd_Option_32fdea85::C0 => {
r_210 = x_204;
}
__nm_Tstd_Option_32fdea85::C1(__f0) => {
let mut v_205: Tstrata_types_Result_f41683d1;
v_205 = __f0.clone();
r_210 = k_strata_kernel_json_de_types_FieldDef_b629df55_o15(v_205, x_204);
}
_ => {
__nm_trap();
}
}
}
x_211 = r_210;
{ let __nm_s = x_147.clone();
match &*__nm_s.v {
__nm_Tstd_Option_32fdea85::C0 => {
r_217 = x_211;
}
__nm_Tstd_Option_32fdea85::C1(__f0) => {
let mut v_212: Tstrata_types_Result_f41683d1;
v_212 = __f0.clone();
r_217 = k_strata_kernel_json_de_types_FieldDef_b629df55_o16(v_212, x_211);
}
_ => {
__nm_trap();
}
}
}
x_218 = r_217;
{ let __nm_s = x_154.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac79e080::C0 => {
r_224 = x_218;
}
__nm_Tstd_Option_ac79e080::C1(__f0) => {
let mut v_219: Tstrata_types_Result_9f986ba3;
v_219 = __f0.clone();
r_224 = k_strata_kernel_json_de_types_FieldDef_b629df55_o17(v_219, x_218);
}
_ => {
__nm_trap();
}
}
}
x_225 = r_224;
{ let __nm_s = x_161.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac79e080::C0 => {
r_231 = x_225;
}
__nm_Tstd_Option_ac79e080::C1(__f0) => {
let mut v_226: Tstrata_types_Result_9f986ba3;
v_226 = __f0.clone();
r_231 = k_strata_kernel_json_de_types_FieldDef_b629df55_o18(v_226, x_225);
}
_ => {
__nm_trap();
}
}
}
x_232 = r_231;
{ let __nm_s = x_168.clone();
match &*__nm_s.v {
__nm_Tstd_Option_bee9d41f::C0 => {
r_238 = x_232;
}
__nm_Tstd_Option_bee9d41f::C1(__f0) => {
let mut v_233: Tstrata_types_Result_40bdbe92;
v_233 = __f0.clone();
r_238 = k_strata_kernel_json_de_types_FieldDef_b629df55_o19(v_233, x_232);
}
_ => {
__nm_trap();
}
}
}
x_239 = r_238;
{ let __nm_s = x_175.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d5eaeb63::C0 => {
r_245 = x_239;
}
__nm_Tstd_Option_d5eaeb63::C1(__f0) => {
let mut v_240: Tstrata_types_Result_9bdaa3c9;
v_240 = __f0.clone();
r_245 = k_strata_kernel_json_de_types_FieldDef_b629df55_o20(v_240, x_239);
}
_ => {
__nm_trap();
}
}
}
x_246 = r_245;
{ let __nm_s = x_182.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac79e080::C0 => {
r_252 = x_246;
}
__nm_Tstd_Option_ac79e080::C1(__f0) => {
let mut v_247: Tstrata_types_Result_9f986ba3;
v_247 = __f0.clone();
r_252 = k_strata_kernel_json_de_types_FieldDef_b629df55_o21(v_247, x_246);
}
_ => {
__nm_trap();
}
}
}
x_253 = r_252;
t_254 = __nm_c144fb41293019ffb();
t_255 = t_254;
t_257 = 0u64;
t_258 = (x_253.len() as u64);
'l_L_259: loop {
__nm_tick("strata.kernel.json.de.types.FieldDef");
let mut t_256: Tstd_Tuple2_c93ae201;
let mut r_263: Tstd_Option_28373926;
if ((((t_257) >= (t_258)) as u8)) != 0 {
break 'l_L_259;
} else {
}
t_256 = x_253[__nm_ix(t_257)].clone();
{ let __nm_s = t_255.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_263 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_256)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_260: Tstd_Tuple2_c93ae201;
v_260 = __f0.clone();
r_263 = k_strata_kernel_json_de_types_FieldDef_b629df55_o22(t_256, v_260, t_255);
}
_ => {
__nm_trap();
}
}
}
t_255 = r_263;
t_257 = (t_257).wrapping_add(1u64);
}
{ let __nm_s = t_255;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
r_316 = k_strata_kernel_json_de_types_FieldDef_b629df55_o6(x_123, x_129, x_135, x_141, x_147, x_154, x_161, x_168, x_175, x_182);
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_315: Tstd_Tuple2_c93ae201;
v_315 = __f0;
r_316 = Tstrata_types_Result_b40d4cc9 { v: Arc::new(__nm_Tstrata_types_Result_b40d4cc9::C1(v_315.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_317 = r_316;
return r_317;
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_o6(mut x_123: Tstd_Option_ea54bddb, mut x_129: Tstd_Option_f2e77094, mut x_135: Tstd_Option_0b398a7f, mut x_141: Tstd_Option_32fdea85, mut x_147: Tstd_Option_32fdea85, mut x_154: Tstd_Option_ac79e080, mut x_161: Tstd_Option_ac79e080, mut x_168: Tstd_Option_bee9d41f, mut x_175: Tstd_Option_d5eaeb63, mut x_182: Tstd_Option_ac79e080) -> Tstrata_types_Result_b40d4cc9 {
let mut r_265: Tstrata_types_Result_fda84735;
let mut r_314: Tstrata_types_Result_b40d4cc9;
let mut r_316: Tstrata_types_Result_b40d4cc9;
{ let __nm_s = x_123;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ea54bddb::C0 => {
r_265 = k_strata_kernel_json_de_types_FieldDef_b629df55_k6f25423b();
}
__nm_Tstd_Option_ea54bddb::C1(__f0) => {
let mut v_264: Tstrata_types_Result_fda84735;
v_264 = __f0;
r_265 = v_264;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_265;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
let mut v_266: Tstrata_types_FieldId;
let mut r_268: Tstrata_types_Result_bf59562b;
let mut r_312: Tstrata_types_Result_b40d4cc9;
v_266 = __f0;
{ let __nm_s = x_129;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_268 = k_strata_kernel_json_de_types_FieldDef_b629df55_k3826a223();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_267: Tstrata_types_Result_bf59562b;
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
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_269: Arc<String>;
let mut r_271: Tstrata_types_Result_1042a4df;
let mut r_310: Tstrata_types_Result_b40d4cc9;
v_269 = __f0;
{ let __nm_s = x_135;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0b398a7f::C0 => {
r_271 = k_strata_kernel_json_de_types_FieldDef_b629df55_k32b2102f();
}
__nm_Tstd_Option_0b398a7f::C1(__f0) => {
let mut v_270: Tstrata_types_Result_1042a4df;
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
__nm_Tstrata_types_Result_1042a4df::C0(__f0) => {
let mut v_272: Tstrata_types_FieldType;
let mut r_274: Tstrata_types_Result_f41683d1;
let mut r_308: Tstrata_types_Result_b40d4cc9;
v_272 = __f0;
{ let __nm_s = x_141;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_32fdea85::C0 => {
r_274 = k_strata_kernel_json_de_types_FieldDef_b629df55_k022ad80c();
}
__nm_Tstd_Option_32fdea85::C1(__f0) => {
let mut v_273: Tstrata_types_Result_f41683d1;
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
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
let mut v_275: u8;
let mut r_277: Tstrata_types_Result_f41683d1;
let mut r_306: Tstrata_types_Result_b40d4cc9;
v_275 = __f0;
{ let __nm_s = x_147;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_32fdea85::C0 => {
r_277 = k_strata_kernel_json_de_types_FieldDef_b629df55_k95cda044();
}
__nm_Tstd_Option_32fdea85::C1(__f0) => {
let mut v_276: Tstrata_types_Result_f41683d1;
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
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
let mut v_278: u8;
let mut r_280: Tstrata_types_Result_9f986ba3;
let mut r_304: Tstrata_types_Result_b40d4cc9;
v_278 = __f0;
{ let __nm_s = x_154;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac79e080::C0 => {
r_280 = k_strata_kernel_json_de_types_FieldDef_b629df55_k742e329d();
}
__nm_Tstd_Option_ac79e080::C1(__f0) => {
let mut v_279: Tstrata_types_Result_9f986ba3;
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
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
let mut v_281: Tstd_Option_28e54c83;
let mut r_283: Tstrata_types_Result_9f986ba3;
let mut r_302: Tstrata_types_Result_b40d4cc9;
v_281 = __f0;
{ let __nm_s = x_161;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac79e080::C0 => {
r_283 = k_strata_kernel_json_de_types_FieldDef_b629df55_k742e329d();
}
__nm_Tstd_Option_ac79e080::C1(__f0) => {
let mut v_282: Tstrata_types_Result_9f986ba3;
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
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
let mut v_284: Tstd_Option_28e54c83;
let mut r_286: Tstrata_types_Result_40bdbe92;
let mut r_300: Tstrata_types_Result_b40d4cc9;
v_284 = __f0;
{ let __nm_s = x_168;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_bee9d41f::C0 => {
r_286 = k_strata_kernel_json_de_types_FieldDef_b629df55_ka014034a();
}
__nm_Tstd_Option_bee9d41f::C1(__f0) => {
let mut v_285: Tstrata_types_Result_40bdbe92;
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
__nm_Tstrata_types_Result_40bdbe92::C0(__f0) => {
let mut v_287: Tstd_Option_d492c3dc;
let mut r_289: Tstrata_types_Result_9bdaa3c9;
let mut r_298: Tstrata_types_Result_b40d4cc9;
v_287 = __f0;
{ let __nm_s = x_175;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d5eaeb63::C0 => {
r_289 = k_strata_kernel_json_de_types_FieldDef_b629df55_k015123db();
}
__nm_Tstd_Option_d5eaeb63::C1(__f0) => {
let mut v_288: Tstrata_types_Result_9bdaa3c9;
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
__nm_Tstrata_types_Result_9bdaa3c9::C0(__f0) => {
let mut v_290: Tstd_Option_256324a5;
let mut r_292: Tstrata_types_Result_9f986ba3;
let mut r_296: Tstrata_types_Result_b40d4cc9;
v_290 = __f0;
{ let __nm_s = x_182;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac79e080::C0 => {
r_292 = k_strata_kernel_json_de_types_FieldDef_b629df55_k742e329d();
}
__nm_Tstd_Option_ac79e080::C1(__f0) => {
let mut v_291: Tstrata_types_Result_9f986ba3;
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
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
let mut v_293: Tstd_Option_28e54c83;
let mut t_294: Tstrata_types_FieldDef;
v_293 = __f0;
t_294 = Tstrata_types_FieldDef { f_0: v_266, f_1: v_269, f_2: v_272, f_3: v_275, f_4: v_278, f_5: v_281, f_6: v_284, f_7: v_287, f_8: v_290, f_9: v_293 };
r_296 = Tstrata_types_Result_b40d4cc9 { v: Arc::new(__nm_Tstrata_types_Result_b40d4cc9::C0(t_294)) };
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
let mut v_295: Arc<String>;
v_295 = __f0;
r_296 = Tstrata_types_Result_b40d4cc9 { v: Arc::new(__nm_Tstrata_types_Result_b40d4cc9::C1(v_295)) };
}
_ => {
__nm_trap();
}
}
}
r_298 = r_296;
}
__nm_Tstrata_types_Result_9bdaa3c9::C1(__f0) => {
let mut v_297: Arc<String>;
v_297 = __f0;
r_298 = Tstrata_types_Result_b40d4cc9 { v: Arc::new(__nm_Tstrata_types_Result_b40d4cc9::C1(v_297)) };
}
_ => {
__nm_trap();
}
}
}
r_300 = r_298;
}
__nm_Tstrata_types_Result_40bdbe92::C1(__f0) => {
let mut v_299: Arc<String>;
v_299 = __f0;
r_300 = Tstrata_types_Result_b40d4cc9 { v: Arc::new(__nm_Tstrata_types_Result_b40d4cc9::C1(v_299)) };
}
_ => {
__nm_trap();
}
}
}
r_302 = r_300;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
let mut v_301: Arc<String>;
v_301 = __f0;
r_302 = Tstrata_types_Result_b40d4cc9 { v: Arc::new(__nm_Tstrata_types_Result_b40d4cc9::C1(v_301)) };
}
_ => {
__nm_trap();
}
}
}
r_304 = r_302;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
let mut v_303: Arc<String>;
v_303 = __f0;
r_304 = Tstrata_types_Result_b40d4cc9 { v: Arc::new(__nm_Tstrata_types_Result_b40d4cc9::C1(v_303)) };
}
_ => {
__nm_trap();
}
}
}
r_306 = r_304;
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
let mut v_305: Arc<String>;
v_305 = __f0;
r_306 = Tstrata_types_Result_b40d4cc9 { v: Arc::new(__nm_Tstrata_types_Result_b40d4cc9::C1(v_305)) };
}
_ => {
__nm_trap();
}
}
}
r_308 = r_306;
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
let mut v_307: Arc<String>;
v_307 = __f0;
r_308 = Tstrata_types_Result_b40d4cc9 { v: Arc::new(__nm_Tstrata_types_Result_b40d4cc9::C1(v_307)) };
}
_ => {
__nm_trap();
}
}
}
r_310 = r_308;
}
__nm_Tstrata_types_Result_1042a4df::C1(__f0) => {
let mut v_309: Arc<String>;
v_309 = __f0;
r_310 = Tstrata_types_Result_b40d4cc9 { v: Arc::new(__nm_Tstrata_types_Result_b40d4cc9::C1(v_309)) };
}
_ => {
__nm_trap();
}
}
}
r_312 = r_310;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_311: Arc<String>;
v_311 = __f0;
r_312 = Tstrata_types_Result_b40d4cc9 { v: Arc::new(__nm_Tstrata_types_Result_b40d4cc9::C1(v_311)) };
}
_ => {
__nm_trap();
}
}
}
r_314 = r_312;
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
let mut v_313: Arc<String>;
v_313 = __f0;
r_314 = Tstrata_types_Result_b40d4cc9 { v: Arc::new(__nm_Tstrata_types_Result_b40d4cc9::C1(v_313)) };
}
_ => {
__nm_trap();
}
}
}
r_316 = r_314;
return r_316;
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_o7(mut v_150: Tstrata_types_Json) -> Tstd_Option_ac79e080 {
let mut t_151: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>;
let mut t_152: Tstrata_types_Result_9f986ba3;
let mut r_153: Tstd_Option_ac79e080;
t_151 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_51e0da99 { k_strata_kernel_json_de_types_Expr_5fe5a722(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>) };
t_152 = k_strata_kernel_json_de_option_2f131468_u(t_151, v_150);
r_153 = Tstd_Option_ac79e080 { v: Arc::new(__nm_Tstd_Option_ac79e080::C1(t_152)) };
return r_153;
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_o8(mut v_157: Tstrata_types_Json) -> Tstd_Option_ac79e080 {
let mut t_158: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>;
let mut t_159: Tstrata_types_Result_9f986ba3;
let mut r_160: Tstd_Option_ac79e080;
t_158 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_51e0da99 { k_strata_kernel_json_de_types_Expr_5fe5a722(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>) };
t_159 = k_strata_kernel_json_de_option_2f131468_u(t_158, v_157);
r_160 = Tstd_Option_ac79e080 { v: Arc::new(__nm_Tstd_Option_ac79e080::C1(t_159)) };
return r_160;
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_o9(mut v_164: Tstrata_types_Json) -> Tstd_Option_bee9d41f {
let mut t_165: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_3dd5866d>;
let mut t_166: Tstrata_types_Result_40bdbe92;
let mut r_167: Tstd_Option_bee9d41f;
t_165 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_3dd5866d { k_strata_kernel_json_de_types_PersonalDecl_e0a78a41(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_3dd5866d>) };
t_166 = k_strata_kernel_json_de_option_47d4e2be_u(t_165, v_164);
r_167 = Tstd_Option_bee9d41f { v: Arc::new(__nm_Tstd_Option_bee9d41f::C1(t_166)) };
return r_167;
}

pub fn k_strata_kernel_json_de_types_IndexPositio_97e2a326(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_d45d6f07 {
let mut r_83: Tstrata_types_Result_d45d6f07;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_3: Arc<Vec<Tstrata_types_Json>>;
v_3 = __f0.clone();
r_83 = k_strata_kernel_json_de_types_IndexPositio_97e2a326_o0(v_3);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_32: Tstd_Map_3e2222ea;
v_32 = __f0.clone();
r_83 = k_strata_kernel_json_de_types_IndexPositio_97e2a326_o1(v_32);
}
_ => {
r_83 = k_strata_kernel_json_de_invalid_bdcbb93d_u(a0, __nm_t0bb318233ddb922b());
}
}
}
return r_83;
}

fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_k5707f4d1__nm_init() -> Tstrata_types_Result_79d3f3e4 {
return Tstrata_types_Result_79d3f3e4 { v: Arc::new(__nm_Tstrata_types_Result_79d3f3e4::C1(__nm_t0b45c49bc5bf58a8())) };
}

pub fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_k5707f4d1() -> Tstrata_types_Result_79d3f3e4 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_IndexPositio_97e2a326_k5707f4d1, k_strata_kernel_json_de_types_IndexPositio_97e2a326_k5707f4d1__nm_init)) }

fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_k66c436b8__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_k66c436b8() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_IndexPositio_97e2a326_k66c436b8, k_strata_kernel_json_de_types_IndexPositio_97e2a326_k66c436b8__nm_init)) }

fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_k7bbafe84__nm_init() -> Tstrata_types_Result_79d3f3e4 {
return Tstrata_types_Result_79d3f3e4 { v: Arc::new(__nm_Tstrata_types_Result_79d3f3e4::C1(__nm_tc7767cca0977c447())) };
}

pub fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_k7bbafe84() -> Tstrata_types_Result_79d3f3e4 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_IndexPositio_97e2a326_k7bbafe84, k_strata_kernel_json_de_types_IndexPositio_97e2a326_k7bbafe84__nm_init)) }

fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_kb55b94d5__nm_init() -> Tstrata_types_Result_fb6d630f {
return Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(__nm_tead8a6bef35c2804())) };
}

pub fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_kb55b94d5() -> Tstrata_types_Result_fb6d630f { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_IndexPositio_97e2a326_kb55b94d5, k_strata_kernel_json_de_types_IndexPositio_97e2a326_kb55b94d5__nm_init)) }

fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_kd82821da__nm_init() -> Tstrata_types_Result_fb6d630f {
return Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(__nm_t60d6c558390a803b())) };
}

pub fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_kd82821da() -> Tstrata_types_Result_fb6d630f { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_IndexPositio_97e2a326_kd82821da, k_strata_kernel_json_de_types_IndexPositio_97e2a326_kd82821da__nm_init)) }

pub fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_o0(mut v_3: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_d45d6f07 {
let mut x_4: Big;
let mut t_5: Big;
let mut t_6: u8;
let mut r_10: Tstrata_types_Result_fb6d630f;
let mut x_11: Tstrata_types_Result_fb6d630f;
let mut r_31: Tstrata_types_Result_d45d6f07;
let mut r_83: Tstrata_types_Result_d45d6f07;
x_4 = __nm_bofu((((v_3.len() as u64)) as u128));
t_5 = Big::S(0i64);
t_6 = __nm_blt(t_5, x_4.clone());
if (t_6) != 0 {
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: Tstrata_types_Json;
t_7 = Big::S(0i64);
t_8 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_7.clone(), Big::S(0i64))) | (__nm_ble(t_8, t_7.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.IndexPosition", &*{"array: out of bounds"});
} else {
}
t_9 = v_3[__nm_ix(((__nm_btos(t_7)) as u64))].clone();
r_10 = k_strata_kernel_json_de_types_Value_ac36a9ea(t_9);
} else {
r_10 = k_strata_kernel_json_de_types_IndexPositio_97e2a326_kb55b94d5();
}
x_11 = r_10;
{ let __nm_s = x_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
let mut v_12: Tstrata_types_Value;
let mut t_13: Big;
let mut t_14: u8;
let mut r_18: Tstrata_types_Result_79d3f3e4;
let mut x_19: Tstrata_types_Result_79d3f3e4;
let mut r_29: Tstrata_types_Result_d45d6f07;
v_12 = __f0;
t_13 = Big::S(1i64);
t_14 = __nm_blt(t_13, x_4.clone());
if (t_14) != 0 {
let mut t_15: Big;
let mut t_16: Big;
let mut t_17: Tstrata_types_Json;
t_15 = Big::S(1i64);
t_16 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_15.clone(), Big::S(0i64))) | (__nm_ble(t_16, t_15.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.IndexPosition", &*{"array: out of bounds"});
} else {
}
t_17 = {v_3}[__nm_ix(((__nm_btos(t_15)) as u64))].clone();
r_18 = k_strata_kernel_json_de_types_RecordId_0407b064(t_17);
} else {
r_18 = k_strata_kernel_json_de_types_IndexPositio_97e2a326_k5707f4d1();
}
x_19 = r_18;
{ let __nm_s = x_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_79d3f3e4::C0(__f0) => {
let mut v_20: Tstrata_types_RecordId;
let mut t_21: Big;
let mut t_22: u8;
let mut r_27: Tstrata_types_Result_d45d6f07;
v_20 = __f0;
t_21 = Big::S(2i64);
t_22 = __nm_blt(t_21, x_4.clone());
if (t_22) != 0 {
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
t_23 = __nm_bdec(x_4);
t_24 = __nm_cat(__nm_t48d9220caae0810f(), &*{t_23});
t_25 = __nm_cat(t_24, &*{", expected fewer elements in array"});
r_27 = Tstrata_types_Result_d45d6f07 { v: Arc::new(__nm_Tstrata_types_Result_d45d6f07::C1(t_25)) };
} else {
let mut t_26: Tstrata_types_IndexPosition;
t_26 = Tstrata_types_IndexPosition { f_0: v_12, f_1: v_20 };
r_27 = Tstrata_types_Result_d45d6f07 { v: Arc::new(__nm_Tstrata_types_Result_d45d6f07::C0(t_26)) };
}
r_29 = r_27;
}
__nm_Tstrata_types_Result_79d3f3e4::C1(__f0) => {
let mut v_28: Arc<String>;
v_28 = __f0;
r_29 = Tstrata_types_Result_d45d6f07 { v: Arc::new(__nm_Tstrata_types_Result_d45d6f07::C1(v_28)) };
}
_ => {
__nm_trap();
}
}
}
r_31 = r_29;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
let mut v_30: Arc<String>;
v_30 = __f0;
r_31 = Tstrata_types_Result_d45d6f07 { v: Arc::new(__nm_Tstrata_types_Result_d45d6f07::C1(v_30)) };
}
_ => {
__nm_trap();
}
}
}
r_83 = r_31;
return r_83;
}

pub fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_o1(mut v_32: Tstd_Map_3e2222ea) -> Tstrata_types_Result_d45d6f07 {
let mut t_33: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_34: Tstd_Option_3ee93bd4;
let mut r_37: Tstd_Option_fdc9bb68;
let mut x_38: Tstd_Option_fdc9bb68;
let mut t_39: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_40: Tstd_Option_3ee93bd4;
let mut r_43: Tstd_Option_9a3a06b6;
let mut x_44: Tstd_Option_9a3a06b6;
let mut x_45: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_51: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_52: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_58: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_59: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_60: Tstd_Option_28373926;
let mut t_61: Tstd_Option_28373926;
let mut t_63: u64;
let mut t_64: u64;
let mut r_82: Tstrata_types_Result_d45d6f07;
let mut r_83: Tstrata_types_Result_d45d6f07;
t_33 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_34 = k_std_map_get_a108ffd7_u(t_33, v_32.clone(), __nm_tb24a5876733d2e89());
{ let __nm_s = t_34;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_37 = __nm_c10e4b2400908d2c3();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_35: Tstrata_types_Json;
let mut t_36: Tstrata_types_Result_fb6d630f;
v_35 = __f0;
t_36 = k_strata_kernel_json_de_types_Value_ac36a9ea(v_35);
r_37 = Tstd_Option_fdc9bb68 { v: Arc::new(__nm_Tstd_Option_fdc9bb68::C1(t_36)) };
}
_ => {
__nm_trap();
}
}
}
x_38 = r_37;
t_39 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_40 = k_std_map_get_a108ffd7_u(t_39, v_32, __nm_tfde4253a55b7c4de());
{ let __nm_s = t_40;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_43 = __nm_cd7f6232710ce83c1();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_41: Tstrata_types_Json;
let mut t_42: Tstrata_types_Result_79d3f3e4;
v_41 = __f0;
t_42 = k_strata_kernel_json_de_types_RecordId_0407b064(v_41);
r_43 = Tstd_Option_9a3a06b6 { v: Arc::new(__nm_Tstd_Option_9a3a06b6::C1(t_42)) };
}
_ => {
__nm_trap();
}
}
}
x_44 = r_43;
x_45 = k_strata_kernel_json_de_types_IndexPositio_97e2a326_k66c436b8();
{ let __nm_s = x_38.clone();
match &*__nm_s.v {
__nm_Tstd_Option_fdc9bb68::C0 => {
r_51 = x_45;
}
__nm_Tstd_Option_fdc9bb68::C1(__f0) => {
let mut v_46: Tstrata_types_Result_fb6d630f;
let mut r_50: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_46 = __f0.clone();
{ let __nm_s = v_46;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
r_50 = x_45;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
let mut v_48: Arc<String>;
let mut t_49: Tstd_Tuple2_c93ae201;
v_48 = __f0;
t_49 = Tstd_Tuple2_c93ae201 { f_0: __nm_tb24a5876733d2e89(), f_1: v_48 };
r_50 = { let mut __t = x_45; let __v = t_49; __nm_push("strata.kernel.json.de.types.IndexPosition", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_51 = r_50;
}
_ => {
__nm_trap();
}
}
}
x_52 = r_51;
{ let __nm_s = x_44.clone();
match &*__nm_s.v {
__nm_Tstd_Option_9a3a06b6::C0 => {
r_58 = x_52;
}
__nm_Tstd_Option_9a3a06b6::C1(__f0) => {
let mut v_53: Tstrata_types_Result_79d3f3e4;
let mut r_57: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_53 = __f0.clone();
{ let __nm_s = v_53;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_79d3f3e4::C0(__f0) => {
r_57 = x_52;
}
__nm_Tstrata_types_Result_79d3f3e4::C1(__f0) => {
let mut v_55: Arc<String>;
let mut t_56: Tstd_Tuple2_c93ae201;
v_55 = __f0;
t_56 = Tstd_Tuple2_c93ae201 { f_0: __nm_tfde4253a55b7c4de(), f_1: v_55 };
r_57 = { let mut __t = x_52; let __v = t_56; __nm_push("strata.kernel.json.de.types.IndexPosition", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_58 = r_57;
}
_ => {
__nm_trap();
}
}
}
x_59 = r_58;
t_60 = __nm_c144fb41293019ffb();
t_61 = t_60;
t_63 = 0u64;
t_64 = (x_59.len() as u64);
'l_L_65: loop {
__nm_tick("strata.kernel.json.de.types.IndexPosition");
let mut t_62: Tstd_Tuple2_c93ae201;
let mut r_69: Tstd_Option_28373926;
if ((((t_63) >= (t_64)) as u8)) != 0 {
break 'l_L_65;
} else {
}
t_62 = x_59[__nm_ix(t_63)].clone();
{ let __nm_s = t_61.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_69 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_62)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_66: Tstd_Tuple2_c93ae201;
let mut t_67: u8;
let mut r_68: Tstd_Option_28373926;
v_66 = __f0.clone();
t_67 = __nm_slt(&*{t_62.f_0.as_str()}, &*{v_66.f_0});
if (t_67) != 0 {
r_68 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_62)) };
} else {
r_68 = t_61;
}
r_69 = r_68;
}
_ => {
__nm_trap();
}
}
}
t_61 = r_69;
t_63 = (t_63).wrapping_add(1u64);
}
{ let __nm_s = t_61;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_71: Tstrata_types_Result_fb6d630f;
let mut r_80: Tstrata_types_Result_d45d6f07;
{ let __nm_s = x_38;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fdc9bb68::C0 => {
r_71 = k_strata_kernel_json_de_types_IndexPositio_97e2a326_kd82821da();
}
__nm_Tstd_Option_fdc9bb68::C1(__f0) => {
let mut v_70: Tstrata_types_Result_fb6d630f;
v_70 = __f0;
r_71 = v_70;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
let mut v_72: Tstrata_types_Value;
let mut r_74: Tstrata_types_Result_79d3f3e4;
let mut r_78: Tstrata_types_Result_d45d6f07;
v_72 = __f0;
{ let __nm_s = x_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9a3a06b6::C0 => {
r_74 = k_strata_kernel_json_de_types_IndexPositio_97e2a326_k7bbafe84();
}
__nm_Tstd_Option_9a3a06b6::C1(__f0) => {
let mut v_73: Tstrata_types_Result_79d3f3e4;
v_73 = __f0;
r_74 = v_73;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_74;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_79d3f3e4::C0(__f0) => {
let mut v_75: Tstrata_types_RecordId;
let mut t_76: Tstrata_types_IndexPosition;
v_75 = __f0;
t_76 = Tstrata_types_IndexPosition { f_0: v_72, f_1: v_75 };
r_78 = Tstrata_types_Result_d45d6f07 { v: Arc::new(__nm_Tstrata_types_Result_d45d6f07::C0(t_76)) };
}
__nm_Tstrata_types_Result_79d3f3e4::C1(__f0) => {
let mut v_77: Arc<String>;
v_77 = __f0;
r_78 = Tstrata_types_Result_d45d6f07 { v: Arc::new(__nm_Tstrata_types_Result_d45d6f07::C1(v_77)) };
}
_ => {
__nm_trap();
}
}
}
r_80 = r_78;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
let mut v_79: Arc<String>;
v_79 = __f0;
r_80 = Tstrata_types_Result_d45d6f07 { v: Arc::new(__nm_Tstrata_types_Result_d45d6f07::C1(v_79)) };
}
_ => {
__nm_trap();
}
}
}
r_82 = r_80;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_81: Tstd_Tuple2_c93ae201;
v_81 = __f0;
r_82 = Tstrata_types_Result_d45d6f07 { v: Arc::new(__nm_Tstrata_types_Result_d45d6f07::C1(v_81.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_83 = r_82;
return r_83;
}

pub fn k_strata_kernel_json_de_types_Normalisatio_b07758c1(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_6e967904 {
let mut r_38: Tstrata_types_Result_6e967904;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_2: Arc<String>;
let mut x_3: Arc<String>;
let mut t_4: u8;
let mut r_9: Tstrata_types_Result_6e967904;
v_2 = __f0.clone();
x_3 = v_2;
t_4 = __nm_seq(&*{x_3.as_str()}, &*{"Nfc"});
if (t_4) != 0 {
r_9 = k_strata_kernel_json_de_types_Normalisatio_b07758c1_k2e3694e3();
} else {
let mut t_5: u8;
let mut r_8: Tstrata_types_Result_6e967904;
t_5 = __nm_seq(&*{x_3.as_str()}, &*{"Emoji"});
if (t_5) != 0 {
r_8 = k_strata_kernel_json_de_types_Normalisatio_b07758c1_k2e3b8fcd();
} else {
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
t_6 = __nm_cat(__nm_t8145eac8b439b158(), &*{x_3});
t_7 = __nm_cat(t_6, &*{"`, expected `Nfc` or `Emoji`"});
r_8 = Tstrata_types_Result_6e967904 { v: Arc::new(__nm_Tstrata_types_Result_6e967904::C1(t_7)) };
}
r_9 = r_8;
}
r_38 = r_9;
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_11: Tstd_Map_3e2222ea;
let mut t_12: Big;
let mut t_13: Big;
let mut t_14: u8;
let mut r_37: Tstrata_types_Result_6e967904;
v_11 = __f0.clone();
t_12 = k_std_map_size_a9803e75(v_11.clone());
t_13 = Big::S(1i64);
t_14 = __nm_beq(t_12, t_13);
if (t_14) != 0 {
let mut t_15: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_16: Big;
let mut t_17: Big;
let mut t_18: Tstd_Tuple2_10f8778a;
let mut t_19: u8;
let mut r_36: Tstrata_types_Result_6e967904;
t_15 = k_std_map_entries_cdcfb600(v_11);
t_16 = Big::S(0i64);
t_17 = __nm_bofu((((t_15.len() as u64)) as u128));
if (((__nm_blt(t_16.clone(), Big::S(0i64))) | (__nm_ble(t_17, t_16.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.Normalisation", &*{"array: out of bounds"});
} else {
}
t_18 = {t_15}[__nm_ix(((__nm_btos(t_16)) as u64))].clone();
t_19 = __nm_seq(&*{t_18.f_0.as_str()}, &*{"Nfc"});
if (t_19) != 0 {
let mut r_25: Tstrata_types_Result_6e967904;
{ let __nm_s = t_18.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_25 = k_strata_kernel_json_de_types_Normalisatio_b07758c1_k2e3694e3();
}
_ => {
r_25 = k_strata_kernel_json_de_invalid_0dd7ffd5_u(t_18.f_1, __nm_tdf174922d38a9e92());
}
}
}
r_36 = r_25;
} else {
let mut t_26: u8;
let mut r_35: Tstrata_types_Result_6e967904;
t_26 = __nm_seq(&*{t_18.f_0.as_str()}, &*{"Emoji"});
if (t_26) != 0 {
let mut r_32: Tstrata_types_Result_6e967904;
{ let __nm_s = t_18.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_32 = k_strata_kernel_json_de_types_Normalisatio_b07758c1_k2e3b8fcd();
}
_ => {
r_32 = k_strata_kernel_json_de_invalid_0dd7ffd5_u(t_18.f_1, __nm_tdf174922d38a9e92());
}
}
}
r_35 = r_32;
} else {
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
t_33 = __nm_cat(__nm_t8145eac8b439b158(), &*{t_18.f_0});
t_34 = __nm_cat(t_33, &*{"`, expected `Nfc` or `Emoji`"});
r_35 = Tstrata_types_Result_6e967904 { v: Arc::new(__nm_Tstrata_types_Result_6e967904::C1(t_34)) };
}
r_36 = r_35;
}
r_37 = r_36;
} else {
r_37 = k_strata_kernel_json_de_types_Normalisatio_b07758c1_k17440d2c();
}
r_38 = r_37;
}
_ => {
r_38 = k_strata_kernel_json_de_invalid_0dd7ffd5_u(a0, __nm_t433218495f2dcbde());
}
}
}
return r_38;
}

fn k_strata_kernel_json_de_types_Normalisatio_b07758c1_k17440d2c__nm_init() -> Tstrata_types_Result_6e967904 {
return Tstrata_types_Result_6e967904 { v: Arc::new(__nm_Tstrata_types_Result_6e967904::C1(__nm_tb0520e1a5a85dd8e())) };
}

pub fn k_strata_kernel_json_de_types_Normalisatio_b07758c1_k17440d2c() -> Tstrata_types_Result_6e967904 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_Normalisatio_b07758c1_k17440d2c, k_strata_kernel_json_de_types_Normalisatio_b07758c1_k17440d2c__nm_init)) }

fn k_strata_kernel_json_de_types_Normalisatio_b07758c1_k2e3694e3__nm_init() -> Tstrata_types_Result_6e967904 {
let mut t_0: Tstrata_types_Normalisation;
t_0 = __nm_c9ab0579caa95c46d();
return Tstrata_types_Result_6e967904 { v: Arc::new(__nm_Tstrata_types_Result_6e967904::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_Normalisatio_b07758c1_k2e3694e3() -> Tstrata_types_Result_6e967904 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_Normalisatio_b07758c1_k2e3694e3, k_strata_kernel_json_de_types_Normalisatio_b07758c1_k2e3694e3__nm_init)) }

fn k_strata_kernel_json_de_types_Normalisatio_b07758c1_k2e3b8fcd__nm_init() -> Tstrata_types_Result_6e967904 {
let mut t_0: Tstrata_types_Normalisation;
t_0 = __nm_c8bf1f73f799a5757();
return Tstrata_types_Result_6e967904 { v: Arc::new(__nm_Tstrata_types_Result_6e967904::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_Normalisatio_b07758c1_k2e3b8fcd() -> Tstrata_types_Result_6e967904 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_Normalisatio_b07758c1_k2e3b8fcd, k_strata_kernel_json_de_types_Normalisatio_b07758c1_k2e3b8fcd__nm_init)) }

pub fn k_strata_kernel_json_de_types_ObjectAction_cda21969(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_3ca6d467 {
let mut r_58: Tstrata_types_Result_3ca6d467;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_2: Arc<String>;
let mut x_3: Arc<String>;
let mut t_4: u8;
let mut r_13: Tstrata_types_Result_3ca6d467;
v_2 = __f0.clone();
x_3 = v_2;
t_4 = __nm_seq(&*{x_3.as_str()}, &*{"read"});
if (t_4) != 0 {
r_13 = k_strata_kernel_json_de_types_ObjectAction_cda21969_k00b376b7();
} else {
let mut t_5: u8;
let mut r_12: Tstrata_types_Result_3ca6d467;
t_5 = __nm_seq(&*{x_3.as_str()}, &*{"create"});
if (t_5) != 0 {
r_12 = k_strata_kernel_json_de_types_ObjectAction_cda21969_k1f2e3bf0();
} else {
let mut t_6: u8;
let mut r_11: Tstrata_types_Result_3ca6d467;
t_6 = __nm_seq(&*{x_3.as_str()}, &*{"update"});
if (t_6) != 0 {
r_11 = k_strata_kernel_json_de_types_ObjectAction_cda21969_kcbeda306();
} else {
let mut t_7: u8;
let mut r_10: Tstrata_types_Result_3ca6d467;
t_7 = __nm_seq(&*{x_3.as_str()}, &*{"delete"});
if (t_7) != 0 {
r_10 = k_strata_kernel_json_de_types_ObjectAction_cda21969_k9ebd2ed3();
} else {
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
t_8 = __nm_cat(__nm_t8145eac8b439b158(), &*{x_3});
t_9 = __nm_cat(t_8, &*{"`, expected one of `read`, `create`, `update`, `delete`"});
r_10 = Tstrata_types_Result_3ca6d467 { v: Arc::new(__nm_Tstrata_types_Result_3ca6d467::C1(t_9)) };
}
r_11 = r_10;
}
r_12 = r_11;
}
r_13 = r_12;
}
r_58 = r_13;
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_15: Tstd_Map_3e2222ea;
let mut t_16: Big;
let mut t_17: Big;
let mut t_18: u8;
let mut r_57: Tstrata_types_Result_3ca6d467;
v_15 = __f0.clone();
t_16 = k_std_map_size_a9803e75(v_15.clone());
t_17 = Big::S(1i64);
t_18 = __nm_beq(t_16, t_17);
if (t_18) != 0 {
let mut t_19: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_20: Big;
let mut t_21: Big;
let mut t_22: Tstd_Tuple2_10f8778a;
let mut t_23: u8;
let mut r_56: Tstrata_types_Result_3ca6d467;
t_19 = k_std_map_entries_cdcfb600(v_15);
t_20 = Big::S(0i64);
t_21 = __nm_bofu((((t_19.len() as u64)) as u128));
if (((__nm_blt(t_20.clone(), Big::S(0i64))) | (__nm_ble(t_21, t_20.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ObjectAction", &*{"array: out of bounds"});
} else {
}
t_22 = {t_19}[__nm_ix(((__nm_btos(t_20)) as u64))].clone();
t_23 = __nm_seq(&*{t_22.f_0.as_str()}, &*{"read"});
if (t_23) != 0 {
let mut r_29: Tstrata_types_Result_3ca6d467;
{ let __nm_s = t_22.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_29 = k_strata_kernel_json_de_types_ObjectAction_cda21969_k00b376b7();
}
_ => {
r_29 = k_strata_kernel_json_de_invalid_8f060556_u(t_22.f_1, __nm_tdf174922d38a9e92());
}
}
}
r_56 = r_29;
} else {
let mut t_30: u8;
let mut r_55: Tstrata_types_Result_3ca6d467;
t_30 = __nm_seq(&*{t_22.f_0.as_str()}, &*{"create"});
if (t_30) != 0 {
let mut r_36: Tstrata_types_Result_3ca6d467;
{ let __nm_s = t_22.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_36 = k_strata_kernel_json_de_types_ObjectAction_cda21969_k1f2e3bf0();
}
_ => {
r_36 = k_strata_kernel_json_de_invalid_8f060556_u(t_22.f_1, __nm_tdf174922d38a9e92());
}
}
}
r_55 = r_36;
} else {
let mut t_37: u8;
let mut r_54: Tstrata_types_Result_3ca6d467;
t_37 = __nm_seq(&*{t_22.f_0.as_str()}, &*{"update"});
if (t_37) != 0 {
let mut r_43: Tstrata_types_Result_3ca6d467;
{ let __nm_s = t_22.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_43 = k_strata_kernel_json_de_types_ObjectAction_cda21969_kcbeda306();
}
_ => {
r_43 = k_strata_kernel_json_de_invalid_8f060556_u(t_22.f_1, __nm_tdf174922d38a9e92());
}
}
}
r_54 = r_43;
} else {
let mut t_44: u8;
let mut r_53: Tstrata_types_Result_3ca6d467;
t_44 = __nm_seq(&*{t_22.f_0.as_str()}, &*{"delete"});
if (t_44) != 0 {
let mut r_50: Tstrata_types_Result_3ca6d467;
{ let __nm_s = t_22.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_50 = k_strata_kernel_json_de_types_ObjectAction_cda21969_k9ebd2ed3();
}
_ => {
r_50 = k_strata_kernel_json_de_invalid_8f060556_u(t_22.f_1, __nm_tdf174922d38a9e92());
}
}
}
r_53 = r_50;
} else {
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
t_51 = __nm_cat(__nm_t8145eac8b439b158(), &*{t_22.f_0});
t_52 = __nm_cat(t_51, &*{"`, expected one of `read`, `create`, `update`, `delete`"});
r_53 = Tstrata_types_Result_3ca6d467 { v: Arc::new(__nm_Tstrata_types_Result_3ca6d467::C1(t_52)) };
}
r_54 = r_53;
}
r_55 = r_54;
}
r_56 = r_55;
}
r_57 = r_56;
} else {
r_57 = k_strata_kernel_json_de_types_ObjectAction_cda21969_k56914f8a();
}
r_58 = r_57;
}
_ => {
r_58 = k_strata_kernel_json_de_invalid_8f060556_u(a0, __nm_t433218495f2dcbde());
}
}
}
return r_58;
}

fn k_strata_kernel_json_de_types_ObjectAction_cda21969_k00b376b7__nm_init() -> Tstrata_types_Result_3ca6d467 {
let mut t_0: Tstrata_types_ObjectAction;
t_0 = __nm_c8f332e4dc8f6f412();
return Tstrata_types_Result_3ca6d467 { v: Arc::new(__nm_Tstrata_types_Result_3ca6d467::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_ObjectAction_cda21969_k00b376b7() -> Tstrata_types_Result_3ca6d467 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_ObjectAction_cda21969_k00b376b7, k_strata_kernel_json_de_types_ObjectAction_cda21969_k00b376b7__nm_init)) }

fn k_strata_kernel_json_de_types_ObjectAction_cda21969_k1f2e3bf0__nm_init() -> Tstrata_types_Result_3ca6d467 {
let mut t_0: Tstrata_types_ObjectAction;
t_0 = __nm_c86fce3aa7dcab325();
return Tstrata_types_Result_3ca6d467 { v: Arc::new(__nm_Tstrata_types_Result_3ca6d467::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_ObjectAction_cda21969_k1f2e3bf0() -> Tstrata_types_Result_3ca6d467 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_ObjectAction_cda21969_k1f2e3bf0, k_strata_kernel_json_de_types_ObjectAction_cda21969_k1f2e3bf0__nm_init)) }

fn k_strata_kernel_json_de_types_ObjectAction_cda21969_k56914f8a__nm_init() -> Tstrata_types_Result_3ca6d467 {
return Tstrata_types_Result_3ca6d467 { v: Arc::new(__nm_Tstrata_types_Result_3ca6d467::C1(__nm_tb0520e1a5a85dd8e())) };
}

pub fn k_strata_kernel_json_de_types_ObjectAction_cda21969_k56914f8a() -> Tstrata_types_Result_3ca6d467 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_ObjectAction_cda21969_k56914f8a, k_strata_kernel_json_de_types_ObjectAction_cda21969_k56914f8a__nm_init)) }

fn k_strata_kernel_json_de_types_ObjectAction_cda21969_k9ebd2ed3__nm_init() -> Tstrata_types_Result_3ca6d467 {
let mut t_0: Tstrata_types_ObjectAction;
t_0 = __nm_c95badf89945451fb();
return Tstrata_types_Result_3ca6d467 { v: Arc::new(__nm_Tstrata_types_Result_3ca6d467::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_ObjectAction_cda21969_k9ebd2ed3() -> Tstrata_types_Result_3ca6d467 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_ObjectAction_cda21969_k9ebd2ed3, k_strata_kernel_json_de_types_ObjectAction_cda21969_k9ebd2ed3__nm_init)) }

fn k_strata_kernel_json_de_types_ObjectAction_cda21969_kcbeda306__nm_init() -> Tstrata_types_Result_3ca6d467 {
let mut t_0: Tstrata_types_ObjectAction;
t_0 = __nm_cc120bd7a76ac76d9();
return Tstrata_types_Result_3ca6d467 { v: Arc::new(__nm_Tstrata_types_Result_3ca6d467::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_ObjectAction_cda21969_kcbeda306() -> Tstrata_types_Result_3ca6d467 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_ObjectAction_cda21969_kcbeda306, k_strata_kernel_json_de_types_ObjectAction_cda21969_kcbeda306__nm_init)) }

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_e536e12a {
let mut r_379: Tstrata_types_Result_e536e12a;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_3: Arc<Vec<Tstrata_types_Json>>;
v_3 = __f0.clone();
r_379 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o0(v_3);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_144: Tstd_Map_3e2222ea;
v_144 = __f0.clone();
r_379 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o6(v_144);
}
_ => {
r_379 = k_strata_kernel_json_de_invalid_cd234c44_u(a0, __nm_tca7f3c9578f6ffac());
}
}
}
return r_379;
}

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k053ffb65__nm_init() -> Tstrata_types_Result_25655588 {
return Tstrata_types_Result_25655588 { v: Arc::new(__nm_Tstrata_types_Result_25655588::C1(__nm_t5aa4e50f893dd779())) };
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k053ffb65() -> Tstrata_types_Result_25655588 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k053ffb65, k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k053ffb65__nm_init)) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k0e6c5f12__nm_init() -> Tstrata_types_Result_6cc3b16c {
let mut t_0: Tstd_Option_c9be13ba;
t_0 = __nm_c6094e009b66e3134();
return Tstrata_types_Result_6cc3b16c { v: Arc::new(__nm_Tstrata_types_Result_6cc3b16c::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k0e6c5f12() -> Tstrata_types_Result_6cc3b16c { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k0e6c5f12, k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k0e6c5f12__nm_init)) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k14430a48__nm_init() -> Tstrata_types_Result_a483b3ec {
let mut t_0: Tstd_Option_477ee66a;
t_0 = __nm_caf90eeb759642e4c();
return Tstrata_types_Result_a483b3ec { v: Arc::new(__nm_Tstrata_types_Result_a483b3ec::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k14430a48() -> Tstrata_types_Result_a483b3ec { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k14430a48, k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k14430a48__nm_init)) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k15d56161__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k15d56161() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k15d56161, k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k15d56161__nm_init)) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k1e54398e__nm_init() -> Tstrata_types_Result_de5dc58e {
return Tstrata_types_Result_de5dc58e { v: Arc::new(__nm_Tstrata_types_Result_de5dc58e::C1(__nm_t7c1bc74605ff0822())) };
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k1e54398e() -> Tstrata_types_Result_de5dc58e { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k1e54398e, k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k1e54398e__nm_init)) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k273dd4e3__nm_init() -> Tstrata_types_Result_b0cdcc13 {
let mut t_0: Tstd_Option_a1c65d1b;
t_0 = __nm_c47aed6b0e14f986c();
return Tstrata_types_Result_b0cdcc13 { v: Arc::new(__nm_Tstrata_types_Result_b0cdcc13::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k273dd4e3() -> Tstrata_types_Result_b0cdcc13 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k273dd4e3, k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k273dd4e3__nm_init)) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k3a8f768c__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(__nm_tbe481a2123173c0e())) };
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k3a8f768c() -> Tstrata_types_Result_bf59562b { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k3a8f768c, k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k3a8f768c__nm_init)) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k5dd09834__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(__nm_td8b5d4beaed4cdb4())) };
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k5dd09834() -> Tstrata_types_Result_bf59562b { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k5dd09834, k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k5dd09834__nm_init)) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k61fbd9ea__nm_init() -> Tstrata_types_Result_b458f903 {
return Tstrata_types_Result_b458f903 { v: Arc::new(__nm_Tstrata_types_Result_b458f903::C1(__nm_tc7767cca0977c447())) };
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k61fbd9ea() -> Tstrata_types_Result_b458f903 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k61fbd9ea, k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k61fbd9ea__nm_init)) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k676809c8__nm_init() -> Tstrata_types_Result_af4f4cf7 {
let mut t_0: Tstd_Option_e79a6ca2;
t_0 = __nm_ca93feb11bc843c24();
return Tstrata_types_Result_af4f4cf7 { v: Arc::new(__nm_Tstrata_types_Result_af4f4cf7::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k676809c8() -> Tstrata_types_Result_af4f4cf7 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k676809c8, k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k676809c8__nm_init)) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_ka1f6bef1__nm_init() -> Tstrata_types_Result_de5dc58e {
return Tstrata_types_Result_de5dc58e { v: Arc::new(__nm_Tstrata_types_Result_de5dc58e::C1(__nm_t6fdf35465648789f())) };
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_ka1f6bef1() -> Tstrata_types_Result_de5dc58e { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_ka1f6bef1, k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_ka1f6bef1__nm_init)) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_ka2dc196c__nm_init() -> Tstrata_types_Result_b458f903 {
return Tstrata_types_Result_b458f903 { v: Arc::new(__nm_Tstrata_types_Result_b458f903::C1(__nm_t920a34e93082b25b())) };
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_ka2dc196c() -> Tstrata_types_Result_b458f903 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_ka2dc196c, k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_ka2dc196c__nm_init)) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kc812eb32__nm_init() -> Tstrata_types_Result_ea449559 {
let mut t_0: Tstd_Option_eb5e3c8e;
t_0 = __nm_c55222d24c48abbd7();
return Tstrata_types_Result_ea449559 { v: Arc::new(__nm_Tstrata_types_Result_ea449559::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kc812eb32() -> Tstrata_types_Result_ea449559 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kc812eb32, k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kc812eb32__nm_init)) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kce5b5d0a__nm_init() -> Tstrata_types_Result_af9d5fe1 {
let mut t_0: Tstd_Option_e67dac91;
t_0 = __nm_c7d08040f59e2978b();
return Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kce5b5d0a() -> Tstrata_types_Result_af9d5fe1 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kce5b5d0a, k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kce5b5d0a__nm_init)) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kf347c4ce__nm_init() -> Tstrata_types_Result_25655588 {
return Tstrata_types_Result_25655588 { v: Arc::new(__nm_Tstrata_types_Result_25655588::C1(__nm_t49c81d6c346699af())) };
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kf347c4ce() -> Tstrata_types_Result_25655588 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kf347c4ce, k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kf347c4ce__nm_init)) }

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o0(mut v_3: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_e536e12a {
let mut x_4: Big;
let mut t_5: Big;
let mut t_6: u8;
let mut r_10: Tstrata_types_Result_b458f903;
let mut x_11: Tstrata_types_Result_b458f903;
let mut r_143: Tstrata_types_Result_e536e12a;
let mut r_379: Tstrata_types_Result_e536e12a;
x_4 = __nm_bofu((((v_3.len() as u64)) as u128));
t_5 = Big::S(0i64);
t_6 = __nm_blt(t_5, x_4.clone());
if (t_6) != 0 {
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: Tstrata_types_Json;
t_7 = Big::S(0i64);
t_8 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_7.clone(), Big::S(0i64))) | (__nm_ble(t_8, t_7.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ObjectTypeDef", &*{"array: out of bounds"});
} else {
}
t_9 = v_3[__nm_ix(((__nm_btos(t_7)) as u64))].clone();
r_10 = k_strata_kernel_json_de_types_ObjectTypeId_8f337c83(t_9);
} else {
r_10 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_ka2dc196c();
}
x_11 = r_10;
{ let __nm_s = x_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
let mut v_12: Tstrata_types_ObjectTypeId;
v_12 = __f0;
r_143 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o1(x_4, v_3, v_12);
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_142: Arc<String>;
v_142 = __f0;
r_143 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(v_142)) };
}
_ => {
__nm_trap();
}
}
}
r_379 = r_143;
return r_379;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o1(mut x_4: Big, mut v_3: Arc<Vec<Tstrata_types_Json>>, mut v_12: Tstrata_types_ObjectTypeId) -> Tstrata_types_Result_e536e12a {
let mut t_13: Big;
let mut t_14: u8;
let mut r_18: Tstrata_types_Result_bf59562b;
let mut x_19: Tstrata_types_Result_bf59562b;
let mut r_141: Tstrata_types_Result_e536e12a;
let mut r_143: Tstrata_types_Result_e536e12a;
t_13 = Big::S(1i64);
t_14 = __nm_blt(t_13, x_4.clone());
if (t_14) != 0 {
let mut t_15: Big;
let mut t_16: Big;
let mut t_17: Tstrata_types_Json;
t_15 = Big::S(1i64);
t_16 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_15.clone(), Big::S(0i64))) | (__nm_ble(t_16, t_15.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ObjectTypeDef", &*{"array: out of bounds"});
} else {
}
t_17 = v_3[__nm_ix(((__nm_btos(t_15)) as u64))].clone();
r_18 = k_strata_kernel_json_de_str_172dcb3a(t_17);
} else {
r_18 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k3a8f768c();
}
x_19 = r_18;
{ let __nm_s = x_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_20: Arc<String>;
v_20 = __f0;
r_141 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o2(x_4, v_3, v_12, v_20);
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_140: Arc<String>;
v_140 = __f0;
r_141 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(v_140)) };
}
_ => {
__nm_trap();
}
}
}
r_143 = r_141;
return r_143;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o10(mut v_179: Tstrata_types_Json) -> Tstd_Option_594e27df {
let mut t_180: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fdc6c61e>;
let mut t_181: Tstrata_types_Result_a483b3ec;
let mut r_182: Tstd_Option_594e27df;
t_180 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fdc6c61e { k_strata_kernel_json_de_types_RetentionRul_ab04170a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fdc6c61e>) };
t_181 = k_strata_kernel_json_de_option_93727324_u(t_180, v_179);
r_182 = Tstd_Option_594e27df { v: Arc::new(__nm_Tstd_Option_594e27df::C1(t_181)) };
return r_182;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o11(mut v_186: Tstrata_types_Json) -> Tstd_Option_3db387e1 {
let mut t_187: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_adbf4d23>;
let mut t_188: Tstrata_types_Result_af4f4cf7;
let mut r_189: Tstd_Option_3db387e1;
t_187 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_adbf4d23 { k_strata_kernel_json_de_types_PublicationD_f9560b7c(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_adbf4d23>) };
t_188 = k_strata_kernel_json_de_option_d97fc9b4_u(t_187, v_186);
r_189 = Tstd_Option_3db387e1 { v: Arc::new(__nm_Tstd_Option_3db387e1::C1(t_188)) };
return r_189;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o12(mut v_193: Tstrata_types_Json) -> Tstd_Option_cd06b2a2 {
let mut t_194: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_195: Tstrata_types_Result_af9d5fe1;
let mut r_196: Tstd_Option_cd06b2a2;
t_194 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_195 = k_strata_kernel_json_de_option_4b37a427_u(t_194, v_193);
r_196 = Tstd_Option_cd06b2a2 { v: Arc::new(__nm_Tstd_Option_cd06b2a2::C1(t_195)) };
return r_196;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o13(mut v_200: Tstrata_types_Json) -> Tstd_Option_cd06b2a2 {
let mut t_201: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_202: Tstrata_types_Result_af9d5fe1;
let mut r_203: Tstd_Option_cd06b2a2;
t_201 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_202 = k_strata_kernel_json_de_option_4b37a427_u(t_201, v_200);
r_203 = Tstd_Option_cd06b2a2 { v: Arc::new(__nm_Tstd_Option_cd06b2a2::C1(t_202)) };
return r_203;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o14(mut v_207: Tstrata_types_Json) -> Tstd_Option_74cdfe84 {
let mut t_208: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>;
let mut t_209: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_0b3adb3f>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_73085862>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_2e8e7d00>>>;
let mut t_210: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_0b3adb3f>;
let mut t_211: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_0b3adb3f>;
let mut t_212: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_73085862>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_2e8e7d00>>;
let mut t_213: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_73085862>;
let mut t_214: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_2e8e7d00>;
let mut t_215: Tstrata_types_Result_6cc3b16c;
let mut r_216: Tstd_Option_74cdfe84;
t_208 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_209 = k_strata_kernel_json_de_map_d59d9a25(t_208);
t_210 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_0b3adb3f { k_strata_kernel_json_de_types_ConstraintId_3c4020f7(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_0b3adb3f>) };
t_211 = k_strata_kernel_json_de_key_535794a0(t_210);
t_212 = (&*(t_209))(t_211);
t_213 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_73085862 { k_strata_kernel_json_de_types_UniqueDef_8dfeedbf(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_73085862>) };
t_214 = (&*(t_212))(t_213);
t_215 = k_strata_kernel_json_de_option_d6966209_u(t_214, v_207);
r_216 = Tstd_Option_74cdfe84 { v: Arc::new(__nm_Tstd_Option_74cdfe84::C1(t_215)) };
return r_216;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o15(mut v_220: Tstrata_types_Json) -> Tstd_Option_bc173aa9 {
let mut t_221: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_222: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_45087c4d>;
let mut t_223: Tstrata_types_Result_b0cdcc13;
let mut r_224: Tstd_Option_bc173aa9;
t_221 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_222 = k_strata_kernel_json_de_array_3951d5c8(t_221);
t_223 = k_strata_kernel_json_de_option_e28a71b2_u(t_222, v_220);
r_224 = Tstd_Option_bc173aa9 { v: Arc::new(__nm_Tstd_Option_bc173aa9::C1(t_223)) };
return r_224;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o16(mut v_228: Tstrata_types_Json) -> Tstd_Option_08822b34 {
let mut t_229: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f41683d1>;
let mut t_230: Tstrata_types_Result_ea449559;
let mut r_231: Tstd_Option_08822b34;
t_229 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_f41683d1 { k_strata_kernel_json_de_bool_96e37f39(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f41683d1>) };
t_230 = k_strata_kernel_json_de_option_7fa39452_u(t_229, v_228);
r_231 = Tstd_Option_08822b34 { v: Arc::new(__nm_Tstd_Option_08822b34::C1(t_230)) };
return r_231;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o17(mut v_234: Tstrata_types_Result_b458f903, mut x_233: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_238: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_239: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_234;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
r_238 = x_233;
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_236: Arc<String>;
let mut t_237: Tstd_Tuple2_c93ae201;
v_236 = __f0;
t_237 = Tstd_Tuple2_c93ae201 { f_0: __nm_tfde4253a55b7c4de(), f_1: v_236 };
r_238 = { let mut __t = x_233; let __v = t_237; __nm_push("strata.kernel.json.de.types.ObjectTypeDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_239 = r_238;
return r_239;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o18(mut v_241: Tstrata_types_Result_bf59562b, mut x_240: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_245: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_246: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_241;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_245 = x_240;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_243: Arc<String>;
let mut t_244: Tstd_Tuple2_c93ae201;
v_243 = __f0;
t_244 = Tstd_Tuple2_c93ae201 { f_0: __nm_t3f7e4ecaad55dada(), f_1: v_243 };
r_245 = { let mut __t = x_240; let __v = t_244; __nm_push("strata.kernel.json.de.types.ObjectTypeDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_246 = r_245;
return r_246;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o19(mut v_248: Tstrata_types_Result_25655588, mut x_247: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_252: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_253: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_248;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_25655588::C0(__f0) => {
r_252 = x_247;
}
__nm_Tstrata_types_Result_25655588::C1(__f0) => {
let mut v_250: Arc<String>;
let mut t_251: Tstd_Tuple2_c93ae201;
v_250 = __f0;
t_251 = Tstd_Tuple2_c93ae201 { f_0: __nm_tfb57c70901b14bad(), f_1: v_250 };
r_252 = { let mut __t = x_247; let __v = t_251; __nm_push("strata.kernel.json.de.types.ObjectTypeDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_253 = r_252;
return r_253;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o2(mut x_4: Big, mut v_3: Arc<Vec<Tstrata_types_Json>>, mut v_12: Tstrata_types_ObjectTypeId, mut v_20: Arc<String>) -> Tstrata_types_Result_e536e12a {
let mut t_21: Big;
let mut t_22: u8;
let mut r_30: Tstrata_types_Result_25655588;
let mut x_31: Tstrata_types_Result_25655588;
let mut r_139: Tstrata_types_Result_e536e12a;
let mut r_141: Tstrata_types_Result_e536e12a;
t_21 = Big::S(2i64);
t_22 = __nm_blt(t_21, x_4.clone());
if (t_22) != 0 {
let mut t_23: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_24: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_25: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_fda84735>;
let mut t_26: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_b40d4cc9>;
let mut t_27: Big;
let mut t_28: Big;
let mut t_29: Tstrata_types_Json;
t_23 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_24 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_25 = k_strata_kernel_json_de_key_10c22a05(t_24);
t_26 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_b40d4cc9 { k_strata_kernel_json_de_types_FieldDef_b629df55(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_b40d4cc9>) };
t_27 = Big::S(2i64);
t_28 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_27.clone(), Big::S(0i64))) | (__nm_ble(t_28, t_27.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ObjectTypeDef", &*{"array: out of bounds"});
} else {
}
t_29 = v_3[__nm_ix(((__nm_btos(t_27)) as u64))].clone();
r_30 = k_strata_kernel_json_de_map_87a22831_u(t_23, t_25, t_26, t_29);
} else {
r_30 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k053ffb65();
}
x_31 = r_30;
{ let __nm_s = x_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_25655588::C0(__f0) => {
let mut v_32: Tstd_Map_32c06dab;
v_32 = __f0;
r_139 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o3(x_4, v_3, v_12, v_20, v_32);
}
__nm_Tstrata_types_Result_25655588::C1(__f0) => {
let mut v_138: Arc<String>;
v_138 = __f0;
r_139 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(v_138)) };
}
_ => {
__nm_trap();
}
}
}
r_141 = r_139;
return r_141;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o20(mut v_255: Tstrata_types_Result_de5dc58e, mut x_254: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_259: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_260: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_255;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_de5dc58e::C0(__f0) => {
r_259 = x_254;
}
__nm_Tstrata_types_Result_de5dc58e::C1(__f0) => {
let mut v_257: Arc<String>;
let mut t_258: Tstd_Tuple2_c93ae201;
v_257 = __f0;
t_258 = Tstd_Tuple2_c93ae201 { f_0: __nm_tb76ab85461c70eb3(), f_1: v_257 };
r_259 = { let mut __t = x_254; let __v = t_258; __nm_push("strata.kernel.json.de.types.ObjectTypeDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_260 = r_259;
return r_260;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o21(mut v_262: Tstrata_types_Result_a483b3ec, mut x_261: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_266: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_267: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_262;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a483b3ec::C0(__f0) => {
r_266 = x_261;
}
__nm_Tstrata_types_Result_a483b3ec::C1(__f0) => {
let mut v_264: Arc<String>;
let mut t_265: Tstd_Tuple2_c93ae201;
v_264 = __f0;
t_265 = Tstd_Tuple2_c93ae201 { f_0: __nm_t98f066b43256ae37(), f_1: v_264 };
r_266 = { let mut __t = x_261; let __v = t_265; __nm_push("strata.kernel.json.de.types.ObjectTypeDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_267 = r_266;
return r_267;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o22(mut v_269: Tstrata_types_Result_af4f4cf7, mut x_268: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_273: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_274: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_269;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af4f4cf7::C0(__f0) => {
r_273 = x_268;
}
__nm_Tstrata_types_Result_af4f4cf7::C1(__f0) => {
let mut v_271: Arc<String>;
let mut t_272: Tstd_Tuple2_c93ae201;
v_271 = __f0;
t_272 = Tstd_Tuple2_c93ae201 { f_0: __nm_tec5dfbde852a1a84(), f_1: v_271 };
r_273 = { let mut __t = x_268; let __v = t_272; __nm_push("strata.kernel.json.de.types.ObjectTypeDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_274 = r_273;
return r_274;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o23(mut v_276: Tstrata_types_Result_af9d5fe1, mut x_275: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_280: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_281: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_276;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
r_280 = x_275;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_278: Arc<String>;
let mut t_279: Tstd_Tuple2_c93ae201;
v_278 = __f0;
t_279 = Tstd_Tuple2_c93ae201 { f_0: __nm_tff7f782984de6f2c(), f_1: v_278 };
r_280 = { let mut __t = x_275; let __v = t_279; __nm_push("strata.kernel.json.de.types.ObjectTypeDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_281 = r_280;
return r_281;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o24(mut v_283: Tstrata_types_Result_af9d5fe1, mut x_282: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_287: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_288: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_283;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
r_287 = x_282;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_285: Arc<String>;
let mut t_286: Tstd_Tuple2_c93ae201;
v_285 = __f0;
t_286 = Tstd_Tuple2_c93ae201 { f_0: __nm_tf74b34e4b009b46a(), f_1: v_285 };
r_287 = { let mut __t = x_282; let __v = t_286; __nm_push("strata.kernel.json.de.types.ObjectTypeDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_288 = r_287;
return r_288;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o25(mut v_290: Tstrata_types_Result_6cc3b16c, mut x_289: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_294: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_295: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_290;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6cc3b16c::C0(__f0) => {
r_294 = x_289;
}
__nm_Tstrata_types_Result_6cc3b16c::C1(__f0) => {
let mut v_292: Arc<String>;
let mut t_293: Tstd_Tuple2_c93ae201;
v_292 = __f0;
t_293 = Tstd_Tuple2_c93ae201 { f_0: __nm_ta60ad34fac54a77b(), f_1: v_292 };
r_294 = { let mut __t = x_289; let __v = t_293; __nm_push("strata.kernel.json.de.types.ObjectTypeDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_295 = r_294;
return r_295;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o26(mut v_297: Tstrata_types_Result_b0cdcc13, mut x_296: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_301: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_302: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_297;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b0cdcc13::C0(__f0) => {
r_301 = x_296;
}
__nm_Tstrata_types_Result_b0cdcc13::C1(__f0) => {
let mut v_299: Arc<String>;
let mut t_300: Tstd_Tuple2_c93ae201;
v_299 = __f0;
t_300 = Tstd_Tuple2_c93ae201 { f_0: __nm_t8632ec57579142db(), f_1: v_299 };
r_301 = { let mut __t = x_296; let __v = t_300; __nm_push("strata.kernel.json.de.types.ObjectTypeDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_302 = r_301;
return r_302;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o27(mut v_304: Tstrata_types_Result_ea449559, mut x_303: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_308: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_309: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_304;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ea449559::C0(__f0) => {
r_308 = x_303;
}
__nm_Tstrata_types_Result_ea449559::C1(__f0) => {
let mut v_306: Arc<String>;
let mut t_307: Tstd_Tuple2_c93ae201;
v_306 = __f0;
t_307 = Tstd_Tuple2_c93ae201 { f_0: __nm_t54e5a82a5d63fe54(), f_1: v_306 };
r_308 = { let mut __t = x_303; let __v = t_307; __nm_push("strata.kernel.json.de.types.ObjectTypeDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_309 = r_308;
return r_309;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o28(mut t_313: Tstd_Tuple2_c93ae201, mut v_317: Tstd_Tuple2_c93ae201, mut t_312: Tstd_Option_28373926) -> Tstd_Option_28373926 {
let mut t_318: u8;
let mut r_319: Tstd_Option_28373926;
let mut r_320: Tstd_Option_28373926;
t_318 = __nm_slt(&*{t_313.f_0.as_str()}, &*{v_317.f_0});
if (t_318) != 0 {
r_319 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_313)) };
} else {
r_319 = t_312;
}
r_320 = r_319;
return r_320;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o3(mut x_4: Big, mut v_3: Arc<Vec<Tstrata_types_Json>>, mut v_12: Tstrata_types_ObjectTypeId, mut v_20: Arc<String>, mut v_32: Tstd_Map_32c06dab) -> Tstrata_types_Result_e536e12a {
let mut t_33: Big;
let mut t_34: u8;
let mut r_42: Tstrata_types_Result_de5dc58e;
let mut x_43: Tstrata_types_Result_de5dc58e;
let mut r_137: Tstrata_types_Result_e536e12a;
let mut r_139: Tstrata_types_Result_e536e12a;
t_33 = Big::S(3i64);
t_34 = __nm_blt(t_33, x_4.clone());
if (t_34) != 0 {
let mut t_35: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>;
let mut t_36: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_0b3adb3f>;
let mut t_37: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_0b3adb3f>;
let mut t_38: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_aa535bda>;
let mut t_39: Big;
let mut t_40: Big;
let mut t_41: Tstrata_types_Json;
t_35 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_36 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_0b3adb3f { k_strata_kernel_json_de_types_ConstraintId_3c4020f7(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_0b3adb3f>) };
t_37 = k_strata_kernel_json_de_key_535794a0(t_36);
t_38 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_aa535bda { k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_aa535bda>) };
t_39 = Big::S(3i64);
t_40 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_39.clone(), Big::S(0i64))) | (__nm_ble(t_40, t_39.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ObjectTypeDef", &*{"array: out of bounds"});
} else {
}
t_41 = v_3[__nm_ix(((__nm_btos(t_39)) as u64))].clone();
r_42 = k_strata_kernel_json_de_map_17919535_u(t_35, t_37, t_38, t_41);
} else {
r_42 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k1e54398e();
}
x_43 = r_42;
{ let __nm_s = x_43;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_de5dc58e::C0(__f0) => {
let mut v_44: Tstd_Map_59763ed2;
v_44 = __f0;
r_137 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o4(x_4, v_3, v_12, v_20, v_32, v_44);
}
__nm_Tstrata_types_Result_de5dc58e::C1(__f0) => {
let mut v_136: Arc<String>;
v_136 = __f0;
r_137 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(v_136)) };
}
_ => {
__nm_trap();
}
}
}
r_139 = r_137;
return r_139;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o4(mut x_4: Big, mut v_3: Arc<Vec<Tstrata_types_Json>>, mut v_12: Tstrata_types_ObjectTypeId, mut v_20: Arc<String>, mut v_32: Tstd_Map_32c06dab, mut v_44: Tstd_Map_59763ed2) -> Tstrata_types_Result_e536e12a {
let mut t_45: Big;
let mut t_46: u8;
let mut r_51: Tstrata_types_Result_a483b3ec;
let mut x_52: Tstrata_types_Result_a483b3ec;
let mut r_135: Tstrata_types_Result_e536e12a;
let mut r_137: Tstrata_types_Result_e536e12a;
t_45 = Big::S(4i64);
t_46 = __nm_blt(t_45, x_4.clone());
if (t_46) != 0 {
let mut t_47: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fdc6c61e>;
let mut t_48: Big;
let mut t_49: Big;
let mut t_50: Tstrata_types_Json;
t_47 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fdc6c61e { k_strata_kernel_json_de_types_RetentionRul_ab04170a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fdc6c61e>) };
t_48 = Big::S(4i64);
t_49 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_48.clone(), Big::S(0i64))) | (__nm_ble(t_49, t_48.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ObjectTypeDef", &*{"array: out of bounds"});
} else {
}
t_50 = v_3[__nm_ix(((__nm_btos(t_48)) as u64))].clone();
r_51 = k_strata_kernel_json_de_option_93727324_u(t_47, t_50);
} else {
r_51 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k14430a48();
}
x_52 = r_51;
{ let __nm_s = x_52;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a483b3ec::C0(__f0) => {
let mut v_53: Tstd_Option_477ee66a;
v_53 = __f0;
r_135 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o5(x_4, v_3, v_12, v_20, v_32, v_44, v_53);
}
__nm_Tstrata_types_Result_a483b3ec::C1(__f0) => {
let mut v_134: Arc<String>;
v_134 = __f0;
r_135 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(v_134)) };
}
_ => {
__nm_trap();
}
}
}
r_137 = r_135;
return r_137;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o5(mut x_4: Big, mut v_3: Arc<Vec<Tstrata_types_Json>>, mut v_12: Tstrata_types_ObjectTypeId, mut v_20: Arc<String>, mut v_32: Tstd_Map_32c06dab, mut v_44: Tstd_Map_59763ed2, mut v_53: Tstd_Option_477ee66a) -> Tstrata_types_Result_e536e12a {
let mut t_54: Big;
let mut t_55: u8;
let mut r_60: Tstrata_types_Result_af4f4cf7;
let mut x_61: Tstrata_types_Result_af4f4cf7;
let mut r_133: Tstrata_types_Result_e536e12a;
let mut r_135: Tstrata_types_Result_e536e12a;
t_54 = Big::S(5i64);
t_55 = __nm_blt(t_54, x_4.clone());
if (t_55) != 0 {
let mut t_56: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_adbf4d23>;
let mut t_57: Big;
let mut t_58: Big;
let mut t_59: Tstrata_types_Json;
t_56 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_adbf4d23 { k_strata_kernel_json_de_types_PublicationD_f9560b7c(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_adbf4d23>) };
t_57 = Big::S(5i64);
t_58 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_57.clone(), Big::S(0i64))) | (__nm_ble(t_58, t_57.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ObjectTypeDef", &*{"array: out of bounds"});
} else {
}
t_59 = v_3[__nm_ix(((__nm_btos(t_57)) as u64))].clone();
r_60 = k_strata_kernel_json_de_option_d97fc9b4_u(t_56, t_59);
} else {
r_60 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k676809c8();
}
x_61 = r_60;
{ let __nm_s = x_61;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af4f4cf7::C0(__f0) => {
let mut v_62: Tstd_Option_e79a6ca2;
let mut t_63: Big;
let mut t_64: u8;
let mut r_69: Tstrata_types_Result_af9d5fe1;
let mut x_70: Tstrata_types_Result_af9d5fe1;
let mut r_131: Tstrata_types_Result_e536e12a;
v_62 = __f0;
t_63 = Big::S(6i64);
t_64 = __nm_blt(t_63, x_4.clone());
if (t_64) != 0 {
let mut t_65: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_66: Big;
let mut t_67: Big;
let mut t_68: Tstrata_types_Json;
t_65 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_66 = Big::S(6i64);
t_67 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_66.clone(), Big::S(0i64))) | (__nm_ble(t_67, t_66.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ObjectTypeDef", &*{"array: out of bounds"});
} else {
}
t_68 = v_3[__nm_ix(((__nm_btos(t_66)) as u64))].clone();
r_69 = k_strata_kernel_json_de_option_4b37a427_u(t_65, t_68);
} else {
r_69 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kce5b5d0a();
}
x_70 = r_69;
{ let __nm_s = x_70;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
let mut v_71: Tstd_Option_e67dac91;
let mut t_72: Big;
let mut t_73: u8;
let mut r_78: Tstrata_types_Result_af9d5fe1;
let mut x_79: Tstrata_types_Result_af9d5fe1;
let mut r_129: Tstrata_types_Result_e536e12a;
v_71 = __f0;
t_72 = Big::S(7i64);
t_73 = __nm_blt(t_72, x_4.clone());
if (t_73) != 0 {
let mut t_74: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_75: Big;
let mut t_76: Big;
let mut t_77: Tstrata_types_Json;
t_74 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_75 = Big::S(7i64);
t_76 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_75.clone(), Big::S(0i64))) | (__nm_ble(t_76, t_75.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ObjectTypeDef", &*{"array: out of bounds"});
} else {
}
t_77 = v_3[__nm_ix(((__nm_btos(t_75)) as u64))].clone();
r_78 = k_strata_kernel_json_de_option_4b37a427_u(t_74, t_77);
} else {
r_78 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kce5b5d0a();
}
x_79 = r_78;
{ let __nm_s = x_79;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
let mut v_80: Tstd_Option_e67dac91;
let mut t_81: Big;
let mut t_82: u8;
let mut r_93: Tstrata_types_Result_6cc3b16c;
let mut x_94: Tstrata_types_Result_6cc3b16c;
let mut r_127: Tstrata_types_Result_e536e12a;
v_80 = __f0;
t_81 = Big::S(8i64);
t_82 = __nm_blt(t_81, x_4.clone());
if (t_82) != 0 {
let mut t_83: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>;
let mut t_84: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_0b3adb3f>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_73085862>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_2e8e7d00>>>;
let mut t_85: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_0b3adb3f>;
let mut t_86: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_0b3adb3f>;
let mut t_87: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_73085862>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_2e8e7d00>>;
let mut t_88: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_73085862>;
let mut t_89: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_2e8e7d00>;
let mut t_90: Big;
let mut t_91: Big;
let mut t_92: Tstrata_types_Json;
t_83 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_84 = k_strata_kernel_json_de_map_d59d9a25(t_83);
t_85 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_0b3adb3f { k_strata_kernel_json_de_types_ConstraintId_3c4020f7(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_0b3adb3f>) };
t_86 = k_strata_kernel_json_de_key_535794a0(t_85);
t_87 = (&*(t_84))(t_86);
t_88 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_73085862 { k_strata_kernel_json_de_types_UniqueDef_8dfeedbf(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_73085862>) };
t_89 = (&*(t_87))(t_88);
t_90 = Big::S(8i64);
t_91 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_90.clone(), Big::S(0i64))) | (__nm_ble(t_91, t_90.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ObjectTypeDef", &*{"array: out of bounds"});
} else {
}
t_92 = v_3[__nm_ix(((__nm_btos(t_90)) as u64))].clone();
r_93 = k_strata_kernel_json_de_option_d6966209_u(t_89, t_92);
} else {
r_93 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k0e6c5f12();
}
x_94 = r_93;
{ let __nm_s = x_94;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6cc3b16c::C0(__f0) => {
let mut v_95: Tstd_Option_c9be13ba;
let mut t_96: Big;
let mut t_97: u8;
let mut r_103: Tstrata_types_Result_b0cdcc13;
let mut x_104: Tstrata_types_Result_b0cdcc13;
let mut r_125: Tstrata_types_Result_e536e12a;
v_95 = __f0;
t_96 = Big::S(9i64);
t_97 = __nm_blt(t_96, x_4.clone());
if (t_97) != 0 {
let mut t_98: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_99: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_45087c4d>;
let mut t_100: Big;
let mut t_101: Big;
let mut t_102: Tstrata_types_Json;
t_98 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_99 = k_strata_kernel_json_de_array_3951d5c8(t_98);
t_100 = Big::S(9i64);
t_101 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_100.clone(), Big::S(0i64))) | (__nm_ble(t_101, t_100.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ObjectTypeDef", &*{"array: out of bounds"});
} else {
}
t_102 = v_3[__nm_ix(((__nm_btos(t_100)) as u64))].clone();
r_103 = k_strata_kernel_json_de_option_e28a71b2_u(t_99, t_102);
} else {
r_103 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k273dd4e3();
}
x_104 = r_103;
{ let __nm_s = x_104;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b0cdcc13::C0(__f0) => {
let mut v_105: Tstd_Option_a1c65d1b;
let mut t_106: Big;
let mut t_107: u8;
let mut r_112: Tstrata_types_Result_ea449559;
let mut x_113: Tstrata_types_Result_ea449559;
let mut r_123: Tstrata_types_Result_e536e12a;
v_105 = __f0;
t_106 = Big::S(10i64);
t_107 = __nm_blt(t_106, x_4.clone());
if (t_107) != 0 {
let mut t_108: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f41683d1>;
let mut t_109: Big;
let mut t_110: Big;
let mut t_111: Tstrata_types_Json;
t_108 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_f41683d1 { k_strata_kernel_json_de_bool_96e37f39(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f41683d1>) };
t_109 = Big::S(10i64);
t_110 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_109.clone(), Big::S(0i64))) | (__nm_ble(t_110, t_109.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ObjectTypeDef", &*{"array: out of bounds"});
} else {
}
t_111 = {v_3}[__nm_ix(((__nm_btos(t_109)) as u64))].clone();
r_112 = k_strata_kernel_json_de_option_7fa39452_u(t_108, t_111);
} else {
r_112 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kc812eb32();
}
x_113 = r_112;
{ let __nm_s = x_113;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ea449559::C0(__f0) => {
let mut v_114: Tstd_Option_eb5e3c8e;
let mut t_115: Big;
let mut t_116: u8;
let mut r_121: Tstrata_types_Result_e536e12a;
v_114 = __f0;
t_115 = Big::S(11i64);
t_116 = __nm_blt(t_115, x_4.clone());
if (t_116) != 0 {
let mut t_117: Arc<String>;
let mut t_118: Arc<String>;
let mut t_119: Arc<String>;
t_117 = __nm_bdec(x_4);
t_118 = __nm_cat(__nm_t48d9220caae0810f(), &*{t_117});
t_119 = __nm_cat(t_118, &*{", expected fewer elements in array"});
r_121 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(t_119)) };
} else {
let mut t_120: Tstrata_types_ObjectTypeDef;
t_120 = Tstrata_types_ObjectTypeDef { f_0: v_12, f_1: v_20, f_2: v_32, f_3: v_44, f_4: v_53, f_5: v_62, f_6: v_71, f_7: v_80, f_8: v_95, f_9: v_105, f_10: v_114 };
r_121 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C0(t_120)) };
}
r_123 = r_121;
}
__nm_Tstrata_types_Result_ea449559::C1(__f0) => {
let mut v_122: Arc<String>;
v_122 = __f0;
r_123 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(v_122)) };
}
_ => {
__nm_trap();
}
}
}
r_125 = r_123;
}
__nm_Tstrata_types_Result_b0cdcc13::C1(__f0) => {
let mut v_124: Arc<String>;
v_124 = __f0;
r_125 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(v_124)) };
}
_ => {
__nm_trap();
}
}
}
r_127 = r_125;
}
__nm_Tstrata_types_Result_6cc3b16c::C1(__f0) => {
let mut v_126: Arc<String>;
v_126 = __f0;
r_127 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(v_126)) };
}
_ => {
__nm_trap();
}
}
}
r_129 = r_127;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_128: Arc<String>;
v_128 = __f0;
r_129 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(v_128)) };
}
_ => {
__nm_trap();
}
}
}
r_131 = r_129;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_130: Arc<String>;
v_130 = __f0;
r_131 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(v_130)) };
}
_ => {
__nm_trap();
}
}
}
r_133 = r_131;
}
__nm_Tstrata_types_Result_af4f4cf7::C1(__f0) => {
let mut v_132: Arc<String>;
v_132 = __f0;
r_133 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(v_132)) };
}
_ => {
__nm_trap();
}
}
}
r_135 = r_133;
return r_135;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o6(mut v_144: Tstd_Map_3e2222ea) -> Tstrata_types_Result_e536e12a {
let mut t_145: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_146: Tstd_Option_3ee93bd4;
let mut r_149: Tstd_Option_6287af5a;
let mut x_150: Tstd_Option_6287af5a;
let mut t_151: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_152: Tstd_Option_3ee93bd4;
let mut r_155: Tstd_Option_f2e77094;
let mut x_156: Tstd_Option_f2e77094;
let mut t_157: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_158: Tstd_Option_3ee93bd4;
let mut r_165: Tstd_Option_b41e97d4;
let mut x_166: Tstd_Option_b41e97d4;
let mut t_167: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_168: Tstd_Option_3ee93bd4;
let mut r_175: Tstd_Option_efe53ae5;
let mut x_176: Tstd_Option_efe53ae5;
let mut t_177: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_178: Tstd_Option_3ee93bd4;
let mut r_182: Tstd_Option_594e27df;
let mut x_183: Tstd_Option_594e27df;
let mut t_184: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_185: Tstd_Option_3ee93bd4;
let mut r_189: Tstd_Option_3db387e1;
let mut x_190: Tstd_Option_3db387e1;
let mut t_191: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_192: Tstd_Option_3ee93bd4;
let mut r_196: Tstd_Option_cd06b2a2;
let mut x_197: Tstd_Option_cd06b2a2;
let mut t_198: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_199: Tstd_Option_3ee93bd4;
let mut r_203: Tstd_Option_cd06b2a2;
let mut x_204: Tstd_Option_cd06b2a2;
let mut t_205: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_206: Tstd_Option_3ee93bd4;
let mut r_216: Tstd_Option_74cdfe84;
let mut x_217: Tstd_Option_74cdfe84;
let mut t_218: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_219: Tstd_Option_3ee93bd4;
let mut r_224: Tstd_Option_bc173aa9;
let mut x_225: Tstd_Option_bc173aa9;
let mut t_226: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_227: Tstd_Option_3ee93bd4;
let mut r_231: Tstd_Option_08822b34;
let mut x_232: Tstd_Option_08822b34;
let mut x_233: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_239: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_240: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_246: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_247: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_253: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_254: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_260: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_261: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_267: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_268: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_274: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_275: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_281: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_282: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_288: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_289: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_295: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_296: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_302: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_303: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_309: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_310: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_311: Tstd_Option_28373926;
let mut t_312: Tstd_Option_28373926;
let mut t_314: u64;
let mut t_315: u64;
let mut r_378: Tstrata_types_Result_e536e12a;
let mut r_379: Tstrata_types_Result_e536e12a;
t_145 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_146 = k_std_map_get_a108ffd7_u(t_145, v_144.clone(), __nm_tfde4253a55b7c4de());
{ let __nm_s = t_146;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_149 = __nm_c2664c713c57c4b46();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_147: Tstrata_types_Json;
let mut t_148: Tstrata_types_Result_b458f903;
v_147 = __f0;
t_148 = k_strata_kernel_json_de_types_ObjectTypeId_8f337c83(v_147);
r_149 = Tstd_Option_6287af5a { v: Arc::new(__nm_Tstd_Option_6287af5a::C1(t_148)) };
}
_ => {
__nm_trap();
}
}
}
x_150 = r_149;
t_151 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_152 = k_std_map_get_a108ffd7_u(t_151, v_144.clone(), __nm_t3f7e4ecaad55dada());
{ let __nm_s = t_152;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_155 = __nm_c148df0f59dc6190c();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_153: Tstrata_types_Json;
let mut t_154: Tstrata_types_Result_bf59562b;
v_153 = __f0;
t_154 = k_strata_kernel_json_de_str_172dcb3a(v_153);
r_155 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_154)) };
}
_ => {
__nm_trap();
}
}
}
x_156 = r_155;
t_157 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_158 = k_std_map_get_a108ffd7_u(t_157, v_144.clone(), __nm_tfb57c70901b14bad());
{ let __nm_s = t_158;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_165 = __nm_cc0f9f70262e3a06d();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_159: Tstrata_types_Json;
v_159 = __f0;
r_165 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o8(v_159);
}
_ => {
__nm_trap();
}
}
}
x_166 = r_165;
t_167 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_168 = k_std_map_get_a108ffd7_u(t_167, v_144.clone(), __nm_tb76ab85461c70eb3());
{ let __nm_s = t_168;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_175 = __nm_c7bd7a75a396c3081();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_169: Tstrata_types_Json;
v_169 = __f0;
r_175 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o9(v_169);
}
_ => {
__nm_trap();
}
}
}
x_176 = r_175;
t_177 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_178 = k_std_map_get_a108ffd7_u(t_177, v_144.clone(), __nm_t98f066b43256ae37());
{ let __nm_s = t_178;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_182 = __nm_c9a7a7c1815e3ffee();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_179: Tstrata_types_Json;
v_179 = __f0;
r_182 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o10(v_179);
}
_ => {
__nm_trap();
}
}
}
x_183 = r_182;
t_184 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_185 = k_std_map_get_a108ffd7_u(t_184, v_144.clone(), __nm_tec5dfbde852a1a84());
{ let __nm_s = t_185;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_189 = __nm_c3204e47db9ea1bb6();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_186: Tstrata_types_Json;
v_186 = __f0;
r_189 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o11(v_186);
}
_ => {
__nm_trap();
}
}
}
x_190 = r_189;
t_191 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_192 = k_std_map_get_a108ffd7_u(t_191, v_144.clone(), __nm_tff7f782984de6f2c());
{ let __nm_s = t_192;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_196 = __nm_c4f26bc2c330a73a8();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_193: Tstrata_types_Json;
v_193 = __f0;
r_196 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o12(v_193);
}
_ => {
__nm_trap();
}
}
}
x_197 = r_196;
t_198 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_199 = k_std_map_get_a108ffd7_u(t_198, v_144.clone(), __nm_tf74b34e4b009b46a());
{ let __nm_s = t_199;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_203 = __nm_c4f26bc2c330a73a8();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_200: Tstrata_types_Json;
v_200 = __f0;
r_203 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o13(v_200);
}
_ => {
__nm_trap();
}
}
}
x_204 = r_203;
t_205 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_206 = k_std_map_get_a108ffd7_u(t_205, v_144.clone(), __nm_ta60ad34fac54a77b());
{ let __nm_s = t_206;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_216 = __nm_cd96192a44811aec5();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_207: Tstrata_types_Json;
v_207 = __f0;
r_216 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o14(v_207);
}
_ => {
__nm_trap();
}
}
}
x_217 = r_216;
t_218 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_219 = k_std_map_get_a108ffd7_u(t_218, v_144.clone(), __nm_t8632ec57579142db());
{ let __nm_s = t_219;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_224 = __nm_cccf93e6f609840f3();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_220: Tstrata_types_Json;
v_220 = __f0;
r_224 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o15(v_220);
}
_ => {
__nm_trap();
}
}
}
x_225 = r_224;
t_226 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_227 = k_std_map_get_a108ffd7_u(t_226, v_144, __nm_t54e5a82a5d63fe54());
{ let __nm_s = t_227;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_231 = __nm_c60da6db88502bbe2();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_228: Tstrata_types_Json;
v_228 = __f0;
r_231 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o16(v_228);
}
_ => {
__nm_trap();
}
}
}
x_232 = r_231;
x_233 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k15d56161();
{ let __nm_s = x_150.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6287af5a::C0 => {
r_239 = x_233;
}
__nm_Tstd_Option_6287af5a::C1(__f0) => {
let mut v_234: Tstrata_types_Result_b458f903;
v_234 = __f0.clone();
r_239 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o17(v_234, x_233);
}
_ => {
__nm_trap();
}
}
}
x_240 = r_239;
{ let __nm_s = x_156.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_246 = x_240;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_241: Tstrata_types_Result_bf59562b;
v_241 = __f0.clone();
r_246 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o18(v_241, x_240);
}
_ => {
__nm_trap();
}
}
}
x_247 = r_246;
{ let __nm_s = x_166.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b41e97d4::C0 => {
r_253 = x_247;
}
__nm_Tstd_Option_b41e97d4::C1(__f0) => {
let mut v_248: Tstrata_types_Result_25655588;
v_248 = __f0.clone();
r_253 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o19(v_248, x_247);
}
_ => {
__nm_trap();
}
}
}
x_254 = r_253;
{ let __nm_s = x_176.clone();
match &*__nm_s.v {
__nm_Tstd_Option_efe53ae5::C0 => {
r_260 = x_254;
}
__nm_Tstd_Option_efe53ae5::C1(__f0) => {
let mut v_255: Tstrata_types_Result_de5dc58e;
v_255 = __f0.clone();
r_260 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o20(v_255, x_254);
}
_ => {
__nm_trap();
}
}
}
x_261 = r_260;
{ let __nm_s = x_183.clone();
match &*__nm_s.v {
__nm_Tstd_Option_594e27df::C0 => {
r_267 = x_261;
}
__nm_Tstd_Option_594e27df::C1(__f0) => {
let mut v_262: Tstrata_types_Result_a483b3ec;
v_262 = __f0.clone();
r_267 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o21(v_262, x_261);
}
_ => {
__nm_trap();
}
}
}
x_268 = r_267;
{ let __nm_s = x_190.clone();
match &*__nm_s.v {
__nm_Tstd_Option_3db387e1::C0 => {
r_274 = x_268;
}
__nm_Tstd_Option_3db387e1::C1(__f0) => {
let mut v_269: Tstrata_types_Result_af4f4cf7;
v_269 = __f0.clone();
r_274 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o22(v_269, x_268);
}
_ => {
__nm_trap();
}
}
}
x_275 = r_274;
{ let __nm_s = x_197.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cd06b2a2::C0 => {
r_281 = x_275;
}
__nm_Tstd_Option_cd06b2a2::C1(__f0) => {
let mut v_276: Tstrata_types_Result_af9d5fe1;
v_276 = __f0.clone();
r_281 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o23(v_276, x_275);
}
_ => {
__nm_trap();
}
}
}
x_282 = r_281;
{ let __nm_s = x_204.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cd06b2a2::C0 => {
r_288 = x_282;
}
__nm_Tstd_Option_cd06b2a2::C1(__f0) => {
let mut v_283: Tstrata_types_Result_af9d5fe1;
v_283 = __f0.clone();
r_288 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o24(v_283, x_282);
}
_ => {
__nm_trap();
}
}
}
x_289 = r_288;
{ let __nm_s = x_217.clone();
match &*__nm_s.v {
__nm_Tstd_Option_74cdfe84::C0 => {
r_295 = x_289;
}
__nm_Tstd_Option_74cdfe84::C1(__f0) => {
let mut v_290: Tstrata_types_Result_6cc3b16c;
v_290 = __f0.clone();
r_295 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o25(v_290, x_289);
}
_ => {
__nm_trap();
}
}
}
x_296 = r_295;
{ let __nm_s = x_225.clone();
match &*__nm_s.v {
__nm_Tstd_Option_bc173aa9::C0 => {
r_302 = x_296;
}
__nm_Tstd_Option_bc173aa9::C1(__f0) => {
let mut v_297: Tstrata_types_Result_b0cdcc13;
v_297 = __f0.clone();
r_302 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o26(v_297, x_296);
}
_ => {
__nm_trap();
}
}
}
x_303 = r_302;
{ let __nm_s = x_232.clone();
match &*__nm_s.v {
__nm_Tstd_Option_08822b34::C0 => {
r_309 = x_303;
}
__nm_Tstd_Option_08822b34::C1(__f0) => {
let mut v_304: Tstrata_types_Result_ea449559;
v_304 = __f0.clone();
r_309 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o27(v_304, x_303);
}
_ => {
__nm_trap();
}
}
}
x_310 = r_309;
t_311 = __nm_c144fb41293019ffb();
t_312 = t_311;
t_314 = 0u64;
t_315 = (x_310.len() as u64);
'l_L_316: loop {
__nm_tick("strata.kernel.json.de.types.ObjectTypeDef");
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
v_317 = __f0.clone();
r_320 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o28(t_313, v_317, t_312);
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
r_378 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o7(x_150, x_156, x_166, x_176, x_183, x_190, x_197, x_204, x_217, x_225, x_232);
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_377: Tstd_Tuple2_c93ae201;
v_377 = __f0;
r_378 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(v_377.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_379 = r_378;
return r_379;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o7(mut x_150: Tstd_Option_6287af5a, mut x_156: Tstd_Option_f2e77094, mut x_166: Tstd_Option_b41e97d4, mut x_176: Tstd_Option_efe53ae5, mut x_183: Tstd_Option_594e27df, mut x_190: Tstd_Option_3db387e1, mut x_197: Tstd_Option_cd06b2a2, mut x_204: Tstd_Option_cd06b2a2, mut x_217: Tstd_Option_74cdfe84, mut x_225: Tstd_Option_bc173aa9, mut x_232: Tstd_Option_08822b34) -> Tstrata_types_Result_e536e12a {
let mut r_322: Tstrata_types_Result_b458f903;
let mut r_376: Tstrata_types_Result_e536e12a;
let mut r_378: Tstrata_types_Result_e536e12a;
{ let __nm_s = x_150;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6287af5a::C0 => {
r_322 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k61fbd9ea();
}
__nm_Tstd_Option_6287af5a::C1(__f0) => {
let mut v_321: Tstrata_types_Result_b458f903;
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
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
let mut v_323: Tstrata_types_ObjectTypeId;
let mut r_325: Tstrata_types_Result_bf59562b;
let mut r_374: Tstrata_types_Result_e536e12a;
v_323 = __f0;
{ let __nm_s = x_156;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_325 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k5dd09834();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_324: Tstrata_types_Result_bf59562b;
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
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_326: Arc<String>;
let mut r_328: Tstrata_types_Result_25655588;
let mut r_372: Tstrata_types_Result_e536e12a;
v_326 = __f0;
{ let __nm_s = x_166;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b41e97d4::C0 => {
r_328 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kf347c4ce();
}
__nm_Tstd_Option_b41e97d4::C1(__f0) => {
let mut v_327: Tstrata_types_Result_25655588;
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
__nm_Tstrata_types_Result_25655588::C0(__f0) => {
let mut v_329: Tstd_Map_32c06dab;
let mut r_331: Tstrata_types_Result_de5dc58e;
let mut r_370: Tstrata_types_Result_e536e12a;
v_329 = __f0;
{ let __nm_s = x_176;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_efe53ae5::C0 => {
r_331 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_ka1f6bef1();
}
__nm_Tstd_Option_efe53ae5::C1(__f0) => {
let mut v_330: Tstrata_types_Result_de5dc58e;
v_330 = __f0;
r_331 = v_330;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_331;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_de5dc58e::C0(__f0) => {
let mut v_332: Tstd_Map_59763ed2;
let mut r_334: Tstrata_types_Result_a483b3ec;
let mut r_368: Tstrata_types_Result_e536e12a;
v_332 = __f0;
{ let __nm_s = x_183;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_594e27df::C0 => {
r_334 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k14430a48();
}
__nm_Tstd_Option_594e27df::C1(__f0) => {
let mut v_333: Tstrata_types_Result_a483b3ec;
v_333 = __f0;
r_334 = v_333;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_334;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a483b3ec::C0(__f0) => {
let mut v_335: Tstd_Option_477ee66a;
let mut r_337: Tstrata_types_Result_af4f4cf7;
let mut r_366: Tstrata_types_Result_e536e12a;
v_335 = __f0;
{ let __nm_s = x_190;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3db387e1::C0 => {
r_337 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k676809c8();
}
__nm_Tstd_Option_3db387e1::C1(__f0) => {
let mut v_336: Tstrata_types_Result_af4f4cf7;
v_336 = __f0;
r_337 = v_336;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_337;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af4f4cf7::C0(__f0) => {
let mut v_338: Tstd_Option_e79a6ca2;
let mut r_340: Tstrata_types_Result_af9d5fe1;
let mut r_364: Tstrata_types_Result_e536e12a;
v_338 = __f0;
{ let __nm_s = x_197;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cd06b2a2::C0 => {
r_340 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kce5b5d0a();
}
__nm_Tstd_Option_cd06b2a2::C1(__f0) => {
let mut v_339: Tstrata_types_Result_af9d5fe1;
v_339 = __f0;
r_340 = v_339;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_340;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
let mut v_341: Tstd_Option_e67dac91;
let mut r_343: Tstrata_types_Result_af9d5fe1;
let mut r_362: Tstrata_types_Result_e536e12a;
v_341 = __f0;
{ let __nm_s = x_204;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cd06b2a2::C0 => {
r_343 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kce5b5d0a();
}
__nm_Tstd_Option_cd06b2a2::C1(__f0) => {
let mut v_342: Tstrata_types_Result_af9d5fe1;
v_342 = __f0;
r_343 = v_342;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_343;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
let mut v_344: Tstd_Option_e67dac91;
let mut r_346: Tstrata_types_Result_6cc3b16c;
let mut r_360: Tstrata_types_Result_e536e12a;
v_344 = __f0;
{ let __nm_s = x_217;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_74cdfe84::C0 => {
r_346 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k0e6c5f12();
}
__nm_Tstd_Option_74cdfe84::C1(__f0) => {
let mut v_345: Tstrata_types_Result_6cc3b16c;
v_345 = __f0;
r_346 = v_345;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_346;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6cc3b16c::C0(__f0) => {
let mut v_347: Tstd_Option_c9be13ba;
let mut r_349: Tstrata_types_Result_b0cdcc13;
let mut r_358: Tstrata_types_Result_e536e12a;
v_347 = __f0;
{ let __nm_s = x_225;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_bc173aa9::C0 => {
r_349 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k273dd4e3();
}
__nm_Tstd_Option_bc173aa9::C1(__f0) => {
let mut v_348: Tstrata_types_Result_b0cdcc13;
v_348 = __f0;
r_349 = v_348;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_349;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b0cdcc13::C0(__f0) => {
let mut v_350: Tstd_Option_a1c65d1b;
let mut r_352: Tstrata_types_Result_ea449559;
let mut r_356: Tstrata_types_Result_e536e12a;
v_350 = __f0;
{ let __nm_s = x_232;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_08822b34::C0 => {
r_352 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kc812eb32();
}
__nm_Tstd_Option_08822b34::C1(__f0) => {
let mut v_351: Tstrata_types_Result_ea449559;
v_351 = __f0;
r_352 = v_351;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_352;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ea449559::C0(__f0) => {
let mut v_353: Tstd_Option_eb5e3c8e;
let mut t_354: Tstrata_types_ObjectTypeDef;
v_353 = __f0;
t_354 = Tstrata_types_ObjectTypeDef { f_0: v_323, f_1: v_326, f_2: v_329, f_3: v_332, f_4: v_335, f_5: v_338, f_6: v_341, f_7: v_344, f_8: v_347, f_9: v_350, f_10: v_353 };
r_356 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C0(t_354)) };
}
__nm_Tstrata_types_Result_ea449559::C1(__f0) => {
let mut v_355: Arc<String>;
v_355 = __f0;
r_356 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(v_355)) };
}
_ => {
__nm_trap();
}
}
}
r_358 = r_356;
}
__nm_Tstrata_types_Result_b0cdcc13::C1(__f0) => {
let mut v_357: Arc<String>;
v_357 = __f0;
r_358 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(v_357)) };
}
_ => {
__nm_trap();
}
}
}
r_360 = r_358;
}
__nm_Tstrata_types_Result_6cc3b16c::C1(__f0) => {
let mut v_359: Arc<String>;
v_359 = __f0;
r_360 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(v_359)) };
}
_ => {
__nm_trap();
}
}
}
r_362 = r_360;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_361: Arc<String>;
v_361 = __f0;
r_362 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(v_361)) };
}
_ => {
__nm_trap();
}
}
}
r_364 = r_362;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_363: Arc<String>;
v_363 = __f0;
r_364 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(v_363)) };
}
_ => {
__nm_trap();
}
}
}
r_366 = r_364;
}
__nm_Tstrata_types_Result_af4f4cf7::C1(__f0) => {
let mut v_365: Arc<String>;
v_365 = __f0;
r_366 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(v_365)) };
}
_ => {
__nm_trap();
}
}
}
r_368 = r_366;
}
__nm_Tstrata_types_Result_a483b3ec::C1(__f0) => {
let mut v_367: Arc<String>;
v_367 = __f0;
r_368 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(v_367)) };
}
_ => {
__nm_trap();
}
}
}
r_370 = r_368;
}
__nm_Tstrata_types_Result_de5dc58e::C1(__f0) => {
let mut v_369: Arc<String>;
v_369 = __f0;
r_370 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(v_369)) };
}
_ => {
__nm_trap();
}
}
}
r_372 = r_370;
}
__nm_Tstrata_types_Result_25655588::C1(__f0) => {
let mut v_371: Arc<String>;
v_371 = __f0;
r_372 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(v_371)) };
}
_ => {
__nm_trap();
}
}
}
r_374 = r_372;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_373: Arc<String>;
v_373 = __f0;
r_374 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(v_373)) };
}
_ => {
__nm_trap();
}
}
}
r_376 = r_374;
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_375: Arc<String>;
v_375 = __f0;
r_376 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(v_375)) };
}
_ => {
__nm_trap();
}
}
}
r_378 = r_376;
return r_378;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o8(mut v_159: Tstrata_types_Json) -> Tstd_Option_b41e97d4 {
let mut t_160: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_161: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_162: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_fda84735>;
let mut t_163: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_b40d4cc9>;
let mut t_164: Tstrata_types_Result_25655588;
let mut r_165: Tstd_Option_b41e97d4;
t_160 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_161 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_162 = k_strata_kernel_json_de_key_10c22a05(t_161);
t_163 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_b40d4cc9 { k_strata_kernel_json_de_types_FieldDef_b629df55(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_b40d4cc9>) };
t_164 = k_strata_kernel_json_de_map_87a22831_u(t_160, t_162, t_163, v_159);
r_165 = Tstd_Option_b41e97d4 { v: Arc::new(__nm_Tstd_Option_b41e97d4::C1(t_164)) };
return r_165;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o9(mut v_169: Tstrata_types_Json) -> Tstd_Option_efe53ae5 {
let mut t_170: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>;
let mut t_171: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_0b3adb3f>;
let mut t_172: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_0b3adb3f>;
let mut t_173: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_aa535bda>;
let mut t_174: Tstrata_types_Result_de5dc58e;
let mut r_175: Tstd_Option_efe53ae5;
t_170 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_171 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_0b3adb3f { k_strata_kernel_json_de_types_ConstraintId_3c4020f7(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_0b3adb3f>) };
t_172 = k_strata_kernel_json_de_key_535794a0(t_171);
t_173 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_aa535bda { k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_aa535bda>) };
t_174 = k_strata_kernel_json_de_map_17919535_u(t_170, t_172, t_173, v_169);
r_175 = Tstd_Option_efe53ae5 { v: Arc::new(__nm_Tstd_Option_efe53ae5::C1(t_174)) };
return r_175;
}

pub fn k_strata_kernel_json_de_types_OrderKey_c221357f(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_063e37ad {
let mut r_83: Tstrata_types_Result_063e37ad;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_3: Arc<Vec<Tstrata_types_Json>>;
v_3 = __f0.clone();
r_83 = k_strata_kernel_json_de_types_OrderKey_c221357f_o0(v_3);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_32: Tstd_Map_3e2222ea;
v_32 = __f0.clone();
r_83 = k_strata_kernel_json_de_types_OrderKey_c221357f_o1(v_32);
}
_ => {
r_83 = k_strata_kernel_json_de_invalid_f90e588a_u(a0, __nm_ta503eb0f6db6bdaa());
}
}
}
return r_83;
}

fn k_strata_kernel_json_de_types_OrderKey_c221357f_k18f575f3__nm_init() -> Tstrata_types_Result_f41683d1 {
return Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C1(__nm_t3d0e99ffb0fc9c95())) };
}

pub fn k_strata_kernel_json_de_types_OrderKey_c221357f_k18f575f3() -> Tstrata_types_Result_f41683d1 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_OrderKey_c221357f_k18f575f3, k_strata_kernel_json_de_types_OrderKey_c221357f_k18f575f3__nm_init)) }

fn k_strata_kernel_json_de_types_OrderKey_c221357f_k446702da__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(__nm_te14da5a8a3fdd277())) };
}

pub fn k_strata_kernel_json_de_types_OrderKey_c221357f_k446702da() -> Tstrata_types_Result_bf59562b { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_OrderKey_c221357f_k446702da, k_strata_kernel_json_de_types_OrderKey_c221357f_k446702da__nm_init)) }

fn k_strata_kernel_json_de_types_OrderKey_c221357f_k89e40adf__nm_init() -> Tstrata_types_Result_f41683d1 {
return Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C1(__nm_t06468fa7a28db9a2())) };
}

pub fn k_strata_kernel_json_de_types_OrderKey_c221357f_k89e40adf() -> Tstrata_types_Result_f41683d1 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_OrderKey_c221357f_k89e40adf, k_strata_kernel_json_de_types_OrderKey_c221357f_k89e40adf__nm_init)) }

fn k_strata_kernel_json_de_types_OrderKey_c221357f_ka0eb25cd__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(__nm_t7d245b4189141b95())) };
}

pub fn k_strata_kernel_json_de_types_OrderKey_c221357f_ka0eb25cd() -> Tstrata_types_Result_bf59562b { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_OrderKey_c221357f_ka0eb25cd, k_strata_kernel_json_de_types_OrderKey_c221357f_ka0eb25cd__nm_init)) }

fn k_strata_kernel_json_de_types_OrderKey_c221357f_kd793744c__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_OrderKey_c221357f_kd793744c() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_OrderKey_c221357f_kd793744c, k_strata_kernel_json_de_types_OrderKey_c221357f_kd793744c__nm_init)) }

pub fn k_strata_kernel_json_de_types_OrderKey_c221357f_o0(mut v_3: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_063e37ad {
let mut x_4: Big;
let mut t_5: Big;
let mut t_6: u8;
let mut r_10: Tstrata_types_Result_bf59562b;
let mut x_11: Tstrata_types_Result_bf59562b;
let mut r_31: Tstrata_types_Result_063e37ad;
let mut r_83: Tstrata_types_Result_063e37ad;
x_4 = __nm_bofu((((v_3.len() as u64)) as u128));
t_5 = Big::S(0i64);
t_6 = __nm_blt(t_5, x_4.clone());
if (t_6) != 0 {
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: Tstrata_types_Json;
t_7 = Big::S(0i64);
t_8 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_7.clone(), Big::S(0i64))) | (__nm_ble(t_8, t_7.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.OrderKey", &*{"array: out of bounds"});
} else {
}
t_9 = v_3[__nm_ix(((__nm_btos(t_7)) as u64))].clone();
r_10 = k_strata_kernel_json_de_str_172dcb3a(t_9);
} else {
r_10 = k_strata_kernel_json_de_types_OrderKey_c221357f_ka0eb25cd();
}
x_11 = r_10;
{ let __nm_s = x_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_12: Arc<String>;
let mut t_13: Big;
let mut t_14: u8;
let mut r_18: Tstrata_types_Result_f41683d1;
let mut x_19: Tstrata_types_Result_f41683d1;
let mut r_29: Tstrata_types_Result_063e37ad;
v_12 = __f0;
t_13 = Big::S(1i64);
t_14 = __nm_blt(t_13, x_4.clone());
if (t_14) != 0 {
let mut t_15: Big;
let mut t_16: Big;
let mut t_17: Tstrata_types_Json;
t_15 = Big::S(1i64);
t_16 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_15.clone(), Big::S(0i64))) | (__nm_ble(t_16, t_15.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.OrderKey", &*{"array: out of bounds"});
} else {
}
t_17 = {v_3}[__nm_ix(((__nm_btos(t_15)) as u64))].clone();
r_18 = k_strata_kernel_json_de_bool_96e37f39(t_17);
} else {
r_18 = k_strata_kernel_json_de_types_OrderKey_c221357f_k89e40adf();
}
x_19 = r_18;
{ let __nm_s = x_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
let mut v_20: u8;
let mut t_21: Big;
let mut t_22: u8;
let mut r_27: Tstrata_types_Result_063e37ad;
v_20 = __f0;
t_21 = Big::S(2i64);
t_22 = __nm_blt(t_21, x_4.clone());
if (t_22) != 0 {
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
t_23 = __nm_bdec(x_4);
t_24 = __nm_cat(__nm_t48d9220caae0810f(), &*{t_23});
t_25 = __nm_cat(t_24, &*{", expected fewer elements in array"});
r_27 = Tstrata_types_Result_063e37ad { v: Arc::new(__nm_Tstrata_types_Result_063e37ad::C1(t_25)) };
} else {
let mut t_26: Tstrata_types_OrderKey;
t_26 = Tstrata_types_OrderKey { f_0: v_12, f_1: v_20 };
r_27 = Tstrata_types_Result_063e37ad { v: Arc::new(__nm_Tstrata_types_Result_063e37ad::C0(t_26)) };
}
r_29 = r_27;
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
let mut v_28: Arc<String>;
v_28 = __f0;
r_29 = Tstrata_types_Result_063e37ad { v: Arc::new(__nm_Tstrata_types_Result_063e37ad::C1(v_28)) };
}
_ => {
__nm_trap();
}
}
}
r_31 = r_29;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_30: Arc<String>;
v_30 = __f0;
r_31 = Tstrata_types_Result_063e37ad { v: Arc::new(__nm_Tstrata_types_Result_063e37ad::C1(v_30)) };
}
_ => {
__nm_trap();
}
}
}
r_83 = r_31;
return r_83;
}

pub fn k_strata_kernel_json_de_types_OrderKey_c221357f_o1(mut v_32: Tstd_Map_3e2222ea) -> Tstrata_types_Result_063e37ad {
let mut t_33: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_34: Tstd_Option_3ee93bd4;
let mut r_37: Tstd_Option_f2e77094;
let mut x_38: Tstd_Option_f2e77094;
let mut t_39: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_40: Tstd_Option_3ee93bd4;
let mut r_43: Tstd_Option_32fdea85;
let mut x_44: Tstd_Option_32fdea85;
let mut x_45: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_51: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_52: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_58: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_59: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_60: Tstd_Option_28373926;
let mut t_61: Tstd_Option_28373926;
let mut t_63: u64;
let mut t_64: u64;
let mut r_82: Tstrata_types_Result_063e37ad;
let mut r_83: Tstrata_types_Result_063e37ad;
t_33 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_34 = k_std_map_get_a108ffd7_u(t_33, v_32.clone(), __nm_t9314295f797c7411());
{ let __nm_s = t_34;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_37 = __nm_c148df0f59dc6190c();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_35: Tstrata_types_Json;
let mut t_36: Tstrata_types_Result_bf59562b;
v_35 = __f0;
t_36 = k_strata_kernel_json_de_str_172dcb3a(v_35);
r_37 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_36)) };
}
_ => {
__nm_trap();
}
}
}
x_38 = r_37;
t_39 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_40 = k_std_map_get_a108ffd7_u(t_39, v_32, __nm_t5c2699dfcb53362e());
{ let __nm_s = t_40;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_43 = __nm_c67a5766cf8b0094b();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_41: Tstrata_types_Json;
let mut t_42: Tstrata_types_Result_f41683d1;
v_41 = __f0;
t_42 = k_strata_kernel_json_de_bool_96e37f39(v_41);
r_43 = Tstd_Option_32fdea85 { v: Arc::new(__nm_Tstd_Option_32fdea85::C1(t_42)) };
}
_ => {
__nm_trap();
}
}
}
x_44 = r_43;
x_45 = k_strata_kernel_json_de_types_OrderKey_c221357f_kd793744c();
{ let __nm_s = x_38.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_51 = x_45;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_46: Tstrata_types_Result_bf59562b;
let mut r_50: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_46 = __f0.clone();
{ let __nm_s = v_46;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_50 = x_45;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_48: Arc<String>;
let mut t_49: Tstd_Tuple2_c93ae201;
v_48 = __f0;
t_49 = Tstd_Tuple2_c93ae201 { f_0: __nm_t9314295f797c7411(), f_1: v_48 };
r_50 = { let mut __t = x_45; let __v = t_49; __nm_push("strata.kernel.json.de.types.OrderKey", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_51 = r_50;
}
_ => {
__nm_trap();
}
}
}
x_52 = r_51;
{ let __nm_s = x_44.clone();
match &*__nm_s.v {
__nm_Tstd_Option_32fdea85::C0 => {
r_58 = x_52;
}
__nm_Tstd_Option_32fdea85::C1(__f0) => {
let mut v_53: Tstrata_types_Result_f41683d1;
let mut r_57: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_53 = __f0.clone();
{ let __nm_s = v_53;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
r_57 = x_52;
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
let mut v_55: Arc<String>;
let mut t_56: Tstd_Tuple2_c93ae201;
v_55 = __f0;
t_56 = Tstd_Tuple2_c93ae201 { f_0: __nm_t5c2699dfcb53362e(), f_1: v_55 };
r_57 = { let mut __t = x_52; let __v = t_56; __nm_push("strata.kernel.json.de.types.OrderKey", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_58 = r_57;
}
_ => {
__nm_trap();
}
}
}
x_59 = r_58;
t_60 = __nm_c144fb41293019ffb();
t_61 = t_60;
t_63 = 0u64;
t_64 = (x_59.len() as u64);
'l_L_65: loop {
__nm_tick("strata.kernel.json.de.types.OrderKey");
let mut t_62: Tstd_Tuple2_c93ae201;
let mut r_69: Tstd_Option_28373926;
if ((((t_63) >= (t_64)) as u8)) != 0 {
break 'l_L_65;
} else {
}
t_62 = x_59[__nm_ix(t_63)].clone();
{ let __nm_s = t_61.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_69 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_62)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_66: Tstd_Tuple2_c93ae201;
let mut t_67: u8;
let mut r_68: Tstd_Option_28373926;
v_66 = __f0.clone();
t_67 = __nm_slt(&*{t_62.f_0.as_str()}, &*{v_66.f_0});
if (t_67) != 0 {
r_68 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_62)) };
} else {
r_68 = t_61;
}
r_69 = r_68;
}
_ => {
__nm_trap();
}
}
}
t_61 = r_69;
t_63 = (t_63).wrapping_add(1u64);
}
{ let __nm_s = t_61;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_71: Tstrata_types_Result_bf59562b;
let mut r_80: Tstrata_types_Result_063e37ad;
{ let __nm_s = x_38;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_71 = k_strata_kernel_json_de_types_OrderKey_c221357f_k446702da();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_70: Tstrata_types_Result_bf59562b;
v_70 = __f0;
r_71 = v_70;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_72: Arc<String>;
let mut r_74: Tstrata_types_Result_f41683d1;
let mut r_78: Tstrata_types_Result_063e37ad;
v_72 = __f0;
{ let __nm_s = x_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_32fdea85::C0 => {
r_74 = k_strata_kernel_json_de_types_OrderKey_c221357f_k18f575f3();
}
__nm_Tstd_Option_32fdea85::C1(__f0) => {
let mut v_73: Tstrata_types_Result_f41683d1;
v_73 = __f0;
r_74 = v_73;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_74;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
let mut v_75: u8;
let mut t_76: Tstrata_types_OrderKey;
v_75 = __f0;
t_76 = Tstrata_types_OrderKey { f_0: v_72, f_1: v_75 };
r_78 = Tstrata_types_Result_063e37ad { v: Arc::new(__nm_Tstrata_types_Result_063e37ad::C0(t_76)) };
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
let mut v_77: Arc<String>;
v_77 = __f0;
r_78 = Tstrata_types_Result_063e37ad { v: Arc::new(__nm_Tstrata_types_Result_063e37ad::C1(v_77)) };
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
r_80 = Tstrata_types_Result_063e37ad { v: Arc::new(__nm_Tstrata_types_Result_063e37ad::C1(v_79)) };
}
_ => {
__nm_trap();
}
}
}
r_82 = r_80;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_81: Tstd_Tuple2_c93ae201;
v_81 = __f0;
r_82 = Tstrata_types_Result_063e37ad { v: Arc::new(__nm_Tstrata_types_Result_063e37ad::C1(v_81.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_83 = r_82;
return r_83;
}

pub fn k_strata_kernel_json_de_types_Permission_1770cb94(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_bc233240 {
let mut r_89: Tstrata_types_Result_bc233240;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_2: Arc<String>;
v_2 = __f0.clone();
r_89 = k_strata_kernel_json_de_types_Permission_1770cb94_o0(v_2);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_11: Tstd_Map_3e2222ea;
v_11 = __f0.clone();
r_89 = k_strata_kernel_json_de_types_Permission_1770cb94_o1(v_11);
}
_ => {
r_89 = k_strata_kernel_json_de_invalid_d44271b7_u(a0, __nm_t433218495f2dcbde());
}
}
}
return r_89;
}

fn k_strata_kernel_json_de_types_Permission_1770cb94_k38882d62__nm_init() -> Tstrata_types_Result_bc233240 {
return Tstrata_types_Result_bc233240 { v: Arc::new(__nm_Tstrata_types_Result_bc233240::C1(__nm_tb0520e1a5a85dd8e())) };
}

pub fn k_strata_kernel_json_de_types_Permission_1770cb94_k38882d62() -> Tstrata_types_Result_bc233240 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_Permission_1770cb94_k38882d62, k_strata_kernel_json_de_types_Permission_1770cb94_k38882d62__nm_init)) }

fn k_strata_kernel_json_de_types_Permission_1770cb94_k40d5741a__nm_init() -> Tstrata_types_Result_2a77e3f6 {
return Tstrata_types_Result_2a77e3f6 { v: Arc::new(__nm_Tstrata_types_Result_2a77e3f6::C1(__nm_t99445b6fcd402a7e())) };
}

pub fn k_strata_kernel_json_de_types_Permission_1770cb94_k40d5741a() -> Tstrata_types_Result_2a77e3f6 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_Permission_1770cb94_k40d5741a, k_strata_kernel_json_de_types_Permission_1770cb94_k40d5741a__nm_init)) }

fn k_strata_kernel_json_de_types_Permission_1770cb94_k61bf4727__nm_init() -> Tstrata_types_Result_b458f903 {
return Tstrata_types_Result_b458f903 { v: Arc::new(__nm_Tstrata_types_Result_b458f903::C1(__nm_t759c8cc1ed64c3c2())) };
}

pub fn k_strata_kernel_json_de_types_Permission_1770cb94_k61bf4727() -> Tstrata_types_Result_b458f903 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_Permission_1770cb94_k61bf4727, k_strata_kernel_json_de_types_Permission_1770cb94_k61bf4727__nm_init)) }

fn k_strata_kernel_json_de_types_Permission_1770cb94_k902ae658__nm_init() -> Tstrata_types_Result_bc233240 {
return Tstrata_types_Result_bc233240 { v: Arc::new(__nm_Tstrata_types_Result_bc233240::C1(__nm_te654866c8ae40c16())) };
}

pub fn k_strata_kernel_json_de_types_Permission_1770cb94_k902ae658() -> Tstrata_types_Result_bc233240 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_Permission_1770cb94_k902ae658, k_strata_kernel_json_de_types_Permission_1770cb94_k902ae658__nm_init)) }

fn k_strata_kernel_json_de_types_Permission_1770cb94_kc13319cd__nm_init() -> Tstrata_types_Result_bc233240 {
return Tstrata_types_Result_bc233240 { v: Arc::new(__nm_Tstrata_types_Result_bc233240::C1(__nm_t92f13af8cbebf301())) };
}

pub fn k_strata_kernel_json_de_types_Permission_1770cb94_kc13319cd() -> Tstrata_types_Result_bc233240 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_Permission_1770cb94_kc13319cd, k_strata_kernel_json_de_types_Permission_1770cb94_kc13319cd__nm_init)) }

fn k_strata_kernel_json_de_types_Permission_1770cb94_kf342f14c__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_Permission_1770cb94_kf342f14c() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_Permission_1770cb94_kf342f14c, k_strata_kernel_json_de_types_Permission_1770cb94_kf342f14c__nm_init)) }

pub fn k_strata_kernel_json_de_types_Permission_1770cb94_o0(mut v_2: Arc<String>) -> Tstrata_types_Result_bc233240 {
let mut x_3: Arc<String>;
let mut t_4: u8;
let mut r_9: Tstrata_types_Result_bc233240;
let mut r_89: Tstrata_types_Result_bc233240;
x_3 = v_2;
t_4 = __nm_seq(&*{x_3.as_str()}, &*{"Capability"});
if (t_4) != 0 {
r_9 = k_strata_kernel_json_de_types_Permission_1770cb94_k902ae658();
} else {
let mut t_5: u8;
let mut r_8: Tstrata_types_Result_bc233240;
t_5 = __nm_seq(&*{x_3.as_str()}, &*{"Object"});
if (t_5) != 0 {
r_8 = k_strata_kernel_json_de_types_Permission_1770cb94_kc13319cd();
} else {
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
t_6 = __nm_cat(__nm_t8145eac8b439b158(), &*{x_3});
t_7 = __nm_cat(t_6, &*{"`, expected `Capability` or `Object`"});
r_8 = Tstrata_types_Result_bc233240 { v: Arc::new(__nm_Tstrata_types_Result_bc233240::C1(t_7)) };
}
r_9 = r_8;
}
r_89 = r_9;
return r_89;
}

pub fn k_strata_kernel_json_de_types_Permission_1770cb94_o1(mut v_11: Tstd_Map_3e2222ea) -> Tstrata_types_Result_bc233240 {
let mut t_12: Big;
let mut t_13: Big;
let mut t_14: u8;
let mut r_88: Tstrata_types_Result_bc233240;
let mut r_89: Tstrata_types_Result_bc233240;
t_12 = k_std_map_size_a9803e75(v_11.clone());
t_13 = Big::S(1i64);
t_14 = __nm_beq(t_12, t_13);
if (t_14) != 0 {
let mut t_15: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_16: Big;
let mut t_17: Big;
let mut t_18: Tstd_Tuple2_10f8778a;
let mut t_19: u8;
let mut r_87: Tstrata_types_Result_bc233240;
t_15 = k_std_map_entries_cdcfb600(v_11);
t_16 = Big::S(0i64);
t_17 = __nm_bofu((((t_15.len() as u64)) as u128));
if (((__nm_blt(t_16.clone(), Big::S(0i64))) | (__nm_ble(t_17, t_16.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.Permission", &*{"array: out of bounds"});
} else {
}
t_18 = {t_15}[__nm_ix(((__nm_btos(t_16)) as u64))].clone();
t_19 = __nm_seq(&*{t_18.f_0.as_str()}, &*{"Capability"});
if (t_19) != 0 {
let mut t_20: Tstrata_types_Result_bf59562b;
let mut r_24: Tstrata_types_Result_bc233240;
t_20 = k_strata_kernel_json_de_str_172dcb3a(t_18.f_1);
{ let __nm_s = t_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_21: Arc<String>;
let mut t_22: Tstrata_types_Permission;
v_21 = __f0;
t_22 = Tstrata_types_Permission { v: Arc::new(__nm_Tstrata_types_Permission::C0(v_21)) };
r_24 = Tstrata_types_Result_bc233240 { v: Arc::new(__nm_Tstrata_types_Result_bc233240::C0(t_22)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_23: Arc<String>;
v_23 = __f0;
r_24 = Tstrata_types_Result_bc233240 { v: Arc::new(__nm_Tstrata_types_Result_bc233240::C1(v_23)) };
}
_ => {
__nm_trap();
}
}
}
r_87 = r_24;
} else {
let mut t_25: u8;
let mut r_86: Tstrata_types_Result_bc233240;
t_25 = __nm_seq(&*{t_18.f_0.as_str()}, &*{"Object"});
if (t_25) != 0 {
let mut r_83: Tstrata_types_Result_bc233240;
{ let __nm_s = t_18.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_30: Tstd_Map_3e2222ea;
let mut t_31: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_32: Tstd_Option_3ee93bd4;
let mut r_35: Tstd_Option_6287af5a;
let mut x_36: Tstd_Option_6287af5a;
let mut t_37: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_38: Tstd_Option_3ee93bd4;
let mut r_43: Tstd_Option_583c48b4;
let mut x_44: Tstd_Option_583c48b4;
let mut x_45: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_51: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_52: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_58: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_59: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_60: Tstd_Option_28373926;
let mut t_61: Tstd_Option_28373926;
let mut t_63: u64;
let mut t_64: u64;
let mut r_82: Tstrata_types_Result_bc233240;
v_30 = __f0.clone();
t_31 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_32 = k_std_map_get_a108ffd7_u(t_31, v_30.clone(), __nm_t4fedd35a5b9918c4());
{ let __nm_s = t_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_35 = __nm_c2664c713c57c4b46();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_33: Tstrata_types_Json;
let mut t_34: Tstrata_types_Result_b458f903;
v_33 = __f0;
t_34 = k_strata_kernel_json_de_types_ObjectTypeId_8f337c83(v_33);
r_35 = Tstd_Option_6287af5a { v: Arc::new(__nm_Tstd_Option_6287af5a::C1(t_34)) };
}
_ => {
__nm_trap();
}
}
}
x_36 = r_35;
t_37 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_38 = k_std_map_get_a108ffd7_u(t_37, v_30, __nm_t4eb20921f33ca459());
{ let __nm_s = t_38;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_43 = __nm_c65ad18ab9f336134();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_39: Tstrata_types_Json;
let mut t_40: Arc<dyn Fn(Tstrata_types_ObjectAction) -> Arc<dyn Fn(Tstrata_types_ObjectAction) -> Tstd_Ordering>>;
let mut t_41: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_3ca6d467>;
let mut t_42: Tstrata_types_Result_2a77e3f6;
v_39 = __f0;
t_40 = { (Arc::new(move |_a0: Tstrata_types_ObjectAction| -> Arc<dyn Fn(Tstrata_types_ObjectAction) -> Tstd_Ordering> { k_strata_types_ObjectAction_cmp_198a5e85(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectAction) -> Arc<dyn Fn(Tstrata_types_ObjectAction) -> Tstd_Ordering>>) };
t_41 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_3ca6d467 { k_strata_kernel_json_de_types_ObjectAction_cda21969(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_3ca6d467>) };
t_42 = k_strata_kernel_json_de_distinct_set_fac8f326_u(t_40, t_41, v_39);
r_43 = Tstd_Option_583c48b4 { v: Arc::new(__nm_Tstd_Option_583c48b4::C1(t_42)) };
}
_ => {
__nm_trap();
}
}
}
x_44 = r_43;
x_45 = k_strata_kernel_json_de_types_Permission_1770cb94_kf342f14c();
{ let __nm_s = x_36.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6287af5a::C0 => {
r_51 = x_45;
}
__nm_Tstd_Option_6287af5a::C1(__f0) => {
let mut v_46: Tstrata_types_Result_b458f903;
let mut r_50: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_46 = __f0.clone();
{ let __nm_s = v_46;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
r_50 = x_45;
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_48: Arc<String>;
let mut t_49: Tstd_Tuple2_c93ae201;
v_48 = __f0;
t_49 = Tstd_Tuple2_c93ae201 { f_0: __nm_t4fedd35a5b9918c4(), f_1: v_48 };
r_50 = { let mut __t = x_45; let __v = t_49; __nm_push("strata.kernel.json.de.types.Permission", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_51 = r_50;
}
_ => {
__nm_trap();
}
}
}
x_52 = r_51;
{ let __nm_s = x_44.clone();
match &*__nm_s.v {
__nm_Tstd_Option_583c48b4::C0 => {
r_58 = x_52;
}
__nm_Tstd_Option_583c48b4::C1(__f0) => {
let mut v_53: Tstrata_types_Result_2a77e3f6;
let mut r_57: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_53 = __f0.clone();
{ let __nm_s = v_53;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_2a77e3f6::C0(__f0) => {
r_57 = x_52;
}
__nm_Tstrata_types_Result_2a77e3f6::C1(__f0) => {
let mut v_55: Arc<String>;
let mut t_56: Tstd_Tuple2_c93ae201;
v_55 = __f0;
t_56 = Tstd_Tuple2_c93ae201 { f_0: __nm_t4eb20921f33ca459(), f_1: v_55 };
r_57 = { let mut __t = x_52; let __v = t_56; __nm_push("strata.kernel.json.de.types.Permission", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_58 = r_57;
}
_ => {
__nm_trap();
}
}
}
x_59 = r_58;
t_60 = __nm_c144fb41293019ffb();
t_61 = t_60;
t_63 = 0u64;
t_64 = (x_59.len() as u64);
'l_L_65: loop {
__nm_tick("strata.kernel.json.de.types.Permission");
let mut t_62: Tstd_Tuple2_c93ae201;
let mut r_69: Tstd_Option_28373926;
if ((((t_63) >= (t_64)) as u8)) != 0 {
break 'l_L_65;
} else {
}
t_62 = x_59[__nm_ix(t_63)].clone();
{ let __nm_s = t_61.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_69 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_62)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_66: Tstd_Tuple2_c93ae201;
let mut t_67: u8;
let mut r_68: Tstd_Option_28373926;
v_66 = __f0.clone();
t_67 = __nm_slt(&*{t_62.f_0.as_str()}, &*{v_66.f_0});
if (t_67) != 0 {
r_68 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_62)) };
} else {
r_68 = t_61;
}
r_69 = r_68;
}
_ => {
__nm_trap();
}
}
}
t_61 = r_69;
t_63 = (t_63).wrapping_add(1u64);
}
{ let __nm_s = t_61;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_71: Tstrata_types_Result_b458f903;
let mut r_80: Tstrata_types_Result_bc233240;
{ let __nm_s = x_36;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6287af5a::C0 => {
r_71 = k_strata_kernel_json_de_types_Permission_1770cb94_k61bf4727();
}
__nm_Tstd_Option_6287af5a::C1(__f0) => {
let mut v_70: Tstrata_types_Result_b458f903;
v_70 = __f0;
r_71 = v_70;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
let mut v_72: Tstrata_types_ObjectTypeId;
let mut r_74: Tstrata_types_Result_2a77e3f6;
let mut r_78: Tstrata_types_Result_bc233240;
v_72 = __f0;
{ let __nm_s = x_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_583c48b4::C0 => {
r_74 = k_strata_kernel_json_de_types_Permission_1770cb94_k40d5741a();
}
__nm_Tstd_Option_583c48b4::C1(__f0) => {
let mut v_73: Tstrata_types_Result_2a77e3f6;
v_73 = __f0;
r_74 = v_73;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_74;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_2a77e3f6::C0(__f0) => {
let mut v_75: Tstd_Set_ce3f58bf;
let mut t_76: Tstrata_types_Permission;
v_75 = __f0;
t_76 = Tstrata_types_Permission { v: Arc::new(__nm_Tstrata_types_Permission::C1(v_72, v_75)) };
r_78 = Tstrata_types_Result_bc233240 { v: Arc::new(__nm_Tstrata_types_Result_bc233240::C0(t_76)) };
}
__nm_Tstrata_types_Result_2a77e3f6::C1(__f0) => {
let mut v_77: Arc<String>;
v_77 = __f0;
r_78 = Tstrata_types_Result_bc233240 { v: Arc::new(__nm_Tstrata_types_Result_bc233240::C1(v_77)) };
}
_ => {
__nm_trap();
}
}
}
r_80 = r_78;
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_79: Arc<String>;
v_79 = __f0;
r_80 = Tstrata_types_Result_bc233240 { v: Arc::new(__nm_Tstrata_types_Result_bc233240::C1(v_79)) };
}
_ => {
__nm_trap();
}
}
}
r_82 = r_80;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_81: Tstd_Tuple2_c93ae201;
v_81 = __f0;
r_82 = Tstrata_types_Result_bc233240 { v: Arc::new(__nm_Tstrata_types_Result_bc233240::C1(v_81.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_83 = r_82;
}
_ => {
r_83 = k_strata_kernel_json_de_invalid_d44271b7_u(t_18.f_1, __nm_t0028962f4666dbd0());
}
}
}
r_86 = r_83;
} else {
let mut t_84: Arc<String>;
let mut t_85: Arc<String>;
t_84 = __nm_cat(__nm_t8145eac8b439b158(), &*{t_18.f_0});
t_85 = __nm_cat(t_84, &*{"`, expected `Capability` or `Object`"});
r_86 = Tstrata_types_Result_bc233240 { v: Arc::new(__nm_Tstrata_types_Result_bc233240::C1(t_85)) };
}
r_87 = r_86;
}
r_88 = r_87;
} else {
r_88 = k_strata_kernel_json_de_types_Permission_1770cb94_k38882d62();
}
r_89 = r_88;
return r_89;
}

pub fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_3dd5866d {
let mut r_111: Tstrata_types_Result_3dd5866d;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_3: Arc<Vec<Tstrata_types_Json>>;
v_3 = __f0.clone();
r_111 = k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_o0(v_3);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_42: Tstd_Map_3e2222ea;
v_42 = __f0.clone();
r_111 = k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_o1(v_42);
}
_ => {
r_111 = k_strata_kernel_json_de_invalid_326779ac_u(a0, __nm_tb663072b74bfeb15());
}
}
}
return r_111;
}

fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k0c91dea4__nm_init() -> Tstrata_types_Result_358b5592 {
return Tstrata_types_Result_358b5592 { v: Arc::new(__nm_Tstrata_types_Result_358b5592::C1(__nm_t8e072875cd92f040())) };
}

pub fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k0c91dea4() -> Tstrata_types_Result_358b5592 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k0c91dea4, k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k0c91dea4__nm_init)) }

fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k29d4cad9__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k29d4cad9() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k29d4cad9, k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k29d4cad9__nm_init)) }

fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k2be8e4a9__nm_init() -> Tstrata_types_Result_358b5592 {
return Tstrata_types_Result_358b5592 { v: Arc::new(__nm_Tstrata_types_Result_358b5592::C1(__nm_te6f22651150b4177())) };
}

pub fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k2be8e4a9() -> Tstrata_types_Result_358b5592 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k2be8e4a9, k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k2be8e4a9__nm_init)) }

fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k5b66f6e4__nm_init() -> Tstrata_types_Result_1a5dca73 {
return Tstrata_types_Result_1a5dca73 { v: Arc::new(__nm_Tstrata_types_Result_1a5dca73::C1(__nm_t81b9773e69603ab2())) };
}

pub fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k5b66f6e4() -> Tstrata_types_Result_1a5dca73 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k5b66f6e4, k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k5b66f6e4__nm_init)) }

fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k6f3abf9d__nm_init() -> Tstrata_types_Result_f41683d1 {
return Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C1(__nm_t4cc0b98b07ba6f66())) };
}

pub fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k6f3abf9d() -> Tstrata_types_Result_f41683d1 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k6f3abf9d, k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k6f3abf9d__nm_init)) }

fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k7ffa4e37__nm_init() -> Tstrata_types_Result_f41683d1 {
return Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C1(__nm_tf0cc36e28a261099())) };
}

pub fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k7ffa4e37() -> Tstrata_types_Result_f41683d1 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k7ffa4e37, k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k7ffa4e37__nm_init)) }

fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_kbadece06__nm_init() -> Tstrata_types_Result_1a5dca73 {
return Tstrata_types_Result_1a5dca73 { v: Arc::new(__nm_Tstrata_types_Result_1a5dca73::C1(__nm_tb9168f294897a0e9())) };
}

pub fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_kbadece06() -> Tstrata_types_Result_1a5dca73 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_kbadece06, k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_kbadece06__nm_init)) }

pub fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_o0(mut v_3: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_3dd5866d {
let mut x_4: Big;
let mut t_5: Big;
let mut t_6: u8;
let mut r_10: Tstrata_types_Result_358b5592;
let mut x_11: Tstrata_types_Result_358b5592;
let mut r_41: Tstrata_types_Result_3dd5866d;
let mut r_111: Tstrata_types_Result_3dd5866d;
x_4 = __nm_bofu((((v_3.len() as u64)) as u128));
t_5 = Big::S(0i64);
t_6 = __nm_blt(t_5, x_4.clone());
if (t_6) != 0 {
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: Tstrata_types_Json;
t_7 = Big::S(0i64);
t_8 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_7.clone(), Big::S(0i64))) | (__nm_ble(t_8, t_7.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.PersonalDeclaration", &*{"array: out of bounds"});
} else {
}
t_9 = v_3[__nm_ix(((__nm_btos(t_7)) as u64))].clone();
r_10 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd(t_9);
} else {
r_10 = k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k0c91dea4();
}
x_11 = r_10;
{ let __nm_s = x_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_358b5592::C0(__f0) => {
let mut v_12: Tstrata_types_PersonalKind;
let mut t_13: Big;
let mut t_14: u8;
let mut r_18: Tstrata_types_Result_1a5dca73;
let mut x_19: Tstrata_types_Result_1a5dca73;
let mut r_39: Tstrata_types_Result_3dd5866d;
v_12 = __f0;
t_13 = Big::S(1i64);
t_14 = __nm_blt(t_13, x_4.clone());
if (t_14) != 0 {
let mut t_15: Big;
let mut t_16: Big;
let mut t_17: Tstrata_types_Json;
t_15 = Big::S(1i64);
t_16 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_15.clone(), Big::S(0i64))) | (__nm_ble(t_16, t_15.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.PersonalDeclaration", &*{"array: out of bounds"});
} else {
}
t_17 = v_3[__nm_ix(((__nm_btos(t_15)) as u64))].clone();
r_18 = k_strata_kernel_json_de_types_DataSubject_cdd0d3c1(t_17);
} else {
r_18 = k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_kbadece06();
}
x_19 = r_18;
{ let __nm_s = x_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1a5dca73::C0(__f0) => {
let mut v_20: Tstrata_types_DataSubject;
let mut t_21: Big;
let mut t_22: u8;
let mut r_26: Tstrata_types_Result_f41683d1;
let mut x_27: Tstrata_types_Result_f41683d1;
let mut r_37: Tstrata_types_Result_3dd5866d;
v_20 = __f0;
t_21 = Big::S(2i64);
t_22 = __nm_blt(t_21, x_4.clone());
if (t_22) != 0 {
let mut t_23: Big;
let mut t_24: Big;
let mut t_25: Tstrata_types_Json;
t_23 = Big::S(2i64);
t_24 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_23.clone(), Big::S(0i64))) | (__nm_ble(t_24, t_23.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.PersonalDeclaration", &*{"array: out of bounds"});
} else {
}
t_25 = {v_3}[__nm_ix(((__nm_btos(t_23)) as u64))].clone();
r_26 = k_strata_kernel_json_de_bool_96e37f39(t_25);
} else {
r_26 = k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k7ffa4e37();
}
x_27 = r_26;
{ let __nm_s = x_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
let mut v_28: u8;
let mut t_29: Big;
let mut t_30: u8;
let mut r_35: Tstrata_types_Result_3dd5866d;
v_28 = __f0;
t_29 = Big::S(3i64);
t_30 = __nm_blt(t_29, x_4.clone());
if (t_30) != 0 {
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
t_31 = __nm_bdec(x_4);
t_32 = __nm_cat(__nm_t48d9220caae0810f(), &*{t_31});
t_33 = __nm_cat(t_32, &*{", expected fewer elements in array"});
r_35 = Tstrata_types_Result_3dd5866d { v: Arc::new(__nm_Tstrata_types_Result_3dd5866d::C1(t_33)) };
} else {
let mut t_34: Tstrata_types_PersonalDeclaration;
t_34 = Tstrata_types_PersonalDeclaration { f_0: v_12, f_1: v_20, f_2: v_28 };
r_35 = Tstrata_types_Result_3dd5866d { v: Arc::new(__nm_Tstrata_types_Result_3dd5866d::C0(t_34)) };
}
r_37 = r_35;
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
let mut v_36: Arc<String>;
v_36 = __f0;
r_37 = Tstrata_types_Result_3dd5866d { v: Arc::new(__nm_Tstrata_types_Result_3dd5866d::C1(v_36)) };
}
_ => {
__nm_trap();
}
}
}
r_39 = r_37;
}
__nm_Tstrata_types_Result_1a5dca73::C1(__f0) => {
let mut v_38: Arc<String>;
v_38 = __f0;
r_39 = Tstrata_types_Result_3dd5866d { v: Arc::new(__nm_Tstrata_types_Result_3dd5866d::C1(v_38)) };
}
_ => {
__nm_trap();
}
}
}
r_41 = r_39;
}
__nm_Tstrata_types_Result_358b5592::C1(__f0) => {
let mut v_40: Arc<String>;
v_40 = __f0;
r_41 = Tstrata_types_Result_3dd5866d { v: Arc::new(__nm_Tstrata_types_Result_3dd5866d::C1(v_40)) };
}
_ => {
__nm_trap();
}
}
}
r_111 = r_41;
return r_111;
}

pub fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_o1(mut v_42: Tstd_Map_3e2222ea) -> Tstrata_types_Result_3dd5866d {
let mut t_43: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_44: Tstd_Option_3ee93bd4;
let mut r_47: Tstd_Option_1afbf9d3;
let mut x_48: Tstd_Option_1afbf9d3;
let mut t_49: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_50: Tstd_Option_3ee93bd4;
let mut r_53: Tstd_Option_b0464396;
let mut x_54: Tstd_Option_b0464396;
let mut t_55: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_56: Tstd_Option_3ee93bd4;
let mut r_59: Tstd_Option_32fdea85;
let mut x_60: Tstd_Option_32fdea85;
let mut x_61: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_67: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_68: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_74: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_75: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_81: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_82: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_83: Tstd_Option_28373926;
let mut t_84: Tstd_Option_28373926;
let mut t_86: u64;
let mut t_87: u64;
let mut r_110: Tstrata_types_Result_3dd5866d;
let mut r_111: Tstrata_types_Result_3dd5866d;
t_43 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_44 = k_std_map_get_a108ffd7_u(t_43, v_42.clone(), __nm_t08f0939b59186bba());
{ let __nm_s = t_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_47 = __nm_cfb51257b30b1894c();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_45: Tstrata_types_Json;
let mut t_46: Tstrata_types_Result_358b5592;
v_45 = __f0;
t_46 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd(v_45);
r_47 = Tstd_Option_1afbf9d3 { v: Arc::new(__nm_Tstd_Option_1afbf9d3::C1(t_46)) };
}
_ => {
__nm_trap();
}
}
}
x_48 = r_47;
t_49 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_50 = k_std_map_get_a108ffd7_u(t_49, v_42.clone(), __nm_t08e5c3d3622e9594());
{ let __nm_s = t_50;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_53 = __nm_cd9cb80b9fe91b513();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_51: Tstrata_types_Json;
let mut t_52: Tstrata_types_Result_1a5dca73;
v_51 = __f0;
t_52 = k_strata_kernel_json_de_types_DataSubject_cdd0d3c1(v_51);
r_53 = Tstd_Option_b0464396 { v: Arc::new(__nm_Tstd_Option_b0464396::C1(t_52)) };
}
_ => {
__nm_trap();
}
}
}
x_54 = r_53;
t_55 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_56 = k_std_map_get_a108ffd7_u(t_55, v_42, __nm_t8632ec57579142db());
{ let __nm_s = t_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_59 = __nm_c67a5766cf8b0094b();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_57: Tstrata_types_Json;
let mut t_58: Tstrata_types_Result_f41683d1;
v_57 = __f0;
t_58 = k_strata_kernel_json_de_bool_96e37f39(v_57);
r_59 = Tstd_Option_32fdea85 { v: Arc::new(__nm_Tstd_Option_32fdea85::C1(t_58)) };
}
_ => {
__nm_trap();
}
}
}
x_60 = r_59;
x_61 = k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k29d4cad9();
{ let __nm_s = x_48.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1afbf9d3::C0 => {
r_67 = x_61;
}
__nm_Tstd_Option_1afbf9d3::C1(__f0) => {
let mut v_62: Tstrata_types_Result_358b5592;
let mut r_66: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_62 = __f0.clone();
{ let __nm_s = v_62;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_358b5592::C0(__f0) => {
r_66 = x_61;
}
__nm_Tstrata_types_Result_358b5592::C1(__f0) => {
let mut v_64: Arc<String>;
let mut t_65: Tstd_Tuple2_c93ae201;
v_64 = __f0;
t_65 = Tstd_Tuple2_c93ae201 { f_0: __nm_t08f0939b59186bba(), f_1: v_64 };
r_66 = { let mut __t = x_61; let __v = t_65; __nm_push("strata.kernel.json.de.types.PersonalDeclaration", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_67 = r_66;
}
_ => {
__nm_trap();
}
}
}
x_68 = r_67;
{ let __nm_s = x_54.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b0464396::C0 => {
r_74 = x_68;
}
__nm_Tstd_Option_b0464396::C1(__f0) => {
let mut v_69: Tstrata_types_Result_1a5dca73;
let mut r_73: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_69 = __f0.clone();
{ let __nm_s = v_69;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1a5dca73::C0(__f0) => {
r_73 = x_68;
}
__nm_Tstrata_types_Result_1a5dca73::C1(__f0) => {
let mut v_71: Arc<String>;
let mut t_72: Tstd_Tuple2_c93ae201;
v_71 = __f0;
t_72 = Tstd_Tuple2_c93ae201 { f_0: __nm_t08e5c3d3622e9594(), f_1: v_71 };
r_73 = { let mut __t = x_68; let __v = t_72; __nm_push("strata.kernel.json.de.types.PersonalDeclaration", &mut __t, __v); __t };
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
{ let __nm_s = x_60.clone();
match &*__nm_s.v {
__nm_Tstd_Option_32fdea85::C0 => {
r_81 = x_75;
}
__nm_Tstd_Option_32fdea85::C1(__f0) => {
let mut v_76: Tstrata_types_Result_f41683d1;
let mut r_80: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_76 = __f0.clone();
{ let __nm_s = v_76;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
r_80 = x_75;
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
let mut v_78: Arc<String>;
let mut t_79: Tstd_Tuple2_c93ae201;
v_78 = __f0;
t_79 = Tstd_Tuple2_c93ae201 { f_0: __nm_t8632ec57579142db(), f_1: v_78 };
r_80 = { let mut __t = x_75; let __v = t_79; __nm_push("strata.kernel.json.de.types.PersonalDeclaration", &mut __t, __v); __t };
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
t_83 = __nm_c144fb41293019ffb();
t_84 = t_83;
t_86 = 0u64;
t_87 = (x_82.len() as u64);
'l_L_88: loop {
__nm_tick("strata.kernel.json.de.types.PersonalDeclaration");
let mut t_85: Tstd_Tuple2_c93ae201;
let mut r_92: Tstd_Option_28373926;
if ((((t_86) >= (t_87)) as u8)) != 0 {
break 'l_L_88;
} else {
}
t_85 = x_82[__nm_ix(t_86)].clone();
{ let __nm_s = t_84.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_92 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_85)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_89: Tstd_Tuple2_c93ae201;
let mut t_90: u8;
let mut r_91: Tstd_Option_28373926;
v_89 = __f0.clone();
t_90 = __nm_slt(&*{t_85.f_0.as_str()}, &*{v_89.f_0});
if (t_90) != 0 {
r_91 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_85)) };
} else {
r_91 = t_84;
}
r_92 = r_91;
}
_ => {
__nm_trap();
}
}
}
t_84 = r_92;
t_86 = (t_86).wrapping_add(1u64);
}
{ let __nm_s = t_84;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_94: Tstrata_types_Result_358b5592;
let mut r_108: Tstrata_types_Result_3dd5866d;
{ let __nm_s = x_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1afbf9d3::C0 => {
r_94 = k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k2be8e4a9();
}
__nm_Tstd_Option_1afbf9d3::C1(__f0) => {
let mut v_93: Tstrata_types_Result_358b5592;
v_93 = __f0;
r_94 = v_93;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_94;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_358b5592::C0(__f0) => {
let mut v_95: Tstrata_types_PersonalKind;
let mut r_97: Tstrata_types_Result_1a5dca73;
let mut r_106: Tstrata_types_Result_3dd5866d;
v_95 = __f0;
{ let __nm_s = x_54;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b0464396::C0 => {
r_97 = k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k5b66f6e4();
}
__nm_Tstd_Option_b0464396::C1(__f0) => {
let mut v_96: Tstrata_types_Result_1a5dca73;
v_96 = __f0;
r_97 = v_96;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_97;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1a5dca73::C0(__f0) => {
let mut v_98: Tstrata_types_DataSubject;
let mut r_100: Tstrata_types_Result_f41683d1;
let mut r_104: Tstrata_types_Result_3dd5866d;
v_98 = __f0;
{ let __nm_s = x_60;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_32fdea85::C0 => {
r_100 = k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k6f3abf9d();
}
__nm_Tstd_Option_32fdea85::C1(__f0) => {
let mut v_99: Tstrata_types_Result_f41683d1;
v_99 = __f0;
r_100 = v_99;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_100;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
let mut v_101: u8;
let mut t_102: Tstrata_types_PersonalDeclaration;
v_101 = __f0;
t_102 = Tstrata_types_PersonalDeclaration { f_0: v_95, f_1: v_98, f_2: v_101 };
r_104 = Tstrata_types_Result_3dd5866d { v: Arc::new(__nm_Tstrata_types_Result_3dd5866d::C0(t_102)) };
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
let mut v_103: Arc<String>;
v_103 = __f0;
r_104 = Tstrata_types_Result_3dd5866d { v: Arc::new(__nm_Tstrata_types_Result_3dd5866d::C1(v_103)) };
}
_ => {
__nm_trap();
}
}
}
r_106 = r_104;
}
__nm_Tstrata_types_Result_1a5dca73::C1(__f0) => {
let mut v_105: Arc<String>;
v_105 = __f0;
r_106 = Tstrata_types_Result_3dd5866d { v: Arc::new(__nm_Tstrata_types_Result_3dd5866d::C1(v_105)) };
}
_ => {
__nm_trap();
}
}
}
r_108 = r_106;
}
__nm_Tstrata_types_Result_358b5592::C1(__f0) => {
let mut v_107: Arc<String>;
v_107 = __f0;
r_108 = Tstrata_types_Result_3dd5866d { v: Arc::new(__nm_Tstrata_types_Result_3dd5866d::C1(v_107)) };
}
_ => {
__nm_trap();
}
}
}
r_110 = r_108;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_109: Tstd_Tuple2_c93ae201;
v_109 = __f0;
r_110 = Tstrata_types_Result_3dd5866d { v: Arc::new(__nm_Tstrata_types_Result_3dd5866d::C1(v_109.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_111 = r_110;
return r_111;
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_358b5592 {
let mut r_138: Tstrata_types_Result_358b5592;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_2: Arc<String>;
v_2 = __f0.clone();
r_138 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_o0(v_2);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_31: Tstd_Map_3e2222ea;
v_31 = __f0.clone();
r_138 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_o1(v_31);
}
_ => {
r_138 = k_strata_kernel_json_de_invalid_0bc36b24_u(a0, __nm_t433218495f2dcbde());
}
}
}
return r_138;
}

fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k1b92bff1__nm_init() -> Tstrata_types_Result_358b5592 {
let mut t_0: Tstrata_types_PersonalKind;
t_0 = __nm_c0b9d789df8baee31();
return Tstrata_types_Result_358b5592 { v: Arc::new(__nm_Tstrata_types_Result_358b5592::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k1b92bff1() -> Tstrata_types_Result_358b5592 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k1b92bff1, k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k1b92bff1__nm_init)) }

fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k2581304c__nm_init() -> Tstrata_types_Result_358b5592 {
let mut t_0: Tstrata_types_PersonalKind;
t_0 = __nm_cf41e63b780d03150();
return Tstrata_types_Result_358b5592 { v: Arc::new(__nm_Tstrata_types_Result_358b5592::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k2581304c() -> Tstrata_types_Result_358b5592 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k2581304c, k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k2581304c__nm_init)) }

fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k3bb6edb9__nm_init() -> Tstrata_types_Result_358b5592 {
let mut t_0: Tstrata_types_PersonalKind;
t_0 = __nm_c8d709dab145e751d();
return Tstrata_types_Result_358b5592 { v: Arc::new(__nm_Tstrata_types_Result_358b5592::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k3bb6edb9() -> Tstrata_types_Result_358b5592 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k3bb6edb9, k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k3bb6edb9__nm_init)) }

fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k3ed74cb1__nm_init() -> Tstrata_types_Result_358b5592 {
let mut t_0: Tstrata_types_PersonalKind;
t_0 = __nm_c29fa84ffe1abc170();
return Tstrata_types_Result_358b5592 { v: Arc::new(__nm_Tstrata_types_Result_358b5592::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k3ed74cb1() -> Tstrata_types_Result_358b5592 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k3ed74cb1, k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k3ed74cb1__nm_init)) }

fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k536a69e2__nm_init() -> Tstrata_types_Result_358b5592 {
let mut t_0: Tstrata_types_PersonalKind;
t_0 = __nm_c2b241ca35e6451db();
return Tstrata_types_Result_358b5592 { v: Arc::new(__nm_Tstrata_types_Result_358b5592::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k536a69e2() -> Tstrata_types_Result_358b5592 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k536a69e2, k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k536a69e2__nm_init)) }

fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k82f917af__nm_init() -> Tstrata_types_Result_358b5592 {
let mut t_0: Tstrata_types_PersonalKind;
t_0 = __nm_c8ebcb35396bd7041();
return Tstrata_types_Result_358b5592 { v: Arc::new(__nm_Tstrata_types_Result_358b5592::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k82f917af() -> Tstrata_types_Result_358b5592 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k82f917af, k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k82f917af__nm_init)) }

fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kaafcc5a3__nm_init() -> Tstrata_types_Result_358b5592 {
let mut t_0: Tstrata_types_PersonalKind;
t_0 = __nm_c93549dafc4371e72();
return Tstrata_types_Result_358b5592 { v: Arc::new(__nm_Tstrata_types_Result_358b5592::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kaafcc5a3() -> Tstrata_types_Result_358b5592 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kaafcc5a3, k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kaafcc5a3__nm_init)) }

fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kc61b3fb5__nm_init() -> Tstrata_types_Result_358b5592 {
let mut t_0: Tstrata_types_PersonalKind;
t_0 = __nm_cc5186b54e15a72a0();
return Tstrata_types_Result_358b5592 { v: Arc::new(__nm_Tstrata_types_Result_358b5592::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kc61b3fb5() -> Tstrata_types_Result_358b5592 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kc61b3fb5, k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kc61b3fb5__nm_init)) }

fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kc8a2544c__nm_init() -> Tstrata_types_Result_358b5592 {
let mut t_0: Tstrata_types_PersonalKind;
t_0 = __nm_cdc2d3c15fea4201d();
return Tstrata_types_Result_358b5592 { v: Arc::new(__nm_Tstrata_types_Result_358b5592::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kc8a2544c() -> Tstrata_types_Result_358b5592 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kc8a2544c, k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kc8a2544c__nm_init)) }

fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kccbcb28e__nm_init() -> Tstrata_types_Result_358b5592 {
return Tstrata_types_Result_358b5592 { v: Arc::new(__nm_Tstrata_types_Result_358b5592::C1(__nm_tb0520e1a5a85dd8e())) };
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kccbcb28e() -> Tstrata_types_Result_358b5592 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kccbcb28e, k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kccbcb28e__nm_init)) }

fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kdbdcef10__nm_init() -> Tstrata_types_Result_358b5592 {
let mut t_0: Tstrata_types_PersonalKind;
t_0 = __nm_ce7157f0ebc9a9589();
return Tstrata_types_Result_358b5592 { v: Arc::new(__nm_Tstrata_types_Result_358b5592::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kdbdcef10() -> Tstrata_types_Result_358b5592 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kdbdcef10, k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kdbdcef10__nm_init)) }

fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kf5b91987__nm_init() -> Tstrata_types_Result_358b5592 {
let mut t_0: Tstrata_types_PersonalKind;
t_0 = __nm_c581ac0bc267c5cbf();
return Tstrata_types_Result_358b5592 { v: Arc::new(__nm_Tstrata_types_Result_358b5592::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kf5b91987() -> Tstrata_types_Result_358b5592 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kf5b91987, k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kf5b91987__nm_init)) }

fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kfb9c1fb5__nm_init() -> Tstrata_types_Result_358b5592 {
let mut t_0: Tstrata_types_PersonalKind;
t_0 = __nm_c0ecaacdd52536b36();
return Tstrata_types_Result_358b5592 { v: Arc::new(__nm_Tstrata_types_Result_358b5592::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kfb9c1fb5() -> Tstrata_types_Result_358b5592 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kfb9c1fb5, k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kfb9c1fb5__nm_init)) }

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_o0(mut v_2: Arc<String>) -> Tstrata_types_Result_358b5592 {
let mut x_3: Arc<String>;
let mut t_4: u8;
let mut r_29: Tstrata_types_Result_358b5592;
let mut r_138: Tstrata_types_Result_358b5592;
x_3 = v_2;
t_4 = __nm_seq(&*{x_3.as_str()}, &*{"name"});
if (t_4) != 0 {
r_29 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k1b92bff1();
} else {
let mut t_5: u8;
let mut r_28: Tstrata_types_Result_358b5592;
t_5 = __nm_seq(&*{x_3.as_str()}, &*{"email-address"});
if (t_5) != 0 {
r_28 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kf5b91987();
} else {
let mut t_6: u8;
let mut r_27: Tstrata_types_Result_358b5592;
t_6 = __nm_seq(&*{x_3.as_str()}, &*{"phone-number"});
if (t_6) != 0 {
r_27 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k3ed74cb1();
} else {
let mut t_7: u8;
let mut r_26: Tstrata_types_Result_358b5592;
t_7 = __nm_seq(&*{x_3.as_str()}, &*{"postal-address"});
if (t_7) != 0 {
r_26 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k82f917af();
} else {
let mut t_8: u8;
let mut r_25: Tstrata_types_Result_358b5592;
t_8 = __nm_seq(&*{x_3.as_str()}, &*{"identifier"});
if (t_8) != 0 {
r_25 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k3bb6edb9();
} else {
let mut t_9: u8;
let mut r_24: Tstrata_types_Result_358b5592;
t_9 = __nm_seq(&*{x_3.as_str()}, &*{"date-of-birth"});
if (t_9) != 0 {
r_24 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kdbdcef10();
} else {
let mut t_10: u8;
let mut r_23: Tstrata_types_Result_358b5592;
t_10 = __nm_seq(&*{x_3.as_str()}, &*{"location"});
if (t_10) != 0 {
r_23 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kfb9c1fb5();
} else {
let mut t_11: u8;
let mut r_22: Tstrata_types_Result_358b5592;
t_11 = __nm_seq(&*{x_3.as_str()}, &*{"financial"});
if (t_11) != 0 {
r_22 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k2581304c();
} else {
let mut t_12: u8;
let mut r_21: Tstrata_types_Result_358b5592;
t_12 = __nm_seq(&*{x_3.as_str()}, &*{"special-category"});
if (t_12) != 0 {
r_21 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kc61b3fb5();
} else {
let mut t_13: u8;
let mut r_20: Tstrata_types_Result_358b5592;
t_13 = __nm_seq(&*{x_3.as_str()}, &*{"free-text"});
if (t_13) != 0 {
r_20 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kc8a2544c();
} else {
let mut t_14: u8;
let mut r_19: Tstrata_types_Result_358b5592;
t_14 = __nm_seq(&*{x_3.as_str()}, &*{"file"});
if (t_14) != 0 {
r_19 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kaafcc5a3();
} else {
let mut t_15: u8;
let mut r_18: Tstrata_types_Result_358b5592;
t_15 = __nm_seq(&*{x_3.as_str()}, &*{"other"});
if (t_15) != 0 {
r_18 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k536a69e2();
} else {
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
t_16 = __nm_cat(__nm_t8145eac8b439b158(), &*{x_3});
t_17 = __nm_cat(t_16, &*{"`, expected one of `name`, `email-address`, `phone-number`, `postal-address`, `identifier`, `date-of-birth`, `location`, `financial`, `special-category`, `free-text`, `file`, `other`"});
r_18 = Tstrata_types_Result_358b5592 { v: Arc::new(__nm_Tstrata_types_Result_358b5592::C1(t_17)) };
}
r_19 = r_18;
}
r_20 = r_19;
}
r_21 = r_20;
}
r_22 = r_21;
}
r_23 = r_22;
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
r_29 = r_28;
}
r_138 = r_29;
return r_138;
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_o1(mut v_31: Tstd_Map_3e2222ea) -> Tstrata_types_Result_358b5592 {
let mut t_32: Big;
let mut t_33: Big;
let mut t_34: u8;
let mut r_137: Tstrata_types_Result_358b5592;
let mut r_138: Tstrata_types_Result_358b5592;
t_32 = k_std_map_size_a9803e75(v_31.clone());
t_33 = Big::S(1i64);
t_34 = __nm_beq(t_32, t_33);
if (t_34) != 0 {
let mut t_35: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_36: Big;
let mut t_37: Big;
let mut t_38: Tstd_Tuple2_10f8778a;
let mut t_39: u8;
let mut r_136: Tstrata_types_Result_358b5592;
t_35 = k_std_map_entries_cdcfb600(v_31);
t_36 = Big::S(0i64);
t_37 = __nm_bofu((((t_35.len() as u64)) as u128));
if (((__nm_blt(t_36.clone(), Big::S(0i64))) | (__nm_ble(t_37, t_36.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.PersonalKind", &*{"array: out of bounds"});
} else {
}
t_38 = {t_35}[__nm_ix(((__nm_btos(t_36)) as u64))].clone();
t_39 = __nm_seq(&*{t_38.f_0.as_str()}, &*{"name"});
if (t_39) != 0 {
let mut r_45: Tstrata_types_Result_358b5592;
{ let __nm_s = t_38.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_45 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k1b92bff1();
}
_ => {
r_45 = k_strata_kernel_json_de_invalid_0bc36b24_u(t_38.f_1, __nm_tdf174922d38a9e92());
}
}
}
r_136 = r_45;
} else {
let mut t_46: u8;
let mut r_135: Tstrata_types_Result_358b5592;
t_46 = __nm_seq(&*{t_38.f_0.as_str()}, &*{"email-address"});
if (t_46) != 0 {
let mut r_52: Tstrata_types_Result_358b5592;
{ let __nm_s = t_38.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_52 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kf5b91987();
}
_ => {
r_52 = k_strata_kernel_json_de_invalid_0bc36b24_u(t_38.f_1, __nm_tdf174922d38a9e92());
}
}
}
r_135 = r_52;
} else {
let mut t_53: u8;
let mut r_134: Tstrata_types_Result_358b5592;
t_53 = __nm_seq(&*{t_38.f_0.as_str()}, &*{"phone-number"});
if (t_53) != 0 {
let mut r_59: Tstrata_types_Result_358b5592;
{ let __nm_s = t_38.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_59 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k3ed74cb1();
}
_ => {
r_59 = k_strata_kernel_json_de_invalid_0bc36b24_u(t_38.f_1, __nm_tdf174922d38a9e92());
}
}
}
r_134 = r_59;
} else {
let mut t_60: u8;
let mut r_133: Tstrata_types_Result_358b5592;
t_60 = __nm_seq(&*{t_38.f_0.as_str()}, &*{"postal-address"});
if (t_60) != 0 {
let mut r_66: Tstrata_types_Result_358b5592;
{ let __nm_s = t_38.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_66 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k82f917af();
}
_ => {
r_66 = k_strata_kernel_json_de_invalid_0bc36b24_u(t_38.f_1, __nm_tdf174922d38a9e92());
}
}
}
r_133 = r_66;
} else {
let mut t_67: u8;
let mut r_132: Tstrata_types_Result_358b5592;
t_67 = __nm_seq(&*{t_38.f_0.as_str()}, &*{"identifier"});
if (t_67) != 0 {
let mut r_73: Tstrata_types_Result_358b5592;
{ let __nm_s = t_38.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_73 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k3bb6edb9();
}
_ => {
r_73 = k_strata_kernel_json_de_invalid_0bc36b24_u(t_38.f_1, __nm_tdf174922d38a9e92());
}
}
}
r_132 = r_73;
} else {
let mut t_74: u8;
let mut r_131: Tstrata_types_Result_358b5592;
t_74 = __nm_seq(&*{t_38.f_0.as_str()}, &*{"date-of-birth"});
if (t_74) != 0 {
let mut r_80: Tstrata_types_Result_358b5592;
{ let __nm_s = t_38.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_80 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kdbdcef10();
}
_ => {
r_80 = k_strata_kernel_json_de_invalid_0bc36b24_u(t_38.f_1, __nm_tdf174922d38a9e92());
}
}
}
r_131 = r_80;
} else {
let mut t_81: u8;
let mut r_130: Tstrata_types_Result_358b5592;
t_81 = __nm_seq(&*{t_38.f_0.as_str()}, &*{"location"});
if (t_81) != 0 {
let mut r_87: Tstrata_types_Result_358b5592;
{ let __nm_s = t_38.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_87 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kfb9c1fb5();
}
_ => {
r_87 = k_strata_kernel_json_de_invalid_0bc36b24_u(t_38.f_1, __nm_tdf174922d38a9e92());
}
}
}
r_130 = r_87;
} else {
let mut t_88: u8;
let mut r_129: Tstrata_types_Result_358b5592;
t_88 = __nm_seq(&*{t_38.f_0.as_str()}, &*{"financial"});
if (t_88) != 0 {
let mut r_94: Tstrata_types_Result_358b5592;
{ let __nm_s = t_38.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_94 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k2581304c();
}
_ => {
r_94 = k_strata_kernel_json_de_invalid_0bc36b24_u(t_38.f_1, __nm_tdf174922d38a9e92());
}
}
}
r_129 = r_94;
} else {
let mut t_95: u8;
let mut r_128: Tstrata_types_Result_358b5592;
t_95 = __nm_seq(&*{t_38.f_0.as_str()}, &*{"special-category"});
if (t_95) != 0 {
let mut r_101: Tstrata_types_Result_358b5592;
{ let __nm_s = t_38.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_101 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kc61b3fb5();
}
_ => {
r_101 = k_strata_kernel_json_de_invalid_0bc36b24_u(t_38.f_1, __nm_tdf174922d38a9e92());
}
}
}
r_128 = r_101;
} else {
let mut t_102: u8;
let mut r_127: Tstrata_types_Result_358b5592;
t_102 = __nm_seq(&*{t_38.f_0.as_str()}, &*{"free-text"});
if (t_102) != 0 {
let mut r_108: Tstrata_types_Result_358b5592;
{ let __nm_s = t_38.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_108 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kc8a2544c();
}
_ => {
r_108 = k_strata_kernel_json_de_invalid_0bc36b24_u(t_38.f_1, __nm_tdf174922d38a9e92());
}
}
}
r_127 = r_108;
} else {
let mut t_109: u8;
let mut r_126: Tstrata_types_Result_358b5592;
t_109 = __nm_seq(&*{t_38.f_0.as_str()}, &*{"file"});
if (t_109) != 0 {
let mut r_115: Tstrata_types_Result_358b5592;
{ let __nm_s = t_38.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_115 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kaafcc5a3();
}
_ => {
r_115 = k_strata_kernel_json_de_invalid_0bc36b24_u(t_38.f_1, __nm_tdf174922d38a9e92());
}
}
}
r_126 = r_115;
} else {
let mut t_116: u8;
let mut r_125: Tstrata_types_Result_358b5592;
t_116 = __nm_seq(&*{t_38.f_0.as_str()}, &*{"other"});
if (t_116) != 0 {
let mut r_122: Tstrata_types_Result_358b5592;
{ let __nm_s = t_38.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_122 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k536a69e2();
}
_ => {
r_122 = k_strata_kernel_json_de_invalid_0bc36b24_u(t_38.f_1, __nm_tdf174922d38a9e92());
}
}
}
r_125 = r_122;
} else {
let mut t_123: Arc<String>;
let mut t_124: Arc<String>;
t_123 = __nm_cat(__nm_t8145eac8b439b158(), &*{t_38.f_0});
t_124 = __nm_cat(t_123, &*{"`, expected one of `name`, `email-address`, `phone-number`, `postal-address`, `identifier`, `date-of-birth`, `location`, `financial`, `special-category`, `free-text`, `file`, `other`"});
r_125 = Tstrata_types_Result_358b5592 { v: Arc::new(__nm_Tstrata_types_Result_358b5592::C1(t_124)) };
}
r_126 = r_125;
}
r_127 = r_126;
}
r_128 = r_127;
}
r_129 = r_128;
}
r_130 = r_129;
}
r_131 = r_130;
}
r_132 = r_131;
}
r_133 = r_132;
}
r_134 = r_133;
}
r_135 = r_134;
}
r_136 = r_135;
}
r_137 = r_136;
} else {
r_137 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kccbcb28e();
}
r_138 = r_137;
return r_138;
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_cb6346e9 {
let mut r_173: Tstrata_types_Result_cb6346e9;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_3: Arc<Vec<Tstrata_types_Json>>;
v_3 = __f0.clone();
r_173 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_o0(v_3);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_65: Tstd_Map_3e2222ea;
v_65 = __f0.clone();
r_173 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_o1(v_65);
}
_ => {
r_173 = k_strata_kernel_json_de_invalid_777f1552_u(a0, __nm_td7892d6cb997bf75());
}
}
}
return r_173;
}

fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k30b285a8__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k30b285a8() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k30b285a8, k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k30b285a8__nm_init)) }

fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k4874bf81__nm_init() -> Tstrata_types_Result_9f986ba3 {
return Tstrata_types_Result_9f986ba3 { v: Arc::new(__nm_Tstrata_types_Result_9f986ba3::C1(__nm_teb7f746cf12280ef())) };
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k4874bf81() -> Tstrata_types_Result_9f986ba3 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k4874bf81, k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k4874bf81__nm_init)) }

fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k523c1e1d__nm_init() -> Tstrata_types_Result_5d158359 {
return Tstrata_types_Result_5d158359 { v: Arc::new(__nm_Tstrata_types_Result_5d158359::C1(__nm_te28b950d8c7e756a())) };
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k523c1e1d() -> Tstrata_types_Result_5d158359 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k523c1e1d, k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k523c1e1d__nm_init)) }

fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k5f2d1af3__nm_init() -> Tstrata_types_Result_83f102d8 {
return Tstrata_types_Result_83f102d8 { v: Arc::new(__nm_Tstrata_types_Result_83f102d8::C1(__nm_t99445b6fcd402a7e())) };
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k5f2d1af3() -> Tstrata_types_Result_83f102d8 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k5f2d1af3, k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k5f2d1af3__nm_init)) }

fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k6c7c936d__nm_init() -> Tstrata_types_Result_165047e6 {
return Tstrata_types_Result_165047e6 { v: Arc::new(__nm_Tstrata_types_Result_165047e6::C1(__nm_tbefa13d98c6c6222())) };
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k6c7c936d() -> Tstrata_types_Result_165047e6 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k6c7c936d, k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k6c7c936d__nm_init)) }

fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k8bdeeae1__nm_init() -> Tstrata_types_Result_165047e6 {
return Tstrata_types_Result_165047e6 { v: Arc::new(__nm_Tstrata_types_Result_165047e6::C1(__nm_tf48f99093085d72a())) };
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k8bdeeae1() -> Tstrata_types_Result_165047e6 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k8bdeeae1, k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k8bdeeae1__nm_init)) }

fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kbe997276__nm_init() -> Tstrata_types_Result_c643d33e {
return Tstrata_types_Result_c643d33e { v: Arc::new(__nm_Tstrata_types_Result_c643d33e::C1(__nm_t9157f1df17d5407a())) };
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kbe997276() -> Tstrata_types_Result_c643d33e { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kbe997276, k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kbe997276__nm_init)) }

fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kc08a9dd4__nm_init() -> Tstrata_types_Result_83f102d8 {
return Tstrata_types_Result_83f102d8 { v: Arc::new(__nm_Tstrata_types_Result_83f102d8::C1(__nm_t3274f4f4907c5246())) };
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kc08a9dd4() -> Tstrata_types_Result_83f102d8 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kc08a9dd4, k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kc08a9dd4__nm_init)) }

fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kc4fa8ac0__nm_init() -> Tstrata_types_Result_5d158359 {
return Tstrata_types_Result_5d158359 { v: Arc::new(__nm_Tstrata_types_Result_5d158359::C1(__nm_tc7767cca0977c447())) };
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kc4fa8ac0() -> Tstrata_types_Result_5d158359 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kc4fa8ac0, k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kc4fa8ac0__nm_init)) }

fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_ke315855b__nm_init() -> Tstrata_types_Result_9f986ba3 {
let mut t_0: Tstd_Option_28e54c83;
t_0 = __nm_c1cb97e7aea4839a7();
return Tstrata_types_Result_9f986ba3 { v: Arc::new(__nm_Tstrata_types_Result_9f986ba3::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_ke315855b() -> Tstrata_types_Result_9f986ba3 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_ke315855b, k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_ke315855b__nm_init)) }

fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kea58b716__nm_init() -> Tstrata_types_Result_c643d33e {
return Tstrata_types_Result_c643d33e { v: Arc::new(__nm_Tstrata_types_Result_c643d33e::C1(__nm_t2b04c6083bc9ef50())) };
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kea58b716() -> Tstrata_types_Result_c643d33e { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kea58b716, k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kea58b716__nm_init)) }

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_o0(mut v_3: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_cb6346e9 {
let mut x_4: Big;
let mut t_5: Big;
let mut t_6: u8;
let mut r_10: Tstrata_types_Result_5d158359;
let mut x_11: Tstrata_types_Result_5d158359;
let mut r_64: Tstrata_types_Result_cb6346e9;
let mut r_173: Tstrata_types_Result_cb6346e9;
x_4 = __nm_bofu((((v_3.len() as u64)) as u128));
t_5 = Big::S(0i64);
t_6 = __nm_blt(t_5, x_4.clone());
if (t_6) != 0 {
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: Tstrata_types_Json;
t_7 = Big::S(0i64);
t_8 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_7.clone(), Big::S(0i64))) | (__nm_ble(t_8, t_7.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.PolicyDef", &*{"array: out of bounds"});
} else {
}
t_9 = v_3[__nm_ix(((__nm_btos(t_7)) as u64))].clone();
r_10 = k_strata_kernel_json_de_types_PolicyId_b286ac58(t_9);
} else {
r_10 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k523c1e1d();
}
x_11 = r_10;
{ let __nm_s = x_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5d158359::C0(__f0) => {
let mut v_12: Tstrata_types_PolicyId;
let mut t_13: Big;
let mut t_14: u8;
let mut r_18: Tstrata_types_Result_165047e6;
let mut x_19: Tstrata_types_Result_165047e6;
let mut r_62: Tstrata_types_Result_cb6346e9;
v_12 = __f0;
t_13 = Big::S(1i64);
t_14 = __nm_blt(t_13, x_4.clone());
if (t_14) != 0 {
let mut t_15: Big;
let mut t_16: Big;
let mut t_17: Tstrata_types_Json;
t_15 = Big::S(1i64);
t_16 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_15.clone(), Big::S(0i64))) | (__nm_ble(t_16, t_15.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.PolicyDef", &*{"array: out of bounds"});
} else {
}
t_17 = v_3[__nm_ix(((__nm_btos(t_15)) as u64))].clone();
r_18 = k_strata_kernel_json_de_types_RoleId_69fd356f(t_17);
} else {
r_18 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k6c7c936d();
}
x_19 = r_18;
{ let __nm_s = x_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_165047e6::C0(__f0) => {
let mut v_20: Tstrata_types_RoleId;
let mut t_21: Big;
let mut t_22: u8;
let mut r_26: Tstrata_types_Result_c643d33e;
let mut x_27: Tstrata_types_Result_c643d33e;
let mut r_60: Tstrata_types_Result_cb6346e9;
v_20 = __f0;
t_21 = Big::S(2i64);
t_22 = __nm_blt(t_21, x_4.clone());
if (t_22) != 0 {
let mut t_23: Big;
let mut t_24: Big;
let mut t_25: Tstrata_types_Json;
t_23 = Big::S(2i64);
t_24 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_23.clone(), Big::S(0i64))) | (__nm_ble(t_24, t_23.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.PolicyDef", &*{"array: out of bounds"});
} else {
}
t_25 = v_3[__nm_ix(((__nm_btos(t_23)) as u64))].clone();
r_26 = k_strata_kernel_json_de_types_Resource_2c6aaa6f(t_25);
} else {
r_26 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kbe997276();
}
x_27 = r_26;
{ let __nm_s = x_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c643d33e::C0(__f0) => {
let mut v_28: Tstrata_types_Resource;
let mut t_29: Big;
let mut t_30: u8;
let mut r_36: Tstrata_types_Result_83f102d8;
let mut x_37: Tstrata_types_Result_83f102d8;
let mut r_58: Tstrata_types_Result_cb6346e9;
v_28 = __f0;
t_29 = Big::S(3i64);
t_30 = __nm_blt(t_29, x_4.clone());
if (t_30) != 0 {
let mut t_31: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>;
let mut t_32: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_5e924abe>;
let mut t_33: Big;
let mut t_34: Big;
let mut t_35: Tstrata_types_Json;
t_31 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_32 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_5e924abe { k_strata_kernel_json_de_types_Action_64bc68af(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_5e924abe>) };
t_33 = Big::S(3i64);
t_34 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_33.clone(), Big::S(0i64))) | (__nm_ble(t_34, t_33.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.PolicyDef", &*{"array: out of bounds"});
} else {
}
t_35 = v_3[__nm_ix(((__nm_btos(t_33)) as u64))].clone();
r_36 = k_strata_kernel_json_de_distinct_set_70addb41_u(t_31, t_32, t_35);
} else {
r_36 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kc08a9dd4();
}
x_37 = r_36;
{ let __nm_s = x_37;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_83f102d8::C0(__f0) => {
let mut v_38: Tstd_Set_52c34521;
let mut t_39: Big;
let mut t_40: u8;
let mut r_45: Tstrata_types_Result_9f986ba3;
let mut x_46: Tstrata_types_Result_9f986ba3;
let mut r_56: Tstrata_types_Result_cb6346e9;
v_38 = __f0;
t_39 = Big::S(4i64);
t_40 = __nm_blt(t_39, x_4.clone());
if (t_40) != 0 {
let mut t_41: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>;
let mut t_42: Big;
let mut t_43: Big;
let mut t_44: Tstrata_types_Json;
t_41 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_51e0da99 { k_strata_kernel_json_de_types_Expr_5fe5a722(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>) };
t_42 = Big::S(4i64);
t_43 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_42.clone(), Big::S(0i64))) | (__nm_ble(t_43, t_42.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.PolicyDef", &*{"array: out of bounds"});
} else {
}
t_44 = {v_3}[__nm_ix(((__nm_btos(t_42)) as u64))].clone();
r_45 = k_strata_kernel_json_de_option_2f131468_u(t_41, t_44);
} else {
r_45 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k4874bf81();
}
x_46 = r_45;
{ let __nm_s = x_46;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
let mut v_47: Tstd_Option_28e54c83;
let mut t_48: Big;
let mut t_49: u8;
let mut r_54: Tstrata_types_Result_cb6346e9;
v_47 = __f0;
t_48 = Big::S(5i64);
t_49 = __nm_blt(t_48, x_4.clone());
if (t_49) != 0 {
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
t_50 = __nm_bdec(x_4);
t_51 = __nm_cat(__nm_t48d9220caae0810f(), &*{t_50});
t_52 = __nm_cat(t_51, &*{", expected fewer elements in array"});
r_54 = Tstrata_types_Result_cb6346e9 { v: Arc::new(__nm_Tstrata_types_Result_cb6346e9::C1(t_52)) };
} else {
let mut t_53: Tstrata_types_PolicyDef;
t_53 = Tstrata_types_PolicyDef { f_0: v_12, f_1: v_20, f_2: v_28, f_3: v_38, f_4: v_47 };
r_54 = Tstrata_types_Result_cb6346e9 { v: Arc::new(__nm_Tstrata_types_Result_cb6346e9::C0(t_53)) };
}
r_56 = r_54;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
let mut v_55: Arc<String>;
v_55 = __f0;
r_56 = Tstrata_types_Result_cb6346e9 { v: Arc::new(__nm_Tstrata_types_Result_cb6346e9::C1(v_55)) };
}
_ => {
__nm_trap();
}
}
}
r_58 = r_56;
}
__nm_Tstrata_types_Result_83f102d8::C1(__f0) => {
let mut v_57: Arc<String>;
v_57 = __f0;
r_58 = Tstrata_types_Result_cb6346e9 { v: Arc::new(__nm_Tstrata_types_Result_cb6346e9::C1(v_57)) };
}
_ => {
__nm_trap();
}
}
}
r_60 = r_58;
}
__nm_Tstrata_types_Result_c643d33e::C1(__f0) => {
let mut v_59: Arc<String>;
v_59 = __f0;
r_60 = Tstrata_types_Result_cb6346e9 { v: Arc::new(__nm_Tstrata_types_Result_cb6346e9::C1(v_59)) };
}
_ => {
__nm_trap();
}
}
}
r_62 = r_60;
}
__nm_Tstrata_types_Result_165047e6::C1(__f0) => {
let mut v_61: Arc<String>;
v_61 = __f0;
r_62 = Tstrata_types_Result_cb6346e9 { v: Arc::new(__nm_Tstrata_types_Result_cb6346e9::C1(v_61)) };
}
_ => {
__nm_trap();
}
}
}
r_64 = r_62;
}
__nm_Tstrata_types_Result_5d158359::C1(__f0) => {
let mut v_63: Arc<String>;
v_63 = __f0;
r_64 = Tstrata_types_Result_cb6346e9 { v: Arc::new(__nm_Tstrata_types_Result_cb6346e9::C1(v_63)) };
}
_ => {
__nm_trap();
}
}
}
r_173 = r_64;
return r_173;
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_o1(mut v_65: Tstd_Map_3e2222ea) -> Tstrata_types_Result_cb6346e9 {
let mut t_66: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_67: Tstd_Option_3ee93bd4;
let mut r_70: Tstd_Option_d861ee37;
let mut x_71: Tstd_Option_d861ee37;
let mut t_72: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_73: Tstd_Option_3ee93bd4;
let mut r_76: Tstd_Option_89987043;
let mut x_77: Tstd_Option_89987043;
let mut t_78: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_79: Tstd_Option_3ee93bd4;
let mut r_82: Tstd_Option_e6684ec1;
let mut x_83: Tstd_Option_e6684ec1;
let mut t_84: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_85: Tstd_Option_3ee93bd4;
let mut r_90: Tstd_Option_2c04f038;
let mut x_91: Tstd_Option_2c04f038;
let mut t_92: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_93: Tstd_Option_3ee93bd4;
let mut r_97: Tstd_Option_ac79e080;
let mut x_98: Tstd_Option_ac79e080;
let mut x_99: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_105: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_106: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_112: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_113: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_119: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_120: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_126: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_127: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_133: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_134: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_135: Tstd_Option_28373926;
let mut t_136: Tstd_Option_28373926;
let mut t_138: u64;
let mut t_139: u64;
let mut r_172: Tstrata_types_Result_cb6346e9;
let mut r_173: Tstrata_types_Result_cb6346e9;
t_66 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_67 = k_std_map_get_a108ffd7_u(t_66, v_65.clone(), __nm_tfde4253a55b7c4de());
{ let __nm_s = t_67;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_70 = __nm_c9e379bf9c158589b();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_68: Tstrata_types_Json;
let mut t_69: Tstrata_types_Result_5d158359;
v_68 = __f0;
t_69 = k_strata_kernel_json_de_types_PolicyId_b286ac58(v_68);
r_70 = Tstd_Option_d861ee37 { v: Arc::new(__nm_Tstd_Option_d861ee37::C1(t_69)) };
}
_ => {
__nm_trap();
}
}
}
x_71 = r_70;
t_72 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_73 = k_std_map_get_a108ffd7_u(t_72, v_65.clone(), __nm_t2553fbc59d76041a());
{ let __nm_s = t_73;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_76 = __nm_c772b669c3a5c9201();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_74: Tstrata_types_Json;
let mut t_75: Tstrata_types_Result_165047e6;
v_74 = __f0;
t_75 = k_strata_kernel_json_de_types_RoleId_69fd356f(v_74);
r_76 = Tstd_Option_89987043 { v: Arc::new(__nm_Tstd_Option_89987043::C1(t_75)) };
}
_ => {
__nm_trap();
}
}
}
x_77 = r_76;
t_78 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_79 = k_std_map_get_a108ffd7_u(t_78, v_65.clone(), __nm_td6b8d9a1c545a43f());
{ let __nm_s = t_79;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_82 = __nm_c2ec72ed0ae7ebf44();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_80: Tstrata_types_Json;
let mut t_81: Tstrata_types_Result_c643d33e;
v_80 = __f0;
t_81 = k_strata_kernel_json_de_types_Resource_2c6aaa6f(v_80);
r_82 = Tstd_Option_e6684ec1 { v: Arc::new(__nm_Tstd_Option_e6684ec1::C1(t_81)) };
}
_ => {
__nm_trap();
}
}
}
x_83 = r_82;
t_84 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_85 = k_std_map_get_a108ffd7_u(t_84, v_65.clone(), __nm_t4eb20921f33ca459());
{ let __nm_s = t_85;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_90 = __nm_c5766f15a8d03c1b2();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_86: Tstrata_types_Json;
let mut t_87: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>;
let mut t_88: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_5e924abe>;
let mut t_89: Tstrata_types_Result_83f102d8;
v_86 = __f0;
t_87 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_88 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_5e924abe { k_strata_kernel_json_de_types_Action_64bc68af(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_5e924abe>) };
t_89 = k_strata_kernel_json_de_distinct_set_70addb41_u(t_87, t_88, v_86);
r_90 = Tstd_Option_2c04f038 { v: Arc::new(__nm_Tstd_Option_2c04f038::C1(t_89)) };
}
_ => {
__nm_trap();
}
}
}
x_91 = r_90;
t_92 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_93 = k_std_map_get_a108ffd7_u(t_92, v_65, __nm_taac851aa4442229d());
{ let __nm_s = t_93;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_97 = __nm_c2c20d611f64605f5();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_94: Tstrata_types_Json;
let mut t_95: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>;
let mut t_96: Tstrata_types_Result_9f986ba3;
v_94 = __f0;
t_95 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_51e0da99 { k_strata_kernel_json_de_types_Expr_5fe5a722(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>) };
t_96 = k_strata_kernel_json_de_option_2f131468_u(t_95, v_94);
r_97 = Tstd_Option_ac79e080 { v: Arc::new(__nm_Tstd_Option_ac79e080::C1(t_96)) };
}
_ => {
__nm_trap();
}
}
}
x_98 = r_97;
x_99 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k30b285a8();
{ let __nm_s = x_71.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d861ee37::C0 => {
r_105 = x_99;
}
__nm_Tstd_Option_d861ee37::C1(__f0) => {
let mut v_100: Tstrata_types_Result_5d158359;
let mut r_104: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_100 = __f0.clone();
{ let __nm_s = v_100;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5d158359::C0(__f0) => {
r_104 = x_99;
}
__nm_Tstrata_types_Result_5d158359::C1(__f0) => {
let mut v_102: Arc<String>;
let mut t_103: Tstd_Tuple2_c93ae201;
v_102 = __f0;
t_103 = Tstd_Tuple2_c93ae201 { f_0: __nm_tfde4253a55b7c4de(), f_1: v_102 };
r_104 = { let mut __t = x_99; let __v = t_103; __nm_push("strata.kernel.json.de.types.PolicyDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_105 = r_104;
}
_ => {
__nm_trap();
}
}
}
x_106 = r_105;
{ let __nm_s = x_77.clone();
match &*__nm_s.v {
__nm_Tstd_Option_89987043::C0 => {
r_112 = x_106;
}
__nm_Tstd_Option_89987043::C1(__f0) => {
let mut v_107: Tstrata_types_Result_165047e6;
let mut r_111: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_107 = __f0.clone();
{ let __nm_s = v_107;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_165047e6::C0(__f0) => {
r_111 = x_106;
}
__nm_Tstrata_types_Result_165047e6::C1(__f0) => {
let mut v_109: Arc<String>;
let mut t_110: Tstd_Tuple2_c93ae201;
v_109 = __f0;
t_110 = Tstd_Tuple2_c93ae201 { f_0: __nm_t2553fbc59d76041a(), f_1: v_109 };
r_111 = { let mut __t = x_106; let __v = t_110; __nm_push("strata.kernel.json.de.types.PolicyDef", &mut __t, __v); __t };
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
{ let __nm_s = x_83.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e6684ec1::C0 => {
r_119 = x_113;
}
__nm_Tstd_Option_e6684ec1::C1(__f0) => {
let mut v_114: Tstrata_types_Result_c643d33e;
let mut r_118: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_114 = __f0.clone();
{ let __nm_s = v_114;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c643d33e::C0(__f0) => {
r_118 = x_113;
}
__nm_Tstrata_types_Result_c643d33e::C1(__f0) => {
let mut v_116: Arc<String>;
let mut t_117: Tstd_Tuple2_c93ae201;
v_116 = __f0;
t_117 = Tstd_Tuple2_c93ae201 { f_0: __nm_td6b8d9a1c545a43f(), f_1: v_116 };
r_118 = { let mut __t = x_113; let __v = t_117; __nm_push("strata.kernel.json.de.types.PolicyDef", &mut __t, __v); __t };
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
{ let __nm_s = x_91.clone();
match &*__nm_s.v {
__nm_Tstd_Option_2c04f038::C0 => {
r_126 = x_120;
}
__nm_Tstd_Option_2c04f038::C1(__f0) => {
let mut v_121: Tstrata_types_Result_83f102d8;
let mut r_125: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_121 = __f0.clone();
{ let __nm_s = v_121;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_83f102d8::C0(__f0) => {
r_125 = x_120;
}
__nm_Tstrata_types_Result_83f102d8::C1(__f0) => {
let mut v_123: Arc<String>;
let mut t_124: Tstd_Tuple2_c93ae201;
v_123 = __f0;
t_124 = Tstd_Tuple2_c93ae201 { f_0: __nm_t4eb20921f33ca459(), f_1: v_123 };
r_125 = { let mut __t = x_120; let __v = t_124; __nm_push("strata.kernel.json.de.types.PolicyDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_126 = r_125;
}
_ => {
__nm_trap();
}
}
}
x_127 = r_126;
{ let __nm_s = x_98.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac79e080::C0 => {
r_133 = x_127;
}
__nm_Tstd_Option_ac79e080::C1(__f0) => {
let mut v_128: Tstrata_types_Result_9f986ba3;
let mut r_132: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_128 = __f0.clone();
{ let __nm_s = v_128;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
r_132 = x_127;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
let mut v_130: Arc<String>;
let mut t_131: Tstd_Tuple2_c93ae201;
v_130 = __f0;
t_131 = Tstd_Tuple2_c93ae201 { f_0: __nm_taac851aa4442229d(), f_1: v_130 };
r_132 = { let mut __t = x_127; let __v = t_131; __nm_push("strata.kernel.json.de.types.PolicyDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_133 = r_132;
}
_ => {
__nm_trap();
}
}
}
x_134 = r_133;
t_135 = __nm_c144fb41293019ffb();
t_136 = t_135;
t_138 = 0u64;
t_139 = (x_134.len() as u64);
'l_L_140: loop {
__nm_tick("strata.kernel.json.de.types.PolicyDef");
let mut t_137: Tstd_Tuple2_c93ae201;
let mut r_144: Tstd_Option_28373926;
if ((((t_138) >= (t_139)) as u8)) != 0 {
break 'l_L_140;
} else {
}
t_137 = x_134[__nm_ix(t_138)].clone();
{ let __nm_s = t_136.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_144 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_137)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_141: Tstd_Tuple2_c93ae201;
let mut t_142: u8;
let mut r_143: Tstd_Option_28373926;
v_141 = __f0.clone();
t_142 = __nm_slt(&*{t_137.f_0.as_str()}, &*{v_141.f_0});
if (t_142) != 0 {
r_143 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_137)) };
} else {
r_143 = t_136;
}
r_144 = r_143;
}
_ => {
__nm_trap();
}
}
}
t_136 = r_144;
t_138 = (t_138).wrapping_add(1u64);
}
{ let __nm_s = t_136;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
r_172 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_o2(x_71, x_77, x_83, x_91, x_98);
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_171: Tstd_Tuple2_c93ae201;
v_171 = __f0;
r_172 = Tstrata_types_Result_cb6346e9 { v: Arc::new(__nm_Tstrata_types_Result_cb6346e9::C1(v_171.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_173 = r_172;
return r_173;
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_o2(mut x_71: Tstd_Option_d861ee37, mut x_77: Tstd_Option_89987043, mut x_83: Tstd_Option_e6684ec1, mut x_91: Tstd_Option_2c04f038, mut x_98: Tstd_Option_ac79e080) -> Tstrata_types_Result_cb6346e9 {
let mut r_146: Tstrata_types_Result_5d158359;
let mut r_170: Tstrata_types_Result_cb6346e9;
let mut r_172: Tstrata_types_Result_cb6346e9;
{ let __nm_s = x_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d861ee37::C0 => {
r_146 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kc4fa8ac0();
}
__nm_Tstd_Option_d861ee37::C1(__f0) => {
let mut v_145: Tstrata_types_Result_5d158359;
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
__nm_Tstrata_types_Result_5d158359::C0(__f0) => {
let mut v_147: Tstrata_types_PolicyId;
let mut r_149: Tstrata_types_Result_165047e6;
let mut r_168: Tstrata_types_Result_cb6346e9;
v_147 = __f0;
{ let __nm_s = x_77;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_89987043::C0 => {
r_149 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k8bdeeae1();
}
__nm_Tstd_Option_89987043::C1(__f0) => {
let mut v_148: Tstrata_types_Result_165047e6;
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
__nm_Tstrata_types_Result_165047e6::C0(__f0) => {
let mut v_150: Tstrata_types_RoleId;
let mut r_152: Tstrata_types_Result_c643d33e;
let mut r_166: Tstrata_types_Result_cb6346e9;
v_150 = __f0;
{ let __nm_s = x_83;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e6684ec1::C0 => {
r_152 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kea58b716();
}
__nm_Tstd_Option_e6684ec1::C1(__f0) => {
let mut v_151: Tstrata_types_Result_c643d33e;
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
__nm_Tstrata_types_Result_c643d33e::C0(__f0) => {
let mut v_153: Tstrata_types_Resource;
let mut r_155: Tstrata_types_Result_83f102d8;
let mut r_164: Tstrata_types_Result_cb6346e9;
v_153 = __f0;
{ let __nm_s = x_91;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c04f038::C0 => {
r_155 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k5f2d1af3();
}
__nm_Tstd_Option_2c04f038::C1(__f0) => {
let mut v_154: Tstrata_types_Result_83f102d8;
v_154 = __f0;
r_155 = v_154;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_155;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_83f102d8::C0(__f0) => {
let mut v_156: Tstd_Set_52c34521;
let mut r_158: Tstrata_types_Result_9f986ba3;
let mut r_162: Tstrata_types_Result_cb6346e9;
v_156 = __f0;
{ let __nm_s = x_98;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac79e080::C0 => {
r_158 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_ke315855b();
}
__nm_Tstd_Option_ac79e080::C1(__f0) => {
let mut v_157: Tstrata_types_Result_9f986ba3;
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
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
let mut v_159: Tstd_Option_28e54c83;
let mut t_160: Tstrata_types_PolicyDef;
v_159 = __f0;
t_160 = Tstrata_types_PolicyDef { f_0: v_147, f_1: v_150, f_2: v_153, f_3: v_156, f_4: v_159 };
r_162 = Tstrata_types_Result_cb6346e9 { v: Arc::new(__nm_Tstrata_types_Result_cb6346e9::C0(t_160)) };
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
let mut v_161: Arc<String>;
v_161 = __f0;
r_162 = Tstrata_types_Result_cb6346e9 { v: Arc::new(__nm_Tstrata_types_Result_cb6346e9::C1(v_161)) };
}
_ => {
__nm_trap();
}
}
}
r_164 = r_162;
}
__nm_Tstrata_types_Result_83f102d8::C1(__f0) => {
let mut v_163: Arc<String>;
v_163 = __f0;
r_164 = Tstrata_types_Result_cb6346e9 { v: Arc::new(__nm_Tstrata_types_Result_cb6346e9::C1(v_163)) };
}
_ => {
__nm_trap();
}
}
}
r_166 = r_164;
}
__nm_Tstrata_types_Result_c643d33e::C1(__f0) => {
let mut v_165: Arc<String>;
v_165 = __f0;
r_166 = Tstrata_types_Result_cb6346e9 { v: Arc::new(__nm_Tstrata_types_Result_cb6346e9::C1(v_165)) };
}
_ => {
__nm_trap();
}
}
}
r_168 = r_166;
}
__nm_Tstrata_types_Result_165047e6::C1(__f0) => {
let mut v_167: Arc<String>;
v_167 = __f0;
r_168 = Tstrata_types_Result_cb6346e9 { v: Arc::new(__nm_Tstrata_types_Result_cb6346e9::C1(v_167)) };
}
_ => {
__nm_trap();
}
}
}
r_170 = r_168;
}
__nm_Tstrata_types_Result_5d158359::C1(__f0) => {
let mut v_169: Arc<String>;
v_169 = __f0;
r_170 = Tstrata_types_Result_cb6346e9 { v: Arc::new(__nm_Tstrata_types_Result_cb6346e9::C1(v_169)) };
}
_ => {
__nm_trap();
}
}
}
r_172 = r_170;
return r_172;
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_adbf4d23 {
let mut r_289: Tstrata_types_Result_adbf4d23;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_3: Arc<Vec<Tstrata_types_Json>>;
v_3 = __f0.clone();
r_289 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_o0(v_3);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_107: Tstd_Map_3e2222ea;
v_107 = __f0.clone();
r_289 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_o4(v_107);
}
_ => {
r_289 = k_strata_kernel_json_de_invalid_8f169f7f_u(a0, __nm_td9d96cb8d1dc2af2());
}
}
}
return r_289;
}

fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_k02a56648__nm_init() -> Tstrata_types_Result_d2fe202b {
let mut t_0: Tstd_Option_ac72a09a;
t_0 = __nm_ce976b50b3a22bcf2();
return Tstrata_types_Result_d2fe202b { v: Arc::new(__nm_Tstrata_types_Result_d2fe202b::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_k02a56648() -> Tstrata_types_Result_d2fe202b { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_PublicationD_f9560b7c_k02a56648, k_strata_kernel_json_de_types_PublicationD_f9560b7c_k02a56648__nm_init)) }

fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_k3702b72c__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(__nm_tae65e0d5ecb5b2a7())) };
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_k3702b72c() -> Tstrata_types_Result_bf59562b { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_PublicationD_f9560b7c_k3702b72c, k_strata_kernel_json_de_types_PublicationD_f9560b7c_k3702b72c__nm_init)) }

fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_k43b1b5bc__nm_init() -> Tstrata_types_Result_fda84735 {
return Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(__nm_tc2a74d988dc39fe1())) };
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_k43b1b5bc() -> Tstrata_types_Result_fda84735 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_PublicationD_f9560b7c_k43b1b5bc, k_strata_kernel_json_de_types_PublicationD_f9560b7c_k43b1b5bc__nm_init)) }

fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_k5c696f25__nm_init() -> Tstrata_types_Result_fda84735 {
return Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(__nm_t2f69cb01e0038a13())) };
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_k5c696f25() -> Tstrata_types_Result_fda84735 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_PublicationD_f9560b7c_k5c696f25, k_strata_kernel_json_de_types_PublicationD_f9560b7c_k5c696f25__nm_init)) }

fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_k79276d53__nm_init() -> Tstrata_types_Result_af9d5fe1 {
let mut t_0: Tstd_Option_e67dac91;
t_0 = __nm_c7d08040f59e2978b();
return Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_k79276d53() -> Tstrata_types_Result_af9d5fe1 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_PublicationD_f9560b7c_k79276d53, k_strata_kernel_json_de_types_PublicationD_f9560b7c_k79276d53__nm_init)) }

fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_ka2f073e6__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(__nm_t66a99ee02ba02744())) };
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_ka2f073e6() -> Tstrata_types_Result_bf59562b { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_PublicationD_f9560b7c_ka2f073e6, k_strata_kernel_json_de_types_PublicationD_f9560b7c_ka2f073e6__nm_init)) }

fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_kb472aeca__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(__nm_t6828536a8a927c96())) };
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_kb472aeca() -> Tstrata_types_Result_bf59562b { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_PublicationD_f9560b7c_kb472aeca, k_strata_kernel_json_de_types_PublicationD_f9560b7c_kb472aeca__nm_init)) }

fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_kcd94ba19__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_kcd94ba19() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_PublicationD_f9560b7c_kcd94ba19, k_strata_kernel_json_de_types_PublicationD_f9560b7c_kcd94ba19__nm_init)) }

fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_kdc4d07dd__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(__nm_t02d14cd2362231c2())) };
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_kdc4d07dd() -> Tstrata_types_Result_bf59562b { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_PublicationD_f9560b7c_kdc4d07dd, k_strata_kernel_json_de_types_PublicationD_f9560b7c_kdc4d07dd__nm_init)) }

fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_ke8a8a151__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(__nm_tba0407c8172dc2f1())) };
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_ke8a8a151() -> Tstrata_types_Result_bf59562b { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_PublicationD_f9560b7c_ke8a8a151, k_strata_kernel_json_de_types_PublicationD_f9560b7c_ke8a8a151__nm_init)) }

fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_keabf8532__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(__nm_t1d1ab85876bff785())) };
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_keabf8532() -> Tstrata_types_Result_bf59562b { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_PublicationD_f9560b7c_keabf8532, k_strata_kernel_json_de_types_PublicationD_f9560b7c_keabf8532__nm_init)) }

fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_kf5b4eff3__nm_init() -> Tstrata_types_Result_a266d81e {
let mut t_0: Tstd_Option_95a49c0d;
t_0 = __nm_cb3a1ad033d2d701e();
return Tstrata_types_Result_a266d81e { v: Arc::new(__nm_Tstrata_types_Result_a266d81e::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_kf5b4eff3() -> Tstrata_types_Result_a266d81e { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_PublicationD_f9560b7c_kf5b4eff3, k_strata_kernel_json_de_types_PublicationD_f9560b7c_kf5b4eff3__nm_init)) }

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_o0(mut v_3: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_adbf4d23 {
let mut x_4: Big;
let mut t_5: Big;
let mut t_6: u8;
let mut r_10: Tstrata_types_Result_fda84735;
let mut x_11: Tstrata_types_Result_fda84735;
let mut r_106: Tstrata_types_Result_adbf4d23;
let mut r_289: Tstrata_types_Result_adbf4d23;
x_4 = __nm_bofu((((v_3.len() as u64)) as u128));
t_5 = Big::S(0i64);
t_6 = __nm_blt(t_5, x_4.clone());
if (t_6) != 0 {
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: Tstrata_types_Json;
t_7 = Big::S(0i64);
t_8 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_7.clone(), Big::S(0i64))) | (__nm_ble(t_8, t_7.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.PublicationDef", &*{"array: out of bounds"});
} else {
}
t_9 = v_3[__nm_ix(((__nm_btos(t_7)) as u64))].clone();
r_10 = k_strata_kernel_json_de_types_FieldId_b1ab4992(t_9);
} else {
r_10 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_k43b1b5bc();
}
x_11 = r_10;
{ let __nm_s = x_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
let mut v_12: Tstrata_types_FieldId;
v_12 = __f0;
r_106 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_o1(x_4, v_3, v_12);
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
let mut v_105: Arc<String>;
v_105 = __f0;
r_106 = Tstrata_types_Result_adbf4d23 { v: Arc::new(__nm_Tstrata_types_Result_adbf4d23::C1(v_105)) };
}
_ => {
__nm_trap();
}
}
}
r_289 = r_106;
return r_289;
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_o1(mut x_4: Big, mut v_3: Arc<Vec<Tstrata_types_Json>>, mut v_12: Tstrata_types_FieldId) -> Tstrata_types_Result_adbf4d23 {
let mut t_13: Big;
let mut t_14: u8;
let mut r_18: Tstrata_types_Result_bf59562b;
let mut x_19: Tstrata_types_Result_bf59562b;
let mut r_104: Tstrata_types_Result_adbf4d23;
let mut r_106: Tstrata_types_Result_adbf4d23;
t_13 = Big::S(1i64);
t_14 = __nm_blt(t_13, x_4.clone());
if (t_14) != 0 {
let mut t_15: Big;
let mut t_16: Big;
let mut t_17: Tstrata_types_Json;
t_15 = Big::S(1i64);
t_16 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_15.clone(), Big::S(0i64))) | (__nm_ble(t_16, t_15.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.PublicationDef", &*{"array: out of bounds"});
} else {
}
t_17 = v_3[__nm_ix(((__nm_btos(t_15)) as u64))].clone();
r_18 = k_strata_kernel_json_de_str_172dcb3a(t_17);
} else {
r_18 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_ke8a8a151();
}
x_19 = r_18;
{ let __nm_s = x_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_20: Arc<String>;
v_20 = __f0;
r_104 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_o2(x_4, v_3, v_12, v_20);
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_103: Arc<String>;
v_103 = __f0;
r_104 = Tstrata_types_Result_adbf4d23 { v: Arc::new(__nm_Tstrata_types_Result_adbf4d23::C1(v_103)) };
}
_ => {
__nm_trap();
}
}
}
r_106 = r_104;
return r_106;
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_o10(mut v_162: Tstrata_types_Json) -> Tstd_Option_cd06b2a2 {
let mut t_163: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_164: Tstrata_types_Result_af9d5fe1;
let mut r_165: Tstd_Option_cd06b2a2;
t_163 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_164 = k_strata_kernel_json_de_option_4b37a427_u(t_163, v_162);
r_165 = Tstd_Option_cd06b2a2 { v: Arc::new(__nm_Tstd_Option_cd06b2a2::C1(t_164)) };
return r_165;
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_o11(mut v_168: Tstrata_types_Result_fda84735, mut x_167: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_172: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_173: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_168;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
r_172 = x_167;
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
let mut v_170: Arc<String>;
let mut t_171: Tstd_Tuple2_c93ae201;
v_170 = __f0;
t_171 = Tstd_Tuple2_c93ae201 { f_0: __nm_ta5022c37584ba8ba(), f_1: v_170 };
r_172 = { let mut __t = x_167; let __v = t_171; __nm_push("strata.kernel.json.de.types.PublicationDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_173 = r_172;
return r_173;
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_o12(mut v_175: Tstrata_types_Result_bf59562b, mut x_174: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_179: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_180: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_175;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_179 = x_174;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_177: Arc<String>;
let mut t_178: Tstd_Tuple2_c93ae201;
v_177 = __f0;
t_178 = Tstd_Tuple2_c93ae201 { f_0: __nm_t73e1ba5feb5a9c4d(), f_1: v_177 };
r_179 = { let mut __t = x_174; let __v = t_178; __nm_push("strata.kernel.json.de.types.PublicationDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_180 = r_179;
return r_180;
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_o13(mut v_182: Tstrata_types_Result_bf59562b, mut x_181: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_186: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_187: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_182;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_186 = x_181;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_184: Arc<String>;
let mut t_185: Tstd_Tuple2_c93ae201;
v_184 = __f0;
t_185 = Tstd_Tuple2_c93ae201 { f_0: __nm_t74b467cb121e181c(), f_1: v_184 };
r_186 = { let mut __t = x_181; let __v = t_185; __nm_push("strata.kernel.json.de.types.PublicationDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_187 = r_186;
return r_187;
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_o14(mut v_189: Tstrata_types_Result_bf59562b, mut x_188: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_193: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_194: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_189;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_193 = x_188;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_191: Arc<String>;
let mut t_192: Tstd_Tuple2_c93ae201;
v_191 = __f0;
t_192 = Tstd_Tuple2_c93ae201 { f_0: __nm_t1d694e1849029594(), f_1: v_191 };
r_193 = { let mut __t = x_188; let __v = t_192; __nm_push("strata.kernel.json.de.types.PublicationDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_194 = r_193;
return r_194;
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_o15(mut v_196: Tstrata_types_Result_d2fe202b, mut x_195: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_200: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_201: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_196;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d2fe202b::C0(__f0) => {
r_200 = x_195;
}
__nm_Tstrata_types_Result_d2fe202b::C1(__f0) => {
let mut v_198: Arc<String>;
let mut t_199: Tstd_Tuple2_c93ae201;
v_198 = __f0;
t_199 = Tstd_Tuple2_c93ae201 { f_0: __nm_tf1bc5df6ef05d80c(), f_1: v_198 };
r_200 = { let mut __t = x_195; let __v = t_199; __nm_push("strata.kernel.json.de.types.PublicationDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_201 = r_200;
return r_201;
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_o16(mut v_203: Tstrata_types_Result_d2fe202b, mut x_202: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_207: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_208: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_203;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d2fe202b::C0(__f0) => {
r_207 = x_202;
}
__nm_Tstrata_types_Result_d2fe202b::C1(__f0) => {
let mut v_205: Arc<String>;
let mut t_206: Tstd_Tuple2_c93ae201;
v_205 = __f0;
t_206 = Tstd_Tuple2_c93ae201 { f_0: __nm_tf496d955f1887b2c(), f_1: v_205 };
r_207 = { let mut __t = x_202; let __v = t_206; __nm_push("strata.kernel.json.de.types.PublicationDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_208 = r_207;
return r_208;
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_o17(mut v_210: Tstrata_types_Result_af9d5fe1, mut x_209: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_214: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_215: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_210;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
r_214 = x_209;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_212: Arc<String>;
let mut t_213: Tstd_Tuple2_c93ae201;
v_212 = __f0;
t_213 = Tstd_Tuple2_c93ae201 { f_0: __nm_te419bbbe292df03b(), f_1: v_212 };
r_214 = { let mut __t = x_209; let __v = t_213; __nm_push("strata.kernel.json.de.types.PublicationDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_215 = r_214;
return r_215;
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_o18(mut v_217: Tstrata_types_Result_a266d81e, mut x_216: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_221: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_222: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_217;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a266d81e::C0(__f0) => {
r_221 = x_216;
}
__nm_Tstrata_types_Result_a266d81e::C1(__f0) => {
let mut v_219: Arc<String>;
let mut t_220: Tstd_Tuple2_c93ae201;
v_219 = __f0;
t_220 = Tstd_Tuple2_c93ae201 { f_0: __nm_teac6c07bdd4bdac9(), f_1: v_219 };
r_221 = { let mut __t = x_216; let __v = t_220; __nm_push("strata.kernel.json.de.types.PublicationDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_222 = r_221;
return r_222;
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_o19(mut v_224: Tstrata_types_Result_af9d5fe1, mut x_223: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_228: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_229: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_224;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
r_228 = x_223;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_226: Arc<String>;
let mut t_227: Tstd_Tuple2_c93ae201;
v_226 = __f0;
t_227 = Tstd_Tuple2_c93ae201 { f_0: __nm_t78ef427f436ac9c1(), f_1: v_226 };
r_228 = { let mut __t = x_223; let __v = t_227; __nm_push("strata.kernel.json.de.types.PublicationDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_229 = r_228;
return r_229;
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_o2(mut x_4: Big, mut v_3: Arc<Vec<Tstrata_types_Json>>, mut v_12: Tstrata_types_FieldId, mut v_20: Arc<String>) -> Tstrata_types_Result_adbf4d23 {
let mut t_21: Big;
let mut t_22: u8;
let mut r_26: Tstrata_types_Result_bf59562b;
let mut x_27: Tstrata_types_Result_bf59562b;
let mut r_102: Tstrata_types_Result_adbf4d23;
let mut r_104: Tstrata_types_Result_adbf4d23;
t_21 = Big::S(2i64);
t_22 = __nm_blt(t_21, x_4.clone());
if (t_22) != 0 {
let mut t_23: Big;
let mut t_24: Big;
let mut t_25: Tstrata_types_Json;
t_23 = Big::S(2i64);
t_24 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_23.clone(), Big::S(0i64))) | (__nm_ble(t_24, t_23.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.PublicationDef", &*{"array: out of bounds"});
} else {
}
t_25 = v_3[__nm_ix(((__nm_btos(t_23)) as u64))].clone();
r_26 = k_strata_kernel_json_de_str_172dcb3a(t_25);
} else {
r_26 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_ka2f073e6();
}
x_27 = r_26;
{ let __nm_s = x_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_28: Arc<String>;
v_28 = __f0;
r_102 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_o3(x_4, v_3, v_12, v_20, v_28);
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_101: Arc<String>;
v_101 = __f0;
r_102 = Tstrata_types_Result_adbf4d23 { v: Arc::new(__nm_Tstrata_types_Result_adbf4d23::C1(v_101)) };
}
_ => {
__nm_trap();
}
}
}
r_104 = r_102;
return r_104;
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_o20(mut t_233: Tstd_Tuple2_c93ae201, mut v_237: Tstd_Tuple2_c93ae201, mut t_232: Tstd_Option_28373926) -> Tstd_Option_28373926 {
let mut t_238: u8;
let mut r_239: Tstd_Option_28373926;
let mut r_240: Tstd_Option_28373926;
t_238 = __nm_slt(&*{t_233.f_0.as_str()}, &*{v_237.f_0});
if (t_238) != 0 {
r_239 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_233)) };
} else {
r_239 = t_232;
}
r_240 = r_239;
return r_240;
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_o3(mut x_4: Big, mut v_3: Arc<Vec<Tstrata_types_Json>>, mut v_12: Tstrata_types_FieldId, mut v_20: Arc<String>, mut v_28: Arc<String>) -> Tstrata_types_Result_adbf4d23 {
let mut t_29: Big;
let mut t_30: u8;
let mut r_34: Tstrata_types_Result_bf59562b;
let mut x_35: Tstrata_types_Result_bf59562b;
let mut r_100: Tstrata_types_Result_adbf4d23;
let mut r_102: Tstrata_types_Result_adbf4d23;
t_29 = Big::S(3i64);
t_30 = __nm_blt(t_29, x_4.clone());
if (t_30) != 0 {
let mut t_31: Big;
let mut t_32: Big;
let mut t_33: Tstrata_types_Json;
t_31 = Big::S(3i64);
t_32 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_31.clone(), Big::S(0i64))) | (__nm_ble(t_32, t_31.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.PublicationDef", &*{"array: out of bounds"});
} else {
}
t_33 = v_3[__nm_ix(((__nm_btos(t_31)) as u64))].clone();
r_34 = k_strata_kernel_json_de_str_172dcb3a(t_33);
} else {
r_34 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_keabf8532();
}
x_35 = r_34;
{ let __nm_s = x_35;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_36: Arc<String>;
let mut t_37: Big;
let mut t_38: u8;
let mut r_43: Tstrata_types_Result_d2fe202b;
let mut x_44: Tstrata_types_Result_d2fe202b;
let mut r_98: Tstrata_types_Result_adbf4d23;
v_36 = __f0;
t_37 = Big::S(4i64);
t_38 = __nm_blt(t_37, x_4.clone());
if (t_38) != 0 {
let mut t_39: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_40: Big;
let mut t_41: Big;
let mut t_42: Tstrata_types_Json;
t_39 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_40 = Big::S(4i64);
t_41 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_40.clone(), Big::S(0i64))) | (__nm_ble(t_41, t_40.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.PublicationDef", &*{"array: out of bounds"});
} else {
}
t_42 = v_3[__nm_ix(((__nm_btos(t_40)) as u64))].clone();
r_43 = k_strata_kernel_json_de_option_67999e6b_u(t_39, t_42);
} else {
r_43 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_k02a56648();
}
x_44 = r_43;
{ let __nm_s = x_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d2fe202b::C0(__f0) => {
let mut v_45: Tstd_Option_ac72a09a;
let mut t_46: Big;
let mut t_47: u8;
let mut r_52: Tstrata_types_Result_d2fe202b;
let mut x_53: Tstrata_types_Result_d2fe202b;
let mut r_96: Tstrata_types_Result_adbf4d23;
v_45 = __f0;
t_46 = Big::S(5i64);
t_47 = __nm_blt(t_46, x_4.clone());
if (t_47) != 0 {
let mut t_48: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_49: Big;
let mut t_50: Big;
let mut t_51: Tstrata_types_Json;
t_48 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_49 = Big::S(5i64);
t_50 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_49.clone(), Big::S(0i64))) | (__nm_ble(t_50, t_49.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.PublicationDef", &*{"array: out of bounds"});
} else {
}
t_51 = v_3[__nm_ix(((__nm_btos(t_49)) as u64))].clone();
r_52 = k_strata_kernel_json_de_option_67999e6b_u(t_48, t_51);
} else {
r_52 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_k02a56648();
}
x_53 = r_52;
{ let __nm_s = x_53;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d2fe202b::C0(__f0) => {
let mut v_54: Tstd_Option_ac72a09a;
let mut t_55: Big;
let mut t_56: u8;
let mut r_61: Tstrata_types_Result_af9d5fe1;
let mut x_62: Tstrata_types_Result_af9d5fe1;
let mut r_94: Tstrata_types_Result_adbf4d23;
v_54 = __f0;
t_55 = Big::S(6i64);
t_56 = __nm_blt(t_55, x_4.clone());
if (t_56) != 0 {
let mut t_57: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_58: Big;
let mut t_59: Big;
let mut t_60: Tstrata_types_Json;
t_57 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_58 = Big::S(6i64);
t_59 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_58.clone(), Big::S(0i64))) | (__nm_ble(t_59, t_58.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.PublicationDef", &*{"array: out of bounds"});
} else {
}
t_60 = v_3[__nm_ix(((__nm_btos(t_58)) as u64))].clone();
r_61 = k_strata_kernel_json_de_option_4b37a427_u(t_57, t_60);
} else {
r_61 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_k79276d53();
}
x_62 = r_61;
{ let __nm_s = x_62;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
let mut v_63: Tstd_Option_e67dac91;
let mut t_64: Big;
let mut t_65: u8;
let mut r_70: Tstrata_types_Result_a266d81e;
let mut x_71: Tstrata_types_Result_a266d81e;
let mut r_92: Tstrata_types_Result_adbf4d23;
v_63 = __f0;
t_64 = Big::S(7i64);
t_65 = __nm_blt(t_64, x_4.clone());
if (t_65) != 0 {
let mut t_66: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_d86628b4>;
let mut t_67: Big;
let mut t_68: Big;
let mut t_69: Tstrata_types_Json;
t_66 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_d86628b4 { k_strata_kernel_json_de_types_WorkflowId_4cd8060c(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_d86628b4>) };
t_67 = Big::S(7i64);
t_68 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_67.clone(), Big::S(0i64))) | (__nm_ble(t_68, t_67.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.PublicationDef", &*{"array: out of bounds"});
} else {
}
t_69 = v_3[__nm_ix(((__nm_btos(t_67)) as u64))].clone();
r_70 = k_strata_kernel_json_de_option_152c8352_u(t_66, t_69);
} else {
r_70 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_kf5b4eff3();
}
x_71 = r_70;
{ let __nm_s = x_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a266d81e::C0(__f0) => {
let mut v_72: Tstd_Option_95a49c0d;
let mut t_73: Big;
let mut t_74: u8;
let mut r_79: Tstrata_types_Result_af9d5fe1;
let mut x_80: Tstrata_types_Result_af9d5fe1;
let mut r_90: Tstrata_types_Result_adbf4d23;
v_72 = __f0;
t_73 = Big::S(8i64);
t_74 = __nm_blt(t_73, x_4.clone());
if (t_74) != 0 {
let mut t_75: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_76: Big;
let mut t_77: Big;
let mut t_78: Tstrata_types_Json;
t_75 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_76 = Big::S(8i64);
t_77 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_76.clone(), Big::S(0i64))) | (__nm_ble(t_77, t_76.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.PublicationDef", &*{"array: out of bounds"});
} else {
}
t_78 = {v_3}[__nm_ix(((__nm_btos(t_76)) as u64))].clone();
r_79 = k_strata_kernel_json_de_option_4b37a427_u(t_75, t_78);
} else {
r_79 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_k79276d53();
}
x_80 = r_79;
{ let __nm_s = x_80;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
let mut v_81: Tstd_Option_e67dac91;
let mut t_82: Big;
let mut t_83: u8;
let mut r_88: Tstrata_types_Result_adbf4d23;
v_81 = __f0;
t_82 = Big::S(9i64);
t_83 = __nm_blt(t_82, x_4.clone());
if (t_83) != 0 {
let mut t_84: Arc<String>;
let mut t_85: Arc<String>;
let mut t_86: Arc<String>;
t_84 = __nm_bdec(x_4);
t_85 = __nm_cat(__nm_t48d9220caae0810f(), &*{t_84});
t_86 = __nm_cat(t_85, &*{", expected fewer elements in array"});
r_88 = Tstrata_types_Result_adbf4d23 { v: Arc::new(__nm_Tstrata_types_Result_adbf4d23::C1(t_86)) };
} else {
let mut t_87: Tstrata_types_PublicationDef;
t_87 = Tstrata_types_PublicationDef { f_0: v_12, f_1: v_20, f_2: v_28, f_3: v_36, f_4: v_45, f_5: v_54, f_6: v_63, f_7: v_72, f_8: v_81 };
r_88 = Tstrata_types_Result_adbf4d23 { v: Arc::new(__nm_Tstrata_types_Result_adbf4d23::C0(t_87)) };
}
r_90 = r_88;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_89: Arc<String>;
v_89 = __f0;
r_90 = Tstrata_types_Result_adbf4d23 { v: Arc::new(__nm_Tstrata_types_Result_adbf4d23::C1(v_89)) };
}
_ => {
__nm_trap();
}
}
}
r_92 = r_90;
}
__nm_Tstrata_types_Result_a266d81e::C1(__f0) => {
let mut v_91: Arc<String>;
v_91 = __f0;
r_92 = Tstrata_types_Result_adbf4d23 { v: Arc::new(__nm_Tstrata_types_Result_adbf4d23::C1(v_91)) };
}
_ => {
__nm_trap();
}
}
}
r_94 = r_92;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_93: Arc<String>;
v_93 = __f0;
r_94 = Tstrata_types_Result_adbf4d23 { v: Arc::new(__nm_Tstrata_types_Result_adbf4d23::C1(v_93)) };
}
_ => {
__nm_trap();
}
}
}
r_96 = r_94;
}
__nm_Tstrata_types_Result_d2fe202b::C1(__f0) => {
let mut v_95: Arc<String>;
v_95 = __f0;
r_96 = Tstrata_types_Result_adbf4d23 { v: Arc::new(__nm_Tstrata_types_Result_adbf4d23::C1(v_95)) };
}
_ => {
__nm_trap();
}
}
}
r_98 = r_96;
}
__nm_Tstrata_types_Result_d2fe202b::C1(__f0) => {
let mut v_97: Arc<String>;
v_97 = __f0;
r_98 = Tstrata_types_Result_adbf4d23 { v: Arc::new(__nm_Tstrata_types_Result_adbf4d23::C1(v_97)) };
}
_ => {
__nm_trap();
}
}
}
r_100 = r_98;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_99: Arc<String>;
v_99 = __f0;
r_100 = Tstrata_types_Result_adbf4d23 { v: Arc::new(__nm_Tstrata_types_Result_adbf4d23::C1(v_99)) };
}
_ => {
__nm_trap();
}
}
}
r_102 = r_100;
return r_102;
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_o4(mut v_107: Tstd_Map_3e2222ea) -> Tstrata_types_Result_adbf4d23 {
let mut t_108: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_109: Tstd_Option_3ee93bd4;
let mut r_112: Tstd_Option_ea54bddb;
let mut x_113: Tstd_Option_ea54bddb;
let mut t_114: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_115: Tstd_Option_3ee93bd4;
let mut r_118: Tstd_Option_f2e77094;
let mut x_119: Tstd_Option_f2e77094;
let mut t_120: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_121: Tstd_Option_3ee93bd4;
let mut r_124: Tstd_Option_f2e77094;
let mut x_125: Tstd_Option_f2e77094;
let mut t_126: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_127: Tstd_Option_3ee93bd4;
let mut r_130: Tstd_Option_f2e77094;
let mut x_131: Tstd_Option_f2e77094;
let mut t_132: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_133: Tstd_Option_3ee93bd4;
let mut r_137: Tstd_Option_6afa7963;
let mut x_138: Tstd_Option_6afa7963;
let mut t_139: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_140: Tstd_Option_3ee93bd4;
let mut r_144: Tstd_Option_6afa7963;
let mut x_145: Tstd_Option_6afa7963;
let mut t_146: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_147: Tstd_Option_3ee93bd4;
let mut r_151: Tstd_Option_cd06b2a2;
let mut x_152: Tstd_Option_cd06b2a2;
let mut t_153: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_154: Tstd_Option_3ee93bd4;
let mut r_158: Tstd_Option_6f661010;
let mut x_159: Tstd_Option_6f661010;
let mut t_160: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_161: Tstd_Option_3ee93bd4;
let mut r_165: Tstd_Option_cd06b2a2;
let mut x_166: Tstd_Option_cd06b2a2;
let mut x_167: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_173: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_174: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_180: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_181: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_187: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_188: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_194: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_195: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_201: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_202: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_208: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_209: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_215: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_216: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_222: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_223: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_229: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_230: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_231: Tstd_Option_28373926;
let mut t_232: Tstd_Option_28373926;
let mut t_234: u64;
let mut t_235: u64;
let mut r_288: Tstrata_types_Result_adbf4d23;
let mut r_289: Tstrata_types_Result_adbf4d23;
t_108 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_109 = k_std_map_get_a108ffd7_u(t_108, v_107.clone(), __nm_ta5022c37584ba8ba());
{ let __nm_s = t_109;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_112 = __nm_c8ea61105535806c6();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_110: Tstrata_types_Json;
let mut t_111: Tstrata_types_Result_fda84735;
v_110 = __f0;
t_111 = k_strata_kernel_json_de_types_FieldId_b1ab4992(v_110);
r_112 = Tstd_Option_ea54bddb { v: Arc::new(__nm_Tstd_Option_ea54bddb::C1(t_111)) };
}
_ => {
__nm_trap();
}
}
}
x_113 = r_112;
t_114 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_115 = k_std_map_get_a108ffd7_u(t_114, v_107.clone(), __nm_t73e1ba5feb5a9c4d());
{ let __nm_s = t_115;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_118 = __nm_c148df0f59dc6190c();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_116: Tstrata_types_Json;
let mut t_117: Tstrata_types_Result_bf59562b;
v_116 = __f0;
t_117 = k_strata_kernel_json_de_str_172dcb3a(v_116);
r_118 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_117)) };
}
_ => {
__nm_trap();
}
}
}
x_119 = r_118;
t_120 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_121 = k_std_map_get_a108ffd7_u(t_120, v_107.clone(), __nm_t74b467cb121e181c());
{ let __nm_s = t_121;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_124 = __nm_c148df0f59dc6190c();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_122: Tstrata_types_Json;
let mut t_123: Tstrata_types_Result_bf59562b;
v_122 = __f0;
t_123 = k_strata_kernel_json_de_str_172dcb3a(v_122);
r_124 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_123)) };
}
_ => {
__nm_trap();
}
}
}
x_125 = r_124;
t_126 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_127 = k_std_map_get_a108ffd7_u(t_126, v_107.clone(), __nm_t1d694e1849029594());
{ let __nm_s = t_127;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_130 = __nm_c148df0f59dc6190c();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_128: Tstrata_types_Json;
let mut t_129: Tstrata_types_Result_bf59562b;
v_128 = __f0;
t_129 = k_strata_kernel_json_de_str_172dcb3a(v_128);
r_130 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_129)) };
}
_ => {
__nm_trap();
}
}
}
x_131 = r_130;
t_132 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_133 = k_std_map_get_a108ffd7_u(t_132, v_107.clone(), __nm_tf1bc5df6ef05d80c());
{ let __nm_s = t_133;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_137 = __nm_c250640f99e7ba8ed();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_134: Tstrata_types_Json;
v_134 = __f0;
r_137 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_o6(v_134);
}
_ => {
__nm_trap();
}
}
}
x_138 = r_137;
t_139 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_140 = k_std_map_get_a108ffd7_u(t_139, v_107.clone(), __nm_tf496d955f1887b2c());
{ let __nm_s = t_140;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_144 = __nm_c250640f99e7ba8ed();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_141: Tstrata_types_Json;
v_141 = __f0;
r_144 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_o7(v_141);
}
_ => {
__nm_trap();
}
}
}
x_145 = r_144;
t_146 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_147 = k_std_map_get_a108ffd7_u(t_146, v_107.clone(), __nm_te419bbbe292df03b());
{ let __nm_s = t_147;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_151 = __nm_c4f26bc2c330a73a8();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_148: Tstrata_types_Json;
v_148 = __f0;
r_151 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_o8(v_148);
}
_ => {
__nm_trap();
}
}
}
x_152 = r_151;
t_153 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_154 = k_std_map_get_a108ffd7_u(t_153, v_107.clone(), __nm_teac6c07bdd4bdac9());
{ let __nm_s = t_154;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_158 = __nm_c39ca232b90a32ffe();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_155: Tstrata_types_Json;
v_155 = __f0;
r_158 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_o9(v_155);
}
_ => {
__nm_trap();
}
}
}
x_159 = r_158;
t_160 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_161 = k_std_map_get_a108ffd7_u(t_160, v_107, __nm_t78ef427f436ac9c1());
{ let __nm_s = t_161;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_165 = __nm_c4f26bc2c330a73a8();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_162: Tstrata_types_Json;
v_162 = __f0;
r_165 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_o10(v_162);
}
_ => {
__nm_trap();
}
}
}
x_166 = r_165;
x_167 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_kcd94ba19();
{ let __nm_s = x_113.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ea54bddb::C0 => {
r_173 = x_167;
}
__nm_Tstd_Option_ea54bddb::C1(__f0) => {
let mut v_168: Tstrata_types_Result_fda84735;
v_168 = __f0.clone();
r_173 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_o11(v_168, x_167);
}
_ => {
__nm_trap();
}
}
}
x_174 = r_173;
{ let __nm_s = x_119.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_180 = x_174;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_175: Tstrata_types_Result_bf59562b;
v_175 = __f0.clone();
r_180 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_o12(v_175, x_174);
}
_ => {
__nm_trap();
}
}
}
x_181 = r_180;
{ let __nm_s = x_125.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_187 = x_181;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_182: Tstrata_types_Result_bf59562b;
v_182 = __f0.clone();
r_187 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_o13(v_182, x_181);
}
_ => {
__nm_trap();
}
}
}
x_188 = r_187;
{ let __nm_s = x_131.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_194 = x_188;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_189: Tstrata_types_Result_bf59562b;
v_189 = __f0.clone();
r_194 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_o14(v_189, x_188);
}
_ => {
__nm_trap();
}
}
}
x_195 = r_194;
{ let __nm_s = x_138.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6afa7963::C0 => {
r_201 = x_195;
}
__nm_Tstd_Option_6afa7963::C1(__f0) => {
let mut v_196: Tstrata_types_Result_d2fe202b;
v_196 = __f0.clone();
r_201 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_o15(v_196, x_195);
}
_ => {
__nm_trap();
}
}
}
x_202 = r_201;
{ let __nm_s = x_145.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6afa7963::C0 => {
r_208 = x_202;
}
__nm_Tstd_Option_6afa7963::C1(__f0) => {
let mut v_203: Tstrata_types_Result_d2fe202b;
v_203 = __f0.clone();
r_208 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_o16(v_203, x_202);
}
_ => {
__nm_trap();
}
}
}
x_209 = r_208;
{ let __nm_s = x_152.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cd06b2a2::C0 => {
r_215 = x_209;
}
__nm_Tstd_Option_cd06b2a2::C1(__f0) => {
let mut v_210: Tstrata_types_Result_af9d5fe1;
v_210 = __f0.clone();
r_215 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_o17(v_210, x_209);
}
_ => {
__nm_trap();
}
}
}
x_216 = r_215;
{ let __nm_s = x_159.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6f661010::C0 => {
r_222 = x_216;
}
__nm_Tstd_Option_6f661010::C1(__f0) => {
let mut v_217: Tstrata_types_Result_a266d81e;
v_217 = __f0.clone();
r_222 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_o18(v_217, x_216);
}
_ => {
__nm_trap();
}
}
}
x_223 = r_222;
{ let __nm_s = x_166.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cd06b2a2::C0 => {
r_229 = x_223;
}
__nm_Tstd_Option_cd06b2a2::C1(__f0) => {
let mut v_224: Tstrata_types_Result_af9d5fe1;
v_224 = __f0.clone();
r_229 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_o19(v_224, x_223);
}
_ => {
__nm_trap();
}
}
}
x_230 = r_229;
t_231 = __nm_c144fb41293019ffb();
t_232 = t_231;
t_234 = 0u64;
t_235 = (x_230.len() as u64);
'l_L_236: loop {
__nm_tick("strata.kernel.json.de.types.PublicationDef");
let mut t_233: Tstd_Tuple2_c93ae201;
let mut r_240: Tstd_Option_28373926;
if ((((t_234) >= (t_235)) as u8)) != 0 {
break 'l_L_236;
} else {
}
t_233 = x_230[__nm_ix(t_234)].clone();
{ let __nm_s = t_232.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_240 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_233)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_237: Tstd_Tuple2_c93ae201;
v_237 = __f0.clone();
r_240 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_o20(t_233, v_237, t_232);
}
_ => {
__nm_trap();
}
}
}
t_232 = r_240;
t_234 = (t_234).wrapping_add(1u64);
}
{ let __nm_s = t_232;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
r_288 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_o5(x_113, x_119, x_125, x_131, x_138, x_145, x_152, x_159, x_166);
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_287: Tstd_Tuple2_c93ae201;
v_287 = __f0;
r_288 = Tstrata_types_Result_adbf4d23 { v: Arc::new(__nm_Tstrata_types_Result_adbf4d23::C1(v_287.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_289 = r_288;
return r_289;
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_o5(mut x_113: Tstd_Option_ea54bddb, mut x_119: Tstd_Option_f2e77094, mut x_125: Tstd_Option_f2e77094, mut x_131: Tstd_Option_f2e77094, mut x_138: Tstd_Option_6afa7963, mut x_145: Tstd_Option_6afa7963, mut x_152: Tstd_Option_cd06b2a2, mut x_159: Tstd_Option_6f661010, mut x_166: Tstd_Option_cd06b2a2) -> Tstrata_types_Result_adbf4d23 {
let mut r_242: Tstrata_types_Result_fda84735;
let mut r_286: Tstrata_types_Result_adbf4d23;
let mut r_288: Tstrata_types_Result_adbf4d23;
{ let __nm_s = x_113;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ea54bddb::C0 => {
r_242 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_k5c696f25();
}
__nm_Tstd_Option_ea54bddb::C1(__f0) => {
let mut v_241: Tstrata_types_Result_fda84735;
v_241 = __f0;
r_242 = v_241;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_242;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
let mut v_243: Tstrata_types_FieldId;
let mut r_245: Tstrata_types_Result_bf59562b;
let mut r_284: Tstrata_types_Result_adbf4d23;
v_243 = __f0;
{ let __nm_s = x_119;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_245 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_k3702b72c();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_244: Tstrata_types_Result_bf59562b;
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
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_246: Arc<String>;
let mut r_248: Tstrata_types_Result_bf59562b;
let mut r_282: Tstrata_types_Result_adbf4d23;
v_246 = __f0;
{ let __nm_s = x_125;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_248 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_kdc4d07dd();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_247: Tstrata_types_Result_bf59562b;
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
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_249: Arc<String>;
let mut r_251: Tstrata_types_Result_bf59562b;
let mut r_280: Tstrata_types_Result_adbf4d23;
v_249 = __f0;
{ let __nm_s = x_131;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_251 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_kb472aeca();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_250: Tstrata_types_Result_bf59562b;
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
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_252: Arc<String>;
let mut r_254: Tstrata_types_Result_d2fe202b;
let mut r_278: Tstrata_types_Result_adbf4d23;
v_252 = __f0;
{ let __nm_s = x_138;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6afa7963::C0 => {
r_254 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_k02a56648();
}
__nm_Tstd_Option_6afa7963::C1(__f0) => {
let mut v_253: Tstrata_types_Result_d2fe202b;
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
__nm_Tstrata_types_Result_d2fe202b::C0(__f0) => {
let mut v_255: Tstd_Option_ac72a09a;
let mut r_257: Tstrata_types_Result_d2fe202b;
let mut r_276: Tstrata_types_Result_adbf4d23;
v_255 = __f0;
{ let __nm_s = x_145;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6afa7963::C0 => {
r_257 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_k02a56648();
}
__nm_Tstd_Option_6afa7963::C1(__f0) => {
let mut v_256: Tstrata_types_Result_d2fe202b;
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
__nm_Tstrata_types_Result_d2fe202b::C0(__f0) => {
let mut v_258: Tstd_Option_ac72a09a;
let mut r_260: Tstrata_types_Result_af9d5fe1;
let mut r_274: Tstrata_types_Result_adbf4d23;
v_258 = __f0;
{ let __nm_s = x_152;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cd06b2a2::C0 => {
r_260 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_k79276d53();
}
__nm_Tstd_Option_cd06b2a2::C1(__f0) => {
let mut v_259: Tstrata_types_Result_af9d5fe1;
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
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
let mut v_261: Tstd_Option_e67dac91;
let mut r_263: Tstrata_types_Result_a266d81e;
let mut r_272: Tstrata_types_Result_adbf4d23;
v_261 = __f0;
{ let __nm_s = x_159;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6f661010::C0 => {
r_263 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_kf5b4eff3();
}
__nm_Tstd_Option_6f661010::C1(__f0) => {
let mut v_262: Tstrata_types_Result_a266d81e;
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
__nm_Tstrata_types_Result_a266d81e::C0(__f0) => {
let mut v_264: Tstd_Option_95a49c0d;
let mut r_266: Tstrata_types_Result_af9d5fe1;
let mut r_270: Tstrata_types_Result_adbf4d23;
v_264 = __f0;
{ let __nm_s = x_166;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cd06b2a2::C0 => {
r_266 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_k79276d53();
}
__nm_Tstd_Option_cd06b2a2::C1(__f0) => {
let mut v_265: Tstrata_types_Result_af9d5fe1;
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
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
let mut v_267: Tstd_Option_e67dac91;
let mut t_268: Tstrata_types_PublicationDef;
v_267 = __f0;
t_268 = Tstrata_types_PublicationDef { f_0: v_243, f_1: v_246, f_2: v_249, f_3: v_252, f_4: v_255, f_5: v_258, f_6: v_261, f_7: v_264, f_8: v_267 };
r_270 = Tstrata_types_Result_adbf4d23 { v: Arc::new(__nm_Tstrata_types_Result_adbf4d23::C0(t_268)) };
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_269: Arc<String>;
v_269 = __f0;
r_270 = Tstrata_types_Result_adbf4d23 { v: Arc::new(__nm_Tstrata_types_Result_adbf4d23::C1(v_269)) };
}
_ => {
__nm_trap();
}
}
}
r_272 = r_270;
}
__nm_Tstrata_types_Result_a266d81e::C1(__f0) => {
let mut v_271: Arc<String>;
v_271 = __f0;
r_272 = Tstrata_types_Result_adbf4d23 { v: Arc::new(__nm_Tstrata_types_Result_adbf4d23::C1(v_271)) };
}
_ => {
__nm_trap();
}
}
}
r_274 = r_272;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_273: Arc<String>;
v_273 = __f0;
r_274 = Tstrata_types_Result_adbf4d23 { v: Arc::new(__nm_Tstrata_types_Result_adbf4d23::C1(v_273)) };
}
_ => {
__nm_trap();
}
}
}
r_276 = r_274;
}
__nm_Tstrata_types_Result_d2fe202b::C1(__f0) => {
let mut v_275: Arc<String>;
v_275 = __f0;
r_276 = Tstrata_types_Result_adbf4d23 { v: Arc::new(__nm_Tstrata_types_Result_adbf4d23::C1(v_275)) };
}
_ => {
__nm_trap();
}
}
}
r_278 = r_276;
}
__nm_Tstrata_types_Result_d2fe202b::C1(__f0) => {
let mut v_277: Arc<String>;
v_277 = __f0;
r_278 = Tstrata_types_Result_adbf4d23 { v: Arc::new(__nm_Tstrata_types_Result_adbf4d23::C1(v_277)) };
}
_ => {
__nm_trap();
}
}
}
r_280 = r_278;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_279: Arc<String>;
v_279 = __f0;
r_280 = Tstrata_types_Result_adbf4d23 { v: Arc::new(__nm_Tstrata_types_Result_adbf4d23::C1(v_279)) };
}
_ => {
__nm_trap();
}
}
}
r_282 = r_280;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_281: Arc<String>;
v_281 = __f0;
r_282 = Tstrata_types_Result_adbf4d23 { v: Arc::new(__nm_Tstrata_types_Result_adbf4d23::C1(v_281)) };
}
_ => {
__nm_trap();
}
}
}
r_284 = r_282;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_283: Arc<String>;
v_283 = __f0;
r_284 = Tstrata_types_Result_adbf4d23 { v: Arc::new(__nm_Tstrata_types_Result_adbf4d23::C1(v_283)) };
}
_ => {
__nm_trap();
}
}
}
r_286 = r_284;
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
let mut v_285: Arc<String>;
v_285 = __f0;
r_286 = Tstrata_types_Result_adbf4d23 { v: Arc::new(__nm_Tstrata_types_Result_adbf4d23::C1(v_285)) };
}
_ => {
__nm_trap();
}
}
}
r_288 = r_286;
return r_288;
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_o6(mut v_134: Tstrata_types_Json) -> Tstd_Option_6afa7963 {
let mut t_135: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_136: Tstrata_types_Result_d2fe202b;
let mut r_137: Tstd_Option_6afa7963;
t_135 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_136 = k_strata_kernel_json_de_option_67999e6b_u(t_135, v_134);
r_137 = Tstd_Option_6afa7963 { v: Arc::new(__nm_Tstd_Option_6afa7963::C1(t_136)) };
return r_137;
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_o7(mut v_141: Tstrata_types_Json) -> Tstd_Option_6afa7963 {
let mut t_142: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_143: Tstrata_types_Result_d2fe202b;
let mut r_144: Tstd_Option_6afa7963;
t_142 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_143 = k_strata_kernel_json_de_option_67999e6b_u(t_142, v_141);
r_144 = Tstd_Option_6afa7963 { v: Arc::new(__nm_Tstd_Option_6afa7963::C1(t_143)) };
return r_144;
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_o8(mut v_148: Tstrata_types_Json) -> Tstd_Option_cd06b2a2 {
let mut t_149: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_150: Tstrata_types_Result_af9d5fe1;
let mut r_151: Tstd_Option_cd06b2a2;
t_149 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_150 = k_strata_kernel_json_de_option_4b37a427_u(t_149, v_148);
r_151 = Tstd_Option_cd06b2a2 { v: Arc::new(__nm_Tstd_Option_cd06b2a2::C1(t_150)) };
return r_151;
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_o9(mut v_155: Tstrata_types_Json) -> Tstd_Option_6f661010 {
let mut t_156: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_d86628b4>;
let mut t_157: Tstrata_types_Result_a266d81e;
let mut r_158: Tstd_Option_6f661010;
t_156 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_d86628b4 { k_strata_kernel_json_de_types_WorkflowId_4cd8060c(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_d86628b4>) };
t_157 = k_strata_kernel_json_de_option_152c8352_u(t_156, v_155);
r_158 = Tstd_Option_6f661010 { v: Arc::new(__nm_Tstd_Option_6f661010::C1(t_157)) };
return r_158;
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_ff7d1914 {
let mut r_299: Tstrata_types_Result_ff7d1914;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_3: Arc<Vec<Tstrata_types_Json>>;
v_3 = __f0.clone();
r_299 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_o0(v_3);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_112: Tstd_Map_3e2222ea;
v_112 = __f0.clone();
r_299 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_o4(v_112);
}
_ => {
r_299 = k_strata_kernel_json_de_invalid_232dbd12_u(a0, __nm_t06e94b1633c247df());
}
}
}
return r_299;
}

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k0dc7b569__nm_init() -> Tstrata_types_Result_0debdeea {
return Tstrata_types_Result_0debdeea { v: Arc::new(__nm_Tstrata_types_Result_0debdeea::C1(__nm_tc1c2a820710cca20())) };
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k0dc7b569() -> Tstrata_types_Result_0debdeea { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_QueryDef_263b3b8e_k0dc7b569, k_strata_kernel_json_de_types_QueryDef_263b3b8e_k0dc7b569__nm_init)) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k36abb231__nm_init() -> Tstrata_types_Result_9f986ba3 {
let mut t_0: Tstd_Option_28e54c83;
t_0 = __nm_c1cb97e7aea4839a7();
return Tstrata_types_Result_9f986ba3 { v: Arc::new(__nm_Tstrata_types_Result_9f986ba3::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k36abb231() -> Tstrata_types_Result_9f986ba3 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_QueryDef_263b3b8e_k36abb231, k_strata_kernel_json_de_types_QueryDef_263b3b8e_k36abb231__nm_init)) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k3c510e54__nm_init() -> Tstrata_types_Result_b458f903 {
return Tstrata_types_Result_b458f903 { v: Arc::new(__nm_Tstrata_types_Result_b458f903::C1(__nm_t3d400d3b9e7b96d9())) };
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k3c510e54() -> Tstrata_types_Result_b458f903 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_QueryDef_263b3b8e_k3c510e54, k_strata_kernel_json_de_types_QueryDef_263b3b8e_k3c510e54__nm_init)) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k3e7a8084__nm_init() -> Tstrata_types_Result_9f986ba3 {
return Tstrata_types_Result_9f986ba3 { v: Arc::new(__nm_Tstrata_types_Result_9f986ba3::C1(__nm_t4127c221ba0a7d8f())) };
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k3e7a8084() -> Tstrata_types_Result_9f986ba3 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_QueryDef_263b3b8e_k3e7a8084, k_strata_kernel_json_de_types_QueryDef_263b3b8e_k3e7a8084__nm_init)) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k43397f77__nm_init() -> Tstrata_types_Result_1a60211b {
return Tstrata_types_Result_1a60211b { v: Arc::new(__nm_Tstrata_types_Result_1a60211b::C1(__nm_t00080288ac1d1621())) };
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k43397f77() -> Tstrata_types_Result_1a60211b { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_QueryDef_263b3b8e_k43397f77, k_strata_kernel_json_de_types_QueryDef_263b3b8e_k43397f77__nm_init)) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k46ea2341__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k46ea2341() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_QueryDef_263b3b8e_k46ea2341, k_strata_kernel_json_de_types_QueryDef_263b3b8e_k46ea2341__nm_init)) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k5c15a11a__nm_init() -> Tstrata_types_Result_1a60211b {
return Tstrata_types_Result_1a60211b { v: Arc::new(__nm_Tstrata_types_Result_1a60211b::C1(__nm_tc7767cca0977c447())) };
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k5c15a11a() -> Tstrata_types_Result_1a60211b { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_QueryDef_263b3b8e_k5c15a11a, k_strata_kernel_json_de_types_QueryDef_263b3b8e_k5c15a11a__nm_init)) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k6f46cb85__nm_init() -> Tstrata_types_Result_8ab5c1dc {
return Tstrata_types_Result_8ab5c1dc { v: Arc::new(__nm_Tstrata_types_Result_8ab5c1dc::C1(__nm_tc2d30be1179df9e8())) };
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k6f46cb85() -> Tstrata_types_Result_8ab5c1dc { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_QueryDef_263b3b8e_k6f46cb85, k_strata_kernel_json_de_types_QueryDef_263b3b8e_k6f46cb85__nm_init)) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k741358f3__nm_init() -> Tstrata_types_Result_cb42b998 {
return Tstrata_types_Result_cb42b998 { v: Arc::new(__nm_Tstrata_types_Result_cb42b998::C1(__nm_t0c93fb139185627f())) };
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k741358f3() -> Tstrata_types_Result_cb42b998 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_QueryDef_263b3b8e_k741358f3, k_strata_kernel_json_de_types_QueryDef_263b3b8e_k741358f3__nm_init)) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k76b67f04__nm_init() -> Tstrata_types_Result_8ab5c1dc {
return Tstrata_types_Result_8ab5c1dc { v: Arc::new(__nm_Tstrata_types_Result_8ab5c1dc::C1(__nm_t118eb1d75c9ec07e())) };
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k76b67f04() -> Tstrata_types_Result_8ab5c1dc { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_QueryDef_263b3b8e_k76b67f04, k_strata_kernel_json_de_types_QueryDef_263b3b8e_k76b67f04__nm_init)) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k7978adb4__nm_init() -> Tstrata_types_Result_cb42b998 {
let mut t_0: Tstd_Option_e029f5cd;
t_0 = __nm_c7b2276ccfbf317bf();
return Tstrata_types_Result_cb42b998 { v: Arc::new(__nm_Tstrata_types_Result_cb42b998::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_k7978adb4() -> Tstrata_types_Result_cb42b998 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_QueryDef_263b3b8e_k7978adb4, k_strata_kernel_json_de_types_QueryDef_263b3b8e_k7978adb4__nm_init)) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_ka8266938__nm_init() -> Tstrata_types_Result_b0cdcc13 {
let mut t_0: Tstd_Option_a1c65d1b;
t_0 = __nm_c47aed6b0e14f986c();
return Tstrata_types_Result_b0cdcc13 { v: Arc::new(__nm_Tstrata_types_Result_b0cdcc13::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_ka8266938() -> Tstrata_types_Result_b0cdcc13 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_QueryDef_263b3b8e_ka8266938, k_strata_kernel_json_de_types_QueryDef_263b3b8e_ka8266938__nm_init)) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_kb56c3651__nm_init() -> Tstrata_types_Result_0debdeea {
return Tstrata_types_Result_0debdeea { v: Arc::new(__nm_Tstrata_types_Result_0debdeea::C1(__nm_t0fea3d1aa29beb57())) };
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_kb56c3651() -> Tstrata_types_Result_0debdeea { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_QueryDef_263b3b8e_kb56c3651, k_strata_kernel_json_de_types_QueryDef_263b3b8e_kb56c3651__nm_init)) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_kb81d2416__nm_init() -> Tstrata_types_Result_b458f903 {
return Tstrata_types_Result_b458f903 { v: Arc::new(__nm_Tstrata_types_Result_b458f903::C1(__nm_t759c8cc1ed64c3c2())) };
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_kb81d2416() -> Tstrata_types_Result_b458f903 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_QueryDef_263b3b8e_kb81d2416, k_strata_kernel_json_de_types_QueryDef_263b3b8e_kb81d2416__nm_init)) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_kc6835540__nm_init() -> Tstrata_types_Result_abb4b459 {
let mut t_0: Tstd_Option_1397fb54;
t_0 = __nm_c8d5ad45241275453();
return Tstrata_types_Result_abb4b459 { v: Arc::new(__nm_Tstrata_types_Result_abb4b459::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_kc6835540() -> Tstrata_types_Result_abb4b459 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_QueryDef_263b3b8e_kc6835540, k_strata_kernel_json_de_types_QueryDef_263b3b8e_kc6835540__nm_init)) }

fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_kef55a572__nm_init() -> Tstrata_types_Result_358e0e88 {
let mut t_0: Tstd_Option_b7a94a80;
t_0 = __nm_cf63642b0f68bb548();
return Tstrata_types_Result_358e0e88 { v: Arc::new(__nm_Tstrata_types_Result_358e0e88::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_kef55a572() -> Tstrata_types_Result_358e0e88 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_QueryDef_263b3b8e_kef55a572, k_strata_kernel_json_de_types_QueryDef_263b3b8e_kef55a572__nm_init)) }

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_o0(mut v_3: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_ff7d1914 {
let mut x_4: Big;
let mut t_5: Big;
let mut t_6: u8;
let mut r_10: Tstrata_types_Result_1a60211b;
let mut x_11: Tstrata_types_Result_1a60211b;
let mut r_111: Tstrata_types_Result_ff7d1914;
let mut r_299: Tstrata_types_Result_ff7d1914;
x_4 = __nm_bofu((((v_3.len() as u64)) as u128));
t_5 = Big::S(0i64);
t_6 = __nm_blt(t_5, x_4.clone());
if (t_6) != 0 {
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: Tstrata_types_Json;
t_7 = Big::S(0i64);
t_8 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_7.clone(), Big::S(0i64))) | (__nm_ble(t_8, t_7.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.QueryDef", &*{"array: out of bounds"});
} else {
}
t_9 = v_3[__nm_ix(((__nm_btos(t_7)) as u64))].clone();
r_10 = k_strata_kernel_json_de_types_QueryId_d198f5ba(t_9);
} else {
r_10 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_k43397f77();
}
x_11 = r_10;
{ let __nm_s = x_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1a60211b::C0(__f0) => {
let mut v_12: Tstrata_types_QueryId;
v_12 = __f0;
r_111 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_o1(x_4, v_3, v_12);
}
__nm_Tstrata_types_Result_1a60211b::C1(__f0) => {
let mut v_110: Arc<String>;
v_110 = __f0;
r_111 = Tstrata_types_Result_ff7d1914 { v: Arc::new(__nm_Tstrata_types_Result_ff7d1914::C1(v_110)) };
}
_ => {
__nm_trap();
}
}
}
r_299 = r_111;
return r_299;
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_o1(mut x_4: Big, mut v_3: Arc<Vec<Tstrata_types_Json>>, mut v_12: Tstrata_types_QueryId) -> Tstrata_types_Result_ff7d1914 {
let mut t_13: Big;
let mut t_14: u8;
let mut r_18: Tstrata_types_Result_b458f903;
let mut x_19: Tstrata_types_Result_b458f903;
let mut r_109: Tstrata_types_Result_ff7d1914;
let mut r_111: Tstrata_types_Result_ff7d1914;
t_13 = Big::S(1i64);
t_14 = __nm_blt(t_13, x_4.clone());
if (t_14) != 0 {
let mut t_15: Big;
let mut t_16: Big;
let mut t_17: Tstrata_types_Json;
t_15 = Big::S(1i64);
t_16 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_15.clone(), Big::S(0i64))) | (__nm_ble(t_16, t_15.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.QueryDef", &*{"array: out of bounds"});
} else {
}
t_17 = v_3[__nm_ix(((__nm_btos(t_15)) as u64))].clone();
r_18 = k_strata_kernel_json_de_types_ObjectTypeId_8f337c83(t_17);
} else {
r_18 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_k3c510e54();
}
x_19 = r_18;
{ let __nm_s = x_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
let mut v_20: Tstrata_types_ObjectTypeId;
v_20 = __f0;
r_109 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_o2(x_4, v_3, v_12, v_20);
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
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
return r_111;
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_o10(mut v_156: Tstrata_types_Json) -> Tstd_Option_5f8060c7 {
let mut t_157: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_090e02c8>;
let mut t_158: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_5a91c367>;
let mut t_159: Tstrata_types_Result_358e0e88;
let mut r_160: Tstd_Option_5f8060c7;
t_157 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_090e02c8 { k_strata_kernel_json_de_types_AggregateDef_bcf3175e(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_090e02c8>) };
t_158 = k_strata_kernel_json_de_array_4931ac9f(t_157);
t_159 = k_strata_kernel_json_de_option_7416d285_u(t_158, v_156);
r_160 = Tstd_Option_5f8060c7 { v: Arc::new(__nm_Tstd_Option_5f8060c7::C1(t_159)) };
return r_160;
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_o11(mut v_164: Tstrata_types_Json) -> Tstd_Option_bc173aa9 {
let mut t_165: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_166: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_45087c4d>;
let mut t_167: Tstrata_types_Result_b0cdcc13;
let mut r_168: Tstd_Option_bc173aa9;
t_165 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_166 = k_strata_kernel_json_de_array_3951d5c8(t_165);
t_167 = k_strata_kernel_json_de_option_e28a71b2_u(t_166, v_164);
r_168 = Tstd_Option_bc173aa9 { v: Arc::new(__nm_Tstd_Option_bc173aa9::C1(t_167)) };
return r_168;
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_o12(mut v_172: Tstrata_types_Json) -> Tstd_Option_fe50e6d1 {
let mut t_173: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f2ce7847>;
let mut t_174: Tstrata_types_Result_abb4b459;
let mut r_175: Tstd_Option_fe50e6d1;
t_173 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_f2ce7847 { k_strata_kernel_json_de_types_TreeDef_c0077f48(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f2ce7847>) };
t_174 = k_strata_kernel_json_de_option_53110596_u(t_173, v_172);
r_175 = Tstd_Option_fe50e6d1 { v: Arc::new(__nm_Tstd_Option_fe50e6d1::C1(t_174)) };
return r_175;
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_o13(mut v_178: Tstrata_types_Result_1a60211b, mut x_177: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_182: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_183: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_178;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1a60211b::C0(__f0) => {
r_182 = x_177;
}
__nm_Tstrata_types_Result_1a60211b::C1(__f0) => {
let mut v_180: Arc<String>;
let mut t_181: Tstd_Tuple2_c93ae201;
v_180 = __f0;
t_181 = Tstd_Tuple2_c93ae201 { f_0: __nm_tfde4253a55b7c4de(), f_1: v_180 };
r_182 = { let mut __t = x_177; let __v = t_181; __nm_push("strata.kernel.json.de.types.QueryDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_183 = r_182;
return r_183;
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_o14(mut v_185: Tstrata_types_Result_b458f903, mut x_184: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_189: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_190: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_185;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
r_189 = x_184;
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_187: Arc<String>;
let mut t_188: Tstd_Tuple2_c93ae201;
v_187 = __f0;
t_188 = Tstd_Tuple2_c93ae201 { f_0: __nm_t4fedd35a5b9918c4(), f_1: v_187 };
r_189 = { let mut __t = x_184; let __v = t_188; __nm_push("strata.kernel.json.de.types.QueryDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_190 = r_189;
return r_190;
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_o15(mut v_192: Tstrata_types_Result_9f986ba3, mut x_191: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_196: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_197: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_192;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
r_196 = x_191;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
let mut v_194: Arc<String>;
let mut t_195: Tstd_Tuple2_c93ae201;
v_194 = __f0;
t_195 = Tstd_Tuple2_c93ae201 { f_0: __nm_tf3f8f96fae6e76bf(), f_1: v_194 };
r_196 = { let mut __t = x_191; let __v = t_195; __nm_push("strata.kernel.json.de.types.QueryDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_197 = r_196;
return r_197;
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_o16(mut v_199: Tstrata_types_Result_8ab5c1dc, mut x_198: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_203: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_204: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_199;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8ab5c1dc::C0(__f0) => {
r_203 = x_198;
}
__nm_Tstrata_types_Result_8ab5c1dc::C1(__f0) => {
let mut v_201: Arc<String>;
let mut t_202: Tstd_Tuple2_c93ae201;
v_201 = __f0;
t_202 = Tstd_Tuple2_c93ae201 { f_0: __nm_t2d60b2b1a716461a(), f_1: v_201 };
r_203 = { let mut __t = x_198; let __v = t_202; __nm_push("strata.kernel.json.de.types.QueryDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_204 = r_203;
return r_204;
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_o17(mut v_206: Tstrata_types_Result_0debdeea, mut x_205: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_210: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_211: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_206;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0debdeea::C0(__f0) => {
r_210 = x_205;
}
__nm_Tstrata_types_Result_0debdeea::C1(__f0) => {
let mut v_208: Arc<String>;
let mut t_209: Tstd_Tuple2_c93ae201;
v_208 = __f0;
t_209 = Tstd_Tuple2_c93ae201 { f_0: __nm_t606212efb0adb18f(), f_1: v_208 };
r_210 = { let mut __t = x_205; let __v = t_209; __nm_push("strata.kernel.json.de.types.QueryDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_211 = r_210;
return r_211;
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_o18(mut v_213: Tstrata_types_Result_cb42b998, mut x_212: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_217: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_218: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_213;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cb42b998::C0(__f0) => {
r_217 = x_212;
}
__nm_Tstrata_types_Result_cb42b998::C1(__f0) => {
let mut v_215: Arc<String>;
let mut t_216: Tstd_Tuple2_c93ae201;
v_215 = __f0;
t_216 = Tstd_Tuple2_c93ae201 { f_0: __nm_t8d53b279f1d70d53(), f_1: v_215 };
r_217 = { let mut __t = x_212; let __v = t_216; __nm_push("strata.kernel.json.de.types.QueryDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_218 = r_217;
return r_218;
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_o19(mut v_220: Tstrata_types_Result_358e0e88, mut x_219: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_224: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_225: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_220;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_358e0e88::C0(__f0) => {
r_224 = x_219;
}
__nm_Tstrata_types_Result_358e0e88::C1(__f0) => {
let mut v_222: Arc<String>;
let mut t_223: Tstd_Tuple2_c93ae201;
v_222 = __f0;
t_223 = Tstd_Tuple2_c93ae201 { f_0: __nm_t96ee68cd03f2d0ec(), f_1: v_222 };
r_224 = { let mut __t = x_219; let __v = t_223; __nm_push("strata.kernel.json.de.types.QueryDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_225 = r_224;
return r_225;
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_o2(mut x_4: Big, mut v_3: Arc<Vec<Tstrata_types_Json>>, mut v_12: Tstrata_types_QueryId, mut v_20: Tstrata_types_ObjectTypeId) -> Tstrata_types_Result_ff7d1914 {
let mut t_21: Big;
let mut t_22: u8;
let mut r_27: Tstrata_types_Result_9f986ba3;
let mut x_28: Tstrata_types_Result_9f986ba3;
let mut r_107: Tstrata_types_Result_ff7d1914;
let mut r_109: Tstrata_types_Result_ff7d1914;
t_21 = Big::S(2i64);
t_22 = __nm_blt(t_21, x_4.clone());
if (t_22) != 0 {
let mut t_23: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>;
let mut t_24: Big;
let mut t_25: Big;
let mut t_26: Tstrata_types_Json;
t_23 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_51e0da99 { k_strata_kernel_json_de_types_Expr_5fe5a722(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>) };
t_24 = Big::S(2i64);
t_25 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_24.clone(), Big::S(0i64))) | (__nm_ble(t_25, t_24.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.QueryDef", &*{"array: out of bounds"});
} else {
}
t_26 = v_3[__nm_ix(((__nm_btos(t_24)) as u64))].clone();
r_27 = k_strata_kernel_json_de_option_2f131468_u(t_23, t_26);
} else {
r_27 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_k3e7a8084();
}
x_28 = r_27;
{ let __nm_s = x_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
let mut v_29: Tstd_Option_28e54c83;
v_29 = __f0;
r_107 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_o3(x_4, v_3, v_12, v_20, v_29);
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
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
return r_109;
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_o20(mut v_227: Tstrata_types_Result_b0cdcc13, mut x_226: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_231: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_232: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_227;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b0cdcc13::C0(__f0) => {
r_231 = x_226;
}
__nm_Tstrata_types_Result_b0cdcc13::C1(__f0) => {
let mut v_229: Arc<String>;
let mut t_230: Tstd_Tuple2_c93ae201;
v_229 = __f0;
t_230 = Tstd_Tuple2_c93ae201 { f_0: __nm_tea36f69bb5c793b6(), f_1: v_229 };
r_231 = { let mut __t = x_226; let __v = t_230; __nm_push("strata.kernel.json.de.types.QueryDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_232 = r_231;
return r_232;
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_o21(mut v_234: Tstrata_types_Result_abb4b459, mut x_233: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_238: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_239: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_234;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_abb4b459::C0(__f0) => {
r_238 = x_233;
}
__nm_Tstrata_types_Result_abb4b459::C1(__f0) => {
let mut v_236: Arc<String>;
let mut t_237: Tstd_Tuple2_c93ae201;
v_236 = __f0;
t_237 = Tstd_Tuple2_c93ae201 { f_0: __nm_taf37f50cf07d7049(), f_1: v_236 };
r_238 = { let mut __t = x_233; let __v = t_237; __nm_push("strata.kernel.json.de.types.QueryDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_239 = r_238;
return r_239;
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_o22(mut t_243: Tstd_Tuple2_c93ae201, mut v_247: Tstd_Tuple2_c93ae201, mut t_242: Tstd_Option_28373926) -> Tstd_Option_28373926 {
let mut t_248: u8;
let mut r_249: Tstd_Option_28373926;
let mut r_250: Tstd_Option_28373926;
t_248 = __nm_slt(&*{t_243.f_0.as_str()}, &*{v_247.f_0});
if (t_248) != 0 {
r_249 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_243)) };
} else {
r_249 = t_242;
}
r_250 = r_249;
return r_250;
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_o3(mut x_4: Big, mut v_3: Arc<Vec<Tstrata_types_Json>>, mut v_12: Tstrata_types_QueryId, mut v_20: Tstrata_types_ObjectTypeId, mut v_29: Tstd_Option_28e54c83) -> Tstrata_types_Result_ff7d1914 {
let mut t_30: Big;
let mut t_31: u8;
let mut r_37: Tstrata_types_Result_8ab5c1dc;
let mut x_38: Tstrata_types_Result_8ab5c1dc;
let mut r_105: Tstrata_types_Result_ff7d1914;
let mut r_107: Tstrata_types_Result_ff7d1914;
t_30 = Big::S(3i64);
t_31 = __nm_blt(t_30, x_4.clone());
if (t_31) != 0 {
let mut t_32: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_33: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_34: Big;
let mut t_35: Big;
let mut t_36: Tstrata_types_Json;
t_32 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_33 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_34 = Big::S(3i64);
t_35 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_34.clone(), Big::S(0i64))) | (__nm_ble(t_35, t_34.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.QueryDef", &*{"array: out of bounds"});
} else {
}
t_36 = v_3[__nm_ix(((__nm_btos(t_34)) as u64))].clone();
r_37 = k_strata_kernel_json_de_distinct_set_104bb57d_u(t_32, t_33, t_36);
} else {
r_37 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_k6f46cb85();
}
x_38 = r_37;
{ let __nm_s = x_38;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8ab5c1dc::C0(__f0) => {
let mut v_39: Tstd_Set_284063f7;
let mut t_40: Big;
let mut t_41: u8;
let mut r_46: Tstrata_types_Result_0debdeea;
let mut x_47: Tstrata_types_Result_0debdeea;
let mut r_103: Tstrata_types_Result_ff7d1914;
v_39 = __f0;
t_40 = Big::S(4i64);
t_41 = __nm_blt(t_40, x_4.clone());
if (t_41) != 0 {
let mut t_42: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_063e37ad>;
let mut t_43: Big;
let mut t_44: Big;
let mut t_45: Tstrata_types_Json;
t_42 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_063e37ad { k_strata_kernel_json_de_types_OrderKey_c221357f(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_063e37ad>) };
t_43 = Big::S(4i64);
t_44 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_43.clone(), Big::S(0i64))) | (__nm_ble(t_44, t_43.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.QueryDef", &*{"array: out of bounds"});
} else {
}
t_45 = v_3[__nm_ix(((__nm_btos(t_43)) as u64))].clone();
r_46 = k_strata_kernel_json_de_array_2fea14b7_u(t_42, t_45);
} else {
r_46 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_k0dc7b569();
}
x_47 = r_46;
{ let __nm_s = x_47;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0debdeea::C0(__f0) => {
let mut v_48: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_49: Big;
let mut t_50: u8;
let mut r_55: Tstrata_types_Result_cb42b998;
let mut x_56: Tstrata_types_Result_cb42b998;
let mut r_101: Tstrata_types_Result_ff7d1914;
v_48 = __f0;
t_49 = Big::S(5i64);
t_50 = __nm_blt(t_49, x_4.clone());
if (t_50) != 0 {
let mut t_51: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_248e2173>;
let mut t_52: Big;
let mut t_53: Big;
let mut t_54: Tstrata_types_Json;
t_51 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_248e2173 { k_strata_kernel_json_de_u32_8630af84(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_248e2173>) };
t_52 = Big::S(5i64);
t_53 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_52.clone(), Big::S(0i64))) | (__nm_ble(t_53, t_52.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.QueryDef", &*{"array: out of bounds"});
} else {
}
t_54 = v_3[__nm_ix(((__nm_btos(t_52)) as u64))].clone();
r_55 = k_strata_kernel_json_de_option_8dbdf0f4_u(t_51, t_54);
} else {
r_55 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_k741358f3();
}
x_56 = r_55;
{ let __nm_s = x_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cb42b998::C0(__f0) => {
let mut v_57: Tstd_Option_e029f5cd;
let mut t_58: Big;
let mut t_59: u8;
let mut r_65: Tstrata_types_Result_358e0e88;
let mut x_66: Tstrata_types_Result_358e0e88;
let mut r_99: Tstrata_types_Result_ff7d1914;
v_57 = __f0;
t_58 = Big::S(6i64);
t_59 = __nm_blt(t_58, x_4.clone());
if (t_59) != 0 {
let mut t_60: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_090e02c8>;
let mut t_61: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_5a91c367>;
let mut t_62: Big;
let mut t_63: Big;
let mut t_64: Tstrata_types_Json;
t_60 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_090e02c8 { k_strata_kernel_json_de_types_AggregateDef_bcf3175e(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_090e02c8>) };
t_61 = k_strata_kernel_json_de_array_4931ac9f(t_60);
t_62 = Big::S(6i64);
t_63 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_62.clone(), Big::S(0i64))) | (__nm_ble(t_63, t_62.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.QueryDef", &*{"array: out of bounds"});
} else {
}
t_64 = v_3[__nm_ix(((__nm_btos(t_62)) as u64))].clone();
r_65 = k_strata_kernel_json_de_option_7416d285_u(t_61, t_64);
} else {
r_65 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_kef55a572();
}
x_66 = r_65;
{ let __nm_s = x_66;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_358e0e88::C0(__f0) => {
let mut v_67: Tstd_Option_b7a94a80;
let mut t_68: Big;
let mut t_69: u8;
let mut r_75: Tstrata_types_Result_b0cdcc13;
let mut x_76: Tstrata_types_Result_b0cdcc13;
let mut r_97: Tstrata_types_Result_ff7d1914;
v_67 = __f0;
t_68 = Big::S(7i64);
t_69 = __nm_blt(t_68, x_4.clone());
if (t_69) != 0 {
let mut t_70: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_71: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_45087c4d>;
let mut t_72: Big;
let mut t_73: Big;
let mut t_74: Tstrata_types_Json;
t_70 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_71 = k_strata_kernel_json_de_array_3951d5c8(t_70);
t_72 = Big::S(7i64);
t_73 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_72.clone(), Big::S(0i64))) | (__nm_ble(t_73, t_72.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.QueryDef", &*{"array: out of bounds"});
} else {
}
t_74 = v_3[__nm_ix(((__nm_btos(t_72)) as u64))].clone();
r_75 = k_strata_kernel_json_de_option_e28a71b2_u(t_71, t_74);
} else {
r_75 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_ka8266938();
}
x_76 = r_75;
{ let __nm_s = x_76;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b0cdcc13::C0(__f0) => {
let mut v_77: Tstd_Option_a1c65d1b;
let mut t_78: Big;
let mut t_79: u8;
let mut r_84: Tstrata_types_Result_abb4b459;
let mut x_85: Tstrata_types_Result_abb4b459;
let mut r_95: Tstrata_types_Result_ff7d1914;
v_77 = __f0;
t_78 = Big::S(8i64);
t_79 = __nm_blt(t_78, x_4.clone());
if (t_79) != 0 {
let mut t_80: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f2ce7847>;
let mut t_81: Big;
let mut t_82: Big;
let mut t_83: Tstrata_types_Json;
t_80 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_f2ce7847 { k_strata_kernel_json_de_types_TreeDef_c0077f48(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f2ce7847>) };
t_81 = Big::S(8i64);
t_82 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_81.clone(), Big::S(0i64))) | (__nm_ble(t_82, t_81.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.QueryDef", &*{"array: out of bounds"});
} else {
}
t_83 = {v_3}[__nm_ix(((__nm_btos(t_81)) as u64))].clone();
r_84 = k_strata_kernel_json_de_option_53110596_u(t_80, t_83);
} else {
r_84 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_kc6835540();
}
x_85 = r_84;
{ let __nm_s = x_85;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_abb4b459::C0(__f0) => {
let mut v_86: Tstd_Option_1397fb54;
let mut t_87: Big;
let mut t_88: u8;
let mut r_93: Tstrata_types_Result_ff7d1914;
v_86 = __f0;
t_87 = Big::S(9i64);
t_88 = __nm_blt(t_87, x_4.clone());
if (t_88) != 0 {
let mut t_89: Arc<String>;
let mut t_90: Arc<String>;
let mut t_91: Arc<String>;
t_89 = __nm_bdec(x_4);
t_90 = __nm_cat(__nm_t48d9220caae0810f(), &*{t_89});
t_91 = __nm_cat(t_90, &*{", expected fewer elements in array"});
r_93 = Tstrata_types_Result_ff7d1914 { v: Arc::new(__nm_Tstrata_types_Result_ff7d1914::C1(t_91)) };
} else {
let mut t_92: Tstrata_types_QueryDef;
t_92 = Tstrata_types_QueryDef { f_0: v_12, f_1: v_20, f_2: v_29, f_3: v_39, f_4: v_48, f_5: v_57, f_6: v_67, f_7: v_77, f_8: v_86 };
r_93 = Tstrata_types_Result_ff7d1914 { v: Arc::new(__nm_Tstrata_types_Result_ff7d1914::C0(t_92)) };
}
r_95 = r_93;
}
__nm_Tstrata_types_Result_abb4b459::C1(__f0) => {
let mut v_94: Arc<String>;
v_94 = __f0;
r_95 = Tstrata_types_Result_ff7d1914 { v: Arc::new(__nm_Tstrata_types_Result_ff7d1914::C1(v_94)) };
}
_ => {
__nm_trap();
}
}
}
r_97 = r_95;
}
__nm_Tstrata_types_Result_b0cdcc13::C1(__f0) => {
let mut v_96: Arc<String>;
v_96 = __f0;
r_97 = Tstrata_types_Result_ff7d1914 { v: Arc::new(__nm_Tstrata_types_Result_ff7d1914::C1(v_96)) };
}
_ => {
__nm_trap();
}
}
}
r_99 = r_97;
}
__nm_Tstrata_types_Result_358e0e88::C1(__f0) => {
let mut v_98: Arc<String>;
v_98 = __f0;
r_99 = Tstrata_types_Result_ff7d1914 { v: Arc::new(__nm_Tstrata_types_Result_ff7d1914::C1(v_98)) };
}
_ => {
__nm_trap();
}
}
}
r_101 = r_99;
}
__nm_Tstrata_types_Result_cb42b998::C1(__f0) => {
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
__nm_Tstrata_types_Result_0debdeea::C1(__f0) => {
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
__nm_Tstrata_types_Result_8ab5c1dc::C1(__f0) => {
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
return r_107;
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_o4(mut v_112: Tstd_Map_3e2222ea) -> Tstrata_types_Result_ff7d1914 {
let mut t_113: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_114: Tstd_Option_3ee93bd4;
let mut r_117: Tstd_Option_88884a1d;
let mut x_118: Tstd_Option_88884a1d;
let mut t_119: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_120: Tstd_Option_3ee93bd4;
let mut r_123: Tstd_Option_6287af5a;
let mut x_124: Tstd_Option_6287af5a;
let mut t_125: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_126: Tstd_Option_3ee93bd4;
let mut r_130: Tstd_Option_ac79e080;
let mut x_131: Tstd_Option_ac79e080;
let mut t_132: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_133: Tstd_Option_3ee93bd4;
let mut r_138: Tstd_Option_cfd842d4;
let mut x_139: Tstd_Option_cfd842d4;
let mut t_140: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_141: Tstd_Option_3ee93bd4;
let mut r_145: Tstd_Option_1ddf5762;
let mut x_146: Tstd_Option_1ddf5762;
let mut t_147: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_148: Tstd_Option_3ee93bd4;
let mut r_152: Tstd_Option_78d0d399;
let mut x_153: Tstd_Option_78d0d399;
let mut t_154: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_155: Tstd_Option_3ee93bd4;
let mut r_160: Tstd_Option_5f8060c7;
let mut x_161: Tstd_Option_5f8060c7;
let mut t_162: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_163: Tstd_Option_3ee93bd4;
let mut r_168: Tstd_Option_bc173aa9;
let mut x_169: Tstd_Option_bc173aa9;
let mut t_170: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_171: Tstd_Option_3ee93bd4;
let mut r_175: Tstd_Option_fe50e6d1;
let mut x_176: Tstd_Option_fe50e6d1;
let mut x_177: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_183: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_184: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_190: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_191: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_197: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_198: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_204: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_205: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_211: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_212: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_218: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_219: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_225: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_226: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_232: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_233: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_239: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_240: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_241: Tstd_Option_28373926;
let mut t_242: Tstd_Option_28373926;
let mut t_244: u64;
let mut t_245: u64;
let mut r_298: Tstrata_types_Result_ff7d1914;
let mut r_299: Tstrata_types_Result_ff7d1914;
t_113 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_114 = k_std_map_get_a108ffd7_u(t_113, v_112.clone(), __nm_tfde4253a55b7c4de());
{ let __nm_s = t_114;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_117 = __nm_cc917c36bad2dd3fb();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_115: Tstrata_types_Json;
let mut t_116: Tstrata_types_Result_1a60211b;
v_115 = __f0;
t_116 = k_strata_kernel_json_de_types_QueryId_d198f5ba(v_115);
r_117 = Tstd_Option_88884a1d { v: Arc::new(__nm_Tstd_Option_88884a1d::C1(t_116)) };
}
_ => {
__nm_trap();
}
}
}
x_118 = r_117;
t_119 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_120 = k_std_map_get_a108ffd7_u(t_119, v_112.clone(), __nm_t4fedd35a5b9918c4());
{ let __nm_s = t_120;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_123 = __nm_c2664c713c57c4b46();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_121: Tstrata_types_Json;
let mut t_122: Tstrata_types_Result_b458f903;
v_121 = __f0;
t_122 = k_strata_kernel_json_de_types_ObjectTypeId_8f337c83(v_121);
r_123 = Tstd_Option_6287af5a { v: Arc::new(__nm_Tstd_Option_6287af5a::C1(t_122)) };
}
_ => {
__nm_trap();
}
}
}
x_124 = r_123;
t_125 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_126 = k_std_map_get_a108ffd7_u(t_125, v_112.clone(), __nm_tf3f8f96fae6e76bf());
{ let __nm_s = t_126;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_130 = __nm_c2c20d611f64605f5();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_127: Tstrata_types_Json;
v_127 = __f0;
r_130 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_o6(v_127);
}
_ => {
__nm_trap();
}
}
}
x_131 = r_130;
t_132 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_133 = k_std_map_get_a108ffd7_u(t_132, v_112.clone(), __nm_t2d60b2b1a716461a());
{ let __nm_s = t_133;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_138 = __nm_c434309fe84a9b99c();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_134: Tstrata_types_Json;
v_134 = __f0;
r_138 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_o7(v_134);
}
_ => {
__nm_trap();
}
}
}
x_139 = r_138;
t_140 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_141 = k_std_map_get_a108ffd7_u(t_140, v_112.clone(), __nm_t606212efb0adb18f());
{ let __nm_s = t_141;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_145 = __nm_c2e0f6eb174468024();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_142: Tstrata_types_Json;
v_142 = __f0;
r_145 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_o8(v_142);
}
_ => {
__nm_trap();
}
}
}
x_146 = r_145;
t_147 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_148 = k_std_map_get_a108ffd7_u(t_147, v_112.clone(), __nm_t8d53b279f1d70d53());
{ let __nm_s = t_148;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_152 = __nm_ce7554af0ee394747();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_149: Tstrata_types_Json;
v_149 = __f0;
r_152 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_o9(v_149);
}
_ => {
__nm_trap();
}
}
}
x_153 = r_152;
t_154 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_155 = k_std_map_get_a108ffd7_u(t_154, v_112.clone(), __nm_t96ee68cd03f2d0ec());
{ let __nm_s = t_155;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_160 = __nm_cb168979bbac9ee12();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_156: Tstrata_types_Json;
v_156 = __f0;
r_160 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_o10(v_156);
}
_ => {
__nm_trap();
}
}
}
x_161 = r_160;
t_162 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_163 = k_std_map_get_a108ffd7_u(t_162, v_112.clone(), __nm_tea36f69bb5c793b6());
{ let __nm_s = t_163;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_168 = __nm_cccf93e6f609840f3();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_164: Tstrata_types_Json;
v_164 = __f0;
r_168 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_o11(v_164);
}
_ => {
__nm_trap();
}
}
}
x_169 = r_168;
t_170 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_171 = k_std_map_get_a108ffd7_u(t_170, v_112, __nm_taf37f50cf07d7049());
{ let __nm_s = t_171;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_175 = __nm_c7eeb2a70cbcf174f();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_172: Tstrata_types_Json;
v_172 = __f0;
r_175 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_o12(v_172);
}
_ => {
__nm_trap();
}
}
}
x_176 = r_175;
x_177 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_k46ea2341();
{ let __nm_s = x_118.clone();
match &*__nm_s.v {
__nm_Tstd_Option_88884a1d::C0 => {
r_183 = x_177;
}
__nm_Tstd_Option_88884a1d::C1(__f0) => {
let mut v_178: Tstrata_types_Result_1a60211b;
v_178 = __f0.clone();
r_183 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_o13(v_178, x_177);
}
_ => {
__nm_trap();
}
}
}
x_184 = r_183;
{ let __nm_s = x_124.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6287af5a::C0 => {
r_190 = x_184;
}
__nm_Tstd_Option_6287af5a::C1(__f0) => {
let mut v_185: Tstrata_types_Result_b458f903;
v_185 = __f0.clone();
r_190 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_o14(v_185, x_184);
}
_ => {
__nm_trap();
}
}
}
x_191 = r_190;
{ let __nm_s = x_131.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac79e080::C0 => {
r_197 = x_191;
}
__nm_Tstd_Option_ac79e080::C1(__f0) => {
let mut v_192: Tstrata_types_Result_9f986ba3;
v_192 = __f0.clone();
r_197 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_o15(v_192, x_191);
}
_ => {
__nm_trap();
}
}
}
x_198 = r_197;
{ let __nm_s = x_139.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cfd842d4::C0 => {
r_204 = x_198;
}
__nm_Tstd_Option_cfd842d4::C1(__f0) => {
let mut v_199: Tstrata_types_Result_8ab5c1dc;
v_199 = __f0.clone();
r_204 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_o16(v_199, x_198);
}
_ => {
__nm_trap();
}
}
}
x_205 = r_204;
{ let __nm_s = x_146.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1ddf5762::C0 => {
r_211 = x_205;
}
__nm_Tstd_Option_1ddf5762::C1(__f0) => {
let mut v_206: Tstrata_types_Result_0debdeea;
v_206 = __f0.clone();
r_211 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_o17(v_206, x_205);
}
_ => {
__nm_trap();
}
}
}
x_212 = r_211;
{ let __nm_s = x_153.clone();
match &*__nm_s.v {
__nm_Tstd_Option_78d0d399::C0 => {
r_218 = x_212;
}
__nm_Tstd_Option_78d0d399::C1(__f0) => {
let mut v_213: Tstrata_types_Result_cb42b998;
v_213 = __f0.clone();
r_218 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_o18(v_213, x_212);
}
_ => {
__nm_trap();
}
}
}
x_219 = r_218;
{ let __nm_s = x_161.clone();
match &*__nm_s.v {
__nm_Tstd_Option_5f8060c7::C0 => {
r_225 = x_219;
}
__nm_Tstd_Option_5f8060c7::C1(__f0) => {
let mut v_220: Tstrata_types_Result_358e0e88;
v_220 = __f0.clone();
r_225 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_o19(v_220, x_219);
}
_ => {
__nm_trap();
}
}
}
x_226 = r_225;
{ let __nm_s = x_169.clone();
match &*__nm_s.v {
__nm_Tstd_Option_bc173aa9::C0 => {
r_232 = x_226;
}
__nm_Tstd_Option_bc173aa9::C1(__f0) => {
let mut v_227: Tstrata_types_Result_b0cdcc13;
v_227 = __f0.clone();
r_232 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_o20(v_227, x_226);
}
_ => {
__nm_trap();
}
}
}
x_233 = r_232;
{ let __nm_s = x_176.clone();
match &*__nm_s.v {
__nm_Tstd_Option_fe50e6d1::C0 => {
r_239 = x_233;
}
__nm_Tstd_Option_fe50e6d1::C1(__f0) => {
let mut v_234: Tstrata_types_Result_abb4b459;
v_234 = __f0.clone();
r_239 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_o21(v_234, x_233);
}
_ => {
__nm_trap();
}
}
}
x_240 = r_239;
t_241 = __nm_c144fb41293019ffb();
t_242 = t_241;
t_244 = 0u64;
t_245 = (x_240.len() as u64);
'l_L_246: loop {
__nm_tick("strata.kernel.json.de.types.QueryDef");
let mut t_243: Tstd_Tuple2_c93ae201;
let mut r_250: Tstd_Option_28373926;
if ((((t_244) >= (t_245)) as u8)) != 0 {
break 'l_L_246;
} else {
}
t_243 = x_240[__nm_ix(t_244)].clone();
{ let __nm_s = t_242.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_250 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_243)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_247: Tstd_Tuple2_c93ae201;
v_247 = __f0.clone();
r_250 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_o22(t_243, v_247, t_242);
}
_ => {
__nm_trap();
}
}
}
t_242 = r_250;
t_244 = (t_244).wrapping_add(1u64);
}
{ let __nm_s = t_242;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
r_298 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_o5(x_118, x_124, x_131, x_139, x_146, x_153, x_161, x_169, x_176);
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_297: Tstd_Tuple2_c93ae201;
v_297 = __f0;
r_298 = Tstrata_types_Result_ff7d1914 { v: Arc::new(__nm_Tstrata_types_Result_ff7d1914::C1(v_297.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_299 = r_298;
return r_299;
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_o5(mut x_118: Tstd_Option_88884a1d, mut x_124: Tstd_Option_6287af5a, mut x_131: Tstd_Option_ac79e080, mut x_139: Tstd_Option_cfd842d4, mut x_146: Tstd_Option_1ddf5762, mut x_153: Tstd_Option_78d0d399, mut x_161: Tstd_Option_5f8060c7, mut x_169: Tstd_Option_bc173aa9, mut x_176: Tstd_Option_fe50e6d1) -> Tstrata_types_Result_ff7d1914 {
let mut r_252: Tstrata_types_Result_1a60211b;
let mut r_296: Tstrata_types_Result_ff7d1914;
let mut r_298: Tstrata_types_Result_ff7d1914;
{ let __nm_s = x_118;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_88884a1d::C0 => {
r_252 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_k5c15a11a();
}
__nm_Tstd_Option_88884a1d::C1(__f0) => {
let mut v_251: Tstrata_types_Result_1a60211b;
v_251 = __f0;
r_252 = v_251;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_252;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1a60211b::C0(__f0) => {
let mut v_253: Tstrata_types_QueryId;
let mut r_255: Tstrata_types_Result_b458f903;
let mut r_294: Tstrata_types_Result_ff7d1914;
v_253 = __f0;
{ let __nm_s = x_124;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6287af5a::C0 => {
r_255 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_kb81d2416();
}
__nm_Tstd_Option_6287af5a::C1(__f0) => {
let mut v_254: Tstrata_types_Result_b458f903;
v_254 = __f0;
r_255 = v_254;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_255;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
let mut v_256: Tstrata_types_ObjectTypeId;
let mut r_258: Tstrata_types_Result_9f986ba3;
let mut r_292: Tstrata_types_Result_ff7d1914;
v_256 = __f0;
{ let __nm_s = x_131;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac79e080::C0 => {
r_258 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_k36abb231();
}
__nm_Tstd_Option_ac79e080::C1(__f0) => {
let mut v_257: Tstrata_types_Result_9f986ba3;
v_257 = __f0;
r_258 = v_257;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_258;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
let mut v_259: Tstd_Option_28e54c83;
let mut r_261: Tstrata_types_Result_8ab5c1dc;
let mut r_290: Tstrata_types_Result_ff7d1914;
v_259 = __f0;
{ let __nm_s = x_139;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cfd842d4::C0 => {
r_261 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_k76b67f04();
}
__nm_Tstd_Option_cfd842d4::C1(__f0) => {
let mut v_260: Tstrata_types_Result_8ab5c1dc;
v_260 = __f0;
r_261 = v_260;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_261;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8ab5c1dc::C0(__f0) => {
let mut v_262: Tstd_Set_284063f7;
let mut r_264: Tstrata_types_Result_0debdeea;
let mut r_288: Tstrata_types_Result_ff7d1914;
v_262 = __f0;
{ let __nm_s = x_146;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1ddf5762::C0 => {
r_264 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_kb56c3651();
}
__nm_Tstd_Option_1ddf5762::C1(__f0) => {
let mut v_263: Tstrata_types_Result_0debdeea;
v_263 = __f0;
r_264 = v_263;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_264;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0debdeea::C0(__f0) => {
let mut v_265: Arc<Vec<Tstrata_types_OrderKey>>;
let mut r_267: Tstrata_types_Result_cb42b998;
let mut r_286: Tstrata_types_Result_ff7d1914;
v_265 = __f0;
{ let __nm_s = x_153;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_78d0d399::C0 => {
r_267 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_k7978adb4();
}
__nm_Tstd_Option_78d0d399::C1(__f0) => {
let mut v_266: Tstrata_types_Result_cb42b998;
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
__nm_Tstrata_types_Result_cb42b998::C0(__f0) => {
let mut v_268: Tstd_Option_e029f5cd;
let mut r_270: Tstrata_types_Result_358e0e88;
let mut r_284: Tstrata_types_Result_ff7d1914;
v_268 = __f0;
{ let __nm_s = x_161;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_5f8060c7::C0 => {
r_270 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_kef55a572();
}
__nm_Tstd_Option_5f8060c7::C1(__f0) => {
let mut v_269: Tstrata_types_Result_358e0e88;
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
__nm_Tstrata_types_Result_358e0e88::C0(__f0) => {
let mut v_271: Tstd_Option_b7a94a80;
let mut r_273: Tstrata_types_Result_b0cdcc13;
let mut r_282: Tstrata_types_Result_ff7d1914;
v_271 = __f0;
{ let __nm_s = x_169;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_bc173aa9::C0 => {
r_273 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_ka8266938();
}
__nm_Tstd_Option_bc173aa9::C1(__f0) => {
let mut v_272: Tstrata_types_Result_b0cdcc13;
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
__nm_Tstrata_types_Result_b0cdcc13::C0(__f0) => {
let mut v_274: Tstd_Option_a1c65d1b;
let mut r_276: Tstrata_types_Result_abb4b459;
let mut r_280: Tstrata_types_Result_ff7d1914;
v_274 = __f0;
{ let __nm_s = x_176;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fe50e6d1::C0 => {
r_276 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_kc6835540();
}
__nm_Tstd_Option_fe50e6d1::C1(__f0) => {
let mut v_275: Tstrata_types_Result_abb4b459;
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
__nm_Tstrata_types_Result_abb4b459::C0(__f0) => {
let mut v_277: Tstd_Option_1397fb54;
let mut t_278: Tstrata_types_QueryDef;
v_277 = __f0;
t_278 = Tstrata_types_QueryDef { f_0: v_253, f_1: v_256, f_2: v_259, f_3: v_262, f_4: v_265, f_5: v_268, f_6: v_271, f_7: v_274, f_8: v_277 };
r_280 = Tstrata_types_Result_ff7d1914 { v: Arc::new(__nm_Tstrata_types_Result_ff7d1914::C0(t_278)) };
}
__nm_Tstrata_types_Result_abb4b459::C1(__f0) => {
let mut v_279: Arc<String>;
v_279 = __f0;
r_280 = Tstrata_types_Result_ff7d1914 { v: Arc::new(__nm_Tstrata_types_Result_ff7d1914::C1(v_279)) };
}
_ => {
__nm_trap();
}
}
}
r_282 = r_280;
}
__nm_Tstrata_types_Result_b0cdcc13::C1(__f0) => {
let mut v_281: Arc<String>;
v_281 = __f0;
r_282 = Tstrata_types_Result_ff7d1914 { v: Arc::new(__nm_Tstrata_types_Result_ff7d1914::C1(v_281)) };
}
_ => {
__nm_trap();
}
}
}
r_284 = r_282;
}
__nm_Tstrata_types_Result_358e0e88::C1(__f0) => {
let mut v_283: Arc<String>;
v_283 = __f0;
r_284 = Tstrata_types_Result_ff7d1914 { v: Arc::new(__nm_Tstrata_types_Result_ff7d1914::C1(v_283)) };
}
_ => {
__nm_trap();
}
}
}
r_286 = r_284;
}
__nm_Tstrata_types_Result_cb42b998::C1(__f0) => {
let mut v_285: Arc<String>;
v_285 = __f0;
r_286 = Tstrata_types_Result_ff7d1914 { v: Arc::new(__nm_Tstrata_types_Result_ff7d1914::C1(v_285)) };
}
_ => {
__nm_trap();
}
}
}
r_288 = r_286;
}
__nm_Tstrata_types_Result_0debdeea::C1(__f0) => {
let mut v_287: Arc<String>;
v_287 = __f0;
r_288 = Tstrata_types_Result_ff7d1914 { v: Arc::new(__nm_Tstrata_types_Result_ff7d1914::C1(v_287)) };
}
_ => {
__nm_trap();
}
}
}
r_290 = r_288;
}
__nm_Tstrata_types_Result_8ab5c1dc::C1(__f0) => {
let mut v_289: Arc<String>;
v_289 = __f0;
r_290 = Tstrata_types_Result_ff7d1914 { v: Arc::new(__nm_Tstrata_types_Result_ff7d1914::C1(v_289)) };
}
_ => {
__nm_trap();
}
}
}
r_292 = r_290;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
let mut v_291: Arc<String>;
v_291 = __f0;
r_292 = Tstrata_types_Result_ff7d1914 { v: Arc::new(__nm_Tstrata_types_Result_ff7d1914::C1(v_291)) };
}
_ => {
__nm_trap();
}
}
}
r_294 = r_292;
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_293: Arc<String>;
v_293 = __f0;
r_294 = Tstrata_types_Result_ff7d1914 { v: Arc::new(__nm_Tstrata_types_Result_ff7d1914::C1(v_293)) };
}
_ => {
__nm_trap();
}
}
}
r_296 = r_294;
}
__nm_Tstrata_types_Result_1a60211b::C1(__f0) => {
let mut v_295: Arc<String>;
v_295 = __f0;
r_296 = Tstrata_types_Result_ff7d1914 { v: Arc::new(__nm_Tstrata_types_Result_ff7d1914::C1(v_295)) };
}
_ => {
__nm_trap();
}
}
}
r_298 = r_296;
return r_298;
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_o6(mut v_127: Tstrata_types_Json) -> Tstd_Option_ac79e080 {
let mut t_128: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>;
let mut t_129: Tstrata_types_Result_9f986ba3;
let mut r_130: Tstd_Option_ac79e080;
t_128 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_51e0da99 { k_strata_kernel_json_de_types_Expr_5fe5a722(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>) };
t_129 = k_strata_kernel_json_de_option_2f131468_u(t_128, v_127);
r_130 = Tstd_Option_ac79e080 { v: Arc::new(__nm_Tstd_Option_ac79e080::C1(t_129)) };
return r_130;
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_o7(mut v_134: Tstrata_types_Json) -> Tstd_Option_cfd842d4 {
let mut t_135: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_136: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_137: Tstrata_types_Result_8ab5c1dc;
let mut r_138: Tstd_Option_cfd842d4;
t_135 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_136 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_137 = k_strata_kernel_json_de_distinct_set_104bb57d_u(t_135, t_136, v_134);
r_138 = Tstd_Option_cfd842d4 { v: Arc::new(__nm_Tstd_Option_cfd842d4::C1(t_137)) };
return r_138;
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_o8(mut v_142: Tstrata_types_Json) -> Tstd_Option_1ddf5762 {
let mut t_143: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_063e37ad>;
let mut t_144: Tstrata_types_Result_0debdeea;
let mut r_145: Tstd_Option_1ddf5762;
t_143 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_063e37ad { k_strata_kernel_json_de_types_OrderKey_c221357f(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_063e37ad>) };
t_144 = k_strata_kernel_json_de_array_2fea14b7_u(t_143, v_142);
r_145 = Tstd_Option_1ddf5762 { v: Arc::new(__nm_Tstd_Option_1ddf5762::C1(t_144)) };
return r_145;
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_o9(mut v_149: Tstrata_types_Json) -> Tstd_Option_78d0d399 {
let mut t_150: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_248e2173>;
let mut t_151: Tstrata_types_Result_cb42b998;
let mut r_152: Tstd_Option_78d0d399;
t_150 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_248e2173 { k_strata_kernel_json_de_u32_8630af84(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_248e2173>) };
t_151 = k_strata_kernel_json_de_option_8dbdf0f4_u(t_150, v_149);
r_152 = Tstd_Option_78d0d399 { v: Arc::new(__nm_Tstd_Option_78d0d399::C1(t_151)) };
return r_152;
}

pub fn k_strata_kernel_json_de_types_Resource_2c6aaa6f(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_c643d33e {
let mut r_100: Tstrata_types_Result_c643d33e;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_2: Arc<String>;
v_2 = __f0.clone();
r_100 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_o0(v_2);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_17: Tstd_Map_3e2222ea;
v_17 = __f0.clone();
r_100 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_o1(v_17);
}
_ => {
r_100 = k_strata_kernel_json_de_invalid_d1ff09a4_u(a0, __nm_t433218495f2dcbde());
}
}
}
return r_100;
}

fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_k4e97199d__nm_init() -> Tstrata_types_Result_3c2432f4 {
let mut t_0: Tstd_Option_1e37c2cf;
t_0 = __nm_c16103859689dab33();
return Tstrata_types_Result_3c2432f4 { v: Arc::new(__nm_Tstrata_types_Result_3c2432f4::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_k4e97199d() -> Tstrata_types_Result_3c2432f4 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_Resource_2c6aaa6f_k4e97199d, k_strata_kernel_json_de_types_Resource_2c6aaa6f_k4e97199d__nm_init)) }

fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_k544fdecc__nm_init() -> Tstrata_types_Result_c643d33e {
let mut t_0: Tstrata_types_Resource;
t_0 = __nm_c30c5d40f00a2c96d();
return Tstrata_types_Result_c643d33e { v: Arc::new(__nm_Tstrata_types_Result_c643d33e::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_k544fdecc() -> Tstrata_types_Result_c643d33e { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_Resource_2c6aaa6f_k544fdecc, k_strata_kernel_json_de_types_Resource_2c6aaa6f_k544fdecc__nm_init)) }

fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_k54ddc8e8__nm_init() -> Tstrata_types_Result_c643d33e {
return Tstrata_types_Result_c643d33e { v: Arc::new(__nm_Tstrata_types_Result_c643d33e::C1(__nm_te654866c8ae40c16())) };
}

pub fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_k54ddc8e8() -> Tstrata_types_Result_c643d33e { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_Resource_2c6aaa6f_k54ddc8e8, k_strata_kernel_json_de_types_Resource_2c6aaa6f_k54ddc8e8__nm_init)) }

fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_k785f825f__nm_init() -> Tstrata_types_Result_c643d33e {
let mut t_0: Tstrata_types_Resource;
t_0 = __nm_ccfc0a74771f0e8eb();
return Tstrata_types_Result_c643d33e { v: Arc::new(__nm_Tstrata_types_Result_c643d33e::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_k785f825f() -> Tstrata_types_Result_c643d33e { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_Resource_2c6aaa6f_k785f825f, k_strata_kernel_json_de_types_Resource_2c6aaa6f_k785f825f__nm_init)) }

fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_k7b24315b__nm_init() -> Tstrata_types_Result_c643d33e {
let mut t_0: Tstrata_types_Resource;
t_0 = __nm_c27b418a23f25aac2();
return Tstrata_types_Result_c643d33e { v: Arc::new(__nm_Tstrata_types_Result_c643d33e::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_k7b24315b() -> Tstrata_types_Result_c643d33e { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_Resource_2c6aaa6f_k7b24315b, k_strata_kernel_json_de_types_Resource_2c6aaa6f_k7b24315b__nm_init)) }

fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_k91ad9683__nm_init() -> Tstrata_types_Result_c643d33e {
return Tstrata_types_Result_c643d33e { v: Arc::new(__nm_Tstrata_types_Result_c643d33e::C1(__nm_tb0520e1a5a85dd8e())) };
}

pub fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_k91ad9683() -> Tstrata_types_Result_c643d33e { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_Resource_2c6aaa6f_k91ad9683, k_strata_kernel_json_de_types_Resource_2c6aaa6f_k91ad9683__nm_init)) }

fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_kc5d884cc__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_kc5d884cc() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_Resource_2c6aaa6f_kc5d884cc, k_strata_kernel_json_de_types_Resource_2c6aaa6f_kc5d884cc__nm_init)) }

fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_kcdff23f8__nm_init() -> Tstrata_types_Result_c643d33e {
return Tstrata_types_Result_c643d33e { v: Arc::new(__nm_Tstrata_types_Result_c643d33e::C1(__nm_t92f13af8cbebf301())) };
}

pub fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_kcdff23f8() -> Tstrata_types_Result_c643d33e { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_Resource_2c6aaa6f_kcdff23f8, k_strata_kernel_json_de_types_Resource_2c6aaa6f_kcdff23f8__nm_init)) }

pub fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_o0(mut v_2: Arc<String>) -> Tstrata_types_Result_c643d33e {
let mut x_3: Arc<String>;
let mut t_4: u8;
let mut r_15: Tstrata_types_Result_c643d33e;
let mut r_100: Tstrata_types_Result_c643d33e;
x_3 = v_2;
t_4 = __nm_seq(&*{x_3.as_str()}, &*{"Object"});
if (t_4) != 0 {
r_15 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_k54ddc8e8();
} else {
let mut t_5: u8;
let mut r_14: Tstrata_types_Result_c643d33e;
t_5 = __nm_seq(&*{x_3.as_str()}, &*{"AnyObject"});
if (t_5) != 0 {
r_14 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_k785f825f();
} else {
let mut t_6: u8;
let mut r_13: Tstrata_types_Result_c643d33e;
t_6 = __nm_seq(&*{x_3.as_str()}, &*{"Schema"});
if (t_6) != 0 {
r_13 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_k544fdecc();
} else {
let mut t_7: u8;
let mut r_12: Tstrata_types_Result_c643d33e;
t_7 = __nm_seq(&*{x_3.as_str()}, &*{"Members"});
if (t_7) != 0 {
r_12 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_k7b24315b();
} else {
let mut t_8: u8;
let mut r_11: Tstrata_types_Result_c643d33e;
t_8 = __nm_seq(&*{x_3.as_str()}, &*{"Ledger"});
if (t_8) != 0 {
r_11 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_kcdff23f8();
} else {
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
t_9 = __nm_cat(__nm_t8145eac8b439b158(), &*{x_3});
t_10 = __nm_cat(t_9, &*{"`, expected one of `Object`, `AnyObject`, `Schema`, `Members`, `Ledger`"});
r_11 = Tstrata_types_Result_c643d33e { v: Arc::new(__nm_Tstrata_types_Result_c643d33e::C1(t_10)) };
}
r_12 = r_11;
}
r_13 = r_12;
}
r_14 = r_13;
}
r_15 = r_14;
}
r_100 = r_15;
return r_100;
}

pub fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_o1(mut v_17: Tstd_Map_3e2222ea) -> Tstrata_types_Result_c643d33e {
let mut t_18: Big;
let mut t_19: Big;
let mut t_20: u8;
let mut r_99: Tstrata_types_Result_c643d33e;
let mut r_100: Tstrata_types_Result_c643d33e;
t_18 = k_std_map_size_a9803e75(v_17.clone());
t_19 = Big::S(1i64);
t_20 = __nm_beq(t_18, t_19);
if (t_20) != 0 {
let mut t_21: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_22: Big;
let mut t_23: Big;
let mut t_24: Tstd_Tuple2_10f8778a;
let mut t_25: u8;
let mut r_98: Tstrata_types_Result_c643d33e;
t_21 = k_std_map_entries_cdcfb600(v_17);
t_22 = Big::S(0i64);
t_23 = __nm_bofu((((t_21.len() as u64)) as u128));
if (((__nm_blt(t_22.clone(), Big::S(0i64))) | (__nm_ble(t_23, t_22.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.Resource", &*{"array: out of bounds"});
} else {
}
t_24 = {t_21}[__nm_ix(((__nm_btos(t_22)) as u64))].clone();
t_25 = __nm_seq(&*{t_24.f_0.as_str()}, &*{"Object"});
if (t_25) != 0 {
let mut t_26: Tstrata_types_Result_b458f903;
let mut r_30: Tstrata_types_Result_c643d33e;
t_26 = k_strata_kernel_json_de_types_ObjectTypeId_8f337c83(t_24.f_1);
{ let __nm_s = t_26;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
let mut v_27: Tstrata_types_ObjectTypeId;
let mut t_28: Tstrata_types_Resource;
v_27 = __f0;
t_28 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(v_27)) };
r_30 = Tstrata_types_Result_c643d33e { v: Arc::new(__nm_Tstrata_types_Result_c643d33e::C0(t_28)) };
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_29: Arc<String>;
v_29 = __f0;
r_30 = Tstrata_types_Result_c643d33e { v: Arc::new(__nm_Tstrata_types_Result_c643d33e::C1(v_29)) };
}
_ => {
__nm_trap();
}
}
}
r_98 = r_30;
} else {
let mut t_31: u8;
let mut r_97: Tstrata_types_Result_c643d33e;
t_31 = __nm_seq(&*{t_24.f_0.as_str()}, &*{"AnyObject"});
if (t_31) != 0 {
let mut r_37: Tstrata_types_Result_c643d33e;
{ let __nm_s = t_24.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_37 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_k785f825f();
}
_ => {
r_37 = k_strata_kernel_json_de_invalid_d1ff09a4_u(t_24.f_1, __nm_tdf174922d38a9e92());
}
}
}
r_97 = r_37;
} else {
let mut t_38: u8;
let mut r_96: Tstrata_types_Result_c643d33e;
t_38 = __nm_seq(&*{t_24.f_0.as_str()}, &*{"Schema"});
if (t_38) != 0 {
let mut r_44: Tstrata_types_Result_c643d33e;
{ let __nm_s = t_24.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_44 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_k544fdecc();
}
_ => {
r_44 = k_strata_kernel_json_de_invalid_d1ff09a4_u(t_24.f_1, __nm_tdf174922d38a9e92());
}
}
}
r_96 = r_44;
} else {
let mut t_45: u8;
let mut r_95: Tstrata_types_Result_c643d33e;
t_45 = __nm_seq(&*{t_24.f_0.as_str()}, &*{"Members"});
if (t_45) != 0 {
let mut r_51: Tstrata_types_Result_c643d33e;
{ let __nm_s = t_24.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_51 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_k7b24315b();
}
_ => {
r_51 = k_strata_kernel_json_de_invalid_d1ff09a4_u(t_24.f_1, __nm_tdf174922d38a9e92());
}
}
}
r_95 = r_51;
} else {
let mut t_52: u8;
let mut r_94: Tstrata_types_Result_c643d33e;
t_52 = __nm_seq(&*{t_24.f_0.as_str()}, &*{"Ledger"});
if (t_52) != 0 {
let mut r_91: Tstrata_types_Result_c643d33e;
{ let __nm_s = t_24.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_57: Tstd_Map_3e2222ea;
let mut t_58: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_59: Tstd_Option_3ee93bd4;
let mut r_63: Tstd_Option_50b0918d;
let mut x_64: Tstd_Option_50b0918d;
let mut x_65: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_71: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_72: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_73: Tstd_Option_28373926;
let mut t_74: Tstd_Option_28373926;
let mut t_76: u64;
let mut t_77: u64;
let mut r_90: Tstrata_types_Result_c643d33e;
v_57 = __f0.clone();
t_58 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_59 = k_std_map_get_a108ffd7_u(t_58, v_57, __nm_tdf174922d38a9e92());
{ let __nm_s = t_59;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_63 = __nm_c9f11b76b853d90bc();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_60: Tstrata_types_Json;
let mut t_61: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_142d2a70>;
let mut t_62: Tstrata_types_Result_3c2432f4;
v_60 = __f0;
t_61 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_142d2a70 { k_strata_kernel_json_de_types_LedgerUnit_ed5ae112(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_142d2a70>) };
t_62 = k_strata_kernel_json_de_option_b69ce99d_u(t_61, v_60);
r_63 = Tstd_Option_50b0918d { v: Arc::new(__nm_Tstd_Option_50b0918d::C1(t_62)) };
}
_ => {
__nm_trap();
}
}
}
x_64 = r_63;
x_65 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_kc5d884cc();
{ let __nm_s = x_64.clone();
match &*__nm_s.v {
__nm_Tstd_Option_50b0918d::C0 => {
r_71 = x_65;
}
__nm_Tstd_Option_50b0918d::C1(__f0) => {
let mut v_66: Tstrata_types_Result_3c2432f4;
let mut r_70: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_66 = __f0.clone();
{ let __nm_s = v_66;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3c2432f4::C0(__f0) => {
r_70 = x_65;
}
__nm_Tstrata_types_Result_3c2432f4::C1(__f0) => {
let mut v_68: Arc<String>;
let mut t_69: Tstd_Tuple2_c93ae201;
v_68 = __f0;
t_69 = Tstd_Tuple2_c93ae201 { f_0: __nm_tdf174922d38a9e92(), f_1: v_68 };
r_70 = { let mut __t = x_65; let __v = t_69; __nm_push("strata.kernel.json.de.types.Resource", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_71 = r_70;
}
_ => {
__nm_trap();
}
}
}
x_72 = r_71;
t_73 = __nm_c144fb41293019ffb();
t_74 = t_73;
t_76 = 0u64;
t_77 = (x_72.len() as u64);
'l_L_78: loop {
__nm_tick("strata.kernel.json.de.types.Resource");
let mut t_75: Tstd_Tuple2_c93ae201;
let mut r_82: Tstd_Option_28373926;
if ((((t_76) >= (t_77)) as u8)) != 0 {
break 'l_L_78;
} else {
}
t_75 = x_72[__nm_ix(t_76)].clone();
{ let __nm_s = t_74.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_82 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_75)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_79: Tstd_Tuple2_c93ae201;
let mut t_80: u8;
let mut r_81: Tstd_Option_28373926;
v_79 = __f0.clone();
t_80 = __nm_slt(&*{t_75.f_0.as_str()}, &*{v_79.f_0});
if (t_80) != 0 {
r_81 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_75)) };
} else {
r_81 = t_74;
}
r_82 = r_81;
}
_ => {
__nm_trap();
}
}
}
t_74 = r_82;
t_76 = (t_76).wrapping_add(1u64);
}
{ let __nm_s = t_74;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_84: Tstrata_types_Result_3c2432f4;
let mut r_88: Tstrata_types_Result_c643d33e;
{ let __nm_s = x_64;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_50b0918d::C0 => {
r_84 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_k4e97199d();
}
__nm_Tstd_Option_50b0918d::C1(__f0) => {
let mut v_83: Tstrata_types_Result_3c2432f4;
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
__nm_Tstrata_types_Result_3c2432f4::C0(__f0) => {
let mut v_85: Tstd_Option_1e37c2cf;
let mut t_86: Tstrata_types_Resource;
v_85 = __f0;
t_86 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C4(v_85)) };
r_88 = Tstrata_types_Result_c643d33e { v: Arc::new(__nm_Tstrata_types_Result_c643d33e::C0(t_86)) };
}
__nm_Tstrata_types_Result_3c2432f4::C1(__f0) => {
let mut v_87: Arc<String>;
v_87 = __f0;
r_88 = Tstrata_types_Result_c643d33e { v: Arc::new(__nm_Tstrata_types_Result_c643d33e::C1(v_87)) };
}
_ => {
__nm_trap();
}
}
}
r_90 = r_88;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_89: Tstd_Tuple2_c93ae201;
v_89 = __f0;
r_90 = Tstrata_types_Result_c643d33e { v: Arc::new(__nm_Tstrata_types_Result_c643d33e::C1(v_89.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_91 = r_90;
}
_ => {
r_91 = k_strata_kernel_json_de_invalid_d1ff09a4_u(t_24.f_1, __nm_t0028962f4666dbd0());
}
}
}
r_94 = r_91;
} else {
let mut t_92: Arc<String>;
let mut t_93: Arc<String>;
t_92 = __nm_cat(__nm_t8145eac8b439b158(), &*{t_24.f_0});
t_93 = __nm_cat(t_92, &*{"`, expected one of `Object`, `AnyObject`, `Schema`, `Members`, `Ledger`"});
r_94 = Tstrata_types_Result_c643d33e { v: Arc::new(__nm_Tstrata_types_Result_c643d33e::C1(t_93)) };
}
r_95 = r_94;
}
r_96 = r_95;
}
r_97 = r_96;
}
r_98 = r_97;
}
r_99 = r_98;
} else {
r_99 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_k91ad9683();
}
r_100 = r_99;
return r_100;
}

pub fn k_strata_kernel_json_de_types_RetentionRul_ab04170a(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_fdc6c61e {
let mut r_83: Tstrata_types_Result_fdc6c61e;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_3: Arc<Vec<Tstrata_types_Json>>;
v_3 = __f0.clone();
r_83 = k_strata_kernel_json_de_types_RetentionRul_ab04170a_o0(v_3);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_32: Tstd_Map_3e2222ea;
v_32 = __f0.clone();
r_83 = k_strata_kernel_json_de_types_RetentionRul_ab04170a_o1(v_32);
}
_ => {
r_83 = k_strata_kernel_json_de_invalid_041a5f69_u(a0, __nm_tb499f6c82ead4f55());
}
}
}
return r_83;
}

fn k_strata_kernel_json_de_types_RetentionRul_ab04170a_k102606b2__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_RetentionRul_ab04170a_k102606b2() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_RetentionRul_ab04170a_k102606b2, k_strata_kernel_json_de_types_RetentionRul_ab04170a_k102606b2__nm_init)) }

fn k_strata_kernel_json_de_types_RetentionRul_ab04170a_k2d51d75f__nm_init() -> Tstrata_types_Result_248e2173 {
return Tstrata_types_Result_248e2173 { v: Arc::new(__nm_Tstrata_types_Result_248e2173::C1(__nm_t0a55504a9923757d())) };
}

pub fn k_strata_kernel_json_de_types_RetentionRul_ab04170a_k2d51d75f() -> Tstrata_types_Result_248e2173 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_RetentionRul_ab04170a_k2d51d75f, k_strata_kernel_json_de_types_RetentionRul_ab04170a_k2d51d75f__nm_init)) }

fn k_strata_kernel_json_de_types_RetentionRul_ab04170a_k4e077e02__nm_init() -> Tstrata_types_Result_248e2173 {
return Tstrata_types_Result_248e2173 { v: Arc::new(__nm_Tstrata_types_Result_248e2173::C1(__nm_t5a74633fe41362d6())) };
}

pub fn k_strata_kernel_json_de_types_RetentionRul_ab04170a_k4e077e02() -> Tstrata_types_Result_248e2173 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_RetentionRul_ab04170a_k4e077e02, k_strata_kernel_json_de_types_RetentionRul_ab04170a_k4e077e02__nm_init)) }

fn k_strata_kernel_json_de_types_RetentionRul_ab04170a_kbdb999bb__nm_init() -> Tstrata_types_Result_d1c4a92a {
return Tstrata_types_Result_d1c4a92a { v: Arc::new(__nm_Tstrata_types_Result_d1c4a92a::C1(__nm_t28393627fe645ae4())) };
}

pub fn k_strata_kernel_json_de_types_RetentionRul_ab04170a_kbdb999bb() -> Tstrata_types_Result_d1c4a92a { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_RetentionRul_ab04170a_kbdb999bb, k_strata_kernel_json_de_types_RetentionRul_ab04170a_kbdb999bb__nm_init)) }

fn k_strata_kernel_json_de_types_RetentionRul_ab04170a_kf6f78ea0__nm_init() -> Tstrata_types_Result_d1c4a92a {
return Tstrata_types_Result_d1c4a92a { v: Arc::new(__nm_Tstrata_types_Result_d1c4a92a::C1(__nm_tdde0a7e9ff43c4b0())) };
}

pub fn k_strata_kernel_json_de_types_RetentionRul_ab04170a_kf6f78ea0() -> Tstrata_types_Result_d1c4a92a { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_RetentionRul_ab04170a_kf6f78ea0, k_strata_kernel_json_de_types_RetentionRul_ab04170a_kf6f78ea0__nm_init)) }

pub fn k_strata_kernel_json_de_types_RetentionRul_ab04170a_o0(mut v_3: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_fdc6c61e {
let mut x_4: Big;
let mut t_5: Big;
let mut t_6: u8;
let mut r_10: Tstrata_types_Result_248e2173;
let mut x_11: Tstrata_types_Result_248e2173;
let mut r_31: Tstrata_types_Result_fdc6c61e;
let mut r_83: Tstrata_types_Result_fdc6c61e;
x_4 = __nm_bofu((((v_3.len() as u64)) as u128));
t_5 = Big::S(0i64);
t_6 = __nm_blt(t_5, x_4.clone());
if (t_6) != 0 {
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: Tstrata_types_Json;
t_7 = Big::S(0i64);
t_8 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_7.clone(), Big::S(0i64))) | (__nm_ble(t_8, t_7.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.RetentionRule", &*{"array: out of bounds"});
} else {
}
t_9 = v_3[__nm_ix(((__nm_btos(t_7)) as u64))].clone();
r_10 = k_strata_kernel_json_de_u32_8630af84(t_9);
} else {
r_10 = k_strata_kernel_json_de_types_RetentionRul_ab04170a_k4e077e02();
}
x_11 = r_10;
{ let __nm_s = x_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_248e2173::C0(__f0) => {
let mut v_12: u32;
let mut t_13: Big;
let mut t_14: u8;
let mut r_18: Tstrata_types_Result_d1c4a92a;
let mut x_19: Tstrata_types_Result_d1c4a92a;
let mut r_29: Tstrata_types_Result_fdc6c61e;
v_12 = __f0;
t_13 = Big::S(1i64);
t_14 = __nm_blt(t_13, x_4.clone());
if (t_14) != 0 {
let mut t_15: Big;
let mut t_16: Big;
let mut t_17: Tstrata_types_Json;
t_15 = Big::S(1i64);
t_16 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_15.clone(), Big::S(0i64))) | (__nm_ble(t_16, t_15.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.RetentionRule", &*{"array: out of bounds"});
} else {
}
t_17 = {v_3}[__nm_ix(((__nm_btos(t_15)) as u64))].clone();
r_18 = k_strata_kernel_json_de_types_RetentionSta_e2b37941(t_17);
} else {
r_18 = k_strata_kernel_json_de_types_RetentionRul_ab04170a_kbdb999bb();
}
x_19 = r_18;
{ let __nm_s = x_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d1c4a92a::C0(__f0) => {
let mut v_20: Tstrata_types_RetentionStart;
let mut t_21: Big;
let mut t_22: u8;
let mut r_27: Tstrata_types_Result_fdc6c61e;
v_20 = __f0;
t_21 = Big::S(2i64);
t_22 = __nm_blt(t_21, x_4.clone());
if (t_22) != 0 {
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
t_23 = __nm_bdec(x_4);
t_24 = __nm_cat(__nm_t48d9220caae0810f(), &*{t_23});
t_25 = __nm_cat(t_24, &*{", expected fewer elements in array"});
r_27 = Tstrata_types_Result_fdc6c61e { v: Arc::new(__nm_Tstrata_types_Result_fdc6c61e::C1(t_25)) };
} else {
let mut t_26: Tstrata_types_RetentionRule;
t_26 = Tstrata_types_RetentionRule { f_0: v_12, f_1: v_20 };
r_27 = Tstrata_types_Result_fdc6c61e { v: Arc::new(__nm_Tstrata_types_Result_fdc6c61e::C0(t_26)) };
}
r_29 = r_27;
}
__nm_Tstrata_types_Result_d1c4a92a::C1(__f0) => {
let mut v_28: Arc<String>;
v_28 = __f0;
r_29 = Tstrata_types_Result_fdc6c61e { v: Arc::new(__nm_Tstrata_types_Result_fdc6c61e::C1(v_28)) };
}
_ => {
__nm_trap();
}
}
}
r_31 = r_29;
}
__nm_Tstrata_types_Result_248e2173::C1(__f0) => {
let mut v_30: Arc<String>;
v_30 = __f0;
r_31 = Tstrata_types_Result_fdc6c61e { v: Arc::new(__nm_Tstrata_types_Result_fdc6c61e::C1(v_30)) };
}
_ => {
__nm_trap();
}
}
}
r_83 = r_31;
return r_83;
}

pub fn k_strata_kernel_json_de_types_RetentionRul_ab04170a_o1(mut v_32: Tstd_Map_3e2222ea) -> Tstrata_types_Result_fdc6c61e {
let mut t_33: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_34: Tstd_Option_3ee93bd4;
let mut r_37: Tstd_Option_9b2c1158;
let mut x_38: Tstd_Option_9b2c1158;
let mut t_39: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_40: Tstd_Option_3ee93bd4;
let mut r_43: Tstd_Option_af163e67;
let mut x_44: Tstd_Option_af163e67;
let mut x_45: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_51: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_52: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_58: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_59: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_60: Tstd_Option_28373926;
let mut t_61: Tstd_Option_28373926;
let mut t_63: u64;
let mut t_64: u64;
let mut r_82: Tstrata_types_Result_fdc6c61e;
let mut r_83: Tstrata_types_Result_fdc6c61e;
t_33 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_34 = k_std_map_get_a108ffd7_u(t_33, v_32.clone(), __nm_teb79b8839102eddf());
{ let __nm_s = t_34;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_37 = __nm_c4ddfc779afd4e3d6();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_35: Tstrata_types_Json;
let mut t_36: Tstrata_types_Result_248e2173;
v_35 = __f0;
t_36 = k_strata_kernel_json_de_u32_8630af84(v_35);
r_37 = Tstd_Option_9b2c1158 { v: Arc::new(__nm_Tstd_Option_9b2c1158::C1(t_36)) };
}
_ => {
__nm_trap();
}
}
}
x_38 = r_37;
t_39 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_40 = k_std_map_get_a108ffd7_u(t_39, v_32, __nm_taa69f3192b956b46());
{ let __nm_s = t_40;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_43 = __nm_c0134dccd9d7a77a5();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_41: Tstrata_types_Json;
let mut t_42: Tstrata_types_Result_d1c4a92a;
v_41 = __f0;
t_42 = k_strata_kernel_json_de_types_RetentionSta_e2b37941(v_41);
r_43 = Tstd_Option_af163e67 { v: Arc::new(__nm_Tstd_Option_af163e67::C1(t_42)) };
}
_ => {
__nm_trap();
}
}
}
x_44 = r_43;
x_45 = k_strata_kernel_json_de_types_RetentionRul_ab04170a_k102606b2();
{ let __nm_s = x_38.clone();
match &*__nm_s.v {
__nm_Tstd_Option_9b2c1158::C0 => {
r_51 = x_45;
}
__nm_Tstd_Option_9b2c1158::C1(__f0) => {
let mut v_46: Tstrata_types_Result_248e2173;
let mut r_50: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_46 = __f0.clone();
{ let __nm_s = v_46;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_248e2173::C0(__f0) => {
r_50 = x_45;
}
__nm_Tstrata_types_Result_248e2173::C1(__f0) => {
let mut v_48: Arc<String>;
let mut t_49: Tstd_Tuple2_c93ae201;
v_48 = __f0;
t_49 = Tstd_Tuple2_c93ae201 { f_0: __nm_teb79b8839102eddf(), f_1: v_48 };
r_50 = { let mut __t = x_45; let __v = t_49; __nm_push("strata.kernel.json.de.types.RetentionRule", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_51 = r_50;
}
_ => {
__nm_trap();
}
}
}
x_52 = r_51;
{ let __nm_s = x_44.clone();
match &*__nm_s.v {
__nm_Tstd_Option_af163e67::C0 => {
r_58 = x_52;
}
__nm_Tstd_Option_af163e67::C1(__f0) => {
let mut v_53: Tstrata_types_Result_d1c4a92a;
let mut r_57: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_53 = __f0.clone();
{ let __nm_s = v_53;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d1c4a92a::C0(__f0) => {
r_57 = x_52;
}
__nm_Tstrata_types_Result_d1c4a92a::C1(__f0) => {
let mut v_55: Arc<String>;
let mut t_56: Tstd_Tuple2_c93ae201;
v_55 = __f0;
t_56 = Tstd_Tuple2_c93ae201 { f_0: __nm_taa69f3192b956b46(), f_1: v_55 };
r_57 = { let mut __t = x_52; let __v = t_56; __nm_push("strata.kernel.json.de.types.RetentionRule", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_58 = r_57;
}
_ => {
__nm_trap();
}
}
}
x_59 = r_58;
t_60 = __nm_c144fb41293019ffb();
t_61 = t_60;
t_63 = 0u64;
t_64 = (x_59.len() as u64);
'l_L_65: loop {
__nm_tick("strata.kernel.json.de.types.RetentionRule");
let mut t_62: Tstd_Tuple2_c93ae201;
let mut r_69: Tstd_Option_28373926;
if ((((t_63) >= (t_64)) as u8)) != 0 {
break 'l_L_65;
} else {
}
t_62 = x_59[__nm_ix(t_63)].clone();
{ let __nm_s = t_61.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_69 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_62)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_66: Tstd_Tuple2_c93ae201;
let mut t_67: u8;
let mut r_68: Tstd_Option_28373926;
v_66 = __f0.clone();
t_67 = __nm_slt(&*{t_62.f_0.as_str()}, &*{v_66.f_0});
if (t_67) != 0 {
r_68 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_62)) };
} else {
r_68 = t_61;
}
r_69 = r_68;
}
_ => {
__nm_trap();
}
}
}
t_61 = r_69;
t_63 = (t_63).wrapping_add(1u64);
}
{ let __nm_s = t_61;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_71: Tstrata_types_Result_248e2173;
let mut r_80: Tstrata_types_Result_fdc6c61e;
{ let __nm_s = x_38;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9b2c1158::C0 => {
r_71 = k_strata_kernel_json_de_types_RetentionRul_ab04170a_k2d51d75f();
}
__nm_Tstd_Option_9b2c1158::C1(__f0) => {
let mut v_70: Tstrata_types_Result_248e2173;
v_70 = __f0;
r_71 = v_70;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_248e2173::C0(__f0) => {
let mut v_72: u32;
let mut r_74: Tstrata_types_Result_d1c4a92a;
let mut r_78: Tstrata_types_Result_fdc6c61e;
v_72 = __f0;
{ let __nm_s = x_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_af163e67::C0 => {
r_74 = k_strata_kernel_json_de_types_RetentionRul_ab04170a_kf6f78ea0();
}
__nm_Tstd_Option_af163e67::C1(__f0) => {
let mut v_73: Tstrata_types_Result_d1c4a92a;
v_73 = __f0;
r_74 = v_73;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_74;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d1c4a92a::C0(__f0) => {
let mut v_75: Tstrata_types_RetentionStart;
let mut t_76: Tstrata_types_RetentionRule;
v_75 = __f0;
t_76 = Tstrata_types_RetentionRule { f_0: v_72, f_1: v_75 };
r_78 = Tstrata_types_Result_fdc6c61e { v: Arc::new(__nm_Tstrata_types_Result_fdc6c61e::C0(t_76)) };
}
__nm_Tstrata_types_Result_d1c4a92a::C1(__f0) => {
let mut v_77: Arc<String>;
v_77 = __f0;
r_78 = Tstrata_types_Result_fdc6c61e { v: Arc::new(__nm_Tstrata_types_Result_fdc6c61e::C1(v_77)) };
}
_ => {
__nm_trap();
}
}
}
r_80 = r_78;
}
__nm_Tstrata_types_Result_248e2173::C1(__f0) => {
let mut v_79: Arc<String>;
v_79 = __f0;
r_80 = Tstrata_types_Result_fdc6c61e { v: Arc::new(__nm_Tstrata_types_Result_fdc6c61e::C1(v_79)) };
}
_ => {
__nm_trap();
}
}
}
r_82 = r_80;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_81: Tstd_Tuple2_c93ae201;
v_81 = __f0;
r_82 = Tstrata_types_Result_fdc6c61e { v: Arc::new(__nm_Tstrata_types_Result_fdc6c61e::C1(v_81.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_83 = r_82;
return r_83;
}

pub fn k_strata_kernel_json_de_types_RetentionSta_e2b37941(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_d1c4a92a {
let mut r_80: Tstrata_types_Result_d1c4a92a;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_2: Arc<String>;
let mut x_3: Arc<String>;
let mut t_4: u8;
let mut r_11: Tstrata_types_Result_d1c4a92a;
v_2 = __f0.clone();
x_3 = v_2;
t_4 = __nm_seq(&*{x_3.as_str()}, &*{"Created"});
if (t_4) != 0 {
r_11 = k_strata_kernel_json_de_types_RetentionSta_e2b37941_k847341e3();
} else {
let mut t_5: u8;
let mut r_10: Tstrata_types_Result_d1c4a92a;
t_5 = __nm_seq(&*{x_3.as_str()}, &*{"LastChanged"});
if (t_5) != 0 {
r_10 = k_strata_kernel_json_de_types_RetentionSta_e2b37941_kdfb746f7();
} else {
let mut t_6: u8;
let mut r_9: Tstrata_types_Result_d1c4a92a;
t_6 = __nm_seq(&*{x_3.as_str()}, &*{"Field"});
if (t_6) != 0 {
r_9 = k_strata_kernel_json_de_types_RetentionSta_e2b37941_kd6494680();
} else {
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
t_7 = __nm_cat(__nm_t8145eac8b439b158(), &*{x_3});
t_8 = __nm_cat(t_7, &*{"`, expected one of `Created`, `LastChanged`, `Field`"});
r_9 = Tstrata_types_Result_d1c4a92a { v: Arc::new(__nm_Tstrata_types_Result_d1c4a92a::C1(t_8)) };
}
r_10 = r_9;
}
r_11 = r_10;
}
r_80 = r_11;
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_13: Tstd_Map_3e2222ea;
let mut t_14: Big;
let mut t_15: Big;
let mut t_16: u8;
let mut r_79: Tstrata_types_Result_d1c4a92a;
v_13 = __f0.clone();
t_14 = k_std_map_size_a9803e75(v_13.clone());
t_15 = Big::S(1i64);
t_16 = __nm_beq(t_14, t_15);
if (t_16) != 0 {
let mut t_17: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_18: Big;
let mut t_19: Big;
let mut t_20: Tstd_Tuple2_10f8778a;
let mut t_21: u8;
let mut r_78: Tstrata_types_Result_d1c4a92a;
t_17 = k_std_map_entries_cdcfb600(v_13);
t_18 = Big::S(0i64);
t_19 = __nm_bofu((((t_17.len() as u64)) as u128));
if (((__nm_blt(t_18.clone(), Big::S(0i64))) | (__nm_ble(t_19, t_18.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.RetentionStart", &*{"array: out of bounds"});
} else {
}
t_20 = {t_17}[__nm_ix(((__nm_btos(t_18)) as u64))].clone();
t_21 = __nm_seq(&*{t_20.f_0.as_str()}, &*{"Created"});
if (t_21) != 0 {
let mut r_27: Tstrata_types_Result_d1c4a92a;
{ let __nm_s = t_20.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_27 = k_strata_kernel_json_de_types_RetentionSta_e2b37941_k847341e3();
}
_ => {
r_27 = k_strata_kernel_json_de_invalid_a1e55c1f_u(t_20.f_1, __nm_tdf174922d38a9e92());
}
}
}
r_78 = r_27;
} else {
let mut t_28: u8;
let mut r_77: Tstrata_types_Result_d1c4a92a;
t_28 = __nm_seq(&*{t_20.f_0.as_str()}, &*{"LastChanged"});
if (t_28) != 0 {
let mut r_34: Tstrata_types_Result_d1c4a92a;
{ let __nm_s = t_20.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_34 = k_strata_kernel_json_de_types_RetentionSta_e2b37941_kdfb746f7();
}
_ => {
r_34 = k_strata_kernel_json_de_invalid_a1e55c1f_u(t_20.f_1, __nm_tdf174922d38a9e92());
}
}
}
r_77 = r_34;
} else {
let mut t_35: u8;
let mut r_76: Tstrata_types_Result_d1c4a92a;
t_35 = __nm_seq(&*{t_20.f_0.as_str()}, &*{"Field"});
if (t_35) != 0 {
let mut r_73: Tstrata_types_Result_d1c4a92a;
{ let __nm_s = t_20.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_40: Tstd_Map_3e2222ea;
let mut t_41: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_42: Tstd_Option_3ee93bd4;
let mut r_45: Tstd_Option_ea54bddb;
let mut x_46: Tstd_Option_ea54bddb;
let mut x_47: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_53: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_54: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_55: Tstd_Option_28373926;
let mut t_56: Tstd_Option_28373926;
let mut t_58: u64;
let mut t_59: u64;
let mut r_72: Tstrata_types_Result_d1c4a92a;
v_40 = __f0.clone();
t_41 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_42 = k_std_map_get_a108ffd7_u(t_41, v_40, __nm_t9314295f797c7411());
{ let __nm_s = t_42;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_45 = __nm_c8ea61105535806c6();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_43: Tstrata_types_Json;
let mut t_44: Tstrata_types_Result_fda84735;
v_43 = __f0;
t_44 = k_strata_kernel_json_de_types_FieldId_b1ab4992(v_43);
r_45 = Tstd_Option_ea54bddb { v: Arc::new(__nm_Tstd_Option_ea54bddb::C1(t_44)) };
}
_ => {
__nm_trap();
}
}
}
x_46 = r_45;
x_47 = k_strata_kernel_json_de_types_RetentionSta_e2b37941_kb9d45279();
{ let __nm_s = x_46.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ea54bddb::C0 => {
r_53 = x_47;
}
__nm_Tstd_Option_ea54bddb::C1(__f0) => {
let mut v_48: Tstrata_types_Result_fda84735;
let mut r_52: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_48 = __f0.clone();
{ let __nm_s = v_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
r_52 = x_47;
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
let mut v_50: Arc<String>;
let mut t_51: Tstd_Tuple2_c93ae201;
v_50 = __f0;
t_51 = Tstd_Tuple2_c93ae201 { f_0: __nm_t9314295f797c7411(), f_1: v_50 };
r_52 = { let mut __t = x_47; let __v = t_51; __nm_push("strata.kernel.json.de.types.RetentionStart", &mut __t, __v); __t };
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
t_55 = __nm_c144fb41293019ffb();
t_56 = t_55;
t_58 = 0u64;
t_59 = (x_54.len() as u64);
'l_L_60: loop {
__nm_tick("strata.kernel.json.de.types.RetentionStart");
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
t_62 = __nm_slt(&*{t_57.f_0.as_str()}, &*{v_61.f_0});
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
let mut r_66: Tstrata_types_Result_fda84735;
let mut r_70: Tstrata_types_Result_d1c4a92a;
{ let __nm_s = x_46;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ea54bddb::C0 => {
r_66 = k_strata_kernel_json_de_types_RetentionSta_e2b37941_k2544c8cb();
}
__nm_Tstd_Option_ea54bddb::C1(__f0) => {
let mut v_65: Tstrata_types_Result_fda84735;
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
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
let mut v_67: Tstrata_types_FieldId;
let mut t_68: Tstrata_types_RetentionStart;
v_67 = __f0;
t_68 = Tstrata_types_RetentionStart { v: Arc::new(__nm_Tstrata_types_RetentionStart::C2(v_67)) };
r_70 = Tstrata_types_Result_d1c4a92a { v: Arc::new(__nm_Tstrata_types_Result_d1c4a92a::C0(t_68)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
let mut v_69: Arc<String>;
v_69 = __f0;
r_70 = Tstrata_types_Result_d1c4a92a { v: Arc::new(__nm_Tstrata_types_Result_d1c4a92a::C1(v_69)) };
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
r_72 = Tstrata_types_Result_d1c4a92a { v: Arc::new(__nm_Tstrata_types_Result_d1c4a92a::C1(v_71.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_73 = r_72;
}
_ => {
r_73 = k_strata_kernel_json_de_invalid_a1e55c1f_u(t_20.f_1, __nm_t0028962f4666dbd0());
}
}
}
r_76 = r_73;
} else {
let mut t_74: Arc<String>;
let mut t_75: Arc<String>;
t_74 = __nm_cat(__nm_t8145eac8b439b158(), &*{t_20.f_0});
t_75 = __nm_cat(t_74, &*{"`, expected one of `Created`, `LastChanged`, `Field`"});
r_76 = Tstrata_types_Result_d1c4a92a { v: Arc::new(__nm_Tstrata_types_Result_d1c4a92a::C1(t_75)) };
}
r_77 = r_76;
}
r_78 = r_77;
}
r_79 = r_78;
} else {
r_79 = k_strata_kernel_json_de_types_RetentionSta_e2b37941_ke4d1575f();
}
r_80 = r_79;
}
_ => {
r_80 = k_strata_kernel_json_de_invalid_a1e55c1f_u(a0, __nm_t433218495f2dcbde());
}
}
}
return r_80;
}

fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_k2544c8cb__nm_init() -> Tstrata_types_Result_fda84735 {
return Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(__nm_te14da5a8a3fdd277())) };
}

pub fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_k2544c8cb() -> Tstrata_types_Result_fda84735 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_RetentionSta_e2b37941_k2544c8cb, k_strata_kernel_json_de_types_RetentionSta_e2b37941_k2544c8cb__nm_init)) }

fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_k847341e3__nm_init() -> Tstrata_types_Result_d1c4a92a {
let mut t_0: Tstrata_types_RetentionStart;
t_0 = __nm_c65a43f116819c0b1();
return Tstrata_types_Result_d1c4a92a { v: Arc::new(__nm_Tstrata_types_Result_d1c4a92a::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_k847341e3() -> Tstrata_types_Result_d1c4a92a { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_RetentionSta_e2b37941_k847341e3, k_strata_kernel_json_de_types_RetentionSta_e2b37941_k847341e3__nm_init)) }

fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_kb9d45279__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_kb9d45279() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_RetentionSta_e2b37941_kb9d45279, k_strata_kernel_json_de_types_RetentionSta_e2b37941_kb9d45279__nm_init)) }

fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_kd6494680__nm_init() -> Tstrata_types_Result_d1c4a92a {
return Tstrata_types_Result_d1c4a92a { v: Arc::new(__nm_Tstrata_types_Result_d1c4a92a::C1(__nm_t92f13af8cbebf301())) };
}

pub fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_kd6494680() -> Tstrata_types_Result_d1c4a92a { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_RetentionSta_e2b37941_kd6494680, k_strata_kernel_json_de_types_RetentionSta_e2b37941_kd6494680__nm_init)) }

fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_kdfb746f7__nm_init() -> Tstrata_types_Result_d1c4a92a {
let mut t_0: Tstrata_types_RetentionStart;
t_0 = __nm_ca5f169613ecd2a58();
return Tstrata_types_Result_d1c4a92a { v: Arc::new(__nm_Tstrata_types_Result_d1c4a92a::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_kdfb746f7() -> Tstrata_types_Result_d1c4a92a { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_RetentionSta_e2b37941_kdfb746f7, k_strata_kernel_json_de_types_RetentionSta_e2b37941_kdfb746f7__nm_init)) }

fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_ke4d1575f__nm_init() -> Tstrata_types_Result_d1c4a92a {
return Tstrata_types_Result_d1c4a92a { v: Arc::new(__nm_Tstrata_types_Result_d1c4a92a::C1(__nm_tb0520e1a5a85dd8e())) };
}

pub fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_ke4d1575f() -> Tstrata_types_Result_d1c4a92a { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_RetentionSta_e2b37941_ke4d1575f, k_strata_kernel_json_de_types_RetentionSta_e2b37941_ke4d1575f__nm_init)) }

pub fn k_strata_kernel_json_de_types_RoleDef_278fae36(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_02d8adfa {
let mut r_83: Tstrata_types_Result_02d8adfa;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_3: Arc<Vec<Tstrata_types_Json>>;
v_3 = __f0.clone();
r_83 = k_strata_kernel_json_de_types_RoleDef_278fae36_o0(v_3);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_32: Tstd_Map_3e2222ea;
v_32 = __f0.clone();
r_83 = k_strata_kernel_json_de_types_RoleDef_278fae36_o1(v_32);
}
_ => {
r_83 = k_strata_kernel_json_de_invalid_6f705d4c_u(a0, __nm_t0251cc8ec665f151());
}
}
}
return r_83;
}

fn k_strata_kernel_json_de_types_RoleDef_278fae36_k0084bd80__nm_init() -> Tstrata_types_Result_165047e6 {
return Tstrata_types_Result_165047e6 { v: Arc::new(__nm_Tstrata_types_Result_165047e6::C1(__nm_tc7767cca0977c447())) };
}

pub fn k_strata_kernel_json_de_types_RoleDef_278fae36_k0084bd80() -> Tstrata_types_Result_165047e6 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_RoleDef_278fae36_k0084bd80, k_strata_kernel_json_de_types_RoleDef_278fae36_k0084bd80__nm_init)) }

fn k_strata_kernel_json_de_types_RoleDef_278fae36_k2c40854e__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(__nm_t60cbb83b9dcc4e6b())) };
}

pub fn k_strata_kernel_json_de_types_RoleDef_278fae36_k2c40854e() -> Tstrata_types_Result_bf59562b { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_RoleDef_278fae36_k2c40854e, k_strata_kernel_json_de_types_RoleDef_278fae36_k2c40854e__nm_init)) }

fn k_strata_kernel_json_de_types_RoleDef_278fae36_k5f025a0d__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_RoleDef_278fae36_k5f025a0d() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_RoleDef_278fae36_k5f025a0d, k_strata_kernel_json_de_types_RoleDef_278fae36_k5f025a0d__nm_init)) }

fn k_strata_kernel_json_de_types_RoleDef_278fae36_kbfa7999c__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(__nm_td8b5d4beaed4cdb4())) };
}

pub fn k_strata_kernel_json_de_types_RoleDef_278fae36_kbfa7999c() -> Tstrata_types_Result_bf59562b { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_RoleDef_278fae36_kbfa7999c, k_strata_kernel_json_de_types_RoleDef_278fae36_kbfa7999c__nm_init)) }

fn k_strata_kernel_json_de_types_RoleDef_278fae36_kce550d3d__nm_init() -> Tstrata_types_Result_165047e6 {
return Tstrata_types_Result_165047e6 { v: Arc::new(__nm_Tstrata_types_Result_165047e6::C1(__nm_tc292e53da8632111())) };
}

pub fn k_strata_kernel_json_de_types_RoleDef_278fae36_kce550d3d() -> Tstrata_types_Result_165047e6 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_RoleDef_278fae36_kce550d3d, k_strata_kernel_json_de_types_RoleDef_278fae36_kce550d3d__nm_init)) }

pub fn k_strata_kernel_json_de_types_RoleDef_278fae36_o0(mut v_3: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_02d8adfa {
let mut x_4: Big;
let mut t_5: Big;
let mut t_6: u8;
let mut r_10: Tstrata_types_Result_165047e6;
let mut x_11: Tstrata_types_Result_165047e6;
let mut r_31: Tstrata_types_Result_02d8adfa;
let mut r_83: Tstrata_types_Result_02d8adfa;
x_4 = __nm_bofu((((v_3.len() as u64)) as u128));
t_5 = Big::S(0i64);
t_6 = __nm_blt(t_5, x_4.clone());
if (t_6) != 0 {
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: Tstrata_types_Json;
t_7 = Big::S(0i64);
t_8 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_7.clone(), Big::S(0i64))) | (__nm_ble(t_8, t_7.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.RoleDef", &*{"array: out of bounds"});
} else {
}
t_9 = v_3[__nm_ix(((__nm_btos(t_7)) as u64))].clone();
r_10 = k_strata_kernel_json_de_types_RoleId_69fd356f(t_9);
} else {
r_10 = k_strata_kernel_json_de_types_RoleDef_278fae36_kce550d3d();
}
x_11 = r_10;
{ let __nm_s = x_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_165047e6::C0(__f0) => {
let mut v_12: Tstrata_types_RoleId;
let mut t_13: Big;
let mut t_14: u8;
let mut r_18: Tstrata_types_Result_bf59562b;
let mut x_19: Tstrata_types_Result_bf59562b;
let mut r_29: Tstrata_types_Result_02d8adfa;
v_12 = __f0;
t_13 = Big::S(1i64);
t_14 = __nm_blt(t_13, x_4.clone());
if (t_14) != 0 {
let mut t_15: Big;
let mut t_16: Big;
let mut t_17: Tstrata_types_Json;
t_15 = Big::S(1i64);
t_16 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_15.clone(), Big::S(0i64))) | (__nm_ble(t_16, t_15.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.RoleDef", &*{"array: out of bounds"});
} else {
}
t_17 = {v_3}[__nm_ix(((__nm_btos(t_15)) as u64))].clone();
r_18 = k_strata_kernel_json_de_str_172dcb3a(t_17);
} else {
r_18 = k_strata_kernel_json_de_types_RoleDef_278fae36_k2c40854e();
}
x_19 = r_18;
{ let __nm_s = x_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_20: Arc<String>;
let mut t_21: Big;
let mut t_22: u8;
let mut r_27: Tstrata_types_Result_02d8adfa;
v_20 = __f0;
t_21 = Big::S(2i64);
t_22 = __nm_blt(t_21, x_4.clone());
if (t_22) != 0 {
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
t_23 = __nm_bdec(x_4);
t_24 = __nm_cat(__nm_t48d9220caae0810f(), &*{t_23});
t_25 = __nm_cat(t_24, &*{", expected fewer elements in array"});
r_27 = Tstrata_types_Result_02d8adfa { v: Arc::new(__nm_Tstrata_types_Result_02d8adfa::C1(t_25)) };
} else {
let mut t_26: Tstrata_types_RoleDef;
t_26 = Tstrata_types_RoleDef { f_0: v_12, f_1: v_20 };
r_27 = Tstrata_types_Result_02d8adfa { v: Arc::new(__nm_Tstrata_types_Result_02d8adfa::C0(t_26)) };
}
r_29 = r_27;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_28: Arc<String>;
v_28 = __f0;
r_29 = Tstrata_types_Result_02d8adfa { v: Arc::new(__nm_Tstrata_types_Result_02d8adfa::C1(v_28)) };
}
_ => {
__nm_trap();
}
}
}
r_31 = r_29;
}
__nm_Tstrata_types_Result_165047e6::C1(__f0) => {
let mut v_30: Arc<String>;
v_30 = __f0;
r_31 = Tstrata_types_Result_02d8adfa { v: Arc::new(__nm_Tstrata_types_Result_02d8adfa::C1(v_30)) };
}
_ => {
__nm_trap();
}
}
}
r_83 = r_31;
return r_83;
}

pub fn k_strata_kernel_json_de_types_RoleDef_278fae36_o1(mut v_32: Tstd_Map_3e2222ea) -> Tstrata_types_Result_02d8adfa {
let mut t_33: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_34: Tstd_Option_3ee93bd4;
let mut r_37: Tstd_Option_89987043;
let mut x_38: Tstd_Option_89987043;
let mut t_39: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_40: Tstd_Option_3ee93bd4;
let mut r_43: Tstd_Option_f2e77094;
let mut x_44: Tstd_Option_f2e77094;
let mut x_45: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_51: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_52: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_58: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_59: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_60: Tstd_Option_28373926;
let mut t_61: Tstd_Option_28373926;
let mut t_63: u64;
let mut t_64: u64;
let mut r_82: Tstrata_types_Result_02d8adfa;
let mut r_83: Tstrata_types_Result_02d8adfa;
t_33 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_34 = k_std_map_get_a108ffd7_u(t_33, v_32.clone(), __nm_tfde4253a55b7c4de());
{ let __nm_s = t_34;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_37 = __nm_c772b669c3a5c9201();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_35: Tstrata_types_Json;
let mut t_36: Tstrata_types_Result_165047e6;
v_35 = __f0;
t_36 = k_strata_kernel_json_de_types_RoleId_69fd356f(v_35);
r_37 = Tstd_Option_89987043 { v: Arc::new(__nm_Tstd_Option_89987043::C1(t_36)) };
}
_ => {
__nm_trap();
}
}
}
x_38 = r_37;
t_39 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_40 = k_std_map_get_a108ffd7_u(t_39, v_32, __nm_t3f7e4ecaad55dada());
{ let __nm_s = t_40;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_43 = __nm_c148df0f59dc6190c();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_41: Tstrata_types_Json;
let mut t_42: Tstrata_types_Result_bf59562b;
v_41 = __f0;
t_42 = k_strata_kernel_json_de_str_172dcb3a(v_41);
r_43 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_42)) };
}
_ => {
__nm_trap();
}
}
}
x_44 = r_43;
x_45 = k_strata_kernel_json_de_types_RoleDef_278fae36_k5f025a0d();
{ let __nm_s = x_38.clone();
match &*__nm_s.v {
__nm_Tstd_Option_89987043::C0 => {
r_51 = x_45;
}
__nm_Tstd_Option_89987043::C1(__f0) => {
let mut v_46: Tstrata_types_Result_165047e6;
let mut r_50: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_46 = __f0.clone();
{ let __nm_s = v_46;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_165047e6::C0(__f0) => {
r_50 = x_45;
}
__nm_Tstrata_types_Result_165047e6::C1(__f0) => {
let mut v_48: Arc<String>;
let mut t_49: Tstd_Tuple2_c93ae201;
v_48 = __f0;
t_49 = Tstd_Tuple2_c93ae201 { f_0: __nm_tfde4253a55b7c4de(), f_1: v_48 };
r_50 = { let mut __t = x_45; let __v = t_49; __nm_push("strata.kernel.json.de.types.RoleDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_51 = r_50;
}
_ => {
__nm_trap();
}
}
}
x_52 = r_51;
{ let __nm_s = x_44.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_58 = x_52;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_53: Tstrata_types_Result_bf59562b;
let mut r_57: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_53 = __f0.clone();
{ let __nm_s = v_53;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_57 = x_52;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_55: Arc<String>;
let mut t_56: Tstd_Tuple2_c93ae201;
v_55 = __f0;
t_56 = Tstd_Tuple2_c93ae201 { f_0: __nm_t3f7e4ecaad55dada(), f_1: v_55 };
r_57 = { let mut __t = x_52; let __v = t_56; __nm_push("strata.kernel.json.de.types.RoleDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_58 = r_57;
}
_ => {
__nm_trap();
}
}
}
x_59 = r_58;
t_60 = __nm_c144fb41293019ffb();
t_61 = t_60;
t_63 = 0u64;
t_64 = (x_59.len() as u64);
'l_L_65: loop {
__nm_tick("strata.kernel.json.de.types.RoleDef");
let mut t_62: Tstd_Tuple2_c93ae201;
let mut r_69: Tstd_Option_28373926;
if ((((t_63) >= (t_64)) as u8)) != 0 {
break 'l_L_65;
} else {
}
t_62 = x_59[__nm_ix(t_63)].clone();
{ let __nm_s = t_61.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_69 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_62)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_66: Tstd_Tuple2_c93ae201;
let mut t_67: u8;
let mut r_68: Tstd_Option_28373926;
v_66 = __f0.clone();
t_67 = __nm_slt(&*{t_62.f_0.as_str()}, &*{v_66.f_0});
if (t_67) != 0 {
r_68 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_62)) };
} else {
r_68 = t_61;
}
r_69 = r_68;
}
_ => {
__nm_trap();
}
}
}
t_61 = r_69;
t_63 = (t_63).wrapping_add(1u64);
}
{ let __nm_s = t_61;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_71: Tstrata_types_Result_165047e6;
let mut r_80: Tstrata_types_Result_02d8adfa;
{ let __nm_s = x_38;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_89987043::C0 => {
r_71 = k_strata_kernel_json_de_types_RoleDef_278fae36_k0084bd80();
}
__nm_Tstd_Option_89987043::C1(__f0) => {
let mut v_70: Tstrata_types_Result_165047e6;
v_70 = __f0;
r_71 = v_70;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_165047e6::C0(__f0) => {
let mut v_72: Tstrata_types_RoleId;
let mut r_74: Tstrata_types_Result_bf59562b;
let mut r_78: Tstrata_types_Result_02d8adfa;
v_72 = __f0;
{ let __nm_s = x_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_74 = k_strata_kernel_json_de_types_RoleDef_278fae36_kbfa7999c();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_73: Tstrata_types_Result_bf59562b;
v_73 = __f0;
r_74 = v_73;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_74;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_75: Arc<String>;
let mut t_76: Tstrata_types_RoleDef;
v_75 = __f0;
t_76 = Tstrata_types_RoleDef { f_0: v_72, f_1: v_75 };
r_78 = Tstrata_types_Result_02d8adfa { v: Arc::new(__nm_Tstrata_types_Result_02d8adfa::C0(t_76)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_77: Arc<String>;
v_77 = __f0;
r_78 = Tstrata_types_Result_02d8adfa { v: Arc::new(__nm_Tstrata_types_Result_02d8adfa::C1(v_77)) };
}
_ => {
__nm_trap();
}
}
}
r_80 = r_78;
}
__nm_Tstrata_types_Result_165047e6::C1(__f0) => {
let mut v_79: Arc<String>;
v_79 = __f0;
r_80 = Tstrata_types_Result_02d8adfa { v: Arc::new(__nm_Tstrata_types_Result_02d8adfa::C1(v_79)) };
}
_ => {
__nm_trap();
}
}
}
r_82 = r_80;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_81: Tstd_Tuple2_c93ae201;
v_81 = __f0;
r_82 = Tstrata_types_Result_02d8adfa { v: Arc::new(__nm_Tstrata_types_Result_02d8adfa::C1(v_81.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_83 = r_82;
return r_83;
}

pub fn k_strata_kernel_json_de_types_RowJoin_534dff22(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_052c06a3 {
let mut r_151: Tstrata_types_Result_052c06a3;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_3: Arc<Vec<Tstrata_types_Json>>;
v_3 = __f0.clone();
r_151 = k_strata_kernel_json_de_types_RowJoin_534dff22_o0(v_3);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_58: Tstd_Map_3e2222ea;
v_58 = __f0.clone();
r_151 = k_strata_kernel_json_de_types_RowJoin_534dff22_o1(v_58);
}
_ => {
r_151 = k_strata_kernel_json_de_invalid_d12226d2_u(a0, __nm_ta36a90983d01a4bb());
}
}
}
return r_151;
}

fn k_strata_kernel_json_de_types_RowJoin_534dff22_k412fb9a3__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(__nm_t48f3c520149cff6d())) };
}

pub fn k_strata_kernel_json_de_types_RowJoin_534dff22_k412fb9a3() -> Tstrata_types_Result_bf59562b { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_RowJoin_534dff22_k412fb9a3, k_strata_kernel_json_de_types_RowJoin_534dff22_k412fb9a3__nm_init)) }

fn k_strata_kernel_json_de_types_RowJoin_534dff22_k42de77b8__nm_init() -> Tstrata_types_Result_b92b7ad2 {
return Tstrata_types_Result_b92b7ad2 { v: Arc::new(__nm_Tstrata_types_Result_b92b7ad2::C1(__nm_t5284ada29375b009())) };
}

pub fn k_strata_kernel_json_de_types_RowJoin_534dff22_k42de77b8() -> Tstrata_types_Result_b92b7ad2 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_RowJoin_534dff22_k42de77b8, k_strata_kernel_json_de_types_RowJoin_534dff22_k42de77b8__nm_init)) }

fn k_strata_kernel_json_de_types_RowJoin_534dff22_k4bea859c__nm_init() -> Tstrata_types_Result_1a60211b {
return Tstrata_types_Result_1a60211b { v: Arc::new(__nm_Tstrata_types_Result_1a60211b::C1(__nm_tb258f5594d4ba130())) };
}

pub fn k_strata_kernel_json_de_types_RowJoin_534dff22_k4bea859c() -> Tstrata_types_Result_1a60211b { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_RowJoin_534dff22_k4bea859c, k_strata_kernel_json_de_types_RowJoin_534dff22_k4bea859c__nm_init)) }

fn k_strata_kernel_json_de_types_RowJoin_534dff22_k514eb28d__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_RowJoin_534dff22_k514eb28d() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_RowJoin_534dff22_k514eb28d, k_strata_kernel_json_de_types_RowJoin_534dff22_k514eb28d__nm_init)) }

fn k_strata_kernel_json_de_types_RowJoin_534dff22_k69ccf2f7__nm_init() -> Tstrata_types_Result_1a60211b {
return Tstrata_types_Result_1a60211b { v: Arc::new(__nm_Tstrata_types_Result_1a60211b::C1(__nm_t16c8311090c79a7a())) };
}

pub fn k_strata_kernel_json_de_types_RowJoin_534dff22_k69ccf2f7() -> Tstrata_types_Result_1a60211b { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_RowJoin_534dff22_k69ccf2f7, k_strata_kernel_json_de_types_RowJoin_534dff22_k69ccf2f7__nm_init)) }

fn k_strata_kernel_json_de_types_RowJoin_534dff22_k8935c275__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(__nm_t53cd53bceb4feb53())) };
}

pub fn k_strata_kernel_json_de_types_RowJoin_534dff22_k8935c275() -> Tstrata_types_Result_bf59562b { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_RowJoin_534dff22_k8935c275, k_strata_kernel_json_de_types_RowJoin_534dff22_k8935c275__nm_init)) }

fn k_strata_kernel_json_de_types_RowJoin_534dff22_ka18f9c98__nm_init() -> Tstrata_types_Result_8d53c40a {
let mut t_0: Tstd_Option_4754939d;
t_0 = __nm_c24f2272c6445ca66();
return Tstrata_types_Result_8d53c40a { v: Arc::new(__nm_Tstrata_types_Result_8d53c40a::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_RowJoin_534dff22_ka18f9c98() -> Tstrata_types_Result_8d53c40a { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_RowJoin_534dff22_ka18f9c98, k_strata_kernel_json_de_types_RowJoin_534dff22_ka18f9c98__nm_init)) }

fn k_strata_kernel_json_de_types_RowJoin_534dff22_kd4fdb0fe__nm_init() -> Tstrata_types_Result_b92b7ad2 {
return Tstrata_types_Result_b92b7ad2 { v: Arc::new(__nm_Tstrata_types_Result_b92b7ad2::C1(__nm_tdee2682da2e8ecd8())) };
}

pub fn k_strata_kernel_json_de_types_RowJoin_534dff22_kd4fdb0fe() -> Tstrata_types_Result_b92b7ad2 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_RowJoin_534dff22_kd4fdb0fe, k_strata_kernel_json_de_types_RowJoin_534dff22_kd4fdb0fe__nm_init)) }

pub fn k_strata_kernel_json_de_types_RowJoin_534dff22_o0(mut v_3: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_052c06a3 {
let mut x_4: Big;
let mut t_5: Big;
let mut t_6: u8;
let mut r_10: Tstrata_types_Result_1a60211b;
let mut x_11: Tstrata_types_Result_1a60211b;
let mut r_57: Tstrata_types_Result_052c06a3;
let mut r_151: Tstrata_types_Result_052c06a3;
x_4 = __nm_bofu((((v_3.len() as u64)) as u128));
t_5 = Big::S(0i64);
t_6 = __nm_blt(t_5, x_4.clone());
if (t_6) != 0 {
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: Tstrata_types_Json;
t_7 = Big::S(0i64);
t_8 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_7.clone(), Big::S(0i64))) | (__nm_ble(t_8, t_7.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.RowJoin", &*{"array: out of bounds"});
} else {
}
t_9 = v_3[__nm_ix(((__nm_btos(t_7)) as u64))].clone();
r_10 = k_strata_kernel_json_de_types_QueryId_d198f5ba(t_9);
} else {
r_10 = k_strata_kernel_json_de_types_RowJoin_534dff22_k69ccf2f7();
}
x_11 = r_10;
{ let __nm_s = x_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1a60211b::C0(__f0) => {
let mut v_12: Tstrata_types_QueryId;
let mut t_13: Big;
let mut t_14: u8;
let mut r_18: Tstrata_types_Result_b92b7ad2;
let mut x_19: Tstrata_types_Result_b92b7ad2;
let mut r_55: Tstrata_types_Result_052c06a3;
v_12 = __f0;
t_13 = Big::S(1i64);
t_14 = __nm_blt(t_13, x_4.clone());
if (t_14) != 0 {
let mut t_15: Big;
let mut t_16: Big;
let mut t_17: Tstrata_types_Json;
t_15 = Big::S(1i64);
t_16 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_15.clone(), Big::S(0i64))) | (__nm_ble(t_16, t_15.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.RowJoin", &*{"array: out of bounds"});
} else {
}
t_17 = v_3[__nm_ix(((__nm_btos(t_15)) as u64))].clone();
r_18 = k_strata_kernel_json_de_types_AggregateId_8cc95ee0(t_17);
} else {
r_18 = k_strata_kernel_json_de_types_RowJoin_534dff22_k42de77b8();
}
x_19 = r_18;
{ let __nm_s = x_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b92b7ad2::C0(__f0) => {
let mut v_20: Tstrata_types_AggregateId;
let mut t_21: Big;
let mut t_22: u8;
let mut r_26: Tstrata_types_Result_bf59562b;
let mut x_27: Tstrata_types_Result_bf59562b;
let mut r_53: Tstrata_types_Result_052c06a3;
v_20 = __f0;
t_21 = Big::S(2i64);
t_22 = __nm_blt(t_21, x_4.clone());
if (t_22) != 0 {
let mut t_23: Big;
let mut t_24: Big;
let mut t_25: Tstrata_types_Json;
t_23 = Big::S(2i64);
t_24 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_23.clone(), Big::S(0i64))) | (__nm_ble(t_24, t_23.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.RowJoin", &*{"array: out of bounds"});
} else {
}
t_25 = v_3[__nm_ix(((__nm_btos(t_23)) as u64))].clone();
r_26 = k_strata_kernel_json_de_str_172dcb3a(t_25);
} else {
r_26 = k_strata_kernel_json_de_types_RowJoin_534dff22_k412fb9a3();
}
x_27 = r_26;
{ let __nm_s = x_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_28: Arc<String>;
let mut t_29: Big;
let mut t_30: u8;
let mut r_40: Tstrata_types_Result_8d53c40a;
let mut x_41: Tstrata_types_Result_8d53c40a;
let mut r_51: Tstrata_types_Result_052c06a3;
v_28 = __f0;
t_29 = Big::S(3i64);
t_30 = __nm_blt(t_29, x_4.clone());
if (t_30) != 0 {
let mut t_31: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_32: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ac914ddd>>>;
let mut t_33: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>;
let mut t_34: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ac914ddd>>;
let mut t_35: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>;
let mut t_36: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ac914ddd>;
let mut t_37: Big;
let mut t_38: Big;
let mut t_39: Tstrata_types_Json;
t_31 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_32 = k_strata_kernel_json_de_map_124e1bcc(t_31);
t_33 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_key_str_3c875d3e(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) };
t_34 = (&*(t_32))(t_33);
t_35 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_f510002f { k_strata_kernel_json_de_types_ArgSource_05524e0e(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>) };
t_36 = (&*(t_34))(t_35);
t_37 = Big::S(3i64);
t_38 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_37.clone(), Big::S(0i64))) | (__nm_ble(t_38, t_37.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.RowJoin", &*{"array: out of bounds"});
} else {
}
t_39 = {v_3}[__nm_ix(((__nm_btos(t_37)) as u64))].clone();
r_40 = k_strata_kernel_json_de_option_63a9f378_u(t_36, t_39);
} else {
r_40 = k_strata_kernel_json_de_types_RowJoin_534dff22_ka18f9c98();
}
x_41 = r_40;
{ let __nm_s = x_41;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8d53c40a::C0(__f0) => {
let mut v_42: Tstd_Option_4754939d;
let mut t_43: Big;
let mut t_44: u8;
let mut r_49: Tstrata_types_Result_052c06a3;
v_42 = __f0;
t_43 = Big::S(4i64);
t_44 = __nm_blt(t_43, x_4.clone());
if (t_44) != 0 {
let mut t_45: Arc<String>;
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
t_45 = __nm_bdec(x_4);
t_46 = __nm_cat(__nm_t48d9220caae0810f(), &*{t_45});
t_47 = __nm_cat(t_46, &*{", expected fewer elements in array"});
r_49 = Tstrata_types_Result_052c06a3 { v: Arc::new(__nm_Tstrata_types_Result_052c06a3::C1(t_47)) };
} else {
let mut t_48: Tstrata_types_RowJoin;
t_48 = Tstrata_types_RowJoin { f_0: v_12, f_1: v_20, f_2: v_28, f_3: v_42 };
r_49 = Tstrata_types_Result_052c06a3 { v: Arc::new(__nm_Tstrata_types_Result_052c06a3::C0(t_48)) };
}
r_51 = r_49;
}
__nm_Tstrata_types_Result_8d53c40a::C1(__f0) => {
let mut v_50: Arc<String>;
v_50 = __f0;
r_51 = Tstrata_types_Result_052c06a3 { v: Arc::new(__nm_Tstrata_types_Result_052c06a3::C1(v_50)) };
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
r_53 = Tstrata_types_Result_052c06a3 { v: Arc::new(__nm_Tstrata_types_Result_052c06a3::C1(v_52)) };
}
_ => {
__nm_trap();
}
}
}
r_55 = r_53;
}
__nm_Tstrata_types_Result_b92b7ad2::C1(__f0) => {
let mut v_54: Arc<String>;
v_54 = __f0;
r_55 = Tstrata_types_Result_052c06a3 { v: Arc::new(__nm_Tstrata_types_Result_052c06a3::C1(v_54)) };
}
_ => {
__nm_trap();
}
}
}
r_57 = r_55;
}
__nm_Tstrata_types_Result_1a60211b::C1(__f0) => {
let mut v_56: Arc<String>;
v_56 = __f0;
r_57 = Tstrata_types_Result_052c06a3 { v: Arc::new(__nm_Tstrata_types_Result_052c06a3::C1(v_56)) };
}
_ => {
__nm_trap();
}
}
}
r_151 = r_57;
return r_151;
}

pub fn k_strata_kernel_json_de_types_RowJoin_534dff22_o1(mut v_58: Tstd_Map_3e2222ea) -> Tstrata_types_Result_052c06a3 {
let mut t_59: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_60: Tstd_Option_3ee93bd4;
let mut r_63: Tstd_Option_88884a1d;
let mut x_64: Tstd_Option_88884a1d;
let mut t_65: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_66: Tstd_Option_3ee93bd4;
let mut r_69: Tstd_Option_b1cf306a;
let mut x_70: Tstd_Option_b1cf306a;
let mut t_71: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_72: Tstd_Option_3ee93bd4;
let mut r_75: Tstd_Option_f2e77094;
let mut x_76: Tstd_Option_f2e77094;
let mut t_77: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_78: Tstd_Option_3ee93bd4;
let mut r_87: Tstd_Option_8d1de041;
let mut x_88: Tstd_Option_8d1de041;
let mut x_89: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_95: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_96: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_102: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_103: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_109: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_110: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_116: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_117: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_118: Tstd_Option_28373926;
let mut t_119: Tstd_Option_28373926;
let mut t_121: u64;
let mut t_122: u64;
let mut r_150: Tstrata_types_Result_052c06a3;
let mut r_151: Tstrata_types_Result_052c06a3;
t_59 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_60 = k_std_map_get_a108ffd7_u(t_59, v_58.clone(), __nm_t17f257ef7a888b42());
{ let __nm_s = t_60;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_63 = __nm_cc917c36bad2dd3fb();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_61: Tstrata_types_Json;
let mut t_62: Tstrata_types_Result_1a60211b;
v_61 = __f0;
t_62 = k_strata_kernel_json_de_types_QueryId_d198f5ba(v_61);
r_63 = Tstd_Option_88884a1d { v: Arc::new(__nm_Tstd_Option_88884a1d::C1(t_62)) };
}
_ => {
__nm_trap();
}
}
}
x_64 = r_63;
t_65 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_66 = k_std_map_get_a108ffd7_u(t_65, v_58.clone(), __nm_t6637f98eefd5393d());
{ let __nm_s = t_66;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_69 = __nm_c153b740d7c8ca5aa();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_67: Tstrata_types_Json;
let mut t_68: Tstrata_types_Result_b92b7ad2;
v_67 = __f0;
t_68 = k_strata_kernel_json_de_types_AggregateId_8cc95ee0(v_67);
r_69 = Tstd_Option_b1cf306a { v: Arc::new(__nm_Tstd_Option_b1cf306a::C1(t_68)) };
}
_ => {
__nm_trap();
}
}
}
x_70 = r_69;
t_71 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_72 = k_std_map_get_a108ffd7_u(t_71, v_58.clone(), __nm_t7de66865b572c372());
{ let __nm_s = t_72;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_75 = __nm_c148df0f59dc6190c();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_73: Tstrata_types_Json;
let mut t_74: Tstrata_types_Result_bf59562b;
v_73 = __f0;
t_74 = k_strata_kernel_json_de_str_172dcb3a(v_73);
r_75 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_74)) };
}
_ => {
__nm_trap();
}
}
}
x_76 = r_75;
t_77 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_78 = k_std_map_get_a108ffd7_u(t_77, v_58, __nm_t9e1b3446b763ec28());
{ let __nm_s = t_78;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_87 = __nm_cc60eb234f4245e21();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_79: Tstrata_types_Json;
let mut t_80: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_81: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ac914ddd>>>;
let mut t_82: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>;
let mut t_83: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ac914ddd>>;
let mut t_84: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>;
let mut t_85: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ac914ddd>;
let mut t_86: Tstrata_types_Result_8d53c40a;
v_79 = __f0;
t_80 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_81 = k_strata_kernel_json_de_map_124e1bcc(t_80);
t_82 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_key_str_3c875d3e(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) };
t_83 = (&*(t_81))(t_82);
t_84 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_f510002f { k_strata_kernel_json_de_types_ArgSource_05524e0e(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>) };
t_85 = (&*(t_83))(t_84);
t_86 = k_strata_kernel_json_de_option_63a9f378_u(t_85, v_79);
r_87 = Tstd_Option_8d1de041 { v: Arc::new(__nm_Tstd_Option_8d1de041::C1(t_86)) };
}
_ => {
__nm_trap();
}
}
}
x_88 = r_87;
x_89 = k_strata_kernel_json_de_types_RowJoin_534dff22_k514eb28d();
{ let __nm_s = x_64.clone();
match &*__nm_s.v {
__nm_Tstd_Option_88884a1d::C0 => {
r_95 = x_89;
}
__nm_Tstd_Option_88884a1d::C1(__f0) => {
let mut v_90: Tstrata_types_Result_1a60211b;
let mut r_94: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_90 = __f0.clone();
{ let __nm_s = v_90;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1a60211b::C0(__f0) => {
r_94 = x_89;
}
__nm_Tstrata_types_Result_1a60211b::C1(__f0) => {
let mut v_92: Arc<String>;
let mut t_93: Tstd_Tuple2_c93ae201;
v_92 = __f0;
t_93 = Tstd_Tuple2_c93ae201 { f_0: __nm_t17f257ef7a888b42(), f_1: v_92 };
r_94 = { let mut __t = x_89; let __v = t_93; __nm_push("strata.kernel.json.de.types.RowJoin", &mut __t, __v); __t };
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
{ let __nm_s = x_70.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b1cf306a::C0 => {
r_102 = x_96;
}
__nm_Tstd_Option_b1cf306a::C1(__f0) => {
let mut v_97: Tstrata_types_Result_b92b7ad2;
let mut r_101: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_97 = __f0.clone();
{ let __nm_s = v_97;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b92b7ad2::C0(__f0) => {
r_101 = x_96;
}
__nm_Tstrata_types_Result_b92b7ad2::C1(__f0) => {
let mut v_99: Arc<String>;
let mut t_100: Tstd_Tuple2_c93ae201;
v_99 = __f0;
t_100 = Tstd_Tuple2_c93ae201 { f_0: __nm_t6637f98eefd5393d(), f_1: v_99 };
r_101 = { let mut __t = x_96; let __v = t_100; __nm_push("strata.kernel.json.de.types.RowJoin", &mut __t, __v); __t };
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
{ let __nm_s = x_76.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_109 = x_103;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_104: Tstrata_types_Result_bf59562b;
let mut r_108: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_104 = __f0.clone();
{ let __nm_s = v_104;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_108 = x_103;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_106: Arc<String>;
let mut t_107: Tstd_Tuple2_c93ae201;
v_106 = __f0;
t_107 = Tstd_Tuple2_c93ae201 { f_0: __nm_t7de66865b572c372(), f_1: v_106 };
r_108 = { let mut __t = x_103; let __v = t_107; __nm_push("strata.kernel.json.de.types.RowJoin", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_109 = r_108;
}
_ => {
__nm_trap();
}
}
}
x_110 = r_109;
{ let __nm_s = x_88.clone();
match &*__nm_s.v {
__nm_Tstd_Option_8d1de041::C0 => {
r_116 = x_110;
}
__nm_Tstd_Option_8d1de041::C1(__f0) => {
let mut v_111: Tstrata_types_Result_8d53c40a;
let mut r_115: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_111 = __f0.clone();
{ let __nm_s = v_111;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8d53c40a::C0(__f0) => {
r_115 = x_110;
}
__nm_Tstrata_types_Result_8d53c40a::C1(__f0) => {
let mut v_113: Arc<String>;
let mut t_114: Tstd_Tuple2_c93ae201;
v_113 = __f0;
t_114 = Tstd_Tuple2_c93ae201 { f_0: __nm_t9e1b3446b763ec28(), f_1: v_113 };
r_115 = { let mut __t = x_110; let __v = t_114; __nm_push("strata.kernel.json.de.types.RowJoin", &mut __t, __v); __t };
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
t_118 = __nm_c144fb41293019ffb();
t_119 = t_118;
t_121 = 0u64;
t_122 = (x_117.len() as u64);
'l_L_123: loop {
__nm_tick("strata.kernel.json.de.types.RowJoin");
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
t_125 = __nm_slt(&*{t_120.f_0.as_str()}, &*{v_124.f_0});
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
r_150 = k_strata_kernel_json_de_types_RowJoin_534dff22_o2(x_64, x_70, x_76, x_88);
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_149: Tstd_Tuple2_c93ae201;
v_149 = __f0;
r_150 = Tstrata_types_Result_052c06a3 { v: Arc::new(__nm_Tstrata_types_Result_052c06a3::C1(v_149.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_151 = r_150;
return r_151;
}

pub fn k_strata_kernel_json_de_types_RowJoin_534dff22_o2(mut x_64: Tstd_Option_88884a1d, mut x_70: Tstd_Option_b1cf306a, mut x_76: Tstd_Option_f2e77094, mut x_88: Tstd_Option_8d1de041) -> Tstrata_types_Result_052c06a3 {
let mut r_129: Tstrata_types_Result_1a60211b;
let mut r_148: Tstrata_types_Result_052c06a3;
let mut r_150: Tstrata_types_Result_052c06a3;
{ let __nm_s = x_64;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_88884a1d::C0 => {
r_129 = k_strata_kernel_json_de_types_RowJoin_534dff22_k4bea859c();
}
__nm_Tstd_Option_88884a1d::C1(__f0) => {
let mut v_128: Tstrata_types_Result_1a60211b;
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
__nm_Tstrata_types_Result_1a60211b::C0(__f0) => {
let mut v_130: Tstrata_types_QueryId;
let mut r_132: Tstrata_types_Result_b92b7ad2;
let mut r_146: Tstrata_types_Result_052c06a3;
v_130 = __f0;
{ let __nm_s = x_70;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b1cf306a::C0 => {
r_132 = k_strata_kernel_json_de_types_RowJoin_534dff22_kd4fdb0fe();
}
__nm_Tstd_Option_b1cf306a::C1(__f0) => {
let mut v_131: Tstrata_types_Result_b92b7ad2;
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
__nm_Tstrata_types_Result_b92b7ad2::C0(__f0) => {
let mut v_133: Tstrata_types_AggregateId;
let mut r_135: Tstrata_types_Result_bf59562b;
let mut r_144: Tstrata_types_Result_052c06a3;
v_133 = __f0;
{ let __nm_s = x_76;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_135 = k_strata_kernel_json_de_types_RowJoin_534dff22_k8935c275();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_134: Tstrata_types_Result_bf59562b;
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
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_136: Arc<String>;
let mut r_138: Tstrata_types_Result_8d53c40a;
let mut r_142: Tstrata_types_Result_052c06a3;
v_136 = __f0;
{ let __nm_s = x_88;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8d1de041::C0 => {
r_138 = k_strata_kernel_json_de_types_RowJoin_534dff22_ka18f9c98();
}
__nm_Tstd_Option_8d1de041::C1(__f0) => {
let mut v_137: Tstrata_types_Result_8d53c40a;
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
__nm_Tstrata_types_Result_8d53c40a::C0(__f0) => {
let mut v_139: Tstd_Option_4754939d;
let mut t_140: Tstrata_types_RowJoin;
v_139 = __f0;
t_140 = Tstrata_types_RowJoin { f_0: v_130, f_1: v_133, f_2: v_136, f_3: v_139 };
r_142 = Tstrata_types_Result_052c06a3 { v: Arc::new(__nm_Tstrata_types_Result_052c06a3::C0(t_140)) };
}
__nm_Tstrata_types_Result_8d53c40a::C1(__f0) => {
let mut v_141: Arc<String>;
v_141 = __f0;
r_142 = Tstrata_types_Result_052c06a3 { v: Arc::new(__nm_Tstrata_types_Result_052c06a3::C1(v_141)) };
}
_ => {
__nm_trap();
}
}
}
r_144 = r_142;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_143: Arc<String>;
v_143 = __f0;
r_144 = Tstrata_types_Result_052c06a3 { v: Arc::new(__nm_Tstrata_types_Result_052c06a3::C1(v_143)) };
}
_ => {
__nm_trap();
}
}
}
r_146 = r_144;
}
__nm_Tstrata_types_Result_b92b7ad2::C1(__f0) => {
let mut v_145: Arc<String>;
v_145 = __f0;
r_146 = Tstrata_types_Result_052c06a3 { v: Arc::new(__nm_Tstrata_types_Result_052c06a3::C1(v_145)) };
}
_ => {
__nm_trap();
}
}
}
r_148 = r_146;
}
__nm_Tstrata_types_Result_1a60211b::C1(__f0) => {
let mut v_147: Arc<String>;
v_147 = __f0;
r_148 = Tstrata_types_Result_052c06a3 { v: Arc::new(__nm_Tstrata_types_Result_052c06a3::C1(v_147)) };
}
_ => {
__nm_trap();
}
}
}
r_150 = r_148;
return r_150;
}

pub fn k_strata_kernel_json_de_types_RowMark_0193f7c0(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_81c9a660 {
let mut r_151: Tstrata_types_Result_81c9a660;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_3: Arc<Vec<Tstrata_types_Json>>;
v_3 = __f0.clone();
r_151 = k_strata_kernel_json_de_types_RowMark_0193f7c0_o0(v_3);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_58: Tstd_Map_3e2222ea;
v_58 = __f0.clone();
r_151 = k_strata_kernel_json_de_types_RowMark_0193f7c0_o1(v_58);
}
_ => {
r_151 = k_strata_kernel_json_de_invalid_9761614c_u(a0, __nm_t277b81231f4c8d95());
}
}
}
return r_151;
}

pub fn k_strata_kernel_json_de_types_RowMark_0193f7c0_o1(mut v_58: Tstd_Map_3e2222ea) -> Tstrata_types_Result_81c9a660 {
let mut t_59: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_60: Tstd_Option_3ee93bd4;
let mut r_63: Tstd_Option_88884a1d;
let mut x_64: Tstd_Option_88884a1d;
let mut t_65: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_66: Tstd_Option_3ee93bd4;
let mut r_69: Tstd_Option_b1cf306a;
let mut x_70: Tstd_Option_b1cf306a;
let mut t_71: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_72: Tstd_Option_3ee93bd4;
let mut r_75: Tstd_Option_f2e77094;
let mut x_76: Tstd_Option_f2e77094;
let mut t_77: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_78: Tstd_Option_3ee93bd4;
let mut r_87: Tstd_Option_8d1de041;
let mut x_88: Tstd_Option_8d1de041;
let mut x_89: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_95: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_96: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_102: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_103: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_109: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_110: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_116: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_117: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_118: Tstd_Option_28373926;
let mut t_119: Tstd_Option_28373926;
let mut t_121: u64;
let mut t_122: u64;
let mut r_150: Tstrata_types_Result_81c9a660;
let mut r_151: Tstrata_types_Result_81c9a660;
t_59 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_60 = k_std_map_get_a108ffd7_u(t_59, v_58.clone(), __nm_t17f257ef7a888b42());
{ let __nm_s = t_60;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_63 = __nm_cc917c36bad2dd3fb();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_61: Tstrata_types_Json;
let mut t_62: Tstrata_types_Result_1a60211b;
v_61 = __f0;
t_62 = k_strata_kernel_json_de_types_QueryId_d198f5ba(v_61);
r_63 = Tstd_Option_88884a1d { v: Arc::new(__nm_Tstd_Option_88884a1d::C1(t_62)) };
}
_ => {
__nm_trap();
}
}
}
x_64 = r_63;
t_65 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_66 = k_std_map_get_a108ffd7_u(t_65, v_58.clone(), __nm_t6637f98eefd5393d());
{ let __nm_s = t_66;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_69 = __nm_c153b740d7c8ca5aa();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_67: Tstrata_types_Json;
let mut t_68: Tstrata_types_Result_b92b7ad2;
v_67 = __f0;
t_68 = k_strata_kernel_json_de_types_AggregateId_8cc95ee0(v_67);
r_69 = Tstd_Option_b1cf306a { v: Arc::new(__nm_Tstd_Option_b1cf306a::C1(t_68)) };
}
_ => {
__nm_trap();
}
}
}
x_70 = r_69;
t_71 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_72 = k_std_map_get_a108ffd7_u(t_71, v_58.clone(), __nm_t7de66865b572c372());
{ let __nm_s = t_72;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_75 = __nm_c148df0f59dc6190c();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_73: Tstrata_types_Json;
let mut t_74: Tstrata_types_Result_bf59562b;
v_73 = __f0;
t_74 = k_strata_kernel_json_de_str_172dcb3a(v_73);
r_75 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_74)) };
}
_ => {
__nm_trap();
}
}
}
x_76 = r_75;
t_77 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_78 = k_std_map_get_a108ffd7_u(t_77, v_58, __nm_t9e1b3446b763ec28());
{ let __nm_s = t_78;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_87 = __nm_cc60eb234f4245e21();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_79: Tstrata_types_Json;
let mut t_80: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_81: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ac914ddd>>>;
let mut t_82: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>;
let mut t_83: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ac914ddd>>;
let mut t_84: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>;
let mut t_85: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ac914ddd>;
let mut t_86: Tstrata_types_Result_8d53c40a;
v_79 = __f0;
t_80 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_81 = k_strata_kernel_json_de_map_124e1bcc(t_80);
t_82 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_key_str_3c875d3e(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) };
t_83 = (&*(t_81))(t_82);
t_84 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_f510002f { k_strata_kernel_json_de_types_ArgSource_05524e0e(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>) };
t_85 = (&*(t_83))(t_84);
t_86 = k_strata_kernel_json_de_option_63a9f378_u(t_85, v_79);
r_87 = Tstd_Option_8d1de041 { v: Arc::new(__nm_Tstd_Option_8d1de041::C1(t_86)) };
}
_ => {
__nm_trap();
}
}
}
x_88 = r_87;
x_89 = k_strata_kernel_json_de_types_RowMark_0193f7c0_k731c02de();
{ let __nm_s = x_64.clone();
match &*__nm_s.v {
__nm_Tstd_Option_88884a1d::C0 => {
r_95 = x_89;
}
__nm_Tstd_Option_88884a1d::C1(__f0) => {
let mut v_90: Tstrata_types_Result_1a60211b;
let mut r_94: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_90 = __f0.clone();
{ let __nm_s = v_90;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1a60211b::C0(__f0) => {
r_94 = x_89;
}
__nm_Tstrata_types_Result_1a60211b::C1(__f0) => {
let mut v_92: Arc<String>;
let mut t_93: Tstd_Tuple2_c93ae201;
v_92 = __f0;
t_93 = Tstd_Tuple2_c93ae201 { f_0: __nm_t17f257ef7a888b42(), f_1: v_92 };
r_94 = { let mut __t = x_89; let __v = t_93; __nm_push("strata.kernel.json.de.types.RowMark", &mut __t, __v); __t };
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
{ let __nm_s = x_70.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b1cf306a::C0 => {
r_102 = x_96;
}
__nm_Tstd_Option_b1cf306a::C1(__f0) => {
let mut v_97: Tstrata_types_Result_b92b7ad2;
let mut r_101: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_97 = __f0.clone();
{ let __nm_s = v_97;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b92b7ad2::C0(__f0) => {
r_101 = x_96;
}
__nm_Tstrata_types_Result_b92b7ad2::C1(__f0) => {
let mut v_99: Arc<String>;
let mut t_100: Tstd_Tuple2_c93ae201;
v_99 = __f0;
t_100 = Tstd_Tuple2_c93ae201 { f_0: __nm_t6637f98eefd5393d(), f_1: v_99 };
r_101 = { let mut __t = x_96; let __v = t_100; __nm_push("strata.kernel.json.de.types.RowMark", &mut __t, __v); __t };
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
{ let __nm_s = x_76.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_109 = x_103;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_104: Tstrata_types_Result_bf59562b;
let mut r_108: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_104 = __f0.clone();
{ let __nm_s = v_104;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_108 = x_103;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_106: Arc<String>;
let mut t_107: Tstd_Tuple2_c93ae201;
v_106 = __f0;
t_107 = Tstd_Tuple2_c93ae201 { f_0: __nm_t7de66865b572c372(), f_1: v_106 };
r_108 = { let mut __t = x_103; let __v = t_107; __nm_push("strata.kernel.json.de.types.RowMark", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_109 = r_108;
}
_ => {
__nm_trap();
}
}
}
x_110 = r_109;
{ let __nm_s = x_88.clone();
match &*__nm_s.v {
__nm_Tstd_Option_8d1de041::C0 => {
r_116 = x_110;
}
__nm_Tstd_Option_8d1de041::C1(__f0) => {
let mut v_111: Tstrata_types_Result_8d53c40a;
let mut r_115: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_111 = __f0.clone();
{ let __nm_s = v_111;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8d53c40a::C0(__f0) => {
r_115 = x_110;
}
__nm_Tstrata_types_Result_8d53c40a::C1(__f0) => {
let mut v_113: Arc<String>;
let mut t_114: Tstd_Tuple2_c93ae201;
v_113 = __f0;
t_114 = Tstd_Tuple2_c93ae201 { f_0: __nm_t9e1b3446b763ec28(), f_1: v_113 };
r_115 = { let mut __t = x_110; let __v = t_114; __nm_push("strata.kernel.json.de.types.RowMark", &mut __t, __v); __t };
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
t_118 = __nm_c144fb41293019ffb();
t_119 = t_118;
t_121 = 0u64;
t_122 = (x_117.len() as u64);
'l_L_123: loop {
__nm_tick("strata.kernel.json.de.types.RowMark");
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
t_125 = __nm_slt(&*{t_120.f_0.as_str()}, &*{v_124.f_0});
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
r_150 = k_strata_kernel_json_de_types_RowMark_0193f7c0_o2(x_64, x_70, x_76, x_88);
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_149: Tstd_Tuple2_c93ae201;
v_149 = __f0;
r_150 = Tstrata_types_Result_81c9a660 { v: Arc::new(__nm_Tstrata_types_Result_81c9a660::C1(v_149.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_151 = r_150;
return r_151;
}

pub fn k_strata_kernel_json_de_types_SummaryDecl_befe78fd(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_92771fe4 {
let mut r_89: Tstrata_types_Result_92771fe4;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_3: Arc<Vec<Tstrata_types_Json>>;
v_3 = __f0.clone();
r_89 = k_strata_kernel_json_de_types_SummaryDecl_befe78fd_o0(v_3);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_35: Tstd_Map_3e2222ea;
v_35 = __f0.clone();
r_89 = k_strata_kernel_json_de_types_SummaryDecl_befe78fd_o1(v_35);
}
_ => {
r_89 = k_strata_kernel_json_de_invalid_dcaff504_u(a0, __nm_tbb8bf30fd8bfc41d());
}
}
}
return r_89;
}

fn k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k22992beb__nm_init() -> Tstrata_types_Result_e3ca5eeb {
return Tstrata_types_Result_e3ca5eeb { v: Arc::new(__nm_Tstrata_types_Result_e3ca5eeb::C1(__nm_tcbfb43493599edd4())) };
}

pub fn k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k22992beb() -> Tstrata_types_Result_e3ca5eeb { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k22992beb, k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k22992beb__nm_init)) }

fn k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k796300db__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k796300db() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k796300db, k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k796300db__nm_init)) }

fn k_strata_kernel_json_de_types_SummaryDecl_befe78fd_ke27b96c8__nm_init() -> Tstrata_types_Result_e3ca5eeb {
return Tstrata_types_Result_e3ca5eeb { v: Arc::new(__nm_Tstrata_types_Result_e3ca5eeb::C1(__nm_tc4dd261c2c325b08())) };
}

pub fn k_strata_kernel_json_de_types_SummaryDecl_befe78fd_ke27b96c8() -> Tstrata_types_Result_e3ca5eeb { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_SummaryDecl_befe78fd_ke27b96c8, k_strata_kernel_json_de_types_SummaryDecl_befe78fd_ke27b96c8__nm_init)) }

fn k_strata_kernel_json_de_types_SummaryDecl_befe78fd_kfbca0a9c__nm_init() -> Tstrata_types_Result_cb42b998 {
let mut t_0: Tstd_Option_e029f5cd;
t_0 = __nm_c7b2276ccfbf317bf();
return Tstrata_types_Result_cb42b998 { v: Arc::new(__nm_Tstrata_types_Result_cb42b998::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_SummaryDecl_befe78fd_kfbca0a9c() -> Tstrata_types_Result_cb42b998 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_SummaryDecl_befe78fd_kfbca0a9c, k_strata_kernel_json_de_types_SummaryDecl_befe78fd_kfbca0a9c__nm_init)) }

pub fn k_strata_kernel_json_de_types_SummaryDecl_befe78fd_o0(mut v_3: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_92771fe4 {
let mut x_4: Big;
let mut t_5: Big;
let mut t_6: u8;
let mut r_12: Tstrata_types_Result_e3ca5eeb;
let mut x_13: Tstrata_types_Result_e3ca5eeb;
let mut r_34: Tstrata_types_Result_92771fe4;
let mut r_89: Tstrata_types_Result_92771fe4;
x_4 = __nm_bofu((((v_3.len() as u64)) as u128));
t_5 = Big::S(0i64);
t_6 = __nm_blt(t_5, x_4.clone());
if (t_6) != 0 {
let mut t_7: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_8: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_165047e6>;
let mut t_9: Big;
let mut t_10: Big;
let mut t_11: Tstrata_types_Json;
t_7 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_8 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_165047e6 { k_strata_kernel_json_de_types_RoleId_69fd356f(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_165047e6>) };
t_9 = Big::S(0i64);
t_10 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_9.clone(), Big::S(0i64))) | (__nm_ble(t_10, t_9.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.SummaryDecl", &*{"array: out of bounds"});
} else {
}
t_11 = v_3[__nm_ix(((__nm_btos(t_9)) as u64))].clone();
r_12 = k_strata_kernel_json_de_distinct_set_b0f3ac36_u(t_7, t_8, t_11);
} else {
r_12 = k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k22992beb();
}
x_13 = r_12;
{ let __nm_s = x_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e3ca5eeb::C0(__f0) => {
let mut v_14: Tstd_Set_a4e5261e;
let mut t_15: Big;
let mut t_16: u8;
let mut r_21: Tstrata_types_Result_cb42b998;
let mut x_22: Tstrata_types_Result_cb42b998;
let mut r_32: Tstrata_types_Result_92771fe4;
v_14 = __f0;
t_15 = Big::S(1i64);
t_16 = __nm_blt(t_15, x_4.clone());
if (t_16) != 0 {
let mut t_17: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_248e2173>;
let mut t_18: Big;
let mut t_19: Big;
let mut t_20: Tstrata_types_Json;
t_17 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_248e2173 { k_strata_kernel_json_de_u32_8630af84(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_248e2173>) };
t_18 = Big::S(1i64);
t_19 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_18.clone(), Big::S(0i64))) | (__nm_ble(t_19, t_18.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.SummaryDecl", &*{"array: out of bounds"});
} else {
}
t_20 = {v_3}[__nm_ix(((__nm_btos(t_18)) as u64))].clone();
r_21 = k_strata_kernel_json_de_option_8dbdf0f4_u(t_17, t_20);
} else {
r_21 = k_strata_kernel_json_de_types_SummaryDecl_befe78fd_kfbca0a9c();
}
x_22 = r_21;
{ let __nm_s = x_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cb42b998::C0(__f0) => {
let mut v_23: Tstd_Option_e029f5cd;
let mut t_24: Big;
let mut t_25: u8;
let mut r_30: Tstrata_types_Result_92771fe4;
v_23 = __f0;
t_24 = Big::S(2i64);
t_25 = __nm_blt(t_24, x_4.clone());
if (t_25) != 0 {
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
t_26 = __nm_bdec(x_4);
t_27 = __nm_cat(__nm_t48d9220caae0810f(), &*{t_26});
t_28 = __nm_cat(t_27, &*{", expected fewer elements in array"});
r_30 = Tstrata_types_Result_92771fe4 { v: Arc::new(__nm_Tstrata_types_Result_92771fe4::C1(t_28)) };
} else {
let mut t_29: Tstrata_types_SummaryDecl;
t_29 = Tstrata_types_SummaryDecl { f_0: v_14, f_1: v_23 };
r_30 = Tstrata_types_Result_92771fe4 { v: Arc::new(__nm_Tstrata_types_Result_92771fe4::C0(t_29)) };
}
r_32 = r_30;
}
__nm_Tstrata_types_Result_cb42b998::C1(__f0) => {
let mut v_31: Arc<String>;
v_31 = __f0;
r_32 = Tstrata_types_Result_92771fe4 { v: Arc::new(__nm_Tstrata_types_Result_92771fe4::C1(v_31)) };
}
_ => {
__nm_trap();
}
}
}
r_34 = r_32;
}
__nm_Tstrata_types_Result_e3ca5eeb::C1(__f0) => {
let mut v_33: Arc<String>;
v_33 = __f0;
r_34 = Tstrata_types_Result_92771fe4 { v: Arc::new(__nm_Tstrata_types_Result_92771fe4::C1(v_33)) };
}
_ => {
__nm_trap();
}
}
}
r_89 = r_34;
return r_89;
}

pub fn k_strata_kernel_json_de_types_SummaryDecl_befe78fd_o1(mut v_35: Tstd_Map_3e2222ea) -> Tstrata_types_Result_92771fe4 {
let mut t_36: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_37: Tstd_Option_3ee93bd4;
let mut r_42: Tstd_Option_adf58ac7;
let mut x_43: Tstd_Option_adf58ac7;
let mut t_44: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_45: Tstd_Option_3ee93bd4;
let mut r_49: Tstd_Option_78d0d399;
let mut x_50: Tstd_Option_78d0d399;
let mut x_51: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_57: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_58: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_64: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_65: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_66: Tstd_Option_28373926;
let mut t_67: Tstd_Option_28373926;
let mut t_69: u64;
let mut t_70: u64;
let mut r_88: Tstrata_types_Result_92771fe4;
let mut r_89: Tstrata_types_Result_92771fe4;
t_36 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_37 = k_std_map_get_a108ffd7_u(t_36, v_35.clone(), __nm_t8ad371f774f48754());
{ let __nm_s = t_37;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_42 = __nm_c167a3e4642d7f31e();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_38: Tstrata_types_Json;
let mut t_39: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_40: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_165047e6>;
let mut t_41: Tstrata_types_Result_e3ca5eeb;
v_38 = __f0;
t_39 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_40 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_165047e6 { k_strata_kernel_json_de_types_RoleId_69fd356f(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_165047e6>) };
t_41 = k_strata_kernel_json_de_distinct_set_b0f3ac36_u(t_39, t_40, v_38);
r_42 = Tstd_Option_adf58ac7 { v: Arc::new(__nm_Tstd_Option_adf58ac7::C1(t_41)) };
}
_ => {
__nm_trap();
}
}
}
x_43 = r_42;
t_44 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_45 = k_std_map_get_a108ffd7_u(t_44, v_35, __nm_t58ee0049eca94dd0());
{ let __nm_s = t_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_49 = __nm_ce7554af0ee394747();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_46: Tstrata_types_Json;
let mut t_47: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_248e2173>;
let mut t_48: Tstrata_types_Result_cb42b998;
v_46 = __f0;
t_47 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_248e2173 { k_strata_kernel_json_de_u32_8630af84(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_248e2173>) };
t_48 = k_strata_kernel_json_de_option_8dbdf0f4_u(t_47, v_46);
r_49 = Tstd_Option_78d0d399 { v: Arc::new(__nm_Tstd_Option_78d0d399::C1(t_48)) };
}
_ => {
__nm_trap();
}
}
}
x_50 = r_49;
x_51 = k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k796300db();
{ let __nm_s = x_43.clone();
match &*__nm_s.v {
__nm_Tstd_Option_adf58ac7::C0 => {
r_57 = x_51;
}
__nm_Tstd_Option_adf58ac7::C1(__f0) => {
let mut v_52: Tstrata_types_Result_e3ca5eeb;
let mut r_56: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_52 = __f0.clone();
{ let __nm_s = v_52;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e3ca5eeb::C0(__f0) => {
r_56 = x_51;
}
__nm_Tstrata_types_Result_e3ca5eeb::C1(__f0) => {
let mut v_54: Arc<String>;
let mut t_55: Tstd_Tuple2_c93ae201;
v_54 = __f0;
t_55 = Tstd_Tuple2_c93ae201 { f_0: __nm_t8ad371f774f48754(), f_1: v_54 };
r_56 = { let mut __t = x_51; let __v = t_55; __nm_push("strata.kernel.json.de.types.SummaryDecl", &mut __t, __v); __t };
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
{ let __nm_s = x_50.clone();
match &*__nm_s.v {
__nm_Tstd_Option_78d0d399::C0 => {
r_64 = x_58;
}
__nm_Tstd_Option_78d0d399::C1(__f0) => {
let mut v_59: Tstrata_types_Result_cb42b998;
let mut r_63: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_59 = __f0.clone();
{ let __nm_s = v_59;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cb42b998::C0(__f0) => {
r_63 = x_58;
}
__nm_Tstrata_types_Result_cb42b998::C1(__f0) => {
let mut v_61: Arc<String>;
let mut t_62: Tstd_Tuple2_c93ae201;
v_61 = __f0;
t_62 = Tstd_Tuple2_c93ae201 { f_0: __nm_t58ee0049eca94dd0(), f_1: v_61 };
r_63 = { let mut __t = x_58; let __v = t_62; __nm_push("strata.kernel.json.de.types.SummaryDecl", &mut __t, __v); __t };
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
t_66 = __nm_c144fb41293019ffb();
t_67 = t_66;
t_69 = 0u64;
t_70 = (x_65.len() as u64);
'l_L_71: loop {
__nm_tick("strata.kernel.json.de.types.SummaryDecl");
let mut t_68: Tstd_Tuple2_c93ae201;
let mut r_75: Tstd_Option_28373926;
if ((((t_69) >= (t_70)) as u8)) != 0 {
break 'l_L_71;
} else {
}
t_68 = x_65[__nm_ix(t_69)].clone();
{ let __nm_s = t_67.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_75 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_68)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_72: Tstd_Tuple2_c93ae201;
let mut t_73: u8;
let mut r_74: Tstd_Option_28373926;
v_72 = __f0.clone();
t_73 = __nm_slt(&*{t_68.f_0.as_str()}, &*{v_72.f_0});
if (t_73) != 0 {
r_74 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_68)) };
} else {
r_74 = t_67;
}
r_75 = r_74;
}
_ => {
__nm_trap();
}
}
}
t_67 = r_75;
t_69 = (t_69).wrapping_add(1u64);
}
{ let __nm_s = t_67;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_77: Tstrata_types_Result_e3ca5eeb;
let mut r_86: Tstrata_types_Result_92771fe4;
{ let __nm_s = x_43;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_adf58ac7::C0 => {
r_77 = k_strata_kernel_json_de_types_SummaryDecl_befe78fd_ke27b96c8();
}
__nm_Tstd_Option_adf58ac7::C1(__f0) => {
let mut v_76: Tstrata_types_Result_e3ca5eeb;
v_76 = __f0;
r_77 = v_76;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_77;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e3ca5eeb::C0(__f0) => {
let mut v_78: Tstd_Set_a4e5261e;
let mut r_80: Tstrata_types_Result_cb42b998;
let mut r_84: Tstrata_types_Result_92771fe4;
v_78 = __f0;
{ let __nm_s = x_50;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_78d0d399::C0 => {
r_80 = k_strata_kernel_json_de_types_SummaryDecl_befe78fd_kfbca0a9c();
}
__nm_Tstd_Option_78d0d399::C1(__f0) => {
let mut v_79: Tstrata_types_Result_cb42b998;
v_79 = __f0;
r_80 = v_79;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_80;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cb42b998::C0(__f0) => {
let mut v_81: Tstd_Option_e029f5cd;
let mut t_82: Tstrata_types_SummaryDecl;
v_81 = __f0;
t_82 = Tstrata_types_SummaryDecl { f_0: v_78, f_1: v_81 };
r_84 = Tstrata_types_Result_92771fe4 { v: Arc::new(__nm_Tstrata_types_Result_92771fe4::C0(t_82)) };
}
__nm_Tstrata_types_Result_cb42b998::C1(__f0) => {
let mut v_83: Arc<String>;
v_83 = __f0;
r_84 = Tstrata_types_Result_92771fe4 { v: Arc::new(__nm_Tstrata_types_Result_92771fe4::C1(v_83)) };
}
_ => {
__nm_trap();
}
}
}
r_86 = r_84;
}
__nm_Tstrata_types_Result_e3ca5eeb::C1(__f0) => {
let mut v_85: Arc<String>;
v_85 = __f0;
r_86 = Tstrata_types_Result_92771fe4 { v: Arc::new(__nm_Tstrata_types_Result_92771fe4::C1(v_85)) };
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
r_88 = Tstrata_types_Result_92771fe4 { v: Arc::new(__nm_Tstrata_types_Result_92771fe4::C1(v_87.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_89 = r_88;
return r_89;
}

pub fn k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_f07cb818 {
let mut r_48: Tstrata_types_Result_f07cb818;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_2: Arc<String>;
let mut x_3: Arc<String>;
let mut t_4: u8;
let mut r_11: Tstrata_types_Result_f07cb818;
v_2 = __f0.clone();
x_3 = v_2;
t_4 = __nm_seq(&*{x_3.as_str()}, &*{"day"});
if (t_4) != 0 {
r_11 = k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k230c6fd1();
} else {
let mut t_5: u8;
let mut r_10: Tstrata_types_Result_f07cb818;
t_5 = __nm_seq(&*{x_3.as_str()}, &*{"week"});
if (t_5) != 0 {
r_10 = k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k939e62ee();
} else {
let mut t_6: u8;
let mut r_9: Tstrata_types_Result_f07cb818;
t_6 = __nm_seq(&*{x_3.as_str()}, &*{"month"});
if (t_6) != 0 {
r_9 = k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k13b12924();
} else {
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
t_7 = __nm_cat(__nm_t8145eac8b439b158(), &*{x_3});
t_8 = __nm_cat(t_7, &*{"`, expected one of `day`, `week`, `month`"});
r_9 = Tstrata_types_Result_f07cb818 { v: Arc::new(__nm_Tstrata_types_Result_f07cb818::C1(t_8)) };
}
r_10 = r_9;
}
r_11 = r_10;
}
r_48 = r_11;
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_13: Tstd_Map_3e2222ea;
let mut t_14: Big;
let mut t_15: Big;
let mut t_16: u8;
let mut r_47: Tstrata_types_Result_f07cb818;
v_13 = __f0.clone();
t_14 = k_std_map_size_a9803e75(v_13.clone());
t_15 = Big::S(1i64);
t_16 = __nm_beq(t_14, t_15);
if (t_16) != 0 {
let mut t_17: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_18: Big;
let mut t_19: Big;
let mut t_20: Tstd_Tuple2_10f8778a;
let mut t_21: u8;
let mut r_46: Tstrata_types_Result_f07cb818;
t_17 = k_std_map_entries_cdcfb600(v_13);
t_18 = Big::S(0i64);
t_19 = __nm_bofu((((t_17.len() as u64)) as u128));
if (((__nm_blt(t_18.clone(), Big::S(0i64))) | (__nm_ble(t_19, t_18.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.TimeBucketUnit", &*{"array: out of bounds"});
} else {
}
t_20 = {t_17}[__nm_ix(((__nm_btos(t_18)) as u64))].clone();
t_21 = __nm_seq(&*{t_20.f_0.as_str()}, &*{"day"});
if (t_21) != 0 {
let mut r_27: Tstrata_types_Result_f07cb818;
{ let __nm_s = t_20.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_27 = k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k230c6fd1();
}
_ => {
r_27 = k_strata_kernel_json_de_invalid_29ed8c1b_u(t_20.f_1, __nm_tdf174922d38a9e92());
}
}
}
r_46 = r_27;
} else {
let mut t_28: u8;
let mut r_45: Tstrata_types_Result_f07cb818;
t_28 = __nm_seq(&*{t_20.f_0.as_str()}, &*{"week"});
if (t_28) != 0 {
let mut r_34: Tstrata_types_Result_f07cb818;
{ let __nm_s = t_20.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_34 = k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k939e62ee();
}
_ => {
r_34 = k_strata_kernel_json_de_invalid_29ed8c1b_u(t_20.f_1, __nm_tdf174922d38a9e92());
}
}
}
r_45 = r_34;
} else {
let mut t_35: u8;
let mut r_44: Tstrata_types_Result_f07cb818;
t_35 = __nm_seq(&*{t_20.f_0.as_str()}, &*{"month"});
if (t_35) != 0 {
let mut r_41: Tstrata_types_Result_f07cb818;
{ let __nm_s = t_20.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_41 = k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k13b12924();
}
_ => {
r_41 = k_strata_kernel_json_de_invalid_29ed8c1b_u(t_20.f_1, __nm_tdf174922d38a9e92());
}
}
}
r_44 = r_41;
} else {
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
t_42 = __nm_cat(__nm_t8145eac8b439b158(), &*{t_20.f_0});
t_43 = __nm_cat(t_42, &*{"`, expected one of `day`, `week`, `month`"});
r_44 = Tstrata_types_Result_f07cb818 { v: Arc::new(__nm_Tstrata_types_Result_f07cb818::C1(t_43)) };
}
r_45 = r_44;
}
r_46 = r_45;
}
r_47 = r_46;
} else {
r_47 = k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_kfbeaea9f();
}
r_48 = r_47;
}
_ => {
r_48 = k_strata_kernel_json_de_invalid_29ed8c1b_u(a0, __nm_t433218495f2dcbde());
}
}
}
return r_48;
}

fn k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k13b12924__nm_init() -> Tstrata_types_Result_f07cb818 {
let mut t_0: Tstrata_types_TimeBucketUnit;
t_0 = __nm_c52861a0666ad2db9();
return Tstrata_types_Result_f07cb818 { v: Arc::new(__nm_Tstrata_types_Result_f07cb818::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k13b12924() -> Tstrata_types_Result_f07cb818 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k13b12924, k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k13b12924__nm_init)) }

fn k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k230c6fd1__nm_init() -> Tstrata_types_Result_f07cb818 {
let mut t_0: Tstrata_types_TimeBucketUnit;
t_0 = __nm_ccaab0d52aaf74b74();
return Tstrata_types_Result_f07cb818 { v: Arc::new(__nm_Tstrata_types_Result_f07cb818::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k230c6fd1() -> Tstrata_types_Result_f07cb818 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k230c6fd1, k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k230c6fd1__nm_init)) }

fn k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k939e62ee__nm_init() -> Tstrata_types_Result_f07cb818 {
let mut t_0: Tstrata_types_TimeBucketUnit;
t_0 = __nm_cd72e1e8604fd889c();
return Tstrata_types_Result_f07cb818 { v: Arc::new(__nm_Tstrata_types_Result_f07cb818::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k939e62ee() -> Tstrata_types_Result_f07cb818 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k939e62ee, k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k939e62ee__nm_init)) }

fn k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_kfbeaea9f__nm_init() -> Tstrata_types_Result_f07cb818 {
return Tstrata_types_Result_f07cb818 { v: Arc::new(__nm_Tstrata_types_Result_f07cb818::C1(__nm_tb0520e1a5a85dd8e())) };
}

pub fn k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_kfbeaea9f() -> Tstrata_types_Result_f07cb818 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_kfbeaea9f, k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_kfbeaea9f__nm_init)) }

pub fn k_strata_kernel_json_de_types_TimeBucket_3c4baba3(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_45844d2c {
let mut r_115: Tstrata_types_Result_45844d2c;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_3: Arc<Vec<Tstrata_types_Json>>;
v_3 = __f0.clone();
r_115 = k_strata_kernel_json_de_types_TimeBucket_3c4baba3_o0(v_3);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_44: Tstd_Map_3e2222ea;
v_44 = __f0.clone();
r_115 = k_strata_kernel_json_de_types_TimeBucket_3c4baba3_o1(v_44);
}
_ => {
r_115 = k_strata_kernel_json_de_invalid_ceca99cc_u(a0, __nm_t985d74bdfb91e701());
}
}
}
return r_115;
}

fn k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k07b7905a__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k07b7905a() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k07b7905a, k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k07b7905a__nm_init)) }

fn k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k5aa1b706__nm_init() -> Tstrata_types_Result_87e562e5 {
let mut t_0: Tstd_Option_960e8fd3;
t_0 = __nm_c1b702981a87e507f();
return Tstrata_types_Result_87e562e5 { v: Arc::new(__nm_Tstrata_types_Result_87e562e5::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k5aa1b706() -> Tstrata_types_Result_87e562e5 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k5aa1b706, k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k5aa1b706__nm_init)) }

fn k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k72ffb9c9__nm_init() -> Tstrata_types_Result_cb42b998 {
let mut t_0: Tstd_Option_e029f5cd;
t_0 = __nm_c7b2276ccfbf317bf();
return Tstrata_types_Result_cb42b998 { v: Arc::new(__nm_Tstrata_types_Result_cb42b998::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k72ffb9c9() -> Tstrata_types_Result_cb42b998 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k72ffb9c9, k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k72ffb9c9__nm_init)) }

fn k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k980cf8bc__nm_init() -> Tstrata_types_Result_f07cb818 {
return Tstrata_types_Result_f07cb818 { v: Arc::new(__nm_Tstrata_types_Result_f07cb818::C1(__nm_t03a77ebbbdfa35e4())) };
}

pub fn k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k980cf8bc() -> Tstrata_types_Result_f07cb818 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k980cf8bc, k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k980cf8bc__nm_init)) }

fn k_strata_kernel_json_de_types_TimeBucket_3c4baba3_kcf4ace80__nm_init() -> Tstrata_types_Result_f07cb818 {
return Tstrata_types_Result_f07cb818 { v: Arc::new(__nm_Tstrata_types_Result_f07cb818::C1(__nm_t7dbf7130afe2cbb6())) };
}

pub fn k_strata_kernel_json_de_types_TimeBucket_3c4baba3_kcf4ace80() -> Tstrata_types_Result_f07cb818 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_TimeBucket_3c4baba3_kcf4ace80, k_strata_kernel_json_de_types_TimeBucket_3c4baba3_kcf4ace80__nm_init)) }

pub fn k_strata_kernel_json_de_types_TimeBucket_3c4baba3_o0(mut v_3: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_45844d2c {
let mut x_4: Big;
let mut t_5: Big;
let mut t_6: u8;
let mut r_10: Tstrata_types_Result_f07cb818;
let mut x_11: Tstrata_types_Result_f07cb818;
let mut r_43: Tstrata_types_Result_45844d2c;
let mut r_115: Tstrata_types_Result_45844d2c;
x_4 = __nm_bofu((((v_3.len() as u64)) as u128));
t_5 = Big::S(0i64);
t_6 = __nm_blt(t_5, x_4.clone());
if (t_6) != 0 {
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: Tstrata_types_Json;
t_7 = Big::S(0i64);
t_8 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_7.clone(), Big::S(0i64))) | (__nm_ble(t_8, t_7.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.TimeBucket", &*{"array: out of bounds"});
} else {
}
t_9 = v_3[__nm_ix(((__nm_btos(t_7)) as u64))].clone();
r_10 = k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7(t_9);
} else {
r_10 = k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k980cf8bc();
}
x_11 = r_10;
{ let __nm_s = x_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f07cb818::C0(__f0) => {
let mut v_12: Tstrata_types_TimeBucketUnit;
let mut t_13: Big;
let mut t_14: u8;
let mut r_19: Tstrata_types_Result_87e562e5;
let mut x_20: Tstrata_types_Result_87e562e5;
let mut r_41: Tstrata_types_Result_45844d2c;
v_12 = __f0;
t_13 = Big::S(1i64);
t_14 = __nm_blt(t_13, x_4.clone());
if (t_14) != 0 {
let mut t_15: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_4dad7280>;
let mut t_16: Big;
let mut t_17: Big;
let mut t_18: Tstrata_types_Json;
t_15 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_4dad7280 { k_strata_kernel_json_de_i64_43d11b9f(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_4dad7280>) };
t_16 = Big::S(1i64);
t_17 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_16.clone(), Big::S(0i64))) | (__nm_ble(t_17, t_16.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.TimeBucket", &*{"array: out of bounds"});
} else {
}
t_18 = v_3[__nm_ix(((__nm_btos(t_16)) as u64))].clone();
r_19 = k_strata_kernel_json_de_option_02f3f951_u(t_15, t_18);
} else {
r_19 = k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k5aa1b706();
}
x_20 = r_19;
{ let __nm_s = x_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_87e562e5::C0(__f0) => {
let mut v_21: Tstd_Option_960e8fd3;
let mut t_22: Big;
let mut t_23: u8;
let mut r_28: Tstrata_types_Result_cb42b998;
let mut x_29: Tstrata_types_Result_cb42b998;
let mut r_39: Tstrata_types_Result_45844d2c;
v_21 = __f0;
t_22 = Big::S(2i64);
t_23 = __nm_blt(t_22, x_4.clone());
if (t_23) != 0 {
let mut t_24: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_248e2173>;
let mut t_25: Big;
let mut t_26: Big;
let mut t_27: Tstrata_types_Json;
t_24 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_248e2173 { k_strata_kernel_json_de_u32_8630af84(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_248e2173>) };
t_25 = Big::S(2i64);
t_26 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_25.clone(), Big::S(0i64))) | (__nm_ble(t_26, t_25.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.TimeBucket", &*{"array: out of bounds"});
} else {
}
t_27 = {v_3}[__nm_ix(((__nm_btos(t_25)) as u64))].clone();
r_28 = k_strata_kernel_json_de_option_8dbdf0f4_u(t_24, t_27);
} else {
r_28 = k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k72ffb9c9();
}
x_29 = r_28;
{ let __nm_s = x_29;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cb42b998::C0(__f0) => {
let mut v_30: Tstd_Option_e029f5cd;
let mut t_31: Big;
let mut t_32: u8;
let mut r_37: Tstrata_types_Result_45844d2c;
v_30 = __f0;
t_31 = Big::S(3i64);
t_32 = __nm_blt(t_31, x_4.clone());
if (t_32) != 0 {
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
t_33 = __nm_bdec(x_4);
t_34 = __nm_cat(__nm_t48d9220caae0810f(), &*{t_33});
t_35 = __nm_cat(t_34, &*{", expected fewer elements in array"});
r_37 = Tstrata_types_Result_45844d2c { v: Arc::new(__nm_Tstrata_types_Result_45844d2c::C1(t_35)) };
} else {
let mut t_36: Tstrata_types_TimeBucket;
t_36 = Tstrata_types_TimeBucket { f_0: v_12, f_1: v_21, f_2: v_30 };
r_37 = Tstrata_types_Result_45844d2c { v: Arc::new(__nm_Tstrata_types_Result_45844d2c::C0(t_36)) };
}
r_39 = r_37;
}
__nm_Tstrata_types_Result_cb42b998::C1(__f0) => {
let mut v_38: Arc<String>;
v_38 = __f0;
r_39 = Tstrata_types_Result_45844d2c { v: Arc::new(__nm_Tstrata_types_Result_45844d2c::C1(v_38)) };
}
_ => {
__nm_trap();
}
}
}
r_41 = r_39;
}
__nm_Tstrata_types_Result_87e562e5::C1(__f0) => {
let mut v_40: Arc<String>;
v_40 = __f0;
r_41 = Tstrata_types_Result_45844d2c { v: Arc::new(__nm_Tstrata_types_Result_45844d2c::C1(v_40)) };
}
_ => {
__nm_trap();
}
}
}
r_43 = r_41;
}
__nm_Tstrata_types_Result_f07cb818::C1(__f0) => {
let mut v_42: Arc<String>;
v_42 = __f0;
r_43 = Tstrata_types_Result_45844d2c { v: Arc::new(__nm_Tstrata_types_Result_45844d2c::C1(v_42)) };
}
_ => {
__nm_trap();
}
}
}
r_115 = r_43;
return r_115;
}

pub fn k_strata_kernel_json_de_types_TimeBucket_3c4baba3_o1(mut v_44: Tstd_Map_3e2222ea) -> Tstrata_types_Result_45844d2c {
let mut t_45: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_46: Tstd_Option_3ee93bd4;
let mut r_49: Tstd_Option_7abba205;
let mut x_50: Tstd_Option_7abba205;
let mut t_51: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_52: Tstd_Option_3ee93bd4;
let mut r_56: Tstd_Option_91fae558;
let mut x_57: Tstd_Option_91fae558;
let mut t_58: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_59: Tstd_Option_3ee93bd4;
let mut r_63: Tstd_Option_78d0d399;
let mut x_64: Tstd_Option_78d0d399;
let mut x_65: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_71: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_72: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_78: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_79: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_85: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_86: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_87: Tstd_Option_28373926;
let mut t_88: Tstd_Option_28373926;
let mut t_90: u64;
let mut t_91: u64;
let mut r_114: Tstrata_types_Result_45844d2c;
let mut r_115: Tstrata_types_Result_45844d2c;
t_45 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_46 = k_std_map_get_a108ffd7_u(t_45, v_44.clone(), __nm_tdf174922d38a9e92());
{ let __nm_s = t_46;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_49 = __nm_c15f72c34ad4b2363();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_47: Tstrata_types_Json;
let mut t_48: Tstrata_types_Result_f07cb818;
v_47 = __f0;
t_48 = k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7(v_47);
r_49 = Tstd_Option_7abba205 { v: Arc::new(__nm_Tstd_Option_7abba205::C1(t_48)) };
}
_ => {
__nm_trap();
}
}
}
x_50 = r_49;
t_51 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_52 = k_std_map_get_a108ffd7_u(t_51, v_44.clone(), __nm_t5d21cebdbe23a6c0());
{ let __nm_s = t_52;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_56 = __nm_cf754774797bb76dc();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_53: Tstrata_types_Json;
let mut t_54: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_4dad7280>;
let mut t_55: Tstrata_types_Result_87e562e5;
v_53 = __f0;
t_54 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_4dad7280 { k_strata_kernel_json_de_i64_43d11b9f(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_4dad7280>) };
t_55 = k_strata_kernel_json_de_option_02f3f951_u(t_54, v_53);
r_56 = Tstd_Option_91fae558 { v: Arc::new(__nm_Tstd_Option_91fae558::C1(t_55)) };
}
_ => {
__nm_trap();
}
}
}
x_57 = r_56;
t_58 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_59 = k_std_map_get_a108ffd7_u(t_58, v_44, __nm_t876b87e14d052edf());
{ let __nm_s = t_59;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_63 = __nm_ce7554af0ee394747();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_60: Tstrata_types_Json;
let mut t_61: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_248e2173>;
let mut t_62: Tstrata_types_Result_cb42b998;
v_60 = __f0;
t_61 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_248e2173 { k_strata_kernel_json_de_u32_8630af84(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_248e2173>) };
t_62 = k_strata_kernel_json_de_option_8dbdf0f4_u(t_61, v_60);
r_63 = Tstd_Option_78d0d399 { v: Arc::new(__nm_Tstd_Option_78d0d399::C1(t_62)) };
}
_ => {
__nm_trap();
}
}
}
x_64 = r_63;
x_65 = k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k07b7905a();
{ let __nm_s = x_50.clone();
match &*__nm_s.v {
__nm_Tstd_Option_7abba205::C0 => {
r_71 = x_65;
}
__nm_Tstd_Option_7abba205::C1(__f0) => {
let mut v_66: Tstrata_types_Result_f07cb818;
let mut r_70: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_66 = __f0.clone();
{ let __nm_s = v_66;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f07cb818::C0(__f0) => {
r_70 = x_65;
}
__nm_Tstrata_types_Result_f07cb818::C1(__f0) => {
let mut v_68: Arc<String>;
let mut t_69: Tstd_Tuple2_c93ae201;
v_68 = __f0;
t_69 = Tstd_Tuple2_c93ae201 { f_0: __nm_tdf174922d38a9e92(), f_1: v_68 };
r_70 = { let mut __t = x_65; let __v = t_69; __nm_push("strata.kernel.json.de.types.TimeBucket", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_71 = r_70;
}
_ => {
__nm_trap();
}
}
}
x_72 = r_71;
{ let __nm_s = x_57.clone();
match &*__nm_s.v {
__nm_Tstd_Option_91fae558::C0 => {
r_78 = x_72;
}
__nm_Tstd_Option_91fae558::C1(__f0) => {
let mut v_73: Tstrata_types_Result_87e562e5;
let mut r_77: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_73 = __f0.clone();
{ let __nm_s = v_73;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_87e562e5::C0(__f0) => {
r_77 = x_72;
}
__nm_Tstrata_types_Result_87e562e5::C1(__f0) => {
let mut v_75: Arc<String>;
let mut t_76: Tstd_Tuple2_c93ae201;
v_75 = __f0;
t_76 = Tstd_Tuple2_c93ae201 { f_0: __nm_t5d21cebdbe23a6c0(), f_1: v_75 };
r_77 = { let mut __t = x_72; let __v = t_76; __nm_push("strata.kernel.json.de.types.TimeBucket", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_78 = r_77;
}
_ => {
__nm_trap();
}
}
}
x_79 = r_78;
{ let __nm_s = x_64.clone();
match &*__nm_s.v {
__nm_Tstd_Option_78d0d399::C0 => {
r_85 = x_79;
}
__nm_Tstd_Option_78d0d399::C1(__f0) => {
let mut v_80: Tstrata_types_Result_cb42b998;
let mut r_84: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_80 = __f0.clone();
{ let __nm_s = v_80;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cb42b998::C0(__f0) => {
r_84 = x_79;
}
__nm_Tstrata_types_Result_cb42b998::C1(__f0) => {
let mut v_82: Arc<String>;
let mut t_83: Tstd_Tuple2_c93ae201;
v_82 = __f0;
t_83 = Tstd_Tuple2_c93ae201 { f_0: __nm_t876b87e14d052edf(), f_1: v_82 };
r_84 = { let mut __t = x_79; let __v = t_83; __nm_push("strata.kernel.json.de.types.TimeBucket", &mut __t, __v); __t };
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
t_87 = __nm_c144fb41293019ffb();
t_88 = t_87;
t_90 = 0u64;
t_91 = (x_86.len() as u64);
'l_L_92: loop {
__nm_tick("strata.kernel.json.de.types.TimeBucket");
let mut t_89: Tstd_Tuple2_c93ae201;
let mut r_96: Tstd_Option_28373926;
if ((((t_90) >= (t_91)) as u8)) != 0 {
break 'l_L_92;
} else {
}
t_89 = x_86[__nm_ix(t_90)].clone();
{ let __nm_s = t_88.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_96 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_89)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_93: Tstd_Tuple2_c93ae201;
let mut t_94: u8;
let mut r_95: Tstd_Option_28373926;
v_93 = __f0.clone();
t_94 = __nm_slt(&*{t_89.f_0.as_str()}, &*{v_93.f_0});
if (t_94) != 0 {
r_95 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_89)) };
} else {
r_95 = t_88;
}
r_96 = r_95;
}
_ => {
__nm_trap();
}
}
}
t_88 = r_96;
t_90 = (t_90).wrapping_add(1u64);
}
{ let __nm_s = t_88;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_98: Tstrata_types_Result_f07cb818;
let mut r_112: Tstrata_types_Result_45844d2c;
{ let __nm_s = x_50;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7abba205::C0 => {
r_98 = k_strata_kernel_json_de_types_TimeBucket_3c4baba3_kcf4ace80();
}
__nm_Tstd_Option_7abba205::C1(__f0) => {
let mut v_97: Tstrata_types_Result_f07cb818;
v_97 = __f0;
r_98 = v_97;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_98;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f07cb818::C0(__f0) => {
let mut v_99: Tstrata_types_TimeBucketUnit;
let mut r_101: Tstrata_types_Result_87e562e5;
let mut r_110: Tstrata_types_Result_45844d2c;
v_99 = __f0;
{ let __nm_s = x_57;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_91fae558::C0 => {
r_101 = k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k5aa1b706();
}
__nm_Tstd_Option_91fae558::C1(__f0) => {
let mut v_100: Tstrata_types_Result_87e562e5;
v_100 = __f0;
r_101 = v_100;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_101;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_87e562e5::C0(__f0) => {
let mut v_102: Tstd_Option_960e8fd3;
let mut r_104: Tstrata_types_Result_cb42b998;
let mut r_108: Tstrata_types_Result_45844d2c;
v_102 = __f0;
{ let __nm_s = x_64;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_78d0d399::C0 => {
r_104 = k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k72ffb9c9();
}
__nm_Tstd_Option_78d0d399::C1(__f0) => {
let mut v_103: Tstrata_types_Result_cb42b998;
v_103 = __f0;
r_104 = v_103;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_104;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_cb42b998::C0(__f0) => {
let mut v_105: Tstd_Option_e029f5cd;
let mut t_106: Tstrata_types_TimeBucket;
v_105 = __f0;
t_106 = Tstrata_types_TimeBucket { f_0: v_99, f_1: v_102, f_2: v_105 };
r_108 = Tstrata_types_Result_45844d2c { v: Arc::new(__nm_Tstrata_types_Result_45844d2c::C0(t_106)) };
}
__nm_Tstrata_types_Result_cb42b998::C1(__f0) => {
let mut v_107: Arc<String>;
v_107 = __f0;
r_108 = Tstrata_types_Result_45844d2c { v: Arc::new(__nm_Tstrata_types_Result_45844d2c::C1(v_107)) };
}
_ => {
__nm_trap();
}
}
}
r_110 = r_108;
}
__nm_Tstrata_types_Result_87e562e5::C1(__f0) => {
let mut v_109: Arc<String>;
v_109 = __f0;
r_110 = Tstrata_types_Result_45844d2c { v: Arc::new(__nm_Tstrata_types_Result_45844d2c::C1(v_109)) };
}
_ => {
__nm_trap();
}
}
}
r_112 = r_110;
}
__nm_Tstrata_types_Result_f07cb818::C1(__f0) => {
let mut v_111: Arc<String>;
v_111 = __f0;
r_112 = Tstrata_types_Result_45844d2c { v: Arc::new(__nm_Tstrata_types_Result_45844d2c::C1(v_111)) };
}
_ => {
__nm_trap();
}
}
}
r_114 = r_112;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_113: Tstd_Tuple2_c93ae201;
v_113 = __f0;
r_114 = Tstrata_types_Result_45844d2c { v: Arc::new(__nm_Tstrata_types_Result_45844d2c::C1(v_113.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_115 = r_114;
return r_115;
}

pub fn k_strata_kernel_json_de_types_TreeDef_c0077f48(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_f2ce7847 {
let mut r_111: Tstrata_types_Result_f2ce7847;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_3: Arc<Vec<Tstrata_types_Json>>;
v_3 = __f0.clone();
r_111 = k_strata_kernel_json_de_types_TreeDef_c0077f48_o0(v_3);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_42: Tstd_Map_3e2222ea;
v_42 = __f0.clone();
r_111 = k_strata_kernel_json_de_types_TreeDef_c0077f48_o1(v_42);
}
_ => {
r_111 = k_strata_kernel_json_de_invalid_def0188d_u(a0, __nm_tfc85e684736b46aa());
}
}
}
return r_111;
}

fn k_strata_kernel_json_de_types_TreeDef_c0077f48_k2dded1b6__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(__nm_t14bf1e3e4ed2be81())) };
}

pub fn k_strata_kernel_json_de_types_TreeDef_c0077f48_k2dded1b6() -> Tstrata_types_Result_bf59562b { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_TreeDef_c0077f48_k2dded1b6, k_strata_kernel_json_de_types_TreeDef_c0077f48_k2dded1b6__nm_init)) }

fn k_strata_kernel_json_de_types_TreeDef_c0077f48_k419c0833__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_TreeDef_c0077f48_k419c0833() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_TreeDef_c0077f48_k419c0833, k_strata_kernel_json_de_types_TreeDef_c0077f48_k419c0833__nm_init)) }

fn k_strata_kernel_json_de_types_TreeDef_c0077f48_k8e5bd7b6__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(__nm_t296251c7ca48ed74())) };
}

pub fn k_strata_kernel_json_de_types_TreeDef_c0077f48_k8e5bd7b6() -> Tstrata_types_Result_bf59562b { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_TreeDef_c0077f48_k8e5bd7b6, k_strata_kernel_json_de_types_TreeDef_c0077f48_k8e5bd7b6__nm_init)) }

fn k_strata_kernel_json_de_types_TreeDef_c0077f48_kaf433a2b__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(__nm_tc2e7201d1774c977())) };
}

pub fn k_strata_kernel_json_de_types_TreeDef_c0077f48_kaf433a2b() -> Tstrata_types_Result_bf59562b { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_TreeDef_c0077f48_kaf433a2b, k_strata_kernel_json_de_types_TreeDef_c0077f48_kaf433a2b__nm_init)) }

fn k_strata_kernel_json_de_types_TreeDef_c0077f48_kb5db17e0__nm_init() -> Tstrata_types_Result_248e2173 {
return Tstrata_types_Result_248e2173 { v: Arc::new(__nm_Tstrata_types_Result_248e2173::C1(__nm_t8ca0c0fe8aa8c5e2())) };
}

pub fn k_strata_kernel_json_de_types_TreeDef_c0077f48_kb5db17e0() -> Tstrata_types_Result_248e2173 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_TreeDef_c0077f48_kb5db17e0, k_strata_kernel_json_de_types_TreeDef_c0077f48_kb5db17e0__nm_init)) }

fn k_strata_kernel_json_de_types_TreeDef_c0077f48_kd66acae3__nm_init() -> Tstrata_types_Result_248e2173 {
return Tstrata_types_Result_248e2173 { v: Arc::new(__nm_Tstrata_types_Result_248e2173::C1(__nm_tfc254c874bc77c8c())) };
}

pub fn k_strata_kernel_json_de_types_TreeDef_c0077f48_kd66acae3() -> Tstrata_types_Result_248e2173 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_TreeDef_c0077f48_kd66acae3, k_strata_kernel_json_de_types_TreeDef_c0077f48_kd66acae3__nm_init)) }

fn k_strata_kernel_json_de_types_TreeDef_c0077f48_kdf16d699__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(__nm_t697648e1e5a3e1cb())) };
}

pub fn k_strata_kernel_json_de_types_TreeDef_c0077f48_kdf16d699() -> Tstrata_types_Result_bf59562b { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_TreeDef_c0077f48_kdf16d699, k_strata_kernel_json_de_types_TreeDef_c0077f48_kdf16d699__nm_init)) }

pub fn k_strata_kernel_json_de_types_TreeDef_c0077f48_o0(mut v_3: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_f2ce7847 {
let mut x_4: Big;
let mut t_5: Big;
let mut t_6: u8;
let mut r_10: Tstrata_types_Result_bf59562b;
let mut x_11: Tstrata_types_Result_bf59562b;
let mut r_41: Tstrata_types_Result_f2ce7847;
let mut r_111: Tstrata_types_Result_f2ce7847;
x_4 = __nm_bofu((((v_3.len() as u64)) as u128));
t_5 = Big::S(0i64);
t_6 = __nm_blt(t_5, x_4.clone());
if (t_6) != 0 {
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: Tstrata_types_Json;
t_7 = Big::S(0i64);
t_8 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_7.clone(), Big::S(0i64))) | (__nm_ble(t_8, t_7.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.TreeDef", &*{"array: out of bounds"});
} else {
}
t_9 = v_3[__nm_ix(((__nm_btos(t_7)) as u64))].clone();
r_10 = k_strata_kernel_json_de_str_172dcb3a(t_9);
} else {
r_10 = k_strata_kernel_json_de_types_TreeDef_c0077f48_kaf433a2b();
}
x_11 = r_10;
{ let __nm_s = x_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_12: Arc<String>;
let mut t_13: Big;
let mut t_14: u8;
let mut r_18: Tstrata_types_Result_bf59562b;
let mut x_19: Tstrata_types_Result_bf59562b;
let mut r_39: Tstrata_types_Result_f2ce7847;
v_12 = __f0;
t_13 = Big::S(1i64);
t_14 = __nm_blt(t_13, x_4.clone());
if (t_14) != 0 {
let mut t_15: Big;
let mut t_16: Big;
let mut t_17: Tstrata_types_Json;
t_15 = Big::S(1i64);
t_16 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_15.clone(), Big::S(0i64))) | (__nm_ble(t_16, t_15.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.TreeDef", &*{"array: out of bounds"});
} else {
}
t_17 = v_3[__nm_ix(((__nm_btos(t_15)) as u64))].clone();
r_18 = k_strata_kernel_json_de_str_172dcb3a(t_17);
} else {
r_18 = k_strata_kernel_json_de_types_TreeDef_c0077f48_k2dded1b6();
}
x_19 = r_18;
{ let __nm_s = x_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_20: Arc<String>;
let mut t_21: Big;
let mut t_22: u8;
let mut r_26: Tstrata_types_Result_248e2173;
let mut x_27: Tstrata_types_Result_248e2173;
let mut r_37: Tstrata_types_Result_f2ce7847;
v_20 = __f0;
t_21 = Big::S(2i64);
t_22 = __nm_blt(t_21, x_4.clone());
if (t_22) != 0 {
let mut t_23: Big;
let mut t_24: Big;
let mut t_25: Tstrata_types_Json;
t_23 = Big::S(2i64);
t_24 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_23.clone(), Big::S(0i64))) | (__nm_ble(t_24, t_23.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.TreeDef", &*{"array: out of bounds"});
} else {
}
t_25 = {v_3}[__nm_ix(((__nm_btos(t_23)) as u64))].clone();
r_26 = k_strata_kernel_json_de_u32_8630af84(t_25);
} else {
r_26 = k_strata_kernel_json_de_types_TreeDef_c0077f48_kd66acae3();
}
x_27 = r_26;
{ let __nm_s = x_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_248e2173::C0(__f0) => {
let mut v_28: u32;
let mut t_29: Big;
let mut t_30: u8;
let mut r_35: Tstrata_types_Result_f2ce7847;
v_28 = __f0;
t_29 = Big::S(3i64);
t_30 = __nm_blt(t_29, x_4.clone());
if (t_30) != 0 {
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
t_31 = __nm_bdec(x_4);
t_32 = __nm_cat(__nm_t48d9220caae0810f(), &*{t_31});
t_33 = __nm_cat(t_32, &*{", expected fewer elements in array"});
r_35 = Tstrata_types_Result_f2ce7847 { v: Arc::new(__nm_Tstrata_types_Result_f2ce7847::C1(t_33)) };
} else {
let mut t_34: Tstrata_types_TreeDef;
t_34 = Tstrata_types_TreeDef { f_0: v_12, f_1: v_20, f_2: v_28 };
r_35 = Tstrata_types_Result_f2ce7847 { v: Arc::new(__nm_Tstrata_types_Result_f2ce7847::C0(t_34)) };
}
r_37 = r_35;
}
__nm_Tstrata_types_Result_248e2173::C1(__f0) => {
let mut v_36: Arc<String>;
v_36 = __f0;
r_37 = Tstrata_types_Result_f2ce7847 { v: Arc::new(__nm_Tstrata_types_Result_f2ce7847::C1(v_36)) };
}
_ => {
__nm_trap();
}
}
}
r_39 = r_37;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_38: Arc<String>;
v_38 = __f0;
r_39 = Tstrata_types_Result_f2ce7847 { v: Arc::new(__nm_Tstrata_types_Result_f2ce7847::C1(v_38)) };
}
_ => {
__nm_trap();
}
}
}
r_41 = r_39;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_40: Arc<String>;
v_40 = __f0;
r_41 = Tstrata_types_Result_f2ce7847 { v: Arc::new(__nm_Tstrata_types_Result_f2ce7847::C1(v_40)) };
}
_ => {
__nm_trap();
}
}
}
r_111 = r_41;
return r_111;
}

pub fn k_strata_kernel_json_de_types_TreeDef_c0077f48_o1(mut v_42: Tstd_Map_3e2222ea) -> Tstrata_types_Result_f2ce7847 {
let mut t_43: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_44: Tstd_Option_3ee93bd4;
let mut r_47: Tstd_Option_f2e77094;
let mut x_48: Tstd_Option_f2e77094;
let mut t_49: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_50: Tstd_Option_3ee93bd4;
let mut r_53: Tstd_Option_f2e77094;
let mut x_54: Tstd_Option_f2e77094;
let mut t_55: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_56: Tstd_Option_3ee93bd4;
let mut r_59: Tstd_Option_9b2c1158;
let mut x_60: Tstd_Option_9b2c1158;
let mut x_61: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_67: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_68: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_74: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_75: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_81: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_82: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_83: Tstd_Option_28373926;
let mut t_84: Tstd_Option_28373926;
let mut t_86: u64;
let mut t_87: u64;
let mut r_110: Tstrata_types_Result_f2ce7847;
let mut r_111: Tstrata_types_Result_f2ce7847;
t_43 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_44 = k_std_map_get_a108ffd7_u(t_43, v_42.clone(), __nm_t68acc07d2c857dfe());
{ let __nm_s = t_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_47 = __nm_c148df0f59dc6190c();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_45: Tstrata_types_Json;
let mut t_46: Tstrata_types_Result_bf59562b;
v_45 = __f0;
t_46 = k_strata_kernel_json_de_str_172dcb3a(v_45);
r_47 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_46)) };
}
_ => {
__nm_trap();
}
}
}
x_48 = r_47;
t_49 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_50 = k_std_map_get_a108ffd7_u(t_49, v_42.clone(), __nm_tf2d37bab0f25f355());
{ let __nm_s = t_50;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_53 = __nm_c148df0f59dc6190c();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_51: Tstrata_types_Json;
let mut t_52: Tstrata_types_Result_bf59562b;
v_51 = __f0;
t_52 = k_strata_kernel_json_de_str_172dcb3a(v_51);
r_53 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_52)) };
}
_ => {
__nm_trap();
}
}
}
x_54 = r_53;
t_55 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_56 = k_std_map_get_a108ffd7_u(t_55, v_42, __nm_te3b982020e420230());
{ let __nm_s = t_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_59 = __nm_c4ddfc779afd4e3d6();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_57: Tstrata_types_Json;
let mut t_58: Tstrata_types_Result_248e2173;
v_57 = __f0;
t_58 = k_strata_kernel_json_de_u32_8630af84(v_57);
r_59 = Tstd_Option_9b2c1158 { v: Arc::new(__nm_Tstd_Option_9b2c1158::C1(t_58)) };
}
_ => {
__nm_trap();
}
}
}
x_60 = r_59;
x_61 = k_strata_kernel_json_de_types_TreeDef_c0077f48_k419c0833();
{ let __nm_s = x_48.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_67 = x_61;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_62: Tstrata_types_Result_bf59562b;
let mut r_66: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_62 = __f0.clone();
{ let __nm_s = v_62;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_66 = x_61;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_64: Arc<String>;
let mut t_65: Tstd_Tuple2_c93ae201;
v_64 = __f0;
t_65 = Tstd_Tuple2_c93ae201 { f_0: __nm_t68acc07d2c857dfe(), f_1: v_64 };
r_66 = { let mut __t = x_61; let __v = t_65; __nm_push("strata.kernel.json.de.types.TreeDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_67 = r_66;
}
_ => {
__nm_trap();
}
}
}
x_68 = r_67;
{ let __nm_s = x_54.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_74 = x_68;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_69: Tstrata_types_Result_bf59562b;
let mut r_73: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_69 = __f0.clone();
{ let __nm_s = v_69;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_73 = x_68;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_71: Arc<String>;
let mut t_72: Tstd_Tuple2_c93ae201;
v_71 = __f0;
t_72 = Tstd_Tuple2_c93ae201 { f_0: __nm_tf2d37bab0f25f355(), f_1: v_71 };
r_73 = { let mut __t = x_68; let __v = t_72; __nm_push("strata.kernel.json.de.types.TreeDef", &mut __t, __v); __t };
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
{ let __nm_s = x_60.clone();
match &*__nm_s.v {
__nm_Tstd_Option_9b2c1158::C0 => {
r_81 = x_75;
}
__nm_Tstd_Option_9b2c1158::C1(__f0) => {
let mut v_76: Tstrata_types_Result_248e2173;
let mut r_80: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_76 = __f0.clone();
{ let __nm_s = v_76;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_248e2173::C0(__f0) => {
r_80 = x_75;
}
__nm_Tstrata_types_Result_248e2173::C1(__f0) => {
let mut v_78: Arc<String>;
let mut t_79: Tstd_Tuple2_c93ae201;
v_78 = __f0;
t_79 = Tstd_Tuple2_c93ae201 { f_0: __nm_te3b982020e420230(), f_1: v_78 };
r_80 = { let mut __t = x_75; let __v = t_79; __nm_push("strata.kernel.json.de.types.TreeDef", &mut __t, __v); __t };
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
t_83 = __nm_c144fb41293019ffb();
t_84 = t_83;
t_86 = 0u64;
t_87 = (x_82.len() as u64);
'l_L_88: loop {
__nm_tick("strata.kernel.json.de.types.TreeDef");
let mut t_85: Tstd_Tuple2_c93ae201;
let mut r_92: Tstd_Option_28373926;
if ((((t_86) >= (t_87)) as u8)) != 0 {
break 'l_L_88;
} else {
}
t_85 = x_82[__nm_ix(t_86)].clone();
{ let __nm_s = t_84.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_92 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_85)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_89: Tstd_Tuple2_c93ae201;
let mut t_90: u8;
let mut r_91: Tstd_Option_28373926;
v_89 = __f0.clone();
t_90 = __nm_slt(&*{t_85.f_0.as_str()}, &*{v_89.f_0});
if (t_90) != 0 {
r_91 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_85)) };
} else {
r_91 = t_84;
}
r_92 = r_91;
}
_ => {
__nm_trap();
}
}
}
t_84 = r_92;
t_86 = (t_86).wrapping_add(1u64);
}
{ let __nm_s = t_84;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_94: Tstrata_types_Result_bf59562b;
let mut r_108: Tstrata_types_Result_f2ce7847;
{ let __nm_s = x_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_94 = k_strata_kernel_json_de_types_TreeDef_c0077f48_k8e5bd7b6();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_93: Tstrata_types_Result_bf59562b;
v_93 = __f0;
r_94 = v_93;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_94;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_95: Arc<String>;
let mut r_97: Tstrata_types_Result_bf59562b;
let mut r_106: Tstrata_types_Result_f2ce7847;
v_95 = __f0;
{ let __nm_s = x_54;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_97 = k_strata_kernel_json_de_types_TreeDef_c0077f48_kdf16d699();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_96: Tstrata_types_Result_bf59562b;
v_96 = __f0;
r_97 = v_96;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_97;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_98: Arc<String>;
let mut r_100: Tstrata_types_Result_248e2173;
let mut r_104: Tstrata_types_Result_f2ce7847;
v_98 = __f0;
{ let __nm_s = x_60;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9b2c1158::C0 => {
r_100 = k_strata_kernel_json_de_types_TreeDef_c0077f48_kb5db17e0();
}
__nm_Tstd_Option_9b2c1158::C1(__f0) => {
let mut v_99: Tstrata_types_Result_248e2173;
v_99 = __f0;
r_100 = v_99;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_100;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_248e2173::C0(__f0) => {
let mut v_101: u32;
let mut t_102: Tstrata_types_TreeDef;
v_101 = __f0;
t_102 = Tstrata_types_TreeDef { f_0: v_95, f_1: v_98, f_2: v_101 };
r_104 = Tstrata_types_Result_f2ce7847 { v: Arc::new(__nm_Tstrata_types_Result_f2ce7847::C0(t_102)) };
}
__nm_Tstrata_types_Result_248e2173::C1(__f0) => {
let mut v_103: Arc<String>;
v_103 = __f0;
r_104 = Tstrata_types_Result_f2ce7847 { v: Arc::new(__nm_Tstrata_types_Result_f2ce7847::C1(v_103)) };
}
_ => {
__nm_trap();
}
}
}
r_106 = r_104;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_105: Arc<String>;
v_105 = __f0;
r_106 = Tstrata_types_Result_f2ce7847 { v: Arc::new(__nm_Tstrata_types_Result_f2ce7847::C1(v_105)) };
}
_ => {
__nm_trap();
}
}
}
r_108 = r_106;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_107: Arc<String>;
v_107 = __f0;
r_108 = Tstrata_types_Result_f2ce7847 { v: Arc::new(__nm_Tstrata_types_Result_f2ce7847::C1(v_107)) };
}
_ => {
__nm_trap();
}
}
}
r_110 = r_108;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_109: Tstd_Tuple2_c93ae201;
v_109 = __f0;
r_110 = Tstrata_types_Result_f2ce7847 { v: Arc::new(__nm_Tstrata_types_Result_f2ce7847::C1(v_109.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_111 = r_110;
return r_111;
}

pub fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_73085862 {
let mut r_113: Tstrata_types_Result_73085862;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_3: Arc<Vec<Tstrata_types_Json>>;
v_3 = __f0.clone();
r_113 = k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_o0(v_3);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_43: Tstd_Map_3e2222ea;
v_43 = __f0.clone();
r_113 = k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_o1(v_43);
}
_ => {
r_113 = k_strata_kernel_json_de_invalid_a7e36df2_u(a0, __nm_t9a038eec1893b4f6());
}
}
}
return r_113;
}

fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k2a2c8209__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(__nm_tcd03769205513095())) };
}

pub fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k2a2c8209() -> Tstrata_types_Result_bf59562b { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k2a2c8209, k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k2a2c8209__nm_init)) }

fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k5edc9541__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k5edc9541() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k5edc9541, k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k5edc9541__nm_init)) }

fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k98b910ba__nm_init() -> Tstrata_types_Result_0b3adb3f {
return Tstrata_types_Result_0b3adb3f { v: Arc::new(__nm_Tstrata_types_Result_0b3adb3f::C1(__nm_tc7767cca0977c447())) };
}

pub fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k98b910ba() -> Tstrata_types_Result_0b3adb3f { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k98b910ba, k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k98b910ba__nm_init)) }

fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_ka0e368d6__nm_init() -> Tstrata_types_Result_45087c4d {
return Tstrata_types_Result_45087c4d { v: Arc::new(__nm_Tstrata_types_Result_45087c4d::C1(__nm_t49c81d6c346699af())) };
}

pub fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_ka0e368d6() -> Tstrata_types_Result_45087c4d { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_ka0e368d6, k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_ka0e368d6__nm_init)) }

fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kbbe387d3__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(__nm_t1b4348f92b7eb981())) };
}

pub fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kbbe387d3() -> Tstrata_types_Result_bf59562b { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kbbe387d3, k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kbbe387d3__nm_init)) }

fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kc4721c0b__nm_init() -> Tstrata_types_Result_0b3adb3f {
return Tstrata_types_Result_0b3adb3f { v: Arc::new(__nm_Tstrata_types_Result_0b3adb3f::C1(__nm_taa4cf068636c84c3())) };
}

pub fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kc4721c0b() -> Tstrata_types_Result_0b3adb3f { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kc4721c0b, k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kc4721c0b__nm_init)) }

fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kcd139ed5__nm_init() -> Tstrata_types_Result_45087c4d {
return Tstrata_types_Result_45087c4d { v: Arc::new(__nm_Tstrata_types_Result_45087c4d::C1(__nm_t6fa38287be675117())) };
}

pub fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kcd139ed5() -> Tstrata_types_Result_45087c4d { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kcd139ed5, k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kcd139ed5__nm_init)) }

pub fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_o0(mut v_3: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_73085862 {
let mut x_4: Big;
let mut t_5: Big;
let mut t_6: u8;
let mut r_10: Tstrata_types_Result_0b3adb3f;
let mut x_11: Tstrata_types_Result_0b3adb3f;
let mut r_42: Tstrata_types_Result_73085862;
let mut r_113: Tstrata_types_Result_73085862;
x_4 = __nm_bofu((((v_3.len() as u64)) as u128));
t_5 = Big::S(0i64);
t_6 = __nm_blt(t_5, x_4.clone());
if (t_6) != 0 {
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: Tstrata_types_Json;
t_7 = Big::S(0i64);
t_8 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_7.clone(), Big::S(0i64))) | (__nm_ble(t_8, t_7.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UniqueDef", &*{"array: out of bounds"});
} else {
}
t_9 = v_3[__nm_ix(((__nm_btos(t_7)) as u64))].clone();
r_10 = k_strata_kernel_json_de_types_ConstraintId_3c4020f7(t_9);
} else {
r_10 = k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kc4721c0b();
}
x_11 = r_10;
{ let __nm_s = x_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0b3adb3f::C0(__f0) => {
let mut v_12: Tstrata_types_ConstraintId;
let mut t_13: Big;
let mut t_14: u8;
let mut r_19: Tstrata_types_Result_45087c4d;
let mut x_20: Tstrata_types_Result_45087c4d;
let mut r_40: Tstrata_types_Result_73085862;
v_12 = __f0;
t_13 = Big::S(1i64);
t_14 = __nm_blt(t_13, x_4.clone());
if (t_14) != 0 {
let mut t_15: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_16: Big;
let mut t_17: Big;
let mut t_18: Tstrata_types_Json;
t_15 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_16 = Big::S(1i64);
t_17 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_16.clone(), Big::S(0i64))) | (__nm_ble(t_17, t_16.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UniqueDef", &*{"array: out of bounds"});
} else {
}
t_18 = v_3[__nm_ix(((__nm_btos(t_16)) as u64))].clone();
r_19 = k_strata_kernel_json_de_array_3951d5c8_u(t_15, t_18);
} else {
r_19 = k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kcd139ed5();
}
x_20 = r_19;
{ let __nm_s = x_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_45087c4d::C0(__f0) => {
let mut v_21: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_22: Big;
let mut t_23: u8;
let mut r_27: Tstrata_types_Result_bf59562b;
let mut x_28: Tstrata_types_Result_bf59562b;
let mut r_38: Tstrata_types_Result_73085862;
v_21 = __f0;
t_22 = Big::S(2i64);
t_23 = __nm_blt(t_22, x_4.clone());
if (t_23) != 0 {
let mut t_24: Big;
let mut t_25: Big;
let mut t_26: Tstrata_types_Json;
t_24 = Big::S(2i64);
t_25 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_24.clone(), Big::S(0i64))) | (__nm_ble(t_25, t_24.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.UniqueDef", &*{"array: out of bounds"});
} else {
}
t_26 = {v_3}[__nm_ix(((__nm_btos(t_24)) as u64))].clone();
r_27 = k_strata_kernel_json_de_str_172dcb3a(t_26);
} else {
r_27 = k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k2a2c8209();
}
x_28 = r_27;
{ let __nm_s = x_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_29: Arc<String>;
let mut t_30: Big;
let mut t_31: u8;
let mut r_36: Tstrata_types_Result_73085862;
v_29 = __f0;
t_30 = Big::S(3i64);
t_31 = __nm_blt(t_30, x_4.clone());
if (t_31) != 0 {
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
t_32 = __nm_bdec(x_4);
t_33 = __nm_cat(__nm_t48d9220caae0810f(), &*{t_32});
t_34 = __nm_cat(t_33, &*{", expected fewer elements in array"});
r_36 = Tstrata_types_Result_73085862 { v: Arc::new(__nm_Tstrata_types_Result_73085862::C1(t_34)) };
} else {
let mut t_35: Tstrata_types_UniqueDef;
t_35 = Tstrata_types_UniqueDef { f_0: v_12, f_1: v_21, f_2: v_29 };
r_36 = Tstrata_types_Result_73085862 { v: Arc::new(__nm_Tstrata_types_Result_73085862::C0(t_35)) };
}
r_38 = r_36;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_37: Arc<String>;
v_37 = __f0;
r_38 = Tstrata_types_Result_73085862 { v: Arc::new(__nm_Tstrata_types_Result_73085862::C1(v_37)) };
}
_ => {
__nm_trap();
}
}
}
r_40 = r_38;
}
__nm_Tstrata_types_Result_45087c4d::C1(__f0) => {
let mut v_39: Arc<String>;
v_39 = __f0;
r_40 = Tstrata_types_Result_73085862 { v: Arc::new(__nm_Tstrata_types_Result_73085862::C1(v_39)) };
}
_ => {
__nm_trap();
}
}
}
r_42 = r_40;
}
__nm_Tstrata_types_Result_0b3adb3f::C1(__f0) => {
let mut v_41: Arc<String>;
v_41 = __f0;
r_42 = Tstrata_types_Result_73085862 { v: Arc::new(__nm_Tstrata_types_Result_73085862::C1(v_41)) };
}
_ => {
__nm_trap();
}
}
}
r_113 = r_42;
return r_113;
}

pub fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_o1(mut v_43: Tstd_Map_3e2222ea) -> Tstrata_types_Result_73085862 {
let mut t_44: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_45: Tstd_Option_3ee93bd4;
let mut r_48: Tstd_Option_972df788;
let mut x_49: Tstd_Option_972df788;
let mut t_50: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_51: Tstd_Option_3ee93bd4;
let mut r_55: Tstd_Option_0636bcbe;
let mut x_56: Tstd_Option_0636bcbe;
let mut t_57: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_58: Tstd_Option_3ee93bd4;
let mut r_61: Tstd_Option_f2e77094;
let mut x_62: Tstd_Option_f2e77094;
let mut x_63: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_69: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_70: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_76: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_77: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_83: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_84: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_85: Tstd_Option_28373926;
let mut t_86: Tstd_Option_28373926;
let mut t_88: u64;
let mut t_89: u64;
let mut r_112: Tstrata_types_Result_73085862;
let mut r_113: Tstrata_types_Result_73085862;
t_44 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_45 = k_std_map_get_a108ffd7_u(t_44, v_43.clone(), __nm_tfde4253a55b7c4de());
{ let __nm_s = t_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_48 = __nm_c047909ac39820e66();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_46: Tstrata_types_Json;
let mut t_47: Tstrata_types_Result_0b3adb3f;
v_46 = __f0;
t_47 = k_strata_kernel_json_de_types_ConstraintId_3c4020f7(v_46);
r_48 = Tstd_Option_972df788 { v: Arc::new(__nm_Tstd_Option_972df788::C1(t_47)) };
}
_ => {
__nm_trap();
}
}
}
x_49 = r_48;
t_50 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_51 = k_std_map_get_a108ffd7_u(t_50, v_43.clone(), __nm_tfb57c70901b14bad());
{ let __nm_s = t_51;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_55 = __nm_c52c92db61504ad14();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_52: Tstrata_types_Json;
let mut t_53: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_54: Tstrata_types_Result_45087c4d;
v_52 = __f0;
t_53 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_54 = k_strata_kernel_json_de_array_3951d5c8_u(t_53, v_52);
r_55 = Tstd_Option_0636bcbe { v: Arc::new(__nm_Tstd_Option_0636bcbe::C1(t_54)) };
}
_ => {
__nm_trap();
}
}
}
x_56 = r_55;
t_57 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_58 = k_std_map_get_a108ffd7_u(t_57, v_43, __nm_tb1535ee18e138d45());
{ let __nm_s = t_58;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_61 = __nm_c148df0f59dc6190c();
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
x_63 = k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k5edc9541();
{ let __nm_s = x_49.clone();
match &*__nm_s.v {
__nm_Tstd_Option_972df788::C0 => {
r_69 = x_63;
}
__nm_Tstd_Option_972df788::C1(__f0) => {
let mut v_64: Tstrata_types_Result_0b3adb3f;
let mut r_68: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_64 = __f0.clone();
{ let __nm_s = v_64;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0b3adb3f::C0(__f0) => {
r_68 = x_63;
}
__nm_Tstrata_types_Result_0b3adb3f::C1(__f0) => {
let mut v_66: Arc<String>;
let mut t_67: Tstd_Tuple2_c93ae201;
v_66 = __f0;
t_67 = Tstd_Tuple2_c93ae201 { f_0: __nm_tfde4253a55b7c4de(), f_1: v_66 };
r_68 = { let mut __t = x_63; let __v = t_67; __nm_push("strata.kernel.json.de.types.UniqueDef", &mut __t, __v); __t };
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
{ let __nm_s = x_56.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0636bcbe::C0 => {
r_76 = x_70;
}
__nm_Tstd_Option_0636bcbe::C1(__f0) => {
let mut v_71: Tstrata_types_Result_45087c4d;
let mut r_75: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_71 = __f0.clone();
{ let __nm_s = v_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_45087c4d::C0(__f0) => {
r_75 = x_70;
}
__nm_Tstrata_types_Result_45087c4d::C1(__f0) => {
let mut v_73: Arc<String>;
let mut t_74: Tstd_Tuple2_c93ae201;
v_73 = __f0;
t_74 = Tstd_Tuple2_c93ae201 { f_0: __nm_tfb57c70901b14bad(), f_1: v_73 };
r_75 = { let mut __t = x_70; let __v = t_74; __nm_push("strata.kernel.json.de.types.UniqueDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_76 = r_75;
}
_ => {
__nm_trap();
}
}
}
x_77 = r_76;
{ let __nm_s = x_62.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_83 = x_77;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_78: Tstrata_types_Result_bf59562b;
let mut r_82: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_78 = __f0.clone();
{ let __nm_s = v_78;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_82 = x_77;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_80: Arc<String>;
let mut t_81: Tstd_Tuple2_c93ae201;
v_80 = __f0;
t_81 = Tstd_Tuple2_c93ae201 { f_0: __nm_tb1535ee18e138d45(), f_1: v_80 };
r_82 = { let mut __t = x_77; let __v = t_81; __nm_push("strata.kernel.json.de.types.UniqueDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_83 = r_82;
}
_ => {
__nm_trap();
}
}
}
x_84 = r_83;
t_85 = __nm_c144fb41293019ffb();
t_86 = t_85;
t_88 = 0u64;
t_89 = (x_84.len() as u64);
'l_L_90: loop {
__nm_tick("strata.kernel.json.de.types.UniqueDef");
let mut t_87: Tstd_Tuple2_c93ae201;
let mut r_94: Tstd_Option_28373926;
if ((((t_88) >= (t_89)) as u8)) != 0 {
break 'l_L_90;
} else {
}
t_87 = x_84[__nm_ix(t_88)].clone();
{ let __nm_s = t_86.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_94 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_87)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_91: Tstd_Tuple2_c93ae201;
let mut t_92: u8;
let mut r_93: Tstd_Option_28373926;
v_91 = __f0.clone();
t_92 = __nm_slt(&*{t_87.f_0.as_str()}, &*{v_91.f_0});
if (t_92) != 0 {
r_93 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_87)) };
} else {
r_93 = t_86;
}
r_94 = r_93;
}
_ => {
__nm_trap();
}
}
}
t_86 = r_94;
t_88 = (t_88).wrapping_add(1u64);
}
{ let __nm_s = t_86;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_96: Tstrata_types_Result_0b3adb3f;
let mut r_110: Tstrata_types_Result_73085862;
{ let __nm_s = x_49;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_972df788::C0 => {
r_96 = k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k98b910ba();
}
__nm_Tstd_Option_972df788::C1(__f0) => {
let mut v_95: Tstrata_types_Result_0b3adb3f;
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
__nm_Tstrata_types_Result_0b3adb3f::C0(__f0) => {
let mut v_97: Tstrata_types_ConstraintId;
let mut r_99: Tstrata_types_Result_45087c4d;
let mut r_108: Tstrata_types_Result_73085862;
v_97 = __f0;
{ let __nm_s = x_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0636bcbe::C0 => {
r_99 = k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_ka0e368d6();
}
__nm_Tstd_Option_0636bcbe::C1(__f0) => {
let mut v_98: Tstrata_types_Result_45087c4d;
v_98 = __f0;
r_99 = v_98;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_99;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_45087c4d::C0(__f0) => {
let mut v_100: Arc<Vec<Tstrata_types_FieldId>>;
let mut r_102: Tstrata_types_Result_bf59562b;
let mut r_106: Tstrata_types_Result_73085862;
v_100 = __f0;
{ let __nm_s = x_62;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_102 = k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kbbe387d3();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_101: Tstrata_types_Result_bf59562b;
v_101 = __f0;
r_102 = v_101;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_102;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_103: Arc<String>;
let mut t_104: Tstrata_types_UniqueDef;
v_103 = __f0;
t_104 = Tstrata_types_UniqueDef { f_0: v_97, f_1: v_100, f_2: v_103 };
r_106 = Tstrata_types_Result_73085862 { v: Arc::new(__nm_Tstrata_types_Result_73085862::C0(t_104)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_105: Arc<String>;
v_105 = __f0;
r_106 = Tstrata_types_Result_73085862 { v: Arc::new(__nm_Tstrata_types_Result_73085862::C1(v_105)) };
}
_ => {
__nm_trap();
}
}
}
r_108 = r_106;
}
__nm_Tstrata_types_Result_45087c4d::C1(__f0) => {
let mut v_107: Arc<String>;
v_107 = __f0;
r_108 = Tstrata_types_Result_73085862 { v: Arc::new(__nm_Tstrata_types_Result_73085862::C1(v_107)) };
}
_ => {
__nm_trap();
}
}
}
r_110 = r_108;
}
__nm_Tstrata_types_Result_0b3adb3f::C1(__f0) => {
let mut v_109: Arc<String>;
v_109 = __f0;
r_110 = Tstrata_types_Result_73085862 { v: Arc::new(__nm_Tstrata_types_Result_73085862::C1(v_109)) };
}
_ => {
__nm_trap();
}
}
}
r_112 = r_110;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_111: Tstd_Tuple2_c93ae201;
v_111 = __f0;
r_112 = Tstrata_types_Result_73085862 { v: Arc::new(__nm_Tstrata_types_Result_73085862::C1(v_111.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_113 = r_112;
return r_113;
}

pub fn k_strata_kernel_json_de_types_ViewDef_57ac0040(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_cc5ebdc6 {
let mut r_145: Tstrata_types_Result_cc5ebdc6;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_3: Arc<Vec<Tstrata_types_Json>>;
v_3 = __f0.clone();
r_145 = k_strata_kernel_json_de_types_ViewDef_57ac0040_o0(v_3);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_55: Tstd_Map_3e2222ea;
v_55 = __f0.clone();
r_145 = k_strata_kernel_json_de_types_ViewDef_57ac0040_o1(v_55);
}
_ => {
r_145 = k_strata_kernel_json_de_invalid_2451f062_u(a0, __nm_t514e1325cb377385());
}
}
}
return r_145;
}

fn k_strata_kernel_json_de_types_ViewDef_57ac0040_k80e79534__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(__nm_t48dd6552762b2e09())) };
}

pub fn k_strata_kernel_json_de_types_ViewDef_57ac0040_k80e79534() -> Tstrata_types_Result_bf59562b { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_ViewDef_57ac0040_k80e79534, k_strata_kernel_json_de_types_ViewDef_57ac0040_k80e79534__nm_init)) }

fn k_strata_kernel_json_de_types_ViewDef_57ac0040_k95dfcc7a__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(__nm_tf8ef6057990d8424())) };
}

pub fn k_strata_kernel_json_de_types_ViewDef_57ac0040_k95dfcc7a() -> Tstrata_types_Result_bf59562b { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_ViewDef_57ac0040_k95dfcc7a, k_strata_kernel_json_de_types_ViewDef_57ac0040_k95dfcc7a__nm_init)) }

fn k_strata_kernel_json_de_types_ViewDef_57ac0040_ka6b7df87__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_ViewDef_57ac0040_ka6b7df87() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_ViewDef_57ac0040_ka6b7df87, k_strata_kernel_json_de_types_ViewDef_57ac0040_ka6b7df87__nm_init)) }

fn k_strata_kernel_json_de_types_ViewDef_57ac0040_kdcca8fec__nm_init() -> Tstrata_types_Result_9fde56c7 {
return Tstrata_types_Result_9fde56c7 { v: Arc::new(__nm_Tstrata_types_Result_9fde56c7::C1(__nm_t4eec5f2afc03cc18())) };
}

pub fn k_strata_kernel_json_de_types_ViewDef_57ac0040_kdcca8fec() -> Tstrata_types_Result_9fde56c7 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_ViewDef_57ac0040_kdcca8fec, k_strata_kernel_json_de_types_ViewDef_57ac0040_kdcca8fec__nm_init)) }

fn k_strata_kernel_json_de_types_ViewDef_57ac0040_kfda52a21__nm_init() -> Tstrata_types_Result_8e211b41 {
return Tstrata_types_Result_8e211b41 { v: Arc::new(__nm_Tstrata_types_Result_8e211b41::C1(__nm_tc7767cca0977c447())) };
}

pub fn k_strata_kernel_json_de_types_ViewDef_57ac0040_kfda52a21() -> Tstrata_types_Result_8e211b41 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_ViewDef_57ac0040_kfda52a21, k_strata_kernel_json_de_types_ViewDef_57ac0040_kfda52a21__nm_init)) }

pub fn k_strata_kernel_json_de_types_ViewDef_57ac0040_o0(mut v_3: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_cc5ebdc6 {
let mut x_4: Big;
let mut t_5: Big;
let mut t_6: u8;
let mut r_10: Tstrata_types_Result_8e211b41;
let mut x_11: Tstrata_types_Result_8e211b41;
let mut r_54: Tstrata_types_Result_cc5ebdc6;
let mut r_145: Tstrata_types_Result_cc5ebdc6;
x_4 = __nm_bofu((((v_3.len() as u64)) as u128));
t_5 = Big::S(0i64);
t_6 = __nm_blt(t_5, x_4.clone());
if (t_6) != 0 {
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: Tstrata_types_Json;
t_7 = Big::S(0i64);
t_8 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_7.clone(), Big::S(0i64))) | (__nm_ble(t_8, t_7.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ViewDef", &*{"array: out of bounds"});
} else {
}
t_9 = v_3[__nm_ix(((__nm_btos(t_7)) as u64))].clone();
r_10 = k_strata_kernel_json_de_types_ViewId_13e3fb26(t_9);
} else {
r_10 = k_strata_kernel_json_de_types_ViewDef_57ac0040_kc208448a();
}
x_11 = r_10;
{ let __nm_s = x_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8e211b41::C0(__f0) => {
let mut v_12: Tstrata_types_ViewId;
let mut t_13: Big;
let mut t_14: u8;
let mut r_18: Tstrata_types_Result_bf59562b;
let mut x_19: Tstrata_types_Result_bf59562b;
let mut r_52: Tstrata_types_Result_cc5ebdc6;
v_12 = __f0;
t_13 = Big::S(1i64);
t_14 = __nm_blt(t_13, x_4.clone());
if (t_14) != 0 {
let mut t_15: Big;
let mut t_16: Big;
let mut t_17: Tstrata_types_Json;
t_15 = Big::S(1i64);
t_16 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_15.clone(), Big::S(0i64))) | (__nm_ble(t_16, t_15.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ViewDef", &*{"array: out of bounds"});
} else {
}
t_17 = v_3[__nm_ix(((__nm_btos(t_15)) as u64))].clone();
r_18 = k_strata_kernel_json_de_str_172dcb3a(t_17);
} else {
r_18 = k_strata_kernel_json_de_types_ViewDef_57ac0040_k65c8e95d();
}
x_19 = r_18;
{ let __nm_s = x_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_20: Arc<String>;
let mut t_21: Big;
let mut t_22: u8;
let mut r_26: Tstrata_types_Result_bf59562b;
let mut x_27: Tstrata_types_Result_bf59562b;
let mut r_50: Tstrata_types_Result_cc5ebdc6;
v_20 = __f0;
t_21 = Big::S(2i64);
t_22 = __nm_blt(t_21, x_4.clone());
if (t_22) != 0 {
let mut t_23: Big;
let mut t_24: Big;
let mut t_25: Tstrata_types_Json;
t_23 = Big::S(2i64);
t_24 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_23.clone(), Big::S(0i64))) | (__nm_ble(t_24, t_23.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ViewDef", &*{"array: out of bounds"});
} else {
}
t_25 = v_3[__nm_ix(((__nm_btos(t_23)) as u64))].clone();
r_26 = k_strata_kernel_json_de_str_172dcb3a(t_25);
} else {
r_26 = k_strata_kernel_json_de_types_ViewDef_57ac0040_k566d1cef();
}
x_27 = r_26;
{ let __nm_s = x_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_28: Arc<String>;
let mut t_29: Big;
let mut t_30: u8;
let mut r_37: Tstrata_types_Result_9fde56c7;
let mut x_38: Tstrata_types_Result_9fde56c7;
let mut r_48: Tstrata_types_Result_cc5ebdc6;
v_28 = __f0;
t_29 = Big::S(3i64);
t_30 = __nm_blt(t_29, x_4.clone());
if (t_30) != 0 {
let mut t_31: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_32: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>;
let mut t_33: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ef75d7ff>;
let mut t_34: Big;
let mut t_35: Big;
let mut t_36: Tstrata_types_Json;
t_31 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_32 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_key_str_3c875d3e(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) };
t_33 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_ef75d7ff { k_strata_kernel_json_de_types_ViewSection_90e174e9(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ef75d7ff>) };
t_34 = Big::S(3i64);
t_35 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_34.clone(), Big::S(0i64))) | (__nm_ble(t_35, t_34.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ViewDef", &*{"array: out of bounds"});
} else {
}
t_36 = {v_3}[__nm_ix(((__nm_btos(t_34)) as u64))].clone();
r_37 = k_strata_kernel_json_de_map_eb6f7020_u(t_31, t_32, t_33, t_36);
} else {
r_37 = k_strata_kernel_json_de_types_ViewDef_57ac0040_kea24d07b();
}
x_38 = r_37;
{ let __nm_s = x_38;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9fde56c7::C0(__f0) => {
let mut v_39: Tstd_Map_fbadeb07;
let mut t_40: Big;
let mut t_41: u8;
let mut r_46: Tstrata_types_Result_cc5ebdc6;
v_39 = __f0;
t_40 = Big::S(4i64);
t_41 = __nm_blt(t_40, x_4.clone());
if (t_41) != 0 {
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
t_42 = __nm_bdec(x_4);
t_43 = __nm_cat(__nm_t48d9220caae0810f(), &*{t_42});
t_44 = __nm_cat(t_43, &*{", expected fewer elements in array"});
r_46 = Tstrata_types_Result_cc5ebdc6 { v: Arc::new(__nm_Tstrata_types_Result_cc5ebdc6::C1(t_44)) };
} else {
let mut t_45: Tstrata_types_ViewDef;
t_45 = Tstrata_types_ViewDef { f_0: v_12, f_1: v_20, f_2: v_28, f_3: v_39 };
r_46 = Tstrata_types_Result_cc5ebdc6 { v: Arc::new(__nm_Tstrata_types_Result_cc5ebdc6::C0(t_45)) };
}
r_48 = r_46;
}
__nm_Tstrata_types_Result_9fde56c7::C1(__f0) => {
let mut v_47: Arc<String>;
v_47 = __f0;
r_48 = Tstrata_types_Result_cc5ebdc6 { v: Arc::new(__nm_Tstrata_types_Result_cc5ebdc6::C1(v_47)) };
}
_ => {
__nm_trap();
}
}
}
r_50 = r_48;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_49: Arc<String>;
v_49 = __f0;
r_50 = Tstrata_types_Result_cc5ebdc6 { v: Arc::new(__nm_Tstrata_types_Result_cc5ebdc6::C1(v_49)) };
}
_ => {
__nm_trap();
}
}
}
r_52 = r_50;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_51: Arc<String>;
v_51 = __f0;
r_52 = Tstrata_types_Result_cc5ebdc6 { v: Arc::new(__nm_Tstrata_types_Result_cc5ebdc6::C1(v_51)) };
}
_ => {
__nm_trap();
}
}
}
r_54 = r_52;
}
__nm_Tstrata_types_Result_8e211b41::C1(__f0) => {
let mut v_53: Arc<String>;
v_53 = __f0;
r_54 = Tstrata_types_Result_cc5ebdc6 { v: Arc::new(__nm_Tstrata_types_Result_cc5ebdc6::C1(v_53)) };
}
_ => {
__nm_trap();
}
}
}
r_145 = r_54;
return r_145;
}

pub fn k_strata_kernel_json_de_types_ViewDef_57ac0040_o1(mut v_55: Tstd_Map_3e2222ea) -> Tstrata_types_Result_cc5ebdc6 {
let mut t_56: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_57: Tstd_Option_3ee93bd4;
let mut r_60: Tstd_Option_734a12ff;
let mut x_61: Tstd_Option_734a12ff;
let mut t_62: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_63: Tstd_Option_3ee93bd4;
let mut r_66: Tstd_Option_f2e77094;
let mut x_67: Tstd_Option_f2e77094;
let mut t_68: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_69: Tstd_Option_3ee93bd4;
let mut r_72: Tstd_Option_f2e77094;
let mut x_73: Tstd_Option_f2e77094;
let mut t_74: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_75: Tstd_Option_3ee93bd4;
let mut r_81: Tstd_Option_be8d7282;
let mut x_82: Tstd_Option_be8d7282;
let mut x_83: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_89: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_90: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_96: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_97: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_103: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_104: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_110: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_111: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_112: Tstd_Option_28373926;
let mut t_113: Tstd_Option_28373926;
let mut t_115: u64;
let mut t_116: u64;
let mut r_144: Tstrata_types_Result_cc5ebdc6;
let mut r_145: Tstrata_types_Result_cc5ebdc6;
t_56 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_57 = k_std_map_get_a108ffd7_u(t_56, v_55.clone(), __nm_tfde4253a55b7c4de());
{ let __nm_s = t_57;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_60 = __nm_c305df01cf8036331();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_58: Tstrata_types_Json;
let mut t_59: Tstrata_types_Result_8e211b41;
v_58 = __f0;
t_59 = k_strata_kernel_json_de_types_ViewId_13e3fb26(v_58);
r_60 = Tstd_Option_734a12ff { v: Arc::new(__nm_Tstd_Option_734a12ff::C1(t_59)) };
}
_ => {
__nm_trap();
}
}
}
x_61 = r_60;
t_62 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_63 = k_std_map_get_a108ffd7_u(t_62, v_55.clone(), __nm_tad999cb3595f2e29());
{ let __nm_s = t_63;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_66 = __nm_c148df0f59dc6190c();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_64: Tstrata_types_Json;
let mut t_65: Tstrata_types_Result_bf59562b;
v_64 = __f0;
t_65 = k_strata_kernel_json_de_str_172dcb3a(v_64);
r_66 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_65)) };
}
_ => {
__nm_trap();
}
}
}
x_67 = r_66;
t_68 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_69 = k_std_map_get_a108ffd7_u(t_68, v_55.clone(), __nm_tcc65a358ebe2d6d4());
{ let __nm_s = t_69;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_72 = __nm_c148df0f59dc6190c();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_70: Tstrata_types_Json;
let mut t_71: Tstrata_types_Result_bf59562b;
v_70 = __f0;
t_71 = k_strata_kernel_json_de_str_172dcb3a(v_70);
r_72 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_71)) };
}
_ => {
__nm_trap();
}
}
}
x_73 = r_72;
t_74 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_75 = k_std_map_get_a108ffd7_u(t_74, v_55, __nm_taa009a244ca756a6());
{ let __nm_s = t_75;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_81 = __nm_c537b1476c0707198();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_76: Tstrata_types_Json;
let mut t_77: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_78: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>;
let mut t_79: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ef75d7ff>;
let mut t_80: Tstrata_types_Result_9fde56c7;
v_76 = __f0;
t_77 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_78 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_key_str_3c875d3e(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) };
t_79 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_ef75d7ff { k_strata_kernel_json_de_types_ViewSection_90e174e9(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ef75d7ff>) };
t_80 = k_strata_kernel_json_de_map_eb6f7020_u(t_77, t_78, t_79, v_76);
r_81 = Tstd_Option_be8d7282 { v: Arc::new(__nm_Tstd_Option_be8d7282::C1(t_80)) };
}
_ => {
__nm_trap();
}
}
}
x_82 = r_81;
x_83 = k_strata_kernel_json_de_types_ViewDef_57ac0040_ka6b7df87();
{ let __nm_s = x_61.clone();
match &*__nm_s.v {
__nm_Tstd_Option_734a12ff::C0 => {
r_89 = x_83;
}
__nm_Tstd_Option_734a12ff::C1(__f0) => {
let mut v_84: Tstrata_types_Result_8e211b41;
let mut r_88: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_84 = __f0.clone();
{ let __nm_s = v_84;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8e211b41::C0(__f0) => {
r_88 = x_83;
}
__nm_Tstrata_types_Result_8e211b41::C1(__f0) => {
let mut v_86: Arc<String>;
let mut t_87: Tstd_Tuple2_c93ae201;
v_86 = __f0;
t_87 = Tstd_Tuple2_c93ae201 { f_0: __nm_tfde4253a55b7c4de(), f_1: v_86 };
r_88 = { let mut __t = x_83; let __v = t_87; __nm_push("strata.kernel.json.de.types.ViewDef", &mut __t, __v); __t };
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
{ let __nm_s = x_67.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_96 = x_90;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_91: Tstrata_types_Result_bf59562b;
let mut r_95: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_91 = __f0.clone();
{ let __nm_s = v_91;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_95 = x_90;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_93: Arc<String>;
let mut t_94: Tstd_Tuple2_c93ae201;
v_93 = __f0;
t_94 = Tstd_Tuple2_c93ae201 { f_0: __nm_tad999cb3595f2e29(), f_1: v_93 };
r_95 = { let mut __t = x_90; let __v = t_94; __nm_push("strata.kernel.json.de.types.ViewDef", &mut __t, __v); __t };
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
__nm_Tstd_Option_f2e77094::C0 => {
r_103 = x_97;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_98: Tstrata_types_Result_bf59562b;
let mut r_102: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_98 = __f0.clone();
{ let __nm_s = v_98;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_102 = x_97;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_100: Arc<String>;
let mut t_101: Tstd_Tuple2_c93ae201;
v_100 = __f0;
t_101 = Tstd_Tuple2_c93ae201 { f_0: __nm_tcc65a358ebe2d6d4(), f_1: v_100 };
r_102 = { let mut __t = x_97; let __v = t_101; __nm_push("strata.kernel.json.de.types.ViewDef", &mut __t, __v); __t };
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
{ let __nm_s = x_82.clone();
match &*__nm_s.v {
__nm_Tstd_Option_be8d7282::C0 => {
r_110 = x_104;
}
__nm_Tstd_Option_be8d7282::C1(__f0) => {
let mut v_105: Tstrata_types_Result_9fde56c7;
let mut r_109: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_105 = __f0.clone();
{ let __nm_s = v_105;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9fde56c7::C0(__f0) => {
r_109 = x_104;
}
__nm_Tstrata_types_Result_9fde56c7::C1(__f0) => {
let mut v_107: Arc<String>;
let mut t_108: Tstd_Tuple2_c93ae201;
v_107 = __f0;
t_108 = Tstd_Tuple2_c93ae201 { f_0: __nm_taa009a244ca756a6(), f_1: v_107 };
r_109 = { let mut __t = x_104; let __v = t_108; __nm_push("strata.kernel.json.de.types.ViewDef", &mut __t, __v); __t };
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
t_112 = __nm_c144fb41293019ffb();
t_113 = t_112;
t_115 = 0u64;
t_116 = (x_111.len() as u64);
'l_L_117: loop {
__nm_tick("strata.kernel.json.de.types.ViewDef");
let mut t_114: Tstd_Tuple2_c93ae201;
let mut r_121: Tstd_Option_28373926;
if ((((t_115) >= (t_116)) as u8)) != 0 {
break 'l_L_117;
} else {
}
t_114 = x_111[__nm_ix(t_115)].clone();
{ let __nm_s = t_113.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_121 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_114)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_118: Tstd_Tuple2_c93ae201;
let mut t_119: u8;
let mut r_120: Tstd_Option_28373926;
v_118 = __f0.clone();
t_119 = __nm_slt(&*{t_114.f_0.as_str()}, &*{v_118.f_0});
if (t_119) != 0 {
r_120 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_114)) };
} else {
r_120 = t_113;
}
r_121 = r_120;
}
_ => {
__nm_trap();
}
}
}
t_113 = r_121;
t_115 = (t_115).wrapping_add(1u64);
}
{ let __nm_s = t_113;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
r_144 = k_strata_kernel_json_de_types_ViewDef_57ac0040_o2(x_61, x_67, x_73, x_82);
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_143: Tstd_Tuple2_c93ae201;
v_143 = __f0;
r_144 = Tstrata_types_Result_cc5ebdc6 { v: Arc::new(__nm_Tstrata_types_Result_cc5ebdc6::C1(v_143.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_145 = r_144;
return r_145;
}

pub fn k_strata_kernel_json_de_types_ViewDef_57ac0040_o2(mut x_61: Tstd_Option_734a12ff, mut x_67: Tstd_Option_f2e77094, mut x_73: Tstd_Option_f2e77094, mut x_82: Tstd_Option_be8d7282) -> Tstrata_types_Result_cc5ebdc6 {
let mut r_123: Tstrata_types_Result_8e211b41;
let mut r_142: Tstrata_types_Result_cc5ebdc6;
let mut r_144: Tstrata_types_Result_cc5ebdc6;
{ let __nm_s = x_61;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_734a12ff::C0 => {
r_123 = k_strata_kernel_json_de_types_ViewDef_57ac0040_kfda52a21();
}
__nm_Tstd_Option_734a12ff::C1(__f0) => {
let mut v_122: Tstrata_types_Result_8e211b41;
v_122 = __f0;
r_123 = v_122;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_123;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8e211b41::C0(__f0) => {
let mut v_124: Tstrata_types_ViewId;
let mut r_126: Tstrata_types_Result_bf59562b;
let mut r_140: Tstrata_types_Result_cc5ebdc6;
v_124 = __f0;
{ let __nm_s = x_67;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_126 = k_strata_kernel_json_de_types_ViewDef_57ac0040_k80e79534();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_125: Tstrata_types_Result_bf59562b;
v_125 = __f0;
r_126 = v_125;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_126;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_127: Arc<String>;
let mut r_129: Tstrata_types_Result_bf59562b;
let mut r_138: Tstrata_types_Result_cc5ebdc6;
v_127 = __f0;
{ let __nm_s = x_73;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_129 = k_strata_kernel_json_de_types_ViewDef_57ac0040_k95dfcc7a();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_128: Tstrata_types_Result_bf59562b;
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
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_130: Arc<String>;
let mut r_132: Tstrata_types_Result_9fde56c7;
let mut r_136: Tstrata_types_Result_cc5ebdc6;
v_130 = __f0;
{ let __nm_s = x_82;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_be8d7282::C0 => {
r_132 = k_strata_kernel_json_de_types_ViewDef_57ac0040_kdcca8fec();
}
__nm_Tstd_Option_be8d7282::C1(__f0) => {
let mut v_131: Tstrata_types_Result_9fde56c7;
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
__nm_Tstrata_types_Result_9fde56c7::C0(__f0) => {
let mut v_133: Tstd_Map_fbadeb07;
let mut t_134: Tstrata_types_ViewDef;
v_133 = __f0;
t_134 = Tstrata_types_ViewDef { f_0: v_124, f_1: v_127, f_2: v_130, f_3: v_133 };
r_136 = Tstrata_types_Result_cc5ebdc6 { v: Arc::new(__nm_Tstrata_types_Result_cc5ebdc6::C0(t_134)) };
}
__nm_Tstrata_types_Result_9fde56c7::C1(__f0) => {
let mut v_135: Arc<String>;
v_135 = __f0;
r_136 = Tstrata_types_Result_cc5ebdc6 { v: Arc::new(__nm_Tstrata_types_Result_cc5ebdc6::C1(v_135)) };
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
r_138 = Tstrata_types_Result_cc5ebdc6 { v: Arc::new(__nm_Tstrata_types_Result_cc5ebdc6::C1(v_137)) };
}
_ => {
__nm_trap();
}
}
}
r_140 = r_138;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_139: Arc<String>;
v_139 = __f0;
r_140 = Tstrata_types_Result_cc5ebdc6 { v: Arc::new(__nm_Tstrata_types_Result_cc5ebdc6::C1(v_139)) };
}
_ => {
__nm_trap();
}
}
}
r_142 = r_140;
}
__nm_Tstrata_types_Result_8e211b41::C1(__f0) => {
let mut v_141: Arc<String>;
v_141 = __f0;
r_142 = Tstrata_types_Result_cc5ebdc6 { v: Arc::new(__nm_Tstrata_types_Result_cc5ebdc6::C1(v_141)) };
}
_ => {
__nm_trap();
}
}
}
r_144 = r_142;
return r_144;
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_ef75d7ff {
let mut r_287: Tstrata_types_Result_ef75d7ff;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_3: Arc<Vec<Tstrata_types_Json>>;
v_3 = __f0.clone();
r_287 = k_strata_kernel_json_de_types_ViewSection_90e174e9_o0(v_3);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_110: Tstd_Map_3e2222ea;
v_110 = __f0.clone();
r_287 = k_strata_kernel_json_de_types_ViewSection_90e174e9_o3(v_110);
}
_ => {
r_287 = k_strata_kernel_json_de_invalid_ba8653f2_u(a0, __nm_tde764d969ea4017b());
}
}
}
return r_287;
}

fn k_strata_kernel_json_de_types_ViewSection_90e174e9_k04124f41__nm_init() -> Tstrata_types_Result_45087c4d {
return Tstrata_types_Result_45087c4d { v: Arc::new(__nm_Tstrata_types_Result_45087c4d::C1(__nm_td27c081e9849017b())) };
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_k04124f41() -> Tstrata_types_Result_45087c4d { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_ViewSection_90e174e9_k04124f41, k_strata_kernel_json_de_types_ViewSection_90e174e9_k04124f41__nm_init)) }

fn k_strata_kernel_json_de_types_ViewSection_90e174e9_k1b406b01__nm_init() -> Tstrata_types_Result_ac914ddd {
return Tstrata_types_Result_ac914ddd { v: Arc::new(__nm_Tstrata_types_Result_ac914ddd::C1(__nm_ta67c27e0262e6a6e())) };
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_k1b406b01() -> Tstrata_types_Result_ac914ddd { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_ViewSection_90e174e9_k1b406b01, k_strata_kernel_json_de_types_ViewSection_90e174e9_k1b406b01__nm_init)) }

fn k_strata_kernel_json_de_types_ViewSection_90e174e9_kaffbfea5__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_kaffbfea5() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_ViewSection_90e174e9_kaffbfea5, k_strata_kernel_json_de_types_ViewSection_90e174e9_kaffbfea5__nm_init)) }

fn k_strata_kernel_json_de_types_ViewSection_90e174e9_ke1d8688c__nm_init() -> Tstrata_types_Result_45087c4d {
return Tstrata_types_Result_45087c4d { v: Arc::new(__nm_Tstrata_types_Result_45087c4d::C1(__nm_t92870b63664f1d9a())) };
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_ke1d8688c() -> Tstrata_types_Result_45087c4d { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_ViewSection_90e174e9_ke1d8688c, k_strata_kernel_json_de_types_ViewSection_90e174e9_ke1d8688c__nm_init)) }

fn k_strata_kernel_json_de_types_ViewSection_90e174e9_kef3e9863__nm_init() -> Tstrata_types_Result_f41683d1 {
return Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C1(__nm_t82e6c5a08f6d9f56())) };
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_kef3e9863() -> Tstrata_types_Result_f41683d1 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_ViewSection_90e174e9_kef3e9863, k_strata_kernel_json_de_types_ViewSection_90e174e9_kef3e9863__nm_init)) }

fn k_strata_kernel_json_de_types_ViewSection_90e174e9_kff211b4b__nm_init() -> Tstrata_types_Result_1a60211b {
return Tstrata_types_Result_1a60211b { v: Arc::new(__nm_Tstrata_types_Result_1a60211b::C1(__nm_tb258f5594d4ba130())) };
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_kff211b4b() -> Tstrata_types_Result_1a60211b { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_json_de_types_ViewSection_90e174e9_kff211b4b, k_strata_kernel_json_de_types_ViewSection_90e174e9_kff211b4b__nm_init)) }

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_o0(mut v_3: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_ef75d7ff {
let mut x_4: Big;
let mut t_5: Big;
let mut t_6: u8;
let mut r_10: Tstrata_types_Result_1a60211b;
let mut x_11: Tstrata_types_Result_1a60211b;
let mut r_109: Tstrata_types_Result_ef75d7ff;
let mut r_287: Tstrata_types_Result_ef75d7ff;
x_4 = __nm_bofu((((v_3.len() as u64)) as u128));
t_5 = Big::S(0i64);
t_6 = __nm_blt(t_5, x_4.clone());
if (t_6) != 0 {
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: Tstrata_types_Json;
t_7 = Big::S(0i64);
t_8 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_7.clone(), Big::S(0i64))) | (__nm_ble(t_8, t_7.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ViewSection", &*{"array: out of bounds"});
} else {
}
t_9 = v_3[__nm_ix(((__nm_btos(t_7)) as u64))].clone();
r_10 = k_strata_kernel_json_de_types_QueryId_d198f5ba(t_9);
} else {
r_10 = k_strata_kernel_json_de_types_ViewSection_90e174e9_k266f454f();
}
x_11 = r_10;
{ let __nm_s = x_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1a60211b::C0(__f0) => {
let mut v_12: Tstrata_types_QueryId;
v_12 = __f0;
r_109 = k_strata_kernel_json_de_types_ViewSection_90e174e9_o1(x_4, v_3, v_12);
}
__nm_Tstrata_types_Result_1a60211b::C1(__f0) => {
let mut v_108: Arc<String>;
v_108 = __f0;
r_109 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C1(v_108)) };
}
_ => {
__nm_trap();
}
}
}
r_287 = r_109;
return r_287;
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_o1(mut x_4: Big, mut v_3: Arc<Vec<Tstrata_types_Json>>, mut v_12: Tstrata_types_QueryId) -> Tstrata_types_Result_ef75d7ff {
let mut t_13: Big;
let mut t_14: u8;
let mut r_21: Tstrata_types_Result_ac914ddd;
let mut x_22: Tstrata_types_Result_ac914ddd;
let mut r_107: Tstrata_types_Result_ef75d7ff;
let mut r_109: Tstrata_types_Result_ef75d7ff;
t_13 = Big::S(1i64);
t_14 = __nm_blt(t_13, x_4.clone());
if (t_14) != 0 {
let mut t_15: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_16: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>;
let mut t_17: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>;
let mut t_18: Big;
let mut t_19: Big;
let mut t_20: Tstrata_types_Json;
t_15 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_16 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_key_str_3c875d3e(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) };
t_17 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_f510002f { k_strata_kernel_json_de_types_ArgSource_05524e0e(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>) };
t_18 = Big::S(1i64);
t_19 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_18.clone(), Big::S(0i64))) | (__nm_ble(t_19, t_18.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ViewSection", &*{"array: out of bounds"});
} else {
}
t_20 = v_3[__nm_ix(((__nm_btos(t_18)) as u64))].clone();
r_21 = k_strata_kernel_json_de_map_124e1bcc_u(t_15, t_16, t_17, t_20);
} else {
r_21 = k_strata_kernel_json_de_types_ViewSection_90e174e9_kcf8db9de();
}
x_22 = r_21;
{ let __nm_s = x_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ac914ddd::C0(__f0) => {
let mut v_23: Tstd_Map_be31dcb4;
v_23 = __f0;
r_107 = k_strata_kernel_json_de_types_ViewSection_90e174e9_o2(x_4, v_3, v_12, v_23);
}
__nm_Tstrata_types_Result_ac914ddd::C1(__f0) => {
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
return r_109;
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_o10(mut v_167: Tstrata_types_Json) -> Tstd_Option_aa472b9a {
let mut t_168: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_169: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_052c06a3>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_10ea827d>>>;
let mut t_170: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>;
let mut t_171: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_052c06a3>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_10ea827d>>;
let mut t_172: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_052c06a3>;
let mut t_173: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_10ea827d>;
let mut t_174: Tstrata_types_Result_7ce0be6c;
let mut r_175: Tstd_Option_aa472b9a;
t_168 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_169 = k_strata_kernel_json_de_map_2aa67a03(t_168);
t_170 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_key_str_3c875d3e(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) };
t_171 = (&*(t_169))(t_170);
t_172 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_052c06a3 { k_strata_kernel_json_de_types_RowJoin_534dff22(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_052c06a3>) };
t_173 = (&*(t_171))(t_172);
t_174 = k_strata_kernel_json_de_option_40e8bcde_u(t_173, v_167);
r_175 = Tstd_Option_aa472b9a { v: Arc::new(__nm_Tstd_Option_aa472b9a::C1(t_174)) };
return r_175;
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_o11(mut v_178: Tstrata_types_Result_1a60211b, mut x_177: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_182: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_183: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_178;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1a60211b::C0(__f0) => {
r_182 = x_177;
}
__nm_Tstrata_types_Result_1a60211b::C1(__f0) => {
let mut v_180: Arc<String>;
let mut t_181: Tstd_Tuple2_c93ae201;
v_180 = __f0;
t_181 = Tstd_Tuple2_c93ae201 { f_0: __nm_t17f257ef7a888b42(), f_1: v_180 };
r_182 = { let mut __t = x_177; let __v = t_181; __nm_push("strata.kernel.json.de.types.ViewSection", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_183 = r_182;
return r_183;
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_o12(mut v_185: Tstrata_types_Result_ac914ddd, mut x_184: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_189: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_190: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_185;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ac914ddd::C0(__f0) => {
r_189 = x_184;
}
__nm_Tstrata_types_Result_ac914ddd::C1(__f0) => {
let mut v_187: Arc<String>;
let mut t_188: Tstd_Tuple2_c93ae201;
v_187 = __f0;
t_188 = Tstd_Tuple2_c93ae201 { f_0: __nm_t9e1b3446b763ec28(), f_1: v_187 };
r_189 = { let mut __t = x_184; let __v = t_188; __nm_push("strata.kernel.json.de.types.ViewSection", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_190 = r_189;
return r_190;
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_o13(mut v_192: Tstrata_types_Result_45087c4d, mut x_191: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_196: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_197: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_192;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_45087c4d::C0(__f0) => {
r_196 = x_191;
}
__nm_Tstrata_types_Result_45087c4d::C1(__f0) => {
let mut v_194: Arc<String>;
let mut t_195: Tstd_Tuple2_c93ae201;
v_194 = __f0;
t_195 = Tstd_Tuple2_c93ae201 { f_0: __nm_t2601ca524aa52fdc(), f_1: v_194 };
r_196 = { let mut __t = x_191; let __v = t_195; __nm_push("strata.kernel.json.de.types.ViewSection", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_197 = r_196;
return r_197;
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_o14(mut v_199: Tstrata_types_Result_45087c4d, mut x_198: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_203: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_204: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_199;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_45087c4d::C0(__f0) => {
r_203 = x_198;
}
__nm_Tstrata_types_Result_45087c4d::C1(__f0) => {
let mut v_201: Arc<String>;
let mut t_202: Tstd_Tuple2_c93ae201;
v_201 = __f0;
t_202 = Tstd_Tuple2_c93ae201 { f_0: __nm_t8872a3b7217a8051(), f_1: v_201 };
r_203 = { let mut __t = x_198; let __v = t_202; __nm_push("strata.kernel.json.de.types.ViewSection", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_204 = r_203;
return r_204;
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_o15(mut v_206: Tstrata_types_Result_f41683d1, mut x_205: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_210: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_211: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_206;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
r_210 = x_205;
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
let mut v_208: Arc<String>;
let mut t_209: Tstd_Tuple2_c93ae201;
v_208 = __f0;
t_209 = Tstd_Tuple2_c93ae201 { f_0: __nm_tdaf93fff9c2ac2e5(), f_1: v_208 };
r_210 = { let mut __t = x_205; let __v = t_209; __nm_push("strata.kernel.json.de.types.ViewSection", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_211 = r_210;
return r_211;
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_o16(mut v_213: Tstrata_types_Result_8a259804, mut x_212: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_217: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_218: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_213;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8a259804::C0(__f0) => {
r_217 = x_212;
}
__nm_Tstrata_types_Result_8a259804::C1(__f0) => {
let mut v_215: Arc<String>;
let mut t_216: Tstd_Tuple2_c93ae201;
v_215 = __f0;
t_216 = Tstd_Tuple2_c93ae201 { f_0: __nm_t6637f98eefd5393d(), f_1: v_215 };
r_217 = { let mut __t = x_212; let __v = t_216; __nm_push("strata.kernel.json.de.types.ViewSection", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_218 = r_217;
return r_218;
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_o17(mut v_220: Tstrata_types_Result_82beb061, mut x_219: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_224: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_225: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_220;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_82beb061::C0(__f0) => {
r_224 = x_219;
}
__nm_Tstrata_types_Result_82beb061::C1(__f0) => {
let mut v_222: Arc<String>;
let mut t_223: Tstd_Tuple2_c93ae201;
v_222 = __f0;
t_223 = Tstd_Tuple2_c93ae201 { f_0: __nm_t49fb22fc436165b3(), f_1: v_222 };
r_224 = { let mut __t = x_219; let __v = t_223; __nm_push("strata.kernel.json.de.types.ViewSection", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_225 = r_224;
return r_225;
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_o18(mut v_227: Tstrata_types_Result_7ce0be6c, mut x_226: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_231: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_232: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_227;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_7ce0be6c::C0(__f0) => {
r_231 = x_226;
}
__nm_Tstrata_types_Result_7ce0be6c::C1(__f0) => {
let mut v_229: Arc<String>;
let mut t_230: Tstd_Tuple2_c93ae201;
v_229 = __f0;
t_230 = Tstd_Tuple2_c93ae201 { f_0: __nm_td9a955d19b38d96f(), f_1: v_229 };
r_231 = { let mut __t = x_226; let __v = t_230; __nm_push("strata.kernel.json.de.types.ViewSection", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_232 = r_231;
return r_232;
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_o19(mut t_236: Tstd_Tuple2_c93ae201, mut v_240: Tstd_Tuple2_c93ae201, mut t_235: Tstd_Option_28373926) -> Tstd_Option_28373926 {
let mut t_241: u8;
let mut r_242: Tstd_Option_28373926;
let mut r_243: Tstd_Option_28373926;
t_241 = __nm_slt(&*{t_236.f_0.as_str()}, &*{v_240.f_0});
if (t_241) != 0 {
r_242 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_236)) };
} else {
r_242 = t_235;
}
r_243 = r_242;
return r_243;
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_o2(mut x_4: Big, mut v_3: Arc<Vec<Tstrata_types_Json>>, mut v_12: Tstrata_types_QueryId, mut v_23: Tstd_Map_be31dcb4) -> Tstrata_types_Result_ef75d7ff {
let mut t_24: Big;
let mut t_25: u8;
let mut r_30: Tstrata_types_Result_45087c4d;
let mut x_31: Tstrata_types_Result_45087c4d;
let mut r_105: Tstrata_types_Result_ef75d7ff;
let mut r_107: Tstrata_types_Result_ef75d7ff;
t_24 = Big::S(2i64);
t_25 = __nm_blt(t_24, x_4.clone());
if (t_25) != 0 {
let mut t_26: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_27: Big;
let mut t_28: Big;
let mut t_29: Tstrata_types_Json;
t_26 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_27 = Big::S(2i64);
t_28 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_27.clone(), Big::S(0i64))) | (__nm_ble(t_28, t_27.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ViewSection", &*{"array: out of bounds"});
} else {
}
t_29 = v_3[__nm_ix(((__nm_btos(t_27)) as u64))].clone();
r_30 = k_strata_kernel_json_de_array_3951d5c8_u(t_26, t_29);
} else {
r_30 = k_strata_kernel_json_de_types_ViewSection_90e174e9_k453d8b76();
}
x_31 = r_30;
{ let __nm_s = x_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_45087c4d::C0(__f0) => {
let mut v_32: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_33: Big;
let mut t_34: u8;
let mut r_39: Tstrata_types_Result_45087c4d;
let mut x_40: Tstrata_types_Result_45087c4d;
let mut r_103: Tstrata_types_Result_ef75d7ff;
v_32 = __f0;
t_33 = Big::S(3i64);
t_34 = __nm_blt(t_33, x_4.clone());
if (t_34) != 0 {
let mut t_35: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_36: Big;
let mut t_37: Big;
let mut t_38: Tstrata_types_Json;
t_35 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_36 = Big::S(3i64);
t_37 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_36.clone(), Big::S(0i64))) | (__nm_ble(t_37, t_36.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ViewSection", &*{"array: out of bounds"});
} else {
}
t_38 = v_3[__nm_ix(((__nm_btos(t_36)) as u64))].clone();
r_39 = k_strata_kernel_json_de_array_3951d5c8_u(t_35, t_38);
} else {
r_39 = k_strata_kernel_json_de_types_ViewSection_90e174e9_kc767f314();
}
x_40 = r_39;
{ let __nm_s = x_40;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_45087c4d::C0(__f0) => {
let mut v_41: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_42: Big;
let mut t_43: u8;
let mut r_47: Tstrata_types_Result_f41683d1;
let mut x_48: Tstrata_types_Result_f41683d1;
let mut r_101: Tstrata_types_Result_ef75d7ff;
v_41 = __f0;
t_42 = Big::S(4i64);
t_43 = __nm_blt(t_42, x_4.clone());
if (t_43) != 0 {
let mut t_44: Big;
let mut t_45: Big;
let mut t_46: Tstrata_types_Json;
t_44 = Big::S(4i64);
t_45 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_44.clone(), Big::S(0i64))) | (__nm_ble(t_45, t_44.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ViewSection", &*{"array: out of bounds"});
} else {
}
t_46 = v_3[__nm_ix(((__nm_btos(t_44)) as u64))].clone();
r_47 = k_strata_kernel_json_de_bool_96e37f39(t_46);
} else {
r_47 = k_strata_kernel_json_de_types_ViewSection_90e174e9_k64086b48();
}
x_48 = r_47;
{ let __nm_s = x_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
let mut v_49: u8;
let mut t_50: Big;
let mut t_51: u8;
let mut r_56: Tstrata_types_Result_8a259804;
let mut x_57: Tstrata_types_Result_8a259804;
let mut r_99: Tstrata_types_Result_ef75d7ff;
v_49 = __f0;
t_50 = Big::S(5i64);
t_51 = __nm_blt(t_50, x_4.clone());
if (t_51) != 0 {
let mut t_52: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_b92b7ad2>;
let mut t_53: Big;
let mut t_54: Big;
let mut t_55: Tstrata_types_Json;
t_52 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_b92b7ad2 { k_strata_kernel_json_de_types_AggregateId_8cc95ee0(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_b92b7ad2>) };
t_53 = Big::S(5i64);
t_54 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_53.clone(), Big::S(0i64))) | (__nm_ble(t_54, t_53.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ViewSection", &*{"array: out of bounds"});
} else {
}
t_55 = v_3[__nm_ix(((__nm_btos(t_53)) as u64))].clone();
r_56 = k_strata_kernel_json_de_option_08f50f44_u(t_52, t_55);
} else {
r_56 = k_strata_kernel_json_de_types_ViewSection_90e174e9_k54855178();
}
x_57 = r_56;
{ let __nm_s = x_57;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8a259804::C0(__f0) => {
let mut v_58: Tstd_Option_b8b0810d;
let mut t_59: Big;
let mut t_60: u8;
let mut r_70: Tstrata_types_Result_82beb061;
let mut x_71: Tstrata_types_Result_82beb061;
let mut r_97: Tstrata_types_Result_ef75d7ff;
v_58 = __f0;
t_59 = Big::S(6i64);
t_60 = __nm_blt(t_59, x_4.clone());
if (t_60) != 0 {
let mut t_61: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_62: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_81c9a660>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_100025a7>>>;
let mut t_63: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>;
let mut t_64: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_81c9a660>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_100025a7>>;
let mut t_65: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_81c9a660>;
let mut t_66: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_100025a7>;
let mut t_67: Big;
let mut t_68: Big;
let mut t_69: Tstrata_types_Json;
t_61 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_62 = k_strata_kernel_json_de_map_d0de35a2(t_61);
t_63 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_key_str_3c875d3e(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) };
t_64 = (&*(t_62))(t_63);
t_65 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_81c9a660 { k_strata_kernel_json_de_types_RowMark_0193f7c0(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_81c9a660>) };
t_66 = (&*(t_64))(t_65);
t_67 = Big::S(6i64);
t_68 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_67.clone(), Big::S(0i64))) | (__nm_ble(t_68, t_67.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ViewSection", &*{"array: out of bounds"});
} else {
}
t_69 = v_3[__nm_ix(((__nm_btos(t_67)) as u64))].clone();
r_70 = k_strata_kernel_json_de_option_a6b7df99_u(t_66, t_69);
} else {
r_70 = k_strata_kernel_json_de_types_ViewSection_90e174e9_k9deb301e();
}
x_71 = r_70;
{ let __nm_s = x_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_82beb061::C0(__f0) => {
let mut v_72: Tstd_Option_cc8dbedf;
let mut t_73: Big;
let mut t_74: u8;
let mut r_84: Tstrata_types_Result_7ce0be6c;
let mut x_85: Tstrata_types_Result_7ce0be6c;
let mut r_95: Tstrata_types_Result_ef75d7ff;
v_72 = __f0;
t_73 = Big::S(7i64);
t_74 = __nm_blt(t_73, x_4.clone());
if (t_74) != 0 {
let mut t_75: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_76: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_052c06a3>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_10ea827d>>>;
let mut t_77: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>;
let mut t_78: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_052c06a3>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_10ea827d>>;
let mut t_79: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_052c06a3>;
let mut t_80: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_10ea827d>;
let mut t_81: Big;
let mut t_82: Big;
let mut t_83: Tstrata_types_Json;
t_75 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_76 = k_strata_kernel_json_de_map_2aa67a03(t_75);
t_77 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_key_str_3c875d3e(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) };
t_78 = (&*(t_76))(t_77);
t_79 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_052c06a3 { k_strata_kernel_json_de_types_RowJoin_534dff22(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_052c06a3>) };
t_80 = (&*(t_78))(t_79);
t_81 = Big::S(7i64);
t_82 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_81.clone(), Big::S(0i64))) | (__nm_ble(t_82, t_81.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ViewSection", &*{"array: out of bounds"});
} else {
}
t_83 = {v_3}[__nm_ix(((__nm_btos(t_81)) as u64))].clone();
r_84 = k_strata_kernel_json_de_option_40e8bcde_u(t_80, t_83);
} else {
r_84 = k_strata_kernel_json_de_types_ViewSection_90e174e9_kca738530();
}
x_85 = r_84;
{ let __nm_s = x_85;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_7ce0be6c::C0(__f0) => {
let mut v_86: Tstd_Option_6e9b9f74;
let mut t_87: Big;
let mut t_88: u8;
let mut r_93: Tstrata_types_Result_ef75d7ff;
v_86 = __f0;
t_87 = Big::S(8i64);
t_88 = __nm_blt(t_87, x_4.clone());
if (t_88) != 0 {
let mut t_89: Arc<String>;
let mut t_90: Arc<String>;
let mut t_91: Arc<String>;
t_89 = __nm_bdec(x_4);
t_90 = __nm_cat(__nm_t48d9220caae0810f(), &*{t_89});
t_91 = __nm_cat(t_90, &*{", expected fewer elements in array"});
r_93 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C1(t_91)) };
} else {
let mut t_92: Tstrata_types_ViewSection;
t_92 = Tstrata_types_ViewSection { f_0: v_12, f_1: v_23, f_2: v_32, f_3: v_41, f_4: v_49, f_5: v_58, f_6: v_72, f_7: v_86 };
r_93 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C0(t_92)) };
}
r_95 = r_93;
}
__nm_Tstrata_types_Result_7ce0be6c::C1(__f0) => {
let mut v_94: Arc<String>;
v_94 = __f0;
r_95 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C1(v_94)) };
}
_ => {
__nm_trap();
}
}
}
r_97 = r_95;
}
__nm_Tstrata_types_Result_82beb061::C1(__f0) => {
let mut v_96: Arc<String>;
v_96 = __f0;
r_97 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C1(v_96)) };
}
_ => {
__nm_trap();
}
}
}
r_99 = r_97;
}
__nm_Tstrata_types_Result_8a259804::C1(__f0) => {
let mut v_98: Arc<String>;
v_98 = __f0;
r_99 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C1(v_98)) };
}
_ => {
__nm_trap();
}
}
}
r_101 = r_99;
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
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
__nm_Tstrata_types_Result_45087c4d::C1(__f0) => {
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
__nm_Tstrata_types_Result_45087c4d::C1(__f0) => {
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
return r_107;
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_o3(mut v_110: Tstd_Map_3e2222ea) -> Tstrata_types_Result_ef75d7ff {
let mut t_111: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_112: Tstd_Option_3ee93bd4;
let mut r_115: Tstd_Option_88884a1d;
let mut x_116: Tstd_Option_88884a1d;
let mut t_117: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_118: Tstd_Option_3ee93bd4;
let mut r_124: Tstd_Option_bb34ea62;
let mut x_125: Tstd_Option_bb34ea62;
let mut t_126: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_127: Tstd_Option_3ee93bd4;
let mut r_131: Tstd_Option_0636bcbe;
let mut x_132: Tstd_Option_0636bcbe;
let mut t_133: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_134: Tstd_Option_3ee93bd4;
let mut r_138: Tstd_Option_0636bcbe;
let mut x_139: Tstd_Option_0636bcbe;
let mut t_140: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_141: Tstd_Option_3ee93bd4;
let mut r_144: Tstd_Option_32fdea85;
let mut x_145: Tstd_Option_32fdea85;
let mut t_146: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_147: Tstd_Option_3ee93bd4;
let mut r_151: Tstd_Option_10ef3172;
let mut x_152: Tstd_Option_10ef3172;
let mut t_153: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_154: Tstd_Option_3ee93bd4;
let mut r_163: Tstd_Option_0a0e31bb;
let mut x_164: Tstd_Option_0a0e31bb;
let mut t_165: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_166: Tstd_Option_3ee93bd4;
let mut r_175: Tstd_Option_aa472b9a;
let mut x_176: Tstd_Option_aa472b9a;
let mut x_177: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_183: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_184: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_190: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_191: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_197: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_198: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_204: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_205: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_211: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_212: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_218: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_219: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_225: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_226: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_232: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_233: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_234: Tstd_Option_28373926;
let mut t_235: Tstd_Option_28373926;
let mut t_237: u64;
let mut t_238: u64;
let mut r_286: Tstrata_types_Result_ef75d7ff;
let mut r_287: Tstrata_types_Result_ef75d7ff;
t_111 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_112 = k_std_map_get_a108ffd7_u(t_111, v_110.clone(), __nm_t17f257ef7a888b42());
{ let __nm_s = t_112;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_115 = __nm_cc917c36bad2dd3fb();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_113: Tstrata_types_Json;
let mut t_114: Tstrata_types_Result_1a60211b;
v_113 = __f0;
t_114 = k_strata_kernel_json_de_types_QueryId_d198f5ba(v_113);
r_115 = Tstd_Option_88884a1d { v: Arc::new(__nm_Tstd_Option_88884a1d::C1(t_114)) };
}
_ => {
__nm_trap();
}
}
}
x_116 = r_115;
t_117 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_118 = k_std_map_get_a108ffd7_u(t_117, v_110.clone(), __nm_t9e1b3446b763ec28());
{ let __nm_s = t_118;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_124 = __nm_cd19ad378b380ffae();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_119: Tstrata_types_Json;
v_119 = __f0;
r_124 = k_strata_kernel_json_de_types_ViewSection_90e174e9_o5(v_119);
}
_ => {
__nm_trap();
}
}
}
x_125 = r_124;
t_126 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_127 = k_std_map_get_a108ffd7_u(t_126, v_110.clone(), __nm_t2601ca524aa52fdc());
{ let __nm_s = t_127;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_131 = __nm_c52c92db61504ad14();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_128: Tstrata_types_Json;
v_128 = __f0;
r_131 = k_strata_kernel_json_de_types_ViewSection_90e174e9_o6(v_128);
}
_ => {
__nm_trap();
}
}
}
x_132 = r_131;
t_133 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_134 = k_std_map_get_a108ffd7_u(t_133, v_110.clone(), __nm_t8872a3b7217a8051());
{ let __nm_s = t_134;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_138 = __nm_c52c92db61504ad14();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_135: Tstrata_types_Json;
v_135 = __f0;
r_138 = k_strata_kernel_json_de_types_ViewSection_90e174e9_o7(v_135);
}
_ => {
__nm_trap();
}
}
}
x_139 = r_138;
t_140 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_141 = k_std_map_get_a108ffd7_u(t_140, v_110.clone(), __nm_tdaf93fff9c2ac2e5());
{ let __nm_s = t_141;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_144 = __nm_c67a5766cf8b0094b();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_142: Tstrata_types_Json;
let mut t_143: Tstrata_types_Result_f41683d1;
v_142 = __f0;
t_143 = k_strata_kernel_json_de_bool_96e37f39(v_142);
r_144 = Tstd_Option_32fdea85 { v: Arc::new(__nm_Tstd_Option_32fdea85::C1(t_143)) };
}
_ => {
__nm_trap();
}
}
}
x_145 = r_144;
t_146 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_147 = k_std_map_get_a108ffd7_u(t_146, v_110.clone(), __nm_t6637f98eefd5393d());
{ let __nm_s = t_147;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_151 = __nm_cb783736cea173f42();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_148: Tstrata_types_Json;
v_148 = __f0;
r_151 = k_strata_kernel_json_de_types_ViewSection_90e174e9_o8(v_148);
}
_ => {
__nm_trap();
}
}
}
x_152 = r_151;
t_153 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_154 = k_std_map_get_a108ffd7_u(t_153, v_110.clone(), __nm_t49fb22fc436165b3());
{ let __nm_s = t_154;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_163 = __nm_c7380104eb89b0e59();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_155: Tstrata_types_Json;
v_155 = __f0;
r_163 = k_strata_kernel_json_de_types_ViewSection_90e174e9_o9(v_155);
}
_ => {
__nm_trap();
}
}
}
x_164 = r_163;
t_165 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_166 = k_std_map_get_a108ffd7_u(t_165, v_110, __nm_td9a955d19b38d96f());
{ let __nm_s = t_166;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_175 = __nm_c4ee179c7a64a4e67();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_167: Tstrata_types_Json;
v_167 = __f0;
r_175 = k_strata_kernel_json_de_types_ViewSection_90e174e9_o10(v_167);
}
_ => {
__nm_trap();
}
}
}
x_176 = r_175;
x_177 = k_strata_kernel_json_de_types_ViewSection_90e174e9_kaffbfea5();
{ let __nm_s = x_116.clone();
match &*__nm_s.v {
__nm_Tstd_Option_88884a1d::C0 => {
r_183 = x_177;
}
__nm_Tstd_Option_88884a1d::C1(__f0) => {
let mut v_178: Tstrata_types_Result_1a60211b;
v_178 = __f0.clone();
r_183 = k_strata_kernel_json_de_types_ViewSection_90e174e9_o11(v_178, x_177);
}
_ => {
__nm_trap();
}
}
}
x_184 = r_183;
{ let __nm_s = x_125.clone();
match &*__nm_s.v {
__nm_Tstd_Option_bb34ea62::C0 => {
r_190 = x_184;
}
__nm_Tstd_Option_bb34ea62::C1(__f0) => {
let mut v_185: Tstrata_types_Result_ac914ddd;
v_185 = __f0.clone();
r_190 = k_strata_kernel_json_de_types_ViewSection_90e174e9_o12(v_185, x_184);
}
_ => {
__nm_trap();
}
}
}
x_191 = r_190;
{ let __nm_s = x_132.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0636bcbe::C0 => {
r_197 = x_191;
}
__nm_Tstd_Option_0636bcbe::C1(__f0) => {
let mut v_192: Tstrata_types_Result_45087c4d;
v_192 = __f0.clone();
r_197 = k_strata_kernel_json_de_types_ViewSection_90e174e9_o13(v_192, x_191);
}
_ => {
__nm_trap();
}
}
}
x_198 = r_197;
{ let __nm_s = x_139.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0636bcbe::C0 => {
r_204 = x_198;
}
__nm_Tstd_Option_0636bcbe::C1(__f0) => {
let mut v_199: Tstrata_types_Result_45087c4d;
v_199 = __f0.clone();
r_204 = k_strata_kernel_json_de_types_ViewSection_90e174e9_o14(v_199, x_198);
}
_ => {
__nm_trap();
}
}
}
x_205 = r_204;
{ let __nm_s = x_145.clone();
match &*__nm_s.v {
__nm_Tstd_Option_32fdea85::C0 => {
r_211 = x_205;
}
__nm_Tstd_Option_32fdea85::C1(__f0) => {
let mut v_206: Tstrata_types_Result_f41683d1;
v_206 = __f0.clone();
r_211 = k_strata_kernel_json_de_types_ViewSection_90e174e9_o15(v_206, x_205);
}
_ => {
__nm_trap();
}
}
}
x_212 = r_211;
{ let __nm_s = x_152.clone();
match &*__nm_s.v {
__nm_Tstd_Option_10ef3172::C0 => {
r_218 = x_212;
}
__nm_Tstd_Option_10ef3172::C1(__f0) => {
let mut v_213: Tstrata_types_Result_8a259804;
v_213 = __f0.clone();
r_218 = k_strata_kernel_json_de_types_ViewSection_90e174e9_o16(v_213, x_212);
}
_ => {
__nm_trap();
}
}
}
x_219 = r_218;
{ let __nm_s = x_164.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0a0e31bb::C0 => {
r_225 = x_219;
}
__nm_Tstd_Option_0a0e31bb::C1(__f0) => {
let mut v_220: Tstrata_types_Result_82beb061;
v_220 = __f0.clone();
r_225 = k_strata_kernel_json_de_types_ViewSection_90e174e9_o17(v_220, x_219);
}
_ => {
__nm_trap();
}
}
}
x_226 = r_225;
{ let __nm_s = x_176.clone();
match &*__nm_s.v {
__nm_Tstd_Option_aa472b9a::C0 => {
r_232 = x_226;
}
__nm_Tstd_Option_aa472b9a::C1(__f0) => {
let mut v_227: Tstrata_types_Result_7ce0be6c;
v_227 = __f0.clone();
r_232 = k_strata_kernel_json_de_types_ViewSection_90e174e9_o18(v_227, x_226);
}
_ => {
__nm_trap();
}
}
}
x_233 = r_232;
t_234 = __nm_c144fb41293019ffb();
t_235 = t_234;
t_237 = 0u64;
t_238 = (x_233.len() as u64);
'l_L_239: loop {
__nm_tick("strata.kernel.json.de.types.ViewSection");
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
r_243 = k_strata_kernel_json_de_types_ViewSection_90e174e9_o19(t_236, v_240, t_235);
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
r_286 = k_strata_kernel_json_de_types_ViewSection_90e174e9_o4(x_116, x_125, x_132, x_139, x_145, x_152, x_164, x_176);
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_285: Tstd_Tuple2_c93ae201;
v_285 = __f0;
r_286 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C1(v_285.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_287 = r_286;
return r_287;
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_o4(mut x_116: Tstd_Option_88884a1d, mut x_125: Tstd_Option_bb34ea62, mut x_132: Tstd_Option_0636bcbe, mut x_139: Tstd_Option_0636bcbe, mut x_145: Tstd_Option_32fdea85, mut x_152: Tstd_Option_10ef3172, mut x_164: Tstd_Option_0a0e31bb, mut x_176: Tstd_Option_aa472b9a) -> Tstrata_types_Result_ef75d7ff {
let mut r_245: Tstrata_types_Result_1a60211b;
let mut r_284: Tstrata_types_Result_ef75d7ff;
let mut r_286: Tstrata_types_Result_ef75d7ff;
{ let __nm_s = x_116;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_88884a1d::C0 => {
r_245 = k_strata_kernel_json_de_types_ViewSection_90e174e9_kff211b4b();
}
__nm_Tstd_Option_88884a1d::C1(__f0) => {
let mut v_244: Tstrata_types_Result_1a60211b;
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
__nm_Tstrata_types_Result_1a60211b::C0(__f0) => {
let mut v_246: Tstrata_types_QueryId;
let mut r_248: Tstrata_types_Result_ac914ddd;
let mut r_282: Tstrata_types_Result_ef75d7ff;
v_246 = __f0;
{ let __nm_s = x_125;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_bb34ea62::C0 => {
r_248 = k_strata_kernel_json_de_types_ViewSection_90e174e9_k1b406b01();
}
__nm_Tstd_Option_bb34ea62::C1(__f0) => {
let mut v_247: Tstrata_types_Result_ac914ddd;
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
__nm_Tstrata_types_Result_ac914ddd::C0(__f0) => {
let mut v_249: Tstd_Map_be31dcb4;
let mut r_251: Tstrata_types_Result_45087c4d;
let mut r_280: Tstrata_types_Result_ef75d7ff;
v_249 = __f0;
{ let __nm_s = x_132;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0636bcbe::C0 => {
r_251 = k_strata_kernel_json_de_types_ViewSection_90e174e9_ke1d8688c();
}
__nm_Tstd_Option_0636bcbe::C1(__f0) => {
let mut v_250: Tstrata_types_Result_45087c4d;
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
__nm_Tstrata_types_Result_45087c4d::C0(__f0) => {
let mut v_252: Arc<Vec<Tstrata_types_FieldId>>;
let mut r_254: Tstrata_types_Result_45087c4d;
let mut r_278: Tstrata_types_Result_ef75d7ff;
v_252 = __f0;
{ let __nm_s = x_139;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0636bcbe::C0 => {
r_254 = k_strata_kernel_json_de_types_ViewSection_90e174e9_k04124f41();
}
__nm_Tstd_Option_0636bcbe::C1(__f0) => {
let mut v_253: Tstrata_types_Result_45087c4d;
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
__nm_Tstrata_types_Result_45087c4d::C0(__f0) => {
let mut v_255: Arc<Vec<Tstrata_types_FieldId>>;
let mut r_257: Tstrata_types_Result_f41683d1;
let mut r_276: Tstrata_types_Result_ef75d7ff;
v_255 = __f0;
{ let __nm_s = x_145;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_32fdea85::C0 => {
r_257 = k_strata_kernel_json_de_types_ViewSection_90e174e9_kef3e9863();
}
__nm_Tstd_Option_32fdea85::C1(__f0) => {
let mut v_256: Tstrata_types_Result_f41683d1;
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
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
let mut v_258: u8;
let mut r_260: Tstrata_types_Result_8a259804;
let mut r_274: Tstrata_types_Result_ef75d7ff;
v_258 = __f0;
{ let __nm_s = x_152;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_10ef3172::C0 => {
r_260 = k_strata_kernel_json_de_types_ViewSection_90e174e9_k54855178();
}
__nm_Tstd_Option_10ef3172::C1(__f0) => {
let mut v_259: Tstrata_types_Result_8a259804;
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
__nm_Tstrata_types_Result_8a259804::C0(__f0) => {
let mut v_261: Tstd_Option_b8b0810d;
let mut r_263: Tstrata_types_Result_82beb061;
let mut r_272: Tstrata_types_Result_ef75d7ff;
v_261 = __f0;
{ let __nm_s = x_164;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0a0e31bb::C0 => {
r_263 = k_strata_kernel_json_de_types_ViewSection_90e174e9_k9deb301e();
}
__nm_Tstd_Option_0a0e31bb::C1(__f0) => {
let mut v_262: Tstrata_types_Result_82beb061;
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
__nm_Tstrata_types_Result_82beb061::C0(__f0) => {
let mut v_264: Tstd_Option_cc8dbedf;
let mut r_266: Tstrata_types_Result_7ce0be6c;
let mut r_270: Tstrata_types_Result_ef75d7ff;
v_264 = __f0;
{ let __nm_s = x_176;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_aa472b9a::C0 => {
r_266 = k_strata_kernel_json_de_types_ViewSection_90e174e9_kca738530();
}
__nm_Tstd_Option_aa472b9a::C1(__f0) => {
let mut v_265: Tstrata_types_Result_7ce0be6c;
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
__nm_Tstrata_types_Result_7ce0be6c::C0(__f0) => {
let mut v_267: Tstd_Option_6e9b9f74;
let mut t_268: Tstrata_types_ViewSection;
v_267 = __f0;
t_268 = Tstrata_types_ViewSection { f_0: v_246, f_1: v_249, f_2: v_252, f_3: v_255, f_4: v_258, f_5: v_261, f_6: v_264, f_7: v_267 };
r_270 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C0(t_268)) };
}
__nm_Tstrata_types_Result_7ce0be6c::C1(__f0) => {
let mut v_269: Arc<String>;
v_269 = __f0;
r_270 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C1(v_269)) };
}
_ => {
__nm_trap();
}
}
}
r_272 = r_270;
}
__nm_Tstrata_types_Result_82beb061::C1(__f0) => {
let mut v_271: Arc<String>;
v_271 = __f0;
r_272 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C1(v_271)) };
}
_ => {
__nm_trap();
}
}
}
r_274 = r_272;
}
__nm_Tstrata_types_Result_8a259804::C1(__f0) => {
let mut v_273: Arc<String>;
v_273 = __f0;
r_274 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C1(v_273)) };
}
_ => {
__nm_trap();
}
}
}
r_276 = r_274;
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
let mut v_275: Arc<String>;
v_275 = __f0;
r_276 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C1(v_275)) };
}
_ => {
__nm_trap();
}
}
}
r_278 = r_276;
}
__nm_Tstrata_types_Result_45087c4d::C1(__f0) => {
let mut v_277: Arc<String>;
v_277 = __f0;
r_278 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C1(v_277)) };
}
_ => {
__nm_trap();
}
}
}
r_280 = r_278;
}
__nm_Tstrata_types_Result_45087c4d::C1(__f0) => {
let mut v_279: Arc<String>;
v_279 = __f0;
r_280 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C1(v_279)) };
}
_ => {
__nm_trap();
}
}
}
r_282 = r_280;
}
__nm_Tstrata_types_Result_ac914ddd::C1(__f0) => {
let mut v_281: Arc<String>;
v_281 = __f0;
r_282 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C1(v_281)) };
}
_ => {
__nm_trap();
}
}
}
r_284 = r_282;
}
__nm_Tstrata_types_Result_1a60211b::C1(__f0) => {
let mut v_283: Arc<String>;
v_283 = __f0;
r_284 = Tstrata_types_Result_ef75d7ff { v: Arc::new(__nm_Tstrata_types_Result_ef75d7ff::C1(v_283)) };
}
_ => {
__nm_trap();
}
}
}
r_286 = r_284;
return r_286;
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_o5(mut v_119: Tstrata_types_Json) -> Tstd_Option_bb34ea62 {
let mut t_120: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_121: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>;
let mut t_122: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>;
let mut t_123: Tstrata_types_Result_ac914ddd;
let mut r_124: Tstd_Option_bb34ea62;
t_120 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_121 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_key_str_3c875d3e(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) };
t_122 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_f510002f { k_strata_kernel_json_de_types_ArgSource_05524e0e(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f510002f>) };
t_123 = k_strata_kernel_json_de_map_124e1bcc_u(t_120, t_121, t_122, v_119);
r_124 = Tstd_Option_bb34ea62 { v: Arc::new(__nm_Tstd_Option_bb34ea62::C1(t_123)) };
return r_124;
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_o6(mut v_128: Tstrata_types_Json) -> Tstd_Option_0636bcbe {
let mut t_129: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_130: Tstrata_types_Result_45087c4d;
let mut r_131: Tstd_Option_0636bcbe;
t_129 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_130 = k_strata_kernel_json_de_array_3951d5c8_u(t_129, v_128);
r_131 = Tstd_Option_0636bcbe { v: Arc::new(__nm_Tstd_Option_0636bcbe::C1(t_130)) };
return r_131;
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_o7(mut v_135: Tstrata_types_Json) -> Tstd_Option_0636bcbe {
let mut t_136: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_137: Tstrata_types_Result_45087c4d;
let mut r_138: Tstd_Option_0636bcbe;
t_136 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_137 = k_strata_kernel_json_de_array_3951d5c8_u(t_136, v_135);
r_138 = Tstd_Option_0636bcbe { v: Arc::new(__nm_Tstd_Option_0636bcbe::C1(t_137)) };
return r_138;
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_o8(mut v_148: Tstrata_types_Json) -> Tstd_Option_10ef3172 {
let mut t_149: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_b92b7ad2>;
let mut t_150: Tstrata_types_Result_8a259804;
let mut r_151: Tstd_Option_10ef3172;
t_149 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_b92b7ad2 { k_strata_kernel_json_de_types_AggregateId_8cc95ee0(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_b92b7ad2>) };
t_150 = k_strata_kernel_json_de_option_08f50f44_u(t_149, v_148);
r_151 = Tstd_Option_10ef3172 { v: Arc::new(__nm_Tstd_Option_10ef3172::C1(t_150)) };
return r_151;
}

pub fn k_strata_kernel_json_de_types_ViewSection_90e174e9_o9(mut v_155: Tstrata_types_Json) -> Tstd_Option_0a0e31bb {
let mut t_156: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_157: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_81c9a660>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_100025a7>>>;
let mut t_158: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>;
let mut t_159: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_81c9a660>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_100025a7>>;
let mut t_160: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_81c9a660>;
let mut t_161: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_100025a7>;
let mut t_162: Tstrata_types_Result_82beb061;
let mut r_163: Tstd_Option_0a0e31bb;
t_156 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_157 = k_strata_kernel_json_de_map_d0de35a2(t_156);
t_158 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_key_str_3c875d3e(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) };
t_159 = (&*(t_157))(t_158);
t_160 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_81c9a660 { k_strata_kernel_json_de_types_RowMark_0193f7c0(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_81c9a660>) };
t_161 = (&*(t_159))(t_160);
t_162 = k_strata_kernel_json_de_option_a6b7df99_u(t_161, v_155);
r_163 = Tstd_Option_0a0e31bb { v: Arc::new(__nm_Tstd_Option_0a0e31bb::C1(t_162)) };
return r_163;
}

struct __nm_Ks {
__nm_c0134dccd9d7a77a5: std::cell::RefCell<Option<Tstd_Option_af163e67>>,
__nm_c047909ac39820e66: std::cell::RefCell<Option<Tstd_Option_972df788>>,
__nm_c0b9d789df8baee31: std::cell::RefCell<Option<Tstrata_types_PersonalKind>>,
__nm_c0c70941ebc9111a9: std::cell::RefCell<Option<Tstd_Option_256324a5>>,
__nm_c0cc2444225195cca: std::cell::RefCell<Option<Tstd_Option_56bfc1f8>>,
__nm_c0ecaacdd52536b36: std::cell::RefCell<Option<Tstrata_types_PersonalKind>>,
__nm_c10e4b2400908d2c3: std::cell::RefCell<Option<Tstd_Option_fdc9bb68>>,
__nm_c144fb41293019ffb: std::cell::RefCell<Option<Tstd_Option_28373926>>,
__nm_c148df0f59dc6190c: std::cell::RefCell<Option<Tstd_Option_f2e77094>>,
__nm_c153b740d7c8ca5aa: std::cell::RefCell<Option<Tstd_Option_b1cf306a>>,
__nm_c15f72c34ad4b2363: std::cell::RefCell<Option<Tstd_Option_7abba205>>,
__nm_c16103859689dab33: std::cell::RefCell<Option<Tstd_Option_1e37c2cf>>,
__nm_c167a3e4642d7f31e: std::cell::RefCell<Option<Tstd_Option_adf58ac7>>,
__nm_c1b702981a87e507f: std::cell::RefCell<Option<Tstd_Option_960e8fd3>>,
__nm_c1b809acdb377caad: std::cell::RefCell<Option<Tstrata_types_AggregateKind>>,
__nm_c1cb97e7aea4839a7: std::cell::RefCell<Option<Tstd_Option_28e54c83>>,
__nm_c24f2272c6445ca66: std::cell::RefCell<Option<Tstd_Option_4754939d>>,
__nm_c250640f99e7ba8ed: std::cell::RefCell<Option<Tstd_Option_6afa7963>>,
__nm_c25ed20748078e4a5: std::cell::RefCell<Option<Tstd_Option_2ff8609c>>,
__nm_c2664c713c57c4b46: std::cell::RefCell<Option<Tstd_Option_6287af5a>>,
__nm_c27b418a23f25aac2: std::cell::RefCell<Option<Tstrata_types_Resource>>,
__nm_c29fa84ffe1abc170: std::cell::RefCell<Option<Tstrata_types_PersonalKind>>,
__nm_c2b241ca35e6451db: std::cell::RefCell<Option<Tstrata_types_PersonalKind>>,
__nm_c2c20d611f64605f5: std::cell::RefCell<Option<Tstd_Option_ac79e080>>,
__nm_c2e0f6eb174468024: std::cell::RefCell<Option<Tstd_Option_1ddf5762>>,
__nm_c2ec72ed0ae7ebf44: std::cell::RefCell<Option<Tstd_Option_e6684ec1>>,
__nm_c305df01cf8036331: std::cell::RefCell<Option<Tstd_Option_734a12ff>>,
__nm_c30c5d40f00a2c96d: std::cell::RefCell<Option<Tstrata_types_Resource>>,
__nm_c3204e47db9ea1bb6: std::cell::RefCell<Option<Tstd_Option_3db387e1>>,
__nm_c34e51c2a2ce15b84: std::cell::RefCell<Option<Tstrata_types_AggregateKind>>,
__nm_c37854f3762555568: std::cell::RefCell<Option<Tstrata_types_Action>>,
__nm_c39ca232b90a32ffe: std::cell::RefCell<Option<Tstd_Option_6f661010>>,
__nm_c434309fe84a9b99c: std::cell::RefCell<Option<Tstd_Option_cfd842d4>>,
__nm_c47aed6b0e14f986c: std::cell::RefCell<Option<Tstd_Option_a1c65d1b>>,
__nm_c48fc97941fbd1c29: std::cell::RefCell<Option<Tstrata_types_AggregateKind>>,
__nm_c4ddfc779afd4e3d6: std::cell::RefCell<Option<Tstd_Option_9b2c1158>>,
__nm_c4ee179c7a64a4e67: std::cell::RefCell<Option<Tstd_Option_aa472b9a>>,
__nm_c4f26bc2c330a73a8: std::cell::RefCell<Option<Tstd_Option_cd06b2a2>>,
__nm_c52861a0666ad2db9: std::cell::RefCell<Option<Tstrata_types_TimeBucketUnit>>,
__nm_c52c92db61504ad14: std::cell::RefCell<Option<Tstd_Option_0636bcbe>>,
__nm_c5345d20e97004160: std::cell::RefCell<Option<Tstd_Option_d2b846bf>>,
__nm_c537b1476c0707198: std::cell::RefCell<Option<Tstd_Option_be8d7282>>,
__nm_c55222d24c48abbd7: std::cell::RefCell<Option<Tstd_Option_eb5e3c8e>>,
__nm_c5766f15a8d03c1b2: std::cell::RefCell<Option<Tstd_Option_2c04f038>>,
__nm_c581ac0bc267c5cbf: std::cell::RefCell<Option<Tstrata_types_PersonalKind>>,
__nm_c5acfd7b5b8a6bf0e: std::cell::RefCell<Option<Tstrata_types_AggregateKind>>,
__nm_c6094e009b66e3134: std::cell::RefCell<Option<Tstd_Option_c9be13ba>>,
__nm_c60da6db88502bbe2: std::cell::RefCell<Option<Tstd_Option_08822b34>>,
__nm_c65a43f116819c0b1: std::cell::RefCell<Option<Tstrata_types_RetentionStart>>,
__nm_c65ad18ab9f336134: std::cell::RefCell<Option<Tstd_Option_583c48b4>>,
__nm_c67a5766cf8b0094b: std::cell::RefCell<Option<Tstd_Option_32fdea85>>,
__nm_c68a0f66f1af65e40: std::cell::RefCell<Option<Tstrata_types_AggregateKind>>,
__nm_c6c92fc132d9035b2: std::cell::RefCell<Option<Tstd_Option_d5eaeb63>>,
__nm_c7380104eb89b0e59: std::cell::RefCell<Option<Tstd_Option_0a0e31bb>>,
__nm_c772b669c3a5c9201: std::cell::RefCell<Option<Tstd_Option_89987043>>,
__nm_c787778787a8e995e: std::cell::RefCell<Option<Tstd_Option_18833224>>,
__nm_c7b2276ccfbf317bf: std::cell::RefCell<Option<Tstd_Option_e029f5cd>>,
__nm_c7bd7a75a396c3081: std::cell::RefCell<Option<Tstd_Option_efe53ae5>>,
__nm_c7d08040f59e2978b: std::cell::RefCell<Option<Tstd_Option_e67dac91>>,
__nm_c7eeb2a70cbcf174f: std::cell::RefCell<Option<Tstd_Option_fe50e6d1>>,
__nm_c86fce3aa7dcab325: std::cell::RefCell<Option<Tstrata_types_ObjectAction>>,
__nm_c8bf1f73f799a5757: std::cell::RefCell<Option<Tstrata_types_Normalisation>>,
__nm_c8d067e32915063b8: std::cell::RefCell<Option<Tstrata_types_Action>>,
__nm_c8d5ad45241275453: std::cell::RefCell<Option<Tstd_Option_1397fb54>>,
__nm_c8d709dab145e751d: std::cell::RefCell<Option<Tstrata_types_PersonalKind>>,
__nm_c8e6e865b00ecaceb: std::cell::RefCell<Option<Tstd_Option_bee9d41f>>,
__nm_c8ea61105535806c6: std::cell::RefCell<Option<Tstd_Option_ea54bddb>>,
__nm_c8ebcb35396bd7041: std::cell::RefCell<Option<Tstrata_types_PersonalKind>>,
__nm_c8f332e4dc8f6f412: std::cell::RefCell<Option<Tstrata_types_ObjectAction>>,
__nm_c93549dafc4371e72: std::cell::RefCell<Option<Tstrata_types_PersonalKind>>,
__nm_c95badf89945451fb: std::cell::RefCell<Option<Tstrata_types_ObjectAction>>,
__nm_c9a7a7c1815e3ffee: std::cell::RefCell<Option<Tstd_Option_594e27df>>,
__nm_c9ab0579caa95c46d: std::cell::RefCell<Option<Tstrata_types_Normalisation>>,
__nm_c9e379bf9c158589b: std::cell::RefCell<Option<Tstd_Option_d861ee37>>,
__nm_c9f11b76b853d90bc: std::cell::RefCell<Option<Tstd_Option_50b0918d>>,
__nm_c9f508d93c86dee33: std::cell::RefCell<Option<Tstd_Option_78ae85ed>>,
__nm_ca403c0c2c8b9247d: std::cell::RefCell<Option<Tstd_Option_0b398a7f>>,
__nm_ca5f169613ecd2a58: std::cell::RefCell<Option<Tstrata_types_RetentionStart>>,
__nm_ca6ced5531917543d: std::cell::RefCell<Option<Tstrata_types_AggregateKind>>,
__nm_ca93feb11bc843c24: std::cell::RefCell<Option<Tstd_Option_e79a6ca2>>,
__nm_caed0da2a3331d3ab: std::cell::RefCell<Option<Tstd_Option_3f3ebfd3>>,
__nm_caf90eeb759642e4c: std::cell::RefCell<Option<Tstd_Option_477ee66a>>,
__nm_cb168979bbac9ee12: std::cell::RefCell<Option<Tstd_Option_5f8060c7>>,
__nm_cb3a1ad033d2d701e: std::cell::RefCell<Option<Tstd_Option_95a49c0d>>,
__nm_cb783736cea173f42: std::cell::RefCell<Option<Tstd_Option_10ef3172>>,
__nm_cc0f9f70262e3a06d: std::cell::RefCell<Option<Tstd_Option_b41e97d4>>,
__nm_cc120bd7a76ac76d9: std::cell::RefCell<Option<Tstrata_types_ObjectAction>>,
__nm_cc5186b54e15a72a0: std::cell::RefCell<Option<Tstrata_types_PersonalKind>>,
__nm_cc5c4fd67eee07975: std::cell::RefCell<Option<Tstd_Option_d492c3dc>>,
__nm_cc60eb234f4245e21: std::cell::RefCell<Option<Tstd_Option_8d1de041>>,
__nm_cc917c36bad2dd3fb: std::cell::RefCell<Option<Tstd_Option_88884a1d>>,
__nm_ccaab0d52aaf74b74: std::cell::RefCell<Option<Tstrata_types_TimeBucketUnit>>,
__nm_cccf93e6f609840f3: std::cell::RefCell<Option<Tstd_Option_bc173aa9>>,
__nm_ccfc0a74771f0e8eb: std::cell::RefCell<Option<Tstrata_types_Resource>>,
__nm_cd19ad378b380ffae: std::cell::RefCell<Option<Tstd_Option_bb34ea62>>,
__nm_cd72e1e8604fd889c: std::cell::RefCell<Option<Tstrata_types_TimeBucketUnit>>,
__nm_cd7e907b0be59c8de: std::cell::RefCell<Option<Tstrata_types_Action>>,
__nm_cd7f6232710ce83c1: std::cell::RefCell<Option<Tstd_Option_9a3a06b6>>,
__nm_cd8553772cad69445: std::cell::RefCell<Option<Tstrata_types_Action>>,
__nm_cd96192a44811aec5: std::cell::RefCell<Option<Tstd_Option_74cdfe84>>,
__nm_cd9cb80b9fe91b513: std::cell::RefCell<Option<Tstd_Option_b0464396>>,
__nm_cdc2d3c15fea4201d: std::cell::RefCell<Option<Tstrata_types_PersonalKind>>,
__nm_ce7157f0ebc9a9589: std::cell::RefCell<Option<Tstrata_types_PersonalKind>>,
__nm_ce7554af0ee394747: std::cell::RefCell<Option<Tstd_Option_78d0d399>>,
__nm_ce976b50b3a22bcf2: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
__nm_ceb05edfd31290cd3: std::cell::RefCell<Option<Tstrata_types_DataSubject>>,
__nm_cf41e63b780d03150: std::cell::RefCell<Option<Tstrata_types_PersonalKind>>,
__nm_cf4f789ea8d153cdf: std::cell::RefCell<Option<Tstrata_types_Action>>,
__nm_cf63642b0f68bb548: std::cell::RefCell<Option<Tstd_Option_b7a94a80>>,
__nm_cf754774797bb76dc: std::cell::RefCell<Option<Tstd_Option_91fae558>>,
__nm_cfb51257b30b1894c: std::cell::RefCell<Option<Tstd_Option_1afbf9d3>>,
__nm_t00080288ac1d1621: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0028962f4666dbd0: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0251cc8ec665f151: std::cell::RefCell<Option<Arc<String>>>,
__nm_t02d14cd2362231c2: std::cell::RefCell<Option<Arc<String>>>,
__nm_t03a77ebbbdfa35e4: std::cell::RefCell<Option<Arc<String>>>,
__nm_t06468fa7a28db9a2: std::cell::RefCell<Option<Arc<String>>>,
__nm_t068f0a7ed8361bd3: std::cell::RefCell<Option<Arc<String>>>,
__nm_t06e94b1633c247df: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0822f7151675acc7: std::cell::RefCell<Option<Arc<String>>>,
__nm_t08e5c3d3622e9594: std::cell::RefCell<Option<Arc<String>>>,
__nm_t08f0939b59186bba: std::cell::RefCell<Option<Arc<String>>>,
__nm_t091fd52a74634f64: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0972914bacde1a28: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0a55504a9923757d: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0b45c49bc5bf58a8: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0bb318233ddb922b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0c93fb139185627f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0fea3d1aa29beb57: std::cell::RefCell<Option<Arc<String>>>,
__nm_t118eb1d75c9ec07e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t14bf1e3e4ed2be81: std::cell::RefCell<Option<Arc<String>>>,
__nm_t15fa2a28dd9ec0ef: std::cell::RefCell<Option<Arc<String>>>,
__nm_t16c8311090c79a7a: std::cell::RefCell<Option<Arc<String>>>,
__nm_t17f257ef7a888b42: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1a6fd7165f60f84a: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1b4348f92b7eb981: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1d1ab85876bff785: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1d694e1849029594: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2161c7a6ad8315e4: std::cell::RefCell<Option<Arc<String>>>,
__nm_t23be2c3acf8a9348: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2553fbc59d76041a: std::cell::RefCell<Option<Arc<String>>>,
__nm_t25958ba7e5a35633: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2601ca524aa52fdc: std::cell::RefCell<Option<Arc<String>>>,
__nm_t277b81231f4c8d95: std::cell::RefCell<Option<Arc<String>>>,
__nm_t28393627fe645ae4: std::cell::RefCell<Option<Arc<String>>>,
__nm_t296251c7ca48ed74: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2a76eab95a78aef3: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2b04c6083bc9ef50: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2d60b2b1a716461a: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2f69cb01e0038a13: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3274f4f4907c5246: std::cell::RefCell<Option<Arc<String>>>,
__nm_t352ad1b9619cd17d: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3aa5b753ed597178: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3d0e99ffb0fc9c95: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3d400d3b9e7b96d9: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3f7e4ecaad55dada: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4127c221ba0a7d8f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t433218495f2dcbde: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4598f97d3fb2b494: std::cell::RefCell<Option<Arc<String>>>,
__nm_t48d9220caae0810f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t48dd6552762b2e09: std::cell::RefCell<Option<Arc<String>>>,
__nm_t48f3c520149cff6d: std::cell::RefCell<Option<Arc<String>>>,
__nm_t49c81d6c346699af: std::cell::RefCell<Option<Arc<String>>>,
__nm_t49fb22fc436165b3: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4cc0b98b07ba6f66: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4eb20921f33ca459: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4ed8d0606d93fae9: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4eec5f2afc03cc18: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4fedd35a5b9918c4: std::cell::RefCell<Option<Arc<String>>>,
__nm_t514e1325cb377385: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5284ada29375b009: std::cell::RefCell<Option<Arc<String>>>,
__nm_t53cd53bceb4feb53: std::cell::RefCell<Option<Arc<String>>>,
__nm_t54e5a82a5d63fe54: std::cell::RefCell<Option<Arc<String>>>,
__nm_t58711169396ded5c: std::cell::RefCell<Option<Arc<String>>>,
__nm_t58ee0049eca94dd0: std::cell::RefCell<Option<Arc<String>>>,
__nm_t58fc7e9a57781487: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5a74633fe41362d6: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5aa4e50f893dd779: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5c2699dfcb53362e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5d21cebdbe23a6c0: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5e9f61855bce3250: std::cell::RefCell<Option<Arc<String>>>,
__nm_t606212efb0adb18f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t60cbb83b9dcc4e6b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t60d6c558390a803b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6637f98eefd5393d: std::cell::RefCell<Option<Arc<String>>>,
__nm_t66a99ee02ba02744: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6828536a8a927c96: std::cell::RefCell<Option<Arc<String>>>,
__nm_t68acc07d2c857dfe: std::cell::RefCell<Option<Arc<String>>>,
__nm_t697648e1e5a3e1cb: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6c63e3abc2afa4d9: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6ddbb70841566b0d: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6fa38287be675117: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6fdf35465648789f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t71c26546aa007f41: std::cell::RefCell<Option<Arc<String>>>,
__nm_t73e1ba5feb5a9c4d: std::cell::RefCell<Option<Arc<String>>>,
__nm_t74b467cb121e181c: std::cell::RefCell<Option<Arc<String>>>,
__nm_t759c8cc1ed64c3c2: std::cell::RefCell<Option<Arc<String>>>,
__nm_t78ef427f436ac9c1: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7aae0c8594a563b5: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7c1bc74605ff0822: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7d245b4189141b95: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7dbf7130afe2cbb6: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7de66865b572c372: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8145eac8b439b158: std::cell::RefCell<Option<Arc<String>>>,
__nm_t81b9773e69603ab2: std::cell::RefCell<Option<Arc<String>>>,
__nm_t82e6c5a08f6d9f56: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8632ec57579142db: std::cell::RefCell<Option<Arc<String>>>,
__nm_t876b87e14d052edf: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8872a3b7217a8051: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8ad371f774f48754: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8ca0c0fe8aa8c5e2: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8cfc77e752e73129: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8d53b279f1d70d53: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8e072875cd92f040: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9157f1df17d5407a: std::cell::RefCell<Option<Arc<String>>>,
__nm_t920a34e93082b25b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t92870b63664f1d9a: std::cell::RefCell<Option<Arc<String>>>,
__nm_t92f13af8cbebf301: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9314295f797c7411: std::cell::RefCell<Option<Arc<String>>>,
__nm_t96ee68cd03f2d0ec: std::cell::RefCell<Option<Arc<String>>>,
__nm_t985d74bdfb91e701: std::cell::RefCell<Option<Arc<String>>>,
__nm_t98f066b43256ae37: std::cell::RefCell<Option<Arc<String>>>,
__nm_t99445b6fcd402a7e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9a038eec1893b4f6: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9e1b3446b763ec28: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta36a90983d01a4bb: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta47c8abb316740f1: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta5022c37584ba8ba: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta503eb0f6db6bdaa: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta50ddc87433ae1e0: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta60ad34fac54a77b: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta67c27e0262e6a6e: std::cell::RefCell<Option<Arc<String>>>,
__nm_taa009a244ca756a6: std::cell::RefCell<Option<Arc<String>>>,
__nm_taa4cf068636c84c3: std::cell::RefCell<Option<Arc<String>>>,
__nm_taa69f3192b956b46: std::cell::RefCell<Option<Arc<String>>>,
__nm_taac851aa4442229d: std::cell::RefCell<Option<Arc<String>>>,
__nm_tad999cb3595f2e29: std::cell::RefCell<Option<Arc<String>>>,
__nm_tae65e0d5ecb5b2a7: std::cell::RefCell<Option<Arc<String>>>,
__nm_taf37f50cf07d7049: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb0520e1a5a85dd8e: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb1535ee18e138d45: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb24a5876733d2e89: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb258f5594d4ba130: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb499f6c82ead4f55: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb663072b74bfeb15: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb76ab85461c70eb3: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb9168f294897a0e9: std::cell::RefCell<Option<Arc<String>>>,
__nm_tba0407c8172dc2f1: std::cell::RefCell<Option<Arc<String>>>,
__nm_tbb8bf30fd8bfc41d: std::cell::RefCell<Option<Arc<String>>>,
__nm_tbccf9675ddb4e96c: std::cell::RefCell<Option<Arc<String>>>,
__nm_tbe481a2123173c0e: std::cell::RefCell<Option<Arc<String>>>,
__nm_tbefa13d98c6c6222: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc1c2a820710cca20: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc292e53da8632111: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc2a74d988dc39fe1: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc2d30be1179df9e8: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc2e7201d1774c977: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc4dd261c2c325b08: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc7767cca0977c447: std::cell::RefCell<Option<Arc<String>>>,
__nm_tca7f3c9578f6ffac: std::cell::RefCell<Option<Arc<String>>>,
__nm_tcbfb43493599edd4: std::cell::RefCell<Option<Arc<String>>>,
__nm_tcc65a358ebe2d6d4: std::cell::RefCell<Option<Arc<String>>>,
__nm_tcd03769205513095: std::cell::RefCell<Option<Arc<String>>>,
__nm_td022ee7d29a2ba41: std::cell::RefCell<Option<Arc<String>>>,
__nm_td27c081e9849017b: std::cell::RefCell<Option<Arc<String>>>,
__nm_td6b8d9a1c545a43f: std::cell::RefCell<Option<Arc<String>>>,
__nm_td7892d6cb997bf75: std::cell::RefCell<Option<Arc<String>>>,
__nm_td82a524216cefb20: std::cell::RefCell<Option<Arc<String>>>,
__nm_td8b117c35c1afc34: std::cell::RefCell<Option<Arc<String>>>,
__nm_td8b5d4beaed4cdb4: std::cell::RefCell<Option<Arc<String>>>,
__nm_td9a955d19b38d96f: std::cell::RefCell<Option<Arc<String>>>,
__nm_td9d96cb8d1dc2af2: std::cell::RefCell<Option<Arc<String>>>,
__nm_td9ffd4d1b98e3413: std::cell::RefCell<Option<Arc<String>>>,
__nm_tdaf93fff9c2ac2e5: std::cell::RefCell<Option<Arc<String>>>,
__nm_tdde0a7e9ff43c4b0: std::cell::RefCell<Option<Arc<String>>>,
__nm_tde764d969ea4017b: std::cell::RefCell<Option<Arc<String>>>,
__nm_tdee2682da2e8ecd8: std::cell::RefCell<Option<Arc<String>>>,
__nm_tdf174922d38a9e92: std::cell::RefCell<Option<Arc<String>>>,
__nm_te14da5a8a3fdd277: std::cell::RefCell<Option<Arc<String>>>,
__nm_te1e456b831e8978e: std::cell::RefCell<Option<Arc<String>>>,
__nm_te28b950d8c7e756a: std::cell::RefCell<Option<Arc<String>>>,
__nm_te2ccc53d2c9bff97: std::cell::RefCell<Option<Arc<String>>>,
__nm_te38a639468ae3981: std::cell::RefCell<Option<Arc<String>>>,
__nm_te3b982020e420230: std::cell::RefCell<Option<Arc<String>>>,
__nm_te419bbbe292df03b: std::cell::RefCell<Option<Arc<String>>>,
__nm_te654866c8ae40c16: std::cell::RefCell<Option<Arc<String>>>,
__nm_te6f22651150b4177: std::cell::RefCell<Option<Arc<String>>>,
__nm_tea36f69bb5c793b6: std::cell::RefCell<Option<Arc<String>>>,
__nm_teac0804f4a502ccb: std::cell::RefCell<Option<Arc<String>>>,
__nm_teac6c07bdd4bdac9: std::cell::RefCell<Option<Arc<String>>>,
__nm_tead8a6bef35c2804: std::cell::RefCell<Option<Arc<String>>>,
__nm_teb79b8839102eddf: std::cell::RefCell<Option<Arc<String>>>,
__nm_teb7f746cf12280ef: std::cell::RefCell<Option<Arc<String>>>,
__nm_tec5dfbde852a1a84: std::cell::RefCell<Option<Arc<String>>>,
__nm_tecb33fca1e10cfc7: std::cell::RefCell<Option<Arc<String>>>,
__nm_tecc58eeb14bc3d1c: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf0cc36e28a261099: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf1bc5df6ef05d80c: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf2d37bab0f25f355: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf3f8f96fae6e76bf: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf48f99093085d72a: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf496d955f1887b2c: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf74b34e4b009b46a: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf8ef6057990d8424: std::cell::RefCell<Option<Arc<String>>>,
__nm_tfb4ab9dc95bbb5e5: std::cell::RefCell<Option<Arc<String>>>,
__nm_tfb57c70901b14bad: std::cell::RefCell<Option<Arc<String>>>,
__nm_tfc254c874bc77c8c: std::cell::RefCell<Option<Arc<String>>>,
__nm_tfc85e684736b46aa: std::cell::RefCell<Option<Arc<String>>>,
__nm_tfde4253a55b7c4de: std::cell::RefCell<Option<Arc<String>>>,
__nm_tff7f782984de6f2c: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_json_de_types_Action_64bc68af_k49882dd5: std::cell::RefCell<Option<Tstrata_types_Result_5e924abe>>,
k_strata_kernel_json_de_types_Action_64bc68af_k4f26d23e: std::cell::RefCell<Option<Tstrata_types_Result_5e924abe>>,
k_strata_kernel_json_de_types_Action_64bc68af_kaacd4579: std::cell::RefCell<Option<Tstrata_types_Result_5e924abe>>,
k_strata_kernel_json_de_types_Action_64bc68af_kc42327da: std::cell::RefCell<Option<Tstrata_types_Result_5e924abe>>,
k_strata_kernel_json_de_types_Action_64bc68af_kc5c87dc4: std::cell::RefCell<Option<Tstrata_types_Result_5e924abe>>,
k_strata_kernel_json_de_types_Action_64bc68af_kf11552a5: std::cell::RefCell<Option<Tstrata_types_Result_5e924abe>>,
k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k1e7cacef: std::cell::RefCell<Option<Tstrata_types_Result_b92b7ad2>>,
k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k2fb22998: std::cell::RefCell<Option<Tstrata_types_Result_6fef6581>>,
k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k409790ce: std::cell::RefCell<Option<Tstrata_types_Result_d3d5c62b>>,
k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k5ae61c76: std::cell::RefCell<Option<Tstrata_types_Result_248e2173>>,
k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k6910f983: std::cell::RefCell<Option<Tstrata_types_Result_cb42b998>>,
k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k8593bdf0: std::cell::RefCell<Option<Tstrata_types_Result_af9d5fe1>>,
k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k88ce5e02: std::cell::RefCell<Option<Tstrata_types_Result_248e2173>>,
k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k9c72fa5d: std::cell::RefCell<Option<Tstrata_types_Result_b92b7ad2>>,
k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kb72de8aa: std::cell::RefCell<Option<Tstrata_types_Result_f41683d1>>,
k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kb9009bdd: std::cell::RefCell<Option<Tstrata_types_Result_a2423d7d>>,
k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kc8a98bce: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_c93ae201>>>>,
k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kd362a328: std::cell::RefCell<Option<Tstrata_types_Result_f41683d1>>,
k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kf5534fdb: std::cell::RefCell<Option<Tstrata_types_Result_d3d5c62b>>,
k_strata_kernel_json_de_types_AggregateKin_1ce56349_k14466bab: std::cell::RefCell<Option<Tstrata_types_Result_d3d5c62b>>,
k_strata_kernel_json_de_types_AggregateKin_1ce56349_k1b210aee: std::cell::RefCell<Option<Tstrata_types_Result_d3d5c62b>>,
k_strata_kernel_json_de_types_AggregateKin_1ce56349_k2aad82a1: std::cell::RefCell<Option<Tstrata_types_Result_d3d5c62b>>,
k_strata_kernel_json_de_types_AggregateKin_1ce56349_k39fe85f7: std::cell::RefCell<Option<Tstrata_types_Result_d3d5c62b>>,
k_strata_kernel_json_de_types_AggregateKin_1ce56349_k47cf3c90: std::cell::RefCell<Option<Tstrata_types_Result_d3d5c62b>>,
k_strata_kernel_json_de_types_AggregateKin_1ce56349_k5627824e: std::cell::RefCell<Option<Tstrata_types_Result_d3d5c62b>>,
k_strata_kernel_json_de_types_AggregateKin_1ce56349_k6da8b5a0: std::cell::RefCell<Option<Tstrata_types_Result_d3d5c62b>>,
k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k2275b030: std::cell::RefCell<Option<Tstrata_types_Result_51e0da99>>,
k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k2d1c1889: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_c93ae201>>>>,
k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k6dccbdb6: std::cell::RefCell<Option<Tstrata_types_Result_0b3adb3f>>,
k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k91cc0b9f: std::cell::RefCell<Option<Tstrata_types_Result_bf59562b>>,
k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_ka5424b7b: std::cell::RefCell<Option<Tstrata_types_Result_0b3adb3f>>,
k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kc23ca501: std::cell::RefCell<Option<Tstrata_types_Result_51e0da99>>,
k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kef59077f: std::cell::RefCell<Option<Tstrata_types_Result_bf59562b>>,
k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k3c480960: std::cell::RefCell<Option<Tstrata_types_Result_fda84735>>,
k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k53c6ba25: std::cell::RefCell<Option<Tstrata_types_Result_1a5dca73>>,
k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k6f5ff759: std::cell::RefCell<Option<Tstrata_types_Result_1a5dca73>>,
k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_kcf154977: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_c93ae201>>>>,
k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_kf78b7f7f: std::cell::RefCell<Option<Tstrata_types_Result_1a5dca73>>,
k_strata_kernel_json_de_types_FieldDef_b629df55_k015123db: std::cell::RefCell<Option<Tstrata_types_Result_9bdaa3c9>>,
k_strata_kernel_json_de_types_FieldDef_b629df55_k022ad80c: std::cell::RefCell<Option<Tstrata_types_Result_f41683d1>>,
k_strata_kernel_json_de_types_FieldDef_b629df55_k0b15f787: std::cell::RefCell<Option<Tstrata_types_Result_9f986ba3>>,
k_strata_kernel_json_de_types_FieldDef_b629df55_k26b28352: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_c93ae201>>>>,
k_strata_kernel_json_de_types_FieldDef_b629df55_k32b2102f: std::cell::RefCell<Option<Tstrata_types_Result_1042a4df>>,
k_strata_kernel_json_de_types_FieldDef_b629df55_k3826a223: std::cell::RefCell<Option<Tstrata_types_Result_bf59562b>>,
k_strata_kernel_json_de_types_FieldDef_b629df55_k5d50384f: std::cell::RefCell<Option<Tstrata_types_Result_f41683d1>>,
k_strata_kernel_json_de_types_FieldDef_b629df55_k6bf04e1f: std::cell::RefCell<Option<Tstrata_types_Result_1042a4df>>,
k_strata_kernel_json_de_types_FieldDef_b629df55_k6f25423b: std::cell::RefCell<Option<Tstrata_types_Result_fda84735>>,
k_strata_kernel_json_de_types_FieldDef_b629df55_k742e329d: std::cell::RefCell<Option<Tstrata_types_Result_9f986ba3>>,
k_strata_kernel_json_de_types_FieldDef_b629df55_k84a8c168: std::cell::RefCell<Option<Tstrata_types_Result_fda84735>>,
k_strata_kernel_json_de_types_FieldDef_b629df55_k95cda044: std::cell::RefCell<Option<Tstrata_types_Result_f41683d1>>,
k_strata_kernel_json_de_types_FieldDef_b629df55_ka014034a: std::cell::RefCell<Option<Tstrata_types_Result_40bdbe92>>,
k_strata_kernel_json_de_types_FieldDef_b629df55_ke1ef5f1e: std::cell::RefCell<Option<Tstrata_types_Result_f41683d1>>,
k_strata_kernel_json_de_types_FieldDef_b629df55_kecc4f566: std::cell::RefCell<Option<Tstrata_types_Result_bf59562b>>,
k_strata_kernel_json_de_types_IndexPositio_97e2a326_k5707f4d1: std::cell::RefCell<Option<Tstrata_types_Result_79d3f3e4>>,
k_strata_kernel_json_de_types_IndexPositio_97e2a326_k66c436b8: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_c93ae201>>>>,
k_strata_kernel_json_de_types_IndexPositio_97e2a326_k7bbafe84: std::cell::RefCell<Option<Tstrata_types_Result_79d3f3e4>>,
k_strata_kernel_json_de_types_IndexPositio_97e2a326_kb55b94d5: std::cell::RefCell<Option<Tstrata_types_Result_fb6d630f>>,
k_strata_kernel_json_de_types_IndexPositio_97e2a326_kd82821da: std::cell::RefCell<Option<Tstrata_types_Result_fb6d630f>>,
k_strata_kernel_json_de_types_Normalisatio_b07758c1_k17440d2c: std::cell::RefCell<Option<Tstrata_types_Result_6e967904>>,
k_strata_kernel_json_de_types_Normalisatio_b07758c1_k2e3694e3: std::cell::RefCell<Option<Tstrata_types_Result_6e967904>>,
k_strata_kernel_json_de_types_Normalisatio_b07758c1_k2e3b8fcd: std::cell::RefCell<Option<Tstrata_types_Result_6e967904>>,
k_strata_kernel_json_de_types_ObjectAction_cda21969_k00b376b7: std::cell::RefCell<Option<Tstrata_types_Result_3ca6d467>>,
k_strata_kernel_json_de_types_ObjectAction_cda21969_k1f2e3bf0: std::cell::RefCell<Option<Tstrata_types_Result_3ca6d467>>,
k_strata_kernel_json_de_types_ObjectAction_cda21969_k56914f8a: std::cell::RefCell<Option<Tstrata_types_Result_3ca6d467>>,
k_strata_kernel_json_de_types_ObjectAction_cda21969_k9ebd2ed3: std::cell::RefCell<Option<Tstrata_types_Result_3ca6d467>>,
k_strata_kernel_json_de_types_ObjectAction_cda21969_kcbeda306: std::cell::RefCell<Option<Tstrata_types_Result_3ca6d467>>,
k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k053ffb65: std::cell::RefCell<Option<Tstrata_types_Result_25655588>>,
k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k0e6c5f12: std::cell::RefCell<Option<Tstrata_types_Result_6cc3b16c>>,
k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k14430a48: std::cell::RefCell<Option<Tstrata_types_Result_a483b3ec>>,
k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k15d56161: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_c93ae201>>>>,
k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k1e54398e: std::cell::RefCell<Option<Tstrata_types_Result_de5dc58e>>,
k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k273dd4e3: std::cell::RefCell<Option<Tstrata_types_Result_b0cdcc13>>,
k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k3a8f768c: std::cell::RefCell<Option<Tstrata_types_Result_bf59562b>>,
k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k5dd09834: std::cell::RefCell<Option<Tstrata_types_Result_bf59562b>>,
k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k61fbd9ea: std::cell::RefCell<Option<Tstrata_types_Result_b458f903>>,
k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k676809c8: std::cell::RefCell<Option<Tstrata_types_Result_af4f4cf7>>,
k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_ka1f6bef1: std::cell::RefCell<Option<Tstrata_types_Result_de5dc58e>>,
k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_ka2dc196c: std::cell::RefCell<Option<Tstrata_types_Result_b458f903>>,
k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kc812eb32: std::cell::RefCell<Option<Tstrata_types_Result_ea449559>>,
k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kce5b5d0a: std::cell::RefCell<Option<Tstrata_types_Result_af9d5fe1>>,
k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kf347c4ce: std::cell::RefCell<Option<Tstrata_types_Result_25655588>>,
k_strata_kernel_json_de_types_OrderKey_c221357f_k18f575f3: std::cell::RefCell<Option<Tstrata_types_Result_f41683d1>>,
k_strata_kernel_json_de_types_OrderKey_c221357f_k446702da: std::cell::RefCell<Option<Tstrata_types_Result_bf59562b>>,
k_strata_kernel_json_de_types_OrderKey_c221357f_k89e40adf: std::cell::RefCell<Option<Tstrata_types_Result_f41683d1>>,
k_strata_kernel_json_de_types_OrderKey_c221357f_ka0eb25cd: std::cell::RefCell<Option<Tstrata_types_Result_bf59562b>>,
k_strata_kernel_json_de_types_OrderKey_c221357f_kd793744c: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_c93ae201>>>>,
k_strata_kernel_json_de_types_Permission_1770cb94_k38882d62: std::cell::RefCell<Option<Tstrata_types_Result_bc233240>>,
k_strata_kernel_json_de_types_Permission_1770cb94_k40d5741a: std::cell::RefCell<Option<Tstrata_types_Result_2a77e3f6>>,
k_strata_kernel_json_de_types_Permission_1770cb94_k61bf4727: std::cell::RefCell<Option<Tstrata_types_Result_b458f903>>,
k_strata_kernel_json_de_types_Permission_1770cb94_k902ae658: std::cell::RefCell<Option<Tstrata_types_Result_bc233240>>,
k_strata_kernel_json_de_types_Permission_1770cb94_kc13319cd: std::cell::RefCell<Option<Tstrata_types_Result_bc233240>>,
k_strata_kernel_json_de_types_Permission_1770cb94_kf342f14c: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_c93ae201>>>>,
k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k0c91dea4: std::cell::RefCell<Option<Tstrata_types_Result_358b5592>>,
k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k29d4cad9: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_c93ae201>>>>,
k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k2be8e4a9: std::cell::RefCell<Option<Tstrata_types_Result_358b5592>>,
k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k5b66f6e4: std::cell::RefCell<Option<Tstrata_types_Result_1a5dca73>>,
k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k6f3abf9d: std::cell::RefCell<Option<Tstrata_types_Result_f41683d1>>,
k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k7ffa4e37: std::cell::RefCell<Option<Tstrata_types_Result_f41683d1>>,
k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_kbadece06: std::cell::RefCell<Option<Tstrata_types_Result_1a5dca73>>,
k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k1b92bff1: std::cell::RefCell<Option<Tstrata_types_Result_358b5592>>,
k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k2581304c: std::cell::RefCell<Option<Tstrata_types_Result_358b5592>>,
k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k3bb6edb9: std::cell::RefCell<Option<Tstrata_types_Result_358b5592>>,
k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k3ed74cb1: std::cell::RefCell<Option<Tstrata_types_Result_358b5592>>,
k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k536a69e2: std::cell::RefCell<Option<Tstrata_types_Result_358b5592>>,
k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k82f917af: std::cell::RefCell<Option<Tstrata_types_Result_358b5592>>,
k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kaafcc5a3: std::cell::RefCell<Option<Tstrata_types_Result_358b5592>>,
k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kc61b3fb5: std::cell::RefCell<Option<Tstrata_types_Result_358b5592>>,
k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kc8a2544c: std::cell::RefCell<Option<Tstrata_types_Result_358b5592>>,
k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kccbcb28e: std::cell::RefCell<Option<Tstrata_types_Result_358b5592>>,
k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kdbdcef10: std::cell::RefCell<Option<Tstrata_types_Result_358b5592>>,
k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kf5b91987: std::cell::RefCell<Option<Tstrata_types_Result_358b5592>>,
k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kfb9c1fb5: std::cell::RefCell<Option<Tstrata_types_Result_358b5592>>,
k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k30b285a8: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_c93ae201>>>>,
k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k4874bf81: std::cell::RefCell<Option<Tstrata_types_Result_9f986ba3>>,
k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k523c1e1d: std::cell::RefCell<Option<Tstrata_types_Result_5d158359>>,
k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k5f2d1af3: std::cell::RefCell<Option<Tstrata_types_Result_83f102d8>>,
k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k6c7c936d: std::cell::RefCell<Option<Tstrata_types_Result_165047e6>>,
k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k8bdeeae1: std::cell::RefCell<Option<Tstrata_types_Result_165047e6>>,
k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kbe997276: std::cell::RefCell<Option<Tstrata_types_Result_c643d33e>>,
k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kc08a9dd4: std::cell::RefCell<Option<Tstrata_types_Result_83f102d8>>,
k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kc4fa8ac0: std::cell::RefCell<Option<Tstrata_types_Result_5d158359>>,
k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_ke315855b: std::cell::RefCell<Option<Tstrata_types_Result_9f986ba3>>,
k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kea58b716: std::cell::RefCell<Option<Tstrata_types_Result_c643d33e>>,
k_strata_kernel_json_de_types_PublicationD_f9560b7c_k02a56648: std::cell::RefCell<Option<Tstrata_types_Result_d2fe202b>>,
k_strata_kernel_json_de_types_PublicationD_f9560b7c_k3702b72c: std::cell::RefCell<Option<Tstrata_types_Result_bf59562b>>,
k_strata_kernel_json_de_types_PublicationD_f9560b7c_k43b1b5bc: std::cell::RefCell<Option<Tstrata_types_Result_fda84735>>,
k_strata_kernel_json_de_types_PublicationD_f9560b7c_k5c696f25: std::cell::RefCell<Option<Tstrata_types_Result_fda84735>>,
k_strata_kernel_json_de_types_PublicationD_f9560b7c_k79276d53: std::cell::RefCell<Option<Tstrata_types_Result_af9d5fe1>>,
k_strata_kernel_json_de_types_PublicationD_f9560b7c_ka2f073e6: std::cell::RefCell<Option<Tstrata_types_Result_bf59562b>>,
k_strata_kernel_json_de_types_PublicationD_f9560b7c_kb472aeca: std::cell::RefCell<Option<Tstrata_types_Result_bf59562b>>,
k_strata_kernel_json_de_types_PublicationD_f9560b7c_kcd94ba19: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_c93ae201>>>>,
k_strata_kernel_json_de_types_PublicationD_f9560b7c_kdc4d07dd: std::cell::RefCell<Option<Tstrata_types_Result_bf59562b>>,
k_strata_kernel_json_de_types_PublicationD_f9560b7c_ke8a8a151: std::cell::RefCell<Option<Tstrata_types_Result_bf59562b>>,
k_strata_kernel_json_de_types_PublicationD_f9560b7c_keabf8532: std::cell::RefCell<Option<Tstrata_types_Result_bf59562b>>,
k_strata_kernel_json_de_types_PublicationD_f9560b7c_kf5b4eff3: std::cell::RefCell<Option<Tstrata_types_Result_a266d81e>>,
k_strata_kernel_json_de_types_QueryDef_263b3b8e_k0dc7b569: std::cell::RefCell<Option<Tstrata_types_Result_0debdeea>>,
k_strata_kernel_json_de_types_QueryDef_263b3b8e_k36abb231: std::cell::RefCell<Option<Tstrata_types_Result_9f986ba3>>,
k_strata_kernel_json_de_types_QueryDef_263b3b8e_k3c510e54: std::cell::RefCell<Option<Tstrata_types_Result_b458f903>>,
k_strata_kernel_json_de_types_QueryDef_263b3b8e_k3e7a8084: std::cell::RefCell<Option<Tstrata_types_Result_9f986ba3>>,
k_strata_kernel_json_de_types_QueryDef_263b3b8e_k43397f77: std::cell::RefCell<Option<Tstrata_types_Result_1a60211b>>,
k_strata_kernel_json_de_types_QueryDef_263b3b8e_k46ea2341: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_c93ae201>>>>,
k_strata_kernel_json_de_types_QueryDef_263b3b8e_k5c15a11a: std::cell::RefCell<Option<Tstrata_types_Result_1a60211b>>,
k_strata_kernel_json_de_types_QueryDef_263b3b8e_k6f46cb85: std::cell::RefCell<Option<Tstrata_types_Result_8ab5c1dc>>,
k_strata_kernel_json_de_types_QueryDef_263b3b8e_k741358f3: std::cell::RefCell<Option<Tstrata_types_Result_cb42b998>>,
k_strata_kernel_json_de_types_QueryDef_263b3b8e_k76b67f04: std::cell::RefCell<Option<Tstrata_types_Result_8ab5c1dc>>,
k_strata_kernel_json_de_types_QueryDef_263b3b8e_k7978adb4: std::cell::RefCell<Option<Tstrata_types_Result_cb42b998>>,
k_strata_kernel_json_de_types_QueryDef_263b3b8e_ka8266938: std::cell::RefCell<Option<Tstrata_types_Result_b0cdcc13>>,
k_strata_kernel_json_de_types_QueryDef_263b3b8e_kb56c3651: std::cell::RefCell<Option<Tstrata_types_Result_0debdeea>>,
k_strata_kernel_json_de_types_QueryDef_263b3b8e_kb81d2416: std::cell::RefCell<Option<Tstrata_types_Result_b458f903>>,
k_strata_kernel_json_de_types_QueryDef_263b3b8e_kc6835540: std::cell::RefCell<Option<Tstrata_types_Result_abb4b459>>,
k_strata_kernel_json_de_types_QueryDef_263b3b8e_kef55a572: std::cell::RefCell<Option<Tstrata_types_Result_358e0e88>>,
k_strata_kernel_json_de_types_Resource_2c6aaa6f_k4e97199d: std::cell::RefCell<Option<Tstrata_types_Result_3c2432f4>>,
k_strata_kernel_json_de_types_Resource_2c6aaa6f_k544fdecc: std::cell::RefCell<Option<Tstrata_types_Result_c643d33e>>,
k_strata_kernel_json_de_types_Resource_2c6aaa6f_k54ddc8e8: std::cell::RefCell<Option<Tstrata_types_Result_c643d33e>>,
k_strata_kernel_json_de_types_Resource_2c6aaa6f_k785f825f: std::cell::RefCell<Option<Tstrata_types_Result_c643d33e>>,
k_strata_kernel_json_de_types_Resource_2c6aaa6f_k7b24315b: std::cell::RefCell<Option<Tstrata_types_Result_c643d33e>>,
k_strata_kernel_json_de_types_Resource_2c6aaa6f_k91ad9683: std::cell::RefCell<Option<Tstrata_types_Result_c643d33e>>,
k_strata_kernel_json_de_types_Resource_2c6aaa6f_kc5d884cc: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_c93ae201>>>>,
k_strata_kernel_json_de_types_Resource_2c6aaa6f_kcdff23f8: std::cell::RefCell<Option<Tstrata_types_Result_c643d33e>>,
k_strata_kernel_json_de_types_RetentionRul_ab04170a_k102606b2: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_c93ae201>>>>,
k_strata_kernel_json_de_types_RetentionRul_ab04170a_k2d51d75f: std::cell::RefCell<Option<Tstrata_types_Result_248e2173>>,
k_strata_kernel_json_de_types_RetentionRul_ab04170a_k4e077e02: std::cell::RefCell<Option<Tstrata_types_Result_248e2173>>,
k_strata_kernel_json_de_types_RetentionRul_ab04170a_kbdb999bb: std::cell::RefCell<Option<Tstrata_types_Result_d1c4a92a>>,
k_strata_kernel_json_de_types_RetentionRul_ab04170a_kf6f78ea0: std::cell::RefCell<Option<Tstrata_types_Result_d1c4a92a>>,
k_strata_kernel_json_de_types_RetentionSta_e2b37941_k2544c8cb: std::cell::RefCell<Option<Tstrata_types_Result_fda84735>>,
k_strata_kernel_json_de_types_RetentionSta_e2b37941_k847341e3: std::cell::RefCell<Option<Tstrata_types_Result_d1c4a92a>>,
k_strata_kernel_json_de_types_RetentionSta_e2b37941_kb9d45279: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_c93ae201>>>>,
k_strata_kernel_json_de_types_RetentionSta_e2b37941_kd6494680: std::cell::RefCell<Option<Tstrata_types_Result_d1c4a92a>>,
k_strata_kernel_json_de_types_RetentionSta_e2b37941_kdfb746f7: std::cell::RefCell<Option<Tstrata_types_Result_d1c4a92a>>,
k_strata_kernel_json_de_types_RetentionSta_e2b37941_ke4d1575f: std::cell::RefCell<Option<Tstrata_types_Result_d1c4a92a>>,
k_strata_kernel_json_de_types_RoleDef_278fae36_k0084bd80: std::cell::RefCell<Option<Tstrata_types_Result_165047e6>>,
k_strata_kernel_json_de_types_RoleDef_278fae36_k2c40854e: std::cell::RefCell<Option<Tstrata_types_Result_bf59562b>>,
k_strata_kernel_json_de_types_RoleDef_278fae36_k5f025a0d: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_c93ae201>>>>,
k_strata_kernel_json_de_types_RoleDef_278fae36_kbfa7999c: std::cell::RefCell<Option<Tstrata_types_Result_bf59562b>>,
k_strata_kernel_json_de_types_RoleDef_278fae36_kce550d3d: std::cell::RefCell<Option<Tstrata_types_Result_165047e6>>,
k_strata_kernel_json_de_types_RowJoin_534dff22_k412fb9a3: std::cell::RefCell<Option<Tstrata_types_Result_bf59562b>>,
k_strata_kernel_json_de_types_RowJoin_534dff22_k42de77b8: std::cell::RefCell<Option<Tstrata_types_Result_b92b7ad2>>,
k_strata_kernel_json_de_types_RowJoin_534dff22_k4bea859c: std::cell::RefCell<Option<Tstrata_types_Result_1a60211b>>,
k_strata_kernel_json_de_types_RowJoin_534dff22_k514eb28d: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_c93ae201>>>>,
k_strata_kernel_json_de_types_RowJoin_534dff22_k69ccf2f7: std::cell::RefCell<Option<Tstrata_types_Result_1a60211b>>,
k_strata_kernel_json_de_types_RowJoin_534dff22_k8935c275: std::cell::RefCell<Option<Tstrata_types_Result_bf59562b>>,
k_strata_kernel_json_de_types_RowJoin_534dff22_ka18f9c98: std::cell::RefCell<Option<Tstrata_types_Result_8d53c40a>>,
k_strata_kernel_json_de_types_RowJoin_534dff22_kd4fdb0fe: std::cell::RefCell<Option<Tstrata_types_Result_b92b7ad2>>,
k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k22992beb: std::cell::RefCell<Option<Tstrata_types_Result_e3ca5eeb>>,
k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k796300db: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_c93ae201>>>>,
k_strata_kernel_json_de_types_SummaryDecl_befe78fd_ke27b96c8: std::cell::RefCell<Option<Tstrata_types_Result_e3ca5eeb>>,
k_strata_kernel_json_de_types_SummaryDecl_befe78fd_kfbca0a9c: std::cell::RefCell<Option<Tstrata_types_Result_cb42b998>>,
k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k13b12924: std::cell::RefCell<Option<Tstrata_types_Result_f07cb818>>,
k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k230c6fd1: std::cell::RefCell<Option<Tstrata_types_Result_f07cb818>>,
k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k939e62ee: std::cell::RefCell<Option<Tstrata_types_Result_f07cb818>>,
k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_kfbeaea9f: std::cell::RefCell<Option<Tstrata_types_Result_f07cb818>>,
k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k07b7905a: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_c93ae201>>>>,
k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k5aa1b706: std::cell::RefCell<Option<Tstrata_types_Result_87e562e5>>,
k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k72ffb9c9: std::cell::RefCell<Option<Tstrata_types_Result_cb42b998>>,
k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k980cf8bc: std::cell::RefCell<Option<Tstrata_types_Result_f07cb818>>,
k_strata_kernel_json_de_types_TimeBucket_3c4baba3_kcf4ace80: std::cell::RefCell<Option<Tstrata_types_Result_f07cb818>>,
k_strata_kernel_json_de_types_TreeDef_c0077f48_k2dded1b6: std::cell::RefCell<Option<Tstrata_types_Result_bf59562b>>,
k_strata_kernel_json_de_types_TreeDef_c0077f48_k419c0833: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_c93ae201>>>>,
k_strata_kernel_json_de_types_TreeDef_c0077f48_k8e5bd7b6: std::cell::RefCell<Option<Tstrata_types_Result_bf59562b>>,
k_strata_kernel_json_de_types_TreeDef_c0077f48_kaf433a2b: std::cell::RefCell<Option<Tstrata_types_Result_bf59562b>>,
k_strata_kernel_json_de_types_TreeDef_c0077f48_kb5db17e0: std::cell::RefCell<Option<Tstrata_types_Result_248e2173>>,
k_strata_kernel_json_de_types_TreeDef_c0077f48_kd66acae3: std::cell::RefCell<Option<Tstrata_types_Result_248e2173>>,
k_strata_kernel_json_de_types_TreeDef_c0077f48_kdf16d699: std::cell::RefCell<Option<Tstrata_types_Result_bf59562b>>,
k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k2a2c8209: std::cell::RefCell<Option<Tstrata_types_Result_bf59562b>>,
k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k5edc9541: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_c93ae201>>>>,
k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k98b910ba: std::cell::RefCell<Option<Tstrata_types_Result_0b3adb3f>>,
k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_ka0e368d6: std::cell::RefCell<Option<Tstrata_types_Result_45087c4d>>,
k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kbbe387d3: std::cell::RefCell<Option<Tstrata_types_Result_bf59562b>>,
k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kc4721c0b: std::cell::RefCell<Option<Tstrata_types_Result_0b3adb3f>>,
k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kcd139ed5: std::cell::RefCell<Option<Tstrata_types_Result_45087c4d>>,
k_strata_kernel_json_de_types_ViewDef_57ac0040_k80e79534: std::cell::RefCell<Option<Tstrata_types_Result_bf59562b>>,
k_strata_kernel_json_de_types_ViewDef_57ac0040_k95dfcc7a: std::cell::RefCell<Option<Tstrata_types_Result_bf59562b>>,
k_strata_kernel_json_de_types_ViewDef_57ac0040_ka6b7df87: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_c93ae201>>>>,
k_strata_kernel_json_de_types_ViewDef_57ac0040_kdcca8fec: std::cell::RefCell<Option<Tstrata_types_Result_9fde56c7>>,
k_strata_kernel_json_de_types_ViewDef_57ac0040_kfda52a21: std::cell::RefCell<Option<Tstrata_types_Result_8e211b41>>,
k_strata_kernel_json_de_types_ViewSection_90e174e9_k04124f41: std::cell::RefCell<Option<Tstrata_types_Result_45087c4d>>,
k_strata_kernel_json_de_types_ViewSection_90e174e9_k1b406b01: std::cell::RefCell<Option<Tstrata_types_Result_ac914ddd>>,
k_strata_kernel_json_de_types_ViewSection_90e174e9_kaffbfea5: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_c93ae201>>>>,
k_strata_kernel_json_de_types_ViewSection_90e174e9_ke1d8688c: std::cell::RefCell<Option<Tstrata_types_Result_45087c4d>>,
k_strata_kernel_json_de_types_ViewSection_90e174e9_kef3e9863: std::cell::RefCell<Option<Tstrata_types_Result_f41683d1>>,
k_strata_kernel_json_de_types_ViewSection_90e174e9_kff211b4b: std::cell::RefCell<Option<Tstrata_types_Result_1a60211b>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_c0134dccd9d7a77a5: std::cell::RefCell::new(None), __nm_c047909ac39820e66: std::cell::RefCell::new(None), __nm_c0b9d789df8baee31: std::cell::RefCell::new(None), __nm_c0c70941ebc9111a9: std::cell::RefCell::new(None), __nm_c0cc2444225195cca: std::cell::RefCell::new(None), __nm_c0ecaacdd52536b36: std::cell::RefCell::new(None), __nm_c10e4b2400908d2c3: std::cell::RefCell::new(None), __nm_c144fb41293019ffb: std::cell::RefCell::new(None), __nm_c148df0f59dc6190c: std::cell::RefCell::new(None), __nm_c153b740d7c8ca5aa: std::cell::RefCell::new(None), __nm_c15f72c34ad4b2363: std::cell::RefCell::new(None), __nm_c16103859689dab33: std::cell::RefCell::new(None), __nm_c167a3e4642d7f31e: std::cell::RefCell::new(None), __nm_c1b702981a87e507f: std::cell::RefCell::new(None), __nm_c1b809acdb377caad: std::cell::RefCell::new(None), __nm_c1cb97e7aea4839a7: std::cell::RefCell::new(None), __nm_c24f2272c6445ca66: std::cell::RefCell::new(None), __nm_c250640f99e7ba8ed: std::cell::RefCell::new(None), __nm_c25ed20748078e4a5: std::cell::RefCell::new(None), __nm_c2664c713c57c4b46: std::cell::RefCell::new(None), __nm_c27b418a23f25aac2: std::cell::RefCell::new(None), __nm_c29fa84ffe1abc170: std::cell::RefCell::new(None), __nm_c2b241ca35e6451db: std::cell::RefCell::new(None), __nm_c2c20d611f64605f5: std::cell::RefCell::new(None), __nm_c2e0f6eb174468024: std::cell::RefCell::new(None), __nm_c2ec72ed0ae7ebf44: std::cell::RefCell::new(None), __nm_c305df01cf8036331: std::cell::RefCell::new(None), __nm_c30c5d40f00a2c96d: std::cell::RefCell::new(None), __nm_c3204e47db9ea1bb6: std::cell::RefCell::new(None), __nm_c34e51c2a2ce15b84: std::cell::RefCell::new(None), __nm_c37854f3762555568: std::cell::RefCell::new(None), __nm_c39ca232b90a32ffe: std::cell::RefCell::new(None), __nm_c434309fe84a9b99c: std::cell::RefCell::new(None), __nm_c47aed6b0e14f986c: std::cell::RefCell::new(None), __nm_c48fc97941fbd1c29: std::cell::RefCell::new(None), __nm_c4ddfc779afd4e3d6: std::cell::RefCell::new(None), __nm_c4ee179c7a64a4e67: std::cell::RefCell::new(None), __nm_c4f26bc2c330a73a8: std::cell::RefCell::new(None), __nm_c52861a0666ad2db9: std::cell::RefCell::new(None), __nm_c52c92db61504ad14: std::cell::RefCell::new(None), __nm_c5345d20e97004160: std::cell::RefCell::new(None), __nm_c537b1476c0707198: std::cell::RefCell::new(None), __nm_c55222d24c48abbd7: std::cell::RefCell::new(None), __nm_c5766f15a8d03c1b2: std::cell::RefCell::new(None), __nm_c581ac0bc267c5cbf: std::cell::RefCell::new(None), __nm_c5acfd7b5b8a6bf0e: std::cell::RefCell::new(None), __nm_c6094e009b66e3134: std::cell::RefCell::new(None), __nm_c60da6db88502bbe2: std::cell::RefCell::new(None), __nm_c65a43f116819c0b1: std::cell::RefCell::new(None), __nm_c65ad18ab9f336134: std::cell::RefCell::new(None), __nm_c67a5766cf8b0094b: std::cell::RefCell::new(None), __nm_c68a0f66f1af65e40: std::cell::RefCell::new(None), __nm_c6c92fc132d9035b2: std::cell::RefCell::new(None), __nm_c7380104eb89b0e59: std::cell::RefCell::new(None), __nm_c772b669c3a5c9201: std::cell::RefCell::new(None), __nm_c787778787a8e995e: std::cell::RefCell::new(None), __nm_c7b2276ccfbf317bf: std::cell::RefCell::new(None), __nm_c7bd7a75a396c3081: std::cell::RefCell::new(None), __nm_c7d08040f59e2978b: std::cell::RefCell::new(None), __nm_c7eeb2a70cbcf174f: std::cell::RefCell::new(None), __nm_c86fce3aa7dcab325: std::cell::RefCell::new(None), __nm_c8bf1f73f799a5757: std::cell::RefCell::new(None), __nm_c8d067e32915063b8: std::cell::RefCell::new(None), __nm_c8d5ad45241275453: std::cell::RefCell::new(None), __nm_c8d709dab145e751d: std::cell::RefCell::new(None), __nm_c8e6e865b00ecaceb: std::cell::RefCell::new(None), __nm_c8ea61105535806c6: std::cell::RefCell::new(None), __nm_c8ebcb35396bd7041: std::cell::RefCell::new(None), __nm_c8f332e4dc8f6f412: std::cell::RefCell::new(None), __nm_c93549dafc4371e72: std::cell::RefCell::new(None), __nm_c95badf89945451fb: std::cell::RefCell::new(None), __nm_c9a7a7c1815e3ffee: std::cell::RefCell::new(None), __nm_c9ab0579caa95c46d: std::cell::RefCell::new(None), __nm_c9e379bf9c158589b: std::cell::RefCell::new(None), __nm_c9f11b76b853d90bc: std::cell::RefCell::new(None), __nm_c9f508d93c86dee33: std::cell::RefCell::new(None), __nm_ca403c0c2c8b9247d: std::cell::RefCell::new(None), __nm_ca5f169613ecd2a58: std::cell::RefCell::new(None), __nm_ca6ced5531917543d: std::cell::RefCell::new(None), __nm_ca93feb11bc843c24: std::cell::RefCell::new(None), __nm_caed0da2a3331d3ab: std::cell::RefCell::new(None), __nm_caf90eeb759642e4c: std::cell::RefCell::new(None), __nm_cb168979bbac9ee12: std::cell::RefCell::new(None), __nm_cb3a1ad033d2d701e: std::cell::RefCell::new(None), __nm_cb783736cea173f42: std::cell::RefCell::new(None), __nm_cc0f9f70262e3a06d: std::cell::RefCell::new(None), __nm_cc120bd7a76ac76d9: std::cell::RefCell::new(None), __nm_cc5186b54e15a72a0: std::cell::RefCell::new(None), __nm_cc5c4fd67eee07975: std::cell::RefCell::new(None), __nm_cc60eb234f4245e21: std::cell::RefCell::new(None), __nm_cc917c36bad2dd3fb: std::cell::RefCell::new(None), __nm_ccaab0d52aaf74b74: std::cell::RefCell::new(None), __nm_cccf93e6f609840f3: std::cell::RefCell::new(None), __nm_ccfc0a74771f0e8eb: std::cell::RefCell::new(None), __nm_cd19ad378b380ffae: std::cell::RefCell::new(None), __nm_cd72e1e8604fd889c: std::cell::RefCell::new(None), __nm_cd7e907b0be59c8de: std::cell::RefCell::new(None), __nm_cd7f6232710ce83c1: std::cell::RefCell::new(None), __nm_cd8553772cad69445: std::cell::RefCell::new(None), __nm_cd96192a44811aec5: std::cell::RefCell::new(None), __nm_cd9cb80b9fe91b513: std::cell::RefCell::new(None), __nm_cdc2d3c15fea4201d: std::cell::RefCell::new(None), __nm_ce7157f0ebc9a9589: std::cell::RefCell::new(None), __nm_ce7554af0ee394747: std::cell::RefCell::new(None), __nm_ce976b50b3a22bcf2: std::cell::RefCell::new(None), __nm_ceb05edfd31290cd3: std::cell::RefCell::new(None), __nm_cf41e63b780d03150: std::cell::RefCell::new(None), __nm_cf4f789ea8d153cdf: std::cell::RefCell::new(None), __nm_cf63642b0f68bb548: std::cell::RefCell::new(None), __nm_cf754774797bb76dc: std::cell::RefCell::new(None), __nm_cfb51257b30b1894c: std::cell::RefCell::new(None), __nm_t00080288ac1d1621: std::cell::RefCell::new(None), __nm_t0028962f4666dbd0: std::cell::RefCell::new(None), __nm_t0251cc8ec665f151: std::cell::RefCell::new(None), __nm_t02d14cd2362231c2: std::cell::RefCell::new(None), __nm_t03a77ebbbdfa35e4: std::cell::RefCell::new(None), __nm_t06468fa7a28db9a2: std::cell::RefCell::new(None), __nm_t068f0a7ed8361bd3: std::cell::RefCell::new(None), __nm_t06e94b1633c247df: std::cell::RefCell::new(None), __nm_t0822f7151675acc7: std::cell::RefCell::new(None), __nm_t08e5c3d3622e9594: std::cell::RefCell::new(None), __nm_t08f0939b59186bba: std::cell::RefCell::new(None), __nm_t091fd52a74634f64: std::cell::RefCell::new(None), __nm_t0972914bacde1a28: std::cell::RefCell::new(None), __nm_t0a55504a9923757d: std::cell::RefCell::new(None), __nm_t0b45c49bc5bf58a8: std::cell::RefCell::new(None), __nm_t0bb318233ddb922b: std::cell::RefCell::new(None), __nm_t0c93fb139185627f: std::cell::RefCell::new(None), __nm_t0fea3d1aa29beb57: std::cell::RefCell::new(None), __nm_t118eb1d75c9ec07e: std::cell::RefCell::new(None), __nm_t14bf1e3e4ed2be81: std::cell::RefCell::new(None), __nm_t15fa2a28dd9ec0ef: std::cell::RefCell::new(None), __nm_t16c8311090c79a7a: std::cell::RefCell::new(None), __nm_t17f257ef7a888b42: std::cell::RefCell::new(None), __nm_t1a6fd7165f60f84a: std::cell::RefCell::new(None), __nm_t1b4348f92b7eb981: std::cell::RefCell::new(None), __nm_t1d1ab85876bff785: std::cell::RefCell::new(None), __nm_t1d694e1849029594: std::cell::RefCell::new(None), __nm_t2161c7a6ad8315e4: std::cell::RefCell::new(None), __nm_t23be2c3acf8a9348: std::cell::RefCell::new(None), __nm_t2553fbc59d76041a: std::cell::RefCell::new(None), __nm_t25958ba7e5a35633: std::cell::RefCell::new(None), __nm_t2601ca524aa52fdc: std::cell::RefCell::new(None), __nm_t277b81231f4c8d95: std::cell::RefCell::new(None), __nm_t28393627fe645ae4: std::cell::RefCell::new(None), __nm_t296251c7ca48ed74: std::cell::RefCell::new(None), __nm_t2a76eab95a78aef3: std::cell::RefCell::new(None), __nm_t2b04c6083bc9ef50: std::cell::RefCell::new(None), __nm_t2d60b2b1a716461a: std::cell::RefCell::new(None), __nm_t2f69cb01e0038a13: std::cell::RefCell::new(None), __nm_t3274f4f4907c5246: std::cell::RefCell::new(None), __nm_t352ad1b9619cd17d: std::cell::RefCell::new(None), __nm_t3aa5b753ed597178: std::cell::RefCell::new(None), __nm_t3d0e99ffb0fc9c95: std::cell::RefCell::new(None), __nm_t3d400d3b9e7b96d9: std::cell::RefCell::new(None), __nm_t3f7e4ecaad55dada: std::cell::RefCell::new(None), __nm_t4127c221ba0a7d8f: std::cell::RefCell::new(None), __nm_t433218495f2dcbde: std::cell::RefCell::new(None), __nm_t4598f97d3fb2b494: std::cell::RefCell::new(None), __nm_t48d9220caae0810f: std::cell::RefCell::new(None), __nm_t48dd6552762b2e09: std::cell::RefCell::new(None), __nm_t48f3c520149cff6d: std::cell::RefCell::new(None), __nm_t49c81d6c346699af: std::cell::RefCell::new(None), __nm_t49fb22fc436165b3: std::cell::RefCell::new(None), __nm_t4cc0b98b07ba6f66: std::cell::RefCell::new(None), __nm_t4eb20921f33ca459: std::cell::RefCell::new(None), __nm_t4ed8d0606d93fae9: std::cell::RefCell::new(None), __nm_t4eec5f2afc03cc18: std::cell::RefCell::new(None), __nm_t4fedd35a5b9918c4: std::cell::RefCell::new(None), __nm_t514e1325cb377385: std::cell::RefCell::new(None), __nm_t5284ada29375b009: std::cell::RefCell::new(None), __nm_t53cd53bceb4feb53: std::cell::RefCell::new(None), __nm_t54e5a82a5d63fe54: std::cell::RefCell::new(None), __nm_t58711169396ded5c: std::cell::RefCell::new(None), __nm_t58ee0049eca94dd0: std::cell::RefCell::new(None), __nm_t58fc7e9a57781487: std::cell::RefCell::new(None), __nm_t5a74633fe41362d6: std::cell::RefCell::new(None), __nm_t5aa4e50f893dd779: std::cell::RefCell::new(None), __nm_t5c2699dfcb53362e: std::cell::RefCell::new(None), __nm_t5d21cebdbe23a6c0: std::cell::RefCell::new(None), __nm_t5e9f61855bce3250: std::cell::RefCell::new(None), __nm_t606212efb0adb18f: std::cell::RefCell::new(None), __nm_t60cbb83b9dcc4e6b: std::cell::RefCell::new(None), __nm_t60d6c558390a803b: std::cell::RefCell::new(None), __nm_t6637f98eefd5393d: std::cell::RefCell::new(None), __nm_t66a99ee02ba02744: std::cell::RefCell::new(None), __nm_t6828536a8a927c96: std::cell::RefCell::new(None), __nm_t68acc07d2c857dfe: std::cell::RefCell::new(None), __nm_t697648e1e5a3e1cb: std::cell::RefCell::new(None), __nm_t6c63e3abc2afa4d9: std::cell::RefCell::new(None), __nm_t6ddbb70841566b0d: std::cell::RefCell::new(None), __nm_t6fa38287be675117: std::cell::RefCell::new(None), __nm_t6fdf35465648789f: std::cell::RefCell::new(None), __nm_t71c26546aa007f41: std::cell::RefCell::new(None), __nm_t73e1ba5feb5a9c4d: std::cell::RefCell::new(None), __nm_t74b467cb121e181c: std::cell::RefCell::new(None), __nm_t759c8cc1ed64c3c2: std::cell::RefCell::new(None), __nm_t78ef427f436ac9c1: std::cell::RefCell::new(None), __nm_t7aae0c8594a563b5: std::cell::RefCell::new(None), __nm_t7c1bc74605ff0822: std::cell::RefCell::new(None), __nm_t7d245b4189141b95: std::cell::RefCell::new(None), __nm_t7dbf7130afe2cbb6: std::cell::RefCell::new(None), __nm_t7de66865b572c372: std::cell::RefCell::new(None), __nm_t8145eac8b439b158: std::cell::RefCell::new(None), __nm_t81b9773e69603ab2: std::cell::RefCell::new(None), __nm_t82e6c5a08f6d9f56: std::cell::RefCell::new(None), __nm_t8632ec57579142db: std::cell::RefCell::new(None), __nm_t876b87e14d052edf: std::cell::RefCell::new(None), __nm_t8872a3b7217a8051: std::cell::RefCell::new(None), __nm_t8ad371f774f48754: std::cell::RefCell::new(None), __nm_t8ca0c0fe8aa8c5e2: std::cell::RefCell::new(None), __nm_t8cfc77e752e73129: std::cell::RefCell::new(None), __nm_t8d53b279f1d70d53: std::cell::RefCell::new(None), __nm_t8e072875cd92f040: std::cell::RefCell::new(None), __nm_t9157f1df17d5407a: std::cell::RefCell::new(None), __nm_t920a34e93082b25b: std::cell::RefCell::new(None), __nm_t92870b63664f1d9a: std::cell::RefCell::new(None), __nm_t92f13af8cbebf301: std::cell::RefCell::new(None), __nm_t9314295f797c7411: std::cell::RefCell::new(None), __nm_t96ee68cd03f2d0ec: std::cell::RefCell::new(None), __nm_t985d74bdfb91e701: std::cell::RefCell::new(None), __nm_t98f066b43256ae37: std::cell::RefCell::new(None), __nm_t99445b6fcd402a7e: std::cell::RefCell::new(None), __nm_t9a038eec1893b4f6: std::cell::RefCell::new(None), __nm_t9e1b3446b763ec28: std::cell::RefCell::new(None), __nm_ta36a90983d01a4bb: std::cell::RefCell::new(None), __nm_ta47c8abb316740f1: std::cell::RefCell::new(None), __nm_ta5022c37584ba8ba: std::cell::RefCell::new(None), __nm_ta503eb0f6db6bdaa: std::cell::RefCell::new(None), __nm_ta50ddc87433ae1e0: std::cell::RefCell::new(None), __nm_ta60ad34fac54a77b: std::cell::RefCell::new(None), __nm_ta67c27e0262e6a6e: std::cell::RefCell::new(None), __nm_taa009a244ca756a6: std::cell::RefCell::new(None), __nm_taa4cf068636c84c3: std::cell::RefCell::new(None), __nm_taa69f3192b956b46: std::cell::RefCell::new(None), __nm_taac851aa4442229d: std::cell::RefCell::new(None), __nm_tad999cb3595f2e29: std::cell::RefCell::new(None), __nm_tae65e0d5ecb5b2a7: std::cell::RefCell::new(None), __nm_taf37f50cf07d7049: std::cell::RefCell::new(None), __nm_tb0520e1a5a85dd8e: std::cell::RefCell::new(None), __nm_tb1535ee18e138d45: std::cell::RefCell::new(None), __nm_tb24a5876733d2e89: std::cell::RefCell::new(None), __nm_tb258f5594d4ba130: std::cell::RefCell::new(None), __nm_tb499f6c82ead4f55: std::cell::RefCell::new(None), __nm_tb663072b74bfeb15: std::cell::RefCell::new(None), __nm_tb76ab85461c70eb3: std::cell::RefCell::new(None), __nm_tb9168f294897a0e9: std::cell::RefCell::new(None), __nm_tba0407c8172dc2f1: std::cell::RefCell::new(None), __nm_tbb8bf30fd8bfc41d: std::cell::RefCell::new(None), __nm_tbccf9675ddb4e96c: std::cell::RefCell::new(None), __nm_tbe481a2123173c0e: std::cell::RefCell::new(None), __nm_tbefa13d98c6c6222: std::cell::RefCell::new(None), __nm_tc1c2a820710cca20: std::cell::RefCell::new(None), __nm_tc292e53da8632111: std::cell::RefCell::new(None), __nm_tc2a74d988dc39fe1: std::cell::RefCell::new(None), __nm_tc2d30be1179df9e8: std::cell::RefCell::new(None), __nm_tc2e7201d1774c977: std::cell::RefCell::new(None), __nm_tc4dd261c2c325b08: std::cell::RefCell::new(None), __nm_tc7767cca0977c447: std::cell::RefCell::new(None), __nm_tca7f3c9578f6ffac: std::cell::RefCell::new(None), __nm_tcbfb43493599edd4: std::cell::RefCell::new(None), __nm_tcc65a358ebe2d6d4: std::cell::RefCell::new(None), __nm_tcd03769205513095: std::cell::RefCell::new(None), __nm_td022ee7d29a2ba41: std::cell::RefCell::new(None), __nm_td27c081e9849017b: std::cell::RefCell::new(None), __nm_td6b8d9a1c545a43f: std::cell::RefCell::new(None), __nm_td7892d6cb997bf75: std::cell::RefCell::new(None), __nm_td82a524216cefb20: std::cell::RefCell::new(None), __nm_td8b117c35c1afc34: std::cell::RefCell::new(None), __nm_td8b5d4beaed4cdb4: std::cell::RefCell::new(None), __nm_td9a955d19b38d96f: std::cell::RefCell::new(None), __nm_td9d96cb8d1dc2af2: std::cell::RefCell::new(None), __nm_td9ffd4d1b98e3413: std::cell::RefCell::new(None), __nm_tdaf93fff9c2ac2e5: std::cell::RefCell::new(None), __nm_tdde0a7e9ff43c4b0: std::cell::RefCell::new(None), __nm_tde764d969ea4017b: std::cell::RefCell::new(None), __nm_tdee2682da2e8ecd8: std::cell::RefCell::new(None), __nm_tdf174922d38a9e92: std::cell::RefCell::new(None), __nm_te14da5a8a3fdd277: std::cell::RefCell::new(None), __nm_te1e456b831e8978e: std::cell::RefCell::new(None), __nm_te28b950d8c7e756a: std::cell::RefCell::new(None), __nm_te2ccc53d2c9bff97: std::cell::RefCell::new(None), __nm_te38a639468ae3981: std::cell::RefCell::new(None), __nm_te3b982020e420230: std::cell::RefCell::new(None), __nm_te419bbbe292df03b: std::cell::RefCell::new(None), __nm_te654866c8ae40c16: std::cell::RefCell::new(None), __nm_te6f22651150b4177: std::cell::RefCell::new(None), __nm_tea36f69bb5c793b6: std::cell::RefCell::new(None), __nm_teac0804f4a502ccb: std::cell::RefCell::new(None), __nm_teac6c07bdd4bdac9: std::cell::RefCell::new(None), __nm_tead8a6bef35c2804: std::cell::RefCell::new(None), __nm_teb79b8839102eddf: std::cell::RefCell::new(None), __nm_teb7f746cf12280ef: std::cell::RefCell::new(None), __nm_tec5dfbde852a1a84: std::cell::RefCell::new(None), __nm_tecb33fca1e10cfc7: std::cell::RefCell::new(None), __nm_tecc58eeb14bc3d1c: std::cell::RefCell::new(None), __nm_tf0cc36e28a261099: std::cell::RefCell::new(None), __nm_tf1bc5df6ef05d80c: std::cell::RefCell::new(None), __nm_tf2d37bab0f25f355: std::cell::RefCell::new(None), __nm_tf3f8f96fae6e76bf: std::cell::RefCell::new(None), __nm_tf48f99093085d72a: std::cell::RefCell::new(None), __nm_tf496d955f1887b2c: std::cell::RefCell::new(None), __nm_tf74b34e4b009b46a: std::cell::RefCell::new(None), __nm_tf8ef6057990d8424: std::cell::RefCell::new(None), __nm_tfb4ab9dc95bbb5e5: std::cell::RefCell::new(None), __nm_tfb57c70901b14bad: std::cell::RefCell::new(None), __nm_tfc254c874bc77c8c: std::cell::RefCell::new(None), __nm_tfc85e684736b46aa: std::cell::RefCell::new(None), __nm_tfde4253a55b7c4de: std::cell::RefCell::new(None), __nm_tff7f782984de6f2c: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_Action_64bc68af_k49882dd5: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_Action_64bc68af_k4f26d23e: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_Action_64bc68af_kaacd4579: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_Action_64bc68af_kc42327da: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_Action_64bc68af_kc5c87dc4: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_Action_64bc68af_kf11552a5: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k1e7cacef: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k2fb22998: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k409790ce: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k5ae61c76: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k6910f983: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k8593bdf0: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k88ce5e02: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_AggregateDef_bcf3175e_k9c72fa5d: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kb72de8aa: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kb9009bdd: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kc8a98bce: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kd362a328: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_AggregateDef_bcf3175e_kf5534fdb: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_AggregateKin_1ce56349_k14466bab: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_AggregateKin_1ce56349_k1b210aee: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_AggregateKin_1ce56349_k2aad82a1: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_AggregateKin_1ce56349_k39fe85f7: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_AggregateKin_1ce56349_k47cf3c90: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_AggregateKin_1ce56349_k5627824e: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_AggregateKin_1ce56349_k6da8b5a0: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k2275b030: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k2d1c1889: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k6dccbdb6: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k91cc0b9f: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_ka5424b7b: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kc23ca501: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kef59077f: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k3c480960: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k53c6ba25: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k6f5ff759: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_kcf154977: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_kf78b7f7f: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_FieldDef_b629df55_k015123db: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_FieldDef_b629df55_k022ad80c: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_FieldDef_b629df55_k0b15f787: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_FieldDef_b629df55_k26b28352: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_FieldDef_b629df55_k32b2102f: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_FieldDef_b629df55_k3826a223: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_FieldDef_b629df55_k5d50384f: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_FieldDef_b629df55_k6bf04e1f: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_FieldDef_b629df55_k6f25423b: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_FieldDef_b629df55_k742e329d: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_FieldDef_b629df55_k84a8c168: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_FieldDef_b629df55_k95cda044: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_FieldDef_b629df55_ka014034a: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_FieldDef_b629df55_ke1ef5f1e: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_FieldDef_b629df55_kecc4f566: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_IndexPositio_97e2a326_k5707f4d1: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_IndexPositio_97e2a326_k66c436b8: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_IndexPositio_97e2a326_k7bbafe84: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_IndexPositio_97e2a326_kb55b94d5: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_IndexPositio_97e2a326_kd82821da: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_Normalisatio_b07758c1_k17440d2c: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_Normalisatio_b07758c1_k2e3694e3: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_Normalisatio_b07758c1_k2e3b8fcd: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_ObjectAction_cda21969_k00b376b7: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_ObjectAction_cda21969_k1f2e3bf0: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_ObjectAction_cda21969_k56914f8a: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_ObjectAction_cda21969_k9ebd2ed3: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_ObjectAction_cda21969_kcbeda306: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k053ffb65: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k0e6c5f12: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k14430a48: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k15d56161: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k1e54398e: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k273dd4e3: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k3a8f768c: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k5dd09834: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k61fbd9ea: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k676809c8: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_ka1f6bef1: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_ka2dc196c: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kc812eb32: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kce5b5d0a: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kf347c4ce: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_OrderKey_c221357f_k18f575f3: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_OrderKey_c221357f_k446702da: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_OrderKey_c221357f_k89e40adf: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_OrderKey_c221357f_ka0eb25cd: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_OrderKey_c221357f_kd793744c: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_Permission_1770cb94_k38882d62: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_Permission_1770cb94_k40d5741a: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_Permission_1770cb94_k61bf4727: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_Permission_1770cb94_k902ae658: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_Permission_1770cb94_kc13319cd: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_Permission_1770cb94_kf342f14c: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k0c91dea4: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k29d4cad9: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k2be8e4a9: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k5b66f6e4: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k6f3abf9d: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k7ffa4e37: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_kbadece06: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k1b92bff1: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k2581304c: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k3bb6edb9: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k3ed74cb1: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k536a69e2: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k82f917af: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kaafcc5a3: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kc61b3fb5: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kc8a2544c: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kccbcb28e: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kdbdcef10: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kf5b91987: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kfb9c1fb5: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k30b285a8: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k4874bf81: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k523c1e1d: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k5f2d1af3: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k6c7c936d: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k8bdeeae1: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kbe997276: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kc08a9dd4: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kc4fa8ac0: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_ke315855b: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kea58b716: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_PublicationD_f9560b7c_k02a56648: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_PublicationD_f9560b7c_k3702b72c: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_PublicationD_f9560b7c_k43b1b5bc: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_PublicationD_f9560b7c_k5c696f25: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_PublicationD_f9560b7c_k79276d53: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_PublicationD_f9560b7c_ka2f073e6: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_PublicationD_f9560b7c_kb472aeca: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_PublicationD_f9560b7c_kcd94ba19: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_PublicationD_f9560b7c_kdc4d07dd: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_PublicationD_f9560b7c_ke8a8a151: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_PublicationD_f9560b7c_keabf8532: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_PublicationD_f9560b7c_kf5b4eff3: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_QueryDef_263b3b8e_k0dc7b569: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_QueryDef_263b3b8e_k36abb231: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_QueryDef_263b3b8e_k3c510e54: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_QueryDef_263b3b8e_k3e7a8084: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_QueryDef_263b3b8e_k43397f77: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_QueryDef_263b3b8e_k46ea2341: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_QueryDef_263b3b8e_k5c15a11a: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_QueryDef_263b3b8e_k6f46cb85: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_QueryDef_263b3b8e_k741358f3: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_QueryDef_263b3b8e_k76b67f04: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_QueryDef_263b3b8e_k7978adb4: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_QueryDef_263b3b8e_ka8266938: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_QueryDef_263b3b8e_kb56c3651: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_QueryDef_263b3b8e_kb81d2416: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_QueryDef_263b3b8e_kc6835540: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_QueryDef_263b3b8e_kef55a572: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_Resource_2c6aaa6f_k4e97199d: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_Resource_2c6aaa6f_k544fdecc: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_Resource_2c6aaa6f_k54ddc8e8: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_Resource_2c6aaa6f_k785f825f: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_Resource_2c6aaa6f_k7b24315b: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_Resource_2c6aaa6f_k91ad9683: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_Resource_2c6aaa6f_kc5d884cc: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_Resource_2c6aaa6f_kcdff23f8: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_RetentionRul_ab04170a_k102606b2: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_RetentionRul_ab04170a_k2d51d75f: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_RetentionRul_ab04170a_k4e077e02: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_RetentionRul_ab04170a_kbdb999bb: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_RetentionRul_ab04170a_kf6f78ea0: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_RetentionSta_e2b37941_k2544c8cb: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_RetentionSta_e2b37941_k847341e3: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_RetentionSta_e2b37941_kb9d45279: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_RetentionSta_e2b37941_kd6494680: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_RetentionSta_e2b37941_kdfb746f7: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_RetentionSta_e2b37941_ke4d1575f: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_RoleDef_278fae36_k0084bd80: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_RoleDef_278fae36_k2c40854e: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_RoleDef_278fae36_k5f025a0d: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_RoleDef_278fae36_kbfa7999c: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_RoleDef_278fae36_kce550d3d: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_RowJoin_534dff22_k412fb9a3: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_RowJoin_534dff22_k42de77b8: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_RowJoin_534dff22_k4bea859c: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_RowJoin_534dff22_k514eb28d: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_RowJoin_534dff22_k69ccf2f7: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_RowJoin_534dff22_k8935c275: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_RowJoin_534dff22_ka18f9c98: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_RowJoin_534dff22_kd4fdb0fe: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k22992beb: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_SummaryDecl_befe78fd_k796300db: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_SummaryDecl_befe78fd_ke27b96c8: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_SummaryDecl_befe78fd_kfbca0a9c: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k13b12924: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k230c6fd1: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_k939e62ee: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_TimeBucketUn_7d7d34d7_kfbeaea9f: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k07b7905a: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k5aa1b706: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k72ffb9c9: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_TimeBucket_3c4baba3_k980cf8bc: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_TimeBucket_3c4baba3_kcf4ace80: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_TreeDef_c0077f48_k2dded1b6: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_TreeDef_c0077f48_k419c0833: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_TreeDef_c0077f48_k8e5bd7b6: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_TreeDef_c0077f48_kaf433a2b: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_TreeDef_c0077f48_kb5db17e0: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_TreeDef_c0077f48_kd66acae3: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_TreeDef_c0077f48_kdf16d699: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k2a2c8209: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k5edc9541: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k98b910ba: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_ka0e368d6: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kbbe387d3: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kc4721c0b: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kcd139ed5: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_ViewDef_57ac0040_k80e79534: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_ViewDef_57ac0040_k95dfcc7a: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_ViewDef_57ac0040_ka6b7df87: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_ViewDef_57ac0040_kdcca8fec: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_ViewDef_57ac0040_kfda52a21: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_ViewSection_90e174e9_k04124f41: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_ViewSection_90e174e9_k1b406b01: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_ViewSection_90e174e9_kaffbfea5: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_ViewSection_90e174e9_ke1d8688c: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_ViewSection_90e174e9_kef3e9863: std::cell::RefCell::new(None), k_strata_kernel_json_de_types_ViewSection_90e174e9_kff211b4b: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_c0134dccd9d7a77a5() -> Tstd_Option_af163e67 { __NM_KS.with(|k| __nm_kget(&k.__nm_c0134dccd9d7a77a5, || Tstd_Option_af163e67 { v: Arc::new(__nm_Tstd_Option_af163e67::C0) })) }
#[inline]
fn __nm_c047909ac39820e66() -> Tstd_Option_972df788 { __NM_KS.with(|k| __nm_kget(&k.__nm_c047909ac39820e66, || Tstd_Option_972df788 { v: Arc::new(__nm_Tstd_Option_972df788::C0) })) }
#[inline]
fn __nm_c0b9d789df8baee31() -> Tstrata_types_PersonalKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c0b9d789df8baee31, || Tstrata_types_PersonalKind { v: Arc::new(__nm_Tstrata_types_PersonalKind::C0) })) }
#[inline]
fn __nm_c0c70941ebc9111a9() -> Tstd_Option_256324a5 { __NM_KS.with(|k| __nm_kget(&k.__nm_c0c70941ebc9111a9, || Tstd_Option_256324a5 { v: Arc::new(__nm_Tstd_Option_256324a5::C0) })) }
#[inline]
fn __nm_c0cc2444225195cca() -> Tstd_Option_56bfc1f8 { __NM_KS.with(|k| __nm_kget(&k.__nm_c0cc2444225195cca, || Tstd_Option_56bfc1f8 { v: Arc::new(__nm_Tstd_Option_56bfc1f8::C0) })) }
#[inline]
fn __nm_c0ecaacdd52536b36() -> Tstrata_types_PersonalKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c0ecaacdd52536b36, || Tstrata_types_PersonalKind { v: Arc::new(__nm_Tstrata_types_PersonalKind::C6) })) }
#[inline]
fn __nm_c10e4b2400908d2c3() -> Tstd_Option_fdc9bb68 { __NM_KS.with(|k| __nm_kget(&k.__nm_c10e4b2400908d2c3, || Tstd_Option_fdc9bb68 { v: Arc::new(__nm_Tstd_Option_fdc9bb68::C0) })) }
#[inline]
fn __nm_c144fb41293019ffb() -> Tstd_Option_28373926 { __NM_KS.with(|k| __nm_kget(&k.__nm_c144fb41293019ffb, || Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) })) }
#[inline]
fn __nm_c148df0f59dc6190c() -> Tstd_Option_f2e77094 { __NM_KS.with(|k| __nm_kget(&k.__nm_c148df0f59dc6190c, || Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C0) })) }
#[inline]
fn __nm_c153b740d7c8ca5aa() -> Tstd_Option_b1cf306a { __NM_KS.with(|k| __nm_kget(&k.__nm_c153b740d7c8ca5aa, || Tstd_Option_b1cf306a { v: Arc::new(__nm_Tstd_Option_b1cf306a::C0) })) }
#[inline]
fn __nm_c15f72c34ad4b2363() -> Tstd_Option_7abba205 { __NM_KS.with(|k| __nm_kget(&k.__nm_c15f72c34ad4b2363, || Tstd_Option_7abba205 { v: Arc::new(__nm_Tstd_Option_7abba205::C0) })) }
#[inline]
fn __nm_c16103859689dab33() -> Tstd_Option_1e37c2cf { __NM_KS.with(|k| __nm_kget(&k.__nm_c16103859689dab33, || Tstd_Option_1e37c2cf { v: Arc::new(__nm_Tstd_Option_1e37c2cf::C0) })) }
#[inline]
fn __nm_c167a3e4642d7f31e() -> Tstd_Option_adf58ac7 { __NM_KS.with(|k| __nm_kget(&k.__nm_c167a3e4642d7f31e, || Tstd_Option_adf58ac7 { v: Arc::new(__nm_Tstd_Option_adf58ac7::C0) })) }
#[inline]
fn __nm_c1b702981a87e507f() -> Tstd_Option_960e8fd3 { __NM_KS.with(|k| __nm_kget(&k.__nm_c1b702981a87e507f, || Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) })) }
#[inline]
fn __nm_c1b809acdb377caad() -> Tstrata_types_AggregateKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c1b809acdb377caad, || Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C4) })) }
#[inline]
fn __nm_c1cb97e7aea4839a7() -> Tstd_Option_28e54c83 { __NM_KS.with(|k| __nm_kget(&k.__nm_c1cb97e7aea4839a7, || Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) })) }
#[inline]
fn __nm_c24f2272c6445ca66() -> Tstd_Option_4754939d { __NM_KS.with(|k| __nm_kget(&k.__nm_c24f2272c6445ca66, || Tstd_Option_4754939d { v: Arc::new(__nm_Tstd_Option_4754939d::C0) })) }
#[inline]
fn __nm_c250640f99e7ba8ed() -> Tstd_Option_6afa7963 { __NM_KS.with(|k| __nm_kget(&k.__nm_c250640f99e7ba8ed, || Tstd_Option_6afa7963 { v: Arc::new(__nm_Tstd_Option_6afa7963::C0) })) }
#[inline]
fn __nm_c25ed20748078e4a5() -> Tstd_Option_2ff8609c { __NM_KS.with(|k| __nm_kget(&k.__nm_c25ed20748078e4a5, || Tstd_Option_2ff8609c { v: Arc::new(__nm_Tstd_Option_2ff8609c::C0) })) }
#[inline]
fn __nm_c2664c713c57c4b46() -> Tstd_Option_6287af5a { __NM_KS.with(|k| __nm_kget(&k.__nm_c2664c713c57c4b46, || Tstd_Option_6287af5a { v: Arc::new(__nm_Tstd_Option_6287af5a::C0) })) }
#[inline]
fn __nm_c27b418a23f25aac2() -> Tstrata_types_Resource { __NM_KS.with(|k| __nm_kget(&k.__nm_c27b418a23f25aac2, || Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C3) })) }
#[inline]
fn __nm_c29fa84ffe1abc170() -> Tstrata_types_PersonalKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c29fa84ffe1abc170, || Tstrata_types_PersonalKind { v: Arc::new(__nm_Tstrata_types_PersonalKind::C2) })) }
#[inline]
fn __nm_c2b241ca35e6451db() -> Tstrata_types_PersonalKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c2b241ca35e6451db, || Tstrata_types_PersonalKind { v: Arc::new(__nm_Tstrata_types_PersonalKind::C11) })) }
#[inline]
fn __nm_c2c20d611f64605f5() -> Tstd_Option_ac79e080 { __NM_KS.with(|k| __nm_kget(&k.__nm_c2c20d611f64605f5, || Tstd_Option_ac79e080 { v: Arc::new(__nm_Tstd_Option_ac79e080::C0) })) }
#[inline]
fn __nm_c2e0f6eb174468024() -> Tstd_Option_1ddf5762 { __NM_KS.with(|k| __nm_kget(&k.__nm_c2e0f6eb174468024, || Tstd_Option_1ddf5762 { v: Arc::new(__nm_Tstd_Option_1ddf5762::C0) })) }
#[inline]
fn __nm_c2ec72ed0ae7ebf44() -> Tstd_Option_e6684ec1 { __NM_KS.with(|k| __nm_kget(&k.__nm_c2ec72ed0ae7ebf44, || Tstd_Option_e6684ec1 { v: Arc::new(__nm_Tstd_Option_e6684ec1::C0) })) }
#[inline]
fn __nm_c305df01cf8036331() -> Tstd_Option_734a12ff { __NM_KS.with(|k| __nm_kget(&k.__nm_c305df01cf8036331, || Tstd_Option_734a12ff { v: Arc::new(__nm_Tstd_Option_734a12ff::C0) })) }
#[inline]
fn __nm_c30c5d40f00a2c96d() -> Tstrata_types_Resource { __NM_KS.with(|k| __nm_kget(&k.__nm_c30c5d40f00a2c96d, || Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C2) })) }
#[inline]
fn __nm_c3204e47db9ea1bb6() -> Tstd_Option_3db387e1 { __NM_KS.with(|k| __nm_kget(&k.__nm_c3204e47db9ea1bb6, || Tstd_Option_3db387e1 { v: Arc::new(__nm_Tstd_Option_3db387e1::C0) })) }
#[inline]
fn __nm_c34e51c2a2ce15b84() -> Tstrata_types_AggregateKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c34e51c2a2ce15b84, || Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C3) })) }
#[inline]
fn __nm_c37854f3762555568() -> Tstrata_types_Action { __NM_KS.with(|k| __nm_kget(&k.__nm_c37854f3762555568, || Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C3) })) }
#[inline]
fn __nm_c39ca232b90a32ffe() -> Tstd_Option_6f661010 { __NM_KS.with(|k| __nm_kget(&k.__nm_c39ca232b90a32ffe, || Tstd_Option_6f661010 { v: Arc::new(__nm_Tstd_Option_6f661010::C0) })) }
#[inline]
fn __nm_c434309fe84a9b99c() -> Tstd_Option_cfd842d4 { __NM_KS.with(|k| __nm_kget(&k.__nm_c434309fe84a9b99c, || Tstd_Option_cfd842d4 { v: Arc::new(__nm_Tstd_Option_cfd842d4::C0) })) }
#[inline]
fn __nm_c47aed6b0e14f986c() -> Tstd_Option_a1c65d1b { __NM_KS.with(|k| __nm_kget(&k.__nm_c47aed6b0e14f986c, || Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C0) })) }
#[inline]
fn __nm_c48fc97941fbd1c29() -> Tstrata_types_AggregateKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c48fc97941fbd1c29, || Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C5) })) }
#[inline]
fn __nm_c4ddfc779afd4e3d6() -> Tstd_Option_9b2c1158 { __NM_KS.with(|k| __nm_kget(&k.__nm_c4ddfc779afd4e3d6, || Tstd_Option_9b2c1158 { v: Arc::new(__nm_Tstd_Option_9b2c1158::C0) })) }
#[inline]
fn __nm_c4ee179c7a64a4e67() -> Tstd_Option_aa472b9a { __NM_KS.with(|k| __nm_kget(&k.__nm_c4ee179c7a64a4e67, || Tstd_Option_aa472b9a { v: Arc::new(__nm_Tstd_Option_aa472b9a::C0) })) }
#[inline]
fn __nm_c4f26bc2c330a73a8() -> Tstd_Option_cd06b2a2 { __NM_KS.with(|k| __nm_kget(&k.__nm_c4f26bc2c330a73a8, || Tstd_Option_cd06b2a2 { v: Arc::new(__nm_Tstd_Option_cd06b2a2::C0) })) }
#[inline]
fn __nm_c52861a0666ad2db9() -> Tstrata_types_TimeBucketUnit { __NM_KS.with(|k| __nm_kget(&k.__nm_c52861a0666ad2db9, || Tstrata_types_TimeBucketUnit { v: Arc::new(__nm_Tstrata_types_TimeBucketUnit::C2) })) }
#[inline]
fn __nm_c52c92db61504ad14() -> Tstd_Option_0636bcbe { __NM_KS.with(|k| __nm_kget(&k.__nm_c52c92db61504ad14, || Tstd_Option_0636bcbe { v: Arc::new(__nm_Tstd_Option_0636bcbe::C0) })) }
#[inline]
fn __nm_c5345d20e97004160() -> Tstd_Option_d2b846bf { __NM_KS.with(|k| __nm_kget(&k.__nm_c5345d20e97004160, || Tstd_Option_d2b846bf { v: Arc::new(__nm_Tstd_Option_d2b846bf::C0) })) }
#[inline]
fn __nm_c537b1476c0707198() -> Tstd_Option_be8d7282 { __NM_KS.with(|k| __nm_kget(&k.__nm_c537b1476c0707198, || Tstd_Option_be8d7282 { v: Arc::new(__nm_Tstd_Option_be8d7282::C0) })) }
#[inline]
fn __nm_c55222d24c48abbd7() -> Tstd_Option_eb5e3c8e { __NM_KS.with(|k| __nm_kget(&k.__nm_c55222d24c48abbd7, || Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C0) })) }
#[inline]
fn __nm_c5766f15a8d03c1b2() -> Tstd_Option_2c04f038 { __NM_KS.with(|k| __nm_kget(&k.__nm_c5766f15a8d03c1b2, || Tstd_Option_2c04f038 { v: Arc::new(__nm_Tstd_Option_2c04f038::C0) })) }
#[inline]
fn __nm_c581ac0bc267c5cbf() -> Tstrata_types_PersonalKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c581ac0bc267c5cbf, || Tstrata_types_PersonalKind { v: Arc::new(__nm_Tstrata_types_PersonalKind::C1) })) }
#[inline]
fn __nm_c5acfd7b5b8a6bf0e() -> Tstrata_types_AggregateKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c5acfd7b5b8a6bf0e, || Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C2) })) }
#[inline]
fn __nm_c6094e009b66e3134() -> Tstd_Option_c9be13ba { __NM_KS.with(|k| __nm_kget(&k.__nm_c6094e009b66e3134, || Tstd_Option_c9be13ba { v: Arc::new(__nm_Tstd_Option_c9be13ba::C0) })) }
#[inline]
fn __nm_c60da6db88502bbe2() -> Tstd_Option_08822b34 { __NM_KS.with(|k| __nm_kget(&k.__nm_c60da6db88502bbe2, || Tstd_Option_08822b34 { v: Arc::new(__nm_Tstd_Option_08822b34::C0) })) }
#[inline]
fn __nm_c65a43f116819c0b1() -> Tstrata_types_RetentionStart { __NM_KS.with(|k| __nm_kget(&k.__nm_c65a43f116819c0b1, || Tstrata_types_RetentionStart { v: Arc::new(__nm_Tstrata_types_RetentionStart::C0) })) }
#[inline]
fn __nm_c65ad18ab9f336134() -> Tstd_Option_583c48b4 { __NM_KS.with(|k| __nm_kget(&k.__nm_c65ad18ab9f336134, || Tstd_Option_583c48b4 { v: Arc::new(__nm_Tstd_Option_583c48b4::C0) })) }
#[inline]
fn __nm_c67a5766cf8b0094b() -> Tstd_Option_32fdea85 { __NM_KS.with(|k| __nm_kget(&k.__nm_c67a5766cf8b0094b, || Tstd_Option_32fdea85 { v: Arc::new(__nm_Tstd_Option_32fdea85::C0) })) }
#[inline]
fn __nm_c68a0f66f1af65e40() -> Tstrata_types_AggregateKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c68a0f66f1af65e40, || Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C1) })) }
#[inline]
fn __nm_c6c92fc132d9035b2() -> Tstd_Option_d5eaeb63 { __NM_KS.with(|k| __nm_kget(&k.__nm_c6c92fc132d9035b2, || Tstd_Option_d5eaeb63 { v: Arc::new(__nm_Tstd_Option_d5eaeb63::C0) })) }
#[inline]
fn __nm_c7380104eb89b0e59() -> Tstd_Option_0a0e31bb { __NM_KS.with(|k| __nm_kget(&k.__nm_c7380104eb89b0e59, || Tstd_Option_0a0e31bb { v: Arc::new(__nm_Tstd_Option_0a0e31bb::C0) })) }
#[inline]
fn __nm_c772b669c3a5c9201() -> Tstd_Option_89987043 { __NM_KS.with(|k| __nm_kget(&k.__nm_c772b669c3a5c9201, || Tstd_Option_89987043 { v: Arc::new(__nm_Tstd_Option_89987043::C0) })) }
#[inline]
fn __nm_c787778787a8e995e() -> Tstd_Option_18833224 { __NM_KS.with(|k| __nm_kget(&k.__nm_c787778787a8e995e, || Tstd_Option_18833224 { v: Arc::new(__nm_Tstd_Option_18833224::C0) })) }
#[inline]
fn __nm_c7b2276ccfbf317bf() -> Tstd_Option_e029f5cd { __NM_KS.with(|k| __nm_kget(&k.__nm_c7b2276ccfbf317bf, || Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) })) }
#[inline]
fn __nm_c7bd7a75a396c3081() -> Tstd_Option_efe53ae5 { __NM_KS.with(|k| __nm_kget(&k.__nm_c7bd7a75a396c3081, || Tstd_Option_efe53ae5 { v: Arc::new(__nm_Tstd_Option_efe53ae5::C0) })) }
#[inline]
fn __nm_c7d08040f59e2978b() -> Tstd_Option_e67dac91 { __NM_KS.with(|k| __nm_kget(&k.__nm_c7d08040f59e2978b, || Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) })) }
#[inline]
fn __nm_c7eeb2a70cbcf174f() -> Tstd_Option_fe50e6d1 { __NM_KS.with(|k| __nm_kget(&k.__nm_c7eeb2a70cbcf174f, || Tstd_Option_fe50e6d1 { v: Arc::new(__nm_Tstd_Option_fe50e6d1::C0) })) }
#[inline]
fn __nm_c86fce3aa7dcab325() -> Tstrata_types_ObjectAction { __NM_KS.with(|k| __nm_kget(&k.__nm_c86fce3aa7dcab325, || Tstrata_types_ObjectAction { v: Arc::new(__nm_Tstrata_types_ObjectAction::C1) })) }
#[inline]
fn __nm_c8bf1f73f799a5757() -> Tstrata_types_Normalisation { __NM_KS.with(|k| __nm_kget(&k.__nm_c8bf1f73f799a5757, || Tstrata_types_Normalisation { v: Arc::new(__nm_Tstrata_types_Normalisation::C1) })) }
#[inline]
fn __nm_c8d067e32915063b8() -> Tstrata_types_Action { __NM_KS.with(|k| __nm_kget(&k.__nm_c8d067e32915063b8, || Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C4) })) }
#[inline]
fn __nm_c8d5ad45241275453() -> Tstd_Option_1397fb54 { __NM_KS.with(|k| __nm_kget(&k.__nm_c8d5ad45241275453, || Tstd_Option_1397fb54 { v: Arc::new(__nm_Tstd_Option_1397fb54::C0) })) }
#[inline]
fn __nm_c8d709dab145e751d() -> Tstrata_types_PersonalKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c8d709dab145e751d, || Tstrata_types_PersonalKind { v: Arc::new(__nm_Tstrata_types_PersonalKind::C4) })) }
#[inline]
fn __nm_c8e6e865b00ecaceb() -> Tstd_Option_bee9d41f { __NM_KS.with(|k| __nm_kget(&k.__nm_c8e6e865b00ecaceb, || Tstd_Option_bee9d41f { v: Arc::new(__nm_Tstd_Option_bee9d41f::C0) })) }
#[inline]
fn __nm_c8ea61105535806c6() -> Tstd_Option_ea54bddb { __NM_KS.with(|k| __nm_kget(&k.__nm_c8ea61105535806c6, || Tstd_Option_ea54bddb { v: Arc::new(__nm_Tstd_Option_ea54bddb::C0) })) }
#[inline]
fn __nm_c8ebcb35396bd7041() -> Tstrata_types_PersonalKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c8ebcb35396bd7041, || Tstrata_types_PersonalKind { v: Arc::new(__nm_Tstrata_types_PersonalKind::C3) })) }
#[inline]
fn __nm_c8f332e4dc8f6f412() -> Tstrata_types_ObjectAction { __NM_KS.with(|k| __nm_kget(&k.__nm_c8f332e4dc8f6f412, || Tstrata_types_ObjectAction { v: Arc::new(__nm_Tstrata_types_ObjectAction::C0) })) }
#[inline]
fn __nm_c93549dafc4371e72() -> Tstrata_types_PersonalKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c93549dafc4371e72, || Tstrata_types_PersonalKind { v: Arc::new(__nm_Tstrata_types_PersonalKind::C10) })) }
#[inline]
fn __nm_c95badf89945451fb() -> Tstrata_types_ObjectAction { __NM_KS.with(|k| __nm_kget(&k.__nm_c95badf89945451fb, || Tstrata_types_ObjectAction { v: Arc::new(__nm_Tstrata_types_ObjectAction::C3) })) }
#[inline]
fn __nm_c9a7a7c1815e3ffee() -> Tstd_Option_594e27df { __NM_KS.with(|k| __nm_kget(&k.__nm_c9a7a7c1815e3ffee, || Tstd_Option_594e27df { v: Arc::new(__nm_Tstd_Option_594e27df::C0) })) }
#[inline]
fn __nm_c9ab0579caa95c46d() -> Tstrata_types_Normalisation { __NM_KS.with(|k| __nm_kget(&k.__nm_c9ab0579caa95c46d, || Tstrata_types_Normalisation { v: Arc::new(__nm_Tstrata_types_Normalisation::C0) })) }
#[inline]
fn __nm_c9e379bf9c158589b() -> Tstd_Option_d861ee37 { __NM_KS.with(|k| __nm_kget(&k.__nm_c9e379bf9c158589b, || Tstd_Option_d861ee37 { v: Arc::new(__nm_Tstd_Option_d861ee37::C0) })) }
#[inline]
fn __nm_c9f11b76b853d90bc() -> Tstd_Option_50b0918d { __NM_KS.with(|k| __nm_kget(&k.__nm_c9f11b76b853d90bc, || Tstd_Option_50b0918d { v: Arc::new(__nm_Tstd_Option_50b0918d::C0) })) }
#[inline]
fn __nm_c9f508d93c86dee33() -> Tstd_Option_78ae85ed { __NM_KS.with(|k| __nm_kget(&k.__nm_c9f508d93c86dee33, || Tstd_Option_78ae85ed { v: Arc::new(__nm_Tstd_Option_78ae85ed::C0) })) }
#[inline]
fn __nm_ca403c0c2c8b9247d() -> Tstd_Option_0b398a7f { __NM_KS.with(|k| __nm_kget(&k.__nm_ca403c0c2c8b9247d, || Tstd_Option_0b398a7f { v: Arc::new(__nm_Tstd_Option_0b398a7f::C0) })) }
#[inline]
fn __nm_ca5f169613ecd2a58() -> Tstrata_types_RetentionStart { __NM_KS.with(|k| __nm_kget(&k.__nm_ca5f169613ecd2a58, || Tstrata_types_RetentionStart { v: Arc::new(__nm_Tstrata_types_RetentionStart::C1) })) }
#[inline]
fn __nm_ca6ced5531917543d() -> Tstrata_types_AggregateKind { __NM_KS.with(|k| __nm_kget(&k.__nm_ca6ced5531917543d, || Tstrata_types_AggregateKind { v: Arc::new(__nm_Tstrata_types_AggregateKind::C0) })) }
#[inline]
fn __nm_ca93feb11bc843c24() -> Tstd_Option_e79a6ca2 { __NM_KS.with(|k| __nm_kget(&k.__nm_ca93feb11bc843c24, || Tstd_Option_e79a6ca2 { v: Arc::new(__nm_Tstd_Option_e79a6ca2::C0) })) }
#[inline]
fn __nm_caed0da2a3331d3ab() -> Tstd_Option_3f3ebfd3 { __NM_KS.with(|k| __nm_kget(&k.__nm_caed0da2a3331d3ab, || Tstd_Option_3f3ebfd3 { v: Arc::new(__nm_Tstd_Option_3f3ebfd3::C0) })) }
#[inline]
fn __nm_caf90eeb759642e4c() -> Tstd_Option_477ee66a { __NM_KS.with(|k| __nm_kget(&k.__nm_caf90eeb759642e4c, || Tstd_Option_477ee66a { v: Arc::new(__nm_Tstd_Option_477ee66a::C0) })) }
#[inline]
fn __nm_cb168979bbac9ee12() -> Tstd_Option_5f8060c7 { __NM_KS.with(|k| __nm_kget(&k.__nm_cb168979bbac9ee12, || Tstd_Option_5f8060c7 { v: Arc::new(__nm_Tstd_Option_5f8060c7::C0) })) }
#[inline]
fn __nm_cb3a1ad033d2d701e() -> Tstd_Option_95a49c0d { __NM_KS.with(|k| __nm_kget(&k.__nm_cb3a1ad033d2d701e, || Tstd_Option_95a49c0d { v: Arc::new(__nm_Tstd_Option_95a49c0d::C0) })) }
#[inline]
fn __nm_cb783736cea173f42() -> Tstd_Option_10ef3172 { __NM_KS.with(|k| __nm_kget(&k.__nm_cb783736cea173f42, || Tstd_Option_10ef3172 { v: Arc::new(__nm_Tstd_Option_10ef3172::C0) })) }
#[inline]
fn __nm_cc0f9f70262e3a06d() -> Tstd_Option_b41e97d4 { __NM_KS.with(|k| __nm_kget(&k.__nm_cc0f9f70262e3a06d, || Tstd_Option_b41e97d4 { v: Arc::new(__nm_Tstd_Option_b41e97d4::C0) })) }
#[inline]
fn __nm_cc120bd7a76ac76d9() -> Tstrata_types_ObjectAction { __NM_KS.with(|k| __nm_kget(&k.__nm_cc120bd7a76ac76d9, || Tstrata_types_ObjectAction { v: Arc::new(__nm_Tstrata_types_ObjectAction::C2) })) }
#[inline]
fn __nm_cc5186b54e15a72a0() -> Tstrata_types_PersonalKind { __NM_KS.with(|k| __nm_kget(&k.__nm_cc5186b54e15a72a0, || Tstrata_types_PersonalKind { v: Arc::new(__nm_Tstrata_types_PersonalKind::C8) })) }
#[inline]
fn __nm_cc5c4fd67eee07975() -> Tstd_Option_d492c3dc { __NM_KS.with(|k| __nm_kget(&k.__nm_cc5c4fd67eee07975, || Tstd_Option_d492c3dc { v: Arc::new(__nm_Tstd_Option_d492c3dc::C0) })) }
#[inline]
fn __nm_cc60eb234f4245e21() -> Tstd_Option_8d1de041 { __NM_KS.with(|k| __nm_kget(&k.__nm_cc60eb234f4245e21, || Tstd_Option_8d1de041 { v: Arc::new(__nm_Tstd_Option_8d1de041::C0) })) }
#[inline]
fn __nm_cc917c36bad2dd3fb() -> Tstd_Option_88884a1d { __NM_KS.with(|k| __nm_kget(&k.__nm_cc917c36bad2dd3fb, || Tstd_Option_88884a1d { v: Arc::new(__nm_Tstd_Option_88884a1d::C0) })) }
#[inline]
fn __nm_ccaab0d52aaf74b74() -> Tstrata_types_TimeBucketUnit { __NM_KS.with(|k| __nm_kget(&k.__nm_ccaab0d52aaf74b74, || Tstrata_types_TimeBucketUnit { v: Arc::new(__nm_Tstrata_types_TimeBucketUnit::C0) })) }
#[inline]
fn __nm_cccf93e6f609840f3() -> Tstd_Option_bc173aa9 { __NM_KS.with(|k| __nm_kget(&k.__nm_cccf93e6f609840f3, || Tstd_Option_bc173aa9 { v: Arc::new(__nm_Tstd_Option_bc173aa9::C0) })) }
#[inline]
fn __nm_ccfc0a74771f0e8eb() -> Tstrata_types_Resource { __NM_KS.with(|k| __nm_kget(&k.__nm_ccfc0a74771f0e8eb, || Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C1) })) }
#[inline]
fn __nm_cd19ad378b380ffae() -> Tstd_Option_bb34ea62 { __NM_KS.with(|k| __nm_kget(&k.__nm_cd19ad378b380ffae, || Tstd_Option_bb34ea62 { v: Arc::new(__nm_Tstd_Option_bb34ea62::C0) })) }
#[inline]
fn __nm_cd72e1e8604fd889c() -> Tstrata_types_TimeBucketUnit { __NM_KS.with(|k| __nm_kget(&k.__nm_cd72e1e8604fd889c, || Tstrata_types_TimeBucketUnit { v: Arc::new(__nm_Tstrata_types_TimeBucketUnit::C1) })) }
#[inline]
fn __nm_cd7e907b0be59c8de() -> Tstrata_types_Action { __NM_KS.with(|k| __nm_kget(&k.__nm_cd7e907b0be59c8de, || Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C1) })) }
#[inline]
fn __nm_cd7f6232710ce83c1() -> Tstd_Option_9a3a06b6 { __NM_KS.with(|k| __nm_kget(&k.__nm_cd7f6232710ce83c1, || Tstd_Option_9a3a06b6 { v: Arc::new(__nm_Tstd_Option_9a3a06b6::C0) })) }
#[inline]
fn __nm_cd8553772cad69445() -> Tstrata_types_Action { __NM_KS.with(|k| __nm_kget(&k.__nm_cd8553772cad69445, || Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) })) }
#[inline]
fn __nm_cd96192a44811aec5() -> Tstd_Option_74cdfe84 { __NM_KS.with(|k| __nm_kget(&k.__nm_cd96192a44811aec5, || Tstd_Option_74cdfe84 { v: Arc::new(__nm_Tstd_Option_74cdfe84::C0) })) }
#[inline]
fn __nm_cd9cb80b9fe91b513() -> Tstd_Option_b0464396 { __NM_KS.with(|k| __nm_kget(&k.__nm_cd9cb80b9fe91b513, || Tstd_Option_b0464396 { v: Arc::new(__nm_Tstd_Option_b0464396::C0) })) }
#[inline]
fn __nm_cdc2d3c15fea4201d() -> Tstrata_types_PersonalKind { __NM_KS.with(|k| __nm_kget(&k.__nm_cdc2d3c15fea4201d, || Tstrata_types_PersonalKind { v: Arc::new(__nm_Tstrata_types_PersonalKind::C9) })) }
#[inline]
fn __nm_ce7157f0ebc9a9589() -> Tstrata_types_PersonalKind { __NM_KS.with(|k| __nm_kget(&k.__nm_ce7157f0ebc9a9589, || Tstrata_types_PersonalKind { v: Arc::new(__nm_Tstrata_types_PersonalKind::C5) })) }
#[inline]
fn __nm_ce7554af0ee394747() -> Tstd_Option_78d0d399 { __NM_KS.with(|k| __nm_kget(&k.__nm_ce7554af0ee394747, || Tstd_Option_78d0d399 { v: Arc::new(__nm_Tstd_Option_78d0d399::C0) })) }
#[inline]
fn __nm_ce976b50b3a22bcf2() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.__nm_ce976b50b3a22bcf2, || Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) })) }
#[inline]
fn __nm_ceb05edfd31290cd3() -> Tstrata_types_DataSubject { __NM_KS.with(|k| __nm_kget(&k.__nm_ceb05edfd31290cd3, || Tstrata_types_DataSubject { v: Arc::new(__nm_Tstrata_types_DataSubject::C0) })) }
#[inline]
fn __nm_cf41e63b780d03150() -> Tstrata_types_PersonalKind { __NM_KS.with(|k| __nm_kget(&k.__nm_cf41e63b780d03150, || Tstrata_types_PersonalKind { v: Arc::new(__nm_Tstrata_types_PersonalKind::C7) })) }
#[inline]
fn __nm_cf4f789ea8d153cdf() -> Tstrata_types_Action { __NM_KS.with(|k| __nm_kget(&k.__nm_cf4f789ea8d153cdf, || Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C2) })) }
#[inline]
fn __nm_cf63642b0f68bb548() -> Tstd_Option_b7a94a80 { __NM_KS.with(|k| __nm_kget(&k.__nm_cf63642b0f68bb548, || Tstd_Option_b7a94a80 { v: Arc::new(__nm_Tstd_Option_b7a94a80::C0) })) }
#[inline]
fn __nm_cf754774797bb76dc() -> Tstd_Option_91fae558 { __NM_KS.with(|k| __nm_kget(&k.__nm_cf754774797bb76dc, || Tstd_Option_91fae558 { v: Arc::new(__nm_Tstd_Option_91fae558::C0) })) }
#[inline]
fn __nm_cfb51257b30b1894c() -> Tstd_Option_1afbf9d3 { __NM_KS.with(|k| __nm_kget(&k.__nm_cfb51257b30b1894c, || Tstd_Option_1afbf9d3 { v: Arc::new(__nm_Tstd_Option_1afbf9d3::C0) })) }
#[inline]
fn __nm_t00080288ac1d1621() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t00080288ac1d1621, || Arc::new(String::from("invalid length 0, expected struct QueryDef with 9 elements")))) }
#[inline]
fn __nm_t0028962f4666dbd0() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0028962f4666dbd0, || Arc::new(String::from("struct variant")))) }
#[inline]
fn __nm_t0251cc8ec665f151() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0251cc8ec665f151, || Arc::new(String::from("struct RoleDef")))) }
#[inline]
fn __nm_t02d14cd2362231c2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t02d14cd2362231c2, || Arc::new(String::from("missing field `published`")))) }
#[inline]
fn __nm_t03a77ebbbdfa35e4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t03a77ebbbdfa35e4, || Arc::new(String::from("invalid length 0, expected struct TimeBucket with 3 elements")))) }
#[inline]
fn __nm_t06468fa7a28db9a2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t06468fa7a28db9a2, || Arc::new(String::from("invalid length 1, expected struct OrderKey with 2 elements")))) }
#[inline]
fn __nm_t068f0a7ed8361bd3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t068f0a7ed8361bd3, || Arc::new(String::from("missing field `required`")))) }
#[inline]
fn __nm_t06e94b1633c247df() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t06e94b1633c247df, || Arc::new(String::from("struct QueryDef")))) }
#[inline]
fn __nm_t0822f7151675acc7() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0822f7151675acc7, || Arc::new(String::from("invalid length 4, expected struct FieldDef with 10 elements")))) }
#[inline]
fn __nm_t08e5c3d3622e9594() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t08e5c3d3622e9594, || Arc::new(String::from("subject")))) }
#[inline]
fn __nm_t08f0939b59186bba() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t08f0939b59186bba, || Arc::new(String::from("kind")))) }
#[inline]
fn __nm_t091fd52a74634f64() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t091fd52a74634f64, || Arc::new(String::from("scan_bound")))) }
#[inline]
fn __nm_t0972914bacde1a28() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0972914bacde1a28, || Arc::new(String::from("invalid length 0, expected struct FieldDef with 10 elements")))) }
#[inline]
fn __nm_t0a55504a9923757d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0a55504a9923757d, || Arc::new(String::from("missing field `days`")))) }
#[inline]
fn __nm_t0b45c49bc5bf58a8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0b45c49bc5bf58a8, || Arc::new(String::from("invalid length 1, expected struct IndexPosition with 2 elements")))) }
#[inline]
fn __nm_t0bb318233ddb922b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0bb318233ddb922b, || Arc::new(String::from("struct IndexPosition")))) }
#[inline]
fn __nm_t0c93fb139185627f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0c93fb139185627f, || Arc::new(String::from("invalid length 5, expected struct QueryDef with 9 elements")))) }
#[inline]
fn __nm_t0fea3d1aa29beb57() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0fea3d1aa29beb57, || Arc::new(String::from("missing field `order`")))) }
#[inline]
fn __nm_t118eb1d75c9ec07e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t118eb1d75c9ec07e, || Arc::new(String::from("missing field `params`")))) }
#[inline]
fn __nm_t14bf1e3e4ed2be81() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t14bf1e3e4ed2be81, || Arc::new(String::from("invalid length 1, expected struct TreeDef with 3 elements")))) }
#[inline]
fn __nm_t15fa2a28dd9ec0ef() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t15fa2a28dd9ec0ef, || Arc::new(String::from("struct ConstraintDef")))) }
#[inline]
fn __nm_t16c8311090c79a7a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t16c8311090c79a7a, || Arc::new(String::from("invalid length 0, expected struct RowJoin with 4 elements")))) }
#[inline]
fn __nm_t17f257ef7a888b42() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t17f257ef7a888b42, || Arc::new(String::from("query")))) }
#[inline]
fn __nm_t1a6fd7165f60f84a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1a6fd7165f60f84a, || Arc::new(String::from("invalid length 6, expected struct AggregateDef with 10 elements")))) }
#[inline]
fn __nm_t1b4348f92b7eb981() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1b4348f92b7eb981, || Arc::new(String::from("missing field `message`")))) }
#[inline]
fn __nm_t1d1ab85876bff785() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1d1ab85876bff785, || Arc::new(String::from("invalid length 3, expected struct PublicationDef with 9 elements")))) }
#[inline]
fn __nm_t1d694e1849029594() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1d694e1849029594, || Arc::new(String::from("withdrawn")))) }
#[inline]
fn __nm_t2161c7a6ad8315e4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2161c7a6ad8315e4, || Arc::new(String::from("personal")))) }
#[inline]
fn __nm_t23be2c3acf8a9348() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t23be2c3acf8a9348, || Arc::new(String::from("missing field `expr`")))) }
#[inline]
fn __nm_t2553fbc59d76041a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2553fbc59d76041a, || Arc::new(String::from("role")))) }
#[inline]
fn __nm_t25958ba7e5a35633() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t25958ba7e5a35633, || Arc::new(String::from("invalid length 1, expected struct AggregateDef with 10 elements")))) }
#[inline]
fn __nm_t2601ca524aa52fdc() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2601ca524aa52fdc, || Arc::new(String::from("include")))) }
#[inline]
fn __nm_t277b81231f4c8d95() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t277b81231f4c8d95, || Arc::new(String::from("struct RowMark")))) }
#[inline]
fn __nm_t28393627fe645ae4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t28393627fe645ae4, || Arc::new(String::from("invalid length 1, expected struct RetentionRule with 2 elements")))) }
#[inline]
fn __nm_t296251c7ca48ed74() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t296251c7ca48ed74, || Arc::new(String::from("missing field `via`")))) }
#[inline]
fn __nm_t2a76eab95a78aef3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2a76eab95a78aef3, || Arc::new(String::from("read")))) }
#[inline]
fn __nm_t2b04c6083bc9ef50() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2b04c6083bc9ef50, || Arc::new(String::from("missing field `resource`")))) }
#[inline]
fn __nm_t2d60b2b1a716461a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2d60b2b1a716461a, || Arc::new(String::from("params")))) }
#[inline]
fn __nm_t2f69cb01e0038a13() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2f69cb01e0038a13, || Arc::new(String::from("missing field `state_field`")))) }
#[inline]
fn __nm_t3274f4f4907c5246() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3274f4f4907c5246, || Arc::new(String::from("invalid length 3, expected struct PolicyDef with 5 elements")))) }
#[inline]
fn __nm_t352ad1b9619cd17d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t352ad1b9619cd17d, || Arc::new(String::from("invalid length 3, expected struct FieldDef with 10 elements")))) }
#[inline]
fn __nm_t3aa5b753ed597178() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3aa5b753ed597178, || Arc::new(String::from("bucket")))) }
#[inline]
fn __nm_t3d0e99ffb0fc9c95() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3d0e99ffb0fc9c95, || Arc::new(String::from("missing field `descending`")))) }
#[inline]
fn __nm_t3d400d3b9e7b96d9() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3d400d3b9e7b96d9, || Arc::new(String::from("invalid length 1, expected struct QueryDef with 9 elements")))) }
#[inline]
fn __nm_t3f7e4ecaad55dada() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3f7e4ecaad55dada, || Arc::new(String::from("label")))) }
#[inline]
fn __nm_t4127c221ba0a7d8f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4127c221ba0a7d8f, || Arc::new(String::from("invalid length 2, expected struct QueryDef with 9 elements")))) }
#[inline]
fn __nm_t433218495f2dcbde() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t433218495f2dcbde, || Arc::new(String::from("string or map")))) }
#[inline]
fn __nm_t4598f97d3fb2b494() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4598f97d3fb2b494, || Arc::new(String::from("group_by")))) }
#[inline]
fn __nm_t48d9220caae0810f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t48d9220caae0810f, || Arc::new(String::from("invalid length ")))) }
#[inline]
fn __nm_t48dd6552762b2e09() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t48dd6552762b2e09, || Arc::new(String::from("missing field `route`")))) }
#[inline]
fn __nm_t48f3c520149cff6d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t48f3c520149cff6d, || Arc::new(String::from("invalid length 2, expected struct RowJoin with 4 elements")))) }
#[inline]
fn __nm_t49c81d6c346699af() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t49c81d6c346699af, || Arc::new(String::from("missing field `fields`")))) }
#[inline]
fn __nm_t49fb22fc436165b3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t49fb22fc436165b3, || Arc::new(String::from("marks")))) }
#[inline]
fn __nm_t4cc0b98b07ba6f66() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4cc0b98b07ba6f66, || Arc::new(String::from("missing field `searchable`")))) }
#[inline]
fn __nm_t4eb20921f33ca459() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4eb20921f33ca459, || Arc::new(String::from("actions")))) }
#[inline]
fn __nm_t4ed8d0606d93fae9() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4ed8d0606d93fae9, || Arc::new(String::from("missing field `unique`")))) }
#[inline]
fn __nm_t4eec5f2afc03cc18() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4eec5f2afc03cc18, || Arc::new(String::from("missing field `sections`")))) }
#[inline]
fn __nm_t4fedd35a5b9918c4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4fedd35a5b9918c4, || Arc::new(String::from("object")))) }
#[inline]
fn __nm_t514e1325cb377385() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t514e1325cb377385, || Arc::new(String::from("struct ViewDef")))) }
#[inline]
fn __nm_t5284ada29375b009() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5284ada29375b009, || Arc::new(String::from("invalid length 1, expected struct RowJoin with 4 elements")))) }
#[inline]
fn __nm_t53cd53bceb4feb53() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t53cd53bceb4feb53, || Arc::new(String::from("missing field `key`")))) }
#[inline]
fn __nm_t54e5a82a5d63fe54() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t54e5a82a5d63fe54, || Arc::new(String::from("append_only")))) }
#[inline]
fn __nm_t58711169396ded5c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t58711169396ded5c, || Arc::new(String::from("maintained")))) }
#[inline]
fn __nm_t58ee0049eca94dd0() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t58ee0049eca94dd0, || Arc::new(String::from("fan_out")))) }
#[inline]
fn __nm_t58fc7e9a57781487() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t58fc7e9a57781487, || Arc::new(String::from("normalise")))) }
#[inline]
fn __nm_t5a74633fe41362d6() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5a74633fe41362d6, || Arc::new(String::from("invalid length 0, expected struct RetentionRule with 2 elements")))) }
#[inline]
fn __nm_t5aa4e50f893dd779() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5aa4e50f893dd779, || Arc::new(String::from("invalid length 2, expected struct ObjectTypeDef with 11 elements")))) }
#[inline]
fn __nm_t5c2699dfcb53362e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5c2699dfcb53362e, || Arc::new(String::from("descending")))) }
#[inline]
fn __nm_t5d21cebdbe23a6c0() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5d21cebdbe23a6c0, || Arc::new(String::from("offset_minutes")))) }
#[inline]
fn __nm_t5e9f61855bce3250() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5e9f61855bce3250, || Arc::new(String::from("computed")))) }
#[inline]
fn __nm_t606212efb0adb18f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t606212efb0adb18f, || Arc::new(String::from("order")))) }
#[inline]
fn __nm_t60cbb83b9dcc4e6b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t60cbb83b9dcc4e6b, || Arc::new(String::from("invalid length 1, expected struct RoleDef with 2 elements")))) }
#[inline]
fn __nm_t60d6c558390a803b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t60d6c558390a803b, || Arc::new(String::from("missing field `value`")))) }
#[inline]
fn __nm_t6637f98eefd5393d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6637f98eefd5393d, || Arc::new(String::from("aggregate")))) }
#[inline]
fn __nm_t66a99ee02ba02744() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t66a99ee02ba02744, || Arc::new(String::from("invalid length 2, expected struct PublicationDef with 9 elements")))) }
#[inline]
fn __nm_t6828536a8a927c96() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6828536a8a927c96, || Arc::new(String::from("missing field `withdrawn`")))) }
#[inline]
fn __nm_t68acc07d2c857dfe() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t68acc07d2c857dfe, || Arc::new(String::from("via")))) }
#[inline]
fn __nm_t697648e1e5a3e1cb() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t697648e1e5a3e1cb, || Arc::new(String::from("missing field `root`")))) }
#[inline]
fn __nm_t6c63e3abc2afa4d9() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6c63e3abc2afa4d9, || Arc::new(String::from("missing field `ty`")))) }
#[inline]
fn __nm_t6ddbb70841566b0d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6ddbb70841566b0d, || Arc::new(String::from("n")))) }
#[inline]
fn __nm_t6fa38287be675117() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6fa38287be675117, || Arc::new(String::from("invalid length 1, expected struct UniqueDef with 3 elements")))) }
#[inline]
fn __nm_t6fdf35465648789f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6fdf35465648789f, || Arc::new(String::from("missing field `constraints`")))) }
#[inline]
fn __nm_t71c26546aa007f41() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t71c26546aa007f41, || Arc::new(String::from("invalid length 1, expected struct FieldDef with 10 elements")))) }
#[inline]
fn __nm_t73e1ba5feb5a9c4d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t73e1ba5feb5a9c4d, || Arc::new(String::from("draft")))) }
#[inline]
fn __nm_t74b467cb121e181c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t74b467cb121e181c, || Arc::new(String::from("published")))) }
#[inline]
fn __nm_t759c8cc1ed64c3c2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t759c8cc1ed64c3c2, || Arc::new(String::from("missing field `object`")))) }
#[inline]
fn __nm_t78ef427f436ac9c1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t78ef427f436ac9c1, || Arc::new(String::from("review_run_field")))) }
#[inline]
fn __nm_t7aae0c8594a563b5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7aae0c8594a563b5, || Arc::new(String::from("invalid length 2, expected struct ConstraintDef with 3 elements")))) }
#[inline]
fn __nm_t7c1bc74605ff0822() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7c1bc74605ff0822, || Arc::new(String::from("invalid length 3, expected struct ObjectTypeDef with 11 elements")))) }
#[inline]
fn __nm_t7d245b4189141b95() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7d245b4189141b95, || Arc::new(String::from("invalid length 0, expected struct OrderKey with 2 elements")))) }
#[inline]
fn __nm_t7dbf7130afe2cbb6() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7dbf7130afe2cbb6, || Arc::new(String::from("missing field `unit`")))) }
#[inline]
fn __nm_t7de66865b572c372() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7de66865b572c372, || Arc::new(String::from("key")))) }
#[inline]
fn __nm_t8145eac8b439b158() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8145eac8b439b158, || Arc::new(String::from("unknown variant `")))) }
#[inline]
fn __nm_t81b9773e69603ab2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t81b9773e69603ab2, || Arc::new(String::from("missing field `subject`")))) }
#[inline]
fn __nm_t82e6c5a08f6d9f56() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t82e6c5a08f6d9f56, || Arc::new(String::from("missing field `single`")))) }
#[inline]
fn __nm_t8632ec57579142db() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8632ec57579142db, || Arc::new(String::from("searchable")))) }
#[inline]
fn __nm_t876b87e14d052edf() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t876b87e14d052edf, || Arc::new(String::from("week_start")))) }
#[inline]
fn __nm_t8872a3b7217a8051() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8872a3b7217a8051, || Arc::new(String::from("markdown")))) }
#[inline]
fn __nm_t8ad371f774f48754() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8ad371f774f48754, || Arc::new(String::from("audience")))) }
#[inline]
fn __nm_t8ca0c0fe8aa8c5e2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8ca0c0fe8aa8c5e2, || Arc::new(String::from("missing field `max_depth`")))) }
#[inline]
fn __nm_t8cfc77e752e73129() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8cfc77e752e73129, || Arc::new(String::from("invalid length 2, expected struct FieldDef with 10 elements")))) }
#[inline]
fn __nm_t8d53b279f1d70d53() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8d53b279f1d70d53, || Arc::new(String::from("limit")))) }
#[inline]
fn __nm_t8e072875cd92f040() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8e072875cd92f040, || Arc::new(String::from("invalid length 0, expected struct PersonalDeclaration with 3 elements")))) }
#[inline]
fn __nm_t9157f1df17d5407a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9157f1df17d5407a, || Arc::new(String::from("invalid length 2, expected struct PolicyDef with 5 elements")))) }
#[inline]
fn __nm_t920a34e93082b25b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t920a34e93082b25b, || Arc::new(String::from("invalid length 0, expected struct ObjectTypeDef with 11 elements")))) }
#[inline]
fn __nm_t92870b63664f1d9a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t92870b63664f1d9a, || Arc::new(String::from("missing field `include`")))) }
#[inline]
fn __nm_t92f13af8cbebf301() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t92f13af8cbebf301, || Arc::new(String::from("invalid type: unit variant, expected struct variant")))) }
#[inline]
fn __nm_t9314295f797c7411() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9314295f797c7411, || Arc::new(String::from("field")))) }
#[inline]
fn __nm_t96ee68cd03f2d0ec() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t96ee68cd03f2d0ec, || Arc::new(String::from("aggregates")))) }
#[inline]
fn __nm_t985d74bdfb91e701() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t985d74bdfb91e701, || Arc::new(String::from("struct TimeBucket")))) }
#[inline]
fn __nm_t98f066b43256ae37() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t98f066b43256ae37, || Arc::new(String::from("retention")))) }
#[inline]
fn __nm_t99445b6fcd402a7e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t99445b6fcd402a7e, || Arc::new(String::from("missing field `actions`")))) }
#[inline]
fn __nm_t9a038eec1893b4f6() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9a038eec1893b4f6, || Arc::new(String::from("struct UniqueDef")))) }
#[inline]
fn __nm_t9e1b3446b763ec28() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9e1b3446b763ec28, || Arc::new(String::from("args")))) }
#[inline]
fn __nm_ta36a90983d01a4bb() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta36a90983d01a4bb, || Arc::new(String::from("struct RowJoin")))) }
#[inline]
fn __nm_ta47c8abb316740f1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta47c8abb316740f1, || Arc::new(String::from("default")))) }
#[inline]
fn __nm_ta5022c37584ba8ba() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta5022c37584ba8ba, || Arc::new(String::from("state_field")))) }
#[inline]
fn __nm_ta503eb0f6db6bdaa() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta503eb0f6db6bdaa, || Arc::new(String::from("struct OrderKey")))) }
#[inline]
fn __nm_ta50ddc87433ae1e0() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta50ddc87433ae1e0, || Arc::new(String::from("ty")))) }
#[inline]
fn __nm_ta60ad34fac54a77b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta60ad34fac54a77b, || Arc::new(String::from("unique")))) }
#[inline]
fn __nm_ta67c27e0262e6a6e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta67c27e0262e6a6e, || Arc::new(String::from("missing field `args`")))) }
#[inline]
fn __nm_taa009a244ca756a6() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_taa009a244ca756a6, || Arc::new(String::from("sections")))) }
#[inline]
fn __nm_taa4cf068636c84c3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_taa4cf068636c84c3, || Arc::new(String::from("invalid length 0, expected struct UniqueDef with 3 elements")))) }
#[inline]
fn __nm_taa69f3192b956b46() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_taa69f3192b956b46, || Arc::new(String::from("from")))) }
#[inline]
fn __nm_taac851aa4442229d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_taac851aa4442229d, || Arc::new(String::from("condition")))) }
#[inline]
fn __nm_tad999cb3595f2e29() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tad999cb3595f2e29, || Arc::new(String::from("route")))) }
#[inline]
fn __nm_tae65e0d5ecb5b2a7() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tae65e0d5ecb5b2a7, || Arc::new(String::from("missing field `draft`")))) }
#[inline]
fn __nm_taf37f50cf07d7049() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_taf37f50cf07d7049, || Arc::new(String::from("tree")))) }
#[inline]
fn __nm_tb0520e1a5a85dd8e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb0520e1a5a85dd8e, || Arc::new(String::from("invalid value: map, expected map with a single key")))) }
#[inline]
fn __nm_tb1535ee18e138d45() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb1535ee18e138d45, || Arc::new(String::from("message")))) }
#[inline]
fn __nm_tb24a5876733d2e89() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb24a5876733d2e89, || Arc::new(String::from("value")))) }
#[inline]
fn __nm_tb258f5594d4ba130() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb258f5594d4ba130, || Arc::new(String::from("missing field `query`")))) }
#[inline]
fn __nm_tb499f6c82ead4f55() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb499f6c82ead4f55, || Arc::new(String::from("struct RetentionRule")))) }
#[inline]
fn __nm_tb663072b74bfeb15() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb663072b74bfeb15, || Arc::new(String::from("struct PersonalDeclaration")))) }
#[inline]
fn __nm_tb76ab85461c70eb3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb76ab85461c70eb3, || Arc::new(String::from("constraints")))) }
#[inline]
fn __nm_tb9168f294897a0e9() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb9168f294897a0e9, || Arc::new(String::from("invalid length 1, expected struct PersonalDeclaration with 3 elements")))) }
#[inline]
fn __nm_tba0407c8172dc2f1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tba0407c8172dc2f1, || Arc::new(String::from("invalid length 1, expected struct PublicationDef with 9 elements")))) }
#[inline]
fn __nm_tbb8bf30fd8bfc41d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tbb8bf30fd8bfc41d, || Arc::new(String::from("struct SummaryDecl")))) }
#[inline]
fn __nm_tbccf9675ddb4e96c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tbccf9675ddb4e96c, || Arc::new(String::from("required")))) }
#[inline]
fn __nm_tbe481a2123173c0e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tbe481a2123173c0e, || Arc::new(String::from("invalid length 1, expected struct ObjectTypeDef with 11 elements")))) }
#[inline]
fn __nm_tbefa13d98c6c6222() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tbefa13d98c6c6222, || Arc::new(String::from("invalid length 1, expected struct PolicyDef with 5 elements")))) }
#[inline]
fn __nm_tc1c2a820710cca20() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc1c2a820710cca20, || Arc::new(String::from("invalid length 4, expected struct QueryDef with 9 elements")))) }
#[inline]
fn __nm_tc292e53da8632111() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc292e53da8632111, || Arc::new(String::from("invalid length 0, expected struct RoleDef with 2 elements")))) }
#[inline]
fn __nm_tc2a74d988dc39fe1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc2a74d988dc39fe1, || Arc::new(String::from("invalid length 0, expected struct PublicationDef with 9 elements")))) }
#[inline]
fn __nm_tc2d30be1179df9e8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc2d30be1179df9e8, || Arc::new(String::from("invalid length 3, expected struct QueryDef with 9 elements")))) }
#[inline]
fn __nm_tc2e7201d1774c977() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc2e7201d1774c977, || Arc::new(String::from("invalid length 0, expected struct TreeDef with 3 elements")))) }
#[inline]
fn __nm_tc4dd261c2c325b08() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc4dd261c2c325b08, || Arc::new(String::from("missing field `audience`")))) }
#[inline]
fn __nm_tc7767cca0977c447() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc7767cca0977c447, || Arc::new(String::from("missing field `id`")))) }
#[inline]
fn __nm_tca7f3c9578f6ffac() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tca7f3c9578f6ffac, || Arc::new(String::from("struct ObjectTypeDef")))) }
#[inline]
fn __nm_tcbfb43493599edd4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tcbfb43493599edd4, || Arc::new(String::from("invalid length 0, expected struct SummaryDecl with 2 elements")))) }
#[inline]
fn __nm_tcc65a358ebe2d6d4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tcc65a358ebe2d6d4, || Arc::new(String::from("title")))) }
#[inline]
fn __nm_tcd03769205513095() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tcd03769205513095, || Arc::new(String::from("invalid length 2, expected struct UniqueDef with 3 elements")))) }
#[inline]
fn __nm_td022ee7d29a2ba41() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td022ee7d29a2ba41, || Arc::new(String::from("group_by_second")))) }
#[inline]
fn __nm_td27c081e9849017b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td27c081e9849017b, || Arc::new(String::from("missing field `markdown`")))) }
#[inline]
fn __nm_td6b8d9a1c545a43f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td6b8d9a1c545a43f, || Arc::new(String::from("resource")))) }
#[inline]
fn __nm_td7892d6cb997bf75() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td7892d6cb997bf75, || Arc::new(String::from("struct PolicyDef")))) }
#[inline]
fn __nm_td82a524216cefb20() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td82a524216cefb20, || Arc::new(String::from("invalid length 0, expected struct ConstraintDef with 3 elements")))) }
#[inline]
fn __nm_td8b117c35c1afc34() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td8b117c35c1afc34, || Arc::new(String::from("invalid length 5, expected struct FieldDef with 10 elements")))) }
#[inline]
fn __nm_td8b5d4beaed4cdb4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td8b5d4beaed4cdb4, || Arc::new(String::from("missing field `label`")))) }
#[inline]
fn __nm_td9a955d19b38d96f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td9a955d19b38d96f, || Arc::new(String::from("joins")))) }
#[inline]
fn __nm_td9d96cb8d1dc2af2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td9d96cb8d1dc2af2, || Arc::new(String::from("struct PublicationDef")))) }
#[inline]
fn __nm_td9ffd4d1b98e3413() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td9ffd4d1b98e3413, || Arc::new(String::from("missing field `scan_bound`")))) }
#[inline]
fn __nm_tdaf93fff9c2ac2e5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tdaf93fff9c2ac2e5, || Arc::new(String::from("single")))) }
#[inline]
fn __nm_tdde0a7e9ff43c4b0() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tdde0a7e9ff43c4b0, || Arc::new(String::from("missing field `from`")))) }
#[inline]
fn __nm_tde764d969ea4017b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tde764d969ea4017b, || Arc::new(String::from("struct ViewSection")))) }
#[inline]
fn __nm_tdee2682da2e8ecd8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tdee2682da2e8ecd8, || Arc::new(String::from("missing field `aggregate`")))) }
#[inline]
fn __nm_tdf174922d38a9e92() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tdf174922d38a9e92, || Arc::new(String::from("unit")))) }
#[inline]
fn __nm_te14da5a8a3fdd277() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te14da5a8a3fdd277, || Arc::new(String::from("missing field `field`")))) }
#[inline]
fn __nm_te1e456b831e8978e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te1e456b831e8978e, || Arc::new(String::from("invalid length 7, expected struct AggregateDef with 10 elements")))) }
#[inline]
fn __nm_te28b950d8c7e756a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te28b950d8c7e756a, || Arc::new(String::from("invalid length 0, expected struct PolicyDef with 5 elements")))) }
#[inline]
fn __nm_te2ccc53d2c9bff97() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te2ccc53d2c9bff97, || Arc::new(String::from("struct AggregateDef")))) }
#[inline]
fn __nm_te38a639468ae3981() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te38a639468ae3981, || Arc::new(String::from("invalid length 1, expected struct ConstraintDef with 3 elements")))) }
#[inline]
fn __nm_te3b982020e420230() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te3b982020e420230, || Arc::new(String::from("max_depth")))) }
#[inline]
fn __nm_te419bbbe292df03b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te419bbbe292df03b, || Arc::new(String::from("time_field")))) }
#[inline]
fn __nm_te654866c8ae40c16() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te654866c8ae40c16, || Arc::new(String::from("invalid type: unit variant, expected newtype variant")))) }
#[inline]
fn __nm_te6f22651150b4177() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te6f22651150b4177, || Arc::new(String::from("missing field `kind`")))) }
#[inline]
fn __nm_tea36f69bb5c793b6() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tea36f69bb5c793b6, || Arc::new(String::from("declared_fields")))) }
#[inline]
fn __nm_teac0804f4a502ccb() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_teac0804f4a502ccb, || Arc::new(String::from("struct FieldDef")))) }
#[inline]
fn __nm_teac6c07bdd4bdac9() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_teac6c07bdd4bdac9, || Arc::new(String::from("review_workflow")))) }
#[inline]
fn __nm_tead8a6bef35c2804() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tead8a6bef35c2804, || Arc::new(String::from("invalid length 0, expected struct IndexPosition with 2 elements")))) }
#[inline]
fn __nm_teb79b8839102eddf() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_teb79b8839102eddf, || Arc::new(String::from("days")))) }
#[inline]
fn __nm_teb7f746cf12280ef() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_teb7f746cf12280ef, || Arc::new(String::from("invalid length 4, expected struct PolicyDef with 5 elements")))) }
#[inline]
fn __nm_tec5dfbde852a1a84() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tec5dfbde852a1a84, || Arc::new(String::from("publication")))) }
#[inline]
fn __nm_tecb33fca1e10cfc7() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tecb33fca1e10cfc7, || Arc::new(String::from("a value of type ")))) }
#[inline]
fn __nm_tecc58eeb14bc3d1c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tecc58eeb14bc3d1c, || Arc::new(String::from("invalid length 0, expected struct AggregateDef with 10 elements")))) }
#[inline]
fn __nm_tf0cc36e28a261099() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf0cc36e28a261099, || Arc::new(String::from("invalid length 2, expected struct PersonalDeclaration with 3 elements")))) }
#[inline]
fn __nm_tf1bc5df6ef05d80c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf1bc5df6ef05d80c, || Arc::new(String::from("in_review")))) }
#[inline]
fn __nm_tf2d37bab0f25f355() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf2d37bab0f25f355, || Arc::new(String::from("root")))) }
#[inline]
fn __nm_tf3f8f96fae6e76bf() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf3f8f96fae6e76bf, || Arc::new(String::from("filter")))) }
#[inline]
fn __nm_tf48f99093085d72a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf48f99093085d72a, || Arc::new(String::from("missing field `role`")))) }
#[inline]
fn __nm_tf496d955f1887b2c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf496d955f1887b2c, || Arc::new(String::from("approved")))) }
#[inline]
fn __nm_tf74b34e4b009b46a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf74b34e4b009b46a, || Arc::new(String::from("translation_group")))) }
#[inline]
fn __nm_tf8ef6057990d8424() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf8ef6057990d8424, || Arc::new(String::from("missing field `title`")))) }
#[inline]
fn __nm_tfb4ab9dc95bbb5e5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tfb4ab9dc95bbb5e5, || Arc::new(String::from("expr")))) }
#[inline]
fn __nm_tfb57c70901b14bad() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tfb57c70901b14bad, || Arc::new(String::from("fields")))) }
#[inline]
fn __nm_tfc254c874bc77c8c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tfc254c874bc77c8c, || Arc::new(String::from("invalid length 2, expected struct TreeDef with 3 elements")))) }
#[inline]
fn __nm_tfc85e684736b46aa() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tfc85e684736b46aa, || Arc::new(String::from("struct TreeDef")))) }
#[inline]
fn __nm_tfde4253a55b7c4de() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tfde4253a55b7c4de, || Arc::new(String::from("id")))) }
#[inline]
fn __nm_tff7f782984de6f2c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tff7f782984de6f2c, || Arc::new(String::from("language_field")))) }

