#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
use nms_strata_kernel_debug_cyc::*;
use nms_strata_kernel_json_de::*;
use nms_strata_kernel_json_de_types_1::*;
use nms_strata_kernel_json_de_types_2::*;
use nms_strata_kernel_json_de_types_3::*;
use nms_strata_kernel_model::*;
use nms_strata_types_1::*;
use nms_strata_types_2::*;

pub fn k_strata_kernel_json_de_types_Action_64bc68af(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_5e924abe {
let mut r_111: Tstrata_types_Result_5e924abe;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_5: Arc<String>;
let mut x_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: u8;
let mut r_25: Tstrata_types_Result_5e924abe;
v_5 = __f0.clone();
x_6 = v_5;
t_7 = k_strata_kernel_json_de_types_Action_64bc68af_kc7f90df3();
t_8 = __nm_seq(&*{x_6.clone()}, &*{t_7});
if (t_8) != 0 {
r_25 = k_strata_kernel_json_de_types_Action_64bc68af_kc42327da();
} else {
let mut t_9: Arc<String>;
let mut t_10: u8;
let mut r_24: Tstrata_types_Result_5e924abe;
t_9 = k_strata_kernel_json_de_types_Action_64bc68af_ka4c5286e();
t_10 = __nm_seq(&*{x_6.clone()}, &*{t_9});
if (t_10) != 0 {
r_24 = k_strata_kernel_json_de_types_Action_64bc68af_k4f26d23e();
} else {
let mut t_11: Arc<String>;
let mut t_12: u8;
let mut r_23: Tstrata_types_Result_5e924abe;
t_11 = k_strata_kernel_json_de_types_Action_64bc68af_k71ddbc92();
t_12 = __nm_seq(&*{x_6.clone()}, &*{t_11});
if (t_12) != 0 {
r_23 = k_strata_kernel_json_de_types_Action_64bc68af_kaacd4579();
} else {
let mut t_13: Arc<String>;
let mut t_14: u8;
let mut r_22: Tstrata_types_Result_5e924abe;
t_13 = k_strata_kernel_json_de_types_Action_64bc68af_k41f91430();
t_14 = __nm_seq(&*{x_6.clone()}, &*{t_13});
if (t_14) != 0 {
r_22 = k_strata_kernel_json_de_types_Action_64bc68af_k49882dd5();
} else {
let mut t_15: Arc<String>;
let mut t_16: u8;
let mut r_21: Tstrata_types_Result_5e924abe;
t_15 = k_strata_kernel_json_de_types_Action_64bc68af_k887aa5b0();
t_16 = __nm_seq(&*{x_6.clone()}, &*{t_15});
if (t_16) != 0 {
r_21 = k_strata_kernel_json_de_types_Action_64bc68af_kf11552a5();
} else {
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
t_17 = k_strata_kernel_json_de_types_Action_64bc68af_k66805bf4();
t_18 = __nm_cat(t_17, &*{x_6});
t_19 = k_strata_kernel_json_de_types_Action_64bc68af_k9e1380a0();
t_20 = __nm_cat(t_18, &*{t_19});
r_21 = Tstrata_types_Result_5e924abe { v: Arc::new(__nm_Tstrata_types_Result_5e924abe::C1(t_20)) };
}
r_22 = r_21;
}
r_23 = r_22;
}
r_24 = r_23;
}
r_25 = r_24;
}
r_111 = r_25;
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_28: Tstd_Map_3e2222ea;
let mut t_29: Big;
let mut t_30: Big;
let mut t_31: u8;
let mut r_110: Tstrata_types_Result_5e924abe;
v_28 = __f0.clone();
t_29 = k_std_map_size_a9803e75(v_28.clone());
t_30 = Big::S(1i64);
t_31 = __nm_beq(t_29, t_30);
if (t_31) != 0 {
let mut t_32: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_33: Big;
let mut t_34: Big;
let mut t_35: Tstd_Tuple2_10f8778a;
let mut t_36: Arc<String>;
let mut t_37: u8;
let mut r_109: Tstrata_types_Result_5e924abe;
t_32 = k_std_map_entries_cdcfb600(v_28);
t_33 = Big::S(0i64);
t_34 = __nm_bofu((((t_32.len() as u64)) as u128));
if (((__nm_blt(t_33.clone(), Big::S(0i64))) | (__nm_ble(t_34, t_33.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.Action", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_35 = {t_32}[__nm_ix(((__nm_btos(t_33)) as u64))].clone();
t_36 = k_strata_kernel_json_de_types_Action_64bc68af_kc7f90df3();
t_37 = __nm_seq(&*{t_35.f_0.clone()}, &*{t_36});
if (t_37) != 0 {
let mut r_48: Tstrata_types_Result_5e924abe;
{ let __nm_s = t_35.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_48 = k_strata_kernel_json_de_types_Action_64bc68af_kc42327da();
}
_ => {
let mut t_39: Arc<String>;
t_39 = k_strata_kernel_json_de_types_Action_64bc68af_k4beaa4c7();
r_48 = k_strata_kernel_json_de_invalid_52d07b2b_u(t_35.f_1, t_39);
}
}
}
r_109 = r_48;
} else {
let mut t_49: Arc<String>;
let mut t_50: u8;
let mut r_108: Tstrata_types_Result_5e924abe;
t_49 = k_strata_kernel_json_de_types_Action_64bc68af_ka4c5286e();
t_50 = __nm_seq(&*{t_35.f_0.clone()}, &*{t_49});
if (t_50) != 0 {
let mut r_61: Tstrata_types_Result_5e924abe;
{ let __nm_s = t_35.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_61 = k_strata_kernel_json_de_types_Action_64bc68af_k4f26d23e();
}
_ => {
let mut t_52: Arc<String>;
t_52 = k_strata_kernel_json_de_types_Action_64bc68af_k4beaa4c7();
r_61 = k_strata_kernel_json_de_invalid_52d07b2b_u(t_35.f_1, t_52);
}
}
}
r_108 = r_61;
} else {
let mut t_62: Arc<String>;
let mut t_63: u8;
let mut r_107: Tstrata_types_Result_5e924abe;
t_62 = k_strata_kernel_json_de_types_Action_64bc68af_k71ddbc92();
t_63 = __nm_seq(&*{t_35.f_0.clone()}, &*{t_62});
if (t_63) != 0 {
let mut r_74: Tstrata_types_Result_5e924abe;
{ let __nm_s = t_35.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_74 = k_strata_kernel_json_de_types_Action_64bc68af_kaacd4579();
}
_ => {
let mut t_65: Arc<String>;
t_65 = k_strata_kernel_json_de_types_Action_64bc68af_k4beaa4c7();
r_74 = k_strata_kernel_json_de_invalid_52d07b2b_u(t_35.f_1, t_65);
}
}
}
r_107 = r_74;
} else {
let mut t_75: Arc<String>;
let mut t_76: u8;
let mut r_106: Tstrata_types_Result_5e924abe;
t_75 = k_strata_kernel_json_de_types_Action_64bc68af_k41f91430();
t_76 = __nm_seq(&*{t_35.f_0.clone()}, &*{t_75});
if (t_76) != 0 {
let mut r_87: Tstrata_types_Result_5e924abe;
{ let __nm_s = t_35.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_87 = k_strata_kernel_json_de_types_Action_64bc68af_k49882dd5();
}
_ => {
let mut t_78: Arc<String>;
t_78 = k_strata_kernel_json_de_types_Action_64bc68af_k4beaa4c7();
r_87 = k_strata_kernel_json_de_invalid_52d07b2b_u(t_35.f_1, t_78);
}
}
}
r_106 = r_87;
} else {
let mut t_88: Arc<String>;
let mut t_89: u8;
let mut r_105: Tstrata_types_Result_5e924abe;
t_88 = k_strata_kernel_json_de_types_Action_64bc68af_k887aa5b0();
t_89 = __nm_seq(&*{t_35.f_0.clone()}, &*{t_88});
if (t_89) != 0 {
let mut r_100: Tstrata_types_Result_5e924abe;
{ let __nm_s = t_35.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_100 = k_strata_kernel_json_de_types_Action_64bc68af_kf11552a5();
}
_ => {
let mut t_91: Arc<String>;
t_91 = k_strata_kernel_json_de_types_Action_64bc68af_k4beaa4c7();
r_100 = k_strata_kernel_json_de_invalid_52d07b2b_u(t_35.f_1, t_91);
}
}
}
r_105 = r_100;
} else {
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: Arc<String>;
let mut t_104: Arc<String>;
t_101 = k_strata_kernel_json_de_types_Action_64bc68af_k66805bf4();
t_102 = __nm_cat(t_101, &*{t_35.f_0});
t_103 = k_strata_kernel_json_de_types_Action_64bc68af_k9e1380a0();
t_104 = __nm_cat(t_102, &*{t_103});
r_105 = Tstrata_types_Result_5e924abe { v: Arc::new(__nm_Tstrata_types_Result_5e924abe::C1(t_104)) };
}
r_106 = r_105;
}
r_107 = r_106;
}
r_108 = r_107;
}
r_109 = r_108;
}
r_110 = r_109;
} else {
r_110 = k_strata_kernel_json_de_types_Action_64bc68af_kc5c87dc4();
}
r_111 = r_110;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_Action_64bc68af_kfdad4a97();
r_111 = k_strata_kernel_json_de_invalid_52d07b2b_u(a0, t_0);
}
}
}
return r_111;
}

fn k_strata_kernel_json_de_types_Action_64bc68af_k41f91430__nm_init() -> Arc<String> {
return Arc::new(String::from("Delete"));
}

pub fn k_strata_kernel_json_de_types_Action_64bc68af_k41f91430() -> Arc<String> { __nm_konst(9793708980491530995u64, "k_strata_kernel_json_de_types_Action_64bc68af_k41f91430", k_strata_kernel_json_de_types_Action_64bc68af_k41f91430__nm_init) }

fn k_strata_kernel_json_de_types_Action_64bc68af_k49882dd5__nm_init() -> Tstrata_types_Result_5e924abe {
let mut t_0: Tstrata_types_Action;
t_0 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C3) };
return Tstrata_types_Result_5e924abe { v: Arc::new(__nm_Tstrata_types_Result_5e924abe::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_Action_64bc68af_k49882dd5() -> Tstrata_types_Result_5e924abe { __nm_konst(5162820381529483890u64, "k_strata_kernel_json_de_types_Action_64bc68af_k49882dd5", k_strata_kernel_json_de_types_Action_64bc68af_k49882dd5__nm_init) }

fn k_strata_kernel_json_de_types_Action_64bc68af_k4beaa4c7__nm_init() -> Arc<String> {
return Arc::new(String::from("unit"));
}

pub fn k_strata_kernel_json_de_types_Action_64bc68af_k4beaa4c7() -> Arc<String> { __nm_konst(5034478278730133785u64, "k_strata_kernel_json_de_types_Action_64bc68af_k4beaa4c7", k_strata_kernel_json_de_types_Action_64bc68af_k4beaa4c7__nm_init) }

fn k_strata_kernel_json_de_types_Action_64bc68af_k4f26d23e__nm_init() -> Tstrata_types_Result_5e924abe {
let mut t_0: Tstrata_types_Action;
t_0 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C1) };
return Tstrata_types_Result_5e924abe { v: Arc::new(__nm_Tstrata_types_Result_5e924abe::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_Action_64bc68af_k4f26d23e() -> Tstrata_types_Result_5e924abe { __nm_konst(6383009886725175107u64, "k_strata_kernel_json_de_types_Action_64bc68af_k4f26d23e", k_strata_kernel_json_de_types_Action_64bc68af_k4f26d23e__nm_init) }

fn k_strata_kernel_json_de_types_Action_64bc68af_k66805bf4__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown variant `"));
}

pub fn k_strata_kernel_json_de_types_Action_64bc68af_k66805bf4() -> Arc<String> { __nm_konst(1976231206962659749u64, "k_strata_kernel_json_de_types_Action_64bc68af_k66805bf4", k_strata_kernel_json_de_types_Action_64bc68af_k66805bf4__nm_init) }

fn k_strata_kernel_json_de_types_Action_64bc68af_k71ddbc92__nm_init() -> Arc<String> {
return Arc::new(String::from("Update"));
}

pub fn k_strata_kernel_json_de_types_Action_64bc68af_k71ddbc92() -> Arc<String> { __nm_konst(7926925703776630471u64, "k_strata_kernel_json_de_types_Action_64bc68af_k71ddbc92", k_strata_kernel_json_de_types_Action_64bc68af_k71ddbc92__nm_init) }

fn k_strata_kernel_json_de_types_Action_64bc68af_k887aa5b0__nm_init() -> Arc<String> {
return Arc::new(String::from("Manage"));
}

pub fn k_strata_kernel_json_de_types_Action_64bc68af_k887aa5b0() -> Arc<String> { __nm_konst(15134037783950655542u64, "k_strata_kernel_json_de_types_Action_64bc68af_k887aa5b0", k_strata_kernel_json_de_types_Action_64bc68af_k887aa5b0__nm_init) }

fn k_strata_kernel_json_de_types_Action_64bc68af_k9e1380a0__nm_init() -> Arc<String> {
return Arc::new(String::from("`, expected one of `Read`, `Create`, `Update`, `Delete`, `Manage`"));
}

pub fn k_strata_kernel_json_de_types_Action_64bc68af_k9e1380a0() -> Arc<String> { __nm_konst(15635729211555249370u64, "k_strata_kernel_json_de_types_Action_64bc68af_k9e1380a0", k_strata_kernel_json_de_types_Action_64bc68af_k9e1380a0__nm_init) }

fn k_strata_kernel_json_de_types_Action_64bc68af_ka4c5286e__nm_init() -> Arc<String> {
return Arc::new(String::from("Create"));
}

pub fn k_strata_kernel_json_de_types_Action_64bc68af_ka4c5286e() -> Arc<String> { __nm_konst(3085576771895378383u64, "k_strata_kernel_json_de_types_Action_64bc68af_ka4c5286e", k_strata_kernel_json_de_types_Action_64bc68af_ka4c5286e__nm_init) }

fn k_strata_kernel_json_de_types_Action_64bc68af_kaacd4579__nm_init() -> Tstrata_types_Result_5e924abe {
let mut t_0: Tstrata_types_Action;
t_0 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C2) };
return Tstrata_types_Result_5e924abe { v: Arc::new(__nm_Tstrata_types_Result_5e924abe::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_Action_64bc68af_kaacd4579() -> Tstrata_types_Result_5e924abe { __nm_konst(7161945326613011306u64, "k_strata_kernel_json_de_types_Action_64bc68af_kaacd4579", k_strata_kernel_json_de_types_Action_64bc68af_kaacd4579__nm_init) }

fn k_strata_kernel_json_de_types_Action_64bc68af_kc42327da__nm_init() -> Tstrata_types_Result_5e924abe {
let mut t_0: Tstrata_types_Action;
t_0 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
return Tstrata_types_Result_5e924abe { v: Arc::new(__nm_Tstrata_types_Result_5e924abe::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_Action_64bc68af_kc42327da() -> Tstrata_types_Result_5e924abe { __nm_konst(9917038092290892615u64, "k_strata_kernel_json_de_types_Action_64bc68af_kc42327da", k_strata_kernel_json_de_types_Action_64bc68af_kc42327da__nm_init) }

fn k_strata_kernel_json_de_types_Action_64bc68af_kc5c87dc4__nm_init() -> Tstrata_types_Result_5e924abe {
return Tstrata_types_Result_5e924abe { v: Arc::new(__nm_Tstrata_types_Result_5e924abe::C1(Arc::new(String::from("invalid value: map, expected map with a single key")))) };
}

pub fn k_strata_kernel_json_de_types_Action_64bc68af_kc5c87dc4() -> Tstrata_types_Result_5e924abe { __nm_konst(6609478837922109056u64, "k_strata_kernel_json_de_types_Action_64bc68af_kc5c87dc4", k_strata_kernel_json_de_types_Action_64bc68af_kc5c87dc4__nm_init) }

fn k_strata_kernel_json_de_types_Action_64bc68af_kc7f90df3__nm_init() -> Arc<String> {
return Arc::new(String::from("Read"));
}

pub fn k_strata_kernel_json_de_types_Action_64bc68af_kc7f90df3() -> Arc<String> { __nm_konst(12277837281884215639u64, "k_strata_kernel_json_de_types_Action_64bc68af_kc7f90df3", k_strata_kernel_json_de_types_Action_64bc68af_kc7f90df3__nm_init) }

fn k_strata_kernel_json_de_types_Action_64bc68af_kf11552a5__nm_init() -> Tstrata_types_Result_5e924abe {
let mut t_0: Tstrata_types_Action;
t_0 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C4) };
return Tstrata_types_Result_5e924abe { v: Arc::new(__nm_Tstrata_types_Result_5e924abe::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_Action_64bc68af_kf11552a5() -> Tstrata_types_Result_5e924abe { __nm_konst(8255568978878755881u64, "k_strata_kernel_json_de_types_Action_64bc68af_kf11552a5", k_strata_kernel_json_de_types_Action_64bc68af_kf11552a5__nm_init) }

fn k_strata_kernel_json_de_types_Action_64bc68af_kfdad4a97__nm_init() -> Arc<String> {
return Arc::new(String::from("string or map"));
}

pub fn k_strata_kernel_json_de_types_Action_64bc68af_kfdad4a97() -> Arc<String> { __nm_konst(13936393005855938764u64, "k_strata_kernel_json_de_types_Action_64bc68af_kfdad4a97", k_strata_kernel_json_de_types_Action_64bc68af_kfdad4a97__nm_init) }

pub fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_aa535bda {
let mut r_123: Tstrata_types_Result_aa535bda;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_123 = k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_48: Tstd_Map_3e2222ea;
v_48 = __f0.clone();
r_123 = k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_o1(v_48);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k00e1cb3b();
r_123 = k_strata_kernel_json_de_invalid_a494eb36_u(a0, t_0);
}
}
}
return r_123;
}

fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k00e1cb3b__nm_init() -> Arc<String> {
return Arc::new(String::from("struct ConstraintDef"));
}

pub fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k00e1cb3b() -> Arc<String> { __nm_konst(7557897350694685378u64, "k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k00e1cb3b", k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k00e1cb3b__nm_init) }

fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k2275b030__nm_init() -> Tstrata_types_Result_51e0da99 {
return Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(Arc::new(String::from("missing field `expr`")))) };
}

pub fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k2275b030() -> Tstrata_types_Result_51e0da99 { __nm_konst(2853506911792386867u64, "k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k2275b030", k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k2275b030__nm_init) }

fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k2d1c1889__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k2d1c1889() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(1242355969340447512u64, "k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k2d1c1889", k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k2d1c1889__nm_init) }

fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k4a8ae807__nm_init() -> Tstd_Option_3f3ebfd3 {
return Tstd_Option_3f3ebfd3 { v: Arc::new(__nm_Tstd_Option_3f3ebfd3::C0) };
}

pub fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k4a8ae807() -> Tstd_Option_3f3ebfd3 { __nm_konst(7221660390407533939u64, "k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k4a8ae807", k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k4a8ae807__nm_init) }

fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k5a2381b2__nm_init() -> Tstd_Option_f2e77094 {
return Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C0) };
}

pub fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k5a2381b2() -> Tstd_Option_f2e77094 { __nm_konst(8718603661802425205u64, "k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k5a2381b2", k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k5a2381b2__nm_init) }

fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k6dccbdb6__nm_init() -> Tstrata_types_Result_0b3adb3f {
return Tstrata_types_Result_0b3adb3f { v: Arc::new(__nm_Tstrata_types_Result_0b3adb3f::C1(Arc::new(String::from("invalid length 0, expected struct ConstraintDef with 3 elements")))) };
}

pub fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k6dccbdb6() -> Tstrata_types_Result_0b3adb3f { __nm_konst(15161402812237880027u64, "k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k6dccbdb6", k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k6dccbdb6__nm_init) }

fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k80eff0e1__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k80eff0e1() -> Tstd_Option_28373926 { __nm_konst(18265471086383316088u64, "k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k80eff0e1", k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k80eff0e1__nm_init) }

fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k91cc0b9f__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("invalid length 2, expected struct ConstraintDef with 3 elements")))) };
}

pub fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k91cc0b9f() -> Tstrata_types_Result_bf59562b { __nm_konst(6564704940237159079u64, "k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k91cc0b9f", k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k91cc0b9f__nm_init) }

fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_ka09b3982__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_ka09b3982() -> Arc<String> { __nm_konst(28179542388722182u64, "k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_ka09b3982", k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_ka09b3982__nm_init) }

fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_ka3763c3d__nm_init() -> Tstd_Option_972df788 {
return Tstd_Option_972df788 { v: Arc::new(__nm_Tstd_Option_972df788::C0) };
}

pub fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_ka3763c3d() -> Tstd_Option_972df788 { __nm_konst(7654302381428259067u64, "k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_ka3763c3d", k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_ka3763c3d__nm_init) }

fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_ka5424b7b__nm_init() -> Tstrata_types_Result_0b3adb3f {
return Tstrata_types_Result_0b3adb3f { v: Arc::new(__nm_Tstrata_types_Result_0b3adb3f::C1(Arc::new(String::from("missing field `id`")))) };
}

pub fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_ka5424b7b() -> Tstrata_types_Result_0b3adb3f { __nm_konst(17644648162046503220u64, "k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_ka5424b7b", k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_ka5424b7b__nm_init) }

fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kc23ca501__nm_init() -> Tstrata_types_Result_51e0da99 {
return Tstrata_types_Result_51e0da99 { v: Arc::new(__nm_Tstrata_types_Result_51e0da99::C1(Arc::new(String::from("invalid length 1, expected struct ConstraintDef with 3 elements")))) };
}

pub fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kc23ca501() -> Tstrata_types_Result_51e0da99 { __nm_konst(6193523856542139192u64, "k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kc23ca501", k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kc23ca501__nm_init) }

fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kc3abca8d__nm_init() -> Arc<String> {
return Arc::new(String::from("expr"));
}

pub fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kc3abca8d() -> Arc<String> { __nm_konst(14228004711919587213u64, "k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kc3abca8d", k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kc3abca8d__nm_init) }

fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kebfa947e__nm_init() -> Arc<String> {
return Arc::new(String::from("message"));
}

pub fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kebfa947e() -> Arc<String> { __nm_konst(16497045094211505120u64, "k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kebfa947e", k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kebfa947e__nm_init) }

fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kef59077f__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `message`")))) };
}

pub fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kef59077f() -> Tstrata_types_Result_bf59562b { __nm_konst(12779922924243153694u64, "k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kef59077f", k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kef59077f__nm_init) }

fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kf88cfd25__nm_init() -> Arc<String> {
return Arc::new(String::from("id"));
}

pub fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kf88cfd25() -> Arc<String> { __nm_konst(1827577203548431709u64, "k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kf88cfd25", k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kf88cfd25__nm_init) }

fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kf92fba75__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kf92fba75() -> Arc<String> { __nm_konst(4005507805702445726u64, "k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kf92fba75", k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kf92fba75__nm_init) }

pub fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_aa535bda {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_0b3adb3f;
let mut x_15: Tstrata_types_Result_0b3adb3f;
let mut r_47: Tstrata_types_Result_aa535bda;
let mut r_123: Tstrata_types_Result_aa535bda;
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
__nm_fail("strata.kernel.json.de.types.ConstraintDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_types_ConstraintId_3c4020f7(t_13);
} else {
r_14 = k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k6dccbdb6();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0b3adb3f::C0(__f0) => {
let mut v_16: Tstrata_types_ConstraintId;
let mut t_17: Big;
let mut t_18: u8;
let mut r_22: Tstrata_types_Result_51e0da99;
let mut x_23: Tstrata_types_Result_51e0da99;
let mut r_45: Tstrata_types_Result_aa535bda;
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
__nm_fail("strata.kernel.json.de.types.ConstraintDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_21 = v_7[__nm_ix(((__nm_btos(t_19)) as u64))].clone();
r_22 = k_strata_kernel_json_de_types_Expr_5fe5a722(t_21);
} else {
r_22 = k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kc23ca501();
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
let mut r_43: Tstrata_types_Result_aa535bda;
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
__nm_fail("strata.kernel.json.de.types.ConstraintDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_29 = {v_7}[__nm_ix(((__nm_btos(t_27)) as u64))].clone();
r_30 = k_strata_kernel_json_de_str_172dcb3a(t_29);
} else {
r_30 = k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k91cc0b9f();
}
x_31 = r_30;
{ let __nm_s = x_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_32: Arc<String>;
let mut t_33: Big;
let mut t_34: u8;
let mut r_41: Tstrata_types_Result_aa535bda;
v_32 = __f0;
t_33 = Big::S(3i64);
t_34 = __nm_blt(t_33, x_8.clone());
if (t_34) != 0 {
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
t_35 = k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_ka09b3982();
t_36 = __nm_bdec(x_8);
t_37 = __nm_cat(t_35, &*{t_36});
t_38 = k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kf92fba75();
t_39 = __nm_cat(t_37, &*{t_38});
r_41 = Tstrata_types_Result_aa535bda { v: Arc::new(__nm_Tstrata_types_Result_aa535bda::C1(t_39)) };
} else {
let mut t_40: Tstrata_types_ConstraintDef;
t_40 = Tstrata_types_ConstraintDef { f_0: v_16, f_1: v_24, f_2: v_32 };
r_41 = Tstrata_types_Result_aa535bda { v: Arc::new(__nm_Tstrata_types_Result_aa535bda::C0(t_40)) };
}
r_43 = r_41;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_42: Arc<String>;
v_42 = __f0;
r_43 = Tstrata_types_Result_aa535bda { v: Arc::new(__nm_Tstrata_types_Result_aa535bda::C1(v_42)) };
}
_ => {
__nm_trap();
}
}
}
r_45 = r_43;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_44: Arc<String>;
v_44 = __f0;
r_45 = Tstrata_types_Result_aa535bda { v: Arc::new(__nm_Tstrata_types_Result_aa535bda::C1(v_44)) };
}
_ => {
__nm_trap();
}
}
}
r_47 = r_45;
}
__nm_Tstrata_types_Result_0b3adb3f::C1(__f0) => {
let mut v_46: Arc<String>;
v_46 = __f0;
r_47 = Tstrata_types_Result_aa535bda { v: Arc::new(__nm_Tstrata_types_Result_aa535bda::C1(v_46)) };
}
_ => {
__nm_trap();
}
}
}
r_123 = r_47;
return r_123;
}

pub fn k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_o1(mut v_48: Tstd_Map_3e2222ea) -> Tstrata_types_Result_aa535bda {
let mut t_49: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_50: Arc<String>;
let mut t_51: Tstd_Option_3ee93bd4;
let mut r_54: Tstd_Option_972df788;
let mut x_55: Tstd_Option_972df788;
let mut t_56: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_57: Arc<String>;
let mut t_58: Tstd_Option_3ee93bd4;
let mut r_61: Tstd_Option_3f3ebfd3;
let mut x_62: Tstd_Option_3f3ebfd3;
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
let mut r_122: Tstrata_types_Result_aa535bda;
let mut r_123: Tstrata_types_Result_aa535bda;
t_49 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_50 = k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kf88cfd25();
t_51 = k_std_map_get_a108ffd7_u(t_49, v_48.clone(), t_50);
{ let __nm_s = t_51;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_54 = k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_ka3763c3d();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_52: Tstrata_types_Json;
let mut t_53: Tstrata_types_Result_0b3adb3f;
v_52 = __f0;
t_53 = k_strata_kernel_json_de_types_ConstraintId_3c4020f7(v_52);
r_54 = Tstd_Option_972df788 { v: Arc::new(__nm_Tstd_Option_972df788::C1(t_53)) };
}
_ => {
__nm_trap();
}
}
}
x_55 = r_54;
t_56 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_57 = k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kc3abca8d();
t_58 = k_std_map_get_a108ffd7_u(t_56, v_48.clone(), t_57);
{ let __nm_s = t_58;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_61 = k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k4a8ae807();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_59: Tstrata_types_Json;
let mut t_60: Tstrata_types_Result_51e0da99;
v_59 = __f0;
t_60 = k_strata_kernel_json_de_types_Expr_5fe5a722(v_59);
r_61 = Tstd_Option_3f3ebfd3 { v: Arc::new(__nm_Tstd_Option_3f3ebfd3::C1(t_60)) };
}
_ => {
__nm_trap();
}
}
}
x_62 = r_61;
t_63 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_64 = k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kebfa947e();
t_65 = k_std_map_get_a108ffd7_u(t_63, v_48, t_64);
{ let __nm_s = t_65;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_68 = k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k5a2381b2();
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
x_70 = k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k2d1c1889();
{ let __nm_s = x_55.clone();
match &*__nm_s.v {
__nm_Tstd_Option_972df788::C0 => {
r_77 = x_70;
}
__nm_Tstd_Option_972df788::C1(__f0) => {
let mut v_71: Tstrata_types_Result_0b3adb3f;
let mut r_76: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_71 = __f0.clone();
{ let __nm_s = v_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0b3adb3f::C0(__f0) => {
r_76 = x_70;
}
__nm_Tstrata_types_Result_0b3adb3f::C1(__f0) => {
let mut v_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Tstd_Tuple2_c93ae201;
v_73 = __f0;
t_74 = k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kf88cfd25();
t_75 = Tstd_Tuple2_c93ae201 { f_0: t_74, f_1: v_73 };
r_76 = { let mut __t = x_70; let __v = t_75; __nm_push("strata.kernel.json.de.types.ConstraintDef", &mut __t, __v); __t };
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
__nm_Tstd_Option_3f3ebfd3::C0 => {
r_85 = x_78;
}
__nm_Tstd_Option_3f3ebfd3::C1(__f0) => {
let mut v_79: Tstrata_types_Result_51e0da99;
let mut r_84: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_79 = __f0.clone();
{ let __nm_s = v_79;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
r_84 = x_78;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Tstd_Tuple2_c93ae201;
v_81 = __f0;
t_82 = k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kc3abca8d();
t_83 = Tstd_Tuple2_c93ae201 { f_0: t_82, f_1: v_81 };
r_84 = { let mut __t = x_78; let __v = t_83; __nm_push("strata.kernel.json.de.types.ConstraintDef", &mut __t, __v); __t };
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
t_90 = k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kebfa947e();
t_91 = Tstd_Tuple2_c93ae201 { f_0: t_90, f_1: v_89 };
r_92 = { let mut __t = x_86; let __v = t_91; __nm_push("strata.kernel.json.de.types.ConstraintDef", &mut __t, __v); __t };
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
t_95 = k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k80eff0e1();
t_96 = t_95;
t_98 = 0u64;
t_99 = (x_94.len() as u64);
'l_L_100: loop {
__nm_tick("strata.kernel.json.de.types.ConstraintDef");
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
let mut r_106: Tstrata_types_Result_0b3adb3f;
let mut r_120: Tstrata_types_Result_aa535bda;
{ let __nm_s = x_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_972df788::C0 => {
r_106 = k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_ka5424b7b();
}
__nm_Tstd_Option_972df788::C1(__f0) => {
let mut v_105: Tstrata_types_Result_0b3adb3f;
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
__nm_Tstrata_types_Result_0b3adb3f::C0(__f0) => {
let mut v_107: Tstrata_types_ConstraintId;
let mut r_109: Tstrata_types_Result_51e0da99;
let mut r_118: Tstrata_types_Result_aa535bda;
v_107 = __f0;
{ let __nm_s = x_62;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3f3ebfd3::C0 => {
r_109 = k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_k2275b030();
}
__nm_Tstd_Option_3f3ebfd3::C1(__f0) => {
let mut v_108: Tstrata_types_Result_51e0da99;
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
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_110: Tstrata_types_Expr;
let mut r_112: Tstrata_types_Result_bf59562b;
let mut r_116: Tstrata_types_Result_aa535bda;
v_110 = __f0;
{ let __nm_s = x_69;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_112 = k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec_kef59077f();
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
let mut t_114: Tstrata_types_ConstraintDef;
v_113 = __f0;
t_114 = Tstrata_types_ConstraintDef { f_0: v_107, f_1: v_110, f_2: v_113 };
r_116 = Tstrata_types_Result_aa535bda { v: Arc::new(__nm_Tstrata_types_Result_aa535bda::C0(t_114)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_115: Arc<String>;
v_115 = __f0;
r_116 = Tstrata_types_Result_aa535bda { v: Arc::new(__nm_Tstrata_types_Result_aa535bda::C1(v_115)) };
}
_ => {
__nm_trap();
}
}
}
r_118 = r_116;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_117: Arc<String>;
v_117 = __f0;
r_118 = Tstrata_types_Result_aa535bda { v: Arc::new(__nm_Tstrata_types_Result_aa535bda::C1(v_117)) };
}
_ => {
__nm_trap();
}
}
}
r_120 = r_118;
}
__nm_Tstrata_types_Result_0b3adb3f::C1(__f0) => {
let mut v_119: Arc<String>;
v_119 = __f0;
r_120 = Tstrata_types_Result_aa535bda { v: Arc::new(__nm_Tstrata_types_Result_aa535bda::C1(v_119)) };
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
r_122 = Tstrata_types_Result_aa535bda { v: Arc::new(__nm_Tstrata_types_Result_aa535bda::C1(v_121.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_123 = r_122;
return r_123;
}

pub fn k_strata_kernel_json_de_types_ConstraintId_3c4020f7(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_0b3adb3f {
let mut t_0: Tstrata_types_Result_bf59562b;
let mut r_14: Tstrata_types_Result_0b3adb3f;
t_0 = k_strata_kernel_json_de_str_172dcb3a(a0);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_1: Arc<String>;
let mut t_2: Tstrata_types_Result_5163a08d;
let mut r_12: Tstrata_types_Result_0b3adb3f;
v_1 = __f0;
t_2 = k_strata_kernel_model_ConstraintId_new_f3b1e0fa(v_1);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5163a08d::C0(__f0) => {
let mut v_3: Tstrata_types_ConstraintId;
v_3 = __f0;
r_12 = Tstrata_types_Result_0b3adb3f { v: Arc::new(__nm_Tstrata_types_Result_0b3adb3f::C0(v_3)) };
}
__nm_Tstrata_types_Result_5163a08d::C1(__f0) => {
let mut v_4: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
v_4 = __f0;
t_5 = k_strata_kernel_json_de_types_ConstraintId_3c4020f7_k99067948();
t_6 = __nm_cat(t_5, &*{v_4.f_0});
t_7 = k_strata_kernel_json_de_types_ConstraintId_3c4020f7_ka1d6f9e1();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = __nm_cat(t_8, &*{v_4.f_1});
t_10 = k_strata_kernel_json_de_types_ConstraintId_3c4020f7_k1bb544aa();
t_11 = __nm_cat(t_9, &*{t_10});
r_12 = Tstrata_types_Result_0b3adb3f { v: Arc::new(__nm_Tstrata_types_Result_0b3adb3f::C1(t_11)) };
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
r_14 = Tstrata_types_Result_0b3adb3f { v: Arc::new(__nm_Tstrata_types_Result_0b3adb3f::C1(v_13)) };
}
_ => {
__nm_trap();
}
}
}
return r_14;
}

fn k_strata_kernel_json_de_types_ConstraintId_3c4020f7_k1bb544aa__nm_init() -> Arc<String> {
return Arc::new(String::from(" constraint"));
}

pub fn k_strata_kernel_json_de_types_ConstraintId_3c4020f7_k1bb544aa() -> Arc<String> { __nm_konst(4135093191333897300u64, "k_strata_kernel_json_de_types_ConstraintId_3c4020f7_k1bb544aa", k_strata_kernel_json_de_types_ConstraintId_3c4020f7_k1bb544aa__nm_init) }

fn k_strata_kernel_json_de_types_ConstraintId_3c4020f7_k99067948__nm_init() -> Arc<String> {
return Arc::new(String::from("a value of type "));
}

pub fn k_strata_kernel_json_de_types_ConstraintId_3c4020f7_k99067948() -> Arc<String> { __nm_konst(12846524542145177434u64, "k_strata_kernel_json_de_types_ConstraintId_3c4020f7_k99067948", k_strata_kernel_json_de_types_ConstraintId_3c4020f7_k99067948__nm_init) }

fn k_strata_kernel_json_de_types_ConstraintId_3c4020f7_ka1d6f9e1__nm_init() -> Arc<String> {
return Arc::new(String::from(" breaks its "));
}

pub fn k_strata_kernel_json_de_types_ConstraintId_3c4020f7_ka1d6f9e1() -> Arc<String> { __nm_konst(15731917522578640722u64, "k_strata_kernel_json_de_types_ConstraintId_3c4020f7_ka1d6f9e1", k_strata_kernel_json_de_types_ConstraintId_3c4020f7_ka1d6f9e1__nm_init) }

pub fn k_strata_kernel_json_de_types_DataSubject_cdd0d3c1(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_1a5dca73 {
let mut r_94: Tstrata_types_Result_1a5dca73;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_5: Arc<String>;
let mut x_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: u8;
let mut r_16: Tstrata_types_Result_1a5dca73;
v_5 = __f0.clone();
x_6 = v_5;
t_7 = k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k545ec328();
t_8 = __nm_seq(&*{x_6.clone()}, &*{t_7});
if (t_8) != 0 {
r_16 = k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k6f5ff759();
} else {
let mut t_9: Arc<String>;
let mut t_10: u8;
let mut r_15: Tstrata_types_Result_1a5dca73;
t_9 = k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k6c59c5d5();
t_10 = __nm_seq(&*{x_6.clone()}, &*{t_9});
if (t_10) != 0 {
r_15 = k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k53c6ba25();
} else {
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
t_11 = k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_kaa6e5f1d();
t_12 = __nm_cat(t_11, &*{x_6});
t_13 = k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k8ca37d93();
t_14 = __nm_cat(t_12, &*{t_13});
r_15 = Tstrata_types_Result_1a5dca73 { v: Arc::new(__nm_Tstrata_types_Result_1a5dca73::C1(t_14)) };
}
r_16 = r_15;
}
r_94 = r_16;
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_19: Tstd_Map_3e2222ea;
let mut t_20: Big;
let mut t_21: Big;
let mut t_22: u8;
let mut r_93: Tstrata_types_Result_1a5dca73;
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
let mut r_92: Tstrata_types_Result_1a5dca73;
t_23 = k_std_map_entries_cdcfb600(v_19);
t_24 = Big::S(0i64);
t_25 = __nm_bofu((((t_23.len() as u64)) as u128));
if (((__nm_blt(t_24.clone(), Big::S(0i64))) | (__nm_ble(t_25, t_24.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.DataSubject", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_26 = {t_23}[__nm_ix(((__nm_btos(t_24)) as u64))].clone();
t_27 = k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k545ec328();
t_28 = __nm_seq(&*{t_26.f_0.clone()}, &*{t_27});
if (t_28) != 0 {
let mut r_39: Tstrata_types_Result_1a5dca73;
{ let __nm_s = t_26.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_39 = k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k6f5ff759();
}
_ => {
let mut t_30: Arc<String>;
t_30 = k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k02fcf5b7();
r_39 = k_strata_kernel_json_de_invalid_f33ec1a8_u(t_26.f_1, t_30);
}
}
}
r_92 = r_39;
} else {
let mut t_40: Arc<String>;
let mut t_41: u8;
let mut r_91: Tstrata_types_Result_1a5dca73;
t_40 = k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k6c59c5d5();
t_41 = __nm_seq(&*{t_26.f_0.clone()}, &*{t_40});
if (t_41) != 0 {
let mut r_86: Tstrata_types_Result_1a5dca73;
{ let __nm_s = t_26.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_51: Tstd_Map_3e2222ea;
let mut t_52: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_53: Arc<String>;
let mut t_54: Tstd_Option_3ee93bd4;
let mut r_57: Tstd_Option_ea54bddb;
let mut x_58: Tstd_Option_ea54bddb;
let mut x_59: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_66: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_67: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_68: Tstd_Option_28373926;
let mut t_69: Tstd_Option_28373926;
let mut t_71: u64;
let mut t_72: u64;
let mut r_85: Tstrata_types_Result_1a5dca73;
v_51 = __f0.clone();
t_52 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_53 = k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_ke8433489();
t_54 = k_std_map_get_a108ffd7_u(t_52, v_51, t_53);
{ let __nm_s = t_54;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_57 = k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k4d9a214c();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_55: Tstrata_types_Json;
let mut t_56: Tstrata_types_Result_fda84735;
v_55 = __f0;
t_56 = k_strata_kernel_json_de_types_FieldId_b1ab4992(v_55);
r_57 = Tstd_Option_ea54bddb { v: Arc::new(__nm_Tstd_Option_ea54bddb::C1(t_56)) };
}
_ => {
__nm_trap();
}
}
}
x_58 = r_57;
x_59 = k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_kcf154977();
{ let __nm_s = x_58.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ea54bddb::C0 => {
r_66 = x_59;
}
__nm_Tstd_Option_ea54bddb::C1(__f0) => {
let mut v_60: Tstrata_types_Result_fda84735;
let mut r_65: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_60 = __f0.clone();
{ let __nm_s = v_60;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
r_65 = x_59;
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
let mut v_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Tstd_Tuple2_c93ae201;
v_62 = __f0;
t_63 = k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_ke8433489();
t_64 = Tstd_Tuple2_c93ae201 { f_0: t_63, f_1: v_62 };
r_65 = { let mut __t = x_59; let __v = t_64; __nm_push("strata.kernel.json.de.types.DataSubject", &mut __t, __v); __t };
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
t_68 = k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k96cb51cb();
t_69 = t_68;
t_71 = 0u64;
t_72 = (x_67.len() as u64);
'l_L_73: loop {
__nm_tick("strata.kernel.json.de.types.DataSubject");
let mut t_70: Tstd_Tuple2_c93ae201;
let mut r_77: Tstd_Option_28373926;
if ((((t_71) >= (t_72)) as u8)) != 0 {
break 'l_L_73;
} else {
}
t_70 = x_67[__nm_ix(t_71)].clone();
{ let __nm_s = t_69.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_77 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_70)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_74: Tstd_Tuple2_c93ae201;
let mut t_75: u8;
let mut r_76: Tstd_Option_28373926;
v_74 = __f0.clone();
t_75 = __nm_slt(&*{t_70.f_0.clone()}, &*{v_74.f_0});
if (t_75) != 0 {
r_76 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_70)) };
} else {
r_76 = t_69;
}
r_77 = r_76;
}
_ => {
__nm_trap();
}
}
}
t_69 = r_77;
t_71 = (t_71).wrapping_add(1u64);
}
{ let __nm_s = t_69;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_79: Tstrata_types_Result_fda84735;
let mut r_83: Tstrata_types_Result_1a5dca73;
{ let __nm_s = x_58;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ea54bddb::C0 => {
r_79 = k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k3c480960();
}
__nm_Tstd_Option_ea54bddb::C1(__f0) => {
let mut v_78: Tstrata_types_Result_fda84735;
v_78 = __f0;
r_79 = v_78;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_79;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
let mut v_80: Tstrata_types_FieldId;
let mut t_81: Tstrata_types_DataSubject;
v_80 = __f0;
t_81 = Tstrata_types_DataSubject { v: Arc::new(__nm_Tstrata_types_DataSubject::C1(v_80)) };
r_83 = Tstrata_types_Result_1a5dca73 { v: Arc::new(__nm_Tstrata_types_Result_1a5dca73::C0(t_81)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
let mut v_82: Arc<String>;
v_82 = __f0;
r_83 = Tstrata_types_Result_1a5dca73 { v: Arc::new(__nm_Tstrata_types_Result_1a5dca73::C1(v_82)) };
}
_ => {
__nm_trap();
}
}
}
r_85 = r_83;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_84: Tstd_Tuple2_c93ae201;
v_84 = __f0;
r_85 = Tstrata_types_Result_1a5dca73 { v: Arc::new(__nm_Tstrata_types_Result_1a5dca73::C1(v_84.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_86 = r_85;
}
_ => {
let mut t_42: Arc<String>;
t_42 = k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k6f905b54();
r_86 = k_strata_kernel_json_de_invalid_f33ec1a8_u(t_26.f_1, t_42);
}
}
}
r_91 = r_86;
} else {
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut t_90: Arc<String>;
t_87 = k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_kaa6e5f1d();
t_88 = __nm_cat(t_87, &*{t_26.f_0});
t_89 = k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k8ca37d93();
t_90 = __nm_cat(t_88, &*{t_89});
r_91 = Tstrata_types_Result_1a5dca73 { v: Arc::new(__nm_Tstrata_types_Result_1a5dca73::C1(t_90)) };
}
r_92 = r_91;
}
r_93 = r_92;
} else {
r_93 = k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_kf78b7f7f();
}
r_94 = r_93;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_kf059ac5a();
r_94 = k_strata_kernel_json_de_invalid_f33ec1a8_u(a0, t_0);
}
}
}
return r_94;
}

fn k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k02fcf5b7__nm_init() -> Arc<String> {
return Arc::new(String::from("unit"));
}

pub fn k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k02fcf5b7() -> Arc<String> { __nm_konst(5020009690197700640u64, "k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k02fcf5b7", k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k02fcf5b7__nm_init) }

fn k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k3c480960__nm_init() -> Tstrata_types_Result_fda84735 {
return Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(Arc::new(String::from("missing field `field`")))) };
}

pub fn k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k3c480960() -> Tstrata_types_Result_fda84735 { __nm_konst(5465371512891780638u64, "k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k3c480960", k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k3c480960__nm_init) }

fn k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k4d9a214c__nm_init() -> Tstd_Option_ea54bddb {
return Tstd_Option_ea54bddb { v: Arc::new(__nm_Tstd_Option_ea54bddb::C0) };
}

pub fn k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k4d9a214c() -> Tstd_Option_ea54bddb { __nm_konst(339094898922545671u64, "k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k4d9a214c", k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k4d9a214c__nm_init) }

fn k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k53c6ba25__nm_init() -> Tstrata_types_Result_1a5dca73 {
return Tstrata_types_Result_1a5dca73 { v: Arc::new(__nm_Tstrata_types_Result_1a5dca73::C1(Arc::new(String::from("invalid type: unit variant, expected struct variant")))) };
}

pub fn k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k53c6ba25() -> Tstrata_types_Result_1a5dca73 { __nm_konst(15472005463652779473u64, "k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k53c6ba25", k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k53c6ba25__nm_init) }

fn k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k545ec328__nm_init() -> Arc<String> {
return Arc::new(String::from("Creator"));
}

pub fn k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k545ec328() -> Arc<String> { __nm_konst(4756590275303396944u64, "k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k545ec328", k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k545ec328__nm_init) }

fn k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k6c59c5d5__nm_init() -> Arc<String> {
return Arc::new(String::from("Field"));
}

pub fn k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k6c59c5d5() -> Arc<String> { __nm_konst(16971247105281031202u64, "k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k6c59c5d5", k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k6c59c5d5__nm_init) }

fn k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k6f5ff759__nm_init() -> Tstrata_types_Result_1a5dca73 {
let mut t_0: Tstrata_types_DataSubject;
t_0 = Tstrata_types_DataSubject { v: Arc::new(__nm_Tstrata_types_DataSubject::C0) };
return Tstrata_types_Result_1a5dca73 { v: Arc::new(__nm_Tstrata_types_Result_1a5dca73::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k6f5ff759() -> Tstrata_types_Result_1a5dca73 { __nm_konst(11901263629577299132u64, "k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k6f5ff759", k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k6f5ff759__nm_init) }

fn k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k6f905b54__nm_init() -> Arc<String> {
return Arc::new(String::from("struct variant"));
}

pub fn k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k6f905b54() -> Arc<String> { __nm_konst(13382567488982865079u64, "k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k6f905b54", k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k6f905b54__nm_init) }

fn k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k8ca37d93__nm_init() -> Arc<String> {
return Arc::new(String::from("`, expected `Creator` or `Field`"));
}

pub fn k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k8ca37d93() -> Arc<String> { __nm_konst(5068281975059204052u64, "k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k8ca37d93", k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k8ca37d93__nm_init) }

fn k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k96cb51cb__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k96cb51cb() -> Tstd_Option_28373926 { __nm_konst(7313153698239183363u64, "k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k96cb51cb", k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_k96cb51cb__nm_init) }

fn k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_kaa6e5f1d__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown variant `"));
}

pub fn k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_kaa6e5f1d() -> Arc<String> { __nm_konst(1093805462356578284u64, "k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_kaa6e5f1d", k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_kaa6e5f1d__nm_init) }

fn k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_kcf154977__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_kcf154977() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(15882193076725923999u64, "k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_kcf154977", k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_kcf154977__nm_init) }

fn k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_ke8433489__nm_init() -> Arc<String> {
return Arc::new(String::from("field"));
}

pub fn k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_ke8433489() -> Arc<String> { __nm_konst(1548796350328951886u64, "k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_ke8433489", k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_ke8433489__nm_init) }

fn k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_kf059ac5a__nm_init() -> Arc<String> {
return Arc::new(String::from("string or map"));
}

pub fn k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_kf059ac5a() -> Arc<String> { __nm_konst(8699319106082375570u64, "k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_kf059ac5a", k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_kf059ac5a__nm_init) }

fn k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_kf78b7f7f__nm_init() -> Tstrata_types_Result_1a5dca73 {
return Tstrata_types_Result_1a5dca73 { v: Arc::new(__nm_Tstrata_types_Result_1a5dca73::C1(Arc::new(String::from("invalid value: map, expected map with a single key")))) };
}

pub fn k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_kf78b7f7f() -> Tstrata_types_Result_1a5dca73 { __nm_konst(1769584187404902933u64, "k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_kf78b7f7f", k_strata_kernel_json_de_types_DataSubject_cdd0d3c1_kf78b7f7f__nm_init) }

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_b40d4cc9 {
let mut r_343: Tstrata_types_Result_b40d4cc9;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_343 = k_strata_kernel_json_de_types_FieldDef_b629df55_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_123: Tstd_Map_3e2222ea;
v_123 = __f0.clone();
r_343 = k_strata_kernel_json_de_types_FieldDef_b629df55_o5(v_123);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_FieldDef_b629df55_k958bd037();
r_343 = k_strata_kernel_json_de_invalid_7c37e24e_u(a0, t_0);
}
}
}
return r_343;
}

fn k_strata_kernel_json_de_types_FieldDef_b629df55_k015123db__nm_init() -> Tstrata_types_Result_9bdaa3c9 {
let mut t_0: Tstd_Option_256324a5;
t_0 = Tstd_Option_256324a5 { v: Arc::new(__nm_Tstd_Option_256324a5::C0) };
return Tstrata_types_Result_9bdaa3c9 { v: Arc::new(__nm_Tstrata_types_Result_9bdaa3c9::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_k015123db() -> Tstrata_types_Result_9bdaa3c9 { __nm_konst(2317048515280083227u64, "k_strata_kernel_json_de_types_FieldDef_b629df55_k015123db", k_strata_kernel_json_de_types_FieldDef_b629df55_k015123db__nm_init) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_k022ad80c__nm_init() -> Tstrata_types_Result_f41683d1 {
return Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C1(Arc::new(String::from("missing field `required`")))) };
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_k022ad80c() -> Tstrata_types_Result_f41683d1 { __nm_konst(13736610403003290229u64, "k_strata_kernel_json_de_types_FieldDef_b629df55_k022ad80c", k_strata_kernel_json_de_types_FieldDef_b629df55_k022ad80c__nm_init) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_k02456190__nm_init() -> Arc<String> {
return Arc::new(String::from("ty"));
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_k02456190() -> Arc<String> { __nm_konst(16063965624769883772u64, "k_strata_kernel_json_de_types_FieldDef_b629df55_k02456190", k_strata_kernel_json_de_types_FieldDef_b629df55_k02456190__nm_init) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_k0b15f787__nm_init() -> Tstrata_types_Result_9f986ba3 {
return Tstrata_types_Result_9f986ba3 { v: Arc::new(__nm_Tstrata_types_Result_9f986ba3::C1(Arc::new(String::from("invalid length 5, expected struct FieldDef with 10 elements")))) };
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_k0b15f787() -> Tstrata_types_Result_9f986ba3 { __nm_konst(4354470107875889180u64, "k_strata_kernel_json_de_types_FieldDef_b629df55_k0b15f787", k_strata_kernel_json_de_types_FieldDef_b629df55_k0b15f787__nm_init) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_k0bbc7aed__nm_init() -> Tstd_Option_ac79e080 {
return Tstd_Option_ac79e080 { v: Arc::new(__nm_Tstd_Option_ac79e080::C0) };
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_k0bbc7aed() -> Tstd_Option_ac79e080 { __nm_konst(1956400154210572970u64, "k_strata_kernel_json_de_types_FieldDef_b629df55_k0bbc7aed", k_strata_kernel_json_de_types_FieldDef_b629df55_k0bbc7aed__nm_init) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_k0f9d6ac9__nm_init() -> Tstd_Option_32fdea85 {
return Tstd_Option_32fdea85 { v: Arc::new(__nm_Tstd_Option_32fdea85::C0) };
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_k0f9d6ac9() -> Tstd_Option_32fdea85 { __nm_konst(18184539635368658719u64, "k_strata_kernel_json_de_types_FieldDef_b629df55_k0f9d6ac9", k_strata_kernel_json_de_types_FieldDef_b629df55_k0f9d6ac9__nm_init) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_k1fc14269__nm_init() -> Tstd_Option_f2e77094 {
return Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C0) };
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_k1fc14269() -> Tstd_Option_f2e77094 { __nm_konst(6933282716139721003u64, "k_strata_kernel_json_de_types_FieldDef_b629df55_k1fc14269", k_strata_kernel_json_de_types_FieldDef_b629df55_k1fc14269__nm_init) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_k2472151c__nm_init() -> Arc<String> {
return Arc::new(String::from("unique"));
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_k2472151c() -> Arc<String> { __nm_konst(17006970634884554453u64, "k_strata_kernel_json_de_types_FieldDef_b629df55_k2472151c", k_strata_kernel_json_de_types_FieldDef_b629df55_k2472151c__nm_init) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_k26b28352__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_k26b28352() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(7411096353781047356u64, "k_strata_kernel_json_de_types_FieldDef_b629df55_k26b28352", k_strata_kernel_json_de_types_FieldDef_b629df55_k26b28352__nm_init) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_k32b2102f__nm_init() -> Tstrata_types_Result_1042a4df {
return Tstrata_types_Result_1042a4df { v: Arc::new(__nm_Tstrata_types_Result_1042a4df::C1(Arc::new(String::from("missing field `ty`")))) };
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_k32b2102f() -> Tstrata_types_Result_1042a4df { __nm_konst(16935009300927839073u64, "k_strata_kernel_json_de_types_FieldDef_b629df55_k32b2102f", k_strata_kernel_json_de_types_FieldDef_b629df55_k32b2102f__nm_init) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_k336a6626__nm_init() -> Arc<String> {
return Arc::new(String::from("personal"));
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_k336a6626() -> Arc<String> { __nm_konst(11027401555432881347u64, "k_strata_kernel_json_de_types_FieldDef_b629df55_k336a6626", k_strata_kernel_json_de_types_FieldDef_b629df55_k336a6626__nm_init) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_k3826a223__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `label`")))) };
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_k3826a223() -> Tstrata_types_Result_bf59562b { __nm_konst(9070847582421424680u64, "k_strata_kernel_json_de_types_FieldDef_b629df55_k3826a223", k_strata_kernel_json_de_types_FieldDef_b629df55_k3826a223__nm_init) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_k5417c6d7__nm_init() -> Tstd_Option_bee9d41f {
return Tstd_Option_bee9d41f { v: Arc::new(__nm_Tstd_Option_bee9d41f::C0) };
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_k5417c6d7() -> Tstd_Option_bee9d41f { __nm_konst(18162108800840298133u64, "k_strata_kernel_json_de_types_FieldDef_b629df55_k5417c6d7", k_strata_kernel_json_de_types_FieldDef_b629df55_k5417c6d7__nm_init) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_k547c9138__nm_init() -> Arc<String> {
return Arc::new(String::from("id"));
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_k547c9138() -> Arc<String> { __nm_konst(9207802380779698867u64, "k_strata_kernel_json_de_types_FieldDef_b629df55_k547c9138", k_strata_kernel_json_de_types_FieldDef_b629df55_k547c9138__nm_init) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_k57898dbc__nm_init() -> Arc<String> {
return Arc::new(String::from("computed"));
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_k57898dbc() -> Arc<String> { __nm_konst(5879583318704540802u64, "k_strata_kernel_json_de_types_FieldDef_b629df55_k57898dbc", k_strata_kernel_json_de_types_FieldDef_b629df55_k57898dbc__nm_init) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_k5d50384f__nm_init() -> Tstrata_types_Result_f41683d1 {
return Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C1(Arc::new(String::from("invalid length 4, expected struct FieldDef with 10 elements")))) };
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_k5d50384f() -> Tstrata_types_Result_f41683d1 { __nm_konst(11798458372085240453u64, "k_strata_kernel_json_de_types_FieldDef_b629df55_k5d50384f", k_strata_kernel_json_de_types_FieldDef_b629df55_k5d50384f__nm_init) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_k6bf04e1f__nm_init() -> Tstrata_types_Result_1042a4df {
return Tstrata_types_Result_1042a4df { v: Arc::new(__nm_Tstrata_types_Result_1042a4df::C1(Arc::new(String::from("invalid length 2, expected struct FieldDef with 10 elements")))) };
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_k6bf04e1f() -> Tstrata_types_Result_1042a4df { __nm_konst(8680513872250251001u64, "k_strata_kernel_json_de_types_FieldDef_b629df55_k6bf04e1f", k_strata_kernel_json_de_types_FieldDef_b629df55_k6bf04e1f__nm_init) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_k6c149673__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_k6c149673() -> Arc<String> { __nm_konst(14110874535617971873u64, "k_strata_kernel_json_de_types_FieldDef_b629df55_k6c149673", k_strata_kernel_json_de_types_FieldDef_b629df55_k6c149673__nm_init) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_k6f25423b__nm_init() -> Tstrata_types_Result_fda84735 {
return Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(Arc::new(String::from("missing field `id`")))) };
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_k6f25423b() -> Tstrata_types_Result_fda84735 { __nm_konst(11135323447969323358u64, "k_strata_kernel_json_de_types_FieldDef_b629df55_k6f25423b", k_strata_kernel_json_de_types_FieldDef_b629df55_k6f25423b__nm_init) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_k742e329d__nm_init() -> Tstrata_types_Result_9f986ba3 {
let mut t_0: Tstd_Option_28e54c83;
t_0 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
return Tstrata_types_Result_9f986ba3 { v: Arc::new(__nm_Tstrata_types_Result_9f986ba3::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_k742e329d() -> Tstrata_types_Result_9f986ba3 { __nm_konst(3872230633506594927u64, "k_strata_kernel_json_de_types_FieldDef_b629df55_k742e329d", k_strata_kernel_json_de_types_FieldDef_b629df55_k742e329d__nm_init) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_k76de2a7e__nm_init() -> Arc<String> {
return Arc::new(String::from("read"));
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_k76de2a7e() -> Arc<String> { __nm_konst(14834078323946105882u64, "k_strata_kernel_json_de_types_FieldDef_b629df55_k76de2a7e", k_strata_kernel_json_de_types_FieldDef_b629df55_k76de2a7e__nm_init) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_k7ac20096__nm_init() -> Arc<String> {
return Arc::new(String::from("label"));
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_k7ac20096() -> Arc<String> { __nm_konst(294498235359018487u64, "k_strata_kernel_json_de_types_FieldDef_b629df55_k7ac20096", k_strata_kernel_json_de_types_FieldDef_b629df55_k7ac20096__nm_init) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_k84a8c168__nm_init() -> Tstrata_types_Result_fda84735 {
return Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(Arc::new(String::from("invalid length 0, expected struct FieldDef with 10 elements")))) };
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_k84a8c168() -> Tstrata_types_Result_fda84735 { __nm_konst(2475148527617942630u64, "k_strata_kernel_json_de_types_FieldDef_b629df55_k84a8c168", k_strata_kernel_json_de_types_FieldDef_b629df55_k84a8c168__nm_init) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_k93b497bf__nm_init() -> Arc<String> {
return Arc::new(String::from("required"));
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_k93b497bf() -> Arc<String> { __nm_konst(12153779575418141616u64, "k_strata_kernel_json_de_types_FieldDef_b629df55_k93b497bf", k_strata_kernel_json_de_types_FieldDef_b629df55_k93b497bf__nm_init) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_k958bd037__nm_init() -> Arc<String> {
return Arc::new(String::from("struct FieldDef"));
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_k958bd037() -> Arc<String> { __nm_konst(17388880793604448621u64, "k_strata_kernel_json_de_types_FieldDef_b629df55_k958bd037", k_strata_kernel_json_de_types_FieldDef_b629df55_k958bd037__nm_init) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_k95cda044__nm_init() -> Tstrata_types_Result_f41683d1 {
return Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C1(Arc::new(String::from("missing field `unique`")))) };
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_k95cda044() -> Tstrata_types_Result_f41683d1 { __nm_konst(4590797585321337980u64, "k_strata_kernel_json_de_types_FieldDef_b629df55_k95cda044", k_strata_kernel_json_de_types_FieldDef_b629df55_k95cda044__nm_init) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_k9a7a6ca1__nm_init() -> Tstd_Option_0b398a7f {
return Tstd_Option_0b398a7f { v: Arc::new(__nm_Tstd_Option_0b398a7f::C0) };
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_k9a7a6ca1() -> Tstd_Option_0b398a7f { __nm_konst(12696555668515571334u64, "k_strata_kernel_json_de_types_FieldDef_b629df55_k9a7a6ca1", k_strata_kernel_json_de_types_FieldDef_b629df55_k9a7a6ca1__nm_init) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_ka014034a__nm_init() -> Tstrata_types_Result_40bdbe92 {
let mut t_0: Tstd_Option_d492c3dc;
t_0 = Tstd_Option_d492c3dc { v: Arc::new(__nm_Tstd_Option_d492c3dc::C0) };
return Tstrata_types_Result_40bdbe92 { v: Arc::new(__nm_Tstrata_types_Result_40bdbe92::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_ka014034a() -> Tstrata_types_Result_40bdbe92 { __nm_konst(12927576696668071939u64, "k_strata_kernel_json_de_types_FieldDef_b629df55_ka014034a", k_strata_kernel_json_de_types_FieldDef_b629df55_ka014034a__nm_init) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_ka2926b02__nm_init() -> Tstd_Option_d5eaeb63 {
return Tstd_Option_d5eaeb63 { v: Arc::new(__nm_Tstd_Option_d5eaeb63::C0) };
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_ka2926b02() -> Tstd_Option_d5eaeb63 { __nm_konst(1832577278608027476u64, "k_strata_kernel_json_de_types_FieldDef_b629df55_ka2926b02", k_strata_kernel_json_de_types_FieldDef_b629df55_ka2926b02__nm_init) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_kad817ef8__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_kad817ef8() -> Tstd_Option_28373926 { __nm_konst(12017073152350315559u64, "k_strata_kernel_json_de_types_FieldDef_b629df55_kad817ef8", k_strata_kernel_json_de_types_FieldDef_b629df55_kad817ef8__nm_init) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_kb5f24232__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_kb5f24232() -> Arc<String> { __nm_konst(1313783135172840740u64, "k_strata_kernel_json_de_types_FieldDef_b629df55_kb5f24232", k_strata_kernel_json_de_types_FieldDef_b629df55_kb5f24232__nm_init) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_kbe996fdd__nm_init() -> Arc<String> {
return Arc::new(String::from("normalise"));
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_kbe996fdd() -> Arc<String> { __nm_konst(17884811867206561526u64, "k_strata_kernel_json_de_types_FieldDef_b629df55_kbe996fdd", k_strata_kernel_json_de_types_FieldDef_b629df55_kbe996fdd__nm_init) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_kc7c8895c__nm_init() -> Tstd_Option_ea54bddb {
return Tstd_Option_ea54bddb { v: Arc::new(__nm_Tstd_Option_ea54bddb::C0) };
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_kc7c8895c() -> Tstd_Option_ea54bddb { __nm_konst(5563249469596045432u64, "k_strata_kernel_json_de_types_FieldDef_b629df55_kc7c8895c", k_strata_kernel_json_de_types_FieldDef_b629df55_kc7c8895c__nm_init) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_ke1ef5f1e__nm_init() -> Tstrata_types_Result_f41683d1 {
return Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C1(Arc::new(String::from("invalid length 3, expected struct FieldDef with 10 elements")))) };
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_ke1ef5f1e() -> Tstrata_types_Result_f41683d1 { __nm_konst(10009690803910676819u64, "k_strata_kernel_json_de_types_FieldDef_b629df55_ke1ef5f1e", k_strata_kernel_json_de_types_FieldDef_b629df55_ke1ef5f1e__nm_init) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_ke3827b18__nm_init() -> Arc<String> {
return Arc::new(String::from("default"));
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_ke3827b18() -> Arc<String> { __nm_konst(7795566812331247723u64, "k_strata_kernel_json_de_types_FieldDef_b629df55_ke3827b18", k_strata_kernel_json_de_types_FieldDef_b629df55_ke3827b18__nm_init) }

fn k_strata_kernel_json_de_types_FieldDef_b629df55_kecc4f566__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("invalid length 1, expected struct FieldDef with 10 elements")))) };
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_kecc4f566() -> Tstrata_types_Result_bf59562b { __nm_konst(1966606070566815859u64, "k_strata_kernel_json_de_types_FieldDef_b629df55_kecc4f566", k_strata_kernel_json_de_types_FieldDef_b629df55_kecc4f566__nm_init) }

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_b40d4cc9 {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_fda84735;
let mut x_15: Tstrata_types_Result_fda84735;
let mut r_122: Tstrata_types_Result_b40d4cc9;
let mut r_343: Tstrata_types_Result_b40d4cc9;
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
__nm_fail("strata.kernel.json.de.types.FieldDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_types_FieldId_b1ab4992(t_13);
} else {
r_14 = k_strata_kernel_json_de_types_FieldDef_b629df55_k84a8c168();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
let mut v_16: Tstrata_types_FieldId;
v_16 = __f0;
r_122 = k_strata_kernel_json_de_types_FieldDef_b629df55_o1(x_8, v_7, v_16);
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
let mut v_121: Arc<String>;
v_121 = __f0;
r_122 = Tstrata_types_Result_b40d4cc9 { v: Arc::new(__nm_Tstrata_types_Result_b40d4cc9::C1(v_121)) };
}
_ => {
__nm_trap();
}
}
}
r_343 = r_122;
return r_343;
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_o1(mut x_8: Big, mut v_7: Arc<Vec<Tstrata_types_Json>>, mut v_16: Tstrata_types_FieldId) -> Tstrata_types_Result_b40d4cc9 {
let mut t_17: Big;
let mut t_18: u8;
let mut r_22: Tstrata_types_Result_bf59562b;
let mut x_23: Tstrata_types_Result_bf59562b;
let mut r_120: Tstrata_types_Result_b40d4cc9;
let mut r_122: Tstrata_types_Result_b40d4cc9;
t_17 = Big::S(1i64);
t_18 = __nm_blt(t_17, x_8.clone());
if (t_18) != 0 {
let mut t_19: Big;
let mut t_20: Big;
let mut t_21: Tstrata_types_Json;
t_19 = Big::S(1i64);
t_20 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_19.clone(), Big::S(0i64))) | (__nm_ble(t_20, t_19.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.FieldDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_21 = v_7[__nm_ix(((__nm_btos(t_19)) as u64))].clone();
r_22 = k_strata_kernel_json_de_str_172dcb3a(t_21);
} else {
r_22 = k_strata_kernel_json_de_types_FieldDef_b629df55_kecc4f566();
}
x_23 = r_22;
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_24: Arc<String>;
v_24 = __f0;
r_120 = k_strata_kernel_json_de_types_FieldDef_b629df55_o2(x_8, v_7, v_16, v_24);
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_119: Arc<String>;
v_119 = __f0;
r_120 = Tstrata_types_Result_b40d4cc9 { v: Arc::new(__nm_Tstrata_types_Result_b40d4cc9::C1(v_119)) };
}
_ => {
__nm_trap();
}
}
}
r_122 = r_120;
return r_122;
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_o10(mut v_186: Tstrata_types_Json) -> Tstd_Option_d5eaeb63 {
let mut t_187: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6e967904>;
let mut t_188: Tstrata_types_Result_9bdaa3c9;
let mut r_189: Tstd_Option_d5eaeb63;
t_187 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_6e967904 { k_strata_kernel_json_de_types_Normalisatio_b07758c1(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6e967904>) };
t_188 = k_strata_kernel_json_de_option_ed26a6fa_u(t_187, v_186);
r_189 = Tstd_Option_d5eaeb63 { v: Arc::new(__nm_Tstd_Option_d5eaeb63::C1(t_188)) };
return r_189;
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_o11(mut v_194: Tstrata_types_Json) -> Tstd_Option_ac79e080 {
let mut t_195: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>;
let mut t_196: Tstrata_types_Result_9f986ba3;
let mut r_197: Tstd_Option_ac79e080;
t_195 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_51e0da99 { k_strata_kernel_json_de_types_Expr_5fe5a722(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>) };
t_196 = k_strata_kernel_json_de_option_2f131468_u(t_195, v_194);
r_197 = Tstd_Option_ac79e080 { v: Arc::new(__nm_Tstd_Option_ac79e080::C1(t_196)) };
return r_197;
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_o12(mut v_200: Tstrata_types_Result_fda84735, mut x_199: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_205: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_206: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_200;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
r_205 = x_199;
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
let mut v_202: Arc<String>;
let mut t_203: Arc<String>;
let mut t_204: Tstd_Tuple2_c93ae201;
v_202 = __f0;
t_203 = k_strata_kernel_json_de_types_FieldDef_b629df55_k547c9138();
t_204 = Tstd_Tuple2_c93ae201 { f_0: t_203, f_1: v_202 };
r_205 = { let mut __t = x_199; let __v = t_204; __nm_push("strata.kernel.json.de.types.FieldDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_206 = r_205;
return r_206;
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_o13(mut v_208: Tstrata_types_Result_bf59562b, mut x_207: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_213: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_214: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_208;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_213 = x_207;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_210: Arc<String>;
let mut t_211: Arc<String>;
let mut t_212: Tstd_Tuple2_c93ae201;
v_210 = __f0;
t_211 = k_strata_kernel_json_de_types_FieldDef_b629df55_k7ac20096();
t_212 = Tstd_Tuple2_c93ae201 { f_0: t_211, f_1: v_210 };
r_213 = { let mut __t = x_207; let __v = t_212; __nm_push("strata.kernel.json.de.types.FieldDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_214 = r_213;
return r_214;
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_o14(mut v_216: Tstrata_types_Result_1042a4df, mut x_215: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_221: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_222: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_216;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1042a4df::C0(__f0) => {
r_221 = x_215;
}
__nm_Tstrata_types_Result_1042a4df::C1(__f0) => {
let mut v_218: Arc<String>;
let mut t_219: Arc<String>;
let mut t_220: Tstd_Tuple2_c93ae201;
v_218 = __f0;
t_219 = k_strata_kernel_json_de_types_FieldDef_b629df55_k02456190();
t_220 = Tstd_Tuple2_c93ae201 { f_0: t_219, f_1: v_218 };
r_221 = { let mut __t = x_215; let __v = t_220; __nm_push("strata.kernel.json.de.types.FieldDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_222 = r_221;
return r_222;
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_o15(mut v_224: Tstrata_types_Result_f41683d1, mut x_223: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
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
t_227 = k_strata_kernel_json_de_types_FieldDef_b629df55_k93b497bf();
t_228 = Tstd_Tuple2_c93ae201 { f_0: t_227, f_1: v_226 };
r_229 = { let mut __t = x_223; let __v = t_228; __nm_push("strata.kernel.json.de.types.FieldDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_230 = r_229;
return r_230;
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_o16(mut v_232: Tstrata_types_Result_f41683d1, mut x_231: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_237: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_238: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_232;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
r_237 = x_231;
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
let mut v_234: Arc<String>;
let mut t_235: Arc<String>;
let mut t_236: Tstd_Tuple2_c93ae201;
v_234 = __f0;
t_235 = k_strata_kernel_json_de_types_FieldDef_b629df55_k2472151c();
t_236 = Tstd_Tuple2_c93ae201 { f_0: t_235, f_1: v_234 };
r_237 = { let mut __t = x_231; let __v = t_236; __nm_push("strata.kernel.json.de.types.FieldDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_238 = r_237;
return r_238;
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_o17(mut v_240: Tstrata_types_Result_9f986ba3, mut x_239: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_245: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_246: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_240;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
r_245 = x_239;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
let mut v_242: Arc<String>;
let mut t_243: Arc<String>;
let mut t_244: Tstd_Tuple2_c93ae201;
v_242 = __f0;
t_243 = k_strata_kernel_json_de_types_FieldDef_b629df55_ke3827b18();
t_244 = Tstd_Tuple2_c93ae201 { f_0: t_243, f_1: v_242 };
r_245 = { let mut __t = x_239; let __v = t_244; __nm_push("strata.kernel.json.de.types.FieldDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_246 = r_245;
return r_246;
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_o18(mut v_248: Tstrata_types_Result_9f986ba3, mut x_247: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_253: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_254: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_248;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
r_253 = x_247;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
let mut v_250: Arc<String>;
let mut t_251: Arc<String>;
let mut t_252: Tstd_Tuple2_c93ae201;
v_250 = __f0;
t_251 = k_strata_kernel_json_de_types_FieldDef_b629df55_k76de2a7e();
t_252 = Tstd_Tuple2_c93ae201 { f_0: t_251, f_1: v_250 };
r_253 = { let mut __t = x_247; let __v = t_252; __nm_push("strata.kernel.json.de.types.FieldDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_254 = r_253;
return r_254;
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_o19(mut v_256: Tstrata_types_Result_40bdbe92, mut x_255: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_261: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_262: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_256;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_40bdbe92::C0(__f0) => {
r_261 = x_255;
}
__nm_Tstrata_types_Result_40bdbe92::C1(__f0) => {
let mut v_258: Arc<String>;
let mut t_259: Arc<String>;
let mut t_260: Tstd_Tuple2_c93ae201;
v_258 = __f0;
t_259 = k_strata_kernel_json_de_types_FieldDef_b629df55_k336a6626();
t_260 = Tstd_Tuple2_c93ae201 { f_0: t_259, f_1: v_258 };
r_261 = { let mut __t = x_255; let __v = t_260; __nm_push("strata.kernel.json.de.types.FieldDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_262 = r_261;
return r_262;
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_o2(mut x_8: Big, mut v_7: Arc<Vec<Tstrata_types_Json>>, mut v_16: Tstrata_types_FieldId, mut v_24: Arc<String>) -> Tstrata_types_Result_b40d4cc9 {
let mut t_25: Big;
let mut t_26: u8;
let mut r_30: Tstrata_types_Result_1042a4df;
let mut x_31: Tstrata_types_Result_1042a4df;
let mut r_118: Tstrata_types_Result_b40d4cc9;
let mut r_120: Tstrata_types_Result_b40d4cc9;
t_25 = Big::S(2i64);
t_26 = __nm_blt(t_25, x_8.clone());
if (t_26) != 0 {
let mut t_27: Big;
let mut t_28: Big;
let mut t_29: Tstrata_types_Json;
t_27 = Big::S(2i64);
t_28 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_27.clone(), Big::S(0i64))) | (__nm_ble(t_28, t_27.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.FieldDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_29 = v_7[__nm_ix(((__nm_btos(t_27)) as u64))].clone();
r_30 = k_strata_kernel_json_de_types_FieldType_931525e5(t_29);
} else {
r_30 = k_strata_kernel_json_de_types_FieldDef_b629df55_k6bf04e1f();
}
x_31 = r_30;
{ let __nm_s = x_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1042a4df::C0(__f0) => {
let mut v_32: Tstrata_types_FieldType;
v_32 = __f0;
r_118 = k_strata_kernel_json_de_types_FieldDef_b629df55_o3(x_8, v_7, v_16, v_24, v_32);
}
__nm_Tstrata_types_Result_1042a4df::C1(__f0) => {
let mut v_117: Arc<String>;
v_117 = __f0;
r_118 = Tstrata_types_Result_b40d4cc9 { v: Arc::new(__nm_Tstrata_types_Result_b40d4cc9::C1(v_117)) };
}
_ => {
__nm_trap();
}
}
}
r_120 = r_118;
return r_120;
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_o20(mut v_264: Tstrata_types_Result_9bdaa3c9, mut x_263: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_269: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_270: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_264;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9bdaa3c9::C0(__f0) => {
r_269 = x_263;
}
__nm_Tstrata_types_Result_9bdaa3c9::C1(__f0) => {
let mut v_266: Arc<String>;
let mut t_267: Arc<String>;
let mut t_268: Tstd_Tuple2_c93ae201;
v_266 = __f0;
t_267 = k_strata_kernel_json_de_types_FieldDef_b629df55_kbe996fdd();
t_268 = Tstd_Tuple2_c93ae201 { f_0: t_267, f_1: v_266 };
r_269 = { let mut __t = x_263; let __v = t_268; __nm_push("strata.kernel.json.de.types.FieldDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_270 = r_269;
return r_270;
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_o21(mut v_272: Tstrata_types_Result_9f986ba3, mut x_271: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_277: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_278: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_272;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
r_277 = x_271;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
let mut v_274: Arc<String>;
let mut t_275: Arc<String>;
let mut t_276: Tstd_Tuple2_c93ae201;
v_274 = __f0;
t_275 = k_strata_kernel_json_de_types_FieldDef_b629df55_k57898dbc();
t_276 = Tstd_Tuple2_c93ae201 { f_0: t_275, f_1: v_274 };
r_277 = { let mut __t = x_271; let __v = t_276; __nm_push("strata.kernel.json.de.types.FieldDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_278 = r_277;
return r_278;
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_o22(mut t_282: Tstd_Tuple2_c93ae201, mut v_286: Tstd_Tuple2_c93ae201, mut t_281: Tstd_Option_28373926) -> Tstd_Option_28373926 {
let mut t_287: u8;
let mut r_288: Tstd_Option_28373926;
let mut r_289: Tstd_Option_28373926;
t_287 = __nm_slt(&*{t_282.f_0.clone()}, &*{v_286.f_0});
if (t_287) != 0 {
r_288 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_282)) };
} else {
r_288 = t_281;
}
r_289 = r_288;
return r_289;
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_o3(mut x_8: Big, mut v_7: Arc<Vec<Tstrata_types_Json>>, mut v_16: Tstrata_types_FieldId, mut v_24: Arc<String>, mut v_32: Tstrata_types_FieldType) -> Tstrata_types_Result_b40d4cc9 {
let mut t_33: Big;
let mut t_34: u8;
let mut r_38: Tstrata_types_Result_f41683d1;
let mut x_39: Tstrata_types_Result_f41683d1;
let mut r_116: Tstrata_types_Result_b40d4cc9;
let mut r_118: Tstrata_types_Result_b40d4cc9;
t_33 = Big::S(3i64);
t_34 = __nm_blt(t_33, x_8.clone());
if (t_34) != 0 {
let mut t_35: Big;
let mut t_36: Big;
let mut t_37: Tstrata_types_Json;
t_35 = Big::S(3i64);
t_36 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_35.clone(), Big::S(0i64))) | (__nm_ble(t_36, t_35.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.FieldDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_37 = v_7[__nm_ix(((__nm_btos(t_35)) as u64))].clone();
r_38 = k_strata_kernel_json_de_bool_96e37f39(t_37);
} else {
r_38 = k_strata_kernel_json_de_types_FieldDef_b629df55_ke1ef5f1e();
}
x_39 = r_38;
{ let __nm_s = x_39;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
let mut v_40: u8;
v_40 = __f0;
r_116 = k_strata_kernel_json_de_types_FieldDef_b629df55_o4(x_8, v_7, v_16, v_24, v_32, v_40);
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
let mut v_115: Arc<String>;
v_115 = __f0;
r_116 = Tstrata_types_Result_b40d4cc9 { v: Arc::new(__nm_Tstrata_types_Result_b40d4cc9::C1(v_115)) };
}
_ => {
__nm_trap();
}
}
}
r_118 = r_116;
return r_118;
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_o4(mut x_8: Big, mut v_7: Arc<Vec<Tstrata_types_Json>>, mut v_16: Tstrata_types_FieldId, mut v_24: Arc<String>, mut v_32: Tstrata_types_FieldType, mut v_40: u8) -> Tstrata_types_Result_b40d4cc9 {
let mut t_41: Big;
let mut t_42: u8;
let mut r_46: Tstrata_types_Result_f41683d1;
let mut x_47: Tstrata_types_Result_f41683d1;
let mut r_114: Tstrata_types_Result_b40d4cc9;
let mut r_116: Tstrata_types_Result_b40d4cc9;
t_41 = Big::S(4i64);
t_42 = __nm_blt(t_41, x_8.clone());
if (t_42) != 0 {
let mut t_43: Big;
let mut t_44: Big;
let mut t_45: Tstrata_types_Json;
t_43 = Big::S(4i64);
t_44 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_43.clone(), Big::S(0i64))) | (__nm_ble(t_44, t_43.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.FieldDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_45 = v_7[__nm_ix(((__nm_btos(t_43)) as u64))].clone();
r_46 = k_strata_kernel_json_de_bool_96e37f39(t_45);
} else {
r_46 = k_strata_kernel_json_de_types_FieldDef_b629df55_k5d50384f();
}
x_47 = r_46;
{ let __nm_s = x_47;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
let mut v_48: u8;
let mut t_49: Big;
let mut t_50: u8;
let mut r_55: Tstrata_types_Result_9f986ba3;
let mut x_56: Tstrata_types_Result_9f986ba3;
let mut r_112: Tstrata_types_Result_b40d4cc9;
v_48 = __f0;
t_49 = Big::S(5i64);
t_50 = __nm_blt(t_49, x_8.clone());
if (t_50) != 0 {
let mut t_51: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>;
let mut t_52: Big;
let mut t_53: Big;
let mut t_54: Tstrata_types_Json;
t_51 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_51e0da99 { k_strata_kernel_json_de_types_Expr_5fe5a722(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>) };
t_52 = Big::S(5i64);
t_53 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_52.clone(), Big::S(0i64))) | (__nm_ble(t_53, t_52.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.FieldDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_54 = v_7[__nm_ix(((__nm_btos(t_52)) as u64))].clone();
r_55 = k_strata_kernel_json_de_option_2f131468_u(t_51, t_54);
} else {
r_55 = k_strata_kernel_json_de_types_FieldDef_b629df55_k0b15f787();
}
x_56 = r_55;
{ let __nm_s = x_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
let mut v_57: Tstd_Option_28e54c83;
let mut t_58: Big;
let mut t_59: u8;
let mut r_64: Tstrata_types_Result_9f986ba3;
let mut x_65: Tstrata_types_Result_9f986ba3;
let mut r_110: Tstrata_types_Result_b40d4cc9;
v_57 = __f0;
t_58 = Big::S(6i64);
t_59 = __nm_blt(t_58, x_8.clone());
if (t_59) != 0 {
let mut t_60: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>;
let mut t_61: Big;
let mut t_62: Big;
let mut t_63: Tstrata_types_Json;
t_60 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_51e0da99 { k_strata_kernel_json_de_types_Expr_5fe5a722(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>) };
t_61 = Big::S(6i64);
t_62 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_61.clone(), Big::S(0i64))) | (__nm_ble(t_62, t_61.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.FieldDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_63 = v_7[__nm_ix(((__nm_btos(t_61)) as u64))].clone();
r_64 = k_strata_kernel_json_de_option_2f131468_u(t_60, t_63);
} else {
r_64 = k_strata_kernel_json_de_types_FieldDef_b629df55_k742e329d();
}
x_65 = r_64;
{ let __nm_s = x_65;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
let mut v_66: Tstd_Option_28e54c83;
let mut t_67: Big;
let mut t_68: u8;
let mut r_73: Tstrata_types_Result_40bdbe92;
let mut x_74: Tstrata_types_Result_40bdbe92;
let mut r_108: Tstrata_types_Result_b40d4cc9;
v_66 = __f0;
t_67 = Big::S(7i64);
t_68 = __nm_blt(t_67, x_8.clone());
if (t_68) != 0 {
let mut t_69: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_3dd5866d>;
let mut t_70: Big;
let mut t_71: Big;
let mut t_72: Tstrata_types_Json;
t_69 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_3dd5866d { k_strata_kernel_json_de_types_PersonalDecl_e0a78a41(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_3dd5866d>) };
t_70 = Big::S(7i64);
t_71 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_70.clone(), Big::S(0i64))) | (__nm_ble(t_71, t_70.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.FieldDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_72 = v_7[__nm_ix(((__nm_btos(t_70)) as u64))].clone();
r_73 = k_strata_kernel_json_de_option_47d4e2be_u(t_69, t_72);
} else {
r_73 = k_strata_kernel_json_de_types_FieldDef_b629df55_ka014034a();
}
x_74 = r_73;
{ let __nm_s = x_74;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_40bdbe92::C0(__f0) => {
let mut v_75: Tstd_Option_d492c3dc;
let mut t_76: Big;
let mut t_77: u8;
let mut r_82: Tstrata_types_Result_9bdaa3c9;
let mut x_83: Tstrata_types_Result_9bdaa3c9;
let mut r_106: Tstrata_types_Result_b40d4cc9;
v_75 = __f0;
t_76 = Big::S(8i64);
t_77 = __nm_blt(t_76, x_8.clone());
if (t_77) != 0 {
let mut t_78: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6e967904>;
let mut t_79: Big;
let mut t_80: Big;
let mut t_81: Tstrata_types_Json;
t_78 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_6e967904 { k_strata_kernel_json_de_types_Normalisatio_b07758c1(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6e967904>) };
t_79 = Big::S(8i64);
t_80 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_79.clone(), Big::S(0i64))) | (__nm_ble(t_80, t_79.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.FieldDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_81 = v_7[__nm_ix(((__nm_btos(t_79)) as u64))].clone();
r_82 = k_strata_kernel_json_de_option_ed26a6fa_u(t_78, t_81);
} else {
r_82 = k_strata_kernel_json_de_types_FieldDef_b629df55_k015123db();
}
x_83 = r_82;
{ let __nm_s = x_83;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9bdaa3c9::C0(__f0) => {
let mut v_84: Tstd_Option_256324a5;
let mut t_85: Big;
let mut t_86: u8;
let mut r_91: Tstrata_types_Result_9f986ba3;
let mut x_92: Tstrata_types_Result_9f986ba3;
let mut r_104: Tstrata_types_Result_b40d4cc9;
v_84 = __f0;
t_85 = Big::S(9i64);
t_86 = __nm_blt(t_85, x_8.clone());
if (t_86) != 0 {
let mut t_87: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>;
let mut t_88: Big;
let mut t_89: Big;
let mut t_90: Tstrata_types_Json;
t_87 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_51e0da99 { k_strata_kernel_json_de_types_Expr_5fe5a722(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>) };
t_88 = Big::S(9i64);
t_89 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_88.clone(), Big::S(0i64))) | (__nm_ble(t_89, t_88.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.FieldDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_90 = {v_7}[__nm_ix(((__nm_btos(t_88)) as u64))].clone();
r_91 = k_strata_kernel_json_de_option_2f131468_u(t_87, t_90);
} else {
r_91 = k_strata_kernel_json_de_types_FieldDef_b629df55_k742e329d();
}
x_92 = r_91;
{ let __nm_s = x_92;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
let mut v_93: Tstd_Option_28e54c83;
let mut t_94: Big;
let mut t_95: u8;
let mut r_102: Tstrata_types_Result_b40d4cc9;
v_93 = __f0;
t_94 = Big::S(10i64);
t_95 = __nm_blt(t_94, x_8.clone());
if (t_95) != 0 {
let mut t_96: Arc<String>;
let mut t_97: Arc<String>;
let mut t_98: Arc<String>;
let mut t_99: Arc<String>;
let mut t_100: Arc<String>;
t_96 = k_strata_kernel_json_de_types_FieldDef_b629df55_kb5f24232();
t_97 = __nm_bdec(x_8);
t_98 = __nm_cat(t_96, &*{t_97});
t_99 = k_strata_kernel_json_de_types_FieldDef_b629df55_k6c149673();
t_100 = __nm_cat(t_98, &*{t_99});
r_102 = Tstrata_types_Result_b40d4cc9 { v: Arc::new(__nm_Tstrata_types_Result_b40d4cc9::C1(t_100)) };
} else {
let mut t_101: Tstrata_types_FieldDef;
t_101 = Tstrata_types_FieldDef { f_0: v_16, f_1: v_24, f_2: v_32, f_3: v_40, f_4: v_48, f_5: v_57, f_6: v_66, f_7: v_75, f_8: v_84, f_9: v_93 };
r_102 = Tstrata_types_Result_b40d4cc9 { v: Arc::new(__nm_Tstrata_types_Result_b40d4cc9::C0(t_101)) };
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
__nm_Tstrata_types_Result_9bdaa3c9::C1(__f0) => {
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
__nm_Tstrata_types_Result_40bdbe92::C1(__f0) => {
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
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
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
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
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
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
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

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_o5(mut v_123: Tstd_Map_3e2222ea) -> Tstrata_types_Result_b40d4cc9 {
let mut t_124: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_125: Arc<String>;
let mut t_126: Tstd_Option_3ee93bd4;
let mut r_129: Tstd_Option_ea54bddb;
let mut x_130: Tstd_Option_ea54bddb;
let mut t_131: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_132: Arc<String>;
let mut t_133: Tstd_Option_3ee93bd4;
let mut r_136: Tstd_Option_f2e77094;
let mut x_137: Tstd_Option_f2e77094;
let mut t_138: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_139: Arc<String>;
let mut t_140: Tstd_Option_3ee93bd4;
let mut r_143: Tstd_Option_0b398a7f;
let mut x_144: Tstd_Option_0b398a7f;
let mut t_145: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_146: Arc<String>;
let mut t_147: Tstd_Option_3ee93bd4;
let mut r_150: Tstd_Option_32fdea85;
let mut x_151: Tstd_Option_32fdea85;
let mut t_152: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_153: Arc<String>;
let mut t_154: Tstd_Option_3ee93bd4;
let mut r_157: Tstd_Option_32fdea85;
let mut x_158: Tstd_Option_32fdea85;
let mut t_159: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_160: Arc<String>;
let mut t_161: Tstd_Option_3ee93bd4;
let mut r_165: Tstd_Option_ac79e080;
let mut x_166: Tstd_Option_ac79e080;
let mut t_167: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_168: Arc<String>;
let mut t_169: Tstd_Option_3ee93bd4;
let mut r_173: Tstd_Option_ac79e080;
let mut x_174: Tstd_Option_ac79e080;
let mut t_175: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_176: Arc<String>;
let mut t_177: Tstd_Option_3ee93bd4;
let mut r_181: Tstd_Option_bee9d41f;
let mut x_182: Tstd_Option_bee9d41f;
let mut t_183: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_184: Arc<String>;
let mut t_185: Tstd_Option_3ee93bd4;
let mut r_189: Tstd_Option_d5eaeb63;
let mut x_190: Tstd_Option_d5eaeb63;
let mut t_191: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_192: Arc<String>;
let mut t_193: Tstd_Option_3ee93bd4;
let mut r_197: Tstd_Option_ac79e080;
let mut x_198: Tstd_Option_ac79e080;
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
let mut r_262: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_263: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_270: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_271: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_278: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_279: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_280: Tstd_Option_28373926;
let mut t_281: Tstd_Option_28373926;
let mut t_283: u64;
let mut t_284: u64;
let mut r_342: Tstrata_types_Result_b40d4cc9;
let mut r_343: Tstrata_types_Result_b40d4cc9;
t_124 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_125 = k_strata_kernel_json_de_types_FieldDef_b629df55_k547c9138();
t_126 = k_std_map_get_a108ffd7_u(t_124, v_123.clone(), t_125);
{ let __nm_s = t_126;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_129 = k_strata_kernel_json_de_types_FieldDef_b629df55_kc7c8895c();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_127: Tstrata_types_Json;
let mut t_128: Tstrata_types_Result_fda84735;
v_127 = __f0;
t_128 = k_strata_kernel_json_de_types_FieldId_b1ab4992(v_127);
r_129 = Tstd_Option_ea54bddb { v: Arc::new(__nm_Tstd_Option_ea54bddb::C1(t_128)) };
}
_ => {
__nm_trap();
}
}
}
x_130 = r_129;
t_131 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_132 = k_strata_kernel_json_de_types_FieldDef_b629df55_k7ac20096();
t_133 = k_std_map_get_a108ffd7_u(t_131, v_123.clone(), t_132);
{ let __nm_s = t_133;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_136 = k_strata_kernel_json_de_types_FieldDef_b629df55_k1fc14269();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_134: Tstrata_types_Json;
let mut t_135: Tstrata_types_Result_bf59562b;
v_134 = __f0;
t_135 = k_strata_kernel_json_de_str_172dcb3a(v_134);
r_136 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_135)) };
}
_ => {
__nm_trap();
}
}
}
x_137 = r_136;
t_138 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_139 = k_strata_kernel_json_de_types_FieldDef_b629df55_k02456190();
t_140 = k_std_map_get_a108ffd7_u(t_138, v_123.clone(), t_139);
{ let __nm_s = t_140;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_143 = k_strata_kernel_json_de_types_FieldDef_b629df55_k9a7a6ca1();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_141: Tstrata_types_Json;
let mut t_142: Tstrata_types_Result_1042a4df;
v_141 = __f0;
t_142 = k_strata_kernel_json_de_types_FieldType_931525e5(v_141);
r_143 = Tstd_Option_0b398a7f { v: Arc::new(__nm_Tstd_Option_0b398a7f::C1(t_142)) };
}
_ => {
__nm_trap();
}
}
}
x_144 = r_143;
t_145 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_146 = k_strata_kernel_json_de_types_FieldDef_b629df55_k93b497bf();
t_147 = k_std_map_get_a108ffd7_u(t_145, v_123.clone(), t_146);
{ let __nm_s = t_147;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_150 = k_strata_kernel_json_de_types_FieldDef_b629df55_k0f9d6ac9();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_148: Tstrata_types_Json;
let mut t_149: Tstrata_types_Result_f41683d1;
v_148 = __f0;
t_149 = k_strata_kernel_json_de_bool_96e37f39(v_148);
r_150 = Tstd_Option_32fdea85 { v: Arc::new(__nm_Tstd_Option_32fdea85::C1(t_149)) };
}
_ => {
__nm_trap();
}
}
}
x_151 = r_150;
t_152 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_153 = k_strata_kernel_json_de_types_FieldDef_b629df55_k2472151c();
t_154 = k_std_map_get_a108ffd7_u(t_152, v_123.clone(), t_153);
{ let __nm_s = t_154;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_157 = k_strata_kernel_json_de_types_FieldDef_b629df55_k0f9d6ac9();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_155: Tstrata_types_Json;
let mut t_156: Tstrata_types_Result_f41683d1;
v_155 = __f0;
t_156 = k_strata_kernel_json_de_bool_96e37f39(v_155);
r_157 = Tstd_Option_32fdea85 { v: Arc::new(__nm_Tstd_Option_32fdea85::C1(t_156)) };
}
_ => {
__nm_trap();
}
}
}
x_158 = r_157;
t_159 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_160 = k_strata_kernel_json_de_types_FieldDef_b629df55_ke3827b18();
t_161 = k_std_map_get_a108ffd7_u(t_159, v_123.clone(), t_160);
{ let __nm_s = t_161;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_165 = k_strata_kernel_json_de_types_FieldDef_b629df55_k0bbc7aed();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_162: Tstrata_types_Json;
v_162 = __f0;
r_165 = k_strata_kernel_json_de_types_FieldDef_b629df55_o7(v_162);
}
_ => {
__nm_trap();
}
}
}
x_166 = r_165;
t_167 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_168 = k_strata_kernel_json_de_types_FieldDef_b629df55_k76de2a7e();
t_169 = k_std_map_get_a108ffd7_u(t_167, v_123.clone(), t_168);
{ let __nm_s = t_169;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_173 = k_strata_kernel_json_de_types_FieldDef_b629df55_k0bbc7aed();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_170: Tstrata_types_Json;
v_170 = __f0;
r_173 = k_strata_kernel_json_de_types_FieldDef_b629df55_o8(v_170);
}
_ => {
__nm_trap();
}
}
}
x_174 = r_173;
t_175 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_176 = k_strata_kernel_json_de_types_FieldDef_b629df55_k336a6626();
t_177 = k_std_map_get_a108ffd7_u(t_175, v_123.clone(), t_176);
{ let __nm_s = t_177;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_181 = k_strata_kernel_json_de_types_FieldDef_b629df55_k5417c6d7();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_178: Tstrata_types_Json;
v_178 = __f0;
r_181 = k_strata_kernel_json_de_types_FieldDef_b629df55_o9(v_178);
}
_ => {
__nm_trap();
}
}
}
x_182 = r_181;
t_183 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_184 = k_strata_kernel_json_de_types_FieldDef_b629df55_kbe996fdd();
t_185 = k_std_map_get_a108ffd7_u(t_183, v_123.clone(), t_184);
{ let __nm_s = t_185;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_189 = k_strata_kernel_json_de_types_FieldDef_b629df55_ka2926b02();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_186: Tstrata_types_Json;
v_186 = __f0;
r_189 = k_strata_kernel_json_de_types_FieldDef_b629df55_o10(v_186);
}
_ => {
__nm_trap();
}
}
}
x_190 = r_189;
t_191 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_192 = k_strata_kernel_json_de_types_FieldDef_b629df55_k57898dbc();
t_193 = k_std_map_get_a108ffd7_u(t_191, v_123, t_192);
{ let __nm_s = t_193;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_197 = k_strata_kernel_json_de_types_FieldDef_b629df55_k0bbc7aed();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_194: Tstrata_types_Json;
v_194 = __f0;
r_197 = k_strata_kernel_json_de_types_FieldDef_b629df55_o11(v_194);
}
_ => {
__nm_trap();
}
}
}
x_198 = r_197;
x_199 = k_strata_kernel_json_de_types_FieldDef_b629df55_k26b28352();
{ let __nm_s = x_130.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ea54bddb::C0 => {
r_206 = x_199;
}
__nm_Tstd_Option_ea54bddb::C1(__f0) => {
let mut v_200: Tstrata_types_Result_fda84735;
v_200 = __f0.clone();
r_206 = k_strata_kernel_json_de_types_FieldDef_b629df55_o12(v_200, x_199);
}
_ => {
__nm_trap();
}
}
}
x_207 = r_206;
{ let __nm_s = x_137.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_214 = x_207;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_208: Tstrata_types_Result_bf59562b;
v_208 = __f0.clone();
r_214 = k_strata_kernel_json_de_types_FieldDef_b629df55_o13(v_208, x_207);
}
_ => {
__nm_trap();
}
}
}
x_215 = r_214;
{ let __nm_s = x_144.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0b398a7f::C0 => {
r_222 = x_215;
}
__nm_Tstd_Option_0b398a7f::C1(__f0) => {
let mut v_216: Tstrata_types_Result_1042a4df;
v_216 = __f0.clone();
r_222 = k_strata_kernel_json_de_types_FieldDef_b629df55_o14(v_216, x_215);
}
_ => {
__nm_trap();
}
}
}
x_223 = r_222;
{ let __nm_s = x_151.clone();
match &*__nm_s.v {
__nm_Tstd_Option_32fdea85::C0 => {
r_230 = x_223;
}
__nm_Tstd_Option_32fdea85::C1(__f0) => {
let mut v_224: Tstrata_types_Result_f41683d1;
v_224 = __f0.clone();
r_230 = k_strata_kernel_json_de_types_FieldDef_b629df55_o15(v_224, x_223);
}
_ => {
__nm_trap();
}
}
}
x_231 = r_230;
{ let __nm_s = x_158.clone();
match &*__nm_s.v {
__nm_Tstd_Option_32fdea85::C0 => {
r_238 = x_231;
}
__nm_Tstd_Option_32fdea85::C1(__f0) => {
let mut v_232: Tstrata_types_Result_f41683d1;
v_232 = __f0.clone();
r_238 = k_strata_kernel_json_de_types_FieldDef_b629df55_o16(v_232, x_231);
}
_ => {
__nm_trap();
}
}
}
x_239 = r_238;
{ let __nm_s = x_166.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac79e080::C0 => {
r_246 = x_239;
}
__nm_Tstd_Option_ac79e080::C1(__f0) => {
let mut v_240: Tstrata_types_Result_9f986ba3;
v_240 = __f0.clone();
r_246 = k_strata_kernel_json_de_types_FieldDef_b629df55_o17(v_240, x_239);
}
_ => {
__nm_trap();
}
}
}
x_247 = r_246;
{ let __nm_s = x_174.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac79e080::C0 => {
r_254 = x_247;
}
__nm_Tstd_Option_ac79e080::C1(__f0) => {
let mut v_248: Tstrata_types_Result_9f986ba3;
v_248 = __f0.clone();
r_254 = k_strata_kernel_json_de_types_FieldDef_b629df55_o18(v_248, x_247);
}
_ => {
__nm_trap();
}
}
}
x_255 = r_254;
{ let __nm_s = x_182.clone();
match &*__nm_s.v {
__nm_Tstd_Option_bee9d41f::C0 => {
r_262 = x_255;
}
__nm_Tstd_Option_bee9d41f::C1(__f0) => {
let mut v_256: Tstrata_types_Result_40bdbe92;
v_256 = __f0.clone();
r_262 = k_strata_kernel_json_de_types_FieldDef_b629df55_o19(v_256, x_255);
}
_ => {
__nm_trap();
}
}
}
x_263 = r_262;
{ let __nm_s = x_190.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d5eaeb63::C0 => {
r_270 = x_263;
}
__nm_Tstd_Option_d5eaeb63::C1(__f0) => {
let mut v_264: Tstrata_types_Result_9bdaa3c9;
v_264 = __f0.clone();
r_270 = k_strata_kernel_json_de_types_FieldDef_b629df55_o20(v_264, x_263);
}
_ => {
__nm_trap();
}
}
}
x_271 = r_270;
{ let __nm_s = x_198.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac79e080::C0 => {
r_278 = x_271;
}
__nm_Tstd_Option_ac79e080::C1(__f0) => {
let mut v_272: Tstrata_types_Result_9f986ba3;
v_272 = __f0.clone();
r_278 = k_strata_kernel_json_de_types_FieldDef_b629df55_o21(v_272, x_271);
}
_ => {
__nm_trap();
}
}
}
x_279 = r_278;
t_280 = k_strata_kernel_json_de_types_FieldDef_b629df55_kad817ef8();
t_281 = t_280;
t_283 = 0u64;
t_284 = (x_279.len() as u64);
'l_L_285: loop {
__nm_tick("strata.kernel.json.de.types.FieldDef");
let mut t_282: Tstd_Tuple2_c93ae201;
let mut r_289: Tstd_Option_28373926;
if ((((t_283) >= (t_284)) as u8)) != 0 {
break 'l_L_285;
} else {
}
t_282 = x_279[__nm_ix(t_283)].clone();
{ let __nm_s = t_281.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_289 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_282)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_286: Tstd_Tuple2_c93ae201;
v_286 = __f0.clone();
r_289 = k_strata_kernel_json_de_types_FieldDef_b629df55_o22(t_282, v_286, t_281);
}
_ => {
__nm_trap();
}
}
}
t_281 = r_289;
t_283 = (t_283).wrapping_add(1u64);
}
{ let __nm_s = t_281;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
r_342 = k_strata_kernel_json_de_types_FieldDef_b629df55_o6(x_130, x_137, x_144, x_151, x_158, x_166, x_174, x_182, x_190, x_198);
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_341: Tstd_Tuple2_c93ae201;
v_341 = __f0;
r_342 = Tstrata_types_Result_b40d4cc9 { v: Arc::new(__nm_Tstrata_types_Result_b40d4cc9::C1(v_341.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_343 = r_342;
return r_343;
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_o6(mut x_130: Tstd_Option_ea54bddb, mut x_137: Tstd_Option_f2e77094, mut x_144: Tstd_Option_0b398a7f, mut x_151: Tstd_Option_32fdea85, mut x_158: Tstd_Option_32fdea85, mut x_166: Tstd_Option_ac79e080, mut x_174: Tstd_Option_ac79e080, mut x_182: Tstd_Option_bee9d41f, mut x_190: Tstd_Option_d5eaeb63, mut x_198: Tstd_Option_ac79e080) -> Tstrata_types_Result_b40d4cc9 {
let mut r_291: Tstrata_types_Result_fda84735;
let mut r_340: Tstrata_types_Result_b40d4cc9;
let mut r_342: Tstrata_types_Result_b40d4cc9;
{ let __nm_s = x_130;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ea54bddb::C0 => {
r_291 = k_strata_kernel_json_de_types_FieldDef_b629df55_k6f25423b();
}
__nm_Tstd_Option_ea54bddb::C1(__f0) => {
let mut v_290: Tstrata_types_Result_fda84735;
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
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
let mut v_292: Tstrata_types_FieldId;
let mut r_294: Tstrata_types_Result_bf59562b;
let mut r_338: Tstrata_types_Result_b40d4cc9;
v_292 = __f0;
{ let __nm_s = x_137;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_294 = k_strata_kernel_json_de_types_FieldDef_b629df55_k3826a223();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_293: Tstrata_types_Result_bf59562b;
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
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_295: Arc<String>;
let mut r_297: Tstrata_types_Result_1042a4df;
let mut r_336: Tstrata_types_Result_b40d4cc9;
v_295 = __f0;
{ let __nm_s = x_144;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0b398a7f::C0 => {
r_297 = k_strata_kernel_json_de_types_FieldDef_b629df55_k32b2102f();
}
__nm_Tstd_Option_0b398a7f::C1(__f0) => {
let mut v_296: Tstrata_types_Result_1042a4df;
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
__nm_Tstrata_types_Result_1042a4df::C0(__f0) => {
let mut v_298: Tstrata_types_FieldType;
let mut r_300: Tstrata_types_Result_f41683d1;
let mut r_334: Tstrata_types_Result_b40d4cc9;
v_298 = __f0;
{ let __nm_s = x_151;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_32fdea85::C0 => {
r_300 = k_strata_kernel_json_de_types_FieldDef_b629df55_k022ad80c();
}
__nm_Tstd_Option_32fdea85::C1(__f0) => {
let mut v_299: Tstrata_types_Result_f41683d1;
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
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
let mut v_301: u8;
let mut r_303: Tstrata_types_Result_f41683d1;
let mut r_332: Tstrata_types_Result_b40d4cc9;
v_301 = __f0;
{ let __nm_s = x_158;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_32fdea85::C0 => {
r_303 = k_strata_kernel_json_de_types_FieldDef_b629df55_k95cda044();
}
__nm_Tstd_Option_32fdea85::C1(__f0) => {
let mut v_302: Tstrata_types_Result_f41683d1;
v_302 = __f0;
r_303 = v_302;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_303;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
let mut v_304: u8;
let mut r_306: Tstrata_types_Result_9f986ba3;
let mut r_330: Tstrata_types_Result_b40d4cc9;
v_304 = __f0;
{ let __nm_s = x_166;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac79e080::C0 => {
r_306 = k_strata_kernel_json_de_types_FieldDef_b629df55_k742e329d();
}
__nm_Tstd_Option_ac79e080::C1(__f0) => {
let mut v_305: Tstrata_types_Result_9f986ba3;
v_305 = __f0;
r_306 = v_305;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_306;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
let mut v_307: Tstd_Option_28e54c83;
let mut r_309: Tstrata_types_Result_9f986ba3;
let mut r_328: Tstrata_types_Result_b40d4cc9;
v_307 = __f0;
{ let __nm_s = x_174;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac79e080::C0 => {
r_309 = k_strata_kernel_json_de_types_FieldDef_b629df55_k742e329d();
}
__nm_Tstd_Option_ac79e080::C1(__f0) => {
let mut v_308: Tstrata_types_Result_9f986ba3;
v_308 = __f0;
r_309 = v_308;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_309;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
let mut v_310: Tstd_Option_28e54c83;
let mut r_312: Tstrata_types_Result_40bdbe92;
let mut r_326: Tstrata_types_Result_b40d4cc9;
v_310 = __f0;
{ let __nm_s = x_182;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_bee9d41f::C0 => {
r_312 = k_strata_kernel_json_de_types_FieldDef_b629df55_ka014034a();
}
__nm_Tstd_Option_bee9d41f::C1(__f0) => {
let mut v_311: Tstrata_types_Result_40bdbe92;
v_311 = __f0;
r_312 = v_311;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_312;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_40bdbe92::C0(__f0) => {
let mut v_313: Tstd_Option_d492c3dc;
let mut r_315: Tstrata_types_Result_9bdaa3c9;
let mut r_324: Tstrata_types_Result_b40d4cc9;
v_313 = __f0;
{ let __nm_s = x_190;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d5eaeb63::C0 => {
r_315 = k_strata_kernel_json_de_types_FieldDef_b629df55_k015123db();
}
__nm_Tstd_Option_d5eaeb63::C1(__f0) => {
let mut v_314: Tstrata_types_Result_9bdaa3c9;
v_314 = __f0;
r_315 = v_314;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_315;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9bdaa3c9::C0(__f0) => {
let mut v_316: Tstd_Option_256324a5;
let mut r_318: Tstrata_types_Result_9f986ba3;
let mut r_322: Tstrata_types_Result_b40d4cc9;
v_316 = __f0;
{ let __nm_s = x_198;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac79e080::C0 => {
r_318 = k_strata_kernel_json_de_types_FieldDef_b629df55_k742e329d();
}
__nm_Tstd_Option_ac79e080::C1(__f0) => {
let mut v_317: Tstrata_types_Result_9f986ba3;
v_317 = __f0;
r_318 = v_317;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_318;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
let mut v_319: Tstd_Option_28e54c83;
let mut t_320: Tstrata_types_FieldDef;
v_319 = __f0;
t_320 = Tstrata_types_FieldDef { f_0: v_292, f_1: v_295, f_2: v_298, f_3: v_301, f_4: v_304, f_5: v_307, f_6: v_310, f_7: v_313, f_8: v_316, f_9: v_319 };
r_322 = Tstrata_types_Result_b40d4cc9 { v: Arc::new(__nm_Tstrata_types_Result_b40d4cc9::C0(t_320)) };
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
let mut v_321: Arc<String>;
v_321 = __f0;
r_322 = Tstrata_types_Result_b40d4cc9 { v: Arc::new(__nm_Tstrata_types_Result_b40d4cc9::C1(v_321)) };
}
_ => {
__nm_trap();
}
}
}
r_324 = r_322;
}
__nm_Tstrata_types_Result_9bdaa3c9::C1(__f0) => {
let mut v_323: Arc<String>;
v_323 = __f0;
r_324 = Tstrata_types_Result_b40d4cc9 { v: Arc::new(__nm_Tstrata_types_Result_b40d4cc9::C1(v_323)) };
}
_ => {
__nm_trap();
}
}
}
r_326 = r_324;
}
__nm_Tstrata_types_Result_40bdbe92::C1(__f0) => {
let mut v_325: Arc<String>;
v_325 = __f0;
r_326 = Tstrata_types_Result_b40d4cc9 { v: Arc::new(__nm_Tstrata_types_Result_b40d4cc9::C1(v_325)) };
}
_ => {
__nm_trap();
}
}
}
r_328 = r_326;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
let mut v_327: Arc<String>;
v_327 = __f0;
r_328 = Tstrata_types_Result_b40d4cc9 { v: Arc::new(__nm_Tstrata_types_Result_b40d4cc9::C1(v_327)) };
}
_ => {
__nm_trap();
}
}
}
r_330 = r_328;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
let mut v_329: Arc<String>;
v_329 = __f0;
r_330 = Tstrata_types_Result_b40d4cc9 { v: Arc::new(__nm_Tstrata_types_Result_b40d4cc9::C1(v_329)) };
}
_ => {
__nm_trap();
}
}
}
r_332 = r_330;
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
let mut v_331: Arc<String>;
v_331 = __f0;
r_332 = Tstrata_types_Result_b40d4cc9 { v: Arc::new(__nm_Tstrata_types_Result_b40d4cc9::C1(v_331)) };
}
_ => {
__nm_trap();
}
}
}
r_334 = r_332;
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
let mut v_333: Arc<String>;
v_333 = __f0;
r_334 = Tstrata_types_Result_b40d4cc9 { v: Arc::new(__nm_Tstrata_types_Result_b40d4cc9::C1(v_333)) };
}
_ => {
__nm_trap();
}
}
}
r_336 = r_334;
}
__nm_Tstrata_types_Result_1042a4df::C1(__f0) => {
let mut v_335: Arc<String>;
v_335 = __f0;
r_336 = Tstrata_types_Result_b40d4cc9 { v: Arc::new(__nm_Tstrata_types_Result_b40d4cc9::C1(v_335)) };
}
_ => {
__nm_trap();
}
}
}
r_338 = r_336;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_337: Arc<String>;
v_337 = __f0;
r_338 = Tstrata_types_Result_b40d4cc9 { v: Arc::new(__nm_Tstrata_types_Result_b40d4cc9::C1(v_337)) };
}
_ => {
__nm_trap();
}
}
}
r_340 = r_338;
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
let mut v_339: Arc<String>;
v_339 = __f0;
r_340 = Tstrata_types_Result_b40d4cc9 { v: Arc::new(__nm_Tstrata_types_Result_b40d4cc9::C1(v_339)) };
}
_ => {
__nm_trap();
}
}
}
r_342 = r_340;
return r_342;
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_o7(mut v_162: Tstrata_types_Json) -> Tstd_Option_ac79e080 {
let mut t_163: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>;
let mut t_164: Tstrata_types_Result_9f986ba3;
let mut r_165: Tstd_Option_ac79e080;
t_163 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_51e0da99 { k_strata_kernel_json_de_types_Expr_5fe5a722(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>) };
t_164 = k_strata_kernel_json_de_option_2f131468_u(t_163, v_162);
r_165 = Tstd_Option_ac79e080 { v: Arc::new(__nm_Tstd_Option_ac79e080::C1(t_164)) };
return r_165;
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_o8(mut v_170: Tstrata_types_Json) -> Tstd_Option_ac79e080 {
let mut t_171: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>;
let mut t_172: Tstrata_types_Result_9f986ba3;
let mut r_173: Tstd_Option_ac79e080;
t_171 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_51e0da99 { k_strata_kernel_json_de_types_Expr_5fe5a722(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>) };
t_172 = k_strata_kernel_json_de_option_2f131468_u(t_171, v_170);
r_173 = Tstd_Option_ac79e080 { v: Arc::new(__nm_Tstd_Option_ac79e080::C1(t_172)) };
return r_173;
}

pub fn k_strata_kernel_json_de_types_FieldDef_b629df55_o9(mut v_178: Tstrata_types_Json) -> Tstd_Option_bee9d41f {
let mut t_179: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_3dd5866d>;
let mut t_180: Tstrata_types_Result_40bdbe92;
let mut r_181: Tstd_Option_bee9d41f;
t_179 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_3dd5866d { k_strata_kernel_json_de_types_PersonalDecl_e0a78a41(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_3dd5866d>) };
t_180 = k_strata_kernel_json_de_option_47d4e2be_u(t_179, v_178);
r_181 = Tstd_Option_bee9d41f { v: Arc::new(__nm_Tstd_Option_bee9d41f::C1(t_180)) };
return r_181;
}

pub fn k_strata_kernel_json_de_types_IndexPositio_97e2a326(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_d45d6f07 {
let mut r_93: Tstrata_types_Result_d45d6f07;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_93 = k_strata_kernel_json_de_types_IndexPositio_97e2a326_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_38: Tstd_Map_3e2222ea;
v_38 = __f0.clone();
r_93 = k_strata_kernel_json_de_types_IndexPositio_97e2a326_o1(v_38);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_IndexPositio_97e2a326_kf3ff4e8d();
r_93 = k_strata_kernel_json_de_invalid_bdcbb93d_u(a0, t_0);
}
}
}
return r_93;
}

fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_k27cf2bf0__nm_init() -> Arc<String> {
return Arc::new(String::from("id"));
}

pub fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_k27cf2bf0() -> Arc<String> { __nm_konst(2647878577837813789u64, "k_strata_kernel_json_de_types_IndexPositio_97e2a326_k27cf2bf0", k_strata_kernel_json_de_types_IndexPositio_97e2a326_k27cf2bf0__nm_init) }

fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_k51380343__nm_init() -> Tstd_Option_fdc9bb68 {
return Tstd_Option_fdc9bb68 { v: Arc::new(__nm_Tstd_Option_fdc9bb68::C0) };
}

pub fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_k51380343() -> Tstd_Option_fdc9bb68 { __nm_konst(11990024295343660032u64, "k_strata_kernel_json_de_types_IndexPositio_97e2a326_k51380343", k_strata_kernel_json_de_types_IndexPositio_97e2a326_k51380343__nm_init) }

fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_k5509a547__nm_init() -> Tstd_Option_9a3a06b6 {
return Tstd_Option_9a3a06b6 { v: Arc::new(__nm_Tstd_Option_9a3a06b6::C0) };
}

pub fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_k5509a547() -> Tstd_Option_9a3a06b6 { __nm_konst(3395681795470335838u64, "k_strata_kernel_json_de_types_IndexPositio_97e2a326_k5509a547", k_strata_kernel_json_de_types_IndexPositio_97e2a326_k5509a547__nm_init) }

fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_k5707f4d1__nm_init() -> Tstrata_types_Result_79d3f3e4 {
return Tstrata_types_Result_79d3f3e4 { v: Arc::new(__nm_Tstrata_types_Result_79d3f3e4::C1(Arc::new(String::from("invalid length 1, expected struct IndexPosition with 2 elements")))) };
}

pub fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_k5707f4d1() -> Tstrata_types_Result_79d3f3e4 { __nm_konst(9452961452794879065u64, "k_strata_kernel_json_de_types_IndexPositio_97e2a326_k5707f4d1", k_strata_kernel_json_de_types_IndexPositio_97e2a326_k5707f4d1__nm_init) }

fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_k66c436b8__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_k66c436b8() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(1557247756210955279u64, "k_strata_kernel_json_de_types_IndexPositio_97e2a326_k66c436b8", k_strata_kernel_json_de_types_IndexPositio_97e2a326_k66c436b8__nm_init) }

fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_k6ed081b2__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_k6ed081b2() -> Arc<String> { __nm_konst(16214585298471158047u64, "k_strata_kernel_json_de_types_IndexPositio_97e2a326_k6ed081b2", k_strata_kernel_json_de_types_IndexPositio_97e2a326_k6ed081b2__nm_init) }

fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_k7bbafe84__nm_init() -> Tstrata_types_Result_79d3f3e4 {
return Tstrata_types_Result_79d3f3e4 { v: Arc::new(__nm_Tstrata_types_Result_79d3f3e4::C1(Arc::new(String::from("missing field `id`")))) };
}

pub fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_k7bbafe84() -> Tstrata_types_Result_79d3f3e4 { __nm_konst(4419209951422770633u64, "k_strata_kernel_json_de_types_IndexPositio_97e2a326_k7bbafe84", k_strata_kernel_json_de_types_IndexPositio_97e2a326_k7bbafe84__nm_init) }

fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_k7c8f3bff__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_k7c8f3bff() -> Arc<String> { __nm_konst(11551221652154800787u64, "k_strata_kernel_json_de_types_IndexPositio_97e2a326_k7c8f3bff", k_strata_kernel_json_de_types_IndexPositio_97e2a326_k7c8f3bff__nm_init) }

fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_kb55b94d5__nm_init() -> Tstrata_types_Result_fb6d630f {
return Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(Arc::new(String::from("invalid length 0, expected struct IndexPosition with 2 elements")))) };
}

pub fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_kb55b94d5() -> Tstrata_types_Result_fb6d630f { __nm_konst(17650321566633751880u64, "k_strata_kernel_json_de_types_IndexPositio_97e2a326_kb55b94d5", k_strata_kernel_json_de_types_IndexPositio_97e2a326_kb55b94d5__nm_init) }

fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_kd82821da__nm_init() -> Tstrata_types_Result_fb6d630f {
return Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(Arc::new(String::from("missing field `value`")))) };
}

pub fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_kd82821da() -> Tstrata_types_Result_fb6d630f { __nm_konst(10000898994418461108u64, "k_strata_kernel_json_de_types_IndexPositio_97e2a326_kd82821da", k_strata_kernel_json_de_types_IndexPositio_97e2a326_kd82821da__nm_init) }

fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_kddf649d0__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_kddf649d0() -> Tstd_Option_28373926 { __nm_konst(18442125099293703594u64, "k_strata_kernel_json_de_types_IndexPositio_97e2a326_kddf649d0", k_strata_kernel_json_de_types_IndexPositio_97e2a326_kddf649d0__nm_init) }

fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_kf24cbb7a__nm_init() -> Arc<String> {
return Arc::new(String::from("value"));
}

pub fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_kf24cbb7a() -> Arc<String> { __nm_konst(8088424711895582219u64, "k_strata_kernel_json_de_types_IndexPositio_97e2a326_kf24cbb7a", k_strata_kernel_json_de_types_IndexPositio_97e2a326_kf24cbb7a__nm_init) }

fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_kf3ff4e8d__nm_init() -> Arc<String> {
return Arc::new(String::from("struct IndexPosition"));
}

pub fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_kf3ff4e8d() -> Arc<String> { __nm_konst(9970609499362309629u64, "k_strata_kernel_json_de_types_IndexPositio_97e2a326_kf3ff4e8d", k_strata_kernel_json_de_types_IndexPositio_97e2a326_kf3ff4e8d__nm_init) }

pub fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_d45d6f07 {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_fb6d630f;
let mut x_15: Tstrata_types_Result_fb6d630f;
let mut r_37: Tstrata_types_Result_d45d6f07;
let mut r_93: Tstrata_types_Result_d45d6f07;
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
__nm_fail("strata.kernel.json.de.types.IndexPosition", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_types_Value_ac36a9ea(t_13);
} else {
r_14 = k_strata_kernel_json_de_types_IndexPositio_97e2a326_kb55b94d5();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
let mut v_16: Tstrata_types_Value;
let mut t_17: Big;
let mut t_18: u8;
let mut r_22: Tstrata_types_Result_79d3f3e4;
let mut x_23: Tstrata_types_Result_79d3f3e4;
let mut r_35: Tstrata_types_Result_d45d6f07;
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
__nm_fail("strata.kernel.json.de.types.IndexPosition", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_21 = {v_7}[__nm_ix(((__nm_btos(t_19)) as u64))].clone();
r_22 = k_strata_kernel_json_de_types_RecordId_0407b064(t_21);
} else {
r_22 = k_strata_kernel_json_de_types_IndexPositio_97e2a326_k5707f4d1();
}
x_23 = r_22;
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_79d3f3e4::C0(__f0) => {
let mut v_24: Tstrata_types_RecordId;
let mut t_25: Big;
let mut t_26: u8;
let mut r_33: Tstrata_types_Result_d45d6f07;
v_24 = __f0;
t_25 = Big::S(2i64);
t_26 = __nm_blt(t_25, x_8.clone());
if (t_26) != 0 {
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
t_27 = k_strata_kernel_json_de_types_IndexPositio_97e2a326_k6ed081b2();
t_28 = __nm_bdec(x_8);
t_29 = __nm_cat(t_27, &*{t_28});
t_30 = k_strata_kernel_json_de_types_IndexPositio_97e2a326_k7c8f3bff();
t_31 = __nm_cat(t_29, &*{t_30});
r_33 = Tstrata_types_Result_d45d6f07 { v: Arc::new(__nm_Tstrata_types_Result_d45d6f07::C1(t_31)) };
} else {
let mut t_32: Tstrata_types_IndexPosition;
t_32 = Tstrata_types_IndexPosition { f_0: v_16, f_1: v_24 };
r_33 = Tstrata_types_Result_d45d6f07 { v: Arc::new(__nm_Tstrata_types_Result_d45d6f07::C0(t_32)) };
}
r_35 = r_33;
}
__nm_Tstrata_types_Result_79d3f3e4::C1(__f0) => {
let mut v_34: Arc<String>;
v_34 = __f0;
r_35 = Tstrata_types_Result_d45d6f07 { v: Arc::new(__nm_Tstrata_types_Result_d45d6f07::C1(v_34)) };
}
_ => {
__nm_trap();
}
}
}
r_37 = r_35;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
let mut v_36: Arc<String>;
v_36 = __f0;
r_37 = Tstrata_types_Result_d45d6f07 { v: Arc::new(__nm_Tstrata_types_Result_d45d6f07::C1(v_36)) };
}
_ => {
__nm_trap();
}
}
}
r_93 = r_37;
return r_93;
}

pub fn k_strata_kernel_json_de_types_IndexPositio_97e2a326_o1(mut v_38: Tstd_Map_3e2222ea) -> Tstrata_types_Result_d45d6f07 {
let mut t_39: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_40: Arc<String>;
let mut t_41: Tstd_Option_3ee93bd4;
let mut r_44: Tstd_Option_fdc9bb68;
let mut x_45: Tstd_Option_fdc9bb68;
let mut t_46: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_47: Arc<String>;
let mut t_48: Tstd_Option_3ee93bd4;
let mut r_51: Tstd_Option_9a3a06b6;
let mut x_52: Tstd_Option_9a3a06b6;
let mut x_53: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_60: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_61: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_68: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_69: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_70: Tstd_Option_28373926;
let mut t_71: Tstd_Option_28373926;
let mut t_73: u64;
let mut t_74: u64;
let mut r_92: Tstrata_types_Result_d45d6f07;
let mut r_93: Tstrata_types_Result_d45d6f07;
t_39 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_40 = k_strata_kernel_json_de_types_IndexPositio_97e2a326_kf24cbb7a();
t_41 = k_std_map_get_a108ffd7_u(t_39, v_38.clone(), t_40);
{ let __nm_s = t_41;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_44 = k_strata_kernel_json_de_types_IndexPositio_97e2a326_k51380343();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_42: Tstrata_types_Json;
let mut t_43: Tstrata_types_Result_fb6d630f;
v_42 = __f0;
t_43 = k_strata_kernel_json_de_types_Value_ac36a9ea(v_42);
r_44 = Tstd_Option_fdc9bb68 { v: Arc::new(__nm_Tstd_Option_fdc9bb68::C1(t_43)) };
}
_ => {
__nm_trap();
}
}
}
x_45 = r_44;
t_46 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_47 = k_strata_kernel_json_de_types_IndexPositio_97e2a326_k27cf2bf0();
t_48 = k_std_map_get_a108ffd7_u(t_46, v_38, t_47);
{ let __nm_s = t_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_51 = k_strata_kernel_json_de_types_IndexPositio_97e2a326_k5509a547();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_49: Tstrata_types_Json;
let mut t_50: Tstrata_types_Result_79d3f3e4;
v_49 = __f0;
t_50 = k_strata_kernel_json_de_types_RecordId_0407b064(v_49);
r_51 = Tstd_Option_9a3a06b6 { v: Arc::new(__nm_Tstd_Option_9a3a06b6::C1(t_50)) };
}
_ => {
__nm_trap();
}
}
}
x_52 = r_51;
x_53 = k_strata_kernel_json_de_types_IndexPositio_97e2a326_k66c436b8();
{ let __nm_s = x_45.clone();
match &*__nm_s.v {
__nm_Tstd_Option_fdc9bb68::C0 => {
r_60 = x_53;
}
__nm_Tstd_Option_fdc9bb68::C1(__f0) => {
let mut v_54: Tstrata_types_Result_fb6d630f;
let mut r_59: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_54 = __f0.clone();
{ let __nm_s = v_54;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
r_59 = x_53;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
let mut v_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Tstd_Tuple2_c93ae201;
v_56 = __f0;
t_57 = k_strata_kernel_json_de_types_IndexPositio_97e2a326_kf24cbb7a();
t_58 = Tstd_Tuple2_c93ae201 { f_0: t_57, f_1: v_56 };
r_59 = { let mut __t = x_53; let __v = t_58; __nm_push("strata.kernel.json.de.types.IndexPosition", &mut __t, __v); __t };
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
__nm_Tstd_Option_9a3a06b6::C0 => {
r_68 = x_61;
}
__nm_Tstd_Option_9a3a06b6::C1(__f0) => {
let mut v_62: Tstrata_types_Result_79d3f3e4;
let mut r_67: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_62 = __f0.clone();
{ let __nm_s = v_62;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_79d3f3e4::C0(__f0) => {
r_67 = x_61;
}
__nm_Tstrata_types_Result_79d3f3e4::C1(__f0) => {
let mut v_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Tstd_Tuple2_c93ae201;
v_64 = __f0;
t_65 = k_strata_kernel_json_de_types_IndexPositio_97e2a326_k27cf2bf0();
t_66 = Tstd_Tuple2_c93ae201 { f_0: t_65, f_1: v_64 };
r_67 = { let mut __t = x_61; let __v = t_66; __nm_push("strata.kernel.json.de.types.IndexPosition", &mut __t, __v); __t };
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
t_70 = k_strata_kernel_json_de_types_IndexPositio_97e2a326_kddf649d0();
t_71 = t_70;
t_73 = 0u64;
t_74 = (x_69.len() as u64);
'l_L_75: loop {
__nm_tick("strata.kernel.json.de.types.IndexPosition");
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
let mut r_81: Tstrata_types_Result_fb6d630f;
let mut r_90: Tstrata_types_Result_d45d6f07;
{ let __nm_s = x_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fdc9bb68::C0 => {
r_81 = k_strata_kernel_json_de_types_IndexPositio_97e2a326_kd82821da();
}
__nm_Tstd_Option_fdc9bb68::C1(__f0) => {
let mut v_80: Tstrata_types_Result_fb6d630f;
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
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
let mut v_82: Tstrata_types_Value;
let mut r_84: Tstrata_types_Result_79d3f3e4;
let mut r_88: Tstrata_types_Result_d45d6f07;
v_82 = __f0;
{ let __nm_s = x_52;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9a3a06b6::C0 => {
r_84 = k_strata_kernel_json_de_types_IndexPositio_97e2a326_k7bbafe84();
}
__nm_Tstd_Option_9a3a06b6::C1(__f0) => {
let mut v_83: Tstrata_types_Result_79d3f3e4;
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
__nm_Tstrata_types_Result_79d3f3e4::C0(__f0) => {
let mut v_85: Tstrata_types_RecordId;
let mut t_86: Tstrata_types_IndexPosition;
v_85 = __f0;
t_86 = Tstrata_types_IndexPosition { f_0: v_82, f_1: v_85 };
r_88 = Tstrata_types_Result_d45d6f07 { v: Arc::new(__nm_Tstrata_types_Result_d45d6f07::C0(t_86)) };
}
__nm_Tstrata_types_Result_79d3f3e4::C1(__f0) => {
let mut v_87: Arc<String>;
v_87 = __f0;
r_88 = Tstrata_types_Result_d45d6f07 { v: Arc::new(__nm_Tstrata_types_Result_d45d6f07::C1(v_87)) };
}
_ => {
__nm_trap();
}
}
}
r_90 = r_88;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
let mut v_89: Arc<String>;
v_89 = __f0;
r_90 = Tstrata_types_Result_d45d6f07 { v: Arc::new(__nm_Tstrata_types_Result_d45d6f07::C1(v_89)) };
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
r_92 = Tstrata_types_Result_d45d6f07 { v: Arc::new(__nm_Tstrata_types_Result_d45d6f07::C1(v_91.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_93 = r_92;
return r_93;
}

pub fn k_strata_kernel_json_de_types_Normalisatio_b07758c1(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_6e967904 {
let mut r_60: Tstrata_types_Result_6e967904;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_5: Arc<String>;
let mut x_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: u8;
let mut r_16: Tstrata_types_Result_6e967904;
v_5 = __f0.clone();
x_6 = v_5;
t_7 = k_strata_kernel_json_de_types_Normalisatio_b07758c1_k95803825();
t_8 = __nm_seq(&*{x_6.clone()}, &*{t_7});
if (t_8) != 0 {
r_16 = k_strata_kernel_json_de_types_Normalisatio_b07758c1_k2e3694e3();
} else {
let mut t_9: Arc<String>;
let mut t_10: u8;
let mut r_15: Tstrata_types_Result_6e967904;
t_9 = k_strata_kernel_json_de_types_Normalisatio_b07758c1_k153a4acc();
t_10 = __nm_seq(&*{x_6.clone()}, &*{t_9});
if (t_10) != 0 {
r_15 = k_strata_kernel_json_de_types_Normalisatio_b07758c1_k2e3b8fcd();
} else {
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
t_11 = k_strata_kernel_json_de_types_Normalisatio_b07758c1_kb10b6e24();
t_12 = __nm_cat(t_11, &*{x_6});
t_13 = k_strata_kernel_json_de_types_Normalisatio_b07758c1_k36e3d397();
t_14 = __nm_cat(t_12, &*{t_13});
r_15 = Tstrata_types_Result_6e967904 { v: Arc::new(__nm_Tstrata_types_Result_6e967904::C1(t_14)) };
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
let mut r_59: Tstrata_types_Result_6e967904;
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
let mut r_58: Tstrata_types_Result_6e967904;
t_23 = k_std_map_entries_cdcfb600(v_19);
t_24 = Big::S(0i64);
t_25 = __nm_bofu((((t_23.len() as u64)) as u128));
if (((__nm_blt(t_24.clone(), Big::S(0i64))) | (__nm_ble(t_25, t_24.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.Normalisation", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_26 = {t_23}[__nm_ix(((__nm_btos(t_24)) as u64))].clone();
t_27 = k_strata_kernel_json_de_types_Normalisatio_b07758c1_k95803825();
t_28 = __nm_seq(&*{t_26.f_0.clone()}, &*{t_27});
if (t_28) != 0 {
let mut r_39: Tstrata_types_Result_6e967904;
{ let __nm_s = t_26.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_39 = k_strata_kernel_json_de_types_Normalisatio_b07758c1_k2e3694e3();
}
_ => {
let mut t_30: Arc<String>;
t_30 = k_strata_kernel_json_de_types_Normalisatio_b07758c1_k90616e8d();
r_39 = k_strata_kernel_json_de_invalid_0dd7ffd5_u(t_26.f_1, t_30);
}
}
}
r_58 = r_39;
} else {
let mut t_40: Arc<String>;
let mut t_41: u8;
let mut r_57: Tstrata_types_Result_6e967904;
t_40 = k_strata_kernel_json_de_types_Normalisatio_b07758c1_k153a4acc();
t_41 = __nm_seq(&*{t_26.f_0.clone()}, &*{t_40});
if (t_41) != 0 {
let mut r_52: Tstrata_types_Result_6e967904;
{ let __nm_s = t_26.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_52 = k_strata_kernel_json_de_types_Normalisatio_b07758c1_k2e3b8fcd();
}
_ => {
let mut t_43: Arc<String>;
t_43 = k_strata_kernel_json_de_types_Normalisatio_b07758c1_k90616e8d();
r_52 = k_strata_kernel_json_de_invalid_0dd7ffd5_u(t_26.f_1, t_43);
}
}
}
r_57 = r_52;
} else {
let mut t_53: Arc<String>;
let mut t_54: Arc<String>;
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
t_53 = k_strata_kernel_json_de_types_Normalisatio_b07758c1_kb10b6e24();
t_54 = __nm_cat(t_53, &*{t_26.f_0});
t_55 = k_strata_kernel_json_de_types_Normalisatio_b07758c1_k36e3d397();
t_56 = __nm_cat(t_54, &*{t_55});
r_57 = Tstrata_types_Result_6e967904 { v: Arc::new(__nm_Tstrata_types_Result_6e967904::C1(t_56)) };
}
r_58 = r_57;
}
r_59 = r_58;
} else {
r_59 = k_strata_kernel_json_de_types_Normalisatio_b07758c1_k17440d2c();
}
r_60 = r_59;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_Normalisatio_b07758c1_kb954b147();
r_60 = k_strata_kernel_json_de_invalid_0dd7ffd5_u(a0, t_0);
}
}
}
return r_60;
}

fn k_strata_kernel_json_de_types_Normalisatio_b07758c1_k153a4acc__nm_init() -> Arc<String> {
return Arc::new(String::from("Emoji"));
}

pub fn k_strata_kernel_json_de_types_Normalisatio_b07758c1_k153a4acc() -> Arc<String> { __nm_konst(10125288705881890830u64, "k_strata_kernel_json_de_types_Normalisatio_b07758c1_k153a4acc", k_strata_kernel_json_de_types_Normalisatio_b07758c1_k153a4acc__nm_init) }

fn k_strata_kernel_json_de_types_Normalisatio_b07758c1_k17440d2c__nm_init() -> Tstrata_types_Result_6e967904 {
return Tstrata_types_Result_6e967904 { v: Arc::new(__nm_Tstrata_types_Result_6e967904::C1(Arc::new(String::from("invalid value: map, expected map with a single key")))) };
}

pub fn k_strata_kernel_json_de_types_Normalisatio_b07758c1_k17440d2c() -> Tstrata_types_Result_6e967904 { __nm_konst(7320627995964904592u64, "k_strata_kernel_json_de_types_Normalisatio_b07758c1_k17440d2c", k_strata_kernel_json_de_types_Normalisatio_b07758c1_k17440d2c__nm_init) }

fn k_strata_kernel_json_de_types_Normalisatio_b07758c1_k2e3694e3__nm_init() -> Tstrata_types_Result_6e967904 {
let mut t_0: Tstrata_types_Normalisation;
t_0 = Tstrata_types_Normalisation { v: Arc::new(__nm_Tstrata_types_Normalisation::C0) };
return Tstrata_types_Result_6e967904 { v: Arc::new(__nm_Tstrata_types_Result_6e967904::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_Normalisatio_b07758c1_k2e3694e3() -> Tstrata_types_Result_6e967904 { __nm_konst(10007089425732070973u64, "k_strata_kernel_json_de_types_Normalisatio_b07758c1_k2e3694e3", k_strata_kernel_json_de_types_Normalisatio_b07758c1_k2e3694e3__nm_init) }

fn k_strata_kernel_json_de_types_Normalisatio_b07758c1_k2e3b8fcd__nm_init() -> Tstrata_types_Result_6e967904 {
let mut t_0: Tstrata_types_Normalisation;
t_0 = Tstrata_types_Normalisation { v: Arc::new(__nm_Tstrata_types_Normalisation::C1) };
return Tstrata_types_Result_6e967904 { v: Arc::new(__nm_Tstrata_types_Result_6e967904::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_Normalisatio_b07758c1_k2e3b8fcd() -> Tstrata_types_Result_6e967904 { __nm_konst(1416308725683312754u64, "k_strata_kernel_json_de_types_Normalisatio_b07758c1_k2e3b8fcd", k_strata_kernel_json_de_types_Normalisatio_b07758c1_k2e3b8fcd__nm_init) }

fn k_strata_kernel_json_de_types_Normalisatio_b07758c1_k36e3d397__nm_init() -> Arc<String> {
return Arc::new(String::from("`, expected `Nfc` or `Emoji`"));
}

pub fn k_strata_kernel_json_de_types_Normalisatio_b07758c1_k36e3d397() -> Arc<String> { __nm_konst(8383756525812437369u64, "k_strata_kernel_json_de_types_Normalisatio_b07758c1_k36e3d397", k_strata_kernel_json_de_types_Normalisatio_b07758c1_k36e3d397__nm_init) }

fn k_strata_kernel_json_de_types_Normalisatio_b07758c1_k90616e8d__nm_init() -> Arc<String> {
return Arc::new(String::from("unit"));
}

pub fn k_strata_kernel_json_de_types_Normalisatio_b07758c1_k90616e8d() -> Arc<String> { __nm_konst(238047302871069070u64, "k_strata_kernel_json_de_types_Normalisatio_b07758c1_k90616e8d", k_strata_kernel_json_de_types_Normalisatio_b07758c1_k90616e8d__nm_init) }

fn k_strata_kernel_json_de_types_Normalisatio_b07758c1_k95803825__nm_init() -> Arc<String> {
return Arc::new(String::from("Nfc"));
}

pub fn k_strata_kernel_json_de_types_Normalisatio_b07758c1_k95803825() -> Arc<String> { __nm_konst(3722942767496480863u64, "k_strata_kernel_json_de_types_Normalisatio_b07758c1_k95803825", k_strata_kernel_json_de_types_Normalisatio_b07758c1_k95803825__nm_init) }

fn k_strata_kernel_json_de_types_Normalisatio_b07758c1_kb10b6e24__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown variant `"));
}

pub fn k_strata_kernel_json_de_types_Normalisatio_b07758c1_kb10b6e24() -> Arc<String> { __nm_konst(4916692265070485807u64, "k_strata_kernel_json_de_types_Normalisatio_b07758c1_kb10b6e24", k_strata_kernel_json_de_types_Normalisatio_b07758c1_kb10b6e24__nm_init) }

fn k_strata_kernel_json_de_types_Normalisatio_b07758c1_kb954b147__nm_init() -> Arc<String> {
return Arc::new(String::from("string or map"));
}

pub fn k_strata_kernel_json_de_types_Normalisatio_b07758c1_kb954b147() -> Arc<String> { __nm_konst(9000171329059552027u64, "k_strata_kernel_json_de_types_Normalisatio_b07758c1_kb954b147", k_strata_kernel_json_de_types_Normalisatio_b07758c1_kb954b147__nm_init) }

pub fn k_strata_kernel_json_de_types_ObjectAction_cda21969(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_3ca6d467 {
let mut r_94: Tstrata_types_Result_3ca6d467;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_5: Arc<String>;
let mut x_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: u8;
let mut r_22: Tstrata_types_Result_3ca6d467;
v_5 = __f0.clone();
x_6 = v_5;
t_7 = k_strata_kernel_json_de_types_ObjectAction_cda21969_k8b3dd5dd();
t_8 = __nm_seq(&*{x_6.clone()}, &*{t_7});
if (t_8) != 0 {
r_22 = k_strata_kernel_json_de_types_ObjectAction_cda21969_k00b376b7();
} else {
let mut t_9: Arc<String>;
let mut t_10: u8;
let mut r_21: Tstrata_types_Result_3ca6d467;
t_9 = k_strata_kernel_json_de_types_ObjectAction_cda21969_k45732622();
t_10 = __nm_seq(&*{x_6.clone()}, &*{t_9});
if (t_10) != 0 {
r_21 = k_strata_kernel_json_de_types_ObjectAction_cda21969_k1f2e3bf0();
} else {
let mut t_11: Arc<String>;
let mut t_12: u8;
let mut r_20: Tstrata_types_Result_3ca6d467;
t_11 = k_strata_kernel_json_de_types_ObjectAction_cda21969_kc403e92d();
t_12 = __nm_seq(&*{x_6.clone()}, &*{t_11});
if (t_12) != 0 {
r_20 = k_strata_kernel_json_de_types_ObjectAction_cda21969_kcbeda306();
} else {
let mut t_13: Arc<String>;
let mut t_14: u8;
let mut r_19: Tstrata_types_Result_3ca6d467;
t_13 = k_strata_kernel_json_de_types_ObjectAction_cda21969_k89d8924c();
t_14 = __nm_seq(&*{x_6.clone()}, &*{t_13});
if (t_14) != 0 {
r_19 = k_strata_kernel_json_de_types_ObjectAction_cda21969_k9ebd2ed3();
} else {
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
t_15 = k_strata_kernel_json_de_types_ObjectAction_cda21969_k4d4d6cf1();
t_16 = __nm_cat(t_15, &*{x_6});
t_17 = k_strata_kernel_json_de_types_ObjectAction_cda21969_k0d2ec755();
t_18 = __nm_cat(t_16, &*{t_17});
r_19 = Tstrata_types_Result_3ca6d467 { v: Arc::new(__nm_Tstrata_types_Result_3ca6d467::C1(t_18)) };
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
let mut r_93: Tstrata_types_Result_3ca6d467;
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
let mut r_92: Tstrata_types_Result_3ca6d467;
t_29 = k_std_map_entries_cdcfb600(v_25);
t_30 = Big::S(0i64);
t_31 = __nm_bofu((((t_29.len() as u64)) as u128));
if (((__nm_blt(t_30.clone(), Big::S(0i64))) | (__nm_ble(t_31, t_30.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ObjectAction", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_32 = {t_29}[__nm_ix(((__nm_btos(t_30)) as u64))].clone();
t_33 = k_strata_kernel_json_de_types_ObjectAction_cda21969_k8b3dd5dd();
t_34 = __nm_seq(&*{t_32.f_0.clone()}, &*{t_33});
if (t_34) != 0 {
let mut r_45: Tstrata_types_Result_3ca6d467;
{ let __nm_s = t_32.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_45 = k_strata_kernel_json_de_types_ObjectAction_cda21969_k00b376b7();
}
_ => {
let mut t_36: Arc<String>;
t_36 = k_strata_kernel_json_de_types_ObjectAction_cda21969_k18498b14();
r_45 = k_strata_kernel_json_de_invalid_8f060556_u(t_32.f_1, t_36);
}
}
}
r_92 = r_45;
} else {
let mut t_46: Arc<String>;
let mut t_47: u8;
let mut r_91: Tstrata_types_Result_3ca6d467;
t_46 = k_strata_kernel_json_de_types_ObjectAction_cda21969_k45732622();
t_47 = __nm_seq(&*{t_32.f_0.clone()}, &*{t_46});
if (t_47) != 0 {
let mut r_58: Tstrata_types_Result_3ca6d467;
{ let __nm_s = t_32.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_58 = k_strata_kernel_json_de_types_ObjectAction_cda21969_k1f2e3bf0();
}
_ => {
let mut t_49: Arc<String>;
t_49 = k_strata_kernel_json_de_types_ObjectAction_cda21969_k18498b14();
r_58 = k_strata_kernel_json_de_invalid_8f060556_u(t_32.f_1, t_49);
}
}
}
r_91 = r_58;
} else {
let mut t_59: Arc<String>;
let mut t_60: u8;
let mut r_90: Tstrata_types_Result_3ca6d467;
t_59 = k_strata_kernel_json_de_types_ObjectAction_cda21969_kc403e92d();
t_60 = __nm_seq(&*{t_32.f_0.clone()}, &*{t_59});
if (t_60) != 0 {
let mut r_71: Tstrata_types_Result_3ca6d467;
{ let __nm_s = t_32.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_71 = k_strata_kernel_json_de_types_ObjectAction_cda21969_kcbeda306();
}
_ => {
let mut t_62: Arc<String>;
t_62 = k_strata_kernel_json_de_types_ObjectAction_cda21969_k18498b14();
r_71 = k_strata_kernel_json_de_invalid_8f060556_u(t_32.f_1, t_62);
}
}
}
r_90 = r_71;
} else {
let mut t_72: Arc<String>;
let mut t_73: u8;
let mut r_89: Tstrata_types_Result_3ca6d467;
t_72 = k_strata_kernel_json_de_types_ObjectAction_cda21969_k89d8924c();
t_73 = __nm_seq(&*{t_32.f_0.clone()}, &*{t_72});
if (t_73) != 0 {
let mut r_84: Tstrata_types_Result_3ca6d467;
{ let __nm_s = t_32.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_84 = k_strata_kernel_json_de_types_ObjectAction_cda21969_k9ebd2ed3();
}
_ => {
let mut t_75: Arc<String>;
t_75 = k_strata_kernel_json_de_types_ObjectAction_cda21969_k18498b14();
r_84 = k_strata_kernel_json_de_invalid_8f060556_u(t_32.f_1, t_75);
}
}
}
r_89 = r_84;
} else {
let mut t_85: Arc<String>;
let mut t_86: Arc<String>;
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
t_85 = k_strata_kernel_json_de_types_ObjectAction_cda21969_k4d4d6cf1();
t_86 = __nm_cat(t_85, &*{t_32.f_0});
t_87 = k_strata_kernel_json_de_types_ObjectAction_cda21969_k0d2ec755();
t_88 = __nm_cat(t_86, &*{t_87});
r_89 = Tstrata_types_Result_3ca6d467 { v: Arc::new(__nm_Tstrata_types_Result_3ca6d467::C1(t_88)) };
}
r_90 = r_89;
}
r_91 = r_90;
}
r_92 = r_91;
}
r_93 = r_92;
} else {
r_93 = k_strata_kernel_json_de_types_ObjectAction_cda21969_k56914f8a();
}
r_94 = r_93;
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_ObjectAction_cda21969_k94e03694();
r_94 = k_strata_kernel_json_de_invalid_8f060556_u(a0, t_0);
}
}
}
return r_94;
}

fn k_strata_kernel_json_de_types_ObjectAction_cda21969_k00b376b7__nm_init() -> Tstrata_types_Result_3ca6d467 {
let mut t_0: Tstrata_types_ObjectAction;
t_0 = Tstrata_types_ObjectAction { v: Arc::new(__nm_Tstrata_types_ObjectAction::C0) };
return Tstrata_types_Result_3ca6d467 { v: Arc::new(__nm_Tstrata_types_Result_3ca6d467::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_ObjectAction_cda21969_k00b376b7() -> Tstrata_types_Result_3ca6d467 { __nm_konst(2471351971594850994u64, "k_strata_kernel_json_de_types_ObjectAction_cda21969_k00b376b7", k_strata_kernel_json_de_types_ObjectAction_cda21969_k00b376b7__nm_init) }

fn k_strata_kernel_json_de_types_ObjectAction_cda21969_k0d2ec755__nm_init() -> Arc<String> {
return Arc::new(String::from("`, expected one of `read`, `create`, `update`, `delete`"));
}

pub fn k_strata_kernel_json_de_types_ObjectAction_cda21969_k0d2ec755() -> Arc<String> { __nm_konst(14748214326432794756u64, "k_strata_kernel_json_de_types_ObjectAction_cda21969_k0d2ec755", k_strata_kernel_json_de_types_ObjectAction_cda21969_k0d2ec755__nm_init) }

fn k_strata_kernel_json_de_types_ObjectAction_cda21969_k18498b14__nm_init() -> Arc<String> {
return Arc::new(String::from("unit"));
}

pub fn k_strata_kernel_json_de_types_ObjectAction_cda21969_k18498b14() -> Arc<String> { __nm_konst(11500457281254436592u64, "k_strata_kernel_json_de_types_ObjectAction_cda21969_k18498b14", k_strata_kernel_json_de_types_ObjectAction_cda21969_k18498b14__nm_init) }

fn k_strata_kernel_json_de_types_ObjectAction_cda21969_k1f2e3bf0__nm_init() -> Tstrata_types_Result_3ca6d467 {
let mut t_0: Tstrata_types_ObjectAction;
t_0 = Tstrata_types_ObjectAction { v: Arc::new(__nm_Tstrata_types_ObjectAction::C1) };
return Tstrata_types_Result_3ca6d467 { v: Arc::new(__nm_Tstrata_types_Result_3ca6d467::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_ObjectAction_cda21969_k1f2e3bf0() -> Tstrata_types_Result_3ca6d467 { __nm_konst(5316943829393318053u64, "k_strata_kernel_json_de_types_ObjectAction_cda21969_k1f2e3bf0", k_strata_kernel_json_de_types_ObjectAction_cda21969_k1f2e3bf0__nm_init) }

fn k_strata_kernel_json_de_types_ObjectAction_cda21969_k45732622__nm_init() -> Arc<String> {
return Arc::new(String::from("create"));
}

pub fn k_strata_kernel_json_de_types_ObjectAction_cda21969_k45732622() -> Arc<String> { __nm_konst(17765113205631047352u64, "k_strata_kernel_json_de_types_ObjectAction_cda21969_k45732622", k_strata_kernel_json_de_types_ObjectAction_cda21969_k45732622__nm_init) }

fn k_strata_kernel_json_de_types_ObjectAction_cda21969_k4d4d6cf1__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown variant `"));
}

pub fn k_strata_kernel_json_de_types_ObjectAction_cda21969_k4d4d6cf1() -> Arc<String> { __nm_konst(6565084496539850468u64, "k_strata_kernel_json_de_types_ObjectAction_cda21969_k4d4d6cf1", k_strata_kernel_json_de_types_ObjectAction_cda21969_k4d4d6cf1__nm_init) }

fn k_strata_kernel_json_de_types_ObjectAction_cda21969_k56914f8a__nm_init() -> Tstrata_types_Result_3ca6d467 {
return Tstrata_types_Result_3ca6d467 { v: Arc::new(__nm_Tstrata_types_Result_3ca6d467::C1(Arc::new(String::from("invalid value: map, expected map with a single key")))) };
}

pub fn k_strata_kernel_json_de_types_ObjectAction_cda21969_k56914f8a() -> Tstrata_types_Result_3ca6d467 { __nm_konst(6397998576956115727u64, "k_strata_kernel_json_de_types_ObjectAction_cda21969_k56914f8a", k_strata_kernel_json_de_types_ObjectAction_cda21969_k56914f8a__nm_init) }

fn k_strata_kernel_json_de_types_ObjectAction_cda21969_k89d8924c__nm_init() -> Arc<String> {
return Arc::new(String::from("delete"));
}

pub fn k_strata_kernel_json_de_types_ObjectAction_cda21969_k89d8924c() -> Arc<String> { __nm_konst(12572228153327005384u64, "k_strata_kernel_json_de_types_ObjectAction_cda21969_k89d8924c", k_strata_kernel_json_de_types_ObjectAction_cda21969_k89d8924c__nm_init) }

fn k_strata_kernel_json_de_types_ObjectAction_cda21969_k8b3dd5dd__nm_init() -> Arc<String> {
return Arc::new(String::from("read"));
}

pub fn k_strata_kernel_json_de_types_ObjectAction_cda21969_k8b3dd5dd() -> Arc<String> { __nm_konst(12626662684105672136u64, "k_strata_kernel_json_de_types_ObjectAction_cda21969_k8b3dd5dd", k_strata_kernel_json_de_types_ObjectAction_cda21969_k8b3dd5dd__nm_init) }

fn k_strata_kernel_json_de_types_ObjectAction_cda21969_k94e03694__nm_init() -> Arc<String> {
return Arc::new(String::from("string or map"));
}

pub fn k_strata_kernel_json_de_types_ObjectAction_cda21969_k94e03694() -> Arc<String> { __nm_konst(14789687229365639104u64, "k_strata_kernel_json_de_types_ObjectAction_cda21969_k94e03694", k_strata_kernel_json_de_types_ObjectAction_cda21969_k94e03694__nm_init) }

fn k_strata_kernel_json_de_types_ObjectAction_cda21969_k9ebd2ed3__nm_init() -> Tstrata_types_Result_3ca6d467 {
let mut t_0: Tstrata_types_ObjectAction;
t_0 = Tstrata_types_ObjectAction { v: Arc::new(__nm_Tstrata_types_ObjectAction::C3) };
return Tstrata_types_Result_3ca6d467 { v: Arc::new(__nm_Tstrata_types_Result_3ca6d467::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_ObjectAction_cda21969_k9ebd2ed3() -> Tstrata_types_Result_3ca6d467 { __nm_konst(14666993259087675241u64, "k_strata_kernel_json_de_types_ObjectAction_cda21969_k9ebd2ed3", k_strata_kernel_json_de_types_ObjectAction_cda21969_k9ebd2ed3__nm_init) }

fn k_strata_kernel_json_de_types_ObjectAction_cda21969_kc403e92d__nm_init() -> Arc<String> {
return Arc::new(String::from("update"));
}

pub fn k_strata_kernel_json_de_types_ObjectAction_cda21969_kc403e92d() -> Arc<String> { __nm_konst(15241969398032743849u64, "k_strata_kernel_json_de_types_ObjectAction_cda21969_kc403e92d", k_strata_kernel_json_de_types_ObjectAction_cda21969_kc403e92d__nm_init) }

fn k_strata_kernel_json_de_types_ObjectAction_cda21969_kcbeda306__nm_init() -> Tstrata_types_Result_3ca6d467 {
let mut t_0: Tstrata_types_ObjectAction;
t_0 = Tstrata_types_ObjectAction { v: Arc::new(__nm_Tstrata_types_ObjectAction::C2) };
return Tstrata_types_Result_3ca6d467 { v: Arc::new(__nm_Tstrata_types_Result_3ca6d467::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_ObjectAction_cda21969_kcbeda306() -> Tstrata_types_Result_3ca6d467 { __nm_konst(372982522258427269u64, "k_strata_kernel_json_de_types_ObjectAction_cda21969_kcbeda306", k_strata_kernel_json_de_types_ObjectAction_cda21969_kcbeda306__nm_init) }

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_e536e12a {
let mut r_407: Tstrata_types_Result_e536e12a;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_407 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_150: Tstd_Map_3e2222ea;
v_150 = __f0.clone();
r_407 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o6(v_150);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kdb98770b();
r_407 = k_strata_kernel_json_de_invalid_cd234c44_u(a0, t_0);
}
}
}
return r_407;
}

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k053ffb65__nm_init() -> Tstrata_types_Result_25655588 {
return Tstrata_types_Result_25655588 { v: Arc::new(__nm_Tstrata_types_Result_25655588::C1(Arc::new(String::from("invalid length 2, expected struct ObjectTypeDef with 11 elements")))) };
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k053ffb65() -> Tstrata_types_Result_25655588 { __nm_konst(17118684691403440817u64, "k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k053ffb65", k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k053ffb65__nm_init) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k05a65311__nm_init() -> Tstd_Option_b41e97d4 {
return Tstd_Option_b41e97d4 { v: Arc::new(__nm_Tstd_Option_b41e97d4::C0) };
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k05a65311() -> Tstd_Option_b41e97d4 { __nm_konst(3953400842303931688u64, "k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k05a65311", k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k05a65311__nm_init) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k0e6c5f12__nm_init() -> Tstrata_types_Result_6cc3b16c {
let mut t_0: Tstd_Option_c9be13ba;
t_0 = Tstd_Option_c9be13ba { v: Arc::new(__nm_Tstd_Option_c9be13ba::C0) };
return Tstrata_types_Result_6cc3b16c { v: Arc::new(__nm_Tstrata_types_Result_6cc3b16c::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k0e6c5f12() -> Tstrata_types_Result_6cc3b16c { __nm_konst(7722370997206815320u64, "k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k0e6c5f12", k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k0e6c5f12__nm_init) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k14430a48__nm_init() -> Tstrata_types_Result_a483b3ec {
let mut t_0: Tstd_Option_477ee66a;
t_0 = Tstd_Option_477ee66a { v: Arc::new(__nm_Tstd_Option_477ee66a::C0) };
return Tstrata_types_Result_a483b3ec { v: Arc::new(__nm_Tstrata_types_Result_a483b3ec::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k14430a48() -> Tstrata_types_Result_a483b3ec { __nm_konst(7307216804344087267u64, "k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k14430a48", k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k14430a48__nm_init) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k156ac531__nm_init() -> Tstd_Option_bc173aa9 {
return Tstd_Option_bc173aa9 { v: Arc::new(__nm_Tstd_Option_bc173aa9::C0) };
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k156ac531() -> Tstd_Option_bc173aa9 { __nm_konst(13891225489014231663u64, "k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k156ac531", k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k156ac531__nm_init) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k15d56161__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k15d56161() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(3492415834971944912u64, "k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k15d56161", k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k15d56161__nm_init) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k182e0647__nm_init() -> Arc<String> {
return Arc::new(String::from("language_field"));
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k182e0647() -> Arc<String> { __nm_konst(9884654920333062874u64, "k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k182e0647", k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k182e0647__nm_init) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k1e54398e__nm_init() -> Tstrata_types_Result_de5dc58e {
return Tstrata_types_Result_de5dc58e { v: Arc::new(__nm_Tstrata_types_Result_de5dc58e::C1(Arc::new(String::from("invalid length 3, expected struct ObjectTypeDef with 11 elements")))) };
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k1e54398e() -> Tstrata_types_Result_de5dc58e { __nm_konst(1699096115683165847u64, "k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k1e54398e", k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k1e54398e__nm_init) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k209d5c85__nm_init() -> Arc<String> {
return Arc::new(String::from("unique"));
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k209d5c85() -> Arc<String> { __nm_konst(13655261332805738101u64, "k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k209d5c85", k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k209d5c85__nm_init) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k2579978d__nm_init() -> Tstd_Option_3db387e1 {
return Tstd_Option_3db387e1 { v: Arc::new(__nm_Tstd_Option_3db387e1::C0) };
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k2579978d() -> Tstd_Option_3db387e1 { __nm_konst(16919296815245339056u64, "k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k2579978d", k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k2579978d__nm_init) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k273dd4e3__nm_init() -> Tstrata_types_Result_b0cdcc13 {
let mut t_0: Tstd_Option_a1c65d1b;
t_0 = Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C0) };
return Tstrata_types_Result_b0cdcc13 { v: Arc::new(__nm_Tstrata_types_Result_b0cdcc13::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k273dd4e3() -> Tstrata_types_Result_b0cdcc13 { __nm_konst(11067954073948820463u64, "k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k273dd4e3", k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k273dd4e3__nm_init) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k291eeea0__nm_init() -> Tstd_Option_efe53ae5 {
return Tstd_Option_efe53ae5 { v: Arc::new(__nm_Tstd_Option_efe53ae5::C0) };
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k291eeea0() -> Tstd_Option_efe53ae5 { __nm_konst(11118088578570849042u64, "k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k291eeea0", k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k291eeea0__nm_init) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k3a8f768c__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("invalid length 1, expected struct ObjectTypeDef with 11 elements")))) };
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k3a8f768c() -> Tstrata_types_Result_bf59562b { __nm_konst(9420855582654861057u64, "k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k3a8f768c", k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k3a8f768c__nm_init) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k52a73d50__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k52a73d50() -> Tstd_Option_28373926 { __nm_konst(429777309682504813u64, "k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k52a73d50", k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k52a73d50__nm_init) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k58a6e618__nm_init() -> Arc<String> {
return Arc::new(String::from("fields"));
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k58a6e618() -> Arc<String> { __nm_konst(1613482000260469083u64, "k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k58a6e618", k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k58a6e618__nm_init) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k5dd09834__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `label`")))) };
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k5dd09834() -> Tstrata_types_Result_bf59562b { __nm_konst(9278008783613187568u64, "k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k5dd09834", k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k5dd09834__nm_init) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k61fbd9ea__nm_init() -> Tstrata_types_Result_b458f903 {
return Tstrata_types_Result_b458f903 { v: Arc::new(__nm_Tstrata_types_Result_b458f903::C1(Arc::new(String::from("missing field `id`")))) };
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k61fbd9ea() -> Tstrata_types_Result_b458f903 { __nm_konst(9781631223153466390u64, "k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k61fbd9ea", k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k61fbd9ea__nm_init) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k62439746__nm_init() -> Tstd_Option_74cdfe84 {
return Tstd_Option_74cdfe84 { v: Arc::new(__nm_Tstd_Option_74cdfe84::C0) };
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k62439746() -> Tstd_Option_74cdfe84 { __nm_konst(15209081609280696989u64, "k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k62439746", k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k62439746__nm_init) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k632ee778__nm_init() -> Tstd_Option_6287af5a {
return Tstd_Option_6287af5a { v: Arc::new(__nm_Tstd_Option_6287af5a::C0) };
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k632ee778() -> Tstd_Option_6287af5a { __nm_konst(16105223583742139473u64, "k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k632ee778", k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k632ee778__nm_init) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k668f0d32__nm_init() -> Tstd_Option_cd06b2a2 {
return Tstd_Option_cd06b2a2 { v: Arc::new(__nm_Tstd_Option_cd06b2a2::C0) };
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k668f0d32() -> Tstd_Option_cd06b2a2 { __nm_konst(5204112521248637618u64, "k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k668f0d32", k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k668f0d32__nm_init) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k676809c8__nm_init() -> Tstrata_types_Result_af4f4cf7 {
let mut t_0: Tstd_Option_e79a6ca2;
t_0 = Tstd_Option_e79a6ca2 { v: Arc::new(__nm_Tstd_Option_e79a6ca2::C0) };
return Tstrata_types_Result_af4f4cf7 { v: Arc::new(__nm_Tstrata_types_Result_af4f4cf7::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k676809c8() -> Tstrata_types_Result_af4f4cf7 { __nm_konst(6961643120677584063u64, "k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k676809c8", k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k676809c8__nm_init) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k69467f3d__nm_init() -> Arc<String> {
return Arc::new(String::from("translation_group"));
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k69467f3d() -> Arc<String> { __nm_konst(11719198534685871891u64, "k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k69467f3d", k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k69467f3d__nm_init) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k7e7f8753__nm_init() -> Arc<String> {
return Arc::new(String::from("publication"));
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k7e7f8753() -> Arc<String> { __nm_konst(15230028059833842297u64, "k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k7e7f8753", k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k7e7f8753__nm_init) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k92bd23a7__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k92bd23a7() -> Arc<String> { __nm_konst(1929041350233350527u64, "k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k92bd23a7", k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k92bd23a7__nm_init) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k94b79054__nm_init() -> Arc<String> {
return Arc::new(String::from("append_only"));
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k94b79054() -> Arc<String> { __nm_konst(11432854953016345509u64, "k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k94b79054", k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k94b79054__nm_init) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k99ac9f13__nm_init() -> Arc<String> {
return Arc::new(String::from("constraints"));
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k99ac9f13() -> Arc<String> { __nm_konst(8980409773813228849u64, "k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k99ac9f13", k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k99ac9f13__nm_init) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k9e5e678f__nm_init() -> Arc<String> {
return Arc::new(String::from("retention"));
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k9e5e678f() -> Arc<String> { __nm_konst(2845044457133299343u64, "k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k9e5e678f", k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k9e5e678f__nm_init) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_ka1f6bef1__nm_init() -> Tstrata_types_Result_de5dc58e {
return Tstrata_types_Result_de5dc58e { v: Arc::new(__nm_Tstrata_types_Result_de5dc58e::C1(Arc::new(String::from("missing field `constraints`")))) };
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_ka1f6bef1() -> Tstrata_types_Result_de5dc58e { __nm_konst(15401367854858640713u64, "k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_ka1f6bef1", k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_ka1f6bef1__nm_init) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_ka2dc196c__nm_init() -> Tstrata_types_Result_b458f903 {
return Tstrata_types_Result_b458f903 { v: Arc::new(__nm_Tstrata_types_Result_b458f903::C1(Arc::new(String::from("invalid length 0, expected struct ObjectTypeDef with 11 elements")))) };
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_ka2dc196c() -> Tstrata_types_Result_b458f903 { __nm_konst(15931593690167048771u64, "k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_ka2dc196c", k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_ka2dc196c__nm_init) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kbea81803__nm_init() -> Arc<String> {
return Arc::new(String::from("label"));
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kbea81803() -> Arc<String> { __nm_konst(4171482211650081128u64, "k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kbea81803", k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kbea81803__nm_init) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kc812eb32__nm_init() -> Tstrata_types_Result_ea449559 {
let mut t_0: Tstd_Option_eb5e3c8e;
t_0 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C0) };
return Tstrata_types_Result_ea449559 { v: Arc::new(__nm_Tstrata_types_Result_ea449559::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kc812eb32() -> Tstrata_types_Result_ea449559 { __nm_konst(3446075021161130936u64, "k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kc812eb32", k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kc812eb32__nm_init) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kce5b5d0a__nm_init() -> Tstrata_types_Result_af9d5fe1 {
let mut t_0: Tstd_Option_e67dac91;
t_0 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
return Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kce5b5d0a() -> Tstrata_types_Result_af9d5fe1 { __nm_konst(13806430894304837783u64, "k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kce5b5d0a", k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kce5b5d0a__nm_init) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kdb98770b__nm_init() -> Arc<String> {
return Arc::new(String::from("struct ObjectTypeDef"));
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kdb98770b() -> Arc<String> { __nm_konst(17978821171076950843u64, "k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kdb98770b", k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kdb98770b__nm_init) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kdddad97d__nm_init() -> Tstd_Option_f2e77094 {
return Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C0) };
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kdddad97d() -> Tstd_Option_f2e77094 { __nm_konst(8397010698332769271u64, "k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kdddad97d", k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kdddad97d__nm_init) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kdeca804c__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kdeca804c() -> Arc<String> { __nm_konst(17207275891800447421u64, "k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kdeca804c", k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kdeca804c__nm_init) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kf058bf66__nm_init() -> Arc<String> {
return Arc::new(String::from("id"));
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kf058bf66() -> Arc<String> { __nm_konst(11615243580291937179u64, "k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kf058bf66", k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kf058bf66__nm_init) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kf0608c42__nm_init() -> Tstd_Option_594e27df {
return Tstd_Option_594e27df { v: Arc::new(__nm_Tstd_Option_594e27df::C0) };
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kf0608c42() -> Tstd_Option_594e27df { __nm_konst(16488443209266658990u64, "k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kf0608c42", k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kf0608c42__nm_init) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kf347c4ce__nm_init() -> Tstrata_types_Result_25655588 {
return Tstrata_types_Result_25655588 { v: Arc::new(__nm_Tstrata_types_Result_25655588::C1(Arc::new(String::from("missing field `fields`")))) };
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kf347c4ce() -> Tstrata_types_Result_25655588 { __nm_konst(4278496494067398622u64, "k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kf347c4ce", k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kf347c4ce__nm_init) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kfd9dfce8__nm_init() -> Arc<String> {
return Arc::new(String::from("searchable"));
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kfd9dfce8() -> Arc<String> { __nm_konst(10357097471789134245u64, "k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kfd9dfce8", k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kfd9dfce8__nm_init) }

fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kfde36255__nm_init() -> Tstd_Option_08822b34 {
return Tstd_Option_08822b34 { v: Arc::new(__nm_Tstd_Option_08822b34::C0) };
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kfde36255() -> Tstd_Option_08822b34 { __nm_konst(6691763732771050380u64, "k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kfde36255", k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kfde36255__nm_init) }

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_e536e12a {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_b458f903;
let mut x_15: Tstrata_types_Result_b458f903;
let mut r_149: Tstrata_types_Result_e536e12a;
let mut r_407: Tstrata_types_Result_e536e12a;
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
__nm_fail("strata.kernel.json.de.types.ObjectTypeDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_types_ObjectTypeId_8f337c83(t_13);
} else {
r_14 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_ka2dc196c();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
let mut v_16: Tstrata_types_ObjectTypeId;
v_16 = __f0;
r_149 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o1(x_8, v_7, v_16);
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_148: Arc<String>;
v_148 = __f0;
r_149 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(v_148)) };
}
_ => {
__nm_trap();
}
}
}
r_407 = r_149;
return r_407;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o1(mut x_8: Big, mut v_7: Arc<Vec<Tstrata_types_Json>>, mut v_16: Tstrata_types_ObjectTypeId) -> Tstrata_types_Result_e536e12a {
let mut t_17: Big;
let mut t_18: u8;
let mut r_22: Tstrata_types_Result_bf59562b;
let mut x_23: Tstrata_types_Result_bf59562b;
let mut r_147: Tstrata_types_Result_e536e12a;
let mut r_149: Tstrata_types_Result_e536e12a;
t_17 = Big::S(1i64);
t_18 = __nm_blt(t_17, x_8.clone());
if (t_18) != 0 {
let mut t_19: Big;
let mut t_20: Big;
let mut t_21: Tstrata_types_Json;
t_19 = Big::S(1i64);
t_20 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_19.clone(), Big::S(0i64))) | (__nm_ble(t_20, t_19.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ObjectTypeDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_21 = v_7[__nm_ix(((__nm_btos(t_19)) as u64))].clone();
r_22 = k_strata_kernel_json_de_str_172dcb3a(t_21);
} else {
r_22 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k3a8f768c();
}
x_23 = r_22;
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_24: Arc<String>;
v_24 = __f0;
r_147 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o2(x_8, v_7, v_16, v_24);
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_146: Arc<String>;
v_146 = __f0;
r_147 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(v_146)) };
}
_ => {
__nm_trap();
}
}
}
r_149 = r_147;
return r_149;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o10(mut v_190: Tstrata_types_Json) -> Tstd_Option_594e27df {
let mut t_191: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fdc6c61e>;
let mut t_192: Tstrata_types_Result_a483b3ec;
let mut r_193: Tstd_Option_594e27df;
t_191 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fdc6c61e { k_strata_kernel_json_de_types_RetentionRul_ab04170a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fdc6c61e>) };
t_192 = k_strata_kernel_json_de_option_93727324_u(t_191, v_190);
r_193 = Tstd_Option_594e27df { v: Arc::new(__nm_Tstd_Option_594e27df::C1(t_192)) };
return r_193;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o11(mut v_198: Tstrata_types_Json) -> Tstd_Option_3db387e1 {
let mut t_199: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_adbf4d23>;
let mut t_200: Tstrata_types_Result_af4f4cf7;
let mut r_201: Tstd_Option_3db387e1;
t_199 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_adbf4d23 { k_strata_kernel_json_de_types_PublicationD_f9560b7c(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_adbf4d23>) };
t_200 = k_strata_kernel_json_de_option_d97fc9b4_u(t_199, v_198);
r_201 = Tstd_Option_3db387e1 { v: Arc::new(__nm_Tstd_Option_3db387e1::C1(t_200)) };
return r_201;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o12(mut v_206: Tstrata_types_Json) -> Tstd_Option_cd06b2a2 {
let mut t_207: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_208: Tstrata_types_Result_af9d5fe1;
let mut r_209: Tstd_Option_cd06b2a2;
t_207 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_208 = k_strata_kernel_json_de_option_4b37a427_u(t_207, v_206);
r_209 = Tstd_Option_cd06b2a2 { v: Arc::new(__nm_Tstd_Option_cd06b2a2::C1(t_208)) };
return r_209;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o13(mut v_214: Tstrata_types_Json) -> Tstd_Option_cd06b2a2 {
let mut t_215: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_216: Tstrata_types_Result_af9d5fe1;
let mut r_217: Tstd_Option_cd06b2a2;
t_215 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_216 = k_strata_kernel_json_de_option_4b37a427_u(t_215, v_214);
r_217 = Tstd_Option_cd06b2a2 { v: Arc::new(__nm_Tstd_Option_cd06b2a2::C1(t_216)) };
return r_217;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o14(mut v_222: Tstrata_types_Json) -> Tstd_Option_74cdfe84 {
let mut t_223: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>;
let mut t_224: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_0b3adb3f>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_73085862>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_2e8e7d00>>>;
let mut t_225: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_0b3adb3f>;
let mut t_226: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_0b3adb3f>;
let mut t_227: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_73085862>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_2e8e7d00>>;
let mut t_228: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_73085862>;
let mut t_229: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_2e8e7d00>;
let mut t_230: Tstrata_types_Result_6cc3b16c;
let mut r_231: Tstd_Option_74cdfe84;
t_223 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_224 = k_strata_kernel_json_de_map_d59d9a25(t_223);
t_225 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_0b3adb3f { k_strata_kernel_json_de_types_ConstraintId_3c4020f7(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_0b3adb3f>) };
t_226 = k_strata_kernel_json_de_key_535794a0(t_225);
t_227 = (&*(t_224))(t_226);
t_228 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_73085862 { k_strata_kernel_json_de_types_UniqueDef_8dfeedbf(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_73085862>) };
t_229 = (&*(t_227))(t_228);
t_230 = k_strata_kernel_json_de_option_d6966209_u(t_229, v_222);
r_231 = Tstd_Option_74cdfe84 { v: Arc::new(__nm_Tstd_Option_74cdfe84::C1(t_230)) };
return r_231;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o15(mut v_236: Tstrata_types_Json) -> Tstd_Option_bc173aa9 {
let mut t_237: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_238: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_45087c4d>;
let mut t_239: Tstrata_types_Result_b0cdcc13;
let mut r_240: Tstd_Option_bc173aa9;
t_237 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_238 = k_strata_kernel_json_de_array_3951d5c8(t_237);
t_239 = k_strata_kernel_json_de_option_e28a71b2_u(t_238, v_236);
r_240 = Tstd_Option_bc173aa9 { v: Arc::new(__nm_Tstd_Option_bc173aa9::C1(t_239)) };
return r_240;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o16(mut v_245: Tstrata_types_Json) -> Tstd_Option_08822b34 {
let mut t_246: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f41683d1>;
let mut t_247: Tstrata_types_Result_ea449559;
let mut r_248: Tstd_Option_08822b34;
t_246 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_f41683d1 { k_strata_kernel_json_de_bool_96e37f39(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f41683d1>) };
t_247 = k_strata_kernel_json_de_option_7fa39452_u(t_246, v_245);
r_248 = Tstd_Option_08822b34 { v: Arc::new(__nm_Tstd_Option_08822b34::C1(t_247)) };
return r_248;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o17(mut v_251: Tstrata_types_Result_b458f903, mut x_250: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_256: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_257: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_251;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
r_256 = x_250;
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_253: Arc<String>;
let mut t_254: Arc<String>;
let mut t_255: Tstd_Tuple2_c93ae201;
v_253 = __f0;
t_254 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kf058bf66();
t_255 = Tstd_Tuple2_c93ae201 { f_0: t_254, f_1: v_253 };
r_256 = { let mut __t = x_250; let __v = t_255; __nm_push("strata.kernel.json.de.types.ObjectTypeDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_257 = r_256;
return r_257;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o18(mut v_259: Tstrata_types_Result_bf59562b, mut x_258: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_264: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_265: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_259;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_264 = x_258;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_261: Arc<String>;
let mut t_262: Arc<String>;
let mut t_263: Tstd_Tuple2_c93ae201;
v_261 = __f0;
t_262 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kbea81803();
t_263 = Tstd_Tuple2_c93ae201 { f_0: t_262, f_1: v_261 };
r_264 = { let mut __t = x_258; let __v = t_263; __nm_push("strata.kernel.json.de.types.ObjectTypeDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_265 = r_264;
return r_265;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o19(mut v_267: Tstrata_types_Result_25655588, mut x_266: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_272: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_273: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_267;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_25655588::C0(__f0) => {
r_272 = x_266;
}
__nm_Tstrata_types_Result_25655588::C1(__f0) => {
let mut v_269: Arc<String>;
let mut t_270: Arc<String>;
let mut t_271: Tstd_Tuple2_c93ae201;
v_269 = __f0;
t_270 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k58a6e618();
t_271 = Tstd_Tuple2_c93ae201 { f_0: t_270, f_1: v_269 };
r_272 = { let mut __t = x_266; let __v = t_271; __nm_push("strata.kernel.json.de.types.ObjectTypeDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_273 = r_272;
return r_273;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o2(mut x_8: Big, mut v_7: Arc<Vec<Tstrata_types_Json>>, mut v_16: Tstrata_types_ObjectTypeId, mut v_24: Arc<String>) -> Tstrata_types_Result_e536e12a {
let mut t_25: Big;
let mut t_26: u8;
let mut r_34: Tstrata_types_Result_25655588;
let mut x_35: Tstrata_types_Result_25655588;
let mut r_145: Tstrata_types_Result_e536e12a;
let mut r_147: Tstrata_types_Result_e536e12a;
t_25 = Big::S(2i64);
t_26 = __nm_blt(t_25, x_8.clone());
if (t_26) != 0 {
let mut t_27: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_28: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_29: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_fda84735>;
let mut t_30: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_b40d4cc9>;
let mut t_31: Big;
let mut t_32: Big;
let mut t_33: Tstrata_types_Json;
t_27 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_28 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_29 = k_strata_kernel_json_de_key_10c22a05(t_28);
t_30 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_b40d4cc9 { k_strata_kernel_json_de_types_FieldDef_b629df55(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_b40d4cc9>) };
t_31 = Big::S(2i64);
t_32 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_31.clone(), Big::S(0i64))) | (__nm_ble(t_32, t_31.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ObjectTypeDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_33 = v_7[__nm_ix(((__nm_btos(t_31)) as u64))].clone();
r_34 = k_strata_kernel_json_de_map_87a22831_u(t_27, t_29, t_30, t_33);
} else {
r_34 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k053ffb65();
}
x_35 = r_34;
{ let __nm_s = x_35;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_25655588::C0(__f0) => {
let mut v_36: Tstd_Map_32c06dab;
v_36 = __f0;
r_145 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o3(x_8, v_7, v_16, v_24, v_36);
}
__nm_Tstrata_types_Result_25655588::C1(__f0) => {
let mut v_144: Arc<String>;
v_144 = __f0;
r_145 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(v_144)) };
}
_ => {
__nm_trap();
}
}
}
r_147 = r_145;
return r_147;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o20(mut v_275: Tstrata_types_Result_de5dc58e, mut x_274: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_280: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_281: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_275;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_de5dc58e::C0(__f0) => {
r_280 = x_274;
}
__nm_Tstrata_types_Result_de5dc58e::C1(__f0) => {
let mut v_277: Arc<String>;
let mut t_278: Arc<String>;
let mut t_279: Tstd_Tuple2_c93ae201;
v_277 = __f0;
t_278 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k99ac9f13();
t_279 = Tstd_Tuple2_c93ae201 { f_0: t_278, f_1: v_277 };
r_280 = { let mut __t = x_274; let __v = t_279; __nm_push("strata.kernel.json.de.types.ObjectTypeDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_281 = r_280;
return r_281;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o21(mut v_283: Tstrata_types_Result_a483b3ec, mut x_282: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_288: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_289: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_283;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a483b3ec::C0(__f0) => {
r_288 = x_282;
}
__nm_Tstrata_types_Result_a483b3ec::C1(__f0) => {
let mut v_285: Arc<String>;
let mut t_286: Arc<String>;
let mut t_287: Tstd_Tuple2_c93ae201;
v_285 = __f0;
t_286 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k9e5e678f();
t_287 = Tstd_Tuple2_c93ae201 { f_0: t_286, f_1: v_285 };
r_288 = { let mut __t = x_282; let __v = t_287; __nm_push("strata.kernel.json.de.types.ObjectTypeDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_289 = r_288;
return r_289;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o22(mut v_291: Tstrata_types_Result_af4f4cf7, mut x_290: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_296: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_297: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_291;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af4f4cf7::C0(__f0) => {
r_296 = x_290;
}
__nm_Tstrata_types_Result_af4f4cf7::C1(__f0) => {
let mut v_293: Arc<String>;
let mut t_294: Arc<String>;
let mut t_295: Tstd_Tuple2_c93ae201;
v_293 = __f0;
t_294 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k7e7f8753();
t_295 = Tstd_Tuple2_c93ae201 { f_0: t_294, f_1: v_293 };
r_296 = { let mut __t = x_290; let __v = t_295; __nm_push("strata.kernel.json.de.types.ObjectTypeDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_297 = r_296;
return r_297;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o23(mut v_299: Tstrata_types_Result_af9d5fe1, mut x_298: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_304: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_305: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_299;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
r_304 = x_298;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_301: Arc<String>;
let mut t_302: Arc<String>;
let mut t_303: Tstd_Tuple2_c93ae201;
v_301 = __f0;
t_302 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k182e0647();
t_303 = Tstd_Tuple2_c93ae201 { f_0: t_302, f_1: v_301 };
r_304 = { let mut __t = x_298; let __v = t_303; __nm_push("strata.kernel.json.de.types.ObjectTypeDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_305 = r_304;
return r_305;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o24(mut v_307: Tstrata_types_Result_af9d5fe1, mut x_306: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_312: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_313: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_307;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
r_312 = x_306;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_309: Arc<String>;
let mut t_310: Arc<String>;
let mut t_311: Tstd_Tuple2_c93ae201;
v_309 = __f0;
t_310 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k69467f3d();
t_311 = Tstd_Tuple2_c93ae201 { f_0: t_310, f_1: v_309 };
r_312 = { let mut __t = x_306; let __v = t_311; __nm_push("strata.kernel.json.de.types.ObjectTypeDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_313 = r_312;
return r_313;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o25(mut v_315: Tstrata_types_Result_6cc3b16c, mut x_314: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_320: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_321: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_315;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6cc3b16c::C0(__f0) => {
r_320 = x_314;
}
__nm_Tstrata_types_Result_6cc3b16c::C1(__f0) => {
let mut v_317: Arc<String>;
let mut t_318: Arc<String>;
let mut t_319: Tstd_Tuple2_c93ae201;
v_317 = __f0;
t_318 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k209d5c85();
t_319 = Tstd_Tuple2_c93ae201 { f_0: t_318, f_1: v_317 };
r_320 = { let mut __t = x_314; let __v = t_319; __nm_push("strata.kernel.json.de.types.ObjectTypeDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_321 = r_320;
return r_321;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o26(mut v_323: Tstrata_types_Result_b0cdcc13, mut x_322: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_328: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_329: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_323;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b0cdcc13::C0(__f0) => {
r_328 = x_322;
}
__nm_Tstrata_types_Result_b0cdcc13::C1(__f0) => {
let mut v_325: Arc<String>;
let mut t_326: Arc<String>;
let mut t_327: Tstd_Tuple2_c93ae201;
v_325 = __f0;
t_326 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kfd9dfce8();
t_327 = Tstd_Tuple2_c93ae201 { f_0: t_326, f_1: v_325 };
r_328 = { let mut __t = x_322; let __v = t_327; __nm_push("strata.kernel.json.de.types.ObjectTypeDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_329 = r_328;
return r_329;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o27(mut v_331: Tstrata_types_Result_ea449559, mut x_330: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_336: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_337: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_331;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ea449559::C0(__f0) => {
r_336 = x_330;
}
__nm_Tstrata_types_Result_ea449559::C1(__f0) => {
let mut v_333: Arc<String>;
let mut t_334: Arc<String>;
let mut t_335: Tstd_Tuple2_c93ae201;
v_333 = __f0;
t_334 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k94b79054();
t_335 = Tstd_Tuple2_c93ae201 { f_0: t_334, f_1: v_333 };
r_336 = { let mut __t = x_330; let __v = t_335; __nm_push("strata.kernel.json.de.types.ObjectTypeDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_337 = r_336;
return r_337;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o28(mut t_341: Tstd_Tuple2_c93ae201, mut v_345: Tstd_Tuple2_c93ae201, mut t_340: Tstd_Option_28373926) -> Tstd_Option_28373926 {
let mut t_346: u8;
let mut r_347: Tstd_Option_28373926;
let mut r_348: Tstd_Option_28373926;
t_346 = __nm_slt(&*{t_341.f_0.clone()}, &*{v_345.f_0});
if (t_346) != 0 {
r_347 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_341)) };
} else {
r_347 = t_340;
}
r_348 = r_347;
return r_348;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o3(mut x_8: Big, mut v_7: Arc<Vec<Tstrata_types_Json>>, mut v_16: Tstrata_types_ObjectTypeId, mut v_24: Arc<String>, mut v_36: Tstd_Map_32c06dab) -> Tstrata_types_Result_e536e12a {
let mut t_37: Big;
let mut t_38: u8;
let mut r_46: Tstrata_types_Result_de5dc58e;
let mut x_47: Tstrata_types_Result_de5dc58e;
let mut r_143: Tstrata_types_Result_e536e12a;
let mut r_145: Tstrata_types_Result_e536e12a;
t_37 = Big::S(3i64);
t_38 = __nm_blt(t_37, x_8.clone());
if (t_38) != 0 {
let mut t_39: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>;
let mut t_40: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_0b3adb3f>;
let mut t_41: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_0b3adb3f>;
let mut t_42: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_aa535bda>;
let mut t_43: Big;
let mut t_44: Big;
let mut t_45: Tstrata_types_Json;
t_39 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_40 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_0b3adb3f { k_strata_kernel_json_de_types_ConstraintId_3c4020f7(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_0b3adb3f>) };
t_41 = k_strata_kernel_json_de_key_535794a0(t_40);
t_42 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_aa535bda { k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_aa535bda>) };
t_43 = Big::S(3i64);
t_44 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_43.clone(), Big::S(0i64))) | (__nm_ble(t_44, t_43.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ObjectTypeDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_45 = v_7[__nm_ix(((__nm_btos(t_43)) as u64))].clone();
r_46 = k_strata_kernel_json_de_map_17919535_u(t_39, t_41, t_42, t_45);
} else {
r_46 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k1e54398e();
}
x_47 = r_46;
{ let __nm_s = x_47;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_de5dc58e::C0(__f0) => {
let mut v_48: Tstd_Map_59763ed2;
v_48 = __f0;
r_143 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o4(x_8, v_7, v_16, v_24, v_36, v_48);
}
__nm_Tstrata_types_Result_de5dc58e::C1(__f0) => {
let mut v_142: Arc<String>;
v_142 = __f0;
r_143 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(v_142)) };
}
_ => {
__nm_trap();
}
}
}
r_145 = r_143;
return r_145;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o4(mut x_8: Big, mut v_7: Arc<Vec<Tstrata_types_Json>>, mut v_16: Tstrata_types_ObjectTypeId, mut v_24: Arc<String>, mut v_36: Tstd_Map_32c06dab, mut v_48: Tstd_Map_59763ed2) -> Tstrata_types_Result_e536e12a {
let mut t_49: Big;
let mut t_50: u8;
let mut r_55: Tstrata_types_Result_a483b3ec;
let mut x_56: Tstrata_types_Result_a483b3ec;
let mut r_141: Tstrata_types_Result_e536e12a;
let mut r_143: Tstrata_types_Result_e536e12a;
t_49 = Big::S(4i64);
t_50 = __nm_blt(t_49, x_8.clone());
if (t_50) != 0 {
let mut t_51: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fdc6c61e>;
let mut t_52: Big;
let mut t_53: Big;
let mut t_54: Tstrata_types_Json;
t_51 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fdc6c61e { k_strata_kernel_json_de_types_RetentionRul_ab04170a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fdc6c61e>) };
t_52 = Big::S(4i64);
t_53 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_52.clone(), Big::S(0i64))) | (__nm_ble(t_53, t_52.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ObjectTypeDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_54 = v_7[__nm_ix(((__nm_btos(t_52)) as u64))].clone();
r_55 = k_strata_kernel_json_de_option_93727324_u(t_51, t_54);
} else {
r_55 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k14430a48();
}
x_56 = r_55;
{ let __nm_s = x_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a483b3ec::C0(__f0) => {
let mut v_57: Tstd_Option_477ee66a;
v_57 = __f0;
r_141 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o5(x_8, v_7, v_16, v_24, v_36, v_48, v_57);
}
__nm_Tstrata_types_Result_a483b3ec::C1(__f0) => {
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

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o5(mut x_8: Big, mut v_7: Arc<Vec<Tstrata_types_Json>>, mut v_16: Tstrata_types_ObjectTypeId, mut v_24: Arc<String>, mut v_36: Tstd_Map_32c06dab, mut v_48: Tstd_Map_59763ed2, mut v_57: Tstd_Option_477ee66a) -> Tstrata_types_Result_e536e12a {
let mut t_58: Big;
let mut t_59: u8;
let mut r_64: Tstrata_types_Result_af4f4cf7;
let mut x_65: Tstrata_types_Result_af4f4cf7;
let mut r_139: Tstrata_types_Result_e536e12a;
let mut r_141: Tstrata_types_Result_e536e12a;
t_58 = Big::S(5i64);
t_59 = __nm_blt(t_58, x_8.clone());
if (t_59) != 0 {
let mut t_60: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_adbf4d23>;
let mut t_61: Big;
let mut t_62: Big;
let mut t_63: Tstrata_types_Json;
t_60 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_adbf4d23 { k_strata_kernel_json_de_types_PublicationD_f9560b7c(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_adbf4d23>) };
t_61 = Big::S(5i64);
t_62 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_61.clone(), Big::S(0i64))) | (__nm_ble(t_62, t_61.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ObjectTypeDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_63 = v_7[__nm_ix(((__nm_btos(t_61)) as u64))].clone();
r_64 = k_strata_kernel_json_de_option_d97fc9b4_u(t_60, t_63);
} else {
r_64 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k676809c8();
}
x_65 = r_64;
{ let __nm_s = x_65;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af4f4cf7::C0(__f0) => {
let mut v_66: Tstd_Option_e79a6ca2;
let mut t_67: Big;
let mut t_68: u8;
let mut r_73: Tstrata_types_Result_af9d5fe1;
let mut x_74: Tstrata_types_Result_af9d5fe1;
let mut r_137: Tstrata_types_Result_e536e12a;
v_66 = __f0;
t_67 = Big::S(6i64);
t_68 = __nm_blt(t_67, x_8.clone());
if (t_68) != 0 {
let mut t_69: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_70: Big;
let mut t_71: Big;
let mut t_72: Tstrata_types_Json;
t_69 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_70 = Big::S(6i64);
t_71 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_70.clone(), Big::S(0i64))) | (__nm_ble(t_71, t_70.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ObjectTypeDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_72 = v_7[__nm_ix(((__nm_btos(t_70)) as u64))].clone();
r_73 = k_strata_kernel_json_de_option_4b37a427_u(t_69, t_72);
} else {
r_73 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kce5b5d0a();
}
x_74 = r_73;
{ let __nm_s = x_74;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
let mut v_75: Tstd_Option_e67dac91;
let mut t_76: Big;
let mut t_77: u8;
let mut r_82: Tstrata_types_Result_af9d5fe1;
let mut x_83: Tstrata_types_Result_af9d5fe1;
let mut r_135: Tstrata_types_Result_e536e12a;
v_75 = __f0;
t_76 = Big::S(7i64);
t_77 = __nm_blt(t_76, x_8.clone());
if (t_77) != 0 {
let mut t_78: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_79: Big;
let mut t_80: Big;
let mut t_81: Tstrata_types_Json;
t_78 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_79 = Big::S(7i64);
t_80 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_79.clone(), Big::S(0i64))) | (__nm_ble(t_80, t_79.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ObjectTypeDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_81 = v_7[__nm_ix(((__nm_btos(t_79)) as u64))].clone();
r_82 = k_strata_kernel_json_de_option_4b37a427_u(t_78, t_81);
} else {
r_82 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kce5b5d0a();
}
x_83 = r_82;
{ let __nm_s = x_83;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
let mut v_84: Tstd_Option_e67dac91;
let mut t_85: Big;
let mut t_86: u8;
let mut r_97: Tstrata_types_Result_6cc3b16c;
let mut x_98: Tstrata_types_Result_6cc3b16c;
let mut r_133: Tstrata_types_Result_e536e12a;
v_84 = __f0;
t_85 = Big::S(8i64);
t_86 = __nm_blt(t_85, x_8.clone());
if (t_86) != 0 {
let mut t_87: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>;
let mut t_88: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_0b3adb3f>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_73085862>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_2e8e7d00>>>;
let mut t_89: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_0b3adb3f>;
let mut t_90: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_0b3adb3f>;
let mut t_91: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_73085862>) -> Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_2e8e7d00>>;
let mut t_92: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_73085862>;
let mut t_93: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_2e8e7d00>;
let mut t_94: Big;
let mut t_95: Big;
let mut t_96: Tstrata_types_Json;
t_87 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_88 = k_strata_kernel_json_de_map_d59d9a25(t_87);
t_89 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_0b3adb3f { k_strata_kernel_json_de_types_ConstraintId_3c4020f7(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_0b3adb3f>) };
t_90 = k_strata_kernel_json_de_key_535794a0(t_89);
t_91 = (&*(t_88))(t_90);
t_92 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_73085862 { k_strata_kernel_json_de_types_UniqueDef_8dfeedbf(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_73085862>) };
t_93 = (&*(t_91))(t_92);
t_94 = Big::S(8i64);
t_95 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_94.clone(), Big::S(0i64))) | (__nm_ble(t_95, t_94.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ObjectTypeDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_96 = v_7[__nm_ix(((__nm_btos(t_94)) as u64))].clone();
r_97 = k_strata_kernel_json_de_option_d6966209_u(t_93, t_96);
} else {
r_97 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k0e6c5f12();
}
x_98 = r_97;
{ let __nm_s = x_98;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6cc3b16c::C0(__f0) => {
let mut v_99: Tstd_Option_c9be13ba;
let mut t_100: Big;
let mut t_101: u8;
let mut r_107: Tstrata_types_Result_b0cdcc13;
let mut x_108: Tstrata_types_Result_b0cdcc13;
let mut r_131: Tstrata_types_Result_e536e12a;
v_99 = __f0;
t_100 = Big::S(9i64);
t_101 = __nm_blt(t_100, x_8.clone());
if (t_101) != 0 {
let mut t_102: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_103: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_45087c4d>;
let mut t_104: Big;
let mut t_105: Big;
let mut t_106: Tstrata_types_Json;
t_102 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_103 = k_strata_kernel_json_de_array_3951d5c8(t_102);
t_104 = Big::S(9i64);
t_105 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_104.clone(), Big::S(0i64))) | (__nm_ble(t_105, t_104.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ObjectTypeDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_106 = v_7[__nm_ix(((__nm_btos(t_104)) as u64))].clone();
r_107 = k_strata_kernel_json_de_option_e28a71b2_u(t_103, t_106);
} else {
r_107 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k273dd4e3();
}
x_108 = r_107;
{ let __nm_s = x_108;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b0cdcc13::C0(__f0) => {
let mut v_109: Tstd_Option_a1c65d1b;
let mut t_110: Big;
let mut t_111: u8;
let mut r_116: Tstrata_types_Result_ea449559;
let mut x_117: Tstrata_types_Result_ea449559;
let mut r_129: Tstrata_types_Result_e536e12a;
v_109 = __f0;
t_110 = Big::S(10i64);
t_111 = __nm_blt(t_110, x_8.clone());
if (t_111) != 0 {
let mut t_112: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f41683d1>;
let mut t_113: Big;
let mut t_114: Big;
let mut t_115: Tstrata_types_Json;
t_112 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_f41683d1 { k_strata_kernel_json_de_bool_96e37f39(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_f41683d1>) };
t_113 = Big::S(10i64);
t_114 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_113.clone(), Big::S(0i64))) | (__nm_ble(t_114, t_113.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.ObjectTypeDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_115 = {v_7}[__nm_ix(((__nm_btos(t_113)) as u64))].clone();
r_116 = k_strata_kernel_json_de_option_7fa39452_u(t_112, t_115);
} else {
r_116 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kc812eb32();
}
x_117 = r_116;
{ let __nm_s = x_117;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ea449559::C0(__f0) => {
let mut v_118: Tstd_Option_eb5e3c8e;
let mut t_119: Big;
let mut t_120: u8;
let mut r_127: Tstrata_types_Result_e536e12a;
v_118 = __f0;
t_119 = Big::S(11i64);
t_120 = __nm_blt(t_119, x_8.clone());
if (t_120) != 0 {
let mut t_121: Arc<String>;
let mut t_122: Arc<String>;
let mut t_123: Arc<String>;
let mut t_124: Arc<String>;
let mut t_125: Arc<String>;
t_121 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kdeca804c();
t_122 = __nm_bdec(x_8);
t_123 = __nm_cat(t_121, &*{t_122});
t_124 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k92bd23a7();
t_125 = __nm_cat(t_123, &*{t_124});
r_127 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(t_125)) };
} else {
let mut t_126: Tstrata_types_ObjectTypeDef;
t_126 = Tstrata_types_ObjectTypeDef { f_0: v_16, f_1: v_24, f_2: v_36, f_3: v_48, f_4: v_57, f_5: v_66, f_6: v_75, f_7: v_84, f_8: v_99, f_9: v_109, f_10: v_118 };
r_127 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C0(t_126)) };
}
r_129 = r_127;
}
__nm_Tstrata_types_Result_ea449559::C1(__f0) => {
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
__nm_Tstrata_types_Result_b0cdcc13::C1(__f0) => {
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
__nm_Tstrata_types_Result_6cc3b16c::C1(__f0) => {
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
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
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
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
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
}
__nm_Tstrata_types_Result_af4f4cf7::C1(__f0) => {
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

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o6(mut v_150: Tstd_Map_3e2222ea) -> Tstrata_types_Result_e536e12a {
let mut t_151: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_152: Arc<String>;
let mut t_153: Tstd_Option_3ee93bd4;
let mut r_156: Tstd_Option_6287af5a;
let mut x_157: Tstd_Option_6287af5a;
let mut t_158: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_159: Arc<String>;
let mut t_160: Tstd_Option_3ee93bd4;
let mut r_163: Tstd_Option_f2e77094;
let mut x_164: Tstd_Option_f2e77094;
let mut t_165: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_166: Arc<String>;
let mut t_167: Tstd_Option_3ee93bd4;
let mut r_174: Tstd_Option_b41e97d4;
let mut x_175: Tstd_Option_b41e97d4;
let mut t_176: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_177: Arc<String>;
let mut t_178: Tstd_Option_3ee93bd4;
let mut r_185: Tstd_Option_efe53ae5;
let mut x_186: Tstd_Option_efe53ae5;
let mut t_187: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_188: Arc<String>;
let mut t_189: Tstd_Option_3ee93bd4;
let mut r_193: Tstd_Option_594e27df;
let mut x_194: Tstd_Option_594e27df;
let mut t_195: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_196: Arc<String>;
let mut t_197: Tstd_Option_3ee93bd4;
let mut r_201: Tstd_Option_3db387e1;
let mut x_202: Tstd_Option_3db387e1;
let mut t_203: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_204: Arc<String>;
let mut t_205: Tstd_Option_3ee93bd4;
let mut r_209: Tstd_Option_cd06b2a2;
let mut x_210: Tstd_Option_cd06b2a2;
let mut t_211: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_212: Arc<String>;
let mut t_213: Tstd_Option_3ee93bd4;
let mut r_217: Tstd_Option_cd06b2a2;
let mut x_218: Tstd_Option_cd06b2a2;
let mut t_219: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_220: Arc<String>;
let mut t_221: Tstd_Option_3ee93bd4;
let mut r_231: Tstd_Option_74cdfe84;
let mut x_232: Tstd_Option_74cdfe84;
let mut t_233: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_234: Arc<String>;
let mut t_235: Tstd_Option_3ee93bd4;
let mut r_240: Tstd_Option_bc173aa9;
let mut x_241: Tstd_Option_bc173aa9;
let mut t_242: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_243: Arc<String>;
let mut t_244: Tstd_Option_3ee93bd4;
let mut r_248: Tstd_Option_08822b34;
let mut x_249: Tstd_Option_08822b34;
let mut x_250: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_257: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_258: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_265: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_266: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_273: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_274: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_281: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_282: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_289: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_290: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_297: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_298: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_305: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_306: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_313: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_314: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_321: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_322: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_329: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_330: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_337: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_338: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_339: Tstd_Option_28373926;
let mut t_340: Tstd_Option_28373926;
let mut t_342: u64;
let mut t_343: u64;
let mut r_406: Tstrata_types_Result_e536e12a;
let mut r_407: Tstrata_types_Result_e536e12a;
t_151 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_152 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kf058bf66();
t_153 = k_std_map_get_a108ffd7_u(t_151, v_150.clone(), t_152);
{ let __nm_s = t_153;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_156 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k632ee778();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_154: Tstrata_types_Json;
let mut t_155: Tstrata_types_Result_b458f903;
v_154 = __f0;
t_155 = k_strata_kernel_json_de_types_ObjectTypeId_8f337c83(v_154);
r_156 = Tstd_Option_6287af5a { v: Arc::new(__nm_Tstd_Option_6287af5a::C1(t_155)) };
}
_ => {
__nm_trap();
}
}
}
x_157 = r_156;
t_158 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_159 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kbea81803();
t_160 = k_std_map_get_a108ffd7_u(t_158, v_150.clone(), t_159);
{ let __nm_s = t_160;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_163 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kdddad97d();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_161: Tstrata_types_Json;
let mut t_162: Tstrata_types_Result_bf59562b;
v_161 = __f0;
t_162 = k_strata_kernel_json_de_str_172dcb3a(v_161);
r_163 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_162)) };
}
_ => {
__nm_trap();
}
}
}
x_164 = r_163;
t_165 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_166 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k58a6e618();
t_167 = k_std_map_get_a108ffd7_u(t_165, v_150.clone(), t_166);
{ let __nm_s = t_167;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_174 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k05a65311();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_168: Tstrata_types_Json;
v_168 = __f0;
r_174 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o8(v_168);
}
_ => {
__nm_trap();
}
}
}
x_175 = r_174;
t_176 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_177 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k99ac9f13();
t_178 = k_std_map_get_a108ffd7_u(t_176, v_150.clone(), t_177);
{ let __nm_s = t_178;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_185 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k291eeea0();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_179: Tstrata_types_Json;
v_179 = __f0;
r_185 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o9(v_179);
}
_ => {
__nm_trap();
}
}
}
x_186 = r_185;
t_187 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_188 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k9e5e678f();
t_189 = k_std_map_get_a108ffd7_u(t_187, v_150.clone(), t_188);
{ let __nm_s = t_189;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_193 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kf0608c42();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_190: Tstrata_types_Json;
v_190 = __f0;
r_193 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o10(v_190);
}
_ => {
__nm_trap();
}
}
}
x_194 = r_193;
t_195 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_196 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k7e7f8753();
t_197 = k_std_map_get_a108ffd7_u(t_195, v_150.clone(), t_196);
{ let __nm_s = t_197;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_201 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k2579978d();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_198: Tstrata_types_Json;
v_198 = __f0;
r_201 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o11(v_198);
}
_ => {
__nm_trap();
}
}
}
x_202 = r_201;
t_203 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_204 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k182e0647();
t_205 = k_std_map_get_a108ffd7_u(t_203, v_150.clone(), t_204);
{ let __nm_s = t_205;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_209 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k668f0d32();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_206: Tstrata_types_Json;
v_206 = __f0;
r_209 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o12(v_206);
}
_ => {
__nm_trap();
}
}
}
x_210 = r_209;
t_211 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_212 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k69467f3d();
t_213 = k_std_map_get_a108ffd7_u(t_211, v_150.clone(), t_212);
{ let __nm_s = t_213;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_217 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k668f0d32();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_214: Tstrata_types_Json;
v_214 = __f0;
r_217 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o13(v_214);
}
_ => {
__nm_trap();
}
}
}
x_218 = r_217;
t_219 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_220 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k209d5c85();
t_221 = k_std_map_get_a108ffd7_u(t_219, v_150.clone(), t_220);
{ let __nm_s = t_221;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_231 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k62439746();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_222: Tstrata_types_Json;
v_222 = __f0;
r_231 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o14(v_222);
}
_ => {
__nm_trap();
}
}
}
x_232 = r_231;
t_233 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_234 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kfd9dfce8();
t_235 = k_std_map_get_a108ffd7_u(t_233, v_150.clone(), t_234);
{ let __nm_s = t_235;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_240 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k156ac531();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_236: Tstrata_types_Json;
v_236 = __f0;
r_240 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o15(v_236);
}
_ => {
__nm_trap();
}
}
}
x_241 = r_240;
t_242 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_243 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k94b79054();
t_244 = k_std_map_get_a108ffd7_u(t_242, v_150, t_243);
{ let __nm_s = t_244;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_248 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kfde36255();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_245: Tstrata_types_Json;
v_245 = __f0;
r_248 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o16(v_245);
}
_ => {
__nm_trap();
}
}
}
x_249 = r_248;
x_250 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k15d56161();
{ let __nm_s = x_157.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6287af5a::C0 => {
r_257 = x_250;
}
__nm_Tstd_Option_6287af5a::C1(__f0) => {
let mut v_251: Tstrata_types_Result_b458f903;
v_251 = __f0.clone();
r_257 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o17(v_251, x_250);
}
_ => {
__nm_trap();
}
}
}
x_258 = r_257;
{ let __nm_s = x_164.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_265 = x_258;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_259: Tstrata_types_Result_bf59562b;
v_259 = __f0.clone();
r_265 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o18(v_259, x_258);
}
_ => {
__nm_trap();
}
}
}
x_266 = r_265;
{ let __nm_s = x_175.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b41e97d4::C0 => {
r_273 = x_266;
}
__nm_Tstd_Option_b41e97d4::C1(__f0) => {
let mut v_267: Tstrata_types_Result_25655588;
v_267 = __f0.clone();
r_273 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o19(v_267, x_266);
}
_ => {
__nm_trap();
}
}
}
x_274 = r_273;
{ let __nm_s = x_186.clone();
match &*__nm_s.v {
__nm_Tstd_Option_efe53ae5::C0 => {
r_281 = x_274;
}
__nm_Tstd_Option_efe53ae5::C1(__f0) => {
let mut v_275: Tstrata_types_Result_de5dc58e;
v_275 = __f0.clone();
r_281 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o20(v_275, x_274);
}
_ => {
__nm_trap();
}
}
}
x_282 = r_281;
{ let __nm_s = x_194.clone();
match &*__nm_s.v {
__nm_Tstd_Option_594e27df::C0 => {
r_289 = x_282;
}
__nm_Tstd_Option_594e27df::C1(__f0) => {
let mut v_283: Tstrata_types_Result_a483b3ec;
v_283 = __f0.clone();
r_289 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o21(v_283, x_282);
}
_ => {
__nm_trap();
}
}
}
x_290 = r_289;
{ let __nm_s = x_202.clone();
match &*__nm_s.v {
__nm_Tstd_Option_3db387e1::C0 => {
r_297 = x_290;
}
__nm_Tstd_Option_3db387e1::C1(__f0) => {
let mut v_291: Tstrata_types_Result_af4f4cf7;
v_291 = __f0.clone();
r_297 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o22(v_291, x_290);
}
_ => {
__nm_trap();
}
}
}
x_298 = r_297;
{ let __nm_s = x_210.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cd06b2a2::C0 => {
r_305 = x_298;
}
__nm_Tstd_Option_cd06b2a2::C1(__f0) => {
let mut v_299: Tstrata_types_Result_af9d5fe1;
v_299 = __f0.clone();
r_305 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o23(v_299, x_298);
}
_ => {
__nm_trap();
}
}
}
x_306 = r_305;
{ let __nm_s = x_218.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cd06b2a2::C0 => {
r_313 = x_306;
}
__nm_Tstd_Option_cd06b2a2::C1(__f0) => {
let mut v_307: Tstrata_types_Result_af9d5fe1;
v_307 = __f0.clone();
r_313 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o24(v_307, x_306);
}
_ => {
__nm_trap();
}
}
}
x_314 = r_313;
{ let __nm_s = x_232.clone();
match &*__nm_s.v {
__nm_Tstd_Option_74cdfe84::C0 => {
r_321 = x_314;
}
__nm_Tstd_Option_74cdfe84::C1(__f0) => {
let mut v_315: Tstrata_types_Result_6cc3b16c;
v_315 = __f0.clone();
r_321 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o25(v_315, x_314);
}
_ => {
__nm_trap();
}
}
}
x_322 = r_321;
{ let __nm_s = x_241.clone();
match &*__nm_s.v {
__nm_Tstd_Option_bc173aa9::C0 => {
r_329 = x_322;
}
__nm_Tstd_Option_bc173aa9::C1(__f0) => {
let mut v_323: Tstrata_types_Result_b0cdcc13;
v_323 = __f0.clone();
r_329 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o26(v_323, x_322);
}
_ => {
__nm_trap();
}
}
}
x_330 = r_329;
{ let __nm_s = x_249.clone();
match &*__nm_s.v {
__nm_Tstd_Option_08822b34::C0 => {
r_337 = x_330;
}
__nm_Tstd_Option_08822b34::C1(__f0) => {
let mut v_331: Tstrata_types_Result_ea449559;
v_331 = __f0.clone();
r_337 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o27(v_331, x_330);
}
_ => {
__nm_trap();
}
}
}
x_338 = r_337;
t_339 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k52a73d50();
t_340 = t_339;
t_342 = 0u64;
t_343 = (x_338.len() as u64);
'l_L_344: loop {
__nm_tick("strata.kernel.json.de.types.ObjectTypeDef");
let mut t_341: Tstd_Tuple2_c93ae201;
let mut r_348: Tstd_Option_28373926;
if ((((t_342) >= (t_343)) as u8)) != 0 {
break 'l_L_344;
} else {
}
t_341 = x_338[__nm_ix(t_342)].clone();
{ let __nm_s = t_340.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_348 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_341)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_345: Tstd_Tuple2_c93ae201;
v_345 = __f0.clone();
r_348 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o28(t_341, v_345, t_340);
}
_ => {
__nm_trap();
}
}
}
t_340 = r_348;
t_342 = (t_342).wrapping_add(1u64);
}
{ let __nm_s = t_340;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
r_406 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o7(x_157, x_164, x_175, x_186, x_194, x_202, x_210, x_218, x_232, x_241, x_249);
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_405: Tstd_Tuple2_c93ae201;
v_405 = __f0;
r_406 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(v_405.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_407 = r_406;
return r_407;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o7(mut x_157: Tstd_Option_6287af5a, mut x_164: Tstd_Option_f2e77094, mut x_175: Tstd_Option_b41e97d4, mut x_186: Tstd_Option_efe53ae5, mut x_194: Tstd_Option_594e27df, mut x_202: Tstd_Option_3db387e1, mut x_210: Tstd_Option_cd06b2a2, mut x_218: Tstd_Option_cd06b2a2, mut x_232: Tstd_Option_74cdfe84, mut x_241: Tstd_Option_bc173aa9, mut x_249: Tstd_Option_08822b34) -> Tstrata_types_Result_e536e12a {
let mut r_350: Tstrata_types_Result_b458f903;
let mut r_404: Tstrata_types_Result_e536e12a;
let mut r_406: Tstrata_types_Result_e536e12a;
{ let __nm_s = x_157;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6287af5a::C0 => {
r_350 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k61fbd9ea();
}
__nm_Tstd_Option_6287af5a::C1(__f0) => {
let mut v_349: Tstrata_types_Result_b458f903;
v_349 = __f0;
r_350 = v_349;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_350;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
let mut v_351: Tstrata_types_ObjectTypeId;
let mut r_353: Tstrata_types_Result_bf59562b;
let mut r_402: Tstrata_types_Result_e536e12a;
v_351 = __f0;
{ let __nm_s = x_164;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_353 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k5dd09834();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_352: Tstrata_types_Result_bf59562b;
v_352 = __f0;
r_353 = v_352;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_353;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_354: Arc<String>;
let mut r_356: Tstrata_types_Result_25655588;
let mut r_400: Tstrata_types_Result_e536e12a;
v_354 = __f0;
{ let __nm_s = x_175;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b41e97d4::C0 => {
r_356 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kf347c4ce();
}
__nm_Tstd_Option_b41e97d4::C1(__f0) => {
let mut v_355: Tstrata_types_Result_25655588;
v_355 = __f0;
r_356 = v_355;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_356;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_25655588::C0(__f0) => {
let mut v_357: Tstd_Map_32c06dab;
let mut r_359: Tstrata_types_Result_de5dc58e;
let mut r_398: Tstrata_types_Result_e536e12a;
v_357 = __f0;
{ let __nm_s = x_186;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_efe53ae5::C0 => {
r_359 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_ka1f6bef1();
}
__nm_Tstd_Option_efe53ae5::C1(__f0) => {
let mut v_358: Tstrata_types_Result_de5dc58e;
v_358 = __f0;
r_359 = v_358;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_359;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_de5dc58e::C0(__f0) => {
let mut v_360: Tstd_Map_59763ed2;
let mut r_362: Tstrata_types_Result_a483b3ec;
let mut r_396: Tstrata_types_Result_e536e12a;
v_360 = __f0;
{ let __nm_s = x_194;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_594e27df::C0 => {
r_362 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k14430a48();
}
__nm_Tstd_Option_594e27df::C1(__f0) => {
let mut v_361: Tstrata_types_Result_a483b3ec;
v_361 = __f0;
r_362 = v_361;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_362;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a483b3ec::C0(__f0) => {
let mut v_363: Tstd_Option_477ee66a;
let mut r_365: Tstrata_types_Result_af4f4cf7;
let mut r_394: Tstrata_types_Result_e536e12a;
v_363 = __f0;
{ let __nm_s = x_202;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3db387e1::C0 => {
r_365 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k676809c8();
}
__nm_Tstd_Option_3db387e1::C1(__f0) => {
let mut v_364: Tstrata_types_Result_af4f4cf7;
v_364 = __f0;
r_365 = v_364;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_365;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af4f4cf7::C0(__f0) => {
let mut v_366: Tstd_Option_e79a6ca2;
let mut r_368: Tstrata_types_Result_af9d5fe1;
let mut r_392: Tstrata_types_Result_e536e12a;
v_366 = __f0;
{ let __nm_s = x_210;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cd06b2a2::C0 => {
r_368 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kce5b5d0a();
}
__nm_Tstd_Option_cd06b2a2::C1(__f0) => {
let mut v_367: Tstrata_types_Result_af9d5fe1;
v_367 = __f0;
r_368 = v_367;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_368;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
let mut v_369: Tstd_Option_e67dac91;
let mut r_371: Tstrata_types_Result_af9d5fe1;
let mut r_390: Tstrata_types_Result_e536e12a;
v_369 = __f0;
{ let __nm_s = x_218;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cd06b2a2::C0 => {
r_371 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kce5b5d0a();
}
__nm_Tstd_Option_cd06b2a2::C1(__f0) => {
let mut v_370: Tstrata_types_Result_af9d5fe1;
v_370 = __f0;
r_371 = v_370;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_371;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
let mut v_372: Tstd_Option_e67dac91;
let mut r_374: Tstrata_types_Result_6cc3b16c;
let mut r_388: Tstrata_types_Result_e536e12a;
v_372 = __f0;
{ let __nm_s = x_232;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_74cdfe84::C0 => {
r_374 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k0e6c5f12();
}
__nm_Tstd_Option_74cdfe84::C1(__f0) => {
let mut v_373: Tstrata_types_Result_6cc3b16c;
v_373 = __f0;
r_374 = v_373;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_374;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6cc3b16c::C0(__f0) => {
let mut v_375: Tstd_Option_c9be13ba;
let mut r_377: Tstrata_types_Result_b0cdcc13;
let mut r_386: Tstrata_types_Result_e536e12a;
v_375 = __f0;
{ let __nm_s = x_241;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_bc173aa9::C0 => {
r_377 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_k273dd4e3();
}
__nm_Tstd_Option_bc173aa9::C1(__f0) => {
let mut v_376: Tstrata_types_Result_b0cdcc13;
v_376 = __f0;
r_377 = v_376;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_377;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b0cdcc13::C0(__f0) => {
let mut v_378: Tstd_Option_a1c65d1b;
let mut r_380: Tstrata_types_Result_ea449559;
let mut r_384: Tstrata_types_Result_e536e12a;
v_378 = __f0;
{ let __nm_s = x_249;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_08822b34::C0 => {
r_380 = k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_kc812eb32();
}
__nm_Tstd_Option_08822b34::C1(__f0) => {
let mut v_379: Tstrata_types_Result_ea449559;
v_379 = __f0;
r_380 = v_379;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_380;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ea449559::C0(__f0) => {
let mut v_381: Tstd_Option_eb5e3c8e;
let mut t_382: Tstrata_types_ObjectTypeDef;
v_381 = __f0;
t_382 = Tstrata_types_ObjectTypeDef { f_0: v_351, f_1: v_354, f_2: v_357, f_3: v_360, f_4: v_363, f_5: v_366, f_6: v_369, f_7: v_372, f_8: v_375, f_9: v_378, f_10: v_381 };
r_384 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C0(t_382)) };
}
__nm_Tstrata_types_Result_ea449559::C1(__f0) => {
let mut v_383: Arc<String>;
v_383 = __f0;
r_384 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(v_383)) };
}
_ => {
__nm_trap();
}
}
}
r_386 = r_384;
}
__nm_Tstrata_types_Result_b0cdcc13::C1(__f0) => {
let mut v_385: Arc<String>;
v_385 = __f0;
r_386 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(v_385)) };
}
_ => {
__nm_trap();
}
}
}
r_388 = r_386;
}
__nm_Tstrata_types_Result_6cc3b16c::C1(__f0) => {
let mut v_387: Arc<String>;
v_387 = __f0;
r_388 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(v_387)) };
}
_ => {
__nm_trap();
}
}
}
r_390 = r_388;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_389: Arc<String>;
v_389 = __f0;
r_390 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(v_389)) };
}
_ => {
__nm_trap();
}
}
}
r_392 = r_390;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_391: Arc<String>;
v_391 = __f0;
r_392 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(v_391)) };
}
_ => {
__nm_trap();
}
}
}
r_394 = r_392;
}
__nm_Tstrata_types_Result_af4f4cf7::C1(__f0) => {
let mut v_393: Arc<String>;
v_393 = __f0;
r_394 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(v_393)) };
}
_ => {
__nm_trap();
}
}
}
r_396 = r_394;
}
__nm_Tstrata_types_Result_a483b3ec::C1(__f0) => {
let mut v_395: Arc<String>;
v_395 = __f0;
r_396 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(v_395)) };
}
_ => {
__nm_trap();
}
}
}
r_398 = r_396;
}
__nm_Tstrata_types_Result_de5dc58e::C1(__f0) => {
let mut v_397: Arc<String>;
v_397 = __f0;
r_398 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(v_397)) };
}
_ => {
__nm_trap();
}
}
}
r_400 = r_398;
}
__nm_Tstrata_types_Result_25655588::C1(__f0) => {
let mut v_399: Arc<String>;
v_399 = __f0;
r_400 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(v_399)) };
}
_ => {
__nm_trap();
}
}
}
r_402 = r_400;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_401: Arc<String>;
v_401 = __f0;
r_402 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(v_401)) };
}
_ => {
__nm_trap();
}
}
}
r_404 = r_402;
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_403: Arc<String>;
v_403 = __f0;
r_404 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(v_403)) };
}
_ => {
__nm_trap();
}
}
}
r_406 = r_404;
return r_406;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o8(mut v_168: Tstrata_types_Json) -> Tstd_Option_b41e97d4 {
let mut t_169: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_170: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_171: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_fda84735>;
let mut t_172: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_b40d4cc9>;
let mut t_173: Tstrata_types_Result_25655588;
let mut r_174: Tstd_Option_b41e97d4;
t_169 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_170 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_171 = k_strata_kernel_json_de_key_10c22a05(t_170);
t_172 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_b40d4cc9 { k_strata_kernel_json_de_types_FieldDef_b629df55(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_b40d4cc9>) };
t_173 = k_strata_kernel_json_de_map_87a22831_u(t_169, t_171, t_172, v_168);
r_174 = Tstd_Option_b41e97d4 { v: Arc::new(__nm_Tstd_Option_b41e97d4::C1(t_173)) };
return r_174;
}

pub fn k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2_o9(mut v_179: Tstrata_types_Json) -> Tstd_Option_efe53ae5 {
let mut t_180: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>;
let mut t_181: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_0b3adb3f>;
let mut t_182: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_0b3adb3f>;
let mut t_183: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_aa535bda>;
let mut t_184: Tstrata_types_Result_de5dc58e;
let mut r_185: Tstd_Option_efe53ae5;
t_180 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_181 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_0b3adb3f { k_strata_kernel_json_de_types_ConstraintId_3c4020f7(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_0b3adb3f>) };
t_182 = k_strata_kernel_json_de_key_535794a0(t_181);
t_183 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_aa535bda { k_strata_kernel_json_de_types_ConstraintDe_fc2ebdec(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_aa535bda>) };
t_184 = k_strata_kernel_json_de_map_17919535_u(t_180, t_182, t_183, v_179);
r_185 = Tstd_Option_efe53ae5 { v: Arc::new(__nm_Tstd_Option_efe53ae5::C1(t_184)) };
return r_185;
}

pub fn k_strata_kernel_json_de_types_Permission_1770cb94(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_bc233240 {
let mut r_110: Tstrata_types_Result_bc233240;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_5: Arc<String>;
v_5 = __f0.clone();
r_110 = k_strata_kernel_json_de_types_Permission_1770cb94_o0(v_5);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_19: Tstd_Map_3e2222ea;
v_19 = __f0.clone();
r_110 = k_strata_kernel_json_de_types_Permission_1770cb94_o1(v_19);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_Permission_1770cb94_k4c15b7a7();
r_110 = k_strata_kernel_json_de_invalid_d44271b7_u(a0, t_0);
}
}
}
return r_110;
}

fn k_strata_kernel_json_de_types_Permission_1770cb94_k242ac789__nm_init() -> Tstd_Option_6287af5a {
return Tstd_Option_6287af5a { v: Arc::new(__nm_Tstd_Option_6287af5a::C0) };
}

pub fn k_strata_kernel_json_de_types_Permission_1770cb94_k242ac789() -> Tstd_Option_6287af5a { __nm_konst(5836872517017088959u64, "k_strata_kernel_json_de_types_Permission_1770cb94_k242ac789", k_strata_kernel_json_de_types_Permission_1770cb94_k242ac789__nm_init) }

fn k_strata_kernel_json_de_types_Permission_1770cb94_k257f83ba__nm_init() -> Arc<String> {
return Arc::new(String::from("Capability"));
}

pub fn k_strata_kernel_json_de_types_Permission_1770cb94_k257f83ba() -> Arc<String> { __nm_konst(14220320351386616980u64, "k_strata_kernel_json_de_types_Permission_1770cb94_k257f83ba", k_strata_kernel_json_de_types_Permission_1770cb94_k257f83ba__nm_init) }

fn k_strata_kernel_json_de_types_Permission_1770cb94_k38882d62__nm_init() -> Tstrata_types_Result_bc233240 {
return Tstrata_types_Result_bc233240 { v: Arc::new(__nm_Tstrata_types_Result_bc233240::C1(Arc::new(String::from("invalid value: map, expected map with a single key")))) };
}

pub fn k_strata_kernel_json_de_types_Permission_1770cb94_k38882d62() -> Tstrata_types_Result_bc233240 { __nm_konst(15114028677343211879u64, "k_strata_kernel_json_de_types_Permission_1770cb94_k38882d62", k_strata_kernel_json_de_types_Permission_1770cb94_k38882d62__nm_init) }

fn k_strata_kernel_json_de_types_Permission_1770cb94_k40d5741a__nm_init() -> Tstrata_types_Result_2a77e3f6 {
return Tstrata_types_Result_2a77e3f6 { v: Arc::new(__nm_Tstrata_types_Result_2a77e3f6::C1(Arc::new(String::from("missing field `actions`")))) };
}

pub fn k_strata_kernel_json_de_types_Permission_1770cb94_k40d5741a() -> Tstrata_types_Result_2a77e3f6 { __nm_konst(4209679605676986728u64, "k_strata_kernel_json_de_types_Permission_1770cb94_k40d5741a", k_strata_kernel_json_de_types_Permission_1770cb94_k40d5741a__nm_init) }

fn k_strata_kernel_json_de_types_Permission_1770cb94_k488c6844__nm_init() -> Arc<String> {
return Arc::new(String::from("`, expected `Capability` or `Object`"));
}

pub fn k_strata_kernel_json_de_types_Permission_1770cb94_k488c6844() -> Arc<String> { __nm_konst(5987841444366589665u64, "k_strata_kernel_json_de_types_Permission_1770cb94_k488c6844", k_strata_kernel_json_de_types_Permission_1770cb94_k488c6844__nm_init) }

fn k_strata_kernel_json_de_types_Permission_1770cb94_k4c15b7a7__nm_init() -> Arc<String> {
return Arc::new(String::from("string or map"));
}

pub fn k_strata_kernel_json_de_types_Permission_1770cb94_k4c15b7a7() -> Arc<String> { __nm_konst(9684475307104746634u64, "k_strata_kernel_json_de_types_Permission_1770cb94_k4c15b7a7", k_strata_kernel_json_de_types_Permission_1770cb94_k4c15b7a7__nm_init) }

fn k_strata_kernel_json_de_types_Permission_1770cb94_k61bf4727__nm_init() -> Tstrata_types_Result_b458f903 {
return Tstrata_types_Result_b458f903 { v: Arc::new(__nm_Tstrata_types_Result_b458f903::C1(Arc::new(String::from("missing field `object`")))) };
}

pub fn k_strata_kernel_json_de_types_Permission_1770cb94_k61bf4727() -> Tstrata_types_Result_b458f903 { __nm_konst(8707510616549128994u64, "k_strata_kernel_json_de_types_Permission_1770cb94_k61bf4727", k_strata_kernel_json_de_types_Permission_1770cb94_k61bf4727__nm_init) }

fn k_strata_kernel_json_de_types_Permission_1770cb94_k75b0fdfa__nm_init() -> Arc<String> {
return Arc::new(String::from("object"));
}

pub fn k_strata_kernel_json_de_types_Permission_1770cb94_k75b0fdfa() -> Arc<String> { __nm_konst(10398056839967706472u64, "k_strata_kernel_json_de_types_Permission_1770cb94_k75b0fdfa", k_strata_kernel_json_de_types_Permission_1770cb94_k75b0fdfa__nm_init) }

fn k_strata_kernel_json_de_types_Permission_1770cb94_k887d986b__nm_init() -> Arc<String> {
return Arc::new(String::from("Object"));
}

pub fn k_strata_kernel_json_de_types_Permission_1770cb94_k887d986b() -> Arc<String> { __nm_konst(7617057790877295688u64, "k_strata_kernel_json_de_types_Permission_1770cb94_k887d986b", k_strata_kernel_json_de_types_Permission_1770cb94_k887d986b__nm_init) }

fn k_strata_kernel_json_de_types_Permission_1770cb94_k902ae658__nm_init() -> Tstrata_types_Result_bc233240 {
return Tstrata_types_Result_bc233240 { v: Arc::new(__nm_Tstrata_types_Result_bc233240::C1(Arc::new(String::from("invalid type: unit variant, expected newtype variant")))) };
}

pub fn k_strata_kernel_json_de_types_Permission_1770cb94_k902ae658() -> Tstrata_types_Result_bc233240 { __nm_konst(12154158791885283353u64, "k_strata_kernel_json_de_types_Permission_1770cb94_k902ae658", k_strata_kernel_json_de_types_Permission_1770cb94_k902ae658__nm_init) }

fn k_strata_kernel_json_de_types_Permission_1770cb94_kaaf652e8__nm_init() -> Arc<String> {
return Arc::new(String::from("struct variant"));
}

pub fn k_strata_kernel_json_de_types_Permission_1770cb94_kaaf652e8() -> Arc<String> { __nm_konst(12975573001648686059u64, "k_strata_kernel_json_de_types_Permission_1770cb94_kaaf652e8", k_strata_kernel_json_de_types_Permission_1770cb94_kaaf652e8__nm_init) }

fn k_strata_kernel_json_de_types_Permission_1770cb94_kb0364e39__nm_init() -> Arc<String> {
return Arc::new(String::from("actions"));
}

pub fn k_strata_kernel_json_de_types_Permission_1770cb94_kb0364e39() -> Arc<String> { __nm_konst(12829260157417750595u64, "k_strata_kernel_json_de_types_Permission_1770cb94_kb0364e39", k_strata_kernel_json_de_types_Permission_1770cb94_kb0364e39__nm_init) }

fn k_strata_kernel_json_de_types_Permission_1770cb94_kbe789233__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_Permission_1770cb94_kbe789233() -> Tstd_Option_28373926 { __nm_konst(10164606078067223144u64, "k_strata_kernel_json_de_types_Permission_1770cb94_kbe789233", k_strata_kernel_json_de_types_Permission_1770cb94_kbe789233__nm_init) }

fn k_strata_kernel_json_de_types_Permission_1770cb94_kc0aea92c__nm_init() -> Tstd_Option_583c48b4 {
return Tstd_Option_583c48b4 { v: Arc::new(__nm_Tstd_Option_583c48b4::C0) };
}

pub fn k_strata_kernel_json_de_types_Permission_1770cb94_kc0aea92c() -> Tstd_Option_583c48b4 { __nm_konst(52759480666979978u64, "k_strata_kernel_json_de_types_Permission_1770cb94_kc0aea92c", k_strata_kernel_json_de_types_Permission_1770cb94_kc0aea92c__nm_init) }

fn k_strata_kernel_json_de_types_Permission_1770cb94_kc13319cd__nm_init() -> Tstrata_types_Result_bc233240 {
return Tstrata_types_Result_bc233240 { v: Arc::new(__nm_Tstrata_types_Result_bc233240::C1(Arc::new(String::from("invalid type: unit variant, expected struct variant")))) };
}

pub fn k_strata_kernel_json_de_types_Permission_1770cb94_kc13319cd() -> Tstrata_types_Result_bc233240 { __nm_konst(508331019798213740u64, "k_strata_kernel_json_de_types_Permission_1770cb94_kc13319cd", k_strata_kernel_json_de_types_Permission_1770cb94_kc13319cd__nm_init) }

fn k_strata_kernel_json_de_types_Permission_1770cb94_kd2f53478__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown variant `"));
}

pub fn k_strata_kernel_json_de_types_Permission_1770cb94_kd2f53478() -> Arc<String> { __nm_konst(11941890652732554173u64, "k_strata_kernel_json_de_types_Permission_1770cb94_kd2f53478", k_strata_kernel_json_de_types_Permission_1770cb94_kd2f53478__nm_init) }

fn k_strata_kernel_json_de_types_Permission_1770cb94_kf342f14c__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_Permission_1770cb94_kf342f14c() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(4633147905907130091u64, "k_strata_kernel_json_de_types_Permission_1770cb94_kf342f14c", k_strata_kernel_json_de_types_Permission_1770cb94_kf342f14c__nm_init) }

pub fn k_strata_kernel_json_de_types_Permission_1770cb94_o0(mut v_5: Arc<String>) -> Tstrata_types_Result_bc233240 {
let mut x_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: u8;
let mut r_16: Tstrata_types_Result_bc233240;
let mut r_110: Tstrata_types_Result_bc233240;
x_6 = v_5;
t_7 = k_strata_kernel_json_de_types_Permission_1770cb94_k257f83ba();
t_8 = __nm_seq(&*{x_6.clone()}, &*{t_7});
if (t_8) != 0 {
r_16 = k_strata_kernel_json_de_types_Permission_1770cb94_k902ae658();
} else {
let mut t_9: Arc<String>;
let mut t_10: u8;
let mut r_15: Tstrata_types_Result_bc233240;
t_9 = k_strata_kernel_json_de_types_Permission_1770cb94_k887d986b();
t_10 = __nm_seq(&*{x_6.clone()}, &*{t_9});
if (t_10) != 0 {
r_15 = k_strata_kernel_json_de_types_Permission_1770cb94_kc13319cd();
} else {
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
t_11 = k_strata_kernel_json_de_types_Permission_1770cb94_kd2f53478();
t_12 = __nm_cat(t_11, &*{x_6});
t_13 = k_strata_kernel_json_de_types_Permission_1770cb94_k488c6844();
t_14 = __nm_cat(t_12, &*{t_13});
r_15 = Tstrata_types_Result_bc233240 { v: Arc::new(__nm_Tstrata_types_Result_bc233240::C1(t_14)) };
}
r_16 = r_15;
}
r_110 = r_16;
return r_110;
}

pub fn k_strata_kernel_json_de_types_Permission_1770cb94_o1(mut v_19: Tstd_Map_3e2222ea) -> Tstrata_types_Result_bc233240 {
let mut t_20: Big;
let mut t_21: Big;
let mut t_22: u8;
let mut r_109: Tstrata_types_Result_bc233240;
let mut r_110: Tstrata_types_Result_bc233240;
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
let mut r_108: Tstrata_types_Result_bc233240;
t_23 = k_std_map_entries_cdcfb600(v_19);
t_24 = Big::S(0i64);
t_25 = __nm_bofu((((t_23.len() as u64)) as u128));
if (((__nm_blt(t_24.clone(), Big::S(0i64))) | (__nm_ble(t_25, t_24.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.Permission", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_26 = {t_23}[__nm_ix(((__nm_btos(t_24)) as u64))].clone();
t_27 = k_strata_kernel_json_de_types_Permission_1770cb94_k257f83ba();
t_28 = __nm_seq(&*{t_26.f_0.clone()}, &*{t_27});
if (t_28) != 0 {
let mut t_29: Tstrata_types_Result_bf59562b;
let mut r_33: Tstrata_types_Result_bc233240;
t_29 = k_strata_kernel_json_de_str_172dcb3a(t_26.f_1);
{ let __nm_s = t_29;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_30: Arc<String>;
let mut t_31: Tstrata_types_Permission;
v_30 = __f0;
t_31 = Tstrata_types_Permission { v: Arc::new(__nm_Tstrata_types_Permission::C0(v_30)) };
r_33 = Tstrata_types_Result_bc233240 { v: Arc::new(__nm_Tstrata_types_Result_bc233240::C0(t_31)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_32: Arc<String>;
v_32 = __f0;
r_33 = Tstrata_types_Result_bc233240 { v: Arc::new(__nm_Tstrata_types_Result_bc233240::C1(v_32)) };
}
_ => {
__nm_trap();
}
}
}
r_108 = r_33;
} else {
let mut t_34: Arc<String>;
let mut t_35: u8;
let mut r_107: Tstrata_types_Result_bc233240;
t_34 = k_strata_kernel_json_de_types_Permission_1770cb94_k887d986b();
t_35 = __nm_seq(&*{t_26.f_0.clone()}, &*{t_34});
if (t_35) != 0 {
let mut r_102: Tstrata_types_Result_bc233240;
{ let __nm_s = t_26.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_45: Tstd_Map_3e2222ea;
let mut t_46: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_47: Arc<String>;
let mut t_48: Tstd_Option_3ee93bd4;
let mut r_51: Tstd_Option_6287af5a;
let mut x_52: Tstd_Option_6287af5a;
let mut t_53: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_54: Arc<String>;
let mut t_55: Tstd_Option_3ee93bd4;
let mut r_60: Tstd_Option_583c48b4;
let mut x_61: Tstd_Option_583c48b4;
let mut x_62: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_69: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_70: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_77: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_78: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_79: Tstd_Option_28373926;
let mut t_80: Tstd_Option_28373926;
let mut t_82: u64;
let mut t_83: u64;
let mut r_101: Tstrata_types_Result_bc233240;
v_45 = __f0.clone();
t_46 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_47 = k_strata_kernel_json_de_types_Permission_1770cb94_k75b0fdfa();
t_48 = k_std_map_get_a108ffd7_u(t_46, v_45.clone(), t_47);
{ let __nm_s = t_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_51 = k_strata_kernel_json_de_types_Permission_1770cb94_k242ac789();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_49: Tstrata_types_Json;
let mut t_50: Tstrata_types_Result_b458f903;
v_49 = __f0;
t_50 = k_strata_kernel_json_de_types_ObjectTypeId_8f337c83(v_49);
r_51 = Tstd_Option_6287af5a { v: Arc::new(__nm_Tstd_Option_6287af5a::C1(t_50)) };
}
_ => {
__nm_trap();
}
}
}
x_52 = r_51;
t_53 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_54 = k_strata_kernel_json_de_types_Permission_1770cb94_kb0364e39();
t_55 = k_std_map_get_a108ffd7_u(t_53, v_45, t_54);
{ let __nm_s = t_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_60 = k_strata_kernel_json_de_types_Permission_1770cb94_kc0aea92c();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_56: Tstrata_types_Json;
let mut t_57: Arc<dyn Fn(Tstrata_types_ObjectAction) -> Arc<dyn Fn(Tstrata_types_ObjectAction) -> Tstd_Ordering>>;
let mut t_58: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_3ca6d467>;
let mut t_59: Tstrata_types_Result_2a77e3f6;
v_56 = __f0;
t_57 = { (Arc::new(move |_a0: Tstrata_types_ObjectAction| -> Arc<dyn Fn(Tstrata_types_ObjectAction) -> Tstd_Ordering> { k_strata_types_ObjectAction_cmp_198a5e85(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectAction) -> Arc<dyn Fn(Tstrata_types_ObjectAction) -> Tstd_Ordering>>) };
t_58 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_3ca6d467 { k_strata_kernel_json_de_types_ObjectAction_cda21969(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_3ca6d467>) };
t_59 = k_strata_kernel_json_de_distinct_set_fac8f326_u(t_57, t_58, v_56);
r_60 = Tstd_Option_583c48b4 { v: Arc::new(__nm_Tstd_Option_583c48b4::C1(t_59)) };
}
_ => {
__nm_trap();
}
}
}
x_61 = r_60;
x_62 = k_strata_kernel_json_de_types_Permission_1770cb94_kf342f14c();
{ let __nm_s = x_52.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6287af5a::C0 => {
r_69 = x_62;
}
__nm_Tstd_Option_6287af5a::C1(__f0) => {
let mut v_63: Tstrata_types_Result_b458f903;
let mut r_68: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_63 = __f0.clone();
{ let __nm_s = v_63;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
r_68 = x_62;
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_65: Arc<String>;
let mut t_66: Arc<String>;
let mut t_67: Tstd_Tuple2_c93ae201;
v_65 = __f0;
t_66 = k_strata_kernel_json_de_types_Permission_1770cb94_k75b0fdfa();
t_67 = Tstd_Tuple2_c93ae201 { f_0: t_66, f_1: v_65 };
r_68 = { let mut __t = x_62; let __v = t_67; __nm_push("strata.kernel.json.de.types.Permission", &mut __t, __v); __t };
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
{ let __nm_s = x_61.clone();
match &*__nm_s.v {
__nm_Tstd_Option_583c48b4::C0 => {
r_77 = x_70;
}
__nm_Tstd_Option_583c48b4::C1(__f0) => {
let mut v_71: Tstrata_types_Result_2a77e3f6;
let mut r_76: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_71 = __f0.clone();
{ let __nm_s = v_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_2a77e3f6::C0(__f0) => {
r_76 = x_70;
}
__nm_Tstrata_types_Result_2a77e3f6::C1(__f0) => {
let mut v_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Tstd_Tuple2_c93ae201;
v_73 = __f0;
t_74 = k_strata_kernel_json_de_types_Permission_1770cb94_kb0364e39();
t_75 = Tstd_Tuple2_c93ae201 { f_0: t_74, f_1: v_73 };
r_76 = { let mut __t = x_70; let __v = t_75; __nm_push("strata.kernel.json.de.types.Permission", &mut __t, __v); __t };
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
t_79 = k_strata_kernel_json_de_types_Permission_1770cb94_kbe789233();
t_80 = t_79;
t_82 = 0u64;
t_83 = (x_78.len() as u64);
'l_L_84: loop {
__nm_tick("strata.kernel.json.de.types.Permission");
let mut t_81: Tstd_Tuple2_c93ae201;
let mut r_88: Tstd_Option_28373926;
if ((((t_82) >= (t_83)) as u8)) != 0 {
break 'l_L_84;
} else {
}
t_81 = x_78[__nm_ix(t_82)].clone();
{ let __nm_s = t_80.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_88 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_81)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_85: Tstd_Tuple2_c93ae201;
let mut t_86: u8;
let mut r_87: Tstd_Option_28373926;
v_85 = __f0.clone();
t_86 = __nm_slt(&*{t_81.f_0.clone()}, &*{v_85.f_0});
if (t_86) != 0 {
r_87 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_81)) };
} else {
r_87 = t_80;
}
r_88 = r_87;
}
_ => {
__nm_trap();
}
}
}
t_80 = r_88;
t_82 = (t_82).wrapping_add(1u64);
}
{ let __nm_s = t_80;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_90: Tstrata_types_Result_b458f903;
let mut r_99: Tstrata_types_Result_bc233240;
{ let __nm_s = x_52;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6287af5a::C0 => {
r_90 = k_strata_kernel_json_de_types_Permission_1770cb94_k61bf4727();
}
__nm_Tstd_Option_6287af5a::C1(__f0) => {
let mut v_89: Tstrata_types_Result_b458f903;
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
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
let mut v_91: Tstrata_types_ObjectTypeId;
let mut r_93: Tstrata_types_Result_2a77e3f6;
let mut r_97: Tstrata_types_Result_bc233240;
v_91 = __f0;
{ let __nm_s = x_61;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_583c48b4::C0 => {
r_93 = k_strata_kernel_json_de_types_Permission_1770cb94_k40d5741a();
}
__nm_Tstd_Option_583c48b4::C1(__f0) => {
let mut v_92: Tstrata_types_Result_2a77e3f6;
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
__nm_Tstrata_types_Result_2a77e3f6::C0(__f0) => {
let mut v_94: Tstd_Set_ce3f58bf;
let mut t_95: Tstrata_types_Permission;
v_94 = __f0;
t_95 = Tstrata_types_Permission { v: Arc::new(__nm_Tstrata_types_Permission::C1(v_91, v_94)) };
r_97 = Tstrata_types_Result_bc233240 { v: Arc::new(__nm_Tstrata_types_Result_bc233240::C0(t_95)) };
}
__nm_Tstrata_types_Result_2a77e3f6::C1(__f0) => {
let mut v_96: Arc<String>;
v_96 = __f0;
r_97 = Tstrata_types_Result_bc233240 { v: Arc::new(__nm_Tstrata_types_Result_bc233240::C1(v_96)) };
}
_ => {
__nm_trap();
}
}
}
r_99 = r_97;
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_98: Arc<String>;
v_98 = __f0;
r_99 = Tstrata_types_Result_bc233240 { v: Arc::new(__nm_Tstrata_types_Result_bc233240::C1(v_98)) };
}
_ => {
__nm_trap();
}
}
}
r_101 = r_99;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_100: Tstd_Tuple2_c93ae201;
v_100 = __f0;
r_101 = Tstrata_types_Result_bc233240 { v: Arc::new(__nm_Tstrata_types_Result_bc233240::C1(v_100.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_102 = r_101;
}
_ => {
let mut t_36: Arc<String>;
t_36 = k_strata_kernel_json_de_types_Permission_1770cb94_kaaf652e8();
r_102 = k_strata_kernel_json_de_invalid_d44271b7_u(t_26.f_1, t_36);
}
}
}
r_107 = r_102;
} else {
let mut t_103: Arc<String>;
let mut t_104: Arc<String>;
let mut t_105: Arc<String>;
let mut t_106: Arc<String>;
t_103 = k_strata_kernel_json_de_types_Permission_1770cb94_kd2f53478();
t_104 = __nm_cat(t_103, &*{t_26.f_0});
t_105 = k_strata_kernel_json_de_types_Permission_1770cb94_k488c6844();
t_106 = __nm_cat(t_104, &*{t_105});
r_107 = Tstrata_types_Result_bc233240 { v: Arc::new(__nm_Tstrata_types_Result_bc233240::C1(t_106)) };
}
r_108 = r_107;
}
r_109 = r_108;
} else {
r_109 = k_strata_kernel_json_de_types_Permission_1770cb94_k38882d62();
}
r_110 = r_109;
return r_110;
}

pub fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_3dd5866d {
let mut r_123: Tstrata_types_Result_3dd5866d;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_123 = k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_48: Tstd_Map_3e2222ea;
v_48 = __f0.clone();
r_123 = k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_o1(v_48);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k0109ff5f();
r_123 = k_strata_kernel_json_de_invalid_326779ac_u(a0, t_0);
}
}
}
return r_123;
}

fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k0109ff5f__nm_init() -> Arc<String> {
return Arc::new(String::from("struct PersonalDeclaration"));
}

pub fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k0109ff5f() -> Arc<String> { __nm_konst(8103457783509161138u64, "k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k0109ff5f", k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k0109ff5f__nm_init) }

fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k0c91dea4__nm_init() -> Tstrata_types_Result_358b5592 {
return Tstrata_types_Result_358b5592 { v: Arc::new(__nm_Tstrata_types_Result_358b5592::C1(Arc::new(String::from("invalid length 0, expected struct PersonalDeclaration with 3 elements")))) };
}

pub fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k0c91dea4() -> Tstrata_types_Result_358b5592 { __nm_konst(5497631966595207915u64, "k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k0c91dea4", k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k0c91dea4__nm_init) }

fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k29d4cad9__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k29d4cad9() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(9819700487368518068u64, "k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k29d4cad9", k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k29d4cad9__nm_init) }

fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k2be8e4a9__nm_init() -> Tstrata_types_Result_358b5592 {
return Tstrata_types_Result_358b5592 { v: Arc::new(__nm_Tstrata_types_Result_358b5592::C1(Arc::new(String::from("missing field `kind`")))) };
}

pub fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k2be8e4a9() -> Tstrata_types_Result_358b5592 { __nm_konst(9346548329043450717u64, "k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k2be8e4a9", k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k2be8e4a9__nm_init) }

fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k417413d1__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k417413d1() -> Arc<String> { __nm_konst(12535627755355249951u64, "k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k417413d1", k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k417413d1__nm_init) }

fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k4e953cf1__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k4e953cf1() -> Tstd_Option_28373926 { __nm_konst(15891215692715354730u64, "k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k4e953cf1", k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k4e953cf1__nm_init) }

fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k5595c4d3__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k5595c4d3() -> Arc<String> { __nm_konst(1086715787636121012u64, "k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k5595c4d3", k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k5595c4d3__nm_init) }

fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k5a146e33__nm_init() -> Arc<String> {
return Arc::new(String::from("kind"));
}

pub fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k5a146e33() -> Arc<String> { __nm_konst(17321158434064531592u64, "k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k5a146e33", k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k5a146e33__nm_init) }

fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k5aad6df0__nm_init() -> Tstd_Option_1afbf9d3 {
return Tstd_Option_1afbf9d3 { v: Arc::new(__nm_Tstd_Option_1afbf9d3::C0) };
}

pub fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k5aad6df0() -> Tstd_Option_1afbf9d3 { __nm_konst(4933267975906956147u64, "k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k5aad6df0", k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k5aad6df0__nm_init) }

fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k5b66f6e4__nm_init() -> Tstrata_types_Result_1a5dca73 {
return Tstrata_types_Result_1a5dca73 { v: Arc::new(__nm_Tstrata_types_Result_1a5dca73::C1(Arc::new(String::from("missing field `subject`")))) };
}

pub fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k5b66f6e4() -> Tstrata_types_Result_1a5dca73 { __nm_konst(1503737741962508009u64, "k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k5b66f6e4", k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k5b66f6e4__nm_init) }

fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k6f3abf9d__nm_init() -> Tstrata_types_Result_f41683d1 {
return Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C1(Arc::new(String::from("missing field `searchable`")))) };
}

pub fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k6f3abf9d() -> Tstrata_types_Result_f41683d1 { __nm_konst(9499225436791229968u64, "k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k6f3abf9d", k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k6f3abf9d__nm_init) }

fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k7ffa4e37__nm_init() -> Tstrata_types_Result_f41683d1 {
return Tstrata_types_Result_f41683d1 { v: Arc::new(__nm_Tstrata_types_Result_f41683d1::C1(Arc::new(String::from("invalid length 2, expected struct PersonalDeclaration with 3 elements")))) };
}

pub fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k7ffa4e37() -> Tstrata_types_Result_f41683d1 { __nm_konst(960028345478185718u64, "k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k7ffa4e37", k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k7ffa4e37__nm_init) }

fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_ka0fd4162__nm_init() -> Arc<String> {
return Arc::new(String::from("searchable"));
}

pub fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_ka0fd4162() -> Arc<String> { __nm_konst(4123369380471827782u64, "k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_ka0fd4162", k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_ka0fd4162__nm_init) }

fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_kbadece06__nm_init() -> Tstrata_types_Result_1a5dca73 {
return Tstrata_types_Result_1a5dca73 { v: Arc::new(__nm_Tstrata_types_Result_1a5dca73::C1(Arc::new(String::from("invalid length 1, expected struct PersonalDeclaration with 3 elements")))) };
}

pub fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_kbadece06() -> Tstrata_types_Result_1a5dca73 { __nm_konst(12455209064445233621u64, "k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_kbadece06", k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_kbadece06__nm_init) }

fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_kcc327992__nm_init() -> Tstd_Option_b0464396 {
return Tstd_Option_b0464396 { v: Arc::new(__nm_Tstd_Option_b0464396::C0) };
}

pub fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_kcc327992() -> Tstd_Option_b0464396 { __nm_konst(1709940065362325857u64, "k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_kcc327992", k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_kcc327992__nm_init) }

fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_kebc57eb1__nm_init() -> Tstd_Option_32fdea85 {
return Tstd_Option_32fdea85 { v: Arc::new(__nm_Tstd_Option_32fdea85::C0) };
}

pub fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_kebc57eb1() -> Tstd_Option_32fdea85 { __nm_konst(12039732978505936015u64, "k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_kebc57eb1", k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_kebc57eb1__nm_init) }

fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_kee7e92ff__nm_init() -> Arc<String> {
return Arc::new(String::from("subject"));
}

pub fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_kee7e92ff() -> Arc<String> { __nm_konst(8538346749407042863u64, "k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_kee7e92ff", k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_kee7e92ff__nm_init) }

pub fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_3dd5866d {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_358b5592;
let mut x_15: Tstrata_types_Result_358b5592;
let mut r_47: Tstrata_types_Result_3dd5866d;
let mut r_123: Tstrata_types_Result_3dd5866d;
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
__nm_fail("strata.kernel.json.de.types.PersonalDeclaration", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd(t_13);
} else {
r_14 = k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k0c91dea4();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_358b5592::C0(__f0) => {
let mut v_16: Tstrata_types_PersonalKind;
let mut t_17: Big;
let mut t_18: u8;
let mut r_22: Tstrata_types_Result_1a5dca73;
let mut x_23: Tstrata_types_Result_1a5dca73;
let mut r_45: Tstrata_types_Result_3dd5866d;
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
__nm_fail("strata.kernel.json.de.types.PersonalDeclaration", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_21 = v_7[__nm_ix(((__nm_btos(t_19)) as u64))].clone();
r_22 = k_strata_kernel_json_de_types_DataSubject_cdd0d3c1(t_21);
} else {
r_22 = k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_kbadece06();
}
x_23 = r_22;
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1a5dca73::C0(__f0) => {
let mut v_24: Tstrata_types_DataSubject;
let mut t_25: Big;
let mut t_26: u8;
let mut r_30: Tstrata_types_Result_f41683d1;
let mut x_31: Tstrata_types_Result_f41683d1;
let mut r_43: Tstrata_types_Result_3dd5866d;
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
__nm_fail("strata.kernel.json.de.types.PersonalDeclaration", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_29 = {v_7}[__nm_ix(((__nm_btos(t_27)) as u64))].clone();
r_30 = k_strata_kernel_json_de_bool_96e37f39(t_29);
} else {
r_30 = k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k7ffa4e37();
}
x_31 = r_30;
{ let __nm_s = x_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
let mut v_32: u8;
let mut t_33: Big;
let mut t_34: u8;
let mut r_41: Tstrata_types_Result_3dd5866d;
v_32 = __f0;
t_33 = Big::S(3i64);
t_34 = __nm_blt(t_33, x_8.clone());
if (t_34) != 0 {
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
t_35 = k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k417413d1();
t_36 = __nm_bdec(x_8);
t_37 = __nm_cat(t_35, &*{t_36});
t_38 = k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k5595c4d3();
t_39 = __nm_cat(t_37, &*{t_38});
r_41 = Tstrata_types_Result_3dd5866d { v: Arc::new(__nm_Tstrata_types_Result_3dd5866d::C1(t_39)) };
} else {
let mut t_40: Tstrata_types_PersonalDeclaration;
t_40 = Tstrata_types_PersonalDeclaration { f_0: v_16, f_1: v_24, f_2: v_32 };
r_41 = Tstrata_types_Result_3dd5866d { v: Arc::new(__nm_Tstrata_types_Result_3dd5866d::C0(t_40)) };
}
r_43 = r_41;
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
let mut v_42: Arc<String>;
v_42 = __f0;
r_43 = Tstrata_types_Result_3dd5866d { v: Arc::new(__nm_Tstrata_types_Result_3dd5866d::C1(v_42)) };
}
_ => {
__nm_trap();
}
}
}
r_45 = r_43;
}
__nm_Tstrata_types_Result_1a5dca73::C1(__f0) => {
let mut v_44: Arc<String>;
v_44 = __f0;
r_45 = Tstrata_types_Result_3dd5866d { v: Arc::new(__nm_Tstrata_types_Result_3dd5866d::C1(v_44)) };
}
_ => {
__nm_trap();
}
}
}
r_47 = r_45;
}
__nm_Tstrata_types_Result_358b5592::C1(__f0) => {
let mut v_46: Arc<String>;
v_46 = __f0;
r_47 = Tstrata_types_Result_3dd5866d { v: Arc::new(__nm_Tstrata_types_Result_3dd5866d::C1(v_46)) };
}
_ => {
__nm_trap();
}
}
}
r_123 = r_47;
return r_123;
}

pub fn k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_o1(mut v_48: Tstd_Map_3e2222ea) -> Tstrata_types_Result_3dd5866d {
let mut t_49: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_50: Arc<String>;
let mut t_51: Tstd_Option_3ee93bd4;
let mut r_54: Tstd_Option_1afbf9d3;
let mut x_55: Tstd_Option_1afbf9d3;
let mut t_56: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_57: Arc<String>;
let mut t_58: Tstd_Option_3ee93bd4;
let mut r_61: Tstd_Option_b0464396;
let mut x_62: Tstd_Option_b0464396;
let mut t_63: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_64: Arc<String>;
let mut t_65: Tstd_Option_3ee93bd4;
let mut r_68: Tstd_Option_32fdea85;
let mut x_69: Tstd_Option_32fdea85;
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
let mut r_122: Tstrata_types_Result_3dd5866d;
let mut r_123: Tstrata_types_Result_3dd5866d;
t_49 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_50 = k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k5a146e33();
t_51 = k_std_map_get_a108ffd7_u(t_49, v_48.clone(), t_50);
{ let __nm_s = t_51;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_54 = k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k5aad6df0();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_52: Tstrata_types_Json;
let mut t_53: Tstrata_types_Result_358b5592;
v_52 = __f0;
t_53 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd(v_52);
r_54 = Tstd_Option_1afbf9d3 { v: Arc::new(__nm_Tstd_Option_1afbf9d3::C1(t_53)) };
}
_ => {
__nm_trap();
}
}
}
x_55 = r_54;
t_56 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_57 = k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_kee7e92ff();
t_58 = k_std_map_get_a108ffd7_u(t_56, v_48.clone(), t_57);
{ let __nm_s = t_58;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_61 = k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_kcc327992();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_59: Tstrata_types_Json;
let mut t_60: Tstrata_types_Result_1a5dca73;
v_59 = __f0;
t_60 = k_strata_kernel_json_de_types_DataSubject_cdd0d3c1(v_59);
r_61 = Tstd_Option_b0464396 { v: Arc::new(__nm_Tstd_Option_b0464396::C1(t_60)) };
}
_ => {
__nm_trap();
}
}
}
x_62 = r_61;
t_63 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_64 = k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_ka0fd4162();
t_65 = k_std_map_get_a108ffd7_u(t_63, v_48, t_64);
{ let __nm_s = t_65;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_68 = k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_kebc57eb1();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_66: Tstrata_types_Json;
let mut t_67: Tstrata_types_Result_f41683d1;
v_66 = __f0;
t_67 = k_strata_kernel_json_de_bool_96e37f39(v_66);
r_68 = Tstd_Option_32fdea85 { v: Arc::new(__nm_Tstd_Option_32fdea85::C1(t_67)) };
}
_ => {
__nm_trap();
}
}
}
x_69 = r_68;
x_70 = k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k29d4cad9();
{ let __nm_s = x_55.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1afbf9d3::C0 => {
r_77 = x_70;
}
__nm_Tstd_Option_1afbf9d3::C1(__f0) => {
let mut v_71: Tstrata_types_Result_358b5592;
let mut r_76: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_71 = __f0.clone();
{ let __nm_s = v_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_358b5592::C0(__f0) => {
r_76 = x_70;
}
__nm_Tstrata_types_Result_358b5592::C1(__f0) => {
let mut v_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Tstd_Tuple2_c93ae201;
v_73 = __f0;
t_74 = k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k5a146e33();
t_75 = Tstd_Tuple2_c93ae201 { f_0: t_74, f_1: v_73 };
r_76 = { let mut __t = x_70; let __v = t_75; __nm_push("strata.kernel.json.de.types.PersonalDeclaration", &mut __t, __v); __t };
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
__nm_Tstd_Option_b0464396::C0 => {
r_85 = x_78;
}
__nm_Tstd_Option_b0464396::C1(__f0) => {
let mut v_79: Tstrata_types_Result_1a5dca73;
let mut r_84: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_79 = __f0.clone();
{ let __nm_s = v_79;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1a5dca73::C0(__f0) => {
r_84 = x_78;
}
__nm_Tstrata_types_Result_1a5dca73::C1(__f0) => {
let mut v_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Tstd_Tuple2_c93ae201;
v_81 = __f0;
t_82 = k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_kee7e92ff();
t_83 = Tstd_Tuple2_c93ae201 { f_0: t_82, f_1: v_81 };
r_84 = { let mut __t = x_78; let __v = t_83; __nm_push("strata.kernel.json.de.types.PersonalDeclaration", &mut __t, __v); __t };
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
__nm_Tstd_Option_32fdea85::C0 => {
r_93 = x_86;
}
__nm_Tstd_Option_32fdea85::C1(__f0) => {
let mut v_87: Tstrata_types_Result_f41683d1;
let mut r_92: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_87 = __f0.clone();
{ let __nm_s = v_87;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
r_92 = x_86;
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
let mut v_89: Arc<String>;
let mut t_90: Arc<String>;
let mut t_91: Tstd_Tuple2_c93ae201;
v_89 = __f0;
t_90 = k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_ka0fd4162();
t_91 = Tstd_Tuple2_c93ae201 { f_0: t_90, f_1: v_89 };
r_92 = { let mut __t = x_86; let __v = t_91; __nm_push("strata.kernel.json.de.types.PersonalDeclaration", &mut __t, __v); __t };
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
t_95 = k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k4e953cf1();
t_96 = t_95;
t_98 = 0u64;
t_99 = (x_94.len() as u64);
'l_L_100: loop {
__nm_tick("strata.kernel.json.de.types.PersonalDeclaration");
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
let mut r_106: Tstrata_types_Result_358b5592;
let mut r_120: Tstrata_types_Result_3dd5866d;
{ let __nm_s = x_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1afbf9d3::C0 => {
r_106 = k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k2be8e4a9();
}
__nm_Tstd_Option_1afbf9d3::C1(__f0) => {
let mut v_105: Tstrata_types_Result_358b5592;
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
__nm_Tstrata_types_Result_358b5592::C0(__f0) => {
let mut v_107: Tstrata_types_PersonalKind;
let mut r_109: Tstrata_types_Result_1a5dca73;
let mut r_118: Tstrata_types_Result_3dd5866d;
v_107 = __f0;
{ let __nm_s = x_62;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b0464396::C0 => {
r_109 = k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k5b66f6e4();
}
__nm_Tstd_Option_b0464396::C1(__f0) => {
let mut v_108: Tstrata_types_Result_1a5dca73;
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
__nm_Tstrata_types_Result_1a5dca73::C0(__f0) => {
let mut v_110: Tstrata_types_DataSubject;
let mut r_112: Tstrata_types_Result_f41683d1;
let mut r_116: Tstrata_types_Result_3dd5866d;
v_110 = __f0;
{ let __nm_s = x_69;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_32fdea85::C0 => {
r_112 = k_strata_kernel_json_de_types_PersonalDecl_e0a78a41_k6f3abf9d();
}
__nm_Tstd_Option_32fdea85::C1(__f0) => {
let mut v_111: Tstrata_types_Result_f41683d1;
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
__nm_Tstrata_types_Result_f41683d1::C0(__f0) => {
let mut v_113: u8;
let mut t_114: Tstrata_types_PersonalDeclaration;
v_113 = __f0;
t_114 = Tstrata_types_PersonalDeclaration { f_0: v_107, f_1: v_110, f_2: v_113 };
r_116 = Tstrata_types_Result_3dd5866d { v: Arc::new(__nm_Tstrata_types_Result_3dd5866d::C0(t_114)) };
}
__nm_Tstrata_types_Result_f41683d1::C1(__f0) => {
let mut v_115: Arc<String>;
v_115 = __f0;
r_116 = Tstrata_types_Result_3dd5866d { v: Arc::new(__nm_Tstrata_types_Result_3dd5866d::C1(v_115)) };
}
_ => {
__nm_trap();
}
}
}
r_118 = r_116;
}
__nm_Tstrata_types_Result_1a5dca73::C1(__f0) => {
let mut v_117: Arc<String>;
v_117 = __f0;
r_118 = Tstrata_types_Result_3dd5866d { v: Arc::new(__nm_Tstrata_types_Result_3dd5866d::C1(v_117)) };
}
_ => {
__nm_trap();
}
}
}
r_120 = r_118;
}
__nm_Tstrata_types_Result_358b5592::C1(__f0) => {
let mut v_119: Arc<String>;
v_119 = __f0;
r_120 = Tstrata_types_Result_3dd5866d { v: Arc::new(__nm_Tstrata_types_Result_3dd5866d::C1(v_119)) };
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
r_122 = Tstrata_types_Result_3dd5866d { v: Arc::new(__nm_Tstrata_types_Result_3dd5866d::C1(v_121.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_123 = r_122;
return r_123;
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_358b5592 {
let mut r_230: Tstrata_types_Result_358b5592;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_5: Arc<String>;
v_5 = __f0.clone();
r_230 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_o0(v_5);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_49: Tstd_Map_3e2222ea;
v_49 = __f0.clone();
r_230 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_o1(v_49);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k8e41aad3();
r_230 = k_strata_kernel_json_de_invalid_0bc36b24_u(a0, t_0);
}
}
}
return r_230;
}

fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k05188ab0__nm_init() -> Arc<String> {
return Arc::new(String::from("`, expected one of `name`, `email-address`, `phone-number`, `postal-address`, `identifier`, `date-of-birth`, `location`, `financial`, `special-category`, `free-text`, `file`, `other`"));
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k05188ab0() -> Arc<String> { __nm_konst(927600245403449545u64, "k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k05188ab0", k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k05188ab0__nm_init) }

fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k09120506__nm_init() -> Arc<String> {
return Arc::new(String::from("name"));
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k09120506() -> Arc<String> { __nm_konst(2841968256985829834u64, "k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k09120506", k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k09120506__nm_init) }

fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k14d8c432__nm_init() -> Arc<String> {
return Arc::new(String::from("location"));
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k14d8c432() -> Arc<String> { __nm_konst(8788336247909430219u64, "k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k14d8c432", k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k14d8c432__nm_init) }

fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k1505024e__nm_init() -> Arc<String> {
return Arc::new(String::from("special-category"));
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k1505024e() -> Arc<String> { __nm_konst(3430537843881386306u64, "k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k1505024e", k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k1505024e__nm_init) }

fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k1b92bff1__nm_init() -> Tstrata_types_Result_358b5592 {
let mut t_0: Tstrata_types_PersonalKind;
t_0 = Tstrata_types_PersonalKind { v: Arc::new(__nm_Tstrata_types_PersonalKind::C0) };
return Tstrata_types_Result_358b5592 { v: Arc::new(__nm_Tstrata_types_Result_358b5592::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k1b92bff1() -> Tstrata_types_Result_358b5592 { __nm_konst(8521916850734834993u64, "k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k1b92bff1", k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k1b92bff1__nm_init) }

fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k2581304c__nm_init() -> Tstrata_types_Result_358b5592 {
let mut t_0: Tstrata_types_PersonalKind;
t_0 = Tstrata_types_PersonalKind { v: Arc::new(__nm_Tstrata_types_PersonalKind::C7) };
return Tstrata_types_Result_358b5592 { v: Arc::new(__nm_Tstrata_types_Result_358b5592::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k2581304c() -> Tstrata_types_Result_358b5592 { __nm_konst(14161677186503481830u64, "k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k2581304c", k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k2581304c__nm_init) }

fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k34fc2333__nm_init() -> Arc<String> {
return Arc::new(String::from("other"));
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k34fc2333() -> Arc<String> { __nm_konst(13946438836250739422u64, "k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k34fc2333", k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k34fc2333__nm_init) }

fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k3845bc87__nm_init() -> Arc<String> {
return Arc::new(String::from("file"));
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k3845bc87() -> Arc<String> { __nm_konst(15789944625447975748u64, "k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k3845bc87", k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k3845bc87__nm_init) }

fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k3bb6edb9__nm_init() -> Tstrata_types_Result_358b5592 {
let mut t_0: Tstrata_types_PersonalKind;
t_0 = Tstrata_types_PersonalKind { v: Arc::new(__nm_Tstrata_types_PersonalKind::C4) };
return Tstrata_types_Result_358b5592 { v: Arc::new(__nm_Tstrata_types_Result_358b5592::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k3bb6edb9() -> Tstrata_types_Result_358b5592 { __nm_konst(7281507153711600230u64, "k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k3bb6edb9", k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k3bb6edb9__nm_init) }

fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k3ed74cb1__nm_init() -> Tstrata_types_Result_358b5592 {
let mut t_0: Tstrata_types_PersonalKind;
t_0 = Tstrata_types_PersonalKind { v: Arc::new(__nm_Tstrata_types_PersonalKind::C2) };
return Tstrata_types_Result_358b5592 { v: Arc::new(__nm_Tstrata_types_Result_358b5592::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k3ed74cb1() -> Tstrata_types_Result_358b5592 { __nm_konst(7603514444072639400u64, "k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k3ed74cb1", k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k3ed74cb1__nm_init) }

fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k458959e3__nm_init() -> Arc<String> {
return Arc::new(String::from("email-address"));
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k458959e3() -> Arc<String> { __nm_konst(7093506098703259174u64, "k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k458959e3", k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k458959e3__nm_init) }

fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k536a69e2__nm_init() -> Tstrata_types_Result_358b5592 {
let mut t_0: Tstrata_types_PersonalKind;
t_0 = Tstrata_types_PersonalKind { v: Arc::new(__nm_Tstrata_types_PersonalKind::C11) };
return Tstrata_types_Result_358b5592 { v: Arc::new(__nm_Tstrata_types_Result_358b5592::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k536a69e2() -> Tstrata_types_Result_358b5592 { __nm_konst(10531226293137112933u64, "k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k536a69e2", k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k536a69e2__nm_init) }

fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k6637f812__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown variant `"));
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k6637f812() -> Arc<String> { __nm_konst(17426482992881337335u64, "k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k6637f812", k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k6637f812__nm_init) }

fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k8178b111__nm_init() -> Arc<String> {
return Arc::new(String::from("unit"));
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k8178b111() -> Arc<String> { __nm_konst(12551991689059683038u64, "k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k8178b111", k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k8178b111__nm_init) }

fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k82f917af__nm_init() -> Tstrata_types_Result_358b5592 {
let mut t_0: Tstrata_types_PersonalKind;
t_0 = Tstrata_types_PersonalKind { v: Arc::new(__nm_Tstrata_types_PersonalKind::C3) };
return Tstrata_types_Result_358b5592 { v: Arc::new(__nm_Tstrata_types_Result_358b5592::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k82f917af() -> Tstrata_types_Result_358b5592 { __nm_konst(4205795176779824973u64, "k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k82f917af", k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k82f917af__nm_init) }

fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k8e41aad3__nm_init() -> Arc<String> {
return Arc::new(String::from("string or map"));
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k8e41aad3() -> Arc<String> { __nm_konst(17173297162282126696u64, "k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k8e41aad3", k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k8e41aad3__nm_init) }

fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k8e7c7dc7__nm_init() -> Arc<String> {
return Arc::new(String::from("identifier"));
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k8e7c7dc7() -> Arc<String> { __nm_konst(14968900007470865194u64, "k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k8e7c7dc7", k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k8e7c7dc7__nm_init) }

fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k94b0083f__nm_init() -> Arc<String> {
return Arc::new(String::from("financial"));
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k94b0083f() -> Arc<String> { __nm_konst(3441187660698869700u64, "k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k94b0083f", k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k94b0083f__nm_init) }

fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_ka077240a__nm_init() -> Arc<String> {
return Arc::new(String::from("postal-address"));
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_ka077240a() -> Arc<String> { __nm_konst(7485421359159690890u64, "k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_ka077240a", k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_ka077240a__nm_init) }

fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kaafcc5a3__nm_init() -> Tstrata_types_Result_358b5592 {
let mut t_0: Tstrata_types_PersonalKind;
t_0 = Tstrata_types_PersonalKind { v: Arc::new(__nm_Tstrata_types_PersonalKind::C10) };
return Tstrata_types_Result_358b5592 { v: Arc::new(__nm_Tstrata_types_Result_358b5592::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kaafcc5a3() -> Tstrata_types_Result_358b5592 { __nm_konst(7140816643583061900u64, "k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kaafcc5a3", k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kaafcc5a3__nm_init) }

fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kb1712dd3__nm_init() -> Arc<String> {
return Arc::new(String::from("date-of-birth"));
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kb1712dd3() -> Arc<String> { __nm_konst(4851988202619640531u64, "k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kb1712dd3", k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kb1712dd3__nm_init) }

fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kc61b3fb5__nm_init() -> Tstrata_types_Result_358b5592 {
let mut t_0: Tstrata_types_PersonalKind;
t_0 = Tstrata_types_PersonalKind { v: Arc::new(__nm_Tstrata_types_PersonalKind::C8) };
return Tstrata_types_Result_358b5592 { v: Arc::new(__nm_Tstrata_types_Result_358b5592::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kc61b3fb5() -> Tstrata_types_Result_358b5592 { __nm_konst(18058616195192040333u64, "k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kc61b3fb5", k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kc61b3fb5__nm_init) }

fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kc8a2544c__nm_init() -> Tstrata_types_Result_358b5592 {
let mut t_0: Tstrata_types_PersonalKind;
t_0 = Tstrata_types_PersonalKind { v: Arc::new(__nm_Tstrata_types_PersonalKind::C9) };
return Tstrata_types_Result_358b5592 { v: Arc::new(__nm_Tstrata_types_Result_358b5592::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kc8a2544c() -> Tstrata_types_Result_358b5592 { __nm_konst(1111420848470553848u64, "k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kc8a2544c", k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kc8a2544c__nm_init) }

fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kccbcb28e__nm_init() -> Tstrata_types_Result_358b5592 {
return Tstrata_types_Result_358b5592 { v: Arc::new(__nm_Tstrata_types_Result_358b5592::C1(Arc::new(String::from("invalid value: map, expected map with a single key")))) };
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kccbcb28e() -> Tstrata_types_Result_358b5592 { __nm_konst(4306205008687668151u64, "k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kccbcb28e", k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kccbcb28e__nm_init) }

fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kdaba1d02__nm_init() -> Arc<String> {
return Arc::new(String::from("free-text"));
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kdaba1d02() -> Arc<String> { __nm_konst(15453184903417512984u64, "k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kdaba1d02", k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kdaba1d02__nm_init) }

fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kdbdcef10__nm_init() -> Tstrata_types_Result_358b5592 {
let mut t_0: Tstrata_types_PersonalKind;
t_0 = Tstrata_types_PersonalKind { v: Arc::new(__nm_Tstrata_types_PersonalKind::C5) };
return Tstrata_types_Result_358b5592 { v: Arc::new(__nm_Tstrata_types_Result_358b5592::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kdbdcef10() -> Tstrata_types_Result_358b5592 { __nm_konst(1630643191838694266u64, "k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kdbdcef10", k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kdbdcef10__nm_init) }

fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_ked18a4c5__nm_init() -> Arc<String> {
return Arc::new(String::from("phone-number"));
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_ked18a4c5() -> Arc<String> { __nm_konst(9153042160125077085u64, "k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_ked18a4c5", k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_ked18a4c5__nm_init) }

fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kf5b91987__nm_init() -> Tstrata_types_Result_358b5592 {
let mut t_0: Tstrata_types_PersonalKind;
t_0 = Tstrata_types_PersonalKind { v: Arc::new(__nm_Tstrata_types_PersonalKind::C1) };
return Tstrata_types_Result_358b5592 { v: Arc::new(__nm_Tstrata_types_Result_358b5592::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kf5b91987() -> Tstrata_types_Result_358b5592 { __nm_konst(9728041186639011290u64, "k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kf5b91987", k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kf5b91987__nm_init) }

fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kfb9c1fb5__nm_init() -> Tstrata_types_Result_358b5592 {
let mut t_0: Tstrata_types_PersonalKind;
t_0 = Tstrata_types_PersonalKind { v: Arc::new(__nm_Tstrata_types_PersonalKind::C6) };
return Tstrata_types_Result_358b5592 { v: Arc::new(__nm_Tstrata_types_Result_358b5592::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kfb9c1fb5() -> Tstrata_types_Result_358b5592 { __nm_konst(13286720869357662434u64, "k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kfb9c1fb5", k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kfb9c1fb5__nm_init) }

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_o0(mut v_5: Arc<String>) -> Tstrata_types_Result_358b5592 {
let mut x_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: u8;
let mut r_46: Tstrata_types_Result_358b5592;
let mut r_230: Tstrata_types_Result_358b5592;
x_6 = v_5;
t_7 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k09120506();
t_8 = __nm_seq(&*{x_6.clone()}, &*{t_7});
if (t_8) != 0 {
r_46 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k1b92bff1();
} else {
let mut t_9: Arc<String>;
let mut t_10: u8;
let mut r_45: Tstrata_types_Result_358b5592;
t_9 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k458959e3();
t_10 = __nm_seq(&*{x_6.clone()}, &*{t_9});
if (t_10) != 0 {
r_45 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kf5b91987();
} else {
let mut t_11: Arc<String>;
let mut t_12: u8;
let mut r_44: Tstrata_types_Result_358b5592;
t_11 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_ked18a4c5();
t_12 = __nm_seq(&*{x_6.clone()}, &*{t_11});
if (t_12) != 0 {
r_44 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k3ed74cb1();
} else {
let mut t_13: Arc<String>;
let mut t_14: u8;
let mut r_43: Tstrata_types_Result_358b5592;
t_13 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_ka077240a();
t_14 = __nm_seq(&*{x_6.clone()}, &*{t_13});
if (t_14) != 0 {
r_43 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k82f917af();
} else {
let mut t_15: Arc<String>;
let mut t_16: u8;
let mut r_42: Tstrata_types_Result_358b5592;
t_15 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k8e7c7dc7();
t_16 = __nm_seq(&*{x_6.clone()}, &*{t_15});
if (t_16) != 0 {
r_42 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k3bb6edb9();
} else {
let mut t_17: Arc<String>;
let mut t_18: u8;
let mut r_41: Tstrata_types_Result_358b5592;
t_17 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kb1712dd3();
t_18 = __nm_seq(&*{x_6.clone()}, &*{t_17});
if (t_18) != 0 {
r_41 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kdbdcef10();
} else {
let mut t_19: Arc<String>;
let mut t_20: u8;
let mut r_40: Tstrata_types_Result_358b5592;
t_19 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k14d8c432();
t_20 = __nm_seq(&*{x_6.clone()}, &*{t_19});
if (t_20) != 0 {
r_40 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kfb9c1fb5();
} else {
let mut t_21: Arc<String>;
let mut t_22: u8;
let mut r_39: Tstrata_types_Result_358b5592;
t_21 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k94b0083f();
t_22 = __nm_seq(&*{x_6.clone()}, &*{t_21});
if (t_22) != 0 {
r_39 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k2581304c();
} else {
let mut t_23: Arc<String>;
let mut t_24: u8;
let mut r_38: Tstrata_types_Result_358b5592;
t_23 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k1505024e();
t_24 = __nm_seq(&*{x_6.clone()}, &*{t_23});
if (t_24) != 0 {
r_38 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kc61b3fb5();
} else {
let mut t_25: Arc<String>;
let mut t_26: u8;
let mut r_37: Tstrata_types_Result_358b5592;
t_25 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kdaba1d02();
t_26 = __nm_seq(&*{x_6.clone()}, &*{t_25});
if (t_26) != 0 {
r_37 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kc8a2544c();
} else {
let mut t_27: Arc<String>;
let mut t_28: u8;
let mut r_36: Tstrata_types_Result_358b5592;
t_27 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k3845bc87();
t_28 = __nm_seq(&*{x_6.clone()}, &*{t_27});
if (t_28) != 0 {
r_36 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kaafcc5a3();
} else {
let mut t_29: Arc<String>;
let mut t_30: u8;
let mut r_35: Tstrata_types_Result_358b5592;
t_29 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k34fc2333();
t_30 = __nm_seq(&*{x_6.clone()}, &*{t_29});
if (t_30) != 0 {
r_35 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k536a69e2();
} else {
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
t_31 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k6637f812();
t_32 = __nm_cat(t_31, &*{x_6});
t_33 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k05188ab0();
t_34 = __nm_cat(t_32, &*{t_33});
r_35 = Tstrata_types_Result_358b5592 { v: Arc::new(__nm_Tstrata_types_Result_358b5592::C1(t_34)) };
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
r_41 = r_40;
}
r_42 = r_41;
}
r_43 = r_42;
}
r_44 = r_43;
}
r_45 = r_44;
}
r_46 = r_45;
}
r_230 = r_46;
return r_230;
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_o1(mut v_49: Tstd_Map_3e2222ea) -> Tstrata_types_Result_358b5592 {
let mut t_50: Big;
let mut t_51: Big;
let mut t_52: u8;
let mut r_229: Tstrata_types_Result_358b5592;
let mut r_230: Tstrata_types_Result_358b5592;
t_50 = k_std_map_size_a9803e75(v_49.clone());
t_51 = Big::S(1i64);
t_52 = __nm_beq(t_50, t_51);
if (t_52) != 0 {
r_229 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_o2(v_49);
} else {
r_229 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kccbcb28e();
}
r_230 = r_229;
return r_230;
}

pub fn k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_o2(mut v_49: Tstd_Map_3e2222ea) -> Tstrata_types_Result_358b5592 {
let mut t_53: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_54: Big;
let mut t_55: Big;
let mut t_56: Tstd_Tuple2_10f8778a;
let mut t_57: Arc<String>;
let mut t_58: u8;
let mut r_228: Tstrata_types_Result_358b5592;
let mut r_229: Tstrata_types_Result_358b5592;
t_53 = k_std_map_entries_cdcfb600(v_49);
t_54 = Big::S(0i64);
t_55 = __nm_bofu((((t_53.len() as u64)) as u128));
if (((__nm_blt(t_54.clone(), Big::S(0i64))) | (__nm_ble(t_55, t_54.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.PersonalKind", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_56 = {t_53}[__nm_ix(((__nm_btos(t_54)) as u64))].clone();
t_57 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k09120506();
t_58 = __nm_seq(&*{t_56.f_0.clone()}, &*{t_57});
if (t_58) != 0 {
let mut r_69: Tstrata_types_Result_358b5592;
{ let __nm_s = t_56.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_69 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k1b92bff1();
}
_ => {
let mut t_60: Arc<String>;
t_60 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k8178b111();
r_69 = k_strata_kernel_json_de_invalid_0bc36b24_u(t_56.f_1, t_60);
}
}
}
r_228 = r_69;
} else {
let mut t_70: Arc<String>;
let mut t_71: u8;
let mut r_227: Tstrata_types_Result_358b5592;
t_70 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k458959e3();
t_71 = __nm_seq(&*{t_56.f_0.clone()}, &*{t_70});
if (t_71) != 0 {
let mut r_82: Tstrata_types_Result_358b5592;
{ let __nm_s = t_56.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_82 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kf5b91987();
}
_ => {
let mut t_73: Arc<String>;
t_73 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k8178b111();
r_82 = k_strata_kernel_json_de_invalid_0bc36b24_u(t_56.f_1, t_73);
}
}
}
r_227 = r_82;
} else {
let mut t_83: Arc<String>;
let mut t_84: u8;
let mut r_226: Tstrata_types_Result_358b5592;
t_83 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_ked18a4c5();
t_84 = __nm_seq(&*{t_56.f_0.clone()}, &*{t_83});
if (t_84) != 0 {
let mut r_95: Tstrata_types_Result_358b5592;
{ let __nm_s = t_56.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_95 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k3ed74cb1();
}
_ => {
let mut t_86: Arc<String>;
t_86 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k8178b111();
r_95 = k_strata_kernel_json_de_invalid_0bc36b24_u(t_56.f_1, t_86);
}
}
}
r_226 = r_95;
} else {
let mut t_96: Arc<String>;
let mut t_97: u8;
let mut r_225: Tstrata_types_Result_358b5592;
t_96 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_ka077240a();
t_97 = __nm_seq(&*{t_56.f_0.clone()}, &*{t_96});
if (t_97) != 0 {
let mut r_108: Tstrata_types_Result_358b5592;
{ let __nm_s = t_56.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_108 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k82f917af();
}
_ => {
let mut t_99: Arc<String>;
t_99 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k8178b111();
r_108 = k_strata_kernel_json_de_invalid_0bc36b24_u(t_56.f_1, t_99);
}
}
}
r_225 = r_108;
} else {
let mut t_109: Arc<String>;
let mut t_110: u8;
let mut r_224: Tstrata_types_Result_358b5592;
t_109 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k8e7c7dc7();
t_110 = __nm_seq(&*{t_56.f_0.clone()}, &*{t_109});
if (t_110) != 0 {
let mut r_121: Tstrata_types_Result_358b5592;
{ let __nm_s = t_56.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_121 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k3bb6edb9();
}
_ => {
let mut t_112: Arc<String>;
t_112 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k8178b111();
r_121 = k_strata_kernel_json_de_invalid_0bc36b24_u(t_56.f_1, t_112);
}
}
}
r_224 = r_121;
} else {
let mut t_122: Arc<String>;
let mut t_123: u8;
let mut r_223: Tstrata_types_Result_358b5592;
t_122 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kb1712dd3();
t_123 = __nm_seq(&*{t_56.f_0.clone()}, &*{t_122});
if (t_123) != 0 {
let mut r_134: Tstrata_types_Result_358b5592;
{ let __nm_s = t_56.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_134 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kdbdcef10();
}
_ => {
let mut t_125: Arc<String>;
t_125 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k8178b111();
r_134 = k_strata_kernel_json_de_invalid_0bc36b24_u(t_56.f_1, t_125);
}
}
}
r_223 = r_134;
} else {
let mut t_135: Arc<String>;
let mut t_136: u8;
let mut r_222: Tstrata_types_Result_358b5592;
t_135 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k14d8c432();
t_136 = __nm_seq(&*{t_56.f_0.clone()}, &*{t_135});
if (t_136) != 0 {
let mut r_147: Tstrata_types_Result_358b5592;
{ let __nm_s = t_56.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_147 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kfb9c1fb5();
}
_ => {
let mut t_138: Arc<String>;
t_138 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k8178b111();
r_147 = k_strata_kernel_json_de_invalid_0bc36b24_u(t_56.f_1, t_138);
}
}
}
r_222 = r_147;
} else {
let mut t_148: Arc<String>;
let mut t_149: u8;
let mut r_221: Tstrata_types_Result_358b5592;
t_148 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k94b0083f();
t_149 = __nm_seq(&*{t_56.f_0.clone()}, &*{t_148});
if (t_149) != 0 {
let mut r_160: Tstrata_types_Result_358b5592;
{ let __nm_s = t_56.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_160 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k2581304c();
}
_ => {
let mut t_151: Arc<String>;
t_151 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k8178b111();
r_160 = k_strata_kernel_json_de_invalid_0bc36b24_u(t_56.f_1, t_151);
}
}
}
r_221 = r_160;
} else {
let mut t_161: Arc<String>;
let mut t_162: u8;
let mut r_220: Tstrata_types_Result_358b5592;
t_161 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k1505024e();
t_162 = __nm_seq(&*{t_56.f_0.clone()}, &*{t_161});
if (t_162) != 0 {
let mut r_173: Tstrata_types_Result_358b5592;
{ let __nm_s = t_56.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_173 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kc61b3fb5();
}
_ => {
let mut t_164: Arc<String>;
t_164 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k8178b111();
r_173 = k_strata_kernel_json_de_invalid_0bc36b24_u(t_56.f_1, t_164);
}
}
}
r_220 = r_173;
} else {
let mut t_174: Arc<String>;
let mut t_175: u8;
let mut r_219: Tstrata_types_Result_358b5592;
t_174 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kdaba1d02();
t_175 = __nm_seq(&*{t_56.f_0.clone()}, &*{t_174});
if (t_175) != 0 {
let mut r_186: Tstrata_types_Result_358b5592;
{ let __nm_s = t_56.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_186 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kc8a2544c();
}
_ => {
let mut t_177: Arc<String>;
t_177 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k8178b111();
r_186 = k_strata_kernel_json_de_invalid_0bc36b24_u(t_56.f_1, t_177);
}
}
}
r_219 = r_186;
} else {
let mut t_187: Arc<String>;
let mut t_188: u8;
let mut r_218: Tstrata_types_Result_358b5592;
t_187 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k3845bc87();
t_188 = __nm_seq(&*{t_56.f_0.clone()}, &*{t_187});
if (t_188) != 0 {
let mut r_199: Tstrata_types_Result_358b5592;
{ let __nm_s = t_56.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_199 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_kaafcc5a3();
}
_ => {
let mut t_190: Arc<String>;
t_190 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k8178b111();
r_199 = k_strata_kernel_json_de_invalid_0bc36b24_u(t_56.f_1, t_190);
}
}
}
r_218 = r_199;
} else {
let mut t_200: Arc<String>;
let mut t_201: u8;
let mut r_217: Tstrata_types_Result_358b5592;
t_200 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k34fc2333();
t_201 = __nm_seq(&*{t_56.f_0.clone()}, &*{t_200});
if (t_201) != 0 {
let mut r_212: Tstrata_types_Result_358b5592;
{ let __nm_s = t_56.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_212 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k536a69e2();
}
_ => {
let mut t_203: Arc<String>;
t_203 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k8178b111();
r_212 = k_strata_kernel_json_de_invalid_0bc36b24_u(t_56.f_1, t_203);
}
}
}
r_217 = r_212;
} else {
let mut t_213: Arc<String>;
let mut t_214: Arc<String>;
let mut t_215: Arc<String>;
let mut t_216: Arc<String>;
t_213 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k6637f812();
t_214 = __nm_cat(t_213, &*{t_56.f_0});
t_215 = k_strata_kernel_json_de_types_PersonalKind_6c9f97fd_k05188ab0();
t_216 = __nm_cat(t_214, &*{t_215});
r_217 = Tstrata_types_Result_358b5592 { v: Arc::new(__nm_Tstrata_types_Result_358b5592::C1(t_216)) };
}
r_218 = r_217;
}
r_219 = r_218;
}
r_220 = r_219;
}
r_221 = r_220;
}
r_222 = r_221;
}
r_223 = r_222;
}
r_224 = r_223;
}
r_225 = r_224;
}
r_226 = r_225;
}
r_227 = r_226;
}
r_228 = r_227;
}
r_229 = r_228;
return r_229;
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_cb6346e9 {
let mut r_189: Tstrata_types_Result_cb6346e9;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_189 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_71: Tstd_Map_3e2222ea;
v_71 = __f0.clone();
r_189 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_o1(v_71);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k4cc0c17c();
r_189 = k_strata_kernel_json_de_invalid_777f1552_u(a0, t_0);
}
}
}
return r_189;
}

fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k0a69f290__nm_init() -> Arc<String> {
return Arc::new(String::from("condition"));
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k0a69f290() -> Arc<String> { __nm_konst(14335112772249965852u64, "k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k0a69f290", k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k0a69f290__nm_init) }

fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k30b285a8__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k30b285a8() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(15831864798162697416u64, "k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k30b285a8", k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k30b285a8__nm_init) }

fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k4874bf81__nm_init() -> Tstrata_types_Result_9f986ba3 {
return Tstrata_types_Result_9f986ba3 { v: Arc::new(__nm_Tstrata_types_Result_9f986ba3::C1(Arc::new(String::from("invalid length 4, expected struct PolicyDef with 5 elements")))) };
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k4874bf81() -> Tstrata_types_Result_9f986ba3 { __nm_konst(8108484485536542251u64, "k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k4874bf81", k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k4874bf81__nm_init) }

fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k4a925994__nm_init() -> Arc<String> {
return Arc::new(String::from("id"));
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k4a925994() -> Arc<String> { __nm_konst(5946161571419111897u64, "k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k4a925994", k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k4a925994__nm_init) }

fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k4cc0c17c__nm_init() -> Arc<String> {
return Arc::new(String::from("struct PolicyDef"));
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k4cc0c17c() -> Arc<String> { __nm_konst(15007389052648898672u64, "k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k4cc0c17c", k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k4cc0c17c__nm_init) }

fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k523c1e1d__nm_init() -> Tstrata_types_Result_5d158359 {
return Tstrata_types_Result_5d158359 { v: Arc::new(__nm_Tstrata_types_Result_5d158359::C1(Arc::new(String::from("invalid length 0, expected struct PolicyDef with 5 elements")))) };
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k523c1e1d() -> Tstrata_types_Result_5d158359 { __nm_konst(15928700117548144829u64, "k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k523c1e1d", k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k523c1e1d__nm_init) }

fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k5f2d1af3__nm_init() -> Tstrata_types_Result_83f102d8 {
return Tstrata_types_Result_83f102d8 { v: Arc::new(__nm_Tstrata_types_Result_83f102d8::C1(Arc::new(String::from("missing field `actions`")))) };
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k5f2d1af3() -> Tstrata_types_Result_83f102d8 { __nm_konst(11296868998457289254u64, "k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k5f2d1af3", k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k5f2d1af3__nm_init) }

fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k5fab2ee7__nm_init() -> Arc<String> {
return Arc::new(String::from("resource"));
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k5fab2ee7() -> Arc<String> { __nm_konst(13168612327539217209u64, "k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k5fab2ee7", k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k5fab2ee7__nm_init) }

fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k6054820b__nm_init() -> Tstd_Option_2c04f038 {
return Tstd_Option_2c04f038 { v: Arc::new(__nm_Tstd_Option_2c04f038::C0) };
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k6054820b() -> Tstd_Option_2c04f038 { __nm_konst(16966413742568184412u64, "k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k6054820b", k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k6054820b__nm_init) }

fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k66bab2c7__nm_init() -> Tstd_Option_ac79e080 {
return Tstd_Option_ac79e080 { v: Arc::new(__nm_Tstd_Option_ac79e080::C0) };
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k66bab2c7() -> Tstd_Option_ac79e080 { __nm_konst(15844620743158185153u64, "k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k66bab2c7", k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k66bab2c7__nm_init) }

fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k6c7c936d__nm_init() -> Tstrata_types_Result_165047e6 {
return Tstrata_types_Result_165047e6 { v: Arc::new(__nm_Tstrata_types_Result_165047e6::C1(Arc::new(String::from("invalid length 1, expected struct PolicyDef with 5 elements")))) };
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k6c7c936d() -> Tstrata_types_Result_165047e6 { __nm_konst(5782225423229591328u64, "k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k6c7c936d", k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k6c7c936d__nm_init) }

fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k8bdeeae1__nm_init() -> Tstrata_types_Result_165047e6 {
return Tstrata_types_Result_165047e6 { v: Arc::new(__nm_Tstrata_types_Result_165047e6::C1(Arc::new(String::from("missing field `role`")))) };
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k8bdeeae1() -> Tstrata_types_Result_165047e6 { __nm_konst(4216432490359376159u64, "k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k8bdeeae1", k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k8bdeeae1__nm_init) }

fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k98c5be7f__nm_init() -> Arc<String> {
return Arc::new(String::from("actions"));
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k98c5be7f() -> Arc<String> { __nm_konst(12582364381343595935u64, "k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k98c5be7f", k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k98c5be7f__nm_init) }

fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kbcf0c404__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kbcf0c404() -> Tstd_Option_28373926 { __nm_konst(171727843739486218u64, "k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kbcf0c404", k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kbcf0c404__nm_init) }

fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kbe997276__nm_init() -> Tstrata_types_Result_c643d33e {
return Tstrata_types_Result_c643d33e { v: Arc::new(__nm_Tstrata_types_Result_c643d33e::C1(Arc::new(String::from("invalid length 2, expected struct PolicyDef with 5 elements")))) };
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kbe997276() -> Tstrata_types_Result_c643d33e { __nm_konst(1948428524985258111u64, "k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kbe997276", k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kbe997276__nm_init) }

fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kc08a9dd4__nm_init() -> Tstrata_types_Result_83f102d8 {
return Tstrata_types_Result_83f102d8 { v: Arc::new(__nm_Tstrata_types_Result_83f102d8::C1(Arc::new(String::from("invalid length 3, expected struct PolicyDef with 5 elements")))) };
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kc08a9dd4() -> Tstrata_types_Result_83f102d8 { __nm_konst(1363163333415437716u64, "k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kc08a9dd4", k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kc08a9dd4__nm_init) }

fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kc47a1a74__nm_init() -> Tstd_Option_d861ee37 {
return Tstd_Option_d861ee37 { v: Arc::new(__nm_Tstd_Option_d861ee37::C0) };
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kc47a1a74() -> Tstd_Option_d861ee37 { __nm_konst(2757018588048569159u64, "k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kc47a1a74", k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kc47a1a74__nm_init) }

fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kc4fa8ac0__nm_init() -> Tstrata_types_Result_5d158359 {
return Tstrata_types_Result_5d158359 { v: Arc::new(__nm_Tstrata_types_Result_5d158359::C1(Arc::new(String::from("missing field `id`")))) };
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kc4fa8ac0() -> Tstrata_types_Result_5d158359 { __nm_konst(8927351400158806417u64, "k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kc4fa8ac0", k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kc4fa8ac0__nm_init) }

fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kc6f75ec1__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kc6f75ec1() -> Arc<String> { __nm_konst(1495456543285390724u64, "k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kc6f75ec1", k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kc6f75ec1__nm_init) }

fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kcaf1d33e__nm_init() -> Arc<String> {
return Arc::new(String::from("role"));
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kcaf1d33e() -> Arc<String> { __nm_konst(7707483296394080106u64, "k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kcaf1d33e", k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kcaf1d33e__nm_init) }

fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kd3cec351__nm_init() -> Tstd_Option_e6684ec1 {
return Tstd_Option_e6684ec1 { v: Arc::new(__nm_Tstd_Option_e6684ec1::C0) };
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kd3cec351() -> Tstd_Option_e6684ec1 { __nm_konst(2245252397824459428u64, "k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kd3cec351", k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kd3cec351__nm_init) }

fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kdddfcc52__nm_init() -> Tstd_Option_89987043 {
return Tstd_Option_89987043 { v: Arc::new(__nm_Tstd_Option_89987043::C0) };
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kdddfcc52() -> Tstd_Option_89987043 { __nm_konst(11721634041200049293u64, "k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kdddfcc52", k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kdddfcc52__nm_init) }

fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kdefd7727__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kdefd7727() -> Arc<String> { __nm_konst(11548281150899144725u64, "k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kdefd7727", k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kdefd7727__nm_init) }

fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_ke315855b__nm_init() -> Tstrata_types_Result_9f986ba3 {
let mut t_0: Tstd_Option_28e54c83;
t_0 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
return Tstrata_types_Result_9f986ba3 { v: Arc::new(__nm_Tstrata_types_Result_9f986ba3::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_ke315855b() -> Tstrata_types_Result_9f986ba3 { __nm_konst(10812344900084186888u64, "k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_ke315855b", k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_ke315855b__nm_init) }

fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kea58b716__nm_init() -> Tstrata_types_Result_c643d33e {
return Tstrata_types_Result_c643d33e { v: Arc::new(__nm_Tstrata_types_Result_c643d33e::C1(Arc::new(String::from("missing field `resource`")))) };
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kea58b716() -> Tstrata_types_Result_c643d33e { __nm_konst(6589150657582305321u64, "k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kea58b716", k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kea58b716__nm_init) }

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_cb6346e9 {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_5d158359;
let mut x_15: Tstrata_types_Result_5d158359;
let mut r_70: Tstrata_types_Result_cb6346e9;
let mut r_189: Tstrata_types_Result_cb6346e9;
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
__nm_fail("strata.kernel.json.de.types.PolicyDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_types_PolicyId_b286ac58(t_13);
} else {
r_14 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k523c1e1d();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5d158359::C0(__f0) => {
let mut v_16: Tstrata_types_PolicyId;
let mut t_17: Big;
let mut t_18: u8;
let mut r_22: Tstrata_types_Result_165047e6;
let mut x_23: Tstrata_types_Result_165047e6;
let mut r_68: Tstrata_types_Result_cb6346e9;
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
__nm_fail("strata.kernel.json.de.types.PolicyDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_21 = v_7[__nm_ix(((__nm_btos(t_19)) as u64))].clone();
r_22 = k_strata_kernel_json_de_types_RoleId_69fd356f(t_21);
} else {
r_22 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k6c7c936d();
}
x_23 = r_22;
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_165047e6::C0(__f0) => {
let mut v_24: Tstrata_types_RoleId;
let mut t_25: Big;
let mut t_26: u8;
let mut r_30: Tstrata_types_Result_c643d33e;
let mut x_31: Tstrata_types_Result_c643d33e;
let mut r_66: Tstrata_types_Result_cb6346e9;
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
__nm_fail("strata.kernel.json.de.types.PolicyDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_29 = v_7[__nm_ix(((__nm_btos(t_27)) as u64))].clone();
r_30 = k_strata_kernel_json_de_types_Resource_2c6aaa6f(t_29);
} else {
r_30 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kbe997276();
}
x_31 = r_30;
{ let __nm_s = x_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c643d33e::C0(__f0) => {
let mut v_32: Tstrata_types_Resource;
let mut t_33: Big;
let mut t_34: u8;
let mut r_40: Tstrata_types_Result_83f102d8;
let mut x_41: Tstrata_types_Result_83f102d8;
let mut r_64: Tstrata_types_Result_cb6346e9;
v_32 = __f0;
t_33 = Big::S(3i64);
t_34 = __nm_blt(t_33, x_8.clone());
if (t_34) != 0 {
let mut t_35: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>;
let mut t_36: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_5e924abe>;
let mut t_37: Big;
let mut t_38: Big;
let mut t_39: Tstrata_types_Json;
t_35 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_36 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_5e924abe { k_strata_kernel_json_de_types_Action_64bc68af(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_5e924abe>) };
t_37 = Big::S(3i64);
t_38 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_37.clone(), Big::S(0i64))) | (__nm_ble(t_38, t_37.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.PolicyDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_39 = v_7[__nm_ix(((__nm_btos(t_37)) as u64))].clone();
r_40 = k_strata_kernel_json_de_distinct_set_70addb41_u(t_35, t_36, t_39);
} else {
r_40 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kc08a9dd4();
}
x_41 = r_40;
{ let __nm_s = x_41;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_83f102d8::C0(__f0) => {
let mut v_42: Tstd_Set_52c34521;
let mut t_43: Big;
let mut t_44: u8;
let mut r_49: Tstrata_types_Result_9f986ba3;
let mut x_50: Tstrata_types_Result_9f986ba3;
let mut r_62: Tstrata_types_Result_cb6346e9;
v_42 = __f0;
t_43 = Big::S(4i64);
t_44 = __nm_blt(t_43, x_8.clone());
if (t_44) != 0 {
let mut t_45: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>;
let mut t_46: Big;
let mut t_47: Big;
let mut t_48: Tstrata_types_Json;
t_45 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_51e0da99 { k_strata_kernel_json_de_types_Expr_5fe5a722(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>) };
t_46 = Big::S(4i64);
t_47 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_46.clone(), Big::S(0i64))) | (__nm_ble(t_47, t_46.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.PolicyDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_48 = {v_7}[__nm_ix(((__nm_btos(t_46)) as u64))].clone();
r_49 = k_strata_kernel_json_de_option_2f131468_u(t_45, t_48);
} else {
r_49 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k4874bf81();
}
x_50 = r_49;
{ let __nm_s = x_50;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
let mut v_51: Tstd_Option_28e54c83;
let mut t_52: Big;
let mut t_53: u8;
let mut r_60: Tstrata_types_Result_cb6346e9;
v_51 = __f0;
t_52 = Big::S(5i64);
t_53 = __nm_blt(t_52, x_8.clone());
if (t_53) != 0 {
let mut t_54: Arc<String>;
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
t_54 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kdefd7727();
t_55 = __nm_bdec(x_8);
t_56 = __nm_cat(t_54, &*{t_55});
t_57 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kc6f75ec1();
t_58 = __nm_cat(t_56, &*{t_57});
r_60 = Tstrata_types_Result_cb6346e9 { v: Arc::new(__nm_Tstrata_types_Result_cb6346e9::C1(t_58)) };
} else {
let mut t_59: Tstrata_types_PolicyDef;
t_59 = Tstrata_types_PolicyDef { f_0: v_16, f_1: v_24, f_2: v_32, f_3: v_42, f_4: v_51 };
r_60 = Tstrata_types_Result_cb6346e9 { v: Arc::new(__nm_Tstrata_types_Result_cb6346e9::C0(t_59)) };
}
r_62 = r_60;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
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
__nm_Tstrata_types_Result_83f102d8::C1(__f0) => {
let mut v_63: Arc<String>;
v_63 = __f0;
r_64 = Tstrata_types_Result_cb6346e9 { v: Arc::new(__nm_Tstrata_types_Result_cb6346e9::C1(v_63)) };
}
_ => {
__nm_trap();
}
}
}
r_66 = r_64;
}
__nm_Tstrata_types_Result_c643d33e::C1(__f0) => {
let mut v_65: Arc<String>;
v_65 = __f0;
r_66 = Tstrata_types_Result_cb6346e9 { v: Arc::new(__nm_Tstrata_types_Result_cb6346e9::C1(v_65)) };
}
_ => {
__nm_trap();
}
}
}
r_68 = r_66;
}
__nm_Tstrata_types_Result_165047e6::C1(__f0) => {
let mut v_67: Arc<String>;
v_67 = __f0;
r_68 = Tstrata_types_Result_cb6346e9 { v: Arc::new(__nm_Tstrata_types_Result_cb6346e9::C1(v_67)) };
}
_ => {
__nm_trap();
}
}
}
r_70 = r_68;
}
__nm_Tstrata_types_Result_5d158359::C1(__f0) => {
let mut v_69: Arc<String>;
v_69 = __f0;
r_70 = Tstrata_types_Result_cb6346e9 { v: Arc::new(__nm_Tstrata_types_Result_cb6346e9::C1(v_69)) };
}
_ => {
__nm_trap();
}
}
}
r_189 = r_70;
return r_189;
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_o1(mut v_71: Tstd_Map_3e2222ea) -> Tstrata_types_Result_cb6346e9 {
let mut t_72: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_73: Arc<String>;
let mut t_74: Tstd_Option_3ee93bd4;
let mut r_77: Tstd_Option_d861ee37;
let mut x_78: Tstd_Option_d861ee37;
let mut t_79: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_80: Arc<String>;
let mut t_81: Tstd_Option_3ee93bd4;
let mut r_84: Tstd_Option_89987043;
let mut x_85: Tstd_Option_89987043;
let mut t_86: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_87: Arc<String>;
let mut t_88: Tstd_Option_3ee93bd4;
let mut r_91: Tstd_Option_e6684ec1;
let mut x_92: Tstd_Option_e6684ec1;
let mut t_93: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_94: Arc<String>;
let mut t_95: Tstd_Option_3ee93bd4;
let mut r_100: Tstd_Option_2c04f038;
let mut x_101: Tstd_Option_2c04f038;
let mut t_102: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_103: Arc<String>;
let mut t_104: Tstd_Option_3ee93bd4;
let mut r_108: Tstd_Option_ac79e080;
let mut x_109: Tstd_Option_ac79e080;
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
let mut r_188: Tstrata_types_Result_cb6346e9;
let mut r_189: Tstrata_types_Result_cb6346e9;
t_72 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_73 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k4a925994();
t_74 = k_std_map_get_a108ffd7_u(t_72, v_71.clone(), t_73);
{ let __nm_s = t_74;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_77 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kc47a1a74();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_75: Tstrata_types_Json;
let mut t_76: Tstrata_types_Result_5d158359;
v_75 = __f0;
t_76 = k_strata_kernel_json_de_types_PolicyId_b286ac58(v_75);
r_77 = Tstd_Option_d861ee37 { v: Arc::new(__nm_Tstd_Option_d861ee37::C1(t_76)) };
}
_ => {
__nm_trap();
}
}
}
x_78 = r_77;
t_79 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_80 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kcaf1d33e();
t_81 = k_std_map_get_a108ffd7_u(t_79, v_71.clone(), t_80);
{ let __nm_s = t_81;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_84 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kdddfcc52();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_82: Tstrata_types_Json;
let mut t_83: Tstrata_types_Result_165047e6;
v_82 = __f0;
t_83 = k_strata_kernel_json_de_types_RoleId_69fd356f(v_82);
r_84 = Tstd_Option_89987043 { v: Arc::new(__nm_Tstd_Option_89987043::C1(t_83)) };
}
_ => {
__nm_trap();
}
}
}
x_85 = r_84;
t_86 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_87 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k5fab2ee7();
t_88 = k_std_map_get_a108ffd7_u(t_86, v_71.clone(), t_87);
{ let __nm_s = t_88;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_91 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kd3cec351();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_89: Tstrata_types_Json;
let mut t_90: Tstrata_types_Result_c643d33e;
v_89 = __f0;
t_90 = k_strata_kernel_json_de_types_Resource_2c6aaa6f(v_89);
r_91 = Tstd_Option_e6684ec1 { v: Arc::new(__nm_Tstd_Option_e6684ec1::C1(t_90)) };
}
_ => {
__nm_trap();
}
}
}
x_92 = r_91;
t_93 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_94 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k98c5be7f();
t_95 = k_std_map_get_a108ffd7_u(t_93, v_71.clone(), t_94);
{ let __nm_s = t_95;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_100 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k6054820b();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_96: Tstrata_types_Json;
v_96 = __f0;
r_100 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_o3(v_96);
}
_ => {
__nm_trap();
}
}
}
x_101 = r_100;
t_102 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_103 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k0a69f290();
t_104 = k_std_map_get_a108ffd7_u(t_102, v_71, t_103);
{ let __nm_s = t_104;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_108 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k66bab2c7();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_105: Tstrata_types_Json;
v_105 = __f0;
r_108 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_o4(v_105);
}
_ => {
__nm_trap();
}
}
}
x_109 = r_108;
x_110 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k30b285a8();
{ let __nm_s = x_78.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d861ee37::C0 => {
r_117 = x_110;
}
__nm_Tstd_Option_d861ee37::C1(__f0) => {
let mut v_111: Tstrata_types_Result_5d158359;
v_111 = __f0.clone();
r_117 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_o5(v_111, x_110);
}
_ => {
__nm_trap();
}
}
}
x_118 = r_117;
{ let __nm_s = x_85.clone();
match &*__nm_s.v {
__nm_Tstd_Option_89987043::C0 => {
r_125 = x_118;
}
__nm_Tstd_Option_89987043::C1(__f0) => {
let mut v_119: Tstrata_types_Result_165047e6;
v_119 = __f0.clone();
r_125 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_o6(v_119, x_118);
}
_ => {
__nm_trap();
}
}
}
x_126 = r_125;
{ let __nm_s = x_92.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e6684ec1::C0 => {
r_133 = x_126;
}
__nm_Tstd_Option_e6684ec1::C1(__f0) => {
let mut v_127: Tstrata_types_Result_c643d33e;
v_127 = __f0.clone();
r_133 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_o7(v_127, x_126);
}
_ => {
__nm_trap();
}
}
}
x_134 = r_133;
{ let __nm_s = x_101.clone();
match &*__nm_s.v {
__nm_Tstd_Option_2c04f038::C0 => {
r_141 = x_134;
}
__nm_Tstd_Option_2c04f038::C1(__f0) => {
let mut v_135: Tstrata_types_Result_83f102d8;
v_135 = __f0.clone();
r_141 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_o8(v_135, x_134);
}
_ => {
__nm_trap();
}
}
}
x_142 = r_141;
{ let __nm_s = x_109.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac79e080::C0 => {
r_149 = x_142;
}
__nm_Tstd_Option_ac79e080::C1(__f0) => {
let mut v_143: Tstrata_types_Result_9f986ba3;
v_143 = __f0.clone();
r_149 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_o9(v_143, x_142);
}
_ => {
__nm_trap();
}
}
}
x_150 = r_149;
t_151 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kbcf0c404();
t_152 = t_151;
t_154 = 0u64;
t_155 = (x_150.len() as u64);
'l_L_156: loop {
__nm_tick("strata.kernel.json.de.types.PolicyDef");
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
r_160 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_o10(t_153, v_157, t_152);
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
r_188 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_o2(x_78, x_85, x_92, x_101, x_109);
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_187: Tstd_Tuple2_c93ae201;
v_187 = __f0;
r_188 = Tstrata_types_Result_cb6346e9 { v: Arc::new(__nm_Tstrata_types_Result_cb6346e9::C1(v_187.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_189 = r_188;
return r_189;
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_o10(mut t_153: Tstd_Tuple2_c93ae201, mut v_157: Tstd_Tuple2_c93ae201, mut t_152: Tstd_Option_28373926) -> Tstd_Option_28373926 {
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

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_o2(mut x_78: Tstd_Option_d861ee37, mut x_85: Tstd_Option_89987043, mut x_92: Tstd_Option_e6684ec1, mut x_101: Tstd_Option_2c04f038, mut x_109: Tstd_Option_ac79e080) -> Tstrata_types_Result_cb6346e9 {
let mut r_162: Tstrata_types_Result_5d158359;
let mut r_186: Tstrata_types_Result_cb6346e9;
let mut r_188: Tstrata_types_Result_cb6346e9;
{ let __nm_s = x_78;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d861ee37::C0 => {
r_162 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kc4fa8ac0();
}
__nm_Tstd_Option_d861ee37::C1(__f0) => {
let mut v_161: Tstrata_types_Result_5d158359;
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
__nm_Tstrata_types_Result_5d158359::C0(__f0) => {
let mut v_163: Tstrata_types_PolicyId;
let mut r_165: Tstrata_types_Result_165047e6;
let mut r_184: Tstrata_types_Result_cb6346e9;
v_163 = __f0;
{ let __nm_s = x_85;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_89987043::C0 => {
r_165 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k8bdeeae1();
}
__nm_Tstd_Option_89987043::C1(__f0) => {
let mut v_164: Tstrata_types_Result_165047e6;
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
__nm_Tstrata_types_Result_165047e6::C0(__f0) => {
let mut v_166: Tstrata_types_RoleId;
let mut r_168: Tstrata_types_Result_c643d33e;
let mut r_182: Tstrata_types_Result_cb6346e9;
v_166 = __f0;
{ let __nm_s = x_92;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e6684ec1::C0 => {
r_168 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kea58b716();
}
__nm_Tstd_Option_e6684ec1::C1(__f0) => {
let mut v_167: Tstrata_types_Result_c643d33e;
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
__nm_Tstrata_types_Result_c643d33e::C0(__f0) => {
let mut v_169: Tstrata_types_Resource;
let mut r_171: Tstrata_types_Result_83f102d8;
let mut r_180: Tstrata_types_Result_cb6346e9;
v_169 = __f0;
{ let __nm_s = x_101;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2c04f038::C0 => {
r_171 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k5f2d1af3();
}
__nm_Tstd_Option_2c04f038::C1(__f0) => {
let mut v_170: Tstrata_types_Result_83f102d8;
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
__nm_Tstrata_types_Result_83f102d8::C0(__f0) => {
let mut v_172: Tstd_Set_52c34521;
let mut r_174: Tstrata_types_Result_9f986ba3;
let mut r_178: Tstrata_types_Result_cb6346e9;
v_172 = __f0;
{ let __nm_s = x_109;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac79e080::C0 => {
r_174 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_ke315855b();
}
__nm_Tstd_Option_ac79e080::C1(__f0) => {
let mut v_173: Tstrata_types_Result_9f986ba3;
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
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
let mut v_175: Tstd_Option_28e54c83;
let mut t_176: Tstrata_types_PolicyDef;
v_175 = __f0;
t_176 = Tstrata_types_PolicyDef { f_0: v_163, f_1: v_166, f_2: v_169, f_3: v_172, f_4: v_175 };
r_178 = Tstrata_types_Result_cb6346e9 { v: Arc::new(__nm_Tstrata_types_Result_cb6346e9::C0(t_176)) };
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
let mut v_177: Arc<String>;
v_177 = __f0;
r_178 = Tstrata_types_Result_cb6346e9 { v: Arc::new(__nm_Tstrata_types_Result_cb6346e9::C1(v_177)) };
}
_ => {
__nm_trap();
}
}
}
r_180 = r_178;
}
__nm_Tstrata_types_Result_83f102d8::C1(__f0) => {
let mut v_179: Arc<String>;
v_179 = __f0;
r_180 = Tstrata_types_Result_cb6346e9 { v: Arc::new(__nm_Tstrata_types_Result_cb6346e9::C1(v_179)) };
}
_ => {
__nm_trap();
}
}
}
r_182 = r_180;
}
__nm_Tstrata_types_Result_c643d33e::C1(__f0) => {
let mut v_181: Arc<String>;
v_181 = __f0;
r_182 = Tstrata_types_Result_cb6346e9 { v: Arc::new(__nm_Tstrata_types_Result_cb6346e9::C1(v_181)) };
}
_ => {
__nm_trap();
}
}
}
r_184 = r_182;
}
__nm_Tstrata_types_Result_165047e6::C1(__f0) => {
let mut v_183: Arc<String>;
v_183 = __f0;
r_184 = Tstrata_types_Result_cb6346e9 { v: Arc::new(__nm_Tstrata_types_Result_cb6346e9::C1(v_183)) };
}
_ => {
__nm_trap();
}
}
}
r_186 = r_184;
}
__nm_Tstrata_types_Result_5d158359::C1(__f0) => {
let mut v_185: Arc<String>;
v_185 = __f0;
r_186 = Tstrata_types_Result_cb6346e9 { v: Arc::new(__nm_Tstrata_types_Result_cb6346e9::C1(v_185)) };
}
_ => {
__nm_trap();
}
}
}
r_188 = r_186;
return r_188;
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_o3(mut v_96: Tstrata_types_Json) -> Tstd_Option_2c04f038 {
let mut t_97: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>;
let mut t_98: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_5e924abe>;
let mut t_99: Tstrata_types_Result_83f102d8;
let mut r_100: Tstd_Option_2c04f038;
t_97 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_98 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_5e924abe { k_strata_kernel_json_de_types_Action_64bc68af(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_5e924abe>) };
t_99 = k_strata_kernel_json_de_distinct_set_70addb41_u(t_97, t_98, v_96);
r_100 = Tstd_Option_2c04f038 { v: Arc::new(__nm_Tstd_Option_2c04f038::C1(t_99)) };
return r_100;
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_o4(mut v_105: Tstrata_types_Json) -> Tstd_Option_ac79e080 {
let mut t_106: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>;
let mut t_107: Tstrata_types_Result_9f986ba3;
let mut r_108: Tstd_Option_ac79e080;
t_106 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_51e0da99 { k_strata_kernel_json_de_types_Expr_5fe5a722(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_51e0da99>) };
t_107 = k_strata_kernel_json_de_option_2f131468_u(t_106, v_105);
r_108 = Tstd_Option_ac79e080 { v: Arc::new(__nm_Tstd_Option_ac79e080::C1(t_107)) };
return r_108;
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_o5(mut v_111: Tstrata_types_Result_5d158359, mut x_110: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_116: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_117: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_111;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5d158359::C0(__f0) => {
r_116 = x_110;
}
__nm_Tstrata_types_Result_5d158359::C1(__f0) => {
let mut v_113: Arc<String>;
let mut t_114: Arc<String>;
let mut t_115: Tstd_Tuple2_c93ae201;
v_113 = __f0;
t_114 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k4a925994();
t_115 = Tstd_Tuple2_c93ae201 { f_0: t_114, f_1: v_113 };
r_116 = { let mut __t = x_110; let __v = t_115; __nm_push("strata.kernel.json.de.types.PolicyDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_117 = r_116;
return r_117;
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_o6(mut v_119: Tstrata_types_Result_165047e6, mut x_118: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_124: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_125: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_119;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_165047e6::C0(__f0) => {
r_124 = x_118;
}
__nm_Tstrata_types_Result_165047e6::C1(__f0) => {
let mut v_121: Arc<String>;
let mut t_122: Arc<String>;
let mut t_123: Tstd_Tuple2_c93ae201;
v_121 = __f0;
t_122 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_kcaf1d33e();
t_123 = Tstd_Tuple2_c93ae201 { f_0: t_122, f_1: v_121 };
r_124 = { let mut __t = x_118; let __v = t_123; __nm_push("strata.kernel.json.de.types.PolicyDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_125 = r_124;
return r_125;
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_o7(mut v_127: Tstrata_types_Result_c643d33e, mut x_126: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_132: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_133: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_127;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c643d33e::C0(__f0) => {
r_132 = x_126;
}
__nm_Tstrata_types_Result_c643d33e::C1(__f0) => {
let mut v_129: Arc<String>;
let mut t_130: Arc<String>;
let mut t_131: Tstd_Tuple2_c93ae201;
v_129 = __f0;
t_130 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k5fab2ee7();
t_131 = Tstd_Tuple2_c93ae201 { f_0: t_130, f_1: v_129 };
r_132 = { let mut __t = x_126; let __v = t_131; __nm_push("strata.kernel.json.de.types.PolicyDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_133 = r_132;
return r_133;
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_o8(mut v_135: Tstrata_types_Result_83f102d8, mut x_134: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_140: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_141: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_135;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_83f102d8::C0(__f0) => {
r_140 = x_134;
}
__nm_Tstrata_types_Result_83f102d8::C1(__f0) => {
let mut v_137: Arc<String>;
let mut t_138: Arc<String>;
let mut t_139: Tstd_Tuple2_c93ae201;
v_137 = __f0;
t_138 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k98c5be7f();
t_139 = Tstd_Tuple2_c93ae201 { f_0: t_138, f_1: v_137 };
r_140 = { let mut __t = x_134; let __v = t_139; __nm_push("strata.kernel.json.de.types.PolicyDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_141 = r_140;
return r_141;
}

pub fn k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_o9(mut v_143: Tstrata_types_Result_9f986ba3, mut x_142: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_148: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_149: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_143;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9f986ba3::C0(__f0) => {
r_148 = x_142;
}
__nm_Tstrata_types_Result_9f986ba3::C1(__f0) => {
let mut v_145: Arc<String>;
let mut t_146: Arc<String>;
let mut t_147: Tstd_Tuple2_c93ae201;
v_145 = __f0;
t_146 = k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd_k0a69f290();
t_147 = Tstd_Tuple2_c93ae201 { f_0: t_146, f_1: v_145 };
r_148 = { let mut __t = x_142; let __v = t_147; __nm_push("strata.kernel.json.de.types.PolicyDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_149 = r_148;
return r_149;
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_adbf4d23 {
let mut r_313: Tstrata_types_Result_adbf4d23;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_313 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_113: Tstd_Map_3e2222ea;
v_113 = __f0.clone();
r_313 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_o4(v_113);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_kce3d3a01();
r_313 = k_strata_kernel_json_de_invalid_8f169f7f_u(a0, t_0);
}
}
}
return r_313;
}

fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_k02a56648__nm_init() -> Tstrata_types_Result_d2fe202b {
let mut t_0: Tstd_Option_ac72a09a;
t_0 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
return Tstrata_types_Result_d2fe202b { v: Arc::new(__nm_Tstrata_types_Result_d2fe202b::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_k02a56648() -> Tstrata_types_Result_d2fe202b { __nm_konst(16033056733262290468u64, "k_strata_kernel_json_de_types_PublicationD_f9560b7c_k02a56648", k_strata_kernel_json_de_types_PublicationD_f9560b7c_k02a56648__nm_init) }

fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_k1fdb312c__nm_init() -> Tstd_Option_ea54bddb {
return Tstd_Option_ea54bddb { v: Arc::new(__nm_Tstd_Option_ea54bddb::C0) };
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_k1fdb312c() -> Tstd_Option_ea54bddb { __nm_konst(4368919795086963543u64, "k_strata_kernel_json_de_types_PublicationD_f9560b7c_k1fdb312c", k_strata_kernel_json_de_types_PublicationD_f9560b7c_k1fdb312c__nm_init) }

fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_k2a14c8be__nm_init() -> Tstd_Option_cd06b2a2 {
return Tstd_Option_cd06b2a2 { v: Arc::new(__nm_Tstd_Option_cd06b2a2::C0) };
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_k2a14c8be() -> Tstd_Option_cd06b2a2 { __nm_konst(17778936879225889967u64, "k_strata_kernel_json_de_types_PublicationD_f9560b7c_k2a14c8be", k_strata_kernel_json_de_types_PublicationD_f9560b7c_k2a14c8be__nm_init) }

fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_k32f4b07b__nm_init() -> Arc<String> {
return Arc::new(String::from("review_run_field"));
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_k32f4b07b() -> Arc<String> { __nm_konst(846400370338115327u64, "k_strata_kernel_json_de_types_PublicationD_f9560b7c_k32f4b07b", k_strata_kernel_json_de_types_PublicationD_f9560b7c_k32f4b07b__nm_init) }

fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_k3702b72c__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `draft`")))) };
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_k3702b72c() -> Tstrata_types_Result_bf59562b { __nm_konst(15438590356644751179u64, "k_strata_kernel_json_de_types_PublicationD_f9560b7c_k3702b72c", k_strata_kernel_json_de_types_PublicationD_f9560b7c_k3702b72c__nm_init) }

fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_k43b1b5bc__nm_init() -> Tstrata_types_Result_fda84735 {
return Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(Arc::new(String::from("invalid length 0, expected struct PublicationDef with 9 elements")))) };
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_k43b1b5bc() -> Tstrata_types_Result_fda84735 { __nm_konst(17176744503247863125u64, "k_strata_kernel_json_de_types_PublicationD_f9560b7c_k43b1b5bc", k_strata_kernel_json_de_types_PublicationD_f9560b7c_k43b1b5bc__nm_init) }

fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_k4a69682f__nm_init() -> Arc<String> {
return Arc::new(String::from("withdrawn"));
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_k4a69682f() -> Arc<String> { __nm_konst(11269007576073305352u64, "k_strata_kernel_json_de_types_PublicationD_f9560b7c_k4a69682f", k_strata_kernel_json_de_types_PublicationD_f9560b7c_k4a69682f__nm_init) }

fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_k500368de__nm_init() -> Arc<String> {
return Arc::new(String::from("review_workflow"));
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_k500368de() -> Arc<String> { __nm_konst(14306684587199815615u64, "k_strata_kernel_json_de_types_PublicationD_f9560b7c_k500368de", k_strata_kernel_json_de_types_PublicationD_f9560b7c_k500368de__nm_init) }

fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_k5627c1f3__nm_init() -> Arc<String> {
return Arc::new(String::from("state_field"));
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_k5627c1f3() -> Arc<String> { __nm_konst(3399518610665386423u64, "k_strata_kernel_json_de_types_PublicationD_f9560b7c_k5627c1f3", k_strata_kernel_json_de_types_PublicationD_f9560b7c_k5627c1f3__nm_init) }

fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_k5c696f25__nm_init() -> Tstrata_types_Result_fda84735 {
return Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(Arc::new(String::from("missing field `state_field`")))) };
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_k5c696f25() -> Tstrata_types_Result_fda84735 { __nm_konst(17013274090856366488u64, "k_strata_kernel_json_de_types_PublicationD_f9560b7c_k5c696f25", k_strata_kernel_json_de_types_PublicationD_f9560b7c_k5c696f25__nm_init) }

fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_k6fd2f885__nm_init() -> Arc<String> {
return Arc::new(String::from("draft"));
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_k6fd2f885() -> Arc<String> { __nm_konst(3386933070401946103u64, "k_strata_kernel_json_de_types_PublicationD_f9560b7c_k6fd2f885", k_strata_kernel_json_de_types_PublicationD_f9560b7c_k6fd2f885__nm_init) }

fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_k776e0259__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_k776e0259() -> Arc<String> { __nm_konst(13359783826215394720u64, "k_strata_kernel_json_de_types_PublicationD_f9560b7c_k776e0259", k_strata_kernel_json_de_types_PublicationD_f9560b7c_k776e0259__nm_init) }

fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_k79276d53__nm_init() -> Tstrata_types_Result_af9d5fe1 {
let mut t_0: Tstd_Option_e67dac91;
t_0 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
return Tstrata_types_Result_af9d5fe1 { v: Arc::new(__nm_Tstrata_types_Result_af9d5fe1::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_k79276d53() -> Tstrata_types_Result_af9d5fe1 { __nm_konst(18263629544006933527u64, "k_strata_kernel_json_de_types_PublicationD_f9560b7c_k79276d53", k_strata_kernel_json_de_types_PublicationD_f9560b7c_k79276d53__nm_init) }

fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_k7b4575a8__nm_init() -> Tstd_Option_6afa7963 {
return Tstd_Option_6afa7963 { v: Arc::new(__nm_Tstd_Option_6afa7963::C0) };
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_k7b4575a8() -> Tstd_Option_6afa7963 { __nm_konst(15920364250037839658u64, "k_strata_kernel_json_de_types_PublicationD_f9560b7c_k7b4575a8", k_strata_kernel_json_de_types_PublicationD_f9560b7c_k7b4575a8__nm_init) }

fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_k7cc63bf0__nm_init() -> Arc<String> {
return Arc::new(String::from("in_review"));
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_k7cc63bf0() -> Arc<String> { __nm_konst(9969052183345109403u64, "k_strata_kernel_json_de_types_PublicationD_f9560b7c_k7cc63bf0", k_strata_kernel_json_de_types_PublicationD_f9560b7c_k7cc63bf0__nm_init) }

fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_k7f00c88f__nm_init() -> Tstd_Option_6f661010 {
return Tstd_Option_6f661010 { v: Arc::new(__nm_Tstd_Option_6f661010::C0) };
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_k7f00c88f() -> Tstd_Option_6f661010 { __nm_konst(9124417603676136514u64, "k_strata_kernel_json_de_types_PublicationD_f9560b7c_k7f00c88f", k_strata_kernel_json_de_types_PublicationD_f9560b7c_k7f00c88f__nm_init) }

fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_k8d23db8f__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_k8d23db8f() -> Arc<String> { __nm_konst(11807234117398617664u64, "k_strata_kernel_json_de_types_PublicationD_f9560b7c_k8d23db8f", k_strata_kernel_json_de_types_PublicationD_f9560b7c_k8d23db8f__nm_init) }

fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_ka1446052__nm_init() -> Tstd_Option_f2e77094 {
return Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C0) };
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_ka1446052() -> Tstd_Option_f2e77094 { __nm_konst(5856613850870563397u64, "k_strata_kernel_json_de_types_PublicationD_f9560b7c_ka1446052", k_strata_kernel_json_de_types_PublicationD_f9560b7c_ka1446052__nm_init) }

fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_ka2f073e6__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("invalid length 2, expected struct PublicationDef with 9 elements")))) };
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_ka2f073e6() -> Tstrata_types_Result_bf59562b { __nm_konst(14668808254829335193u64, "k_strata_kernel_json_de_types_PublicationD_f9560b7c_ka2f073e6", k_strata_kernel_json_de_types_PublicationD_f9560b7c_ka2f073e6__nm_init) }

fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_ka9f178e2__nm_init() -> Arc<String> {
return Arc::new(String::from("approved"));
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_ka9f178e2() -> Arc<String> { __nm_konst(3883590390105161201u64, "k_strata_kernel_json_de_types_PublicationD_f9560b7c_ka9f178e2", k_strata_kernel_json_de_types_PublicationD_f9560b7c_ka9f178e2__nm_init) }

fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_kab8cba02__nm_init() -> Arc<String> {
return Arc::new(String::from("published"));
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_kab8cba02() -> Arc<String> { __nm_konst(7140283667535999183u64, "k_strata_kernel_json_de_types_PublicationD_f9560b7c_kab8cba02", k_strata_kernel_json_de_types_PublicationD_f9560b7c_kab8cba02__nm_init) }

fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_kb472aeca__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `withdrawn`")))) };
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_kb472aeca() -> Tstrata_types_Result_bf59562b { __nm_konst(9568751103871884038u64, "k_strata_kernel_json_de_types_PublicationD_f9560b7c_kb472aeca", k_strata_kernel_json_de_types_PublicationD_f9560b7c_kb472aeca__nm_init) }

fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_kbda2f4f9__nm_init() -> Arc<String> {
return Arc::new(String::from("time_field"));
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_kbda2f4f9() -> Arc<String> { __nm_konst(7975443210553482235u64, "k_strata_kernel_json_de_types_PublicationD_f9560b7c_kbda2f4f9", k_strata_kernel_json_de_types_PublicationD_f9560b7c_kbda2f4f9__nm_init) }

fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_kcd94ba19__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_kcd94ba19() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(1062631386157440104u64, "k_strata_kernel_json_de_types_PublicationD_f9560b7c_kcd94ba19", k_strata_kernel_json_de_types_PublicationD_f9560b7c_kcd94ba19__nm_init) }

fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_kce3d3a01__nm_init() -> Arc<String> {
return Arc::new(String::from("struct PublicationDef"));
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_kce3d3a01() -> Arc<String> { __nm_konst(8529972119563390532u64, "k_strata_kernel_json_de_types_PublicationD_f9560b7c_kce3d3a01", k_strata_kernel_json_de_types_PublicationD_f9560b7c_kce3d3a01__nm_init) }

fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_kdc4d07dd__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `published`")))) };
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_kdc4d07dd() -> Tstrata_types_Result_bf59562b { __nm_konst(12244454177195477090u64, "k_strata_kernel_json_de_types_PublicationD_f9560b7c_kdc4d07dd", k_strata_kernel_json_de_types_PublicationD_f9560b7c_kdc4d07dd__nm_init) }

fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_ke8a8a151__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("invalid length 1, expected struct PublicationDef with 9 elements")))) };
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_ke8a8a151() -> Tstrata_types_Result_bf59562b { __nm_konst(11551028893402073558u64, "k_strata_kernel_json_de_types_PublicationD_f9560b7c_ke8a8a151", k_strata_kernel_json_de_types_PublicationD_f9560b7c_ke8a8a151__nm_init) }

fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_keabf8532__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("invalid length 3, expected struct PublicationDef with 9 elements")))) };
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_keabf8532() -> Tstrata_types_Result_bf59562b { __nm_konst(35910190277020695u64, "k_strata_kernel_json_de_types_PublicationD_f9560b7c_keabf8532", k_strata_kernel_json_de_types_PublicationD_f9560b7c_keabf8532__nm_init) }

fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_kf5b4eff3__nm_init() -> Tstrata_types_Result_a266d81e {
let mut t_0: Tstd_Option_95a49c0d;
t_0 = Tstd_Option_95a49c0d { v: Arc::new(__nm_Tstd_Option_95a49c0d::C0) };
return Tstrata_types_Result_a266d81e { v: Arc::new(__nm_Tstrata_types_Result_a266d81e::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_kf5b4eff3() -> Tstrata_types_Result_a266d81e { __nm_konst(6861664640059711711u64, "k_strata_kernel_json_de_types_PublicationD_f9560b7c_kf5b4eff3", k_strata_kernel_json_de_types_PublicationD_f9560b7c_kf5b4eff3__nm_init) }

fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_kfa2e0b4d__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_kfa2e0b4d() -> Tstd_Option_28373926 { __nm_konst(296133455637604639u64, "k_strata_kernel_json_de_types_PublicationD_f9560b7c_kfa2e0b4d", k_strata_kernel_json_de_types_PublicationD_f9560b7c_kfa2e0b4d__nm_init) }

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_adbf4d23 {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_fda84735;
let mut x_15: Tstrata_types_Result_fda84735;
let mut r_112: Tstrata_types_Result_adbf4d23;
let mut r_313: Tstrata_types_Result_adbf4d23;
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
__nm_fail("strata.kernel.json.de.types.PublicationDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_types_FieldId_b1ab4992(t_13);
} else {
r_14 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_k43b1b5bc();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
let mut v_16: Tstrata_types_FieldId;
v_16 = __f0;
r_112 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_o1(x_8, v_7, v_16);
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
let mut v_111: Arc<String>;
v_111 = __f0;
r_112 = Tstrata_types_Result_adbf4d23 { v: Arc::new(__nm_Tstrata_types_Result_adbf4d23::C1(v_111)) };
}
_ => {
__nm_trap();
}
}
}
r_313 = r_112;
return r_313;
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_o1(mut x_8: Big, mut v_7: Arc<Vec<Tstrata_types_Json>>, mut v_16: Tstrata_types_FieldId) -> Tstrata_types_Result_adbf4d23 {
let mut t_17: Big;
let mut t_18: u8;
let mut r_22: Tstrata_types_Result_bf59562b;
let mut x_23: Tstrata_types_Result_bf59562b;
let mut r_110: Tstrata_types_Result_adbf4d23;
let mut r_112: Tstrata_types_Result_adbf4d23;
t_17 = Big::S(1i64);
t_18 = __nm_blt(t_17, x_8.clone());
if (t_18) != 0 {
let mut t_19: Big;
let mut t_20: Big;
let mut t_21: Tstrata_types_Json;
t_19 = Big::S(1i64);
t_20 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_19.clone(), Big::S(0i64))) | (__nm_ble(t_20, t_19.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.PublicationDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_21 = v_7[__nm_ix(((__nm_btos(t_19)) as u64))].clone();
r_22 = k_strata_kernel_json_de_str_172dcb3a(t_21);
} else {
r_22 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_ke8a8a151();
}
x_23 = r_22;
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_24: Arc<String>;
v_24 = __f0;
r_110 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_o2(x_8, v_7, v_16, v_24);
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_109: Arc<String>;
v_109 = __f0;
r_110 = Tstrata_types_Result_adbf4d23 { v: Arc::new(__nm_Tstrata_types_Result_adbf4d23::C1(v_109)) };
}
_ => {
__nm_trap();
}
}
}
r_112 = r_110;
return r_112;
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_o10(mut v_177: Tstrata_types_Json) -> Tstd_Option_cd06b2a2 {
let mut t_178: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_179: Tstrata_types_Result_af9d5fe1;
let mut r_180: Tstd_Option_cd06b2a2;
t_178 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_179 = k_strata_kernel_json_de_option_4b37a427_u(t_178, v_177);
r_180 = Tstd_Option_cd06b2a2 { v: Arc::new(__nm_Tstd_Option_cd06b2a2::C1(t_179)) };
return r_180;
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_o11(mut v_183: Tstrata_types_Result_fda84735, mut x_182: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_188: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_189: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_183;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
r_188 = x_182;
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
let mut v_185: Arc<String>;
let mut t_186: Arc<String>;
let mut t_187: Tstd_Tuple2_c93ae201;
v_185 = __f0;
t_186 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_k5627c1f3();
t_187 = Tstd_Tuple2_c93ae201 { f_0: t_186, f_1: v_185 };
r_188 = { let mut __t = x_182; let __v = t_187; __nm_push("strata.kernel.json.de.types.PublicationDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_189 = r_188;
return r_189;
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_o12(mut v_191: Tstrata_types_Result_bf59562b, mut x_190: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_196: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_197: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_191;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_196 = x_190;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_193: Arc<String>;
let mut t_194: Arc<String>;
let mut t_195: Tstd_Tuple2_c93ae201;
v_193 = __f0;
t_194 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_k6fd2f885();
t_195 = Tstd_Tuple2_c93ae201 { f_0: t_194, f_1: v_193 };
r_196 = { let mut __t = x_190; let __v = t_195; __nm_push("strata.kernel.json.de.types.PublicationDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_197 = r_196;
return r_197;
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_o13(mut v_199: Tstrata_types_Result_bf59562b, mut x_198: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_204: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_205: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_199;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_204 = x_198;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_201: Arc<String>;
let mut t_202: Arc<String>;
let mut t_203: Tstd_Tuple2_c93ae201;
v_201 = __f0;
t_202 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_kab8cba02();
t_203 = Tstd_Tuple2_c93ae201 { f_0: t_202, f_1: v_201 };
r_204 = { let mut __t = x_198; let __v = t_203; __nm_push("strata.kernel.json.de.types.PublicationDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_205 = r_204;
return r_205;
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_o14(mut v_207: Tstrata_types_Result_bf59562b, mut x_206: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_212: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_213: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_207;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_212 = x_206;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_209: Arc<String>;
let mut t_210: Arc<String>;
let mut t_211: Tstd_Tuple2_c93ae201;
v_209 = __f0;
t_210 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_k4a69682f();
t_211 = Tstd_Tuple2_c93ae201 { f_0: t_210, f_1: v_209 };
r_212 = { let mut __t = x_206; let __v = t_211; __nm_push("strata.kernel.json.de.types.PublicationDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_213 = r_212;
return r_213;
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_o15(mut v_215: Tstrata_types_Result_d2fe202b, mut x_214: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_220: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_221: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_215;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d2fe202b::C0(__f0) => {
r_220 = x_214;
}
__nm_Tstrata_types_Result_d2fe202b::C1(__f0) => {
let mut v_217: Arc<String>;
let mut t_218: Arc<String>;
let mut t_219: Tstd_Tuple2_c93ae201;
v_217 = __f0;
t_218 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_k7cc63bf0();
t_219 = Tstd_Tuple2_c93ae201 { f_0: t_218, f_1: v_217 };
r_220 = { let mut __t = x_214; let __v = t_219; __nm_push("strata.kernel.json.de.types.PublicationDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_221 = r_220;
return r_221;
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_o16(mut v_223: Tstrata_types_Result_d2fe202b, mut x_222: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_228: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_229: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_223;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d2fe202b::C0(__f0) => {
r_228 = x_222;
}
__nm_Tstrata_types_Result_d2fe202b::C1(__f0) => {
let mut v_225: Arc<String>;
let mut t_226: Arc<String>;
let mut t_227: Tstd_Tuple2_c93ae201;
v_225 = __f0;
t_226 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_ka9f178e2();
t_227 = Tstd_Tuple2_c93ae201 { f_0: t_226, f_1: v_225 };
r_228 = { let mut __t = x_222; let __v = t_227; __nm_push("strata.kernel.json.de.types.PublicationDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_229 = r_228;
return r_229;
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_o17(mut v_231: Tstrata_types_Result_af9d5fe1, mut x_230: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_236: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_237: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_231;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
r_236 = x_230;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_233: Arc<String>;
let mut t_234: Arc<String>;
let mut t_235: Tstd_Tuple2_c93ae201;
v_233 = __f0;
t_234 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_kbda2f4f9();
t_235 = Tstd_Tuple2_c93ae201 { f_0: t_234, f_1: v_233 };
r_236 = { let mut __t = x_230; let __v = t_235; __nm_push("strata.kernel.json.de.types.PublicationDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_237 = r_236;
return r_237;
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_o18(mut v_239: Tstrata_types_Result_a266d81e, mut x_238: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_244: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_245: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_239;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a266d81e::C0(__f0) => {
r_244 = x_238;
}
__nm_Tstrata_types_Result_a266d81e::C1(__f0) => {
let mut v_241: Arc<String>;
let mut t_242: Arc<String>;
let mut t_243: Tstd_Tuple2_c93ae201;
v_241 = __f0;
t_242 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_k500368de();
t_243 = Tstd_Tuple2_c93ae201 { f_0: t_242, f_1: v_241 };
r_244 = { let mut __t = x_238; let __v = t_243; __nm_push("strata.kernel.json.de.types.PublicationDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_245 = r_244;
return r_245;
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_o19(mut v_247: Tstrata_types_Result_af9d5fe1, mut x_246: Arc<Vec<Tstd_Tuple2_c93ae201>>) -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
let mut r_252: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_253: Arc<Vec<Tstd_Tuple2_c93ae201>>;
{ let __nm_s = v_247;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
r_252 = x_246;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_249: Arc<String>;
let mut t_250: Arc<String>;
let mut t_251: Tstd_Tuple2_c93ae201;
v_249 = __f0;
t_250 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_k32f4b07b();
t_251 = Tstd_Tuple2_c93ae201 { f_0: t_250, f_1: v_249 };
r_252 = { let mut __t = x_246; let __v = t_251; __nm_push("strata.kernel.json.de.types.PublicationDef", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_253 = r_252;
return r_253;
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_o2(mut x_8: Big, mut v_7: Arc<Vec<Tstrata_types_Json>>, mut v_16: Tstrata_types_FieldId, mut v_24: Arc<String>) -> Tstrata_types_Result_adbf4d23 {
let mut t_25: Big;
let mut t_26: u8;
let mut r_30: Tstrata_types_Result_bf59562b;
let mut x_31: Tstrata_types_Result_bf59562b;
let mut r_108: Tstrata_types_Result_adbf4d23;
let mut r_110: Tstrata_types_Result_adbf4d23;
t_25 = Big::S(2i64);
t_26 = __nm_blt(t_25, x_8.clone());
if (t_26) != 0 {
let mut t_27: Big;
let mut t_28: Big;
let mut t_29: Tstrata_types_Json;
t_27 = Big::S(2i64);
t_28 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_27.clone(), Big::S(0i64))) | (__nm_ble(t_28, t_27.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.PublicationDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_29 = v_7[__nm_ix(((__nm_btos(t_27)) as u64))].clone();
r_30 = k_strata_kernel_json_de_str_172dcb3a(t_29);
} else {
r_30 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_ka2f073e6();
}
x_31 = r_30;
{ let __nm_s = x_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_32: Arc<String>;
v_32 = __f0;
r_108 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_o3(x_8, v_7, v_16, v_24, v_32);
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_107: Arc<String>;
v_107 = __f0;
r_108 = Tstrata_types_Result_adbf4d23 { v: Arc::new(__nm_Tstrata_types_Result_adbf4d23::C1(v_107)) };
}
_ => {
__nm_trap();
}
}
}
r_110 = r_108;
return r_110;
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_o20(mut t_257: Tstd_Tuple2_c93ae201, mut v_261: Tstd_Tuple2_c93ae201, mut t_256: Tstd_Option_28373926) -> Tstd_Option_28373926 {
let mut t_262: u8;
let mut r_263: Tstd_Option_28373926;
let mut r_264: Tstd_Option_28373926;
t_262 = __nm_slt(&*{t_257.f_0.clone()}, &*{v_261.f_0});
if (t_262) != 0 {
r_263 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_257)) };
} else {
r_263 = t_256;
}
r_264 = r_263;
return r_264;
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_o3(mut x_8: Big, mut v_7: Arc<Vec<Tstrata_types_Json>>, mut v_16: Tstrata_types_FieldId, mut v_24: Arc<String>, mut v_32: Arc<String>) -> Tstrata_types_Result_adbf4d23 {
let mut t_33: Big;
let mut t_34: u8;
let mut r_38: Tstrata_types_Result_bf59562b;
let mut x_39: Tstrata_types_Result_bf59562b;
let mut r_106: Tstrata_types_Result_adbf4d23;
let mut r_108: Tstrata_types_Result_adbf4d23;
t_33 = Big::S(3i64);
t_34 = __nm_blt(t_33, x_8.clone());
if (t_34) != 0 {
let mut t_35: Big;
let mut t_36: Big;
let mut t_37: Tstrata_types_Json;
t_35 = Big::S(3i64);
t_36 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_35.clone(), Big::S(0i64))) | (__nm_ble(t_36, t_35.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.PublicationDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_37 = v_7[__nm_ix(((__nm_btos(t_35)) as u64))].clone();
r_38 = k_strata_kernel_json_de_str_172dcb3a(t_37);
} else {
r_38 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_keabf8532();
}
x_39 = r_38;
{ let __nm_s = x_39;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_40: Arc<String>;
let mut t_41: Big;
let mut t_42: u8;
let mut r_47: Tstrata_types_Result_d2fe202b;
let mut x_48: Tstrata_types_Result_d2fe202b;
let mut r_104: Tstrata_types_Result_adbf4d23;
v_40 = __f0;
t_41 = Big::S(4i64);
t_42 = __nm_blt(t_41, x_8.clone());
if (t_42) != 0 {
let mut t_43: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_44: Big;
let mut t_45: Big;
let mut t_46: Tstrata_types_Json;
t_43 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_44 = Big::S(4i64);
t_45 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_44.clone(), Big::S(0i64))) | (__nm_ble(t_45, t_44.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.PublicationDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_46 = v_7[__nm_ix(((__nm_btos(t_44)) as u64))].clone();
r_47 = k_strata_kernel_json_de_option_67999e6b_u(t_43, t_46);
} else {
r_47 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_k02a56648();
}
x_48 = r_47;
{ let __nm_s = x_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d2fe202b::C0(__f0) => {
let mut v_49: Tstd_Option_ac72a09a;
let mut t_50: Big;
let mut t_51: u8;
let mut r_56: Tstrata_types_Result_d2fe202b;
let mut x_57: Tstrata_types_Result_d2fe202b;
let mut r_102: Tstrata_types_Result_adbf4d23;
v_49 = __f0;
t_50 = Big::S(5i64);
t_51 = __nm_blt(t_50, x_8.clone());
if (t_51) != 0 {
let mut t_52: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_53: Big;
let mut t_54: Big;
let mut t_55: Tstrata_types_Json;
t_52 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_53 = Big::S(5i64);
t_54 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_53.clone(), Big::S(0i64))) | (__nm_ble(t_54, t_53.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.PublicationDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_55 = v_7[__nm_ix(((__nm_btos(t_53)) as u64))].clone();
r_56 = k_strata_kernel_json_de_option_67999e6b_u(t_52, t_55);
} else {
r_56 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_k02a56648();
}
x_57 = r_56;
{ let __nm_s = x_57;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d2fe202b::C0(__f0) => {
let mut v_58: Tstd_Option_ac72a09a;
let mut t_59: Big;
let mut t_60: u8;
let mut r_65: Tstrata_types_Result_af9d5fe1;
let mut x_66: Tstrata_types_Result_af9d5fe1;
let mut r_100: Tstrata_types_Result_adbf4d23;
v_58 = __f0;
t_59 = Big::S(6i64);
t_60 = __nm_blt(t_59, x_8.clone());
if (t_60) != 0 {
let mut t_61: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_62: Big;
let mut t_63: Big;
let mut t_64: Tstrata_types_Json;
t_61 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_62 = Big::S(6i64);
t_63 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_62.clone(), Big::S(0i64))) | (__nm_ble(t_63, t_62.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.PublicationDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_64 = v_7[__nm_ix(((__nm_btos(t_62)) as u64))].clone();
r_65 = k_strata_kernel_json_de_option_4b37a427_u(t_61, t_64);
} else {
r_65 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_k79276d53();
}
x_66 = r_65;
{ let __nm_s = x_66;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
let mut v_67: Tstd_Option_e67dac91;
let mut t_68: Big;
let mut t_69: u8;
let mut r_74: Tstrata_types_Result_a266d81e;
let mut x_75: Tstrata_types_Result_a266d81e;
let mut r_98: Tstrata_types_Result_adbf4d23;
v_67 = __f0;
t_68 = Big::S(7i64);
t_69 = __nm_blt(t_68, x_8.clone());
if (t_69) != 0 {
let mut t_70: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_d86628b4>;
let mut t_71: Big;
let mut t_72: Big;
let mut t_73: Tstrata_types_Json;
t_70 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_d86628b4 { k_strata_kernel_json_de_types_WorkflowId_4cd8060c(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_d86628b4>) };
t_71 = Big::S(7i64);
t_72 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_71.clone(), Big::S(0i64))) | (__nm_ble(t_72, t_71.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.PublicationDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_73 = v_7[__nm_ix(((__nm_btos(t_71)) as u64))].clone();
r_74 = k_strata_kernel_json_de_option_152c8352_u(t_70, t_73);
} else {
r_74 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_kf5b4eff3();
}
x_75 = r_74;
{ let __nm_s = x_75;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a266d81e::C0(__f0) => {
let mut v_76: Tstd_Option_95a49c0d;
let mut t_77: Big;
let mut t_78: u8;
let mut r_83: Tstrata_types_Result_af9d5fe1;
let mut x_84: Tstrata_types_Result_af9d5fe1;
let mut r_96: Tstrata_types_Result_adbf4d23;
v_76 = __f0;
t_77 = Big::S(8i64);
t_78 = __nm_blt(t_77, x_8.clone());
if (t_78) != 0 {
let mut t_79: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_80: Big;
let mut t_81: Big;
let mut t_82: Tstrata_types_Json;
t_79 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_80 = Big::S(8i64);
t_81 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_80.clone(), Big::S(0i64))) | (__nm_ble(t_81, t_80.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.PublicationDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_82 = {v_7}[__nm_ix(((__nm_btos(t_80)) as u64))].clone();
r_83 = k_strata_kernel_json_de_option_4b37a427_u(t_79, t_82);
} else {
r_83 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_k79276d53();
}
x_84 = r_83;
{ let __nm_s = x_84;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
let mut v_85: Tstd_Option_e67dac91;
let mut t_86: Big;
let mut t_87: u8;
let mut r_94: Tstrata_types_Result_adbf4d23;
v_85 = __f0;
t_86 = Big::S(9i64);
t_87 = __nm_blt(t_86, x_8.clone());
if (t_87) != 0 {
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut t_90: Arc<String>;
let mut t_91: Arc<String>;
let mut t_92: Arc<String>;
t_88 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_k776e0259();
t_89 = __nm_bdec(x_8);
t_90 = __nm_cat(t_88, &*{t_89});
t_91 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_k8d23db8f();
t_92 = __nm_cat(t_90, &*{t_91});
r_94 = Tstrata_types_Result_adbf4d23 { v: Arc::new(__nm_Tstrata_types_Result_adbf4d23::C1(t_92)) };
} else {
let mut t_93: Tstrata_types_PublicationDef;
t_93 = Tstrata_types_PublicationDef { f_0: v_16, f_1: v_24, f_2: v_32, f_3: v_40, f_4: v_49, f_5: v_58, f_6: v_67, f_7: v_76, f_8: v_85 };
r_94 = Tstrata_types_Result_adbf4d23 { v: Arc::new(__nm_Tstrata_types_Result_adbf4d23::C0(t_93)) };
}
r_96 = r_94;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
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
__nm_Tstrata_types_Result_a266d81e::C1(__f0) => {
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
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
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
}
__nm_Tstrata_types_Result_d2fe202b::C1(__f0) => {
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
}
__nm_Tstrata_types_Result_d2fe202b::C1(__f0) => {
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
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_105: Arc<String>;
v_105 = __f0;
r_106 = Tstrata_types_Result_adbf4d23 { v: Arc::new(__nm_Tstrata_types_Result_adbf4d23::C1(v_105)) };
}
_ => {
__nm_trap();
}
}
}
r_108 = r_106;
return r_108;
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_o4(mut v_113: Tstd_Map_3e2222ea) -> Tstrata_types_Result_adbf4d23 {
let mut t_114: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_115: Arc<String>;
let mut t_116: Tstd_Option_3ee93bd4;
let mut r_119: Tstd_Option_ea54bddb;
let mut x_120: Tstd_Option_ea54bddb;
let mut t_121: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_122: Arc<String>;
let mut t_123: Tstd_Option_3ee93bd4;
let mut r_126: Tstd_Option_f2e77094;
let mut x_127: Tstd_Option_f2e77094;
let mut t_128: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_129: Arc<String>;
let mut t_130: Tstd_Option_3ee93bd4;
let mut r_133: Tstd_Option_f2e77094;
let mut x_134: Tstd_Option_f2e77094;
let mut t_135: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_136: Arc<String>;
let mut t_137: Tstd_Option_3ee93bd4;
let mut r_140: Tstd_Option_f2e77094;
let mut x_141: Tstd_Option_f2e77094;
let mut t_142: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_143: Arc<String>;
let mut t_144: Tstd_Option_3ee93bd4;
let mut r_148: Tstd_Option_6afa7963;
let mut x_149: Tstd_Option_6afa7963;
let mut t_150: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_151: Arc<String>;
let mut t_152: Tstd_Option_3ee93bd4;
let mut r_156: Tstd_Option_6afa7963;
let mut x_157: Tstd_Option_6afa7963;
let mut t_158: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_159: Arc<String>;
let mut t_160: Tstd_Option_3ee93bd4;
let mut r_164: Tstd_Option_cd06b2a2;
let mut x_165: Tstd_Option_cd06b2a2;
let mut t_166: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_167: Arc<String>;
let mut t_168: Tstd_Option_3ee93bd4;
let mut r_172: Tstd_Option_6f661010;
let mut x_173: Tstd_Option_6f661010;
let mut t_174: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_175: Arc<String>;
let mut t_176: Tstd_Option_3ee93bd4;
let mut r_180: Tstd_Option_cd06b2a2;
let mut x_181: Tstd_Option_cd06b2a2;
let mut x_182: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_189: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_190: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_197: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_198: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_205: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_206: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_213: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_214: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_221: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_222: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_229: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_230: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_237: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_238: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_245: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_246: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_253: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_254: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_255: Tstd_Option_28373926;
let mut t_256: Tstd_Option_28373926;
let mut t_258: u64;
let mut t_259: u64;
let mut r_312: Tstrata_types_Result_adbf4d23;
let mut r_313: Tstrata_types_Result_adbf4d23;
t_114 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_115 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_k5627c1f3();
t_116 = k_std_map_get_a108ffd7_u(t_114, v_113.clone(), t_115);
{ let __nm_s = t_116;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_119 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_k1fdb312c();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_117: Tstrata_types_Json;
let mut t_118: Tstrata_types_Result_fda84735;
v_117 = __f0;
t_118 = k_strata_kernel_json_de_types_FieldId_b1ab4992(v_117);
r_119 = Tstd_Option_ea54bddb { v: Arc::new(__nm_Tstd_Option_ea54bddb::C1(t_118)) };
}
_ => {
__nm_trap();
}
}
}
x_120 = r_119;
t_121 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_122 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_k6fd2f885();
t_123 = k_std_map_get_a108ffd7_u(t_121, v_113.clone(), t_122);
{ let __nm_s = t_123;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_126 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_ka1446052();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_124: Tstrata_types_Json;
let mut t_125: Tstrata_types_Result_bf59562b;
v_124 = __f0;
t_125 = k_strata_kernel_json_de_str_172dcb3a(v_124);
r_126 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_125)) };
}
_ => {
__nm_trap();
}
}
}
x_127 = r_126;
t_128 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_129 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_kab8cba02();
t_130 = k_std_map_get_a108ffd7_u(t_128, v_113.clone(), t_129);
{ let __nm_s = t_130;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_133 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_ka1446052();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_131: Tstrata_types_Json;
let mut t_132: Tstrata_types_Result_bf59562b;
v_131 = __f0;
t_132 = k_strata_kernel_json_de_str_172dcb3a(v_131);
r_133 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_132)) };
}
_ => {
__nm_trap();
}
}
}
x_134 = r_133;
t_135 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_136 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_k4a69682f();
t_137 = k_std_map_get_a108ffd7_u(t_135, v_113.clone(), t_136);
{ let __nm_s = t_137;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_140 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_ka1446052();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_138: Tstrata_types_Json;
let mut t_139: Tstrata_types_Result_bf59562b;
v_138 = __f0;
t_139 = k_strata_kernel_json_de_str_172dcb3a(v_138);
r_140 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_139)) };
}
_ => {
__nm_trap();
}
}
}
x_141 = r_140;
t_142 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_143 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_k7cc63bf0();
t_144 = k_std_map_get_a108ffd7_u(t_142, v_113.clone(), t_143);
{ let __nm_s = t_144;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_148 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_k7b4575a8();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_145: Tstrata_types_Json;
v_145 = __f0;
r_148 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_o6(v_145);
}
_ => {
__nm_trap();
}
}
}
x_149 = r_148;
t_150 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_151 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_ka9f178e2();
t_152 = k_std_map_get_a108ffd7_u(t_150, v_113.clone(), t_151);
{ let __nm_s = t_152;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_156 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_k7b4575a8();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_153: Tstrata_types_Json;
v_153 = __f0;
r_156 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_o7(v_153);
}
_ => {
__nm_trap();
}
}
}
x_157 = r_156;
t_158 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_159 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_kbda2f4f9();
t_160 = k_std_map_get_a108ffd7_u(t_158, v_113.clone(), t_159);
{ let __nm_s = t_160;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_164 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_k2a14c8be();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_161: Tstrata_types_Json;
v_161 = __f0;
r_164 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_o8(v_161);
}
_ => {
__nm_trap();
}
}
}
x_165 = r_164;
t_166 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_167 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_k500368de();
t_168 = k_std_map_get_a108ffd7_u(t_166, v_113.clone(), t_167);
{ let __nm_s = t_168;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_172 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_k7f00c88f();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_169: Tstrata_types_Json;
v_169 = __f0;
r_172 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_o9(v_169);
}
_ => {
__nm_trap();
}
}
}
x_173 = r_172;
t_174 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_175 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_k32f4b07b();
t_176 = k_std_map_get_a108ffd7_u(t_174, v_113, t_175);
{ let __nm_s = t_176;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_180 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_k2a14c8be();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_177: Tstrata_types_Json;
v_177 = __f0;
r_180 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_o10(v_177);
}
_ => {
__nm_trap();
}
}
}
x_181 = r_180;
x_182 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_kcd94ba19();
{ let __nm_s = x_120.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ea54bddb::C0 => {
r_189 = x_182;
}
__nm_Tstd_Option_ea54bddb::C1(__f0) => {
let mut v_183: Tstrata_types_Result_fda84735;
v_183 = __f0.clone();
r_189 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_o11(v_183, x_182);
}
_ => {
__nm_trap();
}
}
}
x_190 = r_189;
{ let __nm_s = x_127.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_197 = x_190;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_191: Tstrata_types_Result_bf59562b;
v_191 = __f0.clone();
r_197 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_o12(v_191, x_190);
}
_ => {
__nm_trap();
}
}
}
x_198 = r_197;
{ let __nm_s = x_134.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_205 = x_198;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_199: Tstrata_types_Result_bf59562b;
v_199 = __f0.clone();
r_205 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_o13(v_199, x_198);
}
_ => {
__nm_trap();
}
}
}
x_206 = r_205;
{ let __nm_s = x_141.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_213 = x_206;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_207: Tstrata_types_Result_bf59562b;
v_207 = __f0.clone();
r_213 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_o14(v_207, x_206);
}
_ => {
__nm_trap();
}
}
}
x_214 = r_213;
{ let __nm_s = x_149.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6afa7963::C0 => {
r_221 = x_214;
}
__nm_Tstd_Option_6afa7963::C1(__f0) => {
let mut v_215: Tstrata_types_Result_d2fe202b;
v_215 = __f0.clone();
r_221 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_o15(v_215, x_214);
}
_ => {
__nm_trap();
}
}
}
x_222 = r_221;
{ let __nm_s = x_157.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6afa7963::C0 => {
r_229 = x_222;
}
__nm_Tstd_Option_6afa7963::C1(__f0) => {
let mut v_223: Tstrata_types_Result_d2fe202b;
v_223 = __f0.clone();
r_229 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_o16(v_223, x_222);
}
_ => {
__nm_trap();
}
}
}
x_230 = r_229;
{ let __nm_s = x_165.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cd06b2a2::C0 => {
r_237 = x_230;
}
__nm_Tstd_Option_cd06b2a2::C1(__f0) => {
let mut v_231: Tstrata_types_Result_af9d5fe1;
v_231 = __f0.clone();
r_237 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_o17(v_231, x_230);
}
_ => {
__nm_trap();
}
}
}
x_238 = r_237;
{ let __nm_s = x_173.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6f661010::C0 => {
r_245 = x_238;
}
__nm_Tstd_Option_6f661010::C1(__f0) => {
let mut v_239: Tstrata_types_Result_a266d81e;
v_239 = __f0.clone();
r_245 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_o18(v_239, x_238);
}
_ => {
__nm_trap();
}
}
}
x_246 = r_245;
{ let __nm_s = x_181.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cd06b2a2::C0 => {
r_253 = x_246;
}
__nm_Tstd_Option_cd06b2a2::C1(__f0) => {
let mut v_247: Tstrata_types_Result_af9d5fe1;
v_247 = __f0.clone();
r_253 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_o19(v_247, x_246);
}
_ => {
__nm_trap();
}
}
}
x_254 = r_253;
t_255 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_kfa2e0b4d();
t_256 = t_255;
t_258 = 0u64;
t_259 = (x_254.len() as u64);
'l_L_260: loop {
__nm_tick("strata.kernel.json.de.types.PublicationDef");
let mut t_257: Tstd_Tuple2_c93ae201;
let mut r_264: Tstd_Option_28373926;
if ((((t_258) >= (t_259)) as u8)) != 0 {
break 'l_L_260;
} else {
}
t_257 = x_254[__nm_ix(t_258)].clone();
{ let __nm_s = t_256.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_264 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_257)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_261: Tstd_Tuple2_c93ae201;
v_261 = __f0.clone();
r_264 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_o20(t_257, v_261, t_256);
}
_ => {
__nm_trap();
}
}
}
t_256 = r_264;
t_258 = (t_258).wrapping_add(1u64);
}
{ let __nm_s = t_256;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
r_312 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_o5(x_120, x_127, x_134, x_141, x_149, x_157, x_165, x_173, x_181);
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_311: Tstd_Tuple2_c93ae201;
v_311 = __f0;
r_312 = Tstrata_types_Result_adbf4d23 { v: Arc::new(__nm_Tstrata_types_Result_adbf4d23::C1(v_311.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_313 = r_312;
return r_313;
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_o5(mut x_120: Tstd_Option_ea54bddb, mut x_127: Tstd_Option_f2e77094, mut x_134: Tstd_Option_f2e77094, mut x_141: Tstd_Option_f2e77094, mut x_149: Tstd_Option_6afa7963, mut x_157: Tstd_Option_6afa7963, mut x_165: Tstd_Option_cd06b2a2, mut x_173: Tstd_Option_6f661010, mut x_181: Tstd_Option_cd06b2a2) -> Tstrata_types_Result_adbf4d23 {
let mut r_266: Tstrata_types_Result_fda84735;
let mut r_310: Tstrata_types_Result_adbf4d23;
let mut r_312: Tstrata_types_Result_adbf4d23;
{ let __nm_s = x_120;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ea54bddb::C0 => {
r_266 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_k5c696f25();
}
__nm_Tstd_Option_ea54bddb::C1(__f0) => {
let mut v_265: Tstrata_types_Result_fda84735;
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
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
let mut v_267: Tstrata_types_FieldId;
let mut r_269: Tstrata_types_Result_bf59562b;
let mut r_308: Tstrata_types_Result_adbf4d23;
v_267 = __f0;
{ let __nm_s = x_127;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_269 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_k3702b72c();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_268: Tstrata_types_Result_bf59562b;
v_268 = __f0;
r_269 = v_268;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_269;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_270: Arc<String>;
let mut r_272: Tstrata_types_Result_bf59562b;
let mut r_306: Tstrata_types_Result_adbf4d23;
v_270 = __f0;
{ let __nm_s = x_134;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_272 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_kdc4d07dd();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_271: Tstrata_types_Result_bf59562b;
v_271 = __f0;
r_272 = v_271;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_272;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_273: Arc<String>;
let mut r_275: Tstrata_types_Result_bf59562b;
let mut r_304: Tstrata_types_Result_adbf4d23;
v_273 = __f0;
{ let __nm_s = x_141;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_275 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_kb472aeca();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_274: Tstrata_types_Result_bf59562b;
v_274 = __f0;
r_275 = v_274;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_275;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_276: Arc<String>;
let mut r_278: Tstrata_types_Result_d2fe202b;
let mut r_302: Tstrata_types_Result_adbf4d23;
v_276 = __f0;
{ let __nm_s = x_149;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6afa7963::C0 => {
r_278 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_k02a56648();
}
__nm_Tstd_Option_6afa7963::C1(__f0) => {
let mut v_277: Tstrata_types_Result_d2fe202b;
v_277 = __f0;
r_278 = v_277;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_278;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d2fe202b::C0(__f0) => {
let mut v_279: Tstd_Option_ac72a09a;
let mut r_281: Tstrata_types_Result_d2fe202b;
let mut r_300: Tstrata_types_Result_adbf4d23;
v_279 = __f0;
{ let __nm_s = x_157;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6afa7963::C0 => {
r_281 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_k02a56648();
}
__nm_Tstd_Option_6afa7963::C1(__f0) => {
let mut v_280: Tstrata_types_Result_d2fe202b;
v_280 = __f0;
r_281 = v_280;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_281;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d2fe202b::C0(__f0) => {
let mut v_282: Tstd_Option_ac72a09a;
let mut r_284: Tstrata_types_Result_af9d5fe1;
let mut r_298: Tstrata_types_Result_adbf4d23;
v_282 = __f0;
{ let __nm_s = x_165;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cd06b2a2::C0 => {
r_284 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_k79276d53();
}
__nm_Tstd_Option_cd06b2a2::C1(__f0) => {
let mut v_283: Tstrata_types_Result_af9d5fe1;
v_283 = __f0;
r_284 = v_283;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_284;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
let mut v_285: Tstd_Option_e67dac91;
let mut r_287: Tstrata_types_Result_a266d81e;
let mut r_296: Tstrata_types_Result_adbf4d23;
v_285 = __f0;
{ let __nm_s = x_173;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6f661010::C0 => {
r_287 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_kf5b4eff3();
}
__nm_Tstd_Option_6f661010::C1(__f0) => {
let mut v_286: Tstrata_types_Result_a266d81e;
v_286 = __f0;
r_287 = v_286;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_287;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a266d81e::C0(__f0) => {
let mut v_288: Tstd_Option_95a49c0d;
let mut r_290: Tstrata_types_Result_af9d5fe1;
let mut r_294: Tstrata_types_Result_adbf4d23;
v_288 = __f0;
{ let __nm_s = x_181;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cd06b2a2::C0 => {
r_290 = k_strata_kernel_json_de_types_PublicationD_f9560b7c_k79276d53();
}
__nm_Tstd_Option_cd06b2a2::C1(__f0) => {
let mut v_289: Tstrata_types_Result_af9d5fe1;
v_289 = __f0;
r_290 = v_289;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_290;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af9d5fe1::C0(__f0) => {
let mut v_291: Tstd_Option_e67dac91;
let mut t_292: Tstrata_types_PublicationDef;
v_291 = __f0;
t_292 = Tstrata_types_PublicationDef { f_0: v_267, f_1: v_270, f_2: v_273, f_3: v_276, f_4: v_279, f_5: v_282, f_6: v_285, f_7: v_288, f_8: v_291 };
r_294 = Tstrata_types_Result_adbf4d23 { v: Arc::new(__nm_Tstrata_types_Result_adbf4d23::C0(t_292)) };
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_293: Arc<String>;
v_293 = __f0;
r_294 = Tstrata_types_Result_adbf4d23 { v: Arc::new(__nm_Tstrata_types_Result_adbf4d23::C1(v_293)) };
}
_ => {
__nm_trap();
}
}
}
r_296 = r_294;
}
__nm_Tstrata_types_Result_a266d81e::C1(__f0) => {
let mut v_295: Arc<String>;
v_295 = __f0;
r_296 = Tstrata_types_Result_adbf4d23 { v: Arc::new(__nm_Tstrata_types_Result_adbf4d23::C1(v_295)) };
}
_ => {
__nm_trap();
}
}
}
r_298 = r_296;
}
__nm_Tstrata_types_Result_af9d5fe1::C1(__f0) => {
let mut v_297: Arc<String>;
v_297 = __f0;
r_298 = Tstrata_types_Result_adbf4d23 { v: Arc::new(__nm_Tstrata_types_Result_adbf4d23::C1(v_297)) };
}
_ => {
__nm_trap();
}
}
}
r_300 = r_298;
}
__nm_Tstrata_types_Result_d2fe202b::C1(__f0) => {
let mut v_299: Arc<String>;
v_299 = __f0;
r_300 = Tstrata_types_Result_adbf4d23 { v: Arc::new(__nm_Tstrata_types_Result_adbf4d23::C1(v_299)) };
}
_ => {
__nm_trap();
}
}
}
r_302 = r_300;
}
__nm_Tstrata_types_Result_d2fe202b::C1(__f0) => {
let mut v_301: Arc<String>;
v_301 = __f0;
r_302 = Tstrata_types_Result_adbf4d23 { v: Arc::new(__nm_Tstrata_types_Result_adbf4d23::C1(v_301)) };
}
_ => {
__nm_trap();
}
}
}
r_304 = r_302;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_303: Arc<String>;
v_303 = __f0;
r_304 = Tstrata_types_Result_adbf4d23 { v: Arc::new(__nm_Tstrata_types_Result_adbf4d23::C1(v_303)) };
}
_ => {
__nm_trap();
}
}
}
r_306 = r_304;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_305: Arc<String>;
v_305 = __f0;
r_306 = Tstrata_types_Result_adbf4d23 { v: Arc::new(__nm_Tstrata_types_Result_adbf4d23::C1(v_305)) };
}
_ => {
__nm_trap();
}
}
}
r_308 = r_306;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_307: Arc<String>;
v_307 = __f0;
r_308 = Tstrata_types_Result_adbf4d23 { v: Arc::new(__nm_Tstrata_types_Result_adbf4d23::C1(v_307)) };
}
_ => {
__nm_trap();
}
}
}
r_310 = r_308;
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
let mut v_309: Arc<String>;
v_309 = __f0;
r_310 = Tstrata_types_Result_adbf4d23 { v: Arc::new(__nm_Tstrata_types_Result_adbf4d23::C1(v_309)) };
}
_ => {
__nm_trap();
}
}
}
r_312 = r_310;
return r_312;
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_o6(mut v_145: Tstrata_types_Json) -> Tstd_Option_6afa7963 {
let mut t_146: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_147: Tstrata_types_Result_d2fe202b;
let mut r_148: Tstd_Option_6afa7963;
t_146 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_147 = k_strata_kernel_json_de_option_67999e6b_u(t_146, v_145);
r_148 = Tstd_Option_6afa7963 { v: Arc::new(__nm_Tstd_Option_6afa7963::C1(t_147)) };
return r_148;
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_o7(mut v_153: Tstrata_types_Json) -> Tstd_Option_6afa7963 {
let mut t_154: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_155: Tstrata_types_Result_d2fe202b;
let mut r_156: Tstd_Option_6afa7963;
t_154 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_155 = k_strata_kernel_json_de_option_67999e6b_u(t_154, v_153);
r_156 = Tstd_Option_6afa7963 { v: Arc::new(__nm_Tstd_Option_6afa7963::C1(t_155)) };
return r_156;
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_o8(mut v_161: Tstrata_types_Json) -> Tstd_Option_cd06b2a2 {
let mut t_162: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_163: Tstrata_types_Result_af9d5fe1;
let mut r_164: Tstd_Option_cd06b2a2;
t_162 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_163 = k_strata_kernel_json_de_option_4b37a427_u(t_162, v_161);
r_164 = Tstd_Option_cd06b2a2 { v: Arc::new(__nm_Tstd_Option_cd06b2a2::C1(t_163)) };
return r_164;
}

pub fn k_strata_kernel_json_de_types_PublicationD_f9560b7c_o9(mut v_169: Tstrata_types_Json) -> Tstd_Option_6f661010 {
let mut t_170: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_d86628b4>;
let mut t_171: Tstrata_types_Result_a266d81e;
let mut r_172: Tstd_Option_6f661010;
t_170 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_d86628b4 { k_strata_kernel_json_de_types_WorkflowId_4cd8060c(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_d86628b4>) };
t_171 = k_strata_kernel_json_de_option_152c8352_u(t_170, v_169);
r_172 = Tstd_Option_6f661010 { v: Arc::new(__nm_Tstd_Option_6f661010::C1(t_171)) };
return r_172;
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_ff7d1914 {
let mut r_323: Tstrata_types_Result_ff7d1914;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_323 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_118: Tstd_Map_3e2222ea;
v_118 = __f0.clone();
r_323 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_o4(v_118);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_k58bebb8b();
r_323 = k_strata_kernel_json_de_invalid_232dbd12_u(a0, t_0);
}
}
}
return r_323;
}

pub fn k_strata_kernel_json_de_types_QueryDef_263b3b8e_o4(mut v_118: Tstd_Map_3e2222ea) -> Tstrata_types_Result_ff7d1914 {
let mut t_119: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_120: Arc<String>;
let mut t_121: Tstd_Option_3ee93bd4;
let mut r_124: Tstd_Option_88884a1d;
let mut x_125: Tstd_Option_88884a1d;
let mut t_126: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_127: Arc<String>;
let mut t_128: Tstd_Option_3ee93bd4;
let mut r_131: Tstd_Option_6287af5a;
let mut x_132: Tstd_Option_6287af5a;
let mut t_133: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_134: Arc<String>;
let mut t_135: Tstd_Option_3ee93bd4;
let mut r_139: Tstd_Option_ac79e080;
let mut x_140: Tstd_Option_ac79e080;
let mut t_141: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_142: Arc<String>;
let mut t_143: Tstd_Option_3ee93bd4;
let mut r_148: Tstd_Option_cfd842d4;
let mut x_149: Tstd_Option_cfd842d4;
let mut t_150: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_151: Arc<String>;
let mut t_152: Tstd_Option_3ee93bd4;
let mut r_156: Tstd_Option_1ddf5762;
let mut x_157: Tstd_Option_1ddf5762;
let mut t_158: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_159: Arc<String>;
let mut t_160: Tstd_Option_3ee93bd4;
let mut r_164: Tstd_Option_78d0d399;
let mut x_165: Tstd_Option_78d0d399;
let mut t_166: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_167: Arc<String>;
let mut t_168: Tstd_Option_3ee93bd4;
let mut r_173: Tstd_Option_5f8060c7;
let mut x_174: Tstd_Option_5f8060c7;
let mut t_175: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_176: Arc<String>;
let mut t_177: Tstd_Option_3ee93bd4;
let mut r_182: Tstd_Option_bc173aa9;
let mut x_183: Tstd_Option_bc173aa9;
let mut t_184: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_185: Arc<String>;
let mut t_186: Tstd_Option_3ee93bd4;
let mut r_190: Tstd_Option_fe50e6d1;
let mut x_191: Tstd_Option_fe50e6d1;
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
let mut r_263: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_264: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_265: Tstd_Option_28373926;
let mut t_266: Tstd_Option_28373926;
let mut t_268: u64;
let mut t_269: u64;
let mut r_322: Tstrata_types_Result_ff7d1914;
let mut r_323: Tstrata_types_Result_ff7d1914;
t_119 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_120 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_k572704a1();
t_121 = k_std_map_get_a108ffd7_u(t_119, v_118.clone(), t_120);
{ let __nm_s = t_121;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_124 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_k20bb5dd9();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_122: Tstrata_types_Json;
let mut t_123: Tstrata_types_Result_1a60211b;
v_122 = __f0;
t_123 = k_strata_kernel_json_de_types_QueryId_d198f5ba(v_122);
r_124 = Tstd_Option_88884a1d { v: Arc::new(__nm_Tstd_Option_88884a1d::C1(t_123)) };
}
_ => {
__nm_trap();
}
}
}
x_125 = r_124;
t_126 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_127 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_k5353a522();
t_128 = k_std_map_get_a108ffd7_u(t_126, v_118.clone(), t_127);
{ let __nm_s = t_128;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_131 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_k2fa69186();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_129: Tstrata_types_Json;
let mut t_130: Tstrata_types_Result_b458f903;
v_129 = __f0;
t_130 = k_strata_kernel_json_de_types_ObjectTypeId_8f337c83(v_129);
r_131 = Tstd_Option_6287af5a { v: Arc::new(__nm_Tstd_Option_6287af5a::C1(t_130)) };
}
_ => {
__nm_trap();
}
}
}
x_132 = r_131;
t_133 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_134 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_k378dbd9a();
t_135 = k_std_map_get_a108ffd7_u(t_133, v_118.clone(), t_134);
{ let __nm_s = t_135;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_139 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_k8e4bd1bd();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_136: Tstrata_types_Json;
v_136 = __f0;
r_139 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_o6(v_136);
}
_ => {
__nm_trap();
}
}
}
x_140 = r_139;
t_141 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_142 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_kd1455098();
t_143 = k_std_map_get_a108ffd7_u(t_141, v_118.clone(), t_142);
{ let __nm_s = t_143;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_148 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_k048595ce();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_144: Tstrata_types_Json;
v_144 = __f0;
r_148 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_o7(v_144);
}
_ => {
__nm_trap();
}
}
}
x_149 = r_148;
t_150 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_151 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_k13a916a4();
t_152 = k_std_map_get_a108ffd7_u(t_150, v_118.clone(), t_151);
{ let __nm_s = t_152;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_156 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_kdcc02418();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_153: Tstrata_types_Json;
v_153 = __f0;
r_156 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_o8(v_153);
}
_ => {
__nm_trap();
}
}
}
x_157 = r_156;
t_158 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_159 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_kca716d99();
t_160 = k_std_map_get_a108ffd7_u(t_158, v_118.clone(), t_159);
{ let __nm_s = t_160;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_164 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_k6c60affc();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_161: Tstrata_types_Json;
v_161 = __f0;
r_164 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_o9(v_161);
}
_ => {
__nm_trap();
}
}
}
x_165 = r_164;
t_166 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_167 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_kdb25706b();
t_168 = k_std_map_get_a108ffd7_u(t_166, v_118.clone(), t_167);
{ let __nm_s = t_168;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_173 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_k7cbf943c();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_169: Tstrata_types_Json;
v_169 = __f0;
r_173 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_o10(v_169);
}
_ => {
__nm_trap();
}
}
}
x_174 = r_173;
t_175 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_176 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_k677ae092();
t_177 = k_std_map_get_a108ffd7_u(t_175, v_118.clone(), t_176);
{ let __nm_s = t_177;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_182 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_k04697b74();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_178: Tstrata_types_Json;
v_178 = __f0;
r_182 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_o11(v_178);
}
_ => {
__nm_trap();
}
}
}
x_183 = r_182;
t_184 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_185 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_kb029291b();
t_186 = k_std_map_get_a108ffd7_u(t_184, v_118, t_185);
{ let __nm_s = t_186;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_190 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_k8b5faeea();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_187: Tstrata_types_Json;
v_187 = __f0;
r_190 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_o12(v_187);
}
_ => {
__nm_trap();
}
}
}
x_191 = r_190;
x_192 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_k46ea2341();
{ let __nm_s = x_125.clone();
match &*__nm_s.v {
__nm_Tstd_Option_88884a1d::C0 => {
r_199 = x_192;
}
__nm_Tstd_Option_88884a1d::C1(__f0) => {
let mut v_193: Tstrata_types_Result_1a60211b;
v_193 = __f0.clone();
r_199 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_o13(v_193, x_192);
}
_ => {
__nm_trap();
}
}
}
x_200 = r_199;
{ let __nm_s = x_132.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6287af5a::C0 => {
r_207 = x_200;
}
__nm_Tstd_Option_6287af5a::C1(__f0) => {
let mut v_201: Tstrata_types_Result_b458f903;
v_201 = __f0.clone();
r_207 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_o14(v_201, x_200);
}
_ => {
__nm_trap();
}
}
}
x_208 = r_207;
{ let __nm_s = x_140.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac79e080::C0 => {
r_215 = x_208;
}
__nm_Tstd_Option_ac79e080::C1(__f0) => {
let mut v_209: Tstrata_types_Result_9f986ba3;
v_209 = __f0.clone();
r_215 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_o15(v_209, x_208);
}
_ => {
__nm_trap();
}
}
}
x_216 = r_215;
{ let __nm_s = x_149.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cfd842d4::C0 => {
r_223 = x_216;
}
__nm_Tstd_Option_cfd842d4::C1(__f0) => {
let mut v_217: Tstrata_types_Result_8ab5c1dc;
v_217 = __f0.clone();
r_223 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_o16(v_217, x_216);
}
_ => {
__nm_trap();
}
}
}
x_224 = r_223;
{ let __nm_s = x_157.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1ddf5762::C0 => {
r_231 = x_224;
}
__nm_Tstd_Option_1ddf5762::C1(__f0) => {
let mut v_225: Tstrata_types_Result_0debdeea;
v_225 = __f0.clone();
r_231 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_o17(v_225, x_224);
}
_ => {
__nm_trap();
}
}
}
x_232 = r_231;
{ let __nm_s = x_165.clone();
match &*__nm_s.v {
__nm_Tstd_Option_78d0d399::C0 => {
r_239 = x_232;
}
__nm_Tstd_Option_78d0d399::C1(__f0) => {
let mut v_233: Tstrata_types_Result_cb42b998;
v_233 = __f0.clone();
r_239 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_o18(v_233, x_232);
}
_ => {
__nm_trap();
}
}
}
x_240 = r_239;
{ let __nm_s = x_174.clone();
match &*__nm_s.v {
__nm_Tstd_Option_5f8060c7::C0 => {
r_247 = x_240;
}
__nm_Tstd_Option_5f8060c7::C1(__f0) => {
let mut v_241: Tstrata_types_Result_358e0e88;
v_241 = __f0.clone();
r_247 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_o19(v_241, x_240);
}
_ => {
__nm_trap();
}
}
}
x_248 = r_247;
{ let __nm_s = x_183.clone();
match &*__nm_s.v {
__nm_Tstd_Option_bc173aa9::C0 => {
r_255 = x_248;
}
__nm_Tstd_Option_bc173aa9::C1(__f0) => {
let mut v_249: Tstrata_types_Result_b0cdcc13;
v_249 = __f0.clone();
r_255 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_o20(v_249, x_248);
}
_ => {
__nm_trap();
}
}
}
x_256 = r_255;
{ let __nm_s = x_191.clone();
match &*__nm_s.v {
__nm_Tstd_Option_fe50e6d1::C0 => {
r_263 = x_256;
}
__nm_Tstd_Option_fe50e6d1::C1(__f0) => {
let mut v_257: Tstrata_types_Result_abb4b459;
v_257 = __f0.clone();
r_263 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_o21(v_257, x_256);
}
_ => {
__nm_trap();
}
}
}
x_264 = r_263;
t_265 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_kcdbd9274();
t_266 = t_265;
t_268 = 0u64;
t_269 = (x_264.len() as u64);
'l_L_270: loop {
__nm_tick("strata.kernel.json.de.types.QueryDef");
let mut t_267: Tstd_Tuple2_c93ae201;
let mut r_274: Tstd_Option_28373926;
if ((((t_268) >= (t_269)) as u8)) != 0 {
break 'l_L_270;
} else {
}
t_267 = x_264[__nm_ix(t_268)].clone();
{ let __nm_s = t_266.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_274 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_267)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_271: Tstd_Tuple2_c93ae201;
v_271 = __f0.clone();
r_274 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_o22(t_267, v_271, t_266);
}
_ => {
__nm_trap();
}
}
}
t_266 = r_274;
t_268 = (t_268).wrapping_add(1u64);
}
{ let __nm_s = t_266;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
r_322 = k_strata_kernel_json_de_types_QueryDef_263b3b8e_o5(x_125, x_132, x_140, x_149, x_157, x_165, x_174, x_183, x_191);
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_321: Tstd_Tuple2_c93ae201;
v_321 = __f0;
r_322 = Tstrata_types_Result_ff7d1914 { v: Arc::new(__nm_Tstrata_types_Result_ff7d1914::C1(v_321.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_323 = r_322;
return r_323;
}

pub fn k_strata_kernel_json_de_types_Resource_2c6aaa6f(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_c643d33e {
let mut r_140: Tstrata_types_Result_c643d33e;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_5: Arc<String>;
v_5 = __f0.clone();
r_140 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_o0(v_5);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_28: Tstd_Map_3e2222ea;
v_28 = __f0.clone();
r_140 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_o1(v_28);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_ke0bcdf96();
r_140 = k_strata_kernel_json_de_invalid_d1ff09a4_u(a0, t_0);
}
}
}
return r_140;
}

fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_k249148ba__nm_init() -> Arc<String> {
return Arc::new(String::from("Members"));
}

pub fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_k249148ba() -> Arc<String> { __nm_konst(8790377129058618488u64, "k_strata_kernel_json_de_types_Resource_2c6aaa6f_k249148ba", k_strata_kernel_json_de_types_Resource_2c6aaa6f_k249148ba__nm_init) }

fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_k2910df85__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown variant `"));
}

pub fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_k2910df85() -> Arc<String> { __nm_konst(573653886494013723u64, "k_strata_kernel_json_de_types_Resource_2c6aaa6f_k2910df85", k_strata_kernel_json_de_types_Resource_2c6aaa6f_k2910df85__nm_init) }

fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_k29da3593__nm_init() -> Arc<String> {
return Arc::new(String::from("`, expected one of `Object`, `AnyObject`, `Schema`, `Members`, `Ledger`"));
}

pub fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_k29da3593() -> Arc<String> { __nm_konst(6723787367149141647u64, "k_strata_kernel_json_de_types_Resource_2c6aaa6f_k29da3593", k_strata_kernel_json_de_types_Resource_2c6aaa6f_k29da3593__nm_init) }

fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_k3022ab23__nm_init() -> Arc<String> {
return Arc::new(String::from("struct variant"));
}

pub fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_k3022ab23() -> Arc<String> { __nm_konst(17774591755293942685u64, "k_strata_kernel_json_de_types_Resource_2c6aaa6f_k3022ab23", k_strata_kernel_json_de_types_Resource_2c6aaa6f_k3022ab23__nm_init) }

fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_k360c803b__nm_init() -> Arc<String> {
return Arc::new(String::from("Object"));
}

pub fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_k360c803b() -> Arc<String> { __nm_konst(10837158935308075321u64, "k_strata_kernel_json_de_types_Resource_2c6aaa6f_k360c803b", k_strata_kernel_json_de_types_Resource_2c6aaa6f_k360c803b__nm_init) }

fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_k3ccaa880__nm_init() -> Arc<String> {
return Arc::new(String::from("AnyObject"));
}

pub fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_k3ccaa880() -> Arc<String> { __nm_konst(5114253871547490317u64, "k_strata_kernel_json_de_types_Resource_2c6aaa6f_k3ccaa880", k_strata_kernel_json_de_types_Resource_2c6aaa6f_k3ccaa880__nm_init) }

fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_k4e97199d__nm_init() -> Tstrata_types_Result_3c2432f4 {
let mut t_0: Tstd_Option_1e37c2cf;
t_0 = Tstd_Option_1e37c2cf { v: Arc::new(__nm_Tstd_Option_1e37c2cf::C0) };
return Tstrata_types_Result_3c2432f4 { v: Arc::new(__nm_Tstrata_types_Result_3c2432f4::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_k4e97199d() -> Tstrata_types_Result_3c2432f4 { __nm_konst(10208464201337713416u64, "k_strata_kernel_json_de_types_Resource_2c6aaa6f_k4e97199d", k_strata_kernel_json_de_types_Resource_2c6aaa6f_k4e97199d__nm_init) }

fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_k544fdecc__nm_init() -> Tstrata_types_Result_c643d33e {
let mut t_0: Tstrata_types_Resource;
t_0 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C2) };
return Tstrata_types_Result_c643d33e { v: Arc::new(__nm_Tstrata_types_Result_c643d33e::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_k544fdecc() -> Tstrata_types_Result_c643d33e { __nm_konst(8036702424244700330u64, "k_strata_kernel_json_de_types_Resource_2c6aaa6f_k544fdecc", k_strata_kernel_json_de_types_Resource_2c6aaa6f_k544fdecc__nm_init) }

fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_k54ddc8e8__nm_init() -> Tstrata_types_Result_c643d33e {
return Tstrata_types_Result_c643d33e { v: Arc::new(__nm_Tstrata_types_Result_c643d33e::C1(Arc::new(String::from("invalid type: unit variant, expected newtype variant")))) };
}

pub fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_k54ddc8e8() -> Tstrata_types_Result_c643d33e { __nm_konst(14837179383728131725u64, "k_strata_kernel_json_de_types_Resource_2c6aaa6f_k54ddc8e8", k_strata_kernel_json_de_types_Resource_2c6aaa6f_k54ddc8e8__nm_init) }

fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_k5f55e198__nm_init() -> Arc<String> {
return Arc::new(String::from("Ledger"));
}

pub fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_k5f55e198() -> Arc<String> { __nm_konst(11429544645878150102u64, "k_strata_kernel_json_de_types_Resource_2c6aaa6f_k5f55e198", k_strata_kernel_json_de_types_Resource_2c6aaa6f_k5f55e198__nm_init) }

fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_k785f825f__nm_init() -> Tstrata_types_Result_c643d33e {
let mut t_0: Tstrata_types_Resource;
t_0 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C1) };
return Tstrata_types_Result_c643d33e { v: Arc::new(__nm_Tstrata_types_Result_c643d33e::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_k785f825f() -> Tstrata_types_Result_c643d33e { __nm_konst(17373787358294227113u64, "k_strata_kernel_json_de_types_Resource_2c6aaa6f_k785f825f", k_strata_kernel_json_de_types_Resource_2c6aaa6f_k785f825f__nm_init) }

fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_k7b24315b__nm_init() -> Tstrata_types_Result_c643d33e {
let mut t_0: Tstrata_types_Resource;
t_0 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C3) };
return Tstrata_types_Result_c643d33e { v: Arc::new(__nm_Tstrata_types_Result_c643d33e::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_k7b24315b() -> Tstrata_types_Result_c643d33e { __nm_konst(11445776338332691248u64, "k_strata_kernel_json_de_types_Resource_2c6aaa6f_k7b24315b", k_strata_kernel_json_de_types_Resource_2c6aaa6f_k7b24315b__nm_init) }

fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_k91ad9683__nm_init() -> Tstrata_types_Result_c643d33e {
return Tstrata_types_Result_c643d33e { v: Arc::new(__nm_Tstrata_types_Result_c643d33e::C1(Arc::new(String::from("invalid value: map, expected map with a single key")))) };
}

pub fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_k91ad9683() -> Tstrata_types_Result_c643d33e { __nm_konst(12797974618366238393u64, "k_strata_kernel_json_de_types_Resource_2c6aaa6f_k91ad9683", k_strata_kernel_json_de_types_Resource_2c6aaa6f_k91ad9683__nm_init) }

fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_ka4feb18e__nm_init() -> Tstd_Option_50b0918d {
return Tstd_Option_50b0918d { v: Arc::new(__nm_Tstd_Option_50b0918d::C0) };
}

pub fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_ka4feb18e() -> Tstd_Option_50b0918d { __nm_konst(14892228392663119561u64, "k_strata_kernel_json_de_types_Resource_2c6aaa6f_ka4feb18e", k_strata_kernel_json_de_types_Resource_2c6aaa6f_ka4feb18e__nm_init) }

fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_kc247e98c__nm_init() -> Arc<String> {
return Arc::new(String::from("Schema"));
}

pub fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_kc247e98c() -> Arc<String> { __nm_konst(4186507797876483587u64, "k_strata_kernel_json_de_types_Resource_2c6aaa6f_kc247e98c", k_strata_kernel_json_de_types_Resource_2c6aaa6f_kc247e98c__nm_init) }

fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_kc5d884cc__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_kc5d884cc() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(9624345457486584090u64, "k_strata_kernel_json_de_types_Resource_2c6aaa6f_kc5d884cc", k_strata_kernel_json_de_types_Resource_2c6aaa6f_kc5d884cc__nm_init) }

fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_kcdff23f8__nm_init() -> Tstrata_types_Result_c643d33e {
return Tstrata_types_Result_c643d33e { v: Arc::new(__nm_Tstrata_types_Result_c643d33e::C1(Arc::new(String::from("invalid type: unit variant, expected struct variant")))) };
}

pub fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_kcdff23f8() -> Tstrata_types_Result_c643d33e { __nm_konst(2584960502719432876u64, "k_strata_kernel_json_de_types_Resource_2c6aaa6f_kcdff23f8", k_strata_kernel_json_de_types_Resource_2c6aaa6f_kcdff23f8__nm_init) }

fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_ke0bcdf96__nm_init() -> Arc<String> {
return Arc::new(String::from("string or map"));
}

pub fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_ke0bcdf96() -> Arc<String> { __nm_konst(14186628209403456716u64, "k_strata_kernel_json_de_types_Resource_2c6aaa6f_ke0bcdf96", k_strata_kernel_json_de_types_Resource_2c6aaa6f_ke0bcdf96__nm_init) }

fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_ke9d06819__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_ke9d06819() -> Tstd_Option_28373926 { __nm_konst(4588778672109140981u64, "k_strata_kernel_json_de_types_Resource_2c6aaa6f_ke9d06819", k_strata_kernel_json_de_types_Resource_2c6aaa6f_ke9d06819__nm_init) }

fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_kfa169f43__nm_init() -> Arc<String> {
return Arc::new(String::from("unit"));
}

pub fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_kfa169f43() -> Arc<String> { __nm_konst(7789509043378634957u64, "k_strata_kernel_json_de_types_Resource_2c6aaa6f_kfa169f43", k_strata_kernel_json_de_types_Resource_2c6aaa6f_kfa169f43__nm_init) }

pub fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_o0(mut v_5: Arc<String>) -> Tstrata_types_Result_c643d33e {
let mut x_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: u8;
let mut r_25: Tstrata_types_Result_c643d33e;
let mut r_140: Tstrata_types_Result_c643d33e;
x_6 = v_5;
t_7 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_k360c803b();
t_8 = __nm_seq(&*{x_6.clone()}, &*{t_7});
if (t_8) != 0 {
r_25 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_k54ddc8e8();
} else {
let mut t_9: Arc<String>;
let mut t_10: u8;
let mut r_24: Tstrata_types_Result_c643d33e;
t_9 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_k3ccaa880();
t_10 = __nm_seq(&*{x_6.clone()}, &*{t_9});
if (t_10) != 0 {
r_24 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_k785f825f();
} else {
let mut t_11: Arc<String>;
let mut t_12: u8;
let mut r_23: Tstrata_types_Result_c643d33e;
t_11 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_kc247e98c();
t_12 = __nm_seq(&*{x_6.clone()}, &*{t_11});
if (t_12) != 0 {
r_23 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_k544fdecc();
} else {
let mut t_13: Arc<String>;
let mut t_14: u8;
let mut r_22: Tstrata_types_Result_c643d33e;
t_13 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_k249148ba();
t_14 = __nm_seq(&*{x_6.clone()}, &*{t_13});
if (t_14) != 0 {
r_22 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_k7b24315b();
} else {
let mut t_15: Arc<String>;
let mut t_16: u8;
let mut r_21: Tstrata_types_Result_c643d33e;
t_15 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_k5f55e198();
t_16 = __nm_seq(&*{x_6.clone()}, &*{t_15});
if (t_16) != 0 {
r_21 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_kcdff23f8();
} else {
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
t_17 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_k2910df85();
t_18 = __nm_cat(t_17, &*{x_6});
t_19 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_k29da3593();
t_20 = __nm_cat(t_18, &*{t_19});
r_21 = Tstrata_types_Result_c643d33e { v: Arc::new(__nm_Tstrata_types_Result_c643d33e::C1(t_20)) };
}
r_22 = r_21;
}
r_23 = r_22;
}
r_24 = r_23;
}
r_25 = r_24;
}
r_140 = r_25;
return r_140;
}

pub fn k_strata_kernel_json_de_types_Resource_2c6aaa6f_o1(mut v_28: Tstd_Map_3e2222ea) -> Tstrata_types_Result_c643d33e {
let mut t_29: Big;
let mut t_30: Big;
let mut t_31: u8;
let mut r_139: Tstrata_types_Result_c643d33e;
let mut r_140: Tstrata_types_Result_c643d33e;
t_29 = k_std_map_size_a9803e75(v_28.clone());
t_30 = Big::S(1i64);
t_31 = __nm_beq(t_29, t_30);
if (t_31) != 0 {
let mut t_32: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_33: Big;
let mut t_34: Big;
let mut t_35: Tstd_Tuple2_10f8778a;
let mut t_36: Arc<String>;
let mut t_37: u8;
let mut r_138: Tstrata_types_Result_c643d33e;
t_32 = k_std_map_entries_cdcfb600(v_28);
t_33 = Big::S(0i64);
t_34 = __nm_bofu((((t_32.len() as u64)) as u128));
if (((__nm_blt(t_33.clone(), Big::S(0i64))) | (__nm_ble(t_34, t_33.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.Resource", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_35 = {t_32}[__nm_ix(((__nm_btos(t_33)) as u64))].clone();
t_36 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_k360c803b();
t_37 = __nm_seq(&*{t_35.f_0.clone()}, &*{t_36});
if (t_37) != 0 {
let mut t_38: Tstrata_types_Result_b458f903;
let mut r_42: Tstrata_types_Result_c643d33e;
t_38 = k_strata_kernel_json_de_types_ObjectTypeId_8f337c83(t_35.f_1);
{ let __nm_s = t_38;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
let mut v_39: Tstrata_types_ObjectTypeId;
let mut t_40: Tstrata_types_Resource;
v_39 = __f0;
t_40 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(v_39)) };
r_42 = Tstrata_types_Result_c643d33e { v: Arc::new(__nm_Tstrata_types_Result_c643d33e::C0(t_40)) };
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_41: Arc<String>;
v_41 = __f0;
r_42 = Tstrata_types_Result_c643d33e { v: Arc::new(__nm_Tstrata_types_Result_c643d33e::C1(v_41)) };
}
_ => {
__nm_trap();
}
}
}
r_138 = r_42;
} else {
let mut t_43: Arc<String>;
let mut t_44: u8;
let mut r_137: Tstrata_types_Result_c643d33e;
t_43 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_k3ccaa880();
t_44 = __nm_seq(&*{t_35.f_0.clone()}, &*{t_43});
if (t_44) != 0 {
let mut r_55: Tstrata_types_Result_c643d33e;
{ let __nm_s = t_35.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_55 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_k785f825f();
}
_ => {
let mut t_46: Arc<String>;
t_46 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_kfa169f43();
r_55 = k_strata_kernel_json_de_invalid_d1ff09a4_u(t_35.f_1, t_46);
}
}
}
r_137 = r_55;
} else {
let mut t_56: Arc<String>;
let mut t_57: u8;
let mut r_136: Tstrata_types_Result_c643d33e;
t_56 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_kc247e98c();
t_57 = __nm_seq(&*{t_35.f_0.clone()}, &*{t_56});
if (t_57) != 0 {
let mut r_68: Tstrata_types_Result_c643d33e;
{ let __nm_s = t_35.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_68 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_k544fdecc();
}
_ => {
let mut t_59: Arc<String>;
t_59 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_kfa169f43();
r_68 = k_strata_kernel_json_de_invalid_d1ff09a4_u(t_35.f_1, t_59);
}
}
}
r_136 = r_68;
} else {
let mut t_69: Arc<String>;
let mut t_70: u8;
let mut r_135: Tstrata_types_Result_c643d33e;
t_69 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_k249148ba();
t_70 = __nm_seq(&*{t_35.f_0.clone()}, &*{t_69});
if (t_70) != 0 {
let mut r_81: Tstrata_types_Result_c643d33e;
{ let __nm_s = t_35.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_81 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_k7b24315b();
}
_ => {
let mut t_72: Arc<String>;
t_72 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_kfa169f43();
r_81 = k_strata_kernel_json_de_invalid_d1ff09a4_u(t_35.f_1, t_72);
}
}
}
r_135 = r_81;
} else {
let mut t_82: Arc<String>;
let mut t_83: u8;
let mut r_134: Tstrata_types_Result_c643d33e;
t_82 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_k5f55e198();
t_83 = __nm_seq(&*{t_35.f_0.clone()}, &*{t_82});
if (t_83) != 0 {
let mut r_129: Tstrata_types_Result_c643d33e;
{ let __nm_s = t_35.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_93: Tstd_Map_3e2222ea;
let mut t_94: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_95: Arc<String>;
let mut t_96: Tstd_Option_3ee93bd4;
let mut r_100: Tstd_Option_50b0918d;
let mut x_101: Tstd_Option_50b0918d;
let mut x_102: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_109: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_110: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_111: Tstd_Option_28373926;
let mut t_112: Tstd_Option_28373926;
let mut t_114: u64;
let mut t_115: u64;
let mut r_128: Tstrata_types_Result_c643d33e;
v_93 = __f0.clone();
t_94 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_95 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_kfa169f43();
t_96 = k_std_map_get_a108ffd7_u(t_94, v_93, t_95);
{ let __nm_s = t_96;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_100 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_ka4feb18e();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_97: Tstrata_types_Json;
let mut t_98: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_142d2a70>;
let mut t_99: Tstrata_types_Result_3c2432f4;
v_97 = __f0;
t_98 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_142d2a70 { k_strata_kernel_json_de_types_LedgerUnit_ed5ae112(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_142d2a70>) };
t_99 = k_strata_kernel_json_de_option_b69ce99d_u(t_98, v_97);
r_100 = Tstd_Option_50b0918d { v: Arc::new(__nm_Tstd_Option_50b0918d::C1(t_99)) };
}
_ => {
__nm_trap();
}
}
}
x_101 = r_100;
x_102 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_kc5d884cc();
{ let __nm_s = x_101.clone();
match &*__nm_s.v {
__nm_Tstd_Option_50b0918d::C0 => {
r_109 = x_102;
}
__nm_Tstd_Option_50b0918d::C1(__f0) => {
let mut v_103: Tstrata_types_Result_3c2432f4;
let mut r_108: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_103 = __f0.clone();
{ let __nm_s = v_103;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3c2432f4::C0(__f0) => {
r_108 = x_102;
}
__nm_Tstrata_types_Result_3c2432f4::C1(__f0) => {
let mut v_105: Arc<String>;
let mut t_106: Arc<String>;
let mut t_107: Tstd_Tuple2_c93ae201;
v_105 = __f0;
t_106 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_kfa169f43();
t_107 = Tstd_Tuple2_c93ae201 { f_0: t_106, f_1: v_105 };
r_108 = { let mut __t = x_102; let __v = t_107; __nm_push("strata.kernel.json.de.types.Resource", &mut __t, __v); __t };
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
t_111 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_ke9d06819();
t_112 = t_111;
t_114 = 0u64;
t_115 = (x_110.len() as u64);
'l_L_116: loop {
__nm_tick("strata.kernel.json.de.types.Resource");
let mut t_113: Tstd_Tuple2_c93ae201;
let mut r_120: Tstd_Option_28373926;
if ((((t_114) >= (t_115)) as u8)) != 0 {
break 'l_L_116;
} else {
}
t_113 = x_110[__nm_ix(t_114)].clone();
{ let __nm_s = t_112.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_120 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_113)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_117: Tstd_Tuple2_c93ae201;
let mut t_118: u8;
let mut r_119: Tstd_Option_28373926;
v_117 = __f0.clone();
t_118 = __nm_slt(&*{t_113.f_0.clone()}, &*{v_117.f_0});
if (t_118) != 0 {
r_119 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_113)) };
} else {
r_119 = t_112;
}
r_120 = r_119;
}
_ => {
__nm_trap();
}
}
}
t_112 = r_120;
t_114 = (t_114).wrapping_add(1u64);
}
{ let __nm_s = t_112;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_122: Tstrata_types_Result_3c2432f4;
let mut r_126: Tstrata_types_Result_c643d33e;
{ let __nm_s = x_101;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_50b0918d::C0 => {
r_122 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_k4e97199d();
}
__nm_Tstd_Option_50b0918d::C1(__f0) => {
let mut v_121: Tstrata_types_Result_3c2432f4;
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
__nm_Tstrata_types_Result_3c2432f4::C0(__f0) => {
let mut v_123: Tstd_Option_1e37c2cf;
let mut t_124: Tstrata_types_Resource;
v_123 = __f0;
t_124 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C4(v_123)) };
r_126 = Tstrata_types_Result_c643d33e { v: Arc::new(__nm_Tstrata_types_Result_c643d33e::C0(t_124)) };
}
__nm_Tstrata_types_Result_3c2432f4::C1(__f0) => {
let mut v_125: Arc<String>;
v_125 = __f0;
r_126 = Tstrata_types_Result_c643d33e { v: Arc::new(__nm_Tstrata_types_Result_c643d33e::C1(v_125)) };
}
_ => {
__nm_trap();
}
}
}
r_128 = r_126;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_127: Tstd_Tuple2_c93ae201;
v_127 = __f0;
r_128 = Tstrata_types_Result_c643d33e { v: Arc::new(__nm_Tstrata_types_Result_c643d33e::C1(v_127.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_129 = r_128;
}
_ => {
let mut t_84: Arc<String>;
t_84 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_k3022ab23();
r_129 = k_strata_kernel_json_de_invalid_d1ff09a4_u(t_35.f_1, t_84);
}
}
}
r_134 = r_129;
} else {
let mut t_130: Arc<String>;
let mut t_131: Arc<String>;
let mut t_132: Arc<String>;
let mut t_133: Arc<String>;
t_130 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_k2910df85();
t_131 = __nm_cat(t_130, &*{t_35.f_0});
t_132 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_k29da3593();
t_133 = __nm_cat(t_131, &*{t_132});
r_134 = Tstrata_types_Result_c643d33e { v: Arc::new(__nm_Tstrata_types_Result_c643d33e::C1(t_133)) };
}
r_135 = r_134;
}
r_136 = r_135;
}
r_137 = r_136;
}
r_138 = r_137;
}
r_139 = r_138;
} else {
r_139 = k_strata_kernel_json_de_types_Resource_2c6aaa6f_k91ad9683();
}
r_140 = r_139;
return r_140;
}

pub fn k_strata_kernel_json_de_types_RetentionRul_ab04170a(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_fdc6c61e {
let mut r_93: Tstrata_types_Result_fdc6c61e;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_93 = k_strata_kernel_json_de_types_RetentionRul_ab04170a_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_38: Tstd_Map_3e2222ea;
v_38 = __f0.clone();
r_93 = k_strata_kernel_json_de_types_RetentionRul_ab04170a_o1(v_38);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_RetentionRul_ab04170a_ka558eef2();
r_93 = k_strata_kernel_json_de_invalid_041a5f69_u(a0, t_0);
}
}
}
return r_93;
}

fn k_strata_kernel_json_de_types_RetentionRul_ab04170a_k102606b2__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_RetentionRul_ab04170a_k102606b2() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(2601035100700963652u64, "k_strata_kernel_json_de_types_RetentionRul_ab04170a_k102606b2", k_strata_kernel_json_de_types_RetentionRul_ab04170a_k102606b2__nm_init) }

fn k_strata_kernel_json_de_types_RetentionRul_ab04170a_k1908b979__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_RetentionRul_ab04170a_k1908b979() -> Arc<String> { __nm_konst(4353915427844638245u64, "k_strata_kernel_json_de_types_RetentionRul_ab04170a_k1908b979", k_strata_kernel_json_de_types_RetentionRul_ab04170a_k1908b979__nm_init) }

fn k_strata_kernel_json_de_types_RetentionRul_ab04170a_k2d51d75f__nm_init() -> Tstrata_types_Result_248e2173 {
return Tstrata_types_Result_248e2173 { v: Arc::new(__nm_Tstrata_types_Result_248e2173::C1(Arc::new(String::from("missing field `days`")))) };
}

pub fn k_strata_kernel_json_de_types_RetentionRul_ab04170a_k2d51d75f() -> Tstrata_types_Result_248e2173 { __nm_konst(16579181713004292665u64, "k_strata_kernel_json_de_types_RetentionRul_ab04170a_k2d51d75f", k_strata_kernel_json_de_types_RetentionRul_ab04170a_k2d51d75f__nm_init) }

fn k_strata_kernel_json_de_types_RetentionRul_ab04170a_k4c24248d__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_RetentionRul_ab04170a_k4c24248d() -> Tstd_Option_28373926 { __nm_konst(11121115191517105888u64, "k_strata_kernel_json_de_types_RetentionRul_ab04170a_k4c24248d", k_strata_kernel_json_de_types_RetentionRul_ab04170a_k4c24248d__nm_init) }

fn k_strata_kernel_json_de_types_RetentionRul_ab04170a_k4e077e02__nm_init() -> Tstrata_types_Result_248e2173 {
return Tstrata_types_Result_248e2173 { v: Arc::new(__nm_Tstrata_types_Result_248e2173::C1(Arc::new(String::from("invalid length 0, expected struct RetentionRule with 2 elements")))) };
}

pub fn k_strata_kernel_json_de_types_RetentionRul_ab04170a_k4e077e02() -> Tstrata_types_Result_248e2173 { __nm_konst(10806841244970855211u64, "k_strata_kernel_json_de_types_RetentionRul_ab04170a_k4e077e02", k_strata_kernel_json_de_types_RetentionRul_ab04170a_k4e077e02__nm_init) }

fn k_strata_kernel_json_de_types_RetentionRul_ab04170a_k52e3c1d7__nm_init() -> Arc<String> {
return Arc::new(String::from("from"));
}

pub fn k_strata_kernel_json_de_types_RetentionRul_ab04170a_k52e3c1d7() -> Arc<String> { __nm_konst(284721449050995488u64, "k_strata_kernel_json_de_types_RetentionRul_ab04170a_k52e3c1d7", k_strata_kernel_json_de_types_RetentionRul_ab04170a_k52e3c1d7__nm_init) }

fn k_strata_kernel_json_de_types_RetentionRul_ab04170a_ka0bfe6f6__nm_init() -> Arc<String> {
return Arc::new(String::from("days"));
}

pub fn k_strata_kernel_json_de_types_RetentionRul_ab04170a_ka0bfe6f6() -> Arc<String> { __nm_konst(17036099491593844849u64, "k_strata_kernel_json_de_types_RetentionRul_ab04170a_ka0bfe6f6", k_strata_kernel_json_de_types_RetentionRul_ab04170a_ka0bfe6f6__nm_init) }

fn k_strata_kernel_json_de_types_RetentionRul_ab04170a_ka558eef2__nm_init() -> Arc<String> {
return Arc::new(String::from("struct RetentionRule"));
}

pub fn k_strata_kernel_json_de_types_RetentionRul_ab04170a_ka558eef2() -> Arc<String> { __nm_konst(13852156285515390408u64, "k_strata_kernel_json_de_types_RetentionRul_ab04170a_ka558eef2", k_strata_kernel_json_de_types_RetentionRul_ab04170a_ka558eef2__nm_init) }

fn k_strata_kernel_json_de_types_RetentionRul_ab04170a_kbdb999bb__nm_init() -> Tstrata_types_Result_d1c4a92a {
return Tstrata_types_Result_d1c4a92a { v: Arc::new(__nm_Tstrata_types_Result_d1c4a92a::C1(Arc::new(String::from("invalid length 1, expected struct RetentionRule with 2 elements")))) };
}

pub fn k_strata_kernel_json_de_types_RetentionRul_ab04170a_kbdb999bb() -> Tstrata_types_Result_d1c4a92a { __nm_konst(11214773065446827588u64, "k_strata_kernel_json_de_types_RetentionRul_ab04170a_kbdb999bb", k_strata_kernel_json_de_types_RetentionRul_ab04170a_kbdb999bb__nm_init) }

fn k_strata_kernel_json_de_types_RetentionRul_ab04170a_kc7e1ad1e__nm_init() -> Tstd_Option_9b2c1158 {
return Tstd_Option_9b2c1158 { v: Arc::new(__nm_Tstd_Option_9b2c1158::C0) };
}

pub fn k_strata_kernel_json_de_types_RetentionRul_ab04170a_kc7e1ad1e() -> Tstd_Option_9b2c1158 { __nm_konst(15565651939966849538u64, "k_strata_kernel_json_de_types_RetentionRul_ab04170a_kc7e1ad1e", k_strata_kernel_json_de_types_RetentionRul_ab04170a_kc7e1ad1e__nm_init) }

fn k_strata_kernel_json_de_types_RetentionRul_ab04170a_kdcf0cdf9__nm_init() -> Tstd_Option_af163e67 {
return Tstd_Option_af163e67 { v: Arc::new(__nm_Tstd_Option_af163e67::C0) };
}

pub fn k_strata_kernel_json_de_types_RetentionRul_ab04170a_kdcf0cdf9() -> Tstd_Option_af163e67 { __nm_konst(3321603086211784780u64, "k_strata_kernel_json_de_types_RetentionRul_ab04170a_kdcf0cdf9", k_strata_kernel_json_de_types_RetentionRul_ab04170a_kdcf0cdf9__nm_init) }

fn k_strata_kernel_json_de_types_RetentionRul_ab04170a_kdd22618f__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_RetentionRul_ab04170a_kdd22618f() -> Arc<String> { __nm_konst(13720794993383100748u64, "k_strata_kernel_json_de_types_RetentionRul_ab04170a_kdd22618f", k_strata_kernel_json_de_types_RetentionRul_ab04170a_kdd22618f__nm_init) }

fn k_strata_kernel_json_de_types_RetentionRul_ab04170a_kf6f78ea0__nm_init() -> Tstrata_types_Result_d1c4a92a {
return Tstrata_types_Result_d1c4a92a { v: Arc::new(__nm_Tstrata_types_Result_d1c4a92a::C1(Arc::new(String::from("missing field `from`")))) };
}

pub fn k_strata_kernel_json_de_types_RetentionRul_ab04170a_kf6f78ea0() -> Tstrata_types_Result_d1c4a92a { __nm_konst(10470145005807701940u64, "k_strata_kernel_json_de_types_RetentionRul_ab04170a_kf6f78ea0", k_strata_kernel_json_de_types_RetentionRul_ab04170a_kf6f78ea0__nm_init) }

pub fn k_strata_kernel_json_de_types_RetentionRul_ab04170a_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_fdc6c61e {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_248e2173;
let mut x_15: Tstrata_types_Result_248e2173;
let mut r_37: Tstrata_types_Result_fdc6c61e;
let mut r_93: Tstrata_types_Result_fdc6c61e;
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
__nm_fail("strata.kernel.json.de.types.RetentionRule", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_u32_8630af84(t_13);
} else {
r_14 = k_strata_kernel_json_de_types_RetentionRul_ab04170a_k4e077e02();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_248e2173::C0(__f0) => {
let mut v_16: u32;
let mut t_17: Big;
let mut t_18: u8;
let mut r_22: Tstrata_types_Result_d1c4a92a;
let mut x_23: Tstrata_types_Result_d1c4a92a;
let mut r_35: Tstrata_types_Result_fdc6c61e;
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
__nm_fail("strata.kernel.json.de.types.RetentionRule", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_21 = {v_7}[__nm_ix(((__nm_btos(t_19)) as u64))].clone();
r_22 = k_strata_kernel_json_de_types_RetentionSta_e2b37941(t_21);
} else {
r_22 = k_strata_kernel_json_de_types_RetentionRul_ab04170a_kbdb999bb();
}
x_23 = r_22;
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d1c4a92a::C0(__f0) => {
let mut v_24: Tstrata_types_RetentionStart;
let mut t_25: Big;
let mut t_26: u8;
let mut r_33: Tstrata_types_Result_fdc6c61e;
v_24 = __f0;
t_25 = Big::S(2i64);
t_26 = __nm_blt(t_25, x_8.clone());
if (t_26) != 0 {
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
t_27 = k_strata_kernel_json_de_types_RetentionRul_ab04170a_kdd22618f();
t_28 = __nm_bdec(x_8);
t_29 = __nm_cat(t_27, &*{t_28});
t_30 = k_strata_kernel_json_de_types_RetentionRul_ab04170a_k1908b979();
t_31 = __nm_cat(t_29, &*{t_30});
r_33 = Tstrata_types_Result_fdc6c61e { v: Arc::new(__nm_Tstrata_types_Result_fdc6c61e::C1(t_31)) };
} else {
let mut t_32: Tstrata_types_RetentionRule;
t_32 = Tstrata_types_RetentionRule { f_0: v_16, f_1: v_24 };
r_33 = Tstrata_types_Result_fdc6c61e { v: Arc::new(__nm_Tstrata_types_Result_fdc6c61e::C0(t_32)) };
}
r_35 = r_33;
}
__nm_Tstrata_types_Result_d1c4a92a::C1(__f0) => {
let mut v_34: Arc<String>;
v_34 = __f0;
r_35 = Tstrata_types_Result_fdc6c61e { v: Arc::new(__nm_Tstrata_types_Result_fdc6c61e::C1(v_34)) };
}
_ => {
__nm_trap();
}
}
}
r_37 = r_35;
}
__nm_Tstrata_types_Result_248e2173::C1(__f0) => {
let mut v_36: Arc<String>;
v_36 = __f0;
r_37 = Tstrata_types_Result_fdc6c61e { v: Arc::new(__nm_Tstrata_types_Result_fdc6c61e::C1(v_36)) };
}
_ => {
__nm_trap();
}
}
}
r_93 = r_37;
return r_93;
}

pub fn k_strata_kernel_json_de_types_RetentionRul_ab04170a_o1(mut v_38: Tstd_Map_3e2222ea) -> Tstrata_types_Result_fdc6c61e {
let mut t_39: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_40: Arc<String>;
let mut t_41: Tstd_Option_3ee93bd4;
let mut r_44: Tstd_Option_9b2c1158;
let mut x_45: Tstd_Option_9b2c1158;
let mut t_46: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_47: Arc<String>;
let mut t_48: Tstd_Option_3ee93bd4;
let mut r_51: Tstd_Option_af163e67;
let mut x_52: Tstd_Option_af163e67;
let mut x_53: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_60: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_61: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_68: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_69: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_70: Tstd_Option_28373926;
let mut t_71: Tstd_Option_28373926;
let mut t_73: u64;
let mut t_74: u64;
let mut r_92: Tstrata_types_Result_fdc6c61e;
let mut r_93: Tstrata_types_Result_fdc6c61e;
t_39 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_40 = k_strata_kernel_json_de_types_RetentionRul_ab04170a_ka0bfe6f6();
t_41 = k_std_map_get_a108ffd7_u(t_39, v_38.clone(), t_40);
{ let __nm_s = t_41;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_44 = k_strata_kernel_json_de_types_RetentionRul_ab04170a_kc7e1ad1e();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_42: Tstrata_types_Json;
let mut t_43: Tstrata_types_Result_248e2173;
v_42 = __f0;
t_43 = k_strata_kernel_json_de_u32_8630af84(v_42);
r_44 = Tstd_Option_9b2c1158 { v: Arc::new(__nm_Tstd_Option_9b2c1158::C1(t_43)) };
}
_ => {
__nm_trap();
}
}
}
x_45 = r_44;
t_46 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_47 = k_strata_kernel_json_de_types_RetentionRul_ab04170a_k52e3c1d7();
t_48 = k_std_map_get_a108ffd7_u(t_46, v_38, t_47);
{ let __nm_s = t_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_51 = k_strata_kernel_json_de_types_RetentionRul_ab04170a_kdcf0cdf9();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_49: Tstrata_types_Json;
let mut t_50: Tstrata_types_Result_d1c4a92a;
v_49 = __f0;
t_50 = k_strata_kernel_json_de_types_RetentionSta_e2b37941(v_49);
r_51 = Tstd_Option_af163e67 { v: Arc::new(__nm_Tstd_Option_af163e67::C1(t_50)) };
}
_ => {
__nm_trap();
}
}
}
x_52 = r_51;
x_53 = k_strata_kernel_json_de_types_RetentionRul_ab04170a_k102606b2();
{ let __nm_s = x_45.clone();
match &*__nm_s.v {
__nm_Tstd_Option_9b2c1158::C0 => {
r_60 = x_53;
}
__nm_Tstd_Option_9b2c1158::C1(__f0) => {
let mut v_54: Tstrata_types_Result_248e2173;
let mut r_59: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_54 = __f0.clone();
{ let __nm_s = v_54;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_248e2173::C0(__f0) => {
r_59 = x_53;
}
__nm_Tstrata_types_Result_248e2173::C1(__f0) => {
let mut v_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Tstd_Tuple2_c93ae201;
v_56 = __f0;
t_57 = k_strata_kernel_json_de_types_RetentionRul_ab04170a_ka0bfe6f6();
t_58 = Tstd_Tuple2_c93ae201 { f_0: t_57, f_1: v_56 };
r_59 = { let mut __t = x_53; let __v = t_58; __nm_push("strata.kernel.json.de.types.RetentionRule", &mut __t, __v); __t };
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
__nm_Tstd_Option_af163e67::C0 => {
r_68 = x_61;
}
__nm_Tstd_Option_af163e67::C1(__f0) => {
let mut v_62: Tstrata_types_Result_d1c4a92a;
let mut r_67: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_62 = __f0.clone();
{ let __nm_s = v_62;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d1c4a92a::C0(__f0) => {
r_67 = x_61;
}
__nm_Tstrata_types_Result_d1c4a92a::C1(__f0) => {
let mut v_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Tstd_Tuple2_c93ae201;
v_64 = __f0;
t_65 = k_strata_kernel_json_de_types_RetentionRul_ab04170a_k52e3c1d7();
t_66 = Tstd_Tuple2_c93ae201 { f_0: t_65, f_1: v_64 };
r_67 = { let mut __t = x_61; let __v = t_66; __nm_push("strata.kernel.json.de.types.RetentionRule", &mut __t, __v); __t };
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
t_70 = k_strata_kernel_json_de_types_RetentionRul_ab04170a_k4c24248d();
t_71 = t_70;
t_73 = 0u64;
t_74 = (x_69.len() as u64);
'l_L_75: loop {
__nm_tick("strata.kernel.json.de.types.RetentionRule");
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
let mut r_81: Tstrata_types_Result_248e2173;
let mut r_90: Tstrata_types_Result_fdc6c61e;
{ let __nm_s = x_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9b2c1158::C0 => {
r_81 = k_strata_kernel_json_de_types_RetentionRul_ab04170a_k2d51d75f();
}
__nm_Tstd_Option_9b2c1158::C1(__f0) => {
let mut v_80: Tstrata_types_Result_248e2173;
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
__nm_Tstrata_types_Result_248e2173::C0(__f0) => {
let mut v_82: u32;
let mut r_84: Tstrata_types_Result_d1c4a92a;
let mut r_88: Tstrata_types_Result_fdc6c61e;
v_82 = __f0;
{ let __nm_s = x_52;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_af163e67::C0 => {
r_84 = k_strata_kernel_json_de_types_RetentionRul_ab04170a_kf6f78ea0();
}
__nm_Tstd_Option_af163e67::C1(__f0) => {
let mut v_83: Tstrata_types_Result_d1c4a92a;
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
__nm_Tstrata_types_Result_d1c4a92a::C0(__f0) => {
let mut v_85: Tstrata_types_RetentionStart;
let mut t_86: Tstrata_types_RetentionRule;
v_85 = __f0;
t_86 = Tstrata_types_RetentionRule { f_0: v_82, f_1: v_85 };
r_88 = Tstrata_types_Result_fdc6c61e { v: Arc::new(__nm_Tstrata_types_Result_fdc6c61e::C0(t_86)) };
}
__nm_Tstrata_types_Result_d1c4a92a::C1(__f0) => {
let mut v_87: Arc<String>;
v_87 = __f0;
r_88 = Tstrata_types_Result_fdc6c61e { v: Arc::new(__nm_Tstrata_types_Result_fdc6c61e::C1(v_87)) };
}
_ => {
__nm_trap();
}
}
}
r_90 = r_88;
}
__nm_Tstrata_types_Result_248e2173::C1(__f0) => {
let mut v_89: Arc<String>;
v_89 = __f0;
r_90 = Tstrata_types_Result_fdc6c61e { v: Arc::new(__nm_Tstrata_types_Result_fdc6c61e::C1(v_89)) };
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
r_92 = Tstrata_types_Result_fdc6c61e { v: Arc::new(__nm_Tstrata_types_Result_fdc6c61e::C1(v_91.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_93 = r_92;
return r_93;
}

pub fn k_strata_kernel_json_de_types_RetentionSta_e2b37941(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_d1c4a92a {
let mut r_111: Tstrata_types_Result_d1c4a92a;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_5: Arc<String>;
v_5 = __f0.clone();
r_111 = k_strata_kernel_json_de_types_RetentionSta_e2b37941_o0(v_5);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_22: Tstd_Map_3e2222ea;
v_22 = __f0.clone();
r_111 = k_strata_kernel_json_de_types_RetentionSta_e2b37941_o1(v_22);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_RetentionSta_e2b37941_ke7b3c84f();
r_111 = k_strata_kernel_json_de_invalid_a1e55c1f_u(a0, t_0);
}
}
}
return r_111;
}

fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_k0c5479e0__nm_init() -> Arc<String> {
return Arc::new(String::from("unit"));
}

pub fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_k0c5479e0() -> Arc<String> { __nm_konst(1335716494974325991u64, "k_strata_kernel_json_de_types_RetentionSta_e2b37941_k0c5479e0", k_strata_kernel_json_de_types_RetentionSta_e2b37941_k0c5479e0__nm_init) }

fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_k2544c8cb__nm_init() -> Tstrata_types_Result_fda84735 {
return Tstrata_types_Result_fda84735 { v: Arc::new(__nm_Tstrata_types_Result_fda84735::C1(Arc::new(String::from("missing field `field`")))) };
}

pub fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_k2544c8cb() -> Tstrata_types_Result_fda84735 { __nm_konst(7760088874278029457u64, "k_strata_kernel_json_de_types_RetentionSta_e2b37941_k2544c8cb", k_strata_kernel_json_de_types_RetentionSta_e2b37941_k2544c8cb__nm_init) }

fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_k3d93a3e8__nm_init() -> Arc<String> {
return Arc::new(String::from("LastChanged"));
}

pub fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_k3d93a3e8() -> Arc<String> { __nm_konst(11563036439413543113u64, "k_strata_kernel_json_de_types_RetentionSta_e2b37941_k3d93a3e8", k_strata_kernel_json_de_types_RetentionSta_e2b37941_k3d93a3e8__nm_init) }

fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_k409cf41f__nm_init() -> Tstd_Option_ea54bddb {
return Tstd_Option_ea54bddb { v: Arc::new(__nm_Tstd_Option_ea54bddb::C0) };
}

pub fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_k409cf41f() -> Tstd_Option_ea54bddb { __nm_konst(5823238767176487814u64, "k_strata_kernel_json_de_types_RetentionSta_e2b37941_k409cf41f", k_strata_kernel_json_de_types_RetentionSta_e2b37941_k409cf41f__nm_init) }

fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_k63f02a01__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_k63f02a01() -> Tstd_Option_28373926 { __nm_konst(4977614846048129798u64, "k_strata_kernel_json_de_types_RetentionSta_e2b37941_k63f02a01", k_strata_kernel_json_de_types_RetentionSta_e2b37941_k63f02a01__nm_init) }

fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_k6b337305__nm_init() -> Arc<String> {
return Arc::new(String::from("Field"));
}

pub fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_k6b337305() -> Arc<String> { __nm_konst(14506247556226303090u64, "k_strata_kernel_json_de_types_RetentionSta_e2b37941_k6b337305", k_strata_kernel_json_de_types_RetentionSta_e2b37941_k6b337305__nm_init) }

fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_k7265751f__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown variant `"));
}

pub fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_k7265751f() -> Arc<String> { __nm_konst(4270966117886481354u64, "k_strata_kernel_json_de_types_RetentionSta_e2b37941_k7265751f", k_strata_kernel_json_de_types_RetentionSta_e2b37941_k7265751f__nm_init) }

fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_k76759237__nm_init() -> Arc<String> {
return Arc::new(String::from("`, expected one of `Created`, `LastChanged`, `Field`"));
}

pub fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_k76759237() -> Arc<String> { __nm_konst(5960732247297322953u64, "k_strata_kernel_json_de_types_RetentionSta_e2b37941_k76759237", k_strata_kernel_json_de_types_RetentionSta_e2b37941_k76759237__nm_init) }

fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_k78a774f6__nm_init() -> Arc<String> {
return Arc::new(String::from("Created"));
}

pub fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_k78a774f6() -> Arc<String> { __nm_konst(7044675263575247900u64, "k_strata_kernel_json_de_types_RetentionSta_e2b37941_k78a774f6", k_strata_kernel_json_de_types_RetentionSta_e2b37941_k78a774f6__nm_init) }

fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_k80bcfdb1__nm_init() -> Arc<String> {
return Arc::new(String::from("field"));
}

pub fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_k80bcfdb1() -> Arc<String> { __nm_konst(3713458813249544274u64, "k_strata_kernel_json_de_types_RetentionSta_e2b37941_k80bcfdb1", k_strata_kernel_json_de_types_RetentionSta_e2b37941_k80bcfdb1__nm_init) }

fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_k846044c8__nm_init() -> Arc<String> {
return Arc::new(String::from("struct variant"));
}

pub fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_k846044c8() -> Arc<String> { __nm_konst(761714825649986014u64, "k_strata_kernel_json_de_types_RetentionSta_e2b37941_k846044c8", k_strata_kernel_json_de_types_RetentionSta_e2b37941_k846044c8__nm_init) }

fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_k847341e3__nm_init() -> Tstrata_types_Result_d1c4a92a {
let mut t_0: Tstrata_types_RetentionStart;
t_0 = Tstrata_types_RetentionStart { v: Arc::new(__nm_Tstrata_types_RetentionStart::C0) };
return Tstrata_types_Result_d1c4a92a { v: Arc::new(__nm_Tstrata_types_Result_d1c4a92a::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_k847341e3() -> Tstrata_types_Result_d1c4a92a { __nm_konst(17730204336745188239u64, "k_strata_kernel_json_de_types_RetentionSta_e2b37941_k847341e3", k_strata_kernel_json_de_types_RetentionSta_e2b37941_k847341e3__nm_init) }

fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_kb9d45279__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_kb9d45279() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(13298575013610190991u64, "k_strata_kernel_json_de_types_RetentionSta_e2b37941_kb9d45279", k_strata_kernel_json_de_types_RetentionSta_e2b37941_kb9d45279__nm_init) }

fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_kd6494680__nm_init() -> Tstrata_types_Result_d1c4a92a {
return Tstrata_types_Result_d1c4a92a { v: Arc::new(__nm_Tstrata_types_Result_d1c4a92a::C1(Arc::new(String::from("invalid type: unit variant, expected struct variant")))) };
}

pub fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_kd6494680() -> Tstrata_types_Result_d1c4a92a { __nm_konst(9645688626672606317u64, "k_strata_kernel_json_de_types_RetentionSta_e2b37941_kd6494680", k_strata_kernel_json_de_types_RetentionSta_e2b37941_kd6494680__nm_init) }

fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_kdfb746f7__nm_init() -> Tstrata_types_Result_d1c4a92a {
let mut t_0: Tstrata_types_RetentionStart;
t_0 = Tstrata_types_RetentionStart { v: Arc::new(__nm_Tstrata_types_RetentionStart::C1) };
return Tstrata_types_Result_d1c4a92a { v: Arc::new(__nm_Tstrata_types_Result_d1c4a92a::C0(t_0)) };
}

pub fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_kdfb746f7() -> Tstrata_types_Result_d1c4a92a { __nm_konst(17716280892918815792u64, "k_strata_kernel_json_de_types_RetentionSta_e2b37941_kdfb746f7", k_strata_kernel_json_de_types_RetentionSta_e2b37941_kdfb746f7__nm_init) }

fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_ke4d1575f__nm_init() -> Tstrata_types_Result_d1c4a92a {
return Tstrata_types_Result_d1c4a92a { v: Arc::new(__nm_Tstrata_types_Result_d1c4a92a::C1(Arc::new(String::from("invalid value: map, expected map with a single key")))) };
}

pub fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_ke4d1575f() -> Tstrata_types_Result_d1c4a92a { __nm_konst(3926154825358044240u64, "k_strata_kernel_json_de_types_RetentionSta_e2b37941_ke4d1575f", k_strata_kernel_json_de_types_RetentionSta_e2b37941_ke4d1575f__nm_init) }

fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_ke7b3c84f__nm_init() -> Arc<String> {
return Arc::new(String::from("string or map"));
}

pub fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_ke7b3c84f() -> Arc<String> { __nm_konst(3776443660843257437u64, "k_strata_kernel_json_de_types_RetentionSta_e2b37941_ke7b3c84f", k_strata_kernel_json_de_types_RetentionSta_e2b37941_ke7b3c84f__nm_init) }

pub fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_o0(mut v_5: Arc<String>) -> Tstrata_types_Result_d1c4a92a {
let mut x_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: u8;
let mut r_19: Tstrata_types_Result_d1c4a92a;
let mut r_111: Tstrata_types_Result_d1c4a92a;
x_6 = v_5;
t_7 = k_strata_kernel_json_de_types_RetentionSta_e2b37941_k78a774f6();
t_8 = __nm_seq(&*{x_6.clone()}, &*{t_7});
if (t_8) != 0 {
r_19 = k_strata_kernel_json_de_types_RetentionSta_e2b37941_k847341e3();
} else {
let mut t_9: Arc<String>;
let mut t_10: u8;
let mut r_18: Tstrata_types_Result_d1c4a92a;
t_9 = k_strata_kernel_json_de_types_RetentionSta_e2b37941_k3d93a3e8();
t_10 = __nm_seq(&*{x_6.clone()}, &*{t_9});
if (t_10) != 0 {
r_18 = k_strata_kernel_json_de_types_RetentionSta_e2b37941_kdfb746f7();
} else {
let mut t_11: Arc<String>;
let mut t_12: u8;
let mut r_17: Tstrata_types_Result_d1c4a92a;
t_11 = k_strata_kernel_json_de_types_RetentionSta_e2b37941_k6b337305();
t_12 = __nm_seq(&*{x_6.clone()}, &*{t_11});
if (t_12) != 0 {
r_17 = k_strata_kernel_json_de_types_RetentionSta_e2b37941_kd6494680();
} else {
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
t_13 = k_strata_kernel_json_de_types_RetentionSta_e2b37941_k7265751f();
t_14 = __nm_cat(t_13, &*{x_6});
t_15 = k_strata_kernel_json_de_types_RetentionSta_e2b37941_k76759237();
t_16 = __nm_cat(t_14, &*{t_15});
r_17 = Tstrata_types_Result_d1c4a92a { v: Arc::new(__nm_Tstrata_types_Result_d1c4a92a::C1(t_16)) };
}
r_18 = r_17;
}
r_19 = r_18;
}
r_111 = r_19;
return r_111;
}

pub fn k_strata_kernel_json_de_types_RetentionSta_e2b37941_o1(mut v_22: Tstd_Map_3e2222ea) -> Tstrata_types_Result_d1c4a92a {
let mut t_23: Big;
let mut t_24: Big;
let mut t_25: u8;
let mut r_110: Tstrata_types_Result_d1c4a92a;
let mut r_111: Tstrata_types_Result_d1c4a92a;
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
let mut r_109: Tstrata_types_Result_d1c4a92a;
t_26 = k_std_map_entries_cdcfb600(v_22);
t_27 = Big::S(0i64);
t_28 = __nm_bofu((((t_26.len() as u64)) as u128));
if (((__nm_blt(t_27.clone(), Big::S(0i64))) | (__nm_ble(t_28, t_27.clone())))) != 0 {
__nm_fail("strata.kernel.json.de.types.RetentionStart", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_29 = {t_26}[__nm_ix(((__nm_btos(t_27)) as u64))].clone();
t_30 = k_strata_kernel_json_de_types_RetentionSta_e2b37941_k78a774f6();
t_31 = __nm_seq(&*{t_29.f_0.clone()}, &*{t_30});
if (t_31) != 0 {
let mut r_42: Tstrata_types_Result_d1c4a92a;
{ let __nm_s = t_29.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_42 = k_strata_kernel_json_de_types_RetentionSta_e2b37941_k847341e3();
}
_ => {
let mut t_33: Arc<String>;
t_33 = k_strata_kernel_json_de_types_RetentionSta_e2b37941_k0c5479e0();
r_42 = k_strata_kernel_json_de_invalid_a1e55c1f_u(t_29.f_1, t_33);
}
}
}
r_109 = r_42;
} else {
let mut t_43: Arc<String>;
let mut t_44: u8;
let mut r_108: Tstrata_types_Result_d1c4a92a;
t_43 = k_strata_kernel_json_de_types_RetentionSta_e2b37941_k3d93a3e8();
t_44 = __nm_seq(&*{t_29.f_0.clone()}, &*{t_43});
if (t_44) != 0 {
let mut r_55: Tstrata_types_Result_d1c4a92a;
{ let __nm_s = t_29.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_55 = k_strata_kernel_json_de_types_RetentionSta_e2b37941_kdfb746f7();
}
_ => {
let mut t_46: Arc<String>;
t_46 = k_strata_kernel_json_de_types_RetentionSta_e2b37941_k0c5479e0();
r_55 = k_strata_kernel_json_de_invalid_a1e55c1f_u(t_29.f_1, t_46);
}
}
}
r_108 = r_55;
} else {
let mut t_56: Arc<String>;
let mut t_57: u8;
let mut r_107: Tstrata_types_Result_d1c4a92a;
t_56 = k_strata_kernel_json_de_types_RetentionSta_e2b37941_k6b337305();
t_57 = __nm_seq(&*{t_29.f_0.clone()}, &*{t_56});
if (t_57) != 0 {
let mut r_102: Tstrata_types_Result_d1c4a92a;
{ let __nm_s = t_29.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_67: Tstd_Map_3e2222ea;
let mut t_68: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_69: Arc<String>;
let mut t_70: Tstd_Option_3ee93bd4;
let mut r_73: Tstd_Option_ea54bddb;
let mut x_74: Tstd_Option_ea54bddb;
let mut x_75: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_82: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_83: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_84: Tstd_Option_28373926;
let mut t_85: Tstd_Option_28373926;
let mut t_87: u64;
let mut t_88: u64;
let mut r_101: Tstrata_types_Result_d1c4a92a;
v_67 = __f0.clone();
t_68 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_69 = k_strata_kernel_json_de_types_RetentionSta_e2b37941_k80bcfdb1();
t_70 = k_std_map_get_a108ffd7_u(t_68, v_67, t_69);
{ let __nm_s = t_70;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_73 = k_strata_kernel_json_de_types_RetentionSta_e2b37941_k409cf41f();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_71: Tstrata_types_Json;
let mut t_72: Tstrata_types_Result_fda84735;
v_71 = __f0;
t_72 = k_strata_kernel_json_de_types_FieldId_b1ab4992(v_71);
r_73 = Tstd_Option_ea54bddb { v: Arc::new(__nm_Tstd_Option_ea54bddb::C1(t_72)) };
}
_ => {
__nm_trap();
}
}
}
x_74 = r_73;
x_75 = k_strata_kernel_json_de_types_RetentionSta_e2b37941_kb9d45279();
{ let __nm_s = x_74.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ea54bddb::C0 => {
r_82 = x_75;
}
__nm_Tstd_Option_ea54bddb::C1(__f0) => {
let mut v_76: Tstrata_types_Result_fda84735;
let mut r_81: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_76 = __f0.clone();
{ let __nm_s = v_76;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
r_81 = x_75;
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
let mut v_78: Arc<String>;
let mut t_79: Arc<String>;
let mut t_80: Tstd_Tuple2_c93ae201;
v_78 = __f0;
t_79 = k_strata_kernel_json_de_types_RetentionSta_e2b37941_k80bcfdb1();
t_80 = Tstd_Tuple2_c93ae201 { f_0: t_79, f_1: v_78 };
r_81 = { let mut __t = x_75; let __v = t_80; __nm_push("strata.kernel.json.de.types.RetentionStart", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_82 = r_81;
}
_ => {
__nm_trap();
}
}
}
x_83 = r_82;
t_84 = k_strata_kernel_json_de_types_RetentionSta_e2b37941_k63f02a01();
t_85 = t_84;
t_87 = 0u64;
t_88 = (x_83.len() as u64);
'l_L_89: loop {
__nm_tick("strata.kernel.json.de.types.RetentionStart");
let mut t_86: Tstd_Tuple2_c93ae201;
let mut r_93: Tstd_Option_28373926;
if ((((t_87) >= (t_88)) as u8)) != 0 {
break 'l_L_89;
} else {
}
t_86 = x_83[__nm_ix(t_87)].clone();
{ let __nm_s = t_85.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_93 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_86)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_90: Tstd_Tuple2_c93ae201;
let mut t_91: u8;
let mut r_92: Tstd_Option_28373926;
v_90 = __f0.clone();
t_91 = __nm_slt(&*{t_86.f_0.clone()}, &*{v_90.f_0});
if (t_91) != 0 {
r_92 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_86)) };
} else {
r_92 = t_85;
}
r_93 = r_92;
}
_ => {
__nm_trap();
}
}
}
t_85 = r_93;
t_87 = (t_87).wrapping_add(1u64);
}
{ let __nm_s = t_85;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_95: Tstrata_types_Result_fda84735;
let mut r_99: Tstrata_types_Result_d1c4a92a;
{ let __nm_s = x_74;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ea54bddb::C0 => {
r_95 = k_strata_kernel_json_de_types_RetentionSta_e2b37941_k2544c8cb();
}
__nm_Tstd_Option_ea54bddb::C1(__f0) => {
let mut v_94: Tstrata_types_Result_fda84735;
v_94 = __f0;
r_95 = v_94;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_95;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fda84735::C0(__f0) => {
let mut v_96: Tstrata_types_FieldId;
let mut t_97: Tstrata_types_RetentionStart;
v_96 = __f0;
t_97 = Tstrata_types_RetentionStart { v: Arc::new(__nm_Tstrata_types_RetentionStart::C2(v_96)) };
r_99 = Tstrata_types_Result_d1c4a92a { v: Arc::new(__nm_Tstrata_types_Result_d1c4a92a::C0(t_97)) };
}
__nm_Tstrata_types_Result_fda84735::C1(__f0) => {
let mut v_98: Arc<String>;
v_98 = __f0;
r_99 = Tstrata_types_Result_d1c4a92a { v: Arc::new(__nm_Tstrata_types_Result_d1c4a92a::C1(v_98)) };
}
_ => {
__nm_trap();
}
}
}
r_101 = r_99;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_100: Tstd_Tuple2_c93ae201;
v_100 = __f0;
r_101 = Tstrata_types_Result_d1c4a92a { v: Arc::new(__nm_Tstrata_types_Result_d1c4a92a::C1(v_100.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_102 = r_101;
}
_ => {
let mut t_58: Arc<String>;
t_58 = k_strata_kernel_json_de_types_RetentionSta_e2b37941_k846044c8();
r_102 = k_strata_kernel_json_de_invalid_a1e55c1f_u(t_29.f_1, t_58);
}
}
}
r_107 = r_102;
} else {
let mut t_103: Arc<String>;
let mut t_104: Arc<String>;
let mut t_105: Arc<String>;
let mut t_106: Arc<String>;
t_103 = k_strata_kernel_json_de_types_RetentionSta_e2b37941_k7265751f();
t_104 = __nm_cat(t_103, &*{t_29.f_0});
t_105 = k_strata_kernel_json_de_types_RetentionSta_e2b37941_k76759237();
t_106 = __nm_cat(t_104, &*{t_105});
r_107 = Tstrata_types_Result_d1c4a92a { v: Arc::new(__nm_Tstrata_types_Result_d1c4a92a::C1(t_106)) };
}
r_108 = r_107;
}
r_109 = r_108;
}
r_110 = r_109;
} else {
r_110 = k_strata_kernel_json_de_types_RetentionSta_e2b37941_ke4d1575f();
}
r_111 = r_110;
return r_111;
}

pub fn k_strata_kernel_json_de_types_RoleDef_278fae36(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_02d8adfa {
let mut r_93: Tstrata_types_Result_02d8adfa;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_93 = k_strata_kernel_json_de_types_RoleDef_278fae36_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_38: Tstd_Map_3e2222ea;
v_38 = __f0.clone();
r_93 = k_strata_kernel_json_de_types_RoleDef_278fae36_o1(v_38);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_RoleDef_278fae36_k3ec0d572();
r_93 = k_strata_kernel_json_de_invalid_6f705d4c_u(a0, t_0);
}
}
}
return r_93;
}

fn k_strata_kernel_json_de_types_RoleDef_278fae36_k0084bd80__nm_init() -> Tstrata_types_Result_165047e6 {
return Tstrata_types_Result_165047e6 { v: Arc::new(__nm_Tstrata_types_Result_165047e6::C1(Arc::new(String::from("missing field `id`")))) };
}

pub fn k_strata_kernel_json_de_types_RoleDef_278fae36_k0084bd80() -> Tstrata_types_Result_165047e6 { __nm_konst(3203950411500730334u64, "k_strata_kernel_json_de_types_RoleDef_278fae36_k0084bd80", k_strata_kernel_json_de_types_RoleDef_278fae36_k0084bd80__nm_init) }

fn k_strata_kernel_json_de_types_RoleDef_278fae36_k0178cfd3__nm_init() -> Arc<String> {
return Arc::new(String::from("label"));
}

pub fn k_strata_kernel_json_de_types_RoleDef_278fae36_k0178cfd3() -> Arc<String> { __nm_konst(3291273692229283932u64, "k_strata_kernel_json_de_types_RoleDef_278fae36_k0178cfd3", k_strata_kernel_json_de_types_RoleDef_278fae36_k0178cfd3__nm_init) }

fn k_strata_kernel_json_de_types_RoleDef_278fae36_k299e6246__nm_init() -> Tstd_Option_89987043 {
return Tstd_Option_89987043 { v: Arc::new(__nm_Tstd_Option_89987043::C0) };
}

pub fn k_strata_kernel_json_de_types_RoleDef_278fae36_k299e6246() -> Tstd_Option_89987043 { __nm_konst(10574891630013430148u64, "k_strata_kernel_json_de_types_RoleDef_278fae36_k299e6246", k_strata_kernel_json_de_types_RoleDef_278fae36_k299e6246__nm_init) }

fn k_strata_kernel_json_de_types_RoleDef_278fae36_k2c40854e__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("invalid length 1, expected struct RoleDef with 2 elements")))) };
}

pub fn k_strata_kernel_json_de_types_RoleDef_278fae36_k2c40854e() -> Tstrata_types_Result_bf59562b { __nm_konst(3778972387064389041u64, "k_strata_kernel_json_de_types_RoleDef_278fae36_k2c40854e", k_strata_kernel_json_de_types_RoleDef_278fae36_k2c40854e__nm_init) }

fn k_strata_kernel_json_de_types_RoleDef_278fae36_k2f6c23d1__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_RoleDef_278fae36_k2f6c23d1() -> Arc<String> { __nm_konst(11200056418562295524u64, "k_strata_kernel_json_de_types_RoleDef_278fae36_k2f6c23d1", k_strata_kernel_json_de_types_RoleDef_278fae36_k2f6c23d1__nm_init) }

fn k_strata_kernel_json_de_types_RoleDef_278fae36_k3ec0d572__nm_init() -> Arc<String> {
return Arc::new(String::from("struct RoleDef"));
}

pub fn k_strata_kernel_json_de_types_RoleDef_278fae36_k3ec0d572() -> Arc<String> { __nm_konst(15411720476217062330u64, "k_strata_kernel_json_de_types_RoleDef_278fae36_k3ec0d572", k_strata_kernel_json_de_types_RoleDef_278fae36_k3ec0d572__nm_init) }

fn k_strata_kernel_json_de_types_RoleDef_278fae36_k5f025a0d__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_RoleDef_278fae36_k5f025a0d() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(10990807587216424047u64, "k_strata_kernel_json_de_types_RoleDef_278fae36_k5f025a0d", k_strata_kernel_json_de_types_RoleDef_278fae36_k5f025a0d__nm_init) }

fn k_strata_kernel_json_de_types_RoleDef_278fae36_k71c18831__nm_init() -> Arc<String> {
return Arc::new(String::from("id"));
}

pub fn k_strata_kernel_json_de_types_RoleDef_278fae36_k71c18831() -> Arc<String> { __nm_konst(2883114348104497878u64, "k_strata_kernel_json_de_types_RoleDef_278fae36_k71c18831", k_strata_kernel_json_de_types_RoleDef_278fae36_k71c18831__nm_init) }

fn k_strata_kernel_json_de_types_RoleDef_278fae36_k770d37be__nm_init() -> Tstd_Option_f2e77094 {
return Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C0) };
}

pub fn k_strata_kernel_json_de_types_RoleDef_278fae36_k770d37be() -> Tstd_Option_f2e77094 { __nm_konst(524051406624491265u64, "k_strata_kernel_json_de_types_RoleDef_278fae36_k770d37be", k_strata_kernel_json_de_types_RoleDef_278fae36_k770d37be__nm_init) }

fn k_strata_kernel_json_de_types_RoleDef_278fae36_kbfa7999c__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `label`")))) };
}

pub fn k_strata_kernel_json_de_types_RoleDef_278fae36_kbfa7999c() -> Tstrata_types_Result_bf59562b { __nm_konst(14859320203994404724u64, "k_strata_kernel_json_de_types_RoleDef_278fae36_kbfa7999c", k_strata_kernel_json_de_types_RoleDef_278fae36_kbfa7999c__nm_init) }

fn k_strata_kernel_json_de_types_RoleDef_278fae36_kc2f295b2__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_RoleDef_278fae36_kc2f295b2() -> Arc<String> { __nm_konst(6264935566585109338u64, "k_strata_kernel_json_de_types_RoleDef_278fae36_kc2f295b2", k_strata_kernel_json_de_types_RoleDef_278fae36_kc2f295b2__nm_init) }

fn k_strata_kernel_json_de_types_RoleDef_278fae36_kce550d3d__nm_init() -> Tstrata_types_Result_165047e6 {
return Tstrata_types_Result_165047e6 { v: Arc::new(__nm_Tstrata_types_Result_165047e6::C1(Arc::new(String::from("invalid length 0, expected struct RoleDef with 2 elements")))) };
}

pub fn k_strata_kernel_json_de_types_RoleDef_278fae36_kce550d3d() -> Tstrata_types_Result_165047e6 { __nm_konst(13501751089872641787u64, "k_strata_kernel_json_de_types_RoleDef_278fae36_kce550d3d", k_strata_kernel_json_de_types_RoleDef_278fae36_kce550d3d__nm_init) }

fn k_strata_kernel_json_de_types_RoleDef_278fae36_kfc8b4bdb__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_RoleDef_278fae36_kfc8b4bdb() -> Tstd_Option_28373926 { __nm_konst(6471396555395856482u64, "k_strata_kernel_json_de_types_RoleDef_278fae36_kfc8b4bdb", k_strata_kernel_json_de_types_RoleDef_278fae36_kfc8b4bdb__nm_init) }

pub fn k_strata_kernel_json_de_types_RoleDef_278fae36_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_02d8adfa {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_165047e6;
let mut x_15: Tstrata_types_Result_165047e6;
let mut r_37: Tstrata_types_Result_02d8adfa;
let mut r_93: Tstrata_types_Result_02d8adfa;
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
__nm_fail("strata.kernel.json.de.types.RoleDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_types_RoleId_69fd356f(t_13);
} else {
r_14 = k_strata_kernel_json_de_types_RoleDef_278fae36_kce550d3d();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_165047e6::C0(__f0) => {
let mut v_16: Tstrata_types_RoleId;
let mut t_17: Big;
let mut t_18: u8;
let mut r_22: Tstrata_types_Result_bf59562b;
let mut x_23: Tstrata_types_Result_bf59562b;
let mut r_35: Tstrata_types_Result_02d8adfa;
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
__nm_fail("strata.kernel.json.de.types.RoleDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_21 = {v_7}[__nm_ix(((__nm_btos(t_19)) as u64))].clone();
r_22 = k_strata_kernel_json_de_str_172dcb3a(t_21);
} else {
r_22 = k_strata_kernel_json_de_types_RoleDef_278fae36_k2c40854e();
}
x_23 = r_22;
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_24: Arc<String>;
let mut t_25: Big;
let mut t_26: u8;
let mut r_33: Tstrata_types_Result_02d8adfa;
v_24 = __f0;
t_25 = Big::S(2i64);
t_26 = __nm_blt(t_25, x_8.clone());
if (t_26) != 0 {
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
t_27 = k_strata_kernel_json_de_types_RoleDef_278fae36_k2f6c23d1();
t_28 = __nm_bdec(x_8);
t_29 = __nm_cat(t_27, &*{t_28});
t_30 = k_strata_kernel_json_de_types_RoleDef_278fae36_kc2f295b2();
t_31 = __nm_cat(t_29, &*{t_30});
r_33 = Tstrata_types_Result_02d8adfa { v: Arc::new(__nm_Tstrata_types_Result_02d8adfa::C1(t_31)) };
} else {
let mut t_32: Tstrata_types_RoleDef;
t_32 = Tstrata_types_RoleDef { f_0: v_16, f_1: v_24 };
r_33 = Tstrata_types_Result_02d8adfa { v: Arc::new(__nm_Tstrata_types_Result_02d8adfa::C0(t_32)) };
}
r_35 = r_33;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_34: Arc<String>;
v_34 = __f0;
r_35 = Tstrata_types_Result_02d8adfa { v: Arc::new(__nm_Tstrata_types_Result_02d8adfa::C1(v_34)) };
}
_ => {
__nm_trap();
}
}
}
r_37 = r_35;
}
__nm_Tstrata_types_Result_165047e6::C1(__f0) => {
let mut v_36: Arc<String>;
v_36 = __f0;
r_37 = Tstrata_types_Result_02d8adfa { v: Arc::new(__nm_Tstrata_types_Result_02d8adfa::C1(v_36)) };
}
_ => {
__nm_trap();
}
}
}
r_93 = r_37;
return r_93;
}

pub fn k_strata_kernel_json_de_types_RoleDef_278fae36_o1(mut v_38: Tstd_Map_3e2222ea) -> Tstrata_types_Result_02d8adfa {
let mut t_39: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_40: Arc<String>;
let mut t_41: Tstd_Option_3ee93bd4;
let mut r_44: Tstd_Option_89987043;
let mut x_45: Tstd_Option_89987043;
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
let mut r_92: Tstrata_types_Result_02d8adfa;
let mut r_93: Tstrata_types_Result_02d8adfa;
t_39 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_40 = k_strata_kernel_json_de_types_RoleDef_278fae36_k71c18831();
t_41 = k_std_map_get_a108ffd7_u(t_39, v_38.clone(), t_40);
{ let __nm_s = t_41;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_44 = k_strata_kernel_json_de_types_RoleDef_278fae36_k299e6246();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_42: Tstrata_types_Json;
let mut t_43: Tstrata_types_Result_165047e6;
v_42 = __f0;
t_43 = k_strata_kernel_json_de_types_RoleId_69fd356f(v_42);
r_44 = Tstd_Option_89987043 { v: Arc::new(__nm_Tstd_Option_89987043::C1(t_43)) };
}
_ => {
__nm_trap();
}
}
}
x_45 = r_44;
t_46 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_47 = k_strata_kernel_json_de_types_RoleDef_278fae36_k0178cfd3();
t_48 = k_std_map_get_a108ffd7_u(t_46, v_38, t_47);
{ let __nm_s = t_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_51 = k_strata_kernel_json_de_types_RoleDef_278fae36_k770d37be();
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
x_53 = k_strata_kernel_json_de_types_RoleDef_278fae36_k5f025a0d();
{ let __nm_s = x_45.clone();
match &*__nm_s.v {
__nm_Tstd_Option_89987043::C0 => {
r_60 = x_53;
}
__nm_Tstd_Option_89987043::C1(__f0) => {
let mut v_54: Tstrata_types_Result_165047e6;
let mut r_59: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_54 = __f0.clone();
{ let __nm_s = v_54;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_165047e6::C0(__f0) => {
r_59 = x_53;
}
__nm_Tstrata_types_Result_165047e6::C1(__f0) => {
let mut v_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Tstd_Tuple2_c93ae201;
v_56 = __f0;
t_57 = k_strata_kernel_json_de_types_RoleDef_278fae36_k71c18831();
t_58 = Tstd_Tuple2_c93ae201 { f_0: t_57, f_1: v_56 };
r_59 = { let mut __t = x_53; let __v = t_58; __nm_push("strata.kernel.json.de.types.RoleDef", &mut __t, __v); __t };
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
t_65 = k_strata_kernel_json_de_types_RoleDef_278fae36_k0178cfd3();
t_66 = Tstd_Tuple2_c93ae201 { f_0: t_65, f_1: v_64 };
r_67 = { let mut __t = x_61; let __v = t_66; __nm_push("strata.kernel.json.de.types.RoleDef", &mut __t, __v); __t };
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
t_70 = k_strata_kernel_json_de_types_RoleDef_278fae36_kfc8b4bdb();
t_71 = t_70;
t_73 = 0u64;
t_74 = (x_69.len() as u64);
'l_L_75: loop {
__nm_tick("strata.kernel.json.de.types.RoleDef");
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
let mut r_81: Tstrata_types_Result_165047e6;
let mut r_90: Tstrata_types_Result_02d8adfa;
{ let __nm_s = x_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_89987043::C0 => {
r_81 = k_strata_kernel_json_de_types_RoleDef_278fae36_k0084bd80();
}
__nm_Tstd_Option_89987043::C1(__f0) => {
let mut v_80: Tstrata_types_Result_165047e6;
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
__nm_Tstrata_types_Result_165047e6::C0(__f0) => {
let mut v_82: Tstrata_types_RoleId;
let mut r_84: Tstrata_types_Result_bf59562b;
let mut r_88: Tstrata_types_Result_02d8adfa;
v_82 = __f0;
{ let __nm_s = x_52;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_84 = k_strata_kernel_json_de_types_RoleDef_278fae36_kbfa7999c();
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
let mut t_86: Tstrata_types_RoleDef;
v_85 = __f0;
t_86 = Tstrata_types_RoleDef { f_0: v_82, f_1: v_85 };
r_88 = Tstrata_types_Result_02d8adfa { v: Arc::new(__nm_Tstrata_types_Result_02d8adfa::C0(t_86)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_87: Arc<String>;
v_87 = __f0;
r_88 = Tstrata_types_Result_02d8adfa { v: Arc::new(__nm_Tstrata_types_Result_02d8adfa::C1(v_87)) };
}
_ => {
__nm_trap();
}
}
}
r_90 = r_88;
}
__nm_Tstrata_types_Result_165047e6::C1(__f0) => {
let mut v_89: Arc<String>;
v_89 = __f0;
r_90 = Tstrata_types_Result_02d8adfa { v: Arc::new(__nm_Tstrata_types_Result_02d8adfa::C1(v_89)) };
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
r_92 = Tstrata_types_Result_02d8adfa { v: Arc::new(__nm_Tstrata_types_Result_02d8adfa::C1(v_91.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_93 = r_92;
return r_93;
}

pub fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_73085862 {
let mut r_125: Tstrata_types_Result_73085862;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_125 = k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_49: Tstd_Map_3e2222ea;
v_49 = __f0.clone();
r_125 = k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_o1(v_49);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k5000d3a5();
r_125 = k_strata_kernel_json_de_invalid_a7e36df2_u(a0, t_0);
}
}
}
return r_125;
}

fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k2a2c8209__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("invalid length 2, expected struct UniqueDef with 3 elements")))) };
}

pub fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k2a2c8209() -> Tstrata_types_Result_bf59562b { __nm_konst(18248631797611348928u64, "k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k2a2c8209", k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k2a2c8209__nm_init) }

fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k32ca0ae0__nm_init() -> Tstd_Option_f2e77094 {
return Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C0) };
}

pub fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k32ca0ae0() -> Tstd_Option_f2e77094 { __nm_konst(5774144449265273095u64, "k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k32ca0ae0", k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k32ca0ae0__nm_init) }

fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k4abdbc04__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k4abdbc04() -> Arc<String> { __nm_konst(6236319344060579392u64, "k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k4abdbc04", k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k4abdbc04__nm_init) }

fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k5000d3a5__nm_init() -> Arc<String> {
return Arc::new(String::from("struct UniqueDef"));
}

pub fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k5000d3a5() -> Arc<String> { __nm_konst(5357290686264296683u64, "k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k5000d3a5", k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k5000d3a5__nm_init) }

fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k5edc9541__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k5edc9541() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(17891527277704421671u64, "k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k5edc9541", k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k5edc9541__nm_init) }

fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k643d4842__nm_init() -> Arc<String> {
return Arc::new(String::from("fields"));
}

pub fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k643d4842() -> Arc<String> { __nm_konst(16481554888052334607u64, "k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k643d4842", k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k643d4842__nm_init) }

fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k7b7fb71b__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k7b7fb71b() -> Arc<String> { __nm_konst(15880219230145542146u64, "k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k7b7fb71b", k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k7b7fb71b__nm_init) }

fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k80414f78__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k80414f78() -> Tstd_Option_28373926 { __nm_konst(15813909007283152580u64, "k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k80414f78", k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k80414f78__nm_init) }

fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k845f78d2__nm_init() -> Arc<String> {
return Arc::new(String::from("id"));
}

pub fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k845f78d2() -> Arc<String> { __nm_konst(10872211447280689811u64, "k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k845f78d2", k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k845f78d2__nm_init) }

fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k912059a6__nm_init() -> Tstd_Option_972df788 {
return Tstd_Option_972df788 { v: Arc::new(__nm_Tstd_Option_972df788::C0) };
}

pub fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k912059a6() -> Tstd_Option_972df788 { __nm_konst(12656971368232046490u64, "k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k912059a6", k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k912059a6__nm_init) }

fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k98b910ba__nm_init() -> Tstrata_types_Result_0b3adb3f {
return Tstrata_types_Result_0b3adb3f { v: Arc::new(__nm_Tstrata_types_Result_0b3adb3f::C1(Arc::new(String::from("missing field `id`")))) };
}

pub fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k98b910ba() -> Tstrata_types_Result_0b3adb3f { __nm_konst(12759977956329818104u64, "k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k98b910ba", k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k98b910ba__nm_init) }

fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_ka0e368d6__nm_init() -> Tstrata_types_Result_45087c4d {
return Tstrata_types_Result_45087c4d { v: Arc::new(__nm_Tstrata_types_Result_45087c4d::C1(Arc::new(String::from("missing field `fields`")))) };
}

pub fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_ka0e368d6() -> Tstrata_types_Result_45087c4d { __nm_konst(5156425562546986921u64, "k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_ka0e368d6", k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_ka0e368d6__nm_init) }

fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kaf33b338__nm_init() -> Tstd_Option_0636bcbe {
return Tstd_Option_0636bcbe { v: Arc::new(__nm_Tstd_Option_0636bcbe::C0) };
}

pub fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kaf33b338() -> Tstd_Option_0636bcbe { __nm_konst(10789239857794189801u64, "k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kaf33b338", k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kaf33b338__nm_init) }

fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kbbe387d3__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `message`")))) };
}

pub fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kbbe387d3() -> Tstrata_types_Result_bf59562b { __nm_konst(7693360263493707159u64, "k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kbbe387d3", k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kbbe387d3__nm_init) }

fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kc4721c0b__nm_init() -> Tstrata_types_Result_0b3adb3f {
return Tstrata_types_Result_0b3adb3f { v: Arc::new(__nm_Tstrata_types_Result_0b3adb3f::C1(Arc::new(String::from("invalid length 0, expected struct UniqueDef with 3 elements")))) };
}

pub fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kc4721c0b() -> Tstrata_types_Result_0b3adb3f { __nm_konst(5544993757597167338u64, "k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kc4721c0b", k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kc4721c0b__nm_init) }

fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kcd139ed5__nm_init() -> Tstrata_types_Result_45087c4d {
return Tstrata_types_Result_45087c4d { v: Arc::new(__nm_Tstrata_types_Result_45087c4d::C1(Arc::new(String::from("invalid length 1, expected struct UniqueDef with 3 elements")))) };
}

pub fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kcd139ed5() -> Tstrata_types_Result_45087c4d { __nm_konst(8217090966000665693u64, "k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kcd139ed5", k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kcd139ed5__nm_init) }

fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kd57e0a2d__nm_init() -> Arc<String> {
return Arc::new(String::from("message"));
}

pub fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kd57e0a2d() -> Arc<String> { __nm_konst(15432171120636962220u64, "k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kd57e0a2d", k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kd57e0a2d__nm_init) }

pub fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_73085862 {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_0b3adb3f;
let mut x_15: Tstrata_types_Result_0b3adb3f;
let mut r_48: Tstrata_types_Result_73085862;
let mut r_125: Tstrata_types_Result_73085862;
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
__nm_fail("strata.kernel.json.de.types.UniqueDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_types_ConstraintId_3c4020f7(t_13);
} else {
r_14 = k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kc4721c0b();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0b3adb3f::C0(__f0) => {
let mut v_16: Tstrata_types_ConstraintId;
let mut t_17: Big;
let mut t_18: u8;
let mut r_23: Tstrata_types_Result_45087c4d;
let mut x_24: Tstrata_types_Result_45087c4d;
let mut r_46: Tstrata_types_Result_73085862;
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
__nm_fail("strata.kernel.json.de.types.UniqueDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_22 = v_7[__nm_ix(((__nm_btos(t_20)) as u64))].clone();
r_23 = k_strata_kernel_json_de_array_3951d5c8_u(t_19, t_22);
} else {
r_23 = k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kcd139ed5();
}
x_24 = r_23;
{ let __nm_s = x_24;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_45087c4d::C0(__f0) => {
let mut v_25: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_26: Big;
let mut t_27: u8;
let mut r_31: Tstrata_types_Result_bf59562b;
let mut x_32: Tstrata_types_Result_bf59562b;
let mut r_44: Tstrata_types_Result_73085862;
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
__nm_fail("strata.kernel.json.de.types.UniqueDef", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_30 = {v_7}[__nm_ix(((__nm_btos(t_28)) as u64))].clone();
r_31 = k_strata_kernel_json_de_str_172dcb3a(t_30);
} else {
r_31 = k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k2a2c8209();
}
x_32 = r_31;
{ let __nm_s = x_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_33: Arc<String>;
let mut t_34: Big;
let mut t_35: u8;
let mut r_42: Tstrata_types_Result_73085862;
v_33 = __f0;
t_34 = Big::S(3i64);
t_35 = __nm_blt(t_34, x_8.clone());
if (t_35) != 0 {
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
t_36 = k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k7b7fb71b();
t_37 = __nm_bdec(x_8);
t_38 = __nm_cat(t_36, &*{t_37});
t_39 = k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k4abdbc04();
t_40 = __nm_cat(t_38, &*{t_39});
r_42 = Tstrata_types_Result_73085862 { v: Arc::new(__nm_Tstrata_types_Result_73085862::C1(t_40)) };
} else {
let mut t_41: Tstrata_types_UniqueDef;
t_41 = Tstrata_types_UniqueDef { f_0: v_16, f_1: v_25, f_2: v_33 };
r_42 = Tstrata_types_Result_73085862 { v: Arc::new(__nm_Tstrata_types_Result_73085862::C0(t_41)) };
}
r_44 = r_42;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_43: Arc<String>;
v_43 = __f0;
r_44 = Tstrata_types_Result_73085862 { v: Arc::new(__nm_Tstrata_types_Result_73085862::C1(v_43)) };
}
_ => {
__nm_trap();
}
}
}
r_46 = r_44;
}
__nm_Tstrata_types_Result_45087c4d::C1(__f0) => {
let mut v_45: Arc<String>;
v_45 = __f0;
r_46 = Tstrata_types_Result_73085862 { v: Arc::new(__nm_Tstrata_types_Result_73085862::C1(v_45)) };
}
_ => {
__nm_trap();
}
}
}
r_48 = r_46;
}
__nm_Tstrata_types_Result_0b3adb3f::C1(__f0) => {
let mut v_47: Arc<String>;
v_47 = __f0;
r_48 = Tstrata_types_Result_73085862 { v: Arc::new(__nm_Tstrata_types_Result_73085862::C1(v_47)) };
}
_ => {
__nm_trap();
}
}
}
r_125 = r_48;
return r_125;
}

pub fn k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_o1(mut v_49: Tstd_Map_3e2222ea) -> Tstrata_types_Result_73085862 {
let mut t_50: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_51: Arc<String>;
let mut t_52: Tstd_Option_3ee93bd4;
let mut r_55: Tstd_Option_972df788;
let mut x_56: Tstd_Option_972df788;
let mut t_57: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_58: Arc<String>;
let mut t_59: Tstd_Option_3ee93bd4;
let mut r_63: Tstd_Option_0636bcbe;
let mut x_64: Tstd_Option_0636bcbe;
let mut t_65: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_66: Arc<String>;
let mut t_67: Tstd_Option_3ee93bd4;
let mut r_70: Tstd_Option_f2e77094;
let mut x_71: Tstd_Option_f2e77094;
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
let mut r_124: Tstrata_types_Result_73085862;
let mut r_125: Tstrata_types_Result_73085862;
t_50 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_51 = k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k845f78d2();
t_52 = k_std_map_get_a108ffd7_u(t_50, v_49.clone(), t_51);
{ let __nm_s = t_52;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_55 = k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k912059a6();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_53: Tstrata_types_Json;
let mut t_54: Tstrata_types_Result_0b3adb3f;
v_53 = __f0;
t_54 = k_strata_kernel_json_de_types_ConstraintId_3c4020f7(v_53);
r_55 = Tstd_Option_972df788 { v: Arc::new(__nm_Tstd_Option_972df788::C1(t_54)) };
}
_ => {
__nm_trap();
}
}
}
x_56 = r_55;
t_57 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_58 = k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k643d4842();
t_59 = k_std_map_get_a108ffd7_u(t_57, v_49.clone(), t_58);
{ let __nm_s = t_59;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_63 = k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kaf33b338();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_60: Tstrata_types_Json;
let mut t_61: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>;
let mut t_62: Tstrata_types_Result_45087c4d;
v_60 = __f0;
t_61 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_fda84735 { k_strata_kernel_json_de_types_FieldId_b1ab4992(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_fda84735>) };
t_62 = k_strata_kernel_json_de_array_3951d5c8_u(t_61, v_60);
r_63 = Tstd_Option_0636bcbe { v: Arc::new(__nm_Tstd_Option_0636bcbe::C1(t_62)) };
}
_ => {
__nm_trap();
}
}
}
x_64 = r_63;
t_65 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_66 = k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kd57e0a2d();
t_67 = k_std_map_get_a108ffd7_u(t_65, v_49, t_66);
{ let __nm_s = t_67;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_70 = k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k32ca0ae0();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_68: Tstrata_types_Json;
let mut t_69: Tstrata_types_Result_bf59562b;
v_68 = __f0;
t_69 = k_strata_kernel_json_de_str_172dcb3a(v_68);
r_70 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_69)) };
}
_ => {
__nm_trap();
}
}
}
x_71 = r_70;
x_72 = k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k5edc9541();
{ let __nm_s = x_56.clone();
match &*__nm_s.v {
__nm_Tstd_Option_972df788::C0 => {
r_79 = x_72;
}
__nm_Tstd_Option_972df788::C1(__f0) => {
let mut v_73: Tstrata_types_Result_0b3adb3f;
let mut r_78: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_73 = __f0.clone();
{ let __nm_s = v_73;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0b3adb3f::C0(__f0) => {
r_78 = x_72;
}
__nm_Tstrata_types_Result_0b3adb3f::C1(__f0) => {
let mut v_75: Arc<String>;
let mut t_76: Arc<String>;
let mut t_77: Tstd_Tuple2_c93ae201;
v_75 = __f0;
t_76 = k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k845f78d2();
t_77 = Tstd_Tuple2_c93ae201 { f_0: t_76, f_1: v_75 };
r_78 = { let mut __t = x_72; let __v = t_77; __nm_push("strata.kernel.json.de.types.UniqueDef", &mut __t, __v); __t };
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
{ let __nm_s = x_64.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0636bcbe::C0 => {
r_87 = x_80;
}
__nm_Tstd_Option_0636bcbe::C1(__f0) => {
let mut v_81: Tstrata_types_Result_45087c4d;
let mut r_86: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_81 = __f0.clone();
{ let __nm_s = v_81;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_45087c4d::C0(__f0) => {
r_86 = x_80;
}
__nm_Tstrata_types_Result_45087c4d::C1(__f0) => {
let mut v_83: Arc<String>;
let mut t_84: Arc<String>;
let mut t_85: Tstd_Tuple2_c93ae201;
v_83 = __f0;
t_84 = k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k643d4842();
t_85 = Tstd_Tuple2_c93ae201 { f_0: t_84, f_1: v_83 };
r_86 = { let mut __t = x_80; let __v = t_85; __nm_push("strata.kernel.json.de.types.UniqueDef", &mut __t, __v); __t };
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
t_92 = k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kd57e0a2d();
t_93 = Tstd_Tuple2_c93ae201 { f_0: t_92, f_1: v_91 };
r_94 = { let mut __t = x_88; let __v = t_93; __nm_push("strata.kernel.json.de.types.UniqueDef", &mut __t, __v); __t };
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
t_97 = k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k80414f78();
t_98 = t_97;
t_100 = 0u64;
t_101 = (x_96.len() as u64);
'l_L_102: loop {
__nm_tick("strata.kernel.json.de.types.UniqueDef");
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
let mut r_108: Tstrata_types_Result_0b3adb3f;
let mut r_122: Tstrata_types_Result_73085862;
{ let __nm_s = x_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_972df788::C0 => {
r_108 = k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_k98b910ba();
}
__nm_Tstd_Option_972df788::C1(__f0) => {
let mut v_107: Tstrata_types_Result_0b3adb3f;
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
__nm_Tstrata_types_Result_0b3adb3f::C0(__f0) => {
let mut v_109: Tstrata_types_ConstraintId;
let mut r_111: Tstrata_types_Result_45087c4d;
let mut r_120: Tstrata_types_Result_73085862;
v_109 = __f0;
{ let __nm_s = x_64;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0636bcbe::C0 => {
r_111 = k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_ka0e368d6();
}
__nm_Tstd_Option_0636bcbe::C1(__f0) => {
let mut v_110: Tstrata_types_Result_45087c4d;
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
__nm_Tstrata_types_Result_45087c4d::C0(__f0) => {
let mut v_112: Arc<Vec<Tstrata_types_FieldId>>;
let mut r_114: Tstrata_types_Result_bf59562b;
let mut r_118: Tstrata_types_Result_73085862;
v_112 = __f0;
{ let __nm_s = x_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_114 = k_strata_kernel_json_de_types_UniqueDef_8dfeedbf_kbbe387d3();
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
let mut t_116: Tstrata_types_UniqueDef;
v_115 = __f0;
t_116 = Tstrata_types_UniqueDef { f_0: v_109, f_1: v_112, f_2: v_115 };
r_118 = Tstrata_types_Result_73085862 { v: Arc::new(__nm_Tstrata_types_Result_73085862::C0(t_116)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_117: Arc<String>;
v_117 = __f0;
r_118 = Tstrata_types_Result_73085862 { v: Arc::new(__nm_Tstrata_types_Result_73085862::C1(v_117)) };
}
_ => {
__nm_trap();
}
}
}
r_120 = r_118;
}
__nm_Tstrata_types_Result_45087c4d::C1(__f0) => {
let mut v_119: Arc<String>;
v_119 = __f0;
r_120 = Tstrata_types_Result_73085862 { v: Arc::new(__nm_Tstrata_types_Result_73085862::C1(v_119)) };
}
_ => {
__nm_trap();
}
}
}
r_122 = r_120;
}
__nm_Tstrata_types_Result_0b3adb3f::C1(__f0) => {
let mut v_121: Arc<String>;
v_121 = __f0;
r_122 = Tstrata_types_Result_73085862 { v: Arc::new(__nm_Tstrata_types_Result_73085862::C1(v_121)) };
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
r_124 = Tstrata_types_Result_73085862 { v: Arc::new(__nm_Tstrata_types_Result_73085862::C1(v_123.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_125 = r_124;
return r_125;
}

