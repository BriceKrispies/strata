#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_char_cyc::*;
use nmk_std_cmp::*;
use nmk_std_eq::*;
use nmk_std_set::*;
use nmk_std_utf8::*;
use nmk_strata_kernel_debug_cyc_1::*;
use nmk_strata_kernel_debug_cyc_2::*;
use nmk_strata_kernel_model::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

pub fn k_strata_kernel_ui_MAX_TEXT_d209a6bf(mut a0: u8) -> Big {
return Big::S(200i64);
}

pub fn k_strata_kernel_ui_NOTICE_KINDS_269dba88(mut a0: u8) -> Arc<Vec<Arc<String>>> {
return k_strata_kernel_ui_NOTICE_KINDS_269dba88_k8a8ec88f();
}

fn k_strata_kernel_ui_NOTICE_KINDS_269dba88_k8a8ec88f__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("upsert")); __nm_push("strata.kernel.ui.NOTICE_KINDS", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("remove")); __nm_push("strata.kernel.ui.NOTICE_KINDS", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = Arc::new(String::from("schema")); __nm_push("strata.kernel.ui.NOTICE_KINDS", &mut __t, __v); __t };
return { let mut __t = t_3; let __v = Arc::new(String::from("membership")); __nm_push("strata.kernel.ui.NOTICE_KINDS", &mut __t, __v); __t };
}

pub fn k_strata_kernel_ui_NOTICE_KINDS_269dba88_k8a8ec88f() -> Arc<Vec<Arc<String>>> { __nm_konst(16852256411064164596u64, "k_strata_kernel_ui_NOTICE_KINDS_269dba88_k8a8ec88f", k_strata_kernel_ui_NOTICE_KINDS_269dba88_k8a8ec88f__nm_init) }

pub fn k_strata_kernel_ui_action_problems_80625eac_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>, mut a2: Tstrata_types_UiAction, mut a3: Tstd_Map_2c3f6fe4, mut a4: Tstd_Map_194482bc, mut a5: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut x_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut x_3: Tstd_Option_85c72a05 = Tstd_Option_85c72a05::__nm_zero();
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut v_9: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut r_10: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_11: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_12: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut r_17: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_18: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_19: Arc<String> = Arc::new(String::new());
let mut x_20: Tstd_Option_c8e7db2b = Tstd_Option_c8e7db2b::__nm_zero();
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut v_26: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_27: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_28: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_31: Tstd_Option_f0cc04c6 = Tstd_Option_f0cc04c6::__nm_zero();
let mut v_32: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut t_33: u8 = 0u8;
let mut r_34: Tstd_Option_f0cc04c6 = Tstd_Option_f0cc04c6::__nm_zero();
let mut r_35: Tstd_Option_f0cc04c6 = Tstd_Option_f0cc04c6::__nm_zero();
let mut r_36: Tstd_Option_f0cc04c6 = Tstd_Option_f0cc04c6::__nm_zero();
let mut x_37: Tstd_Option_f0cc04c6 = Tstd_Option_f0cc04c6::__nm_zero();
let mut v_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_40: Tstd_Option_f0cc04c6 = Tstd_Option_f0cc04c6::__nm_zero();
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut v_46: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut t_47: u8 = 0u8;
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<String> = Arc::new(String::new());
let mut r_53: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_54: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_55: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_56: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_57: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut v_58: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut t_59: Tstrata_types_Result_e190b6db = Tstrata_types_Result_e190b6db::__nm_zero();
let mut v_60: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_61: Arc<String> = Arc::new(String::new());
let mut r_62: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_63: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_64: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_65: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut t_66: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_67: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut t_68: u64 = 0u64;
let mut t_69: u64 = 0u64;
let mut v_71: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_72: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_73: u8 = 0u8;
let mut t_74: u8 = 0u8;
let mut t_75: Arc<String> = Arc::new(String::new());
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut r_81: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_82: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_83: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: u8 = 0u8;
let mut t_86: Big = Big::default();
let mut t_87: Big = Big::default();
let mut t_88: Big = Big::default();
let mut t_89: Big = Big::default();
let mut t_90: Big = Big::default();
let mut t_91: u64 = 0u64;
let mut x_92: Arc<String> = Arc::new(String::new());
let mut v_93: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut t_96: Arc<dyn Fn(Tstrata_types_UiField) -> u8> = (Arc::new(|_p0: Tstrata_types_UiField| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_UiField) -> u8>);
let mut r_97: u8 = 0u8;
let mut t_98: Arc<String> = Arc::new(String::new());
let mut t_99: Arc<String> = Arc::new(String::new());
let mut t_100: Arc<String> = Arc::new(String::new());
let mut t_101: Arc<String> = Arc::new(String::new());
let mut t_102: Arc<String> = Arc::new(String::new());
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Arc<String> = Arc::new(String::new());
let mut r_106: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_107: Arc<String> = Arc::new(String::new());
let mut t_108: u8 = 0u8;
let mut t_109: Big = Big::default();
let mut t_110: Big = Big::default();
let mut t_111: Big = Big::default();
let mut t_112: Big = Big::default();
let mut t_113: Big = Big::default();
let mut t_114: u64 = 0u64;
let mut x_115: Arc<String> = Arc::new(String::new());
let mut t_116: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_117: u8 = 0u8;
let mut t_118: Arc<String> = Arc::new(String::new());
let mut t_119: Arc<String> = Arc::new(String::new());
let mut t_120: Arc<String> = Arc::new(String::new());
let mut t_121: Arc<String> = Arc::new(String::new());
let mut t_122: Arc<String> = Arc::new(String::new());
let mut t_123: Arc<String> = Arc::new(String::new());
let mut t_124: Arc<String> = Arc::new(String::new());
let mut t_125: Arc<String> = Arc::new(String::new());
let mut r_126: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_127: Arc<String> = Arc::new(String::new());
let mut t_128: u8 = 0u8;
let mut t_129: Big = Big::default();
let mut t_130: Big = Big::default();
let mut t_131: Big = Big::default();
let mut t_132: Big = Big::default();
let mut t_133: Big = Big::default();
let mut t_134: u64 = 0u64;
let mut x_135: Arc<String> = Arc::new(String::new());
let mut t_136: Arc<String> = Arc::new(String::new());
let mut t_137: Arc<String> = Arc::new(String::new());
let mut t_138: Arc<String> = Arc::new(String::new());
let mut t_139: Arc<String> = Arc::new(String::new());
let mut t_140: Arc<String> = Arc::new(String::new());
let mut t_141: Arc<String> = Arc::new(String::new());
let mut t_142: Arc<String> = Arc::new(String::new());
let mut t_143: Arc<String> = Arc::new(String::new());
let mut v_144: Arc<String> = Arc::new(String::new());
let mut t_145: Tstd_Option_c8e7db2b = Tstd_Option_c8e7db2b::__nm_zero();
let mut t_146: Arc<String> = Arc::new(String::new());
let mut t_147: Arc<String> = Arc::new(String::new());
let mut t_148: Arc<String> = Arc::new(String::new());
let mut t_149: Arc<String> = Arc::new(String::new());
let mut t_150: Arc<String> = Arc::new(String::new());
let mut v_151: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_152: Arc<String> = Arc::new(String::new());
let mut t_153: u8 = 0u8;
let mut t_154: u8 = 0u8;
let mut t_155: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_156: u8 = 0u8;
let mut t_157: u8 = 0u8;
let mut t_158: u8 = 0u8;
let mut t_159: Arc<String> = Arc::new(String::new());
let mut t_160: Arc<String> = Arc::new(String::new());
let mut t_161: Arc<String> = Arc::new(String::new());
let mut t_162: Arc<String> = Arc::new(String::new());
let mut t_163: Arc<String> = Arc::new(String::new());
let mut t_164: Arc<String> = Arc::new(String::new());
let mut t_165: Arc<String> = Arc::new(String::new());
let mut t_166: Arc<String> = Arc::new(String::new());
let mut t_167: Arc<String> = Arc::new(String::new());
let mut r_168: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_169: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_170: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_171: Arc<String> = Arc::new(String::new());
let mut t_172: Arc<String> = Arc::new(String::new());
let mut t_173: Arc<String> = Arc::new(String::new());
let mut t_174: Arc<String> = Arc::new(String::new());
let mut t_175: Arc<String> = Arc::new(String::new());
let mut t_176: Arc<String> = Arc::new(String::new());
let mut t_177: Arc<String> = Arc::new(String::new());
let mut t_178: Arc<String> = Arc::new(String::new());
let mut r_179: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_180: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_181: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_182: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_183: Arc<String> = Arc::new(String::new());
let mut t_184: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_185: Arc<String> = Arc::new(String::new());
let mut t_186: Arc<String> = Arc::new(String::new());
let mut t_187: Arc<String> = Arc::new(String::new());
let mut t_188: Arc<String> = Arc::new(String::new());
let mut r_189: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_190: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_191: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_ui_action_problems_80625eac_u_k34d688c4();
x_1 = __nm_cat(t_0, &*{a1});
t_2 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_3 = k_std_map_get_a572642f_u(t_2, a3.clone(), a2.f_0.clone());
{ let __nm_s = x_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_85c72a05::C0 => {
t_4 = k_strata_kernel_ui_action_problems_80625eac_u_kd758ffa9();
t_5 = __nm_cat(x_1.clone(), &*{t_4});
t_6 = __nm_cat(t_5, &*{a2.f_0.clone()});
t_7 = k_strata_kernel_ui_action_problems_80625eac_u_kee1d1462();
t_8 = __nm_cat(t_6, &*{t_7});
r_10 = { let mut __t = a5; let __v = t_8; __nm_push("strata.kernel.ui.action_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_85c72a05::C1(__f0) => {
v_9 = __f0.clone();
r_10 = a5;
}
_ => {
__nm_trap();
}
}
}
x_11 = r_10;
t_12 = k_strata_kernel_ui_line_problem_49f582c0_u(a2.f_1, 0u8);
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_17 = x_11;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_13 = __f0;
t_14 = k_strata_kernel_ui_action_problems_80625eac_u_k4740b444();
t_15 = __nm_cat(x_1.clone(), &*{t_14});
t_16 = __nm_cat(t_15, &*{v_13});
r_17 = { let mut __t = x_11; let __v = t_16; __nm_push("strata.kernel.ui.action_problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_18 = r_17;
x_19 = a2.f_2.f_0;
x_20 = k_strata_kernel_ui_operation_inputs_b2700ed8_u(a0.clone(), x_19.clone());
{ let __nm_s = x_20.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c8e7db2b::C0 => {
t_21 = k_strata_kernel_ui_action_problems_80625eac_u_kb9fd8d34();
t_22 = __nm_cat(x_1.clone(), &*{t_21});
t_23 = __nm_cat(t_22, &*{x_19.clone()});
t_24 = k_strata_kernel_ui_action_problems_80625eac_u_k9a52e774();
t_25 = __nm_cat(t_23, &*{t_24});
r_27 = { let mut __t = x_18; let __v = t_25; __nm_push("strata.kernel.ui.action_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_c8e7db2b::C1(__f0) => {
v_26 = __f0.clone();
r_27 = x_18;
}
_ => {
__nm_trap();
}
}
}
x_28 = r_27;
{ let __nm_s = a2.f_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_36 = k_strata_kernel_ui_action_problems_80625eac_u_k42fb77a1();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_29 = __f0.clone();
t_30 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_31 = k_std_map_get_fc764b6f_u(t_30, a4.clone(), v_29);
{ let __nm_s = t_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f0cc04c6::C0 => {
r_35 = k_strata_kernel_ui_action_problems_80625eac_u_k42fb77a1();
}
__nm_Tstd_Option_f0cc04c6::C1(__f0) => {
v_32 = __f0;
t_33 = __nm_seq(&*{v_32.f_0.clone()}, &*{a2.f_0.clone()});
if (t_33) != 0 {
r_34 = Tstd_Option_f0cc04c6 { v: Arc::new(__nm_Tstd_Option_f0cc04c6::C1(v_32)) };
} else {
r_34 = k_strata_kernel_ui_action_problems_80625eac_u_k42fb77a1();
}
r_35 = r_34;
}
_ => {
__nm_trap();
}
}
}
r_36 = r_35;
}
_ => {
__nm_trap();
}
}
}
x_37 = r_36;
{ let __nm_s = a2.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_55 = x_28;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_38 = __f0;
t_39 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_40 = k_std_map_get_fc764b6f_u(t_39, a4, v_38.clone());
{ let __nm_s = t_40;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f0cc04c6::C0 => {
t_41 = k_strata_kernel_ui_action_problems_80625eac_u_kdfd0e144();
t_42 = __nm_cat(x_1.clone(), &*{t_41});
t_43 = __nm_cat(t_42, &*{v_38});
t_44 = k_strata_kernel_ui_action_problems_80625eac_u_k5c731612();
t_45 = __nm_cat(t_43, &*{t_44});
r_54 = { let mut __t = x_28; let __v = t_45; __nm_push("strata.kernel.ui.action_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_f0cc04c6::C1(__f0) => {
v_46 = __f0;
t_47 = __nm_seq(&*{v_46.f_0}, &*{a2.f_0});
if (t_47) != 0 {
r_53 = x_28;
} else {
t_48 = k_strata_kernel_ui_action_problems_80625eac_u_kdfd0e144();
t_49 = __nm_cat(x_1.clone(), &*{t_48});
t_50 = __nm_cat(t_49, &*{v_38});
t_51 = k_strata_kernel_ui_action_problems_80625eac_u_k71b62cc1();
t_52 = __nm_cat(t_50, &*{t_51});
r_53 = { let mut __t = x_28; let __v = t_52; __nm_push("strata.kernel.ui.action_problems", &mut __t, __v); __t };
}
r_54 = r_53;
}
_ => {
__nm_trap();
}
}
}
r_55 = r_54;
}
_ => {
__nm_trap();
}
}
}
x_56 = r_55;
t_57 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
{ let __nm_s = x_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_85c72a05::C0 => {
r_63 = k_strata_kernel_ui_action_problems_80625eac_u_ke56fc8f3();
}
__nm_Tstd_Option_85c72a05::C1(__f0) => {
v_58 = __f0.clone();
t_59 = k_strata_kernel_ui_route_params_e24cc4b6(v_58.f_0);
{ let __nm_s = t_59;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e190b6db::C0(__f0) => {
v_60 = __f0;
r_62 = k_std_array_concat_2da9cacc_u(v_60, v_58.f_5);
}
__nm_Tstrata_types_Result_e190b6db::C1(__f0) => {
v_61 = __f0;
r_62 = v_58.f_5;
}
_ => {
__nm_trap();
}
}
}
r_63 = r_62;
}
_ => {
__nm_trap();
}
}
}
x_64 = k_std_set_of_array_7ceb5b19_u(t_57, r_63);
t_65 = k_std_map_entries_6e086e87(a2.f_5);
t_66 = x_56;
t_68 = 0u64;
t_69 = (t_65.len() as u64);
'l_L_70: loop {
__nm_tick("strata.kernel.ui.action_problems");
if ((((t_68) >= (t_69)) as u8)) != 0 {
break 'l_L_70;
} else {
}
t_67 = t_65[__nm_ix(t_68)].clone();
{ let __nm_s = x_20.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c8e7db2b::C0 => {
r_82 = t_66;
}
__nm_Tstd_Option_c8e7db2b::C1(__f0) => {
v_71 = __f0.clone();
t_72 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_73 = k_std_set_has_d3ea80de_u(t_72, v_71, t_67.f_0.clone());
t_74 = ((t_73) ^ (1u8));
if (t_74) != 0 {
t_75 = k_strata_kernel_ui_action_problems_80625eac_u_ka1343a7c();
t_76 = __nm_cat(x_1.clone(), &*{t_75});
t_77 = __nm_cat(t_76, &*{t_67.f_0.clone()});
t_78 = k_strata_kernel_ui_action_problems_80625eac_u_k2d08259c();
t_79 = __nm_cat(t_77, &*{t_78});
t_80 = __nm_cat(t_79, &*{x_19.clone()});
r_81 = { let mut __t = t_66; let __v = t_80; __nm_push("strata.kernel.ui.action_problems", &mut __t, __v); __t };
} else {
r_81 = t_66;
}
r_82 = r_81;
}
_ => {
__nm_trap();
}
}
}
x_83 = r_82;
t_84 = k_strata_kernel_ui_action_problems_80625eac_u_k3189592e();
t_85 = k_std_str_starts_with_27c40306_u(t_67.f_1.clone(), t_84);
if (t_85) != 0 {
t_86 = Big::S(5i64);
t_87 = __nm_bofu(((__nm_sblen(&*{t_67.f_1.clone()})) as u128));
t_88 = Big::S(5i64);
t_89 = __nm_bsub(t_87, t_88);
t_90 = __nm_bofu(((__nm_sblen(&*{t_67.f_1.clone()})) as u128));
if (((__nm_blt(t_86.clone(), Big::S(0i64))) | (((__nm_blt(t_89.clone(), Big::S(0i64))) | (((__nm_blt(t_90.clone(), t_86.clone())) | (__nm_blt(__nm_bsub(t_90.clone(), t_86.clone()), t_89.clone())))))))) != 0 {
__nm_fail("strata.kernel.ui.action_problems", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_91 = (((__nm_btos(t_86.clone())) as u64)).wrapping_add(((__nm_btos(t_89.clone())) as u64));
if ((((((__nm_sbound(&*{t_67.f_1.clone()}, ((__nm_btos(t_86.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_67.f_1.clone()}, t_91)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.ui.action_problems", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
x_92 = __nm_sslice(&*{t_67.f_1.clone()}, ((__nm_btos(t_86)) as u64), ((__nm_btos(t_89)) as u64));
{ let __nm_s = x_37.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f0cc04c6::C0 => {
r_97 = 0u8;
}
__nm_Tstd_Option_f0cc04c6::C1(__f0) => {
v_93 = __f0.clone();
t_96 = { let __c0 = x_92; (Arc::new(move |_a0: Tstrata_types_UiField| -> u8 { k_strata_kernel_ui_action_problems_80625eac_u_l_94(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_UiField) -> u8>) };
r_97 = k_std_array_any_dd53b5a2_u(t_96, v_93.f_2);
}
_ => {
__nm_trap();
}
}
}
if (r_97) != 0 {
r_106 = x_83;
} else {
t_98 = k_strata_kernel_ui_action_problems_80625eac_u_ka1343a7c();
t_99 = __nm_cat(x_1.clone(), &*{t_98});
t_100 = __nm_cat(t_99, &*{t_67.f_0});
t_101 = k_strata_kernel_ui_action_problems_80625eac_u_kedc69b3b();
t_102 = __nm_cat(t_100, &*{t_101});
t_103 = __nm_cat(t_102, &*{t_67.f_1});
t_104 = k_strata_kernel_ui_action_problems_80625eac_u_k7071bca0();
t_105 = __nm_cat(t_103, &*{t_104});
r_106 = { let mut __t = x_83; let __v = t_105; __nm_push("strata.kernel.ui.action_problems", &mut __t, __v); __t };
}
r_181 = r_106;
} else {
t_107 = k_strata_kernel_ui_action_problems_80625eac_u_kdd1c1380();
t_108 = k_std_str_starts_with_27c40306_u(t_67.f_1.clone(), t_107);
if (t_108) != 0 {
t_109 = Big::S(6i64);
t_110 = __nm_bofu(((__nm_sblen(&*{t_67.f_1.clone()})) as u128));
t_111 = Big::S(6i64);
t_112 = __nm_bsub(t_110, t_111);
t_113 = __nm_bofu(((__nm_sblen(&*{t_67.f_1.clone()})) as u128));
if (((__nm_blt(t_109.clone(), Big::S(0i64))) | (((__nm_blt(t_112.clone(), Big::S(0i64))) | (((__nm_blt(t_113.clone(), t_109.clone())) | (__nm_blt(__nm_bsub(t_113.clone(), t_109.clone()), t_112.clone())))))))) != 0 {
__nm_fail("strata.kernel.ui.action_problems", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_114 = (((__nm_btos(t_109.clone())) as u64)).wrapping_add(((__nm_btos(t_112.clone())) as u64));
if ((((((__nm_sbound(&*{t_67.f_1.clone()}, ((__nm_btos(t_109.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_67.f_1.clone()}, t_114)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.ui.action_problems", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
x_115 = __nm_sslice(&*{t_67.f_1.clone()}, ((__nm_btos(t_109)) as u64), ((__nm_btos(t_112)) as u64));
t_116 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_117 = k_std_set_has_d3ea80de_u(t_116, x_64.clone(), x_115);
if (t_117) != 0 {
r_126 = x_83;
} else {
t_118 = k_strata_kernel_ui_action_problems_80625eac_u_ka1343a7c();
t_119 = __nm_cat(x_1.clone(), &*{t_118});
t_120 = __nm_cat(t_119, &*{t_67.f_0});
t_121 = k_strata_kernel_ui_action_problems_80625eac_u_kedc69b3b();
t_122 = __nm_cat(t_120, &*{t_121});
t_123 = __nm_cat(t_122, &*{t_67.f_1});
t_124 = k_strata_kernel_ui_action_problems_80625eac_u_k7071bca0();
t_125 = __nm_cat(t_123, &*{t_124});
r_126 = { let mut __t = x_83; let __v = t_125; __nm_push("strata.kernel.ui.action_problems", &mut __t, __v); __t };
}
r_180 = r_126;
} else {
t_127 = k_strata_kernel_ui_action_problems_80625eac_u_k49e564f0();
t_128 = k_std_str_starts_with_27c40306_u(t_67.f_1.clone(), t_127);
if (t_128) != 0 {
t_129 = Big::S(4i64);
t_130 = __nm_bofu(((__nm_sblen(&*{t_67.f_1.clone()})) as u128));
t_131 = Big::S(4i64);
t_132 = __nm_bsub(t_130, t_131);
t_133 = __nm_bofu(((__nm_sblen(&*{t_67.f_1.clone()})) as u128));
if (((__nm_blt(t_129.clone(), Big::S(0i64))) | (((__nm_blt(t_132.clone(), Big::S(0i64))) | (((__nm_blt(t_133.clone(), t_129.clone())) | (__nm_blt(__nm_bsub(t_133.clone(), t_129.clone()), t_132.clone())))))))) != 0 {
__nm_fail("strata.kernel.ui.action_problems", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_134 = (((__nm_btos(t_129.clone())) as u64)).wrapping_add(((__nm_btos(t_132.clone())) as u64));
if ((((((__nm_sbound(&*{t_67.f_1.clone()}, ((__nm_btos(t_129.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{t_67.f_1.clone()}, t_134)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.ui.action_problems", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
x_135 = __nm_sslice(&*{t_67.f_1.clone()}, ((__nm_btos(t_129)) as u64), ((__nm_btos(t_132)) as u64));
{ let __nm_s = a2.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_136 = k_strata_kernel_ui_action_problems_80625eac_u_ka1343a7c();
t_137 = __nm_cat(x_1.clone(), &*{t_136});
t_138 = __nm_cat(t_137, &*{t_67.f_0});
t_139 = k_strata_kernel_ui_action_problems_80625eac_u_kedc69b3b();
t_140 = __nm_cat(t_138, &*{t_139});
t_141 = __nm_cat(t_140, &*{t_67.f_1});
t_142 = k_strata_kernel_ui_action_problems_80625eac_u_kcb4dfdca();
t_143 = __nm_cat(t_141, &*{t_142});
r_170 = { let mut __t = x_83; let __v = t_143; __nm_push("strata.kernel.ui.action_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_144 = __f0.clone();
t_145 = k_strata_kernel_ui_row_fields_25a87092_u(a0.clone(), x_3.clone(), v_144.clone());
{ let __nm_s = t_145;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c8e7db2b::C0 => {
t_146 = k_strata_kernel_ui_action_problems_80625eac_u_kc25d5b12();
t_147 = __nm_cat(x_1.clone(), &*{t_146});
t_148 = __nm_cat(t_147, &*{v_144});
t_149 = k_strata_kernel_ui_action_problems_80625eac_u_ka6bd14f4();
t_150 = __nm_cat(t_148, &*{t_149});
r_169 = { let mut __t = x_83; let __v = t_150; __nm_push("strata.kernel.ui.action_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_c8e7db2b::C1(__f0) => {
v_151 = __f0;
t_152 = k_strata_kernel_ui_action_problems_80625eac_u_kaf66dc65();
t_153 = __nm_seq(&*{x_135.clone()}, &*{t_152});
t_154 = ((t_153) ^ (1u8));
t_155 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_156 = k_std_set_has_d3ea80de_u(t_155, v_151, x_135);
t_157 = ((t_156) ^ (1u8));
t_158 = ((t_154) & (t_157));
if (t_158) != 0 {
t_159 = k_strata_kernel_ui_action_problems_80625eac_u_ka1343a7c();
t_160 = __nm_cat(x_1.clone(), &*{t_159});
t_161 = __nm_cat(t_160, &*{t_67.f_0});
t_162 = k_strata_kernel_ui_action_problems_80625eac_u_kedc69b3b();
t_163 = __nm_cat(t_161, &*{t_162});
t_164 = __nm_cat(t_163, &*{t_67.f_1});
t_165 = k_strata_kernel_ui_action_problems_80625eac_u_kd1e3876c();
t_166 = __nm_cat(t_164, &*{t_165});
t_167 = __nm_cat(t_166, &*{v_144});
r_168 = { let mut __t = x_83; let __v = t_167; __nm_push("strata.kernel.ui.action_problems", &mut __t, __v); __t };
} else {
r_168 = x_83;
}
r_169 = r_168;
}
_ => {
__nm_trap();
}
}
}
r_170 = r_169;
}
_ => {
__nm_trap();
}
}
}
r_179 = r_170;
} else {
t_171 = k_strata_kernel_ui_action_problems_80625eac_u_ka1343a7c();
t_172 = __nm_cat(x_1.clone(), &*{t_171});
t_173 = __nm_cat(t_172, &*{t_67.f_0});
t_174 = k_strata_kernel_ui_action_problems_80625eac_u_kedc69b3b();
t_175 = __nm_cat(t_173, &*{t_174});
t_176 = __nm_cat(t_175, &*{t_67.f_1});
t_177 = k_strata_kernel_ui_action_problems_80625eac_u_k7071bca0();
t_178 = __nm_cat(t_176, &*{t_177});
r_179 = { let mut __t = x_83; let __v = t_178; __nm_push("strata.kernel.ui.action_problems", &mut __t, __v); __t };
}
r_180 = r_179;
}
r_181 = r_180;
}
t_66 = r_181;
t_68 = (t_68).wrapping_add(1u64);
}
x_182 = t_66;
{ let __nm_s = a2.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_190 = x_182;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_183 = __f0;
t_184 = k_strata_kernel_ui_line_problem_49f582c0_u(v_183, 0u8);
{ let __nm_s = t_184;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_189 = x_182;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_185 = __f0;
t_186 = k_strata_kernel_ui_action_problems_80625eac_u_kdb29d201();
t_187 = __nm_cat(x_1.clone(), &*{t_186});
t_188 = __nm_cat(t_187, &*{v_185});
r_189 = { let mut __t = x_182; let __v = t_188; __nm_push("strata.kernel.ui.action_problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_190 = r_189;
}
_ => {
__nm_trap();
}
}
}
x_191 = r_190;
return k_strata_kernel_ui_outcome_problems_6479cc65_u(x_1, a2.f_7, a3, x_191);
}

fn k_strata_kernel_ui_action_problems_80625eac_u_k2d08259c__nm_init() -> Arc<String> {
return Arc::new(String::from(", which is not an input of operation "));
}

pub fn k_strata_kernel_ui_action_problems_80625eac_u_k2d08259c() -> Arc<String> { __nm_konst(18407539916697360984u64, "k_strata_kernel_ui_action_problems_80625eac_u_k2d08259c", k_strata_kernel_ui_action_problems_80625eac_u_k2d08259c__nm_init) }

fn k_strata_kernel_ui_action_problems_80625eac_u_k3189592e__nm_init() -> Arc<String> {
return Arc::new(String::from("form."));
}

pub fn k_strata_kernel_ui_action_problems_80625eac_u_k3189592e() -> Arc<String> { __nm_konst(15370767004897893122u64, "k_strata_kernel_ui_action_problems_80625eac_u_k3189592e", k_strata_kernel_ui_action_problems_80625eac_u_k3189592e__nm_init) }

fn k_strata_kernel_ui_action_problems_80625eac_u_k34d688c4__nm_init() -> Arc<String> {
return Arc::new(String::from("action "));
}

pub fn k_strata_kernel_ui_action_problems_80625eac_u_k34d688c4() -> Arc<String> { __nm_konst(4956416643390246246u64, "k_strata_kernel_ui_action_problems_80625eac_u_k34d688c4", k_strata_kernel_ui_action_problems_80625eac_u_k34d688c4__nm_init) }

fn k_strata_kernel_ui_action_problems_80625eac_u_k42fb77a1__nm_init() -> Tstd_Option_f0cc04c6 {
return Tstd_Option_f0cc04c6 { v: Arc::new(__nm_Tstd_Option_f0cc04c6::C0) };
}

pub fn k_strata_kernel_ui_action_problems_80625eac_u_k42fb77a1() -> Tstd_Option_f0cc04c6 { __nm_konst(16553196630721484148u64, "k_strata_kernel_ui_action_problems_80625eac_u_k42fb77a1", k_strata_kernel_ui_action_problems_80625eac_u_k42fb77a1__nm_init) }

fn k_strata_kernel_ui_action_problems_80625eac_u_k4740b444__nm_init() -> Arc<String> {
return Arc::new(String::from(": its label "));
}

pub fn k_strata_kernel_ui_action_problems_80625eac_u_k4740b444() -> Arc<String> { __nm_konst(2341578489081182782u64, "k_strata_kernel_ui_action_problems_80625eac_u_k4740b444", k_strata_kernel_ui_action_problems_80625eac_u_k4740b444__nm_init) }

fn k_strata_kernel_ui_action_problems_80625eac_u_k49e564f0__nm_init() -> Arc<String> {
return Arc::new(String::from("row."));
}

pub fn k_strata_kernel_ui_action_problems_80625eac_u_k49e564f0() -> Arc<String> { __nm_konst(733755651682025807u64, "k_strata_kernel_ui_action_problems_80625eac_u_k49e564f0", k_strata_kernel_ui_action_problems_80625eac_u_k49e564f0__nm_init) }

fn k_strata_kernel_ui_action_problems_80625eac_u_k5c731612__nm_init() -> Arc<String> {
return Arc::new(String::from(", which is not a form of the tenant"));
}

pub fn k_strata_kernel_ui_action_problems_80625eac_u_k5c731612() -> Arc<String> { __nm_konst(18073299202427413119u64, "k_strata_kernel_ui_action_problems_80625eac_u_k5c731612", k_strata_kernel_ui_action_problems_80625eac_u_k5c731612__nm_init) }

fn k_strata_kernel_ui_action_problems_80625eac_u_k7071bca0__nm_init() -> Arc<String> {
return Arc::new(String::from(", which is neither form.<a field of its form>, route.<a parameter of its screen> nor row.<a field of its row>"));
}

pub fn k_strata_kernel_ui_action_problems_80625eac_u_k7071bca0() -> Arc<String> { __nm_konst(12161055090669342406u64, "k_strata_kernel_ui_action_problems_80625eac_u_k7071bca0", k_strata_kernel_ui_action_problems_80625eac_u_k7071bca0__nm_init) }

fn k_strata_kernel_ui_action_problems_80625eac_u_k71b62cc1__nm_init() -> Arc<String> {
return Arc::new(String::from(", which is on another screen"));
}

pub fn k_strata_kernel_ui_action_problems_80625eac_u_k71b62cc1() -> Arc<String> { __nm_konst(17242537531835790575u64, "k_strata_kernel_ui_action_problems_80625eac_u_k71b62cc1", k_strata_kernel_ui_action_problems_80625eac_u_k71b62cc1__nm_init) }

fn k_strata_kernel_ui_action_problems_80625eac_u_k9a52e774__nm_init() -> Arc<String> {
return Arc::new(String::from(", which the tenant does not define"));
}

pub fn k_strata_kernel_ui_action_problems_80625eac_u_k9a52e774() -> Arc<String> { __nm_konst(16790134653220418686u64, "k_strata_kernel_ui_action_problems_80625eac_u_k9a52e774", k_strata_kernel_ui_action_problems_80625eac_u_k9a52e774__nm_init) }

fn k_strata_kernel_ui_action_problems_80625eac_u_ka1343a7c__nm_init() -> Arc<String> {
return Arc::new(String::from(": fills "));
}

pub fn k_strata_kernel_ui_action_problems_80625eac_u_ka1343a7c() -> Arc<String> { __nm_konst(9340506795620034142u64, "k_strata_kernel_ui_action_problems_80625eac_u_ka1343a7c", k_strata_kernel_ui_action_problems_80625eac_u_ka1343a7c__nm_init) }

fn k_strata_kernel_ui_action_problems_80625eac_u_ka6bd14f4__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a section of its screen's view"));
}

pub fn k_strata_kernel_ui_action_problems_80625eac_u_ka6bd14f4() -> Arc<String> { __nm_konst(1918603723134960533u64, "k_strata_kernel_ui_action_problems_80625eac_u_ka6bd14f4", k_strata_kernel_ui_action_problems_80625eac_u_ka6bd14f4__nm_init) }

fn k_strata_kernel_ui_action_problems_80625eac_u_kaf66dc65__nm_init() -> Arc<String> {
return Arc::new(String::from("id"));
}

pub fn k_strata_kernel_ui_action_problems_80625eac_u_kaf66dc65() -> Arc<String> { __nm_konst(5333961450380864960u64, "k_strata_kernel_ui_action_problems_80625eac_u_kaf66dc65", k_strata_kernel_ui_action_problems_80625eac_u_kaf66dc65__nm_init) }

fn k_strata_kernel_ui_action_problems_80625eac_u_kb9fd8d34__nm_init() -> Arc<String> {
return Arc::new(String::from(": invokes operation "));
}

pub fn k_strata_kernel_ui_action_problems_80625eac_u_kb9fd8d34() -> Arc<String> { __nm_konst(15270283199079509990u64, "k_strata_kernel_ui_action_problems_80625eac_u_kb9fd8d34", k_strata_kernel_ui_action_problems_80625eac_u_kb9fd8d34__nm_init) }

fn k_strata_kernel_ui_action_problems_80625eac_u_kc25d5b12__nm_init() -> Arc<String> {
return Arc::new(String::from(": its row "));
}

pub fn k_strata_kernel_ui_action_problems_80625eac_u_kc25d5b12() -> Arc<String> { __nm_konst(18104502752026865299u64, "k_strata_kernel_ui_action_problems_80625eac_u_kc25d5b12", k_strata_kernel_ui_action_problems_80625eac_u_kc25d5b12__nm_init) }

fn k_strata_kernel_ui_action_problems_80625eac_u_kcb4dfdca__nm_init() -> Arc<String> {
return Arc::new(String::from(", but it is not a row action (set row to its list section)"));
}

pub fn k_strata_kernel_ui_action_problems_80625eac_u_kcb4dfdca() -> Arc<String> { __nm_konst(14715450325282409777u64, "k_strata_kernel_ui_action_problems_80625eac_u_kcb4dfdca", k_strata_kernel_ui_action_problems_80625eac_u_kcb4dfdca__nm_init) }

fn k_strata_kernel_ui_action_problems_80625eac_u_kd1e3876c__nm_init() -> Arc<String> {
return Arc::new(String::from(", which is not a field of the object of "));
}

pub fn k_strata_kernel_ui_action_problems_80625eac_u_kd1e3876c() -> Arc<String> { __nm_konst(18306048825992564419u64, "k_strata_kernel_ui_action_problems_80625eac_u_kd1e3876c", k_strata_kernel_ui_action_problems_80625eac_u_kd1e3876c__nm_init) }

fn k_strata_kernel_ui_action_problems_80625eac_u_kd758ffa9__nm_init() -> Arc<String> {
return Arc::new(String::from(": is on "));
}

pub fn k_strata_kernel_ui_action_problems_80625eac_u_kd758ffa9() -> Arc<String> { __nm_konst(18441551604090120429u64, "k_strata_kernel_ui_action_problems_80625eac_u_kd758ffa9", k_strata_kernel_ui_action_problems_80625eac_u_kd758ffa9__nm_init) }

fn k_strata_kernel_ui_action_problems_80625eac_u_kdb29d201__nm_init() -> Arc<String> {
return Arc::new(String::from(": its confirmation "));
}

pub fn k_strata_kernel_ui_action_problems_80625eac_u_kdb29d201() -> Arc<String> { __nm_konst(16058462812722413996u64, "k_strata_kernel_ui_action_problems_80625eac_u_kdb29d201", k_strata_kernel_ui_action_problems_80625eac_u_kdb29d201__nm_init) }

fn k_strata_kernel_ui_action_problems_80625eac_u_kdd1c1380__nm_init() -> Arc<String> {
return Arc::new(String::from("route."));
}

pub fn k_strata_kernel_ui_action_problems_80625eac_u_kdd1c1380() -> Arc<String> { __nm_konst(17032260291645997095u64, "k_strata_kernel_ui_action_problems_80625eac_u_kdd1c1380", k_strata_kernel_ui_action_problems_80625eac_u_kdd1c1380__nm_init) }

fn k_strata_kernel_ui_action_problems_80625eac_u_kdfd0e144__nm_init() -> Arc<String> {
return Arc::new(String::from(": reads form "));
}

pub fn k_strata_kernel_ui_action_problems_80625eac_u_kdfd0e144() -> Arc<String> { __nm_konst(10064216850951986992u64, "k_strata_kernel_ui_action_problems_80625eac_u_kdfd0e144", k_strata_kernel_ui_action_problems_80625eac_u_kdfd0e144__nm_init) }

fn k_strata_kernel_ui_action_problems_80625eac_u_ke56fc8f3__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_ui_action_problems_80625eac_u_ke56fc8f3() -> Arc<Vec<Arc<String>>> { __nm_konst(3328588561250642877u64, "k_strata_kernel_ui_action_problems_80625eac_u_ke56fc8f3", k_strata_kernel_ui_action_problems_80625eac_u_ke56fc8f3__nm_init) }

fn k_strata_kernel_ui_action_problems_80625eac_u_kedc69b3b__nm_init() -> Arc<String> {
return Arc::new(String::from(" from "));
}

pub fn k_strata_kernel_ui_action_problems_80625eac_u_kedc69b3b() -> Arc<String> { __nm_konst(2226404930174096718u64, "k_strata_kernel_ui_action_problems_80625eac_u_kedc69b3b", k_strata_kernel_ui_action_problems_80625eac_u_kedc69b3b__nm_init) }

fn k_strata_kernel_ui_action_problems_80625eac_u_kee1d1462__nm_init() -> Arc<String> {
return Arc::new(String::from(", which is not a screen of the tenant"));
}

pub fn k_strata_kernel_ui_action_problems_80625eac_u_kee1d1462() -> Arc<String> { __nm_konst(3691987063915969516u64, "k_strata_kernel_ui_action_problems_80625eac_u_kee1d1462", k_strata_kernel_ui_action_problems_80625eac_u_kee1d1462__nm_init) }

pub fn k_strata_kernel_ui_action_problems_80625eac_u_l_94(mut cp_95: Arc<String>, mut a0: Tstrata_types_UiField) -> u8 {
return __nm_seq(&*{a0.f_0}, &*{cp_95});
}

pub fn k_strata_kernel_ui_apply_a2dce99c_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SchemaChange) -> Tstd_Tuple2_19b4253f {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_12: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_13: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_14: Arc<String> = Arc::new(String::new());
let mut v_15: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_16: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_17: u8 = 0u8;
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_22: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_23: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_29: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_34: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_35: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_40: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_45: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_46: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_51: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Arc<String> = Arc::new(String::new());
let mut t_54: Arc<String> = Arc::new(String::new());
let mut t_55: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_56: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_61: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_66: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_71: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: Arc<String> = Arc::new(String::new());
let mut t_75: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_76: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_81: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_86: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_87: Arc<String> = Arc::new(String::new());
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_91: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_96: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: Arc<String> = Arc::new(String::new());
let mut t_99: Arc<String> = Arc::new(String::new());
let mut t_100: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_101: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_102: Arc<String> = Arc::new(String::new());
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_106: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_107: Arc<String> = Arc::new(String::new());
let mut t_108: Arc<String> = Arc::new(String::new());
let mut t_109: Arc<String> = Arc::new(String::new());
let mut t_110: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_111: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_112: Arc<String> = Arc::new(String::new());
let mut t_113: Arc<String> = Arc::new(String::new());
let mut t_114: Arc<String> = Arc::new(String::new());
let mut t_115: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_116: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_117: Arc<String> = Arc::new(String::new());
let mut t_118: Arc<String> = Arc::new(String::new());
let mut t_119: Arc<String> = Arc::new(String::new());
let mut t_120: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_121: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_122: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_123: Arc<String> = Arc::new(String::new());
let mut t_124: Arc<String> = Arc::new(String::new());
let mut t_125: Arc<String> = Arc::new(String::new());
let mut t_126: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_127: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_128: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_129: Arc<String> = Arc::new(String::new());
let mut t_130: Arc<String> = Arc::new(String::new());
let mut t_131: Arc<String> = Arc::new(String::new());
let mut t_132: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_133: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_134: Arc<String> = Arc::new(String::new());
let mut t_135: Arc<String> = Arc::new(String::new());
let mut t_136: Arc<String> = Arc::new(String::new());
let mut t_137: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_138: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_139: Arc<String> = Arc::new(String::new());
let mut t_140: Arc<String> = Arc::new(String::new());
let mut t_141: Arc<String> = Arc::new(String::new());
let mut t_142: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_143: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_144: Arc<String> = Arc::new(String::new());
let mut t_145: Arc<String> = Arc::new(String::new());
let mut t_146: Arc<String> = Arc::new(String::new());
let mut t_147: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_148: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_149: Arc<String> = Arc::new(String::new());
let mut t_150: Arc<String> = Arc::new(String::new());
let mut t_151: Arc<String> = Arc::new(String::new());
let mut t_152: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_153: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_154: Arc<String> = Arc::new(String::new());
let mut t_155: Arc<String> = Arc::new(String::new());
let mut t_156: Arc<String> = Arc::new(String::new());
let mut t_157: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_158: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_159: Arc<String> = Arc::new(String::new());
let mut t_160: Arc<String> = Arc::new(String::new());
let mut t_161: Arc<String> = Arc::new(String::new());
let mut t_162: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_163: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_164: Arc<String> = Arc::new(String::new());
let mut t_165: Arc<String> = Arc::new(String::new());
let mut t_166: Arc<String> = Arc::new(String::new());
let mut t_167: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_168: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut t_169: Arc<String> = Arc::new(String::new());
let mut t_170: Arc<String> = Arc::new(String::new());
let mut t_171: Arc<String> = Arc::new(String::new());
let mut t_172: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_173: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_174: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_175: Arc<String> = Arc::new(String::new());
let mut t_176: Arc<String> = Arc::new(String::new());
let mut t_177: Arc<String> = Arc::new(String::new());
let mut t_178: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_179: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_180: Arc<String> = Arc::new(String::new());
let mut t_181: Arc<String> = Arc::new(String::new());
let mut t_182: Arc<String> = Arc::new(String::new());
let mut t_183: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_184: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_185: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_186: Arc<String> = Arc::new(String::new());
let mut t_187: Arc<String> = Arc::new(String::new());
let mut t_188: Arc<String> = Arc::new(String::new());
let mut t_189: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_190: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_191: Arc<String> = Arc::new(String::new());
let mut t_192: Arc<String> = Arc::new(String::new());
let mut t_193: Arc<String> = Arc::new(String::new());
let mut t_194: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_195: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_196: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_197: Arc<String> = Arc::new(String::new());
let mut t_198: Arc<String> = Arc::new(String::new());
let mut t_199: Arc<String> = Arc::new(String::new());
let mut t_200: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_201: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_202: Arc<String> = Arc::new(String::new());
let mut t_203: Arc<String> = Arc::new(String::new());
let mut t_204: Arc<String> = Arc::new(String::new());
let mut t_205: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_206: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_207: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_208: Arc<String> = Arc::new(String::new());
let mut t_209: Arc<String> = Arc::new(String::new());
let mut t_210: Arc<String> = Arc::new(String::new());
let mut t_211: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_212: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_213: Arc<String> = Arc::new(String::new());
let mut t_214: Arc<String> = Arc::new(String::new());
let mut t_215: Arc<String> = Arc::new(String::new());
let mut t_216: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_217: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_218: u8 = 0u8;
let mut t_219: Arc<String> = Arc::new(String::new());
let mut t_220: Arc<String> = Arc::new(String::new());
let mut t_221: Arc<String> = Arc::new(String::new());
let mut t_222: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_223: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_224: Arc<String> = Arc::new(String::new());
let mut t_225: Arc<String> = Arc::new(String::new());
let mut t_226: Arc<String> = Arc::new(String::new());
let mut t_227: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_228: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_229: Arc<String> = Arc::new(String::new());
let mut t_230: Arc<String> = Arc::new(String::new());
let mut t_231: Arc<String> = Arc::new(String::new());
let mut t_232: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_233: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_234: Arc<String> = Arc::new(String::new());
let mut t_235: Arc<String> = Arc::new(String::new());
let mut t_236: Arc<String> = Arc::new(String::new());
let mut t_237: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_238: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_239: Arc<String> = Arc::new(String::new());
let mut t_240: Arc<String> = Arc::new(String::new());
let mut t_241: Arc<String> = Arc::new(String::new());
let mut t_242: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_243: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_244: Arc<String> = Arc::new(String::new());
let mut t_245: Arc<String> = Arc::new(String::new());
let mut t_246: Arc<String> = Arc::new(String::new());
let mut t_247: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_248: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_249: Arc<String> = Arc::new(String::new());
let mut t_250: Arc<String> = Arc::new(String::new());
let mut t_251: Arc<String> = Arc::new(String::new());
let mut t_252: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_253: Arc<String> = Arc::new(String::new());
let mut t_254: Arc<String> = Arc::new(String::new());
let mut t_255: Arc<String> = Arc::new(String::new());
let mut t_256: Arc<String> = Arc::new(String::new());
let mut t_257: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_258: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_259: Arc<String> = Arc::new(String::new());
let mut t_260: Arc<String> = Arc::new(String::new());
let mut t_261: Arc<String> = Arc::new(String::new());
let mut t_262: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_263: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_264: Arc<String> = Arc::new(String::new());
let mut t_265: Arc<String> = Arc::new(String::new());
let mut t_266: Arc<String> = Arc::new(String::new());
let mut t_267: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_268: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_269: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_270: Arc<String> = Arc::new(String::new());
let mut t_271: Arc<String> = Arc::new(String::new());
let mut t_272: Arc<String> = Arc::new(String::new());
let mut t_273: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_274: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_275: Arc<String> = Arc::new(String::new());
let mut t_276: Arc<String> = Arc::new(String::new());
let mut t_277: Arc<String> = Arc::new(String::new());
let mut t_278: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_279: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_280: Arc<String> = Arc::new(String::new());
let mut t_281: Arc<String> = Arc::new(String::new());
let mut t_282: Arc<String> = Arc::new(String::new());
let mut t_283: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_284: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_285: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_286: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_287: Arc<String> = Arc::new(String::new());
let mut t_288: Arc<String> = Arc::new(String::new());
let mut t_289: Arc<String> = Arc::new(String::new());
let mut t_290: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_291: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_292: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_293: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_294: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_295: Arc<String> = Arc::new(String::new());
let mut t_296: Arc<String> = Arc::new(String::new());
let mut t_297: Arc<String> = Arc::new(String::new());
let mut t_298: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_299: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_300: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_301: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_302: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_303: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_304: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_305: Arc<String> = Arc::new(String::new());
let mut t_306: Arc<String> = Arc::new(String::new());
let mut t_307: Arc<String> = Arc::new(String::new());
let mut t_308: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_309: Arc<String> = Arc::new(String::new());
let mut v_310: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_311: Tstd_Map_074347ad = Tstd_Map_074347ad::__nm_zero();
let mut r_312: Tstd_Map_074347ad = Tstd_Map_074347ad::__nm_zero();
let mut x_313: Tstd_Map_074347ad = Tstd_Map_074347ad::__nm_zero();
let mut t_314: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut x_315: Tstd_Map_074347ad = Tstd_Map_074347ad::__nm_zero();
let mut t_316: Arc<String> = Arc::new(String::new());
let mut t_317: Arc<String> = Arc::new(String::new());
let mut t_318: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_319: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_320: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_321: Arc<String> = Arc::new(String::new());
let mut v_322: Tstd_Map_074347ad = Tstd_Map_074347ad::__nm_zero();
let mut t_323: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut r_324: u8 = 0u8;
let mut x_325: u8 = 0u8;
let mut v_326: Tstd_Map_074347ad = Tstd_Map_074347ad::__nm_zero();
let mut t_327: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut x_328: Tstd_Map_074347ad = Tstd_Map_074347ad::__nm_zero();
let mut t_329: Big = Big::default();
let mut t_330: Big = Big::default();
let mut t_331: u8 = 0u8;
let mut r_332: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut r_333: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut x_334: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_335: Arc<String> = Arc::new(String::new());
let mut t_336: Arc<String> = Arc::new(String::new());
let mut t_337: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_338: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_339: Arc<String> = Arc::new(String::new());
let mut t_340: Arc<String> = Arc::new(String::new());
let mut t_341: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_342: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_343: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_344: Arc<String> = Arc::new(String::new());
let mut t_345: Arc<String> = Arc::new(String::new());
let mut t_346: Arc<String> = Arc::new(String::new());
let mut t_347: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_348: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_349: Arc<String> = Arc::new(String::new());
let mut t_350: Arc<String> = Arc::new(String::new());
let mut t_351: Arc<String> = Arc::new(String::new());
let mut t_352: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_353: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_354: Arc<String> = Arc::new(String::new());
let mut t_355: Arc<String> = Arc::new(String::new());
let mut t_356: Arc<String> = Arc::new(String::new());
let mut t_357: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_358: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_359: Arc<String> = Arc::new(String::new());
let mut t_360: Arc<String> = Arc::new(String::new());
let mut t_361: Arc<String> = Arc::new(String::new());
let mut t_362: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_363: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
t_2 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_3 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_4)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_5, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
t_8 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_9 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_10)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_11, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
v_14 = __f2.clone();
v_15 = __f3.clone();
v_16 = __f4.clone();
v_17 = __f5.clone();
t_18 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_19 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_20 = __nm_cat(t_18, &*{t_19});
t_21 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_20)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_21, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_22 = __f0.clone();
v_23 = __f1.clone();
t_24 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_25 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_26 = __nm_cat(t_24, &*{t_25});
t_27 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_26)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_27, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_28 = __f0.clone();
v_29 = __f1.clone();
t_30 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_31 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_32 = __nm_cat(t_30, &*{t_31});
t_33 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_32)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_33, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_34 = __f0.clone();
v_35 = __f1.clone();
t_36 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_37 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_38 = __nm_cat(t_36, &*{t_37});
t_39 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_38)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_39, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_40 = __f0.clone();
t_41 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_42 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_43 = __nm_cat(t_41, &*{t_42});
t_44 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_43)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_44, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_45 = __f0.clone();
v_46 = __f1.clone();
t_47 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_48 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_49 = __nm_cat(t_47, &*{t_48});
t_50 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_49)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_50, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_51 = __f0.clone();
t_52 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_53 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_54 = __nm_cat(t_52, &*{t_53});
t_55 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_54)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_55, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_56 = __f0.clone();
t_57 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_58 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_59 = __nm_cat(t_57, &*{t_58});
t_60 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_59)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_60, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_61 = __f0.clone();
t_62 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_63 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_64 = __nm_cat(t_62, &*{t_63});
t_65 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_64)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_65, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_66 = __f0.clone();
t_67 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_68 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_69 = __nm_cat(t_67, &*{t_68});
t_70 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_69)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_70, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_71 = __f0.clone();
t_72 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_73 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_74 = __nm_cat(t_72, &*{t_73});
t_75 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_74)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_75, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_76 = __f0.clone();
t_77 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_78 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_79 = __nm_cat(t_77, &*{t_78});
t_80 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_79)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_80, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_81 = __f0.clone();
t_82 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_83 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_84 = __nm_cat(t_82, &*{t_83});
t_85 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_84)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_85, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_86 = __f0.clone();
t_87 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_88 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_89 = __nm_cat(t_87, &*{t_88});
t_90 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_89)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_90, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_91 = __f0.clone();
t_92 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_93 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_94 = __nm_cat(t_92, &*{t_93});
t_95 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_94)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_95, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_96 = __f0.clone();
t_97 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_98 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_99 = __nm_cat(t_97, &*{t_98});
t_100 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_99)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_100, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_101 = __f0.clone();
t_102 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_103 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_104 = __nm_cat(t_102, &*{t_103});
t_105 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_104)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_105, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_106 = __f0.clone();
t_107 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_108 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_109 = __nm_cat(t_107, &*{t_108});
t_110 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_109)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_110, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_111 = __f0.clone();
t_112 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_113 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_114 = __nm_cat(t_112, &*{t_113});
t_115 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_114)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_115, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_116 = __f0.clone();
t_117 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_118 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_119 = __nm_cat(t_117, &*{t_118});
t_120 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_119)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_120, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_121 = __f0.clone();
v_122 = __f1.clone();
t_123 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_124 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_125 = __nm_cat(t_123, &*{t_124});
t_126 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_125)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_126, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_127 = __f0.clone();
v_128 = __f1.clone();
t_129 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_130 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_131 = __nm_cat(t_129, &*{t_130});
t_132 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_131)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_132, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_133 = __f0.clone();
t_134 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_135 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_136 = __nm_cat(t_134, &*{t_135});
t_137 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_136)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_137, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_138 = __f0.clone();
t_139 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_140 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_141 = __nm_cat(t_139, &*{t_140});
t_142 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_141)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_142, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_143 = __f0.clone();
t_144 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_145 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_146 = __nm_cat(t_144, &*{t_145});
t_147 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_146)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_147, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_148 = __f0.clone();
t_149 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_150 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_151 = __nm_cat(t_149, &*{t_150});
t_152 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_151)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_152, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_153 = __f0.clone();
t_154 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_155 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_156 = __nm_cat(t_154, &*{t_155});
t_157 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_156)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_157, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_158 = __f0.clone();
t_159 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_160 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_161 = __nm_cat(t_159, &*{t_160});
t_162 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_161)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_162, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_163 = __f0.clone();
t_164 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_165 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_166 = __nm_cat(t_164, &*{t_165});
t_167 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_166)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_167, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_168 = __f0.clone();
t_169 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_170 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_171 = __nm_cat(t_169, &*{t_170});
t_172 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_171)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_172, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_173 = __f0.clone();
v_174 = __f1.clone();
t_175 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_176 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_177 = __nm_cat(t_175, &*{t_176});
t_178 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_177)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_178, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_179 = __f0.clone();
t_180 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_181 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_182 = __nm_cat(t_180, &*{t_181});
t_183 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_182)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_183, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_184 = __f0.clone();
v_185 = __f1.clone();
t_186 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_187 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_188 = __nm_cat(t_186, &*{t_187});
t_189 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_188)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_189, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_190 = __f0.clone();
t_191 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_192 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_193 = __nm_cat(t_191, &*{t_192});
t_194 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_193)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_194, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_195 = __f0.clone();
v_196 = __f1.clone();
t_197 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_198 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_199 = __nm_cat(t_197, &*{t_198});
t_200 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_199)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_200, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_201 = __f0.clone();
t_202 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_203 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_204 = __nm_cat(t_202, &*{t_203});
t_205 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_204)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_205, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_206 = __f0.clone();
v_207 = __f1.clone();
t_208 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_209 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_210 = __nm_cat(t_208, &*{t_209});
t_211 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_210)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_211, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_212 = __f0.clone();
t_213 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_214 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_215 = __nm_cat(t_213, &*{t_214});
t_216 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_215)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_216, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_217 = __f0.clone();
v_218 = __f1.clone();
t_219 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_220 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_221 = __nm_cat(t_219, &*{t_220});
t_222 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_221)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_222, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_223 = __f0.clone();
t_224 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_225 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_226 = __nm_cat(t_224, &*{t_225});
t_227 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_226)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_227, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_228 = __f0.clone();
t_229 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_230 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_231 = __nm_cat(t_229, &*{t_230});
t_232 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_231)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_232, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_233 = __f0.clone();
t_234 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_235 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_236 = __nm_cat(t_234, &*{t_235});
t_237 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_236)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_237, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_238 = __f0.clone();
t_239 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_240 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_241 = __nm_cat(t_239, &*{t_240});
t_242 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_241)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_242, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_243 = __f0.clone();
t_244 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_245 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_246 = __nm_cat(t_244, &*{t_245});
t_247 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_246)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_247, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_248 = __f0.clone();
t_249 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_250 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_251 = __nm_cat(t_249, &*{t_250});
t_252 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_251)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_252, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_253 = __f0.clone();
t_254 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_255 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_256 = __nm_cat(t_254, &*{t_255});
t_257 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_256)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_257, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_258 = __f0.clone();
t_259 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_260 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_261 = __nm_cat(t_259, &*{t_260});
t_262 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_261)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_262, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_263 = __f0.clone();
t_264 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_265 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_266 = __nm_cat(t_264, &*{t_265});
t_267 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_266)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_267, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_268 = __f0.clone();
v_269 = __f1.clone();
t_270 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_271 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_272 = __nm_cat(t_270, &*{t_271});
t_273 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_272)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_273, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_274 = __f0.clone();
t_275 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_276 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_277 = __nm_cat(t_275, &*{t_276});
t_278 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_277)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_278, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_279 = __f0.clone();
t_280 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_281 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_282 = __nm_cat(t_280, &*{t_281});
t_283 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_282)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_283, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_284 = __f0.clone();
v_285 = __f1.clone();
v_286 = __f2.clone();
t_287 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_288 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_289 = __nm_cat(t_287, &*{t_288});
t_290 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_289)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_290, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_291 = __f0.clone();
v_292 = __f1.clone();
v_293 = __f2.clone();
v_294 = __f3.clone();
t_295 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_296 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_297 = __nm_cat(t_295, &*{t_296});
t_298 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_297)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_298, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_299 = __f0.clone();
v_300 = __f1.clone();
v_301 = __f2.clone();
v_302 = __f3.clone();
v_303 = __f4.clone();
v_304 = __f5.clone();
t_305 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_306 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_307 = __nm_cat(t_305, &*{t_306});
t_308 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_307)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_308, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_309 = __f0.clone();
v_310 = __f1.clone();
{ let __nm_s = a0.f_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_edc7e578::C0 => {
r_312 = k_std_map_empty_b421d5ee();
}
__nm_Tstd_Option_edc7e578::C1(__f0) => {
v_311 = __f0;
r_312 = v_311;
}
_ => {
__nm_trap();
}
}
}
x_313 = r_312;
t_314 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_315 = k_std_map_insert_bf87ebe7_u(t_314, x_313, v_309.clone(), v_310);
t_316 = k_strata_kernel_ui_apply_a2dce99c_u_k8f681e10();
t_317 = __nm_cat(t_316, &*{v_309});
t_318 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_317)) };
t_319 = Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C1(x_315)) };
t_320 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: t_319, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_318, f_1: t_320 };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_321 = __f0.clone();
{ let __nm_s = a0.f_20.clone();
match &*__nm_s.v {
__nm_Tstd_Option_edc7e578::C0 => {
r_324 = 0u8;
}
__nm_Tstd_Option_edc7e578::C1(__f0) => {
v_322 = __f0.clone();
t_323 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
r_324 = k_std_map_has_31559845_u(t_323, v_322, v_321.clone());
}
_ => {
__nm_trap();
}
}
}
x_325 = r_324;
{ let __nm_s = a0.f_20.clone();
match &*__nm_s.v {
__nm_Tstd_Option_edc7e578::C0 => {
r_333 = k_strata_kernel_ui_apply_a2dce99c_u_kd9a434fe();
}
__nm_Tstd_Option_edc7e578::C1(__f0) => {
v_326 = __f0.clone();
t_327 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_328 = k_std_map_remove_7860ebb6_u(t_327, v_326, v_321.clone());
t_329 = k_std_map_size_4db867b1(x_328.clone());
t_330 = Big::S(0i64);
t_331 = __nm_beq(t_329, t_330);
if (t_331) != 0 {
r_332 = k_strata_kernel_ui_apply_a2dce99c_u_kd9a434fe();
} else {
r_332 = Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C1(x_328)) };
}
r_333 = r_332;
}
_ => {
__nm_trap();
}
}
}
x_334 = r_333;
if (x_325) != 0 {
t_335 = k_strata_kernel_ui_apply_a2dce99c_u_k840bbb48();
t_336 = __nm_cat(t_335, &*{v_321});
t_337 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_336)) };
t_338 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: a0.f_19, f_20: x_334, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_342 = Tstd_Tuple2_19b4253f { f_0: t_337, f_1: t_338 };
} else {
t_339 = k_strata_kernel_ui_apply_a2dce99c_u_k388bbb63();
t_340 = __nm_cat(t_339, &*{v_321});
t_341 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_340)) };
r_342 = Tstd_Tuple2_19b4253f { f_0: t_341, f_1: a0 };
}
r_363 = r_342;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_343 = __f0.clone();
t_344 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_345 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_346 = __nm_cat(t_344, &*{t_345});
t_347 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_346)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_347, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_348 = __f0.clone();
t_349 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_350 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_351 = __nm_cat(t_349, &*{t_350});
t_352 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_351)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_352, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_353 = __f0.clone();
t_354 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_355 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_356 = __nm_cat(t_354, &*{t_355});
t_357 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_356)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_357, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_358 = __f0.clone();
t_359 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_360 = k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece();
t_361 = __nm_cat(t_359, &*{t_360});
t_362 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_361)) };
r_363 = Tstd_Tuple2_19b4253f { f_0: t_362, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
return r_363;
}

fn k_strata_kernel_ui_apply_a2dce99c_u_k388bbb63__nm_init() -> Arc<String> {
return Arc::new(String::from("no interface element "));
}

pub fn k_strata_kernel_ui_apply_a2dce99c_u_k388bbb63() -> Arc<String> { __nm_konst(6989798893631372308u64, "k_strata_kernel_ui_apply_a2dce99c_u_k388bbb63", k_strata_kernel_ui_apply_a2dce99c_u_k388bbb63__nm_init) }

fn k_strata_kernel_ui_apply_a2dce99c_u_k840bbb48__nm_init() -> Arc<String> {
return Arc::new(String::from("remove interface element "));
}

pub fn k_strata_kernel_ui_apply_a2dce99c_u_k840bbb48() -> Arc<String> { __nm_konst(9913707028099540118u64, "k_strata_kernel_ui_apply_a2dce99c_u_k840bbb48", k_strata_kernel_ui_apply_a2dce99c_u_k840bbb48__nm_init) }

fn k_strata_kernel_ui_apply_a2dce99c_u_k8f681e10__nm_init() -> Arc<String> {
return Arc::new(String::from("define interface element "));
}

pub fn k_strata_kernel_ui_apply_a2dce99c_u_k8f681e10() -> Arc<String> { __nm_konst(3857157452955628087u64, "k_strata_kernel_ui_apply_a2dce99c_u_k8f681e10", k_strata_kernel_ui_apply_a2dce99c_u_k8f681e10__nm_init) }

fn k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a change of an interface element"));
}

pub fn k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece() -> Arc<String> { __nm_konst(14542009817038982659u64, "k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece", k_strata_kernel_ui_apply_a2dce99c_u_kb3b61ece__nm_init) }

fn k_strata_kernel_ui_apply_a2dce99c_u_kd9a434fe__nm_init() -> Tstd_Option_edc7e578 {
return Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) };
}

pub fn k_strata_kernel_ui_apply_a2dce99c_u_kd9a434fe() -> Tstd_Option_edc7e578 { __nm_konst(15047597850587762039u64, "k_strata_kernel_ui_apply_a2dce99c_u_kd9a434fe", k_strata_kernel_ui_apply_a2dce99c_u_kd9a434fe__nm_init) }

pub fn k_strata_kernel_ui_display_applies_8d387fe1_u(mut a0: Tstrata_types_UiDisplayType, mut a1: Tstrata_types_FieldType) -> u8 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_2: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_3: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_4: u64 = 0u64;
let mut v_5: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_6: u8 = 0u8;
let mut v_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_8: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_9: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_10: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_11: u64 = 0u64;
let mut v_12: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_13: u8 = 0u8;
let mut v_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_15: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_16: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_17: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_18: u64 = 0u64;
let mut v_19: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_20: u8 = 0u8;
let mut v_21: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_22: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_23: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_24: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_25: u64 = 0u64;
let mut v_26: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_27: u8 = 0u8;
let mut v_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_29: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_30: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_31: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_32: u64 = 0u64;
let mut v_33: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_34: u8 = 0u8;
let mut v_35: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_36: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_37: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_38: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_39: u64 = 0u64;
let mut v_40: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_41: u8 = 0u8;
let mut v_42: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_43: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_44: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_45: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_46: u64 = 0u64;
let mut v_47: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_48: u8 = 0u8;
let mut v_49: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_50: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_51: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_52: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_53: u64 = 0u64;
let mut v_54: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_55: u8 = 0u8;
let mut v_56: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_57: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_58: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_59: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_60: u64 = 0u64;
let mut v_61: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_62: u8 = 0u8;
let mut v_63: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_64: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_65: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_66: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_67: u64 = 0u64;
let mut v_68: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_69: u8 = 0u8;
let mut v_70: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_71: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_72: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_73: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_74: u64 = 0u64;
let mut v_75: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_76: u8 = 0u8;
let mut v_77: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_78: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_79: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_80: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_81: u64 = 0u64;
let mut v_82: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_83: u8 = 0u8;
let mut v_84: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_85: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_86: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_87: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_88: u64 = 0u64;
let mut v_89: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_90: u8 = 0u8;
let mut v_91: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_92: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_93: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_94: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_95: u64 = 0u64;
let mut v_96: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_97: u8 = 0u8;
let mut v_98: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_99: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_100: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_101: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_102: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_103: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_104: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_105: u64 = 0u64;
let mut v_106: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_107: u8 = 0u8;
let mut v_108: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_109: u64 = 0u64;
let mut v_110: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_111: u8 = 0u8;
let mut v_112: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_113: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_114: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_115: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_116: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_117: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_118: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_119: u64 = 0u64;
let mut v_120: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_121: u8 = 0u8;
let mut v_122: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_123: u64 = 0u64;
let mut v_124: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_125: u8 = 0u8;
let mut v_126: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_127: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_128: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_129: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_130: u64 = 0u64;
let mut v_131: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_132: u8 = 0u8;
let mut v_133: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_134: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_135: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_136: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_137: u64 = 0u64;
let mut v_138: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_139: u8 = 0u8;
let mut v_140: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_141: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_142: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_143: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_144: u64 = 0u64;
let mut v_145: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_146: u8 = 0u8;
let mut v_147: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_148: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_149: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_150: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_151: u64 = 0u64;
let mut v_152: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_153: u8 = 0u8;
let mut v_154: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_155: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_156: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_157: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_158: u64 = 0u64;
let mut v_159: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_160: u8 = 0u8;
let mut r_161: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiDisplayType::C0 => {
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_6 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_2 = __f0;
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_3 = __f0;
v_4 = __f1;
v_5 = __f2;
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_6 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_161 = r_6;
}
__nm_Tstrata_types_UiDisplayType::C1 => {
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_13 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_7 = __f0;
v_8 = __f1;
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_9 = __f0;
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_10 = __f0;
v_11 = __f1;
v_12 = __f2;
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_13 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_161 = r_13;
}
__nm_Tstrata_types_UiDisplayType::C2 => {
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_20 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_20 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_20 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_20 = 1u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_14 = __f0;
v_15 = __f1;
r_20 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_16 = __f0;
r_20 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_17 = __f0;
v_18 = __f1;
v_19 = __f2;
r_20 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_20 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_161 = r_20;
}
__nm_Tstrata_types_UiDisplayType::C3 => {
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_27 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_27 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_27 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_27 = 1u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_21 = __f0;
v_22 = __f1;
r_27 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_23 = __f0;
r_27 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_24 = __f0;
v_25 = __f1;
v_26 = __f2;
r_27 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_27 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_161 = r_27;
}
__nm_Tstrata_types_UiDisplayType::C4 => {
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_34 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_34 = 1u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_34 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_34 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_28 = __f0;
v_29 = __f1;
r_34 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_30 = __f0;
r_34 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_31 = __f0;
v_32 = __f1;
v_33 = __f2;
r_34 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_34 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_161 = r_34;
}
__nm_Tstrata_types_UiDisplayType::C5 => {
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_41 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_41 = 1u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_41 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_41 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_35 = __f0;
v_36 = __f1;
r_41 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_37 = __f0;
r_41 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_38 = __f0;
v_39 = __f1;
v_40 = __f2;
r_41 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_41 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_161 = r_41;
}
__nm_Tstrata_types_UiDisplayType::C6 => {
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_48 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_48 = 1u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_48 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_48 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_42 = __f0;
v_43 = __f1;
r_48 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_44 = __f0;
r_48 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_45 = __f0;
v_46 = __f1;
v_47 = __f2;
r_48 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_48 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_161 = r_48;
}
__nm_Tstrata_types_UiDisplayType::C7 => {
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_55 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_55 = 1u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_55 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_55 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_49 = __f0;
v_50 = __f1;
r_55 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_51 = __f0;
r_55 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_52 = __f0;
v_53 = __f1;
v_54 = __f2;
r_55 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_55 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_161 = r_55;
}
__nm_Tstrata_types_UiDisplayType::C8 => {
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_62 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_62 = 1u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_62 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_62 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_56 = __f0;
v_57 = __f1;
r_62 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_58 = __f0;
r_62 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_59 = __f0;
v_60 = __f1;
v_61 = __f2;
r_62 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_62 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_161 = r_62;
}
__nm_Tstrata_types_UiDisplayType::C9 => {
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_69 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_69 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_69 = 1u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_69 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_63 = __f0;
v_64 = __f1;
r_69 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_65 = __f0;
r_69 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_66 = __f0;
v_67 = __f1;
v_68 = __f2;
r_69 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_69 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_161 = r_69;
}
__nm_Tstrata_types_UiDisplayType::C10 => {
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_76 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_76 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_76 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_76 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_70 = __f0;
v_71 = __f1;
r_76 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_72 = __f0;
r_76 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_73 = __f0;
v_74 = __f1;
v_75 = __f2;
r_76 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_76 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_161 = r_76;
}
__nm_Tstrata_types_UiDisplayType::C11 => {
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_83 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_83 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_83 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_83 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_77 = __f0;
v_78 = __f1;
r_83 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_79 = __f0;
r_83 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_80 = __f0;
v_81 = __f1;
v_82 = __f2;
r_83 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_83 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_161 = r_83;
}
__nm_Tstrata_types_UiDisplayType::C12 => {
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_90 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_90 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_90 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_90 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_84 = __f0;
v_85 = __f1;
r_90 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_86 = __f0;
r_90 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_87 = __f0;
v_88 = __f1;
v_89 = __f2;
r_90 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_90 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_161 = r_90;
}
__nm_Tstrata_types_UiDisplayType::C13 => {
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_97 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_97 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_97 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_97 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_91 = __f0;
v_92 = __f1;
r_97 = 1u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_93 = __f0;
r_97 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_94 = __f0;
v_95 = __f1;
v_96 = __f2;
r_97 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_97 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_161 = r_97;
}
__nm_Tstrata_types_UiDisplayType::C14 => {
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_111 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_111 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_111 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_111 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_98 = __f0;
v_99 = __f1;
r_111 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_100 = __f0;
{ let __nm_s = v_100;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_107 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_107 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_107 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_107 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_101 = __f0;
v_102 = __f1;
r_107 = 1u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_103 = __f0;
r_107 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_104 = __f0;
v_105 = __f1;
v_106 = __f2;
r_107 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_107 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_111 = r_107;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_108 = __f0;
v_109 = __f1;
v_110 = __f2;
r_111 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_111 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_161 = r_111;
}
__nm_Tstrata_types_UiDisplayType::C15 => {
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_125 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_125 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_125 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_125 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_112 = __f0;
v_113 = __f1;
r_125 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_114 = __f0;
{ let __nm_s = v_114;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_121 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_121 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_121 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_121 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_115 = __f0;
v_116 = __f1;
r_121 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_117 = __f0;
r_121 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_118 = __f0;
v_119 = __f1;
v_120 = __f2;
r_121 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_121 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_125 = r_121;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_122 = __f0;
v_123 = __f1;
v_124 = __f2;
r_125 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_125 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_161 = r_125;
}
__nm_Tstrata_types_UiDisplayType::C16 => {
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_132 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_132 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_132 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_132 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_126 = __f0;
v_127 = __f1;
r_132 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_128 = __f0;
r_132 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_129 = __f0;
v_130 = __f1;
v_131 = __f2;
r_132 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_132 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_161 = r_132;
}
__nm_Tstrata_types_UiDisplayType::C17 => {
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_139 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_139 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_139 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_139 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_133 = __f0;
v_134 = __f1;
r_139 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_135 = __f0;
r_139 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_136 = __f0;
v_137 = __f1;
v_138 = __f2;
r_139 = 1u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_139 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_161 = r_139;
}
__nm_Tstrata_types_UiDisplayType::C18 => {
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_146 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_146 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_146 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_146 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_140 = __f0;
v_141 = __f1;
r_146 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_142 = __f0;
r_146 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_143 = __f0;
v_144 = __f1;
v_145 = __f2;
r_146 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_146 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_161 = r_146;
}
__nm_Tstrata_types_UiDisplayType::C19 => {
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_153 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_153 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_153 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_153 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_147 = __f0;
v_148 = __f1;
r_153 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_149 = __f0;
r_153 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_150 = __f0;
v_151 = __f1;
v_152 = __f2;
r_153 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_153 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_161 = r_153;
}
__nm_Tstrata_types_UiDisplayType::C20 => {
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_160 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_160 = 1u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_160 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_160 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_154 = __f0;
v_155 = __f1;
r_160 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_156 = __f0;
r_160 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_157 = __f0;
v_158 = __f1;
v_159 = __f2;
r_160 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_160 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_161 = r_160;
}
_ => {
__nm_trap();
}
}
}
return r_161;
}

pub fn k_strata_kernel_ui_element_745b5b04_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>) -> Tstd_Option_1fb2d2eb {
let mut v_0: Tstd_Map_074347ad = Tstd_Map_074347ad::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut r_2: Tstd_Option_1fb2d2eb = Tstd_Option_1fb2d2eb::__nm_zero();
{ let __nm_s = a0.f_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_edc7e578::C0 => {
r_2 = k_strata_kernel_ui_element_745b5b04_u_ke100640c();
}
__nm_Tstd_Option_edc7e578::C1(__f0) => {
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
r_2 = k_std_map_get_d3b2bf26_u(t_1, v_0, a1);
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

fn k_strata_kernel_ui_element_745b5b04_u_ke100640c__nm_init() -> Tstd_Option_1fb2d2eb {
return Tstd_Option_1fb2d2eb { v: Arc::new(__nm_Tstd_Option_1fb2d2eb::C0) };
}

pub fn k_strata_kernel_ui_element_745b5b04_u_ke100640c() -> Tstd_Option_1fb2d2eb { __nm_konst(13260920074348316392u64, "k_strata_kernel_ui_element_745b5b04_u_ke100640c", k_strata_kernel_ui_element_745b5b04_u_ke100640c__nm_init) }

pub fn k_strata_kernel_ui_elements_69a404f6(mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Tstd_Tuple2_8c469107>> {
let mut v_0: Tstd_Map_074347ad = Tstd_Map_074347ad::__nm_zero();
let mut r_1: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_edc7e578::C0 => {
r_1 = k_strata_kernel_ui_elements_69a404f6_kf2d0c3ca();
}
__nm_Tstd_Option_edc7e578::C1(__f0) => {
v_0 = __f0;
r_1 = k_std_map_entries_c6eef0b2(v_0);
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_kernel_ui_elements_69a404f6_kf2d0c3ca__nm_init() -> Arc<Vec<Tstd_Tuple2_8c469107>> {
return Arc::new(Vec::<Tstd_Tuple2_8c469107>::new());
}

pub fn k_strata_kernel_ui_elements_69a404f6_kf2d0c3ca() -> Arc<Vec<Tstd_Tuple2_8c469107>> { __nm_konst(12542018627790834533u64, "k_strata_kernel_ui_elements_69a404f6_kf2d0c3ca", k_strata_kernel_ui_elements_69a404f6_kf2d0c3ca__nm_init) }

pub fn k_strata_kernel_ui_form_problems_98cf43fe_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>, mut a2: Tstrata_types_UiForm, mut a3: Tstd_Map_2c3f6fe4, mut a4: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut x_1: Arc<String> = Arc::new(String::new());
let mut x_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut r_11: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_12: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_13: Tstd_Option_c8e7db2b = Tstd_Option_c8e7db2b::__nm_zero();
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut v_19: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_20: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_21: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_22: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_23: Tstd_Tuple2_40db81b6 = Tstd_Tuple2_40db81b6::__nm_zero();
let mut t_24: Tstd_Tuple2_40db81b6 = Tstd_Tuple2_40db81b6::__nm_zero();
let mut t_25: Tstrata_types_UiField = Tstrata_types_UiField::__nm_zero();
let mut t_26: u64 = 0u64;
let mut t_27: u64 = 0u64;
let mut t_29: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut x_30: u8 = 0u8;
let mut t_31: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut x_32: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_33: u8 = 0u8;
let mut t_34: u8 = 0u8;
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut r_42: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_43: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<String> = Arc::new(String::new());
let mut r_51: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_52: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_53: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_54: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_55: u8 = 0u8;
let mut t_56: u8 = 0u8;
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Arc<String> = Arc::new(String::new());
let mut r_68: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_69: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_70: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_71: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_72: Arc<String> = Arc::new(String::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: Arc<String> = Arc::new(String::new());
let mut t_75: Arc<String> = Arc::new(String::new());
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut r_81: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_82: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_83: u8 = 0u8;
let mut x_84: u8 = 0u8;
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Arc<String> = Arc::new(String::new());
let mut t_87: Arc<String> = Arc::new(String::new());
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: Arc<String> = Arc::new(String::new());
let mut r_92: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_93: Arc<Vec<Tstrata_types_UiOption>> = Arc::new(Vec::new());
let mut t_94: Big = Big::default();
let mut t_95: Big = Big::default();
let mut t_96: u8 = 0u8;
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: Arc<String> = Arc::new(String::new());
let mut t_99: Arc<String> = Arc::new(String::new());
let mut t_100: Arc<String> = Arc::new(String::new());
let mut t_101: Arc<String> = Arc::new(String::new());
let mut t_102: Arc<String> = Arc::new(String::new());
let mut t_103: Arc<String> = Arc::new(String::new());
let mut r_104: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_105: Arc<String> = Arc::new(String::new());
let mut t_106: Arc<String> = Arc::new(String::new());
let mut t_107: Arc<String> = Arc::new(String::new());
let mut t_108: Arc<String> = Arc::new(String::new());
let mut t_109: Arc<String> = Arc::new(String::new());
let mut t_110: Arc<String> = Arc::new(String::new());
let mut t_111: Arc<String> = Arc::new(String::new());
let mut r_112: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_113: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_114: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_115: Tstd_Tuple2_40db81b6 = Tstd_Tuple2_40db81b6::__nm_zero();
let mut x_116: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_117: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_118: Arc<String> = Arc::new(String::new());
let mut t_119: Arc<String> = Arc::new(String::new());
let mut t_120: Arc<String> = Arc::new(String::new());
let mut t_121: Arc<String> = Arc::new(String::new());
let mut r_122: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_123: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_ui_form_problems_98cf43fe_u_ka9d46350();
x_1 = __nm_cat(t_0, &*{a1.clone()});
x_2 = a2.f_1.f_0;
t_3 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_4 = k_std_map_has_c9e11118_u(t_3, a3.clone(), a2.f_0.clone());
t_5 = ((t_4) ^ (1u8));
if (t_5) != 0 {
t_6 = k_strata_kernel_ui_form_problems_98cf43fe_u_kd3cda6ac();
t_7 = __nm_cat(x_1.clone(), &*{t_6});
t_8 = __nm_cat(t_7, &*{a2.f_0});
t_9 = k_strata_kernel_ui_form_problems_98cf43fe_u_kdd753782();
t_10 = __nm_cat(t_8, &*{t_9});
r_11 = { let mut __t = a4; let __v = t_10; __nm_push("strata.kernel.ui.form_problems", &mut __t, __v); __t };
} else {
r_11 = a4;
}
x_12 = r_11;
x_13 = k_strata_kernel_ui_operation_inputs_b2700ed8_u(a0, x_2.clone());
{ let __nm_s = x_13.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c8e7db2b::C0 => {
t_14 = k_strata_kernel_ui_form_problems_98cf43fe_u_kec64cfb1();
t_15 = __nm_cat(x_1.clone(), &*{t_14});
t_16 = __nm_cat(t_15, &*{x_2.clone()});
t_17 = k_strata_kernel_ui_form_problems_98cf43fe_u_k3d04e99b();
t_18 = __nm_cat(t_16, &*{t_17});
r_20 = { let mut __t = x_12; let __v = t_18; __nm_push("strata.kernel.ui.form_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_c8e7db2b::C1(__f0) => {
v_19 = __f0.clone();
r_20 = x_12;
}
_ => {
__nm_trap();
}
}
}
x_21 = r_20;
t_22 = k_std_set_empty_f00da84b();
t_23 = Tstd_Tuple2_40db81b6 { f_0: t_22, f_1: x_21 };
t_24 = t_23;
t_26 = 0u64;
t_27 = (a2.f_2.len() as u64);
'l_L_28: loop {
__nm_tick("strata.kernel.ui.form_problems");
if ((((t_26) >= (t_27)) as u8)) != 0 {
break 'l_L_28;
} else {
}
t_25 = a2.f_2[__nm_ix(t_26)].clone();
t_29 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_30 = k_std_set_has_d3ea80de_u(t_29, t_24.f_0.clone(), t_25.f_0.clone());
t_31 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_32 = k_std_set_insert_9d1a40e7_u(t_31, t_24.f_0, t_25.f_0.clone());
t_33 = k_strata_kernel_ui_is_name_a843a340(t_25.f_0.clone());
t_34 = ((t_33) ^ (1u8));
if (t_34) != 0 {
t_35 = k_strata_kernel_ui_form_problems_98cf43fe_u_ka9d46350();
t_36 = __nm_cat(t_35, &*{a1.clone()});
t_37 = k_strata_kernel_ui_form_problems_98cf43fe_u_k77697d18();
t_38 = __nm_cat(t_36, &*{t_37});
t_39 = __nm_cat(t_38, &*{t_25.f_0.clone()});
t_40 = k_strata_kernel_ui_form_problems_98cf43fe_u_ka27985f6();
t_41 = __nm_cat(t_39, &*{t_40});
r_42 = { let mut __t = t_24.f_1; let __v = t_41; __nm_push("strata.kernel.ui.form_problems", &mut __t, __v); __t };
} else {
r_42 = t_24.f_1;
}
x_43 = r_42;
if (x_30) != 0 {
t_44 = k_strata_kernel_ui_form_problems_98cf43fe_u_ka9d46350();
t_45 = __nm_cat(t_44, &*{a1.clone()});
t_46 = k_strata_kernel_ui_form_problems_98cf43fe_u_k77697d18();
t_47 = __nm_cat(t_45, &*{t_46});
t_48 = __nm_cat(t_47, &*{t_25.f_0.clone()});
t_49 = k_strata_kernel_ui_form_problems_98cf43fe_u_k0f929053();
t_50 = __nm_cat(t_48, &*{t_49});
r_51 = { let mut __t = x_43; let __v = t_50; __nm_push("strata.kernel.ui.form_problems", &mut __t, __v); __t };
} else {
r_51 = x_43;
}
x_52 = r_51;
{ let __nm_s = x_13.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c8e7db2b::C0 => {
r_69 = x_52;
}
__nm_Tstd_Option_c8e7db2b::C1(__f0) => {
v_53 = __f0.clone();
t_54 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_55 = k_std_set_has_d3ea80de_u(t_54, v_53, t_25.f_1.clone());
t_56 = ((t_55) ^ (1u8));
if (t_56) != 0 {
t_57 = k_strata_kernel_ui_form_problems_98cf43fe_u_ka9d46350();
t_58 = __nm_cat(t_57, &*{a1.clone()});
t_59 = k_strata_kernel_ui_form_problems_98cf43fe_u_k77697d18();
t_60 = __nm_cat(t_58, &*{t_59});
t_61 = __nm_cat(t_60, &*{t_25.f_0.clone()});
t_62 = k_strata_kernel_ui_form_problems_98cf43fe_u_k069c097a();
t_63 = __nm_cat(t_61, &*{t_62});
t_64 = __nm_cat(t_63, &*{t_25.f_1});
t_65 = k_strata_kernel_ui_form_problems_98cf43fe_u_k38b41605();
t_66 = __nm_cat(t_64, &*{t_65});
t_67 = __nm_cat(t_66, &*{x_2.clone()});
r_68 = { let mut __t = x_52; let __v = t_67; __nm_push("strata.kernel.ui.form_problems", &mut __t, __v); __t };
} else {
r_68 = x_52;
}
r_69 = r_68;
}
_ => {
__nm_trap();
}
}
}
x_70 = r_69;
t_71 = k_strata_kernel_ui_line_problem_49f582c0_u(t_25.f_2, 0u8);
{ let __nm_s = t_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_81 = x_70;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_72 = __f0;
t_73 = k_strata_kernel_ui_form_problems_98cf43fe_u_ka9d46350();
t_74 = __nm_cat(t_73, &*{a1.clone()});
t_75 = k_strata_kernel_ui_form_problems_98cf43fe_u_k77697d18();
t_76 = __nm_cat(t_74, &*{t_75});
t_77 = __nm_cat(t_76, &*{t_25.f_0.clone()});
t_78 = k_strata_kernel_ui_form_problems_98cf43fe_u_kd0058cee();
t_79 = __nm_cat(t_77, &*{t_78});
t_80 = __nm_cat(t_79, &*{v_72});
r_81 = { let mut __t = x_70; let __v = t_80; __nm_push("strata.kernel.ui.form_problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_82 = r_81;
{ let __nm_s = t_25.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiControl::C0 => {
r_83 = 0u8;
}
__nm_Tstrata_types_UiControl::C1 => {
r_83 = 0u8;
}
__nm_Tstrata_types_UiControl::C2 => {
r_83 = 0u8;
}
__nm_Tstrata_types_UiControl::C3 => {
r_83 = 0u8;
}
__nm_Tstrata_types_UiControl::C4 => {
r_83 = 1u8;
}
__nm_Tstrata_types_UiControl::C5 => {
r_83 = 1u8;
}
__nm_Tstrata_types_UiControl::C6 => {
r_83 = 0u8;
}
__nm_Tstrata_types_UiControl::C7 => {
r_83 = 0u8;
}
_ => {
__nm_trap();
}
}
}
x_84 = r_83;
{ let __nm_s = t_25.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7b468963::C0 => {
if (x_84) != 0 {
t_85 = k_strata_kernel_ui_form_problems_98cf43fe_u_ka9d46350();
t_86 = __nm_cat(t_85, &*{a1.clone()});
t_87 = k_strata_kernel_ui_form_problems_98cf43fe_u_k77697d18();
t_88 = __nm_cat(t_86, &*{t_87});
t_89 = __nm_cat(t_88, &*{t_25.f_0});
t_90 = k_strata_kernel_ui_form_problems_98cf43fe_u_k23b0c3fa();
t_91 = __nm_cat(t_89, &*{t_90});
r_92 = { let mut __t = x_82; let __v = t_91; __nm_push("strata.kernel.ui.form_problems", &mut __t, __v); __t };
} else {
r_92 = x_82;
}
r_113 = r_92;
}
__nm_Tstd_Option_7b468963::C1(__f0) => {
v_93 = __f0;
if (x_84) != 0 {
t_94 = __nm_bofu(((({v_93}.len() as u64)) as u128));
t_95 = Big::S(0i64);
t_96 = __nm_beq(t_94, t_95);
if (t_96) != 0 {
t_97 = k_strata_kernel_ui_form_problems_98cf43fe_u_ka9d46350();
t_98 = __nm_cat(t_97, &*{a1.clone()});
t_99 = k_strata_kernel_ui_form_problems_98cf43fe_u_k77697d18();
t_100 = __nm_cat(t_98, &*{t_99});
t_101 = __nm_cat(t_100, &*{t_25.f_0});
t_102 = k_strata_kernel_ui_form_problems_98cf43fe_u_k23b0c3fa();
t_103 = __nm_cat(t_101, &*{t_102});
r_104 = { let mut __t = x_82; let __v = t_103; __nm_push("strata.kernel.ui.form_problems", &mut __t, __v); __t };
} else {
r_104 = x_82;
}
r_112 = r_104;
} else {
t_105 = k_strata_kernel_ui_form_problems_98cf43fe_u_ka9d46350();
t_106 = __nm_cat(t_105, &*{a1.clone()});
t_107 = k_strata_kernel_ui_form_problems_98cf43fe_u_k77697d18();
t_108 = __nm_cat(t_106, &*{t_107});
t_109 = __nm_cat(t_108, &*{t_25.f_0});
t_110 = k_strata_kernel_ui_form_problems_98cf43fe_u_k7c7c466e();
t_111 = __nm_cat(t_109, &*{t_110});
r_112 = { let mut __t = x_82; let __v = t_111; __nm_push("strata.kernel.ui.form_problems", &mut __t, __v); __t };
}
r_113 = r_112;
}
_ => {
__nm_trap();
}
}
}
x_114 = r_113;
t_24 = Tstd_Tuple2_40db81b6 { f_0: x_32, f_1: x_114 };
t_26 = (t_26).wrapping_add(1u64);
}
x_115 = t_24;
x_116 = x_115.f_1;
t_117 = k_strata_kernel_ui_line_problem_49f582c0_u(a2.f_3, 0u8);
{ let __nm_s = t_117;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_122 = x_116;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_118 = __f0;
t_119 = k_strata_kernel_ui_form_problems_98cf43fe_u_k6d200425();
t_120 = __nm_cat(x_1.clone(), &*{t_119});
t_121 = __nm_cat(t_120, &*{v_118});
r_122 = { let mut __t = x_116; let __v = t_121; __nm_push("strata.kernel.ui.form_problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_123 = r_122;
return k_strata_kernel_ui_outcome_problems_6479cc65_u(x_1, a2.f_4, a3, x_123);
}

fn k_strata_kernel_ui_form_problems_98cf43fe_u_k069c097a__nm_init() -> Arc<String> {
return Arc::new(String::from(": fills "));
}

pub fn k_strata_kernel_ui_form_problems_98cf43fe_u_k069c097a() -> Arc<String> { __nm_konst(7065088445118348321u64, "k_strata_kernel_ui_form_problems_98cf43fe_u_k069c097a", k_strata_kernel_ui_form_problems_98cf43fe_u_k069c097a__nm_init) }

fn k_strata_kernel_ui_form_problems_98cf43fe_u_k0f929053__nm_init() -> Arc<String> {
return Arc::new(String::from(": two fields have this name"));
}

pub fn k_strata_kernel_ui_form_problems_98cf43fe_u_k0f929053() -> Arc<String> { __nm_konst(15166891674333381586u64, "k_strata_kernel_ui_form_problems_98cf43fe_u_k0f929053", k_strata_kernel_ui_form_problems_98cf43fe_u_k0f929053__nm_init) }

fn k_strata_kernel_ui_form_problems_98cf43fe_u_k23b0c3fa__nm_init() -> Arc<String> {
return Arc::new(String::from(": a select or radio has choices"));
}

pub fn k_strata_kernel_ui_form_problems_98cf43fe_u_k23b0c3fa() -> Arc<String> { __nm_konst(13513526493692944216u64, "k_strata_kernel_ui_form_problems_98cf43fe_u_k23b0c3fa", k_strata_kernel_ui_form_problems_98cf43fe_u_k23b0c3fa__nm_init) }

fn k_strata_kernel_ui_form_problems_98cf43fe_u_k38b41605__nm_init() -> Arc<String> {
return Arc::new(String::from(", which is not an input of operation "));
}

pub fn k_strata_kernel_ui_form_problems_98cf43fe_u_k38b41605() -> Arc<String> { __nm_konst(9254307338106028137u64, "k_strata_kernel_ui_form_problems_98cf43fe_u_k38b41605", k_strata_kernel_ui_form_problems_98cf43fe_u_k38b41605__nm_init) }

fn k_strata_kernel_ui_form_problems_98cf43fe_u_k3d04e99b__nm_init() -> Arc<String> {
return Arc::new(String::from(", which the tenant does not define"));
}

pub fn k_strata_kernel_ui_form_problems_98cf43fe_u_k3d04e99b() -> Arc<String> { __nm_konst(14820116754293047304u64, "k_strata_kernel_ui_form_problems_98cf43fe_u_k3d04e99b", k_strata_kernel_ui_form_problems_98cf43fe_u_k3d04e99b__nm_init) }

fn k_strata_kernel_ui_form_problems_98cf43fe_u_k6d200425__nm_init() -> Arc<String> {
return Arc::new(String::from(": its button label "));
}

pub fn k_strata_kernel_ui_form_problems_98cf43fe_u_k6d200425() -> Arc<String> { __nm_konst(10999491961619972311u64, "k_strata_kernel_ui_form_problems_98cf43fe_u_k6d200425", k_strata_kernel_ui_form_problems_98cf43fe_u_k6d200425__nm_init) }

fn k_strata_kernel_ui_form_problems_98cf43fe_u_k77697d18__nm_init() -> Arc<String> {
return Arc::new(String::from(", field "));
}

pub fn k_strata_kernel_ui_form_problems_98cf43fe_u_k77697d18() -> Arc<String> { __nm_konst(9785191231568858692u64, "k_strata_kernel_ui_form_problems_98cf43fe_u_k77697d18", k_strata_kernel_ui_form_problems_98cf43fe_u_k77697d18__nm_init) }

fn k_strata_kernel_ui_form_problems_98cf43fe_u_k7c7c466e__nm_init() -> Arc<String> {
return Arc::new(String::from(": only a select or radio has choices"));
}

pub fn k_strata_kernel_ui_form_problems_98cf43fe_u_k7c7c466e() -> Arc<String> { __nm_konst(5467950497537737055u64, "k_strata_kernel_ui_form_problems_98cf43fe_u_k7c7c466e", k_strata_kernel_ui_form_problems_98cf43fe_u_k7c7c466e__nm_init) }

fn k_strata_kernel_ui_form_problems_98cf43fe_u_ka27985f6__nm_init() -> Arc<String> {
return Arc::new(String::from(": the name is not a name"));
}

pub fn k_strata_kernel_ui_form_problems_98cf43fe_u_ka27985f6() -> Arc<String> { __nm_konst(15144735489845555729u64, "k_strata_kernel_ui_form_problems_98cf43fe_u_ka27985f6", k_strata_kernel_ui_form_problems_98cf43fe_u_ka27985f6__nm_init) }

fn k_strata_kernel_ui_form_problems_98cf43fe_u_ka9d46350__nm_init() -> Arc<String> {
return Arc::new(String::from("form "));
}

pub fn k_strata_kernel_ui_form_problems_98cf43fe_u_ka9d46350() -> Arc<String> { __nm_konst(17689874518866868667u64, "k_strata_kernel_ui_form_problems_98cf43fe_u_ka9d46350", k_strata_kernel_ui_form_problems_98cf43fe_u_ka9d46350__nm_init) }

fn k_strata_kernel_ui_form_problems_98cf43fe_u_kd0058cee__nm_init() -> Arc<String> {
return Arc::new(String::from(": its label "));
}

pub fn k_strata_kernel_ui_form_problems_98cf43fe_u_kd0058cee() -> Arc<String> { __nm_konst(2710128621674380482u64, "k_strata_kernel_ui_form_problems_98cf43fe_u_kd0058cee", k_strata_kernel_ui_form_problems_98cf43fe_u_kd0058cee__nm_init) }

fn k_strata_kernel_ui_form_problems_98cf43fe_u_kd3cda6ac__nm_init() -> Arc<String> {
return Arc::new(String::from(": is on "));
}

pub fn k_strata_kernel_ui_form_problems_98cf43fe_u_kd3cda6ac() -> Arc<String> { __nm_konst(17531909774360882987u64, "k_strata_kernel_ui_form_problems_98cf43fe_u_kd3cda6ac", k_strata_kernel_ui_form_problems_98cf43fe_u_kd3cda6ac__nm_init) }

fn k_strata_kernel_ui_form_problems_98cf43fe_u_kdd753782__nm_init() -> Arc<String> {
return Arc::new(String::from(", which is not a screen of the tenant"));
}

pub fn k_strata_kernel_ui_form_problems_98cf43fe_u_kdd753782() -> Arc<String> { __nm_konst(10987088232134870780u64, "k_strata_kernel_ui_form_problems_98cf43fe_u_kdd753782", k_strata_kernel_ui_form_problems_98cf43fe_u_kdd753782__nm_init) }

fn k_strata_kernel_ui_form_problems_98cf43fe_u_kec64cfb1__nm_init() -> Arc<String> {
return Arc::new(String::from(": invokes operation "));
}

pub fn k_strata_kernel_ui_form_problems_98cf43fe_u_kec64cfb1() -> Arc<String> { __nm_konst(13831803987778048107u64, "k_strata_kernel_ui_form_problems_98cf43fe_u_kec64cfb1", k_strata_kernel_ui_form_problems_98cf43fe_u_kec64cfb1__nm_init) }

pub fn k_strata_kernel_ui_forms_ec3a4667(mut a0: Tstrata_types_TenantSchema) -> Tstd_Map_194482bc {
let mut t_0: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_194482bc = Tstd_Map_194482bc::__nm_zero();
let mut t_2: Tstd_Map_194482bc = Tstd_Map_194482bc::__nm_zero();
let mut t_3: Tstd_Tuple2_8c469107 = Tstd_Tuple2_8c469107::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut v_7: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut v_8: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut v_10: Tstrata_types_UiAction = Tstrata_types_UiAction::__nm_zero();
let mut v_11: Tstrata_types_UiLiveBinding = Tstrata_types_UiLiveBinding::__nm_zero();
let mut v_12: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut v_13: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut r_14: Tstd_Map_194482bc = Tstd_Map_194482bc::__nm_zero();
t_0 = k_strata_kernel_ui_elements_69a404f6(a0);
t_1 = k_std_map_empty_465ad479();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.ui.forms");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
{ let __nm_s = t_3.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiElement::C0(__f0) => {
v_7 = __f0;
r_14 = t_2;
}
__nm_Tstrata_types_UiElement::C1(__f0) => {
v_8 = __f0;
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
r_14 = k_std_map_insert_bdf083fa_u(t_9, t_2, t_3.f_0, v_8);
}
__nm_Tstrata_types_UiElement::C2(__f0) => {
v_10 = __f0;
r_14 = t_2;
}
__nm_Tstrata_types_UiElement::C3(__f0) => {
v_11 = __f0;
r_14 = t_2;
}
__nm_Tstrata_types_UiElement::C4(__f0) => {
v_12 = __f0;
r_14 = t_2;
}
__nm_Tstrata_types_UiElement::C5(__f0) => {
v_13 = __f0;
r_14 = t_2;
}
_ => {
__nm_trap();
}
}
}
t_2 = r_14;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

pub fn k_strata_kernel_ui_is_name_a843a340(mut a0: Arc<String>) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Big = Big::default();
let mut t_7: u32 = 0u32;
let mut t_8: u8 = 0u8;
let mut t_9: u8 = 0u8;
let mut t_15: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut r_16: u8 = 0u8;
let mut r_17: u8 = 0u8;
let mut r_18: u8 = 0u8;
t_0 = Big::S(64i64);
t_1 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_2 = __nm_blt(t_0, t_1);
if (t_2) != 0 {
r_18 = 0u8;
} else {
t_3 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_4 = Big::S(0i64);
t_5 = __nm_beq(t_3, t_4);
if (t_5) != 0 {
r_17 = 0u8;
} else {
t_6 = Big::S(0i64);
t_7 = k_std_str_char_at_1cb2f1fd_u(a0.clone(), t_6);
t_8 = k_std_char_is_ascii_lower_bf9a6c9e(t_7);
t_9 = ((t_8) ^ (1u8));
if (t_9) != 0 {
r_16 = 0u8;
} else {
t_15 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_ui_is_name_a843a340_l_10(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_16 = k_std_str_all_chars_2cab6ee1_u(a0, t_15);
}
r_17 = r_16;
}
r_18 = r_17;
}
return r_18;
}

pub fn k_strata_kernel_ui_is_name_a843a340_l_10(mut a0: u32) -> u8 {
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut t_13: u8 = 0u8;
let mut t_14: u8 = 0u8;
t_11 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
t_12 = k_std_char_is_ascii_digit_17c11b4a(a0);
t_13 = (((a0) == (95u32)) as u8);
t_14 = ((t_12) | (t_13));
return ((t_11) | (t_14));
}

pub fn k_strata_kernel_ui_is_ui_change_cc0c8b0e(mut a0: Tstrata_types_SchemaChange) -> u8 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Arc<String> = Arc::new(String::new());
let mut v_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_3: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_5: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_6: Arc<String> = Arc::new(String::new());
let mut v_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_8: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_9: u8 = 0u8;
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_12: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_13: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut v_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_15: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_16: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_17: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_18: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_19: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_20: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_21: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_22: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_23: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_24: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_25: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_26: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_27: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_28: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_29: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_30: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_31: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_32: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_33: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_34: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_35: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_36: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_37: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_38: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_39: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_40: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_41: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_42: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_43: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_44: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_45: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_46: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_47: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_48: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_49: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_50: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_51: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_52: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_53: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_54: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_55: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_56: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_57: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_58: u8 = 0u8;
let mut v_59: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_60: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_61: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_62: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_63: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_64: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_65: Arc<String> = Arc::new(String::new());
let mut v_66: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_67: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_68: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_69: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_70: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_71: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_72: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_73: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_74: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_75: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_76: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_77: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_78: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_79: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_80: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_81: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_82: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_83: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_84: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_85: Arc<String> = Arc::new(String::new());
let mut v_86: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_87: Arc<String> = Arc::new(String::new());
let mut v_88: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_89: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_90: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_91: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_92: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_2 = __f0;
v_3 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_4 = __f0;
v_5 = __f1;
v_6 = __f2;
v_7 = __f3;
v_8 = __f4;
v_9 = __f5;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_10 = __f0;
v_11 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_12 = __f0;
v_13 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_14 = __f0;
v_15 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_16 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_17 = __f0;
v_18 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_19 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_20 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_21 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_22 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_23 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_24 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_25 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_26 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_27 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_28 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_29 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_30 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_31 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_32 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_33 = __f0;
v_34 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_35 = __f0;
v_36 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_37 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_38 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_39 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_40 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_41 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_42 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_43 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_44 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_45 = __f0;
v_46 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_47 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_48 = __f0;
v_49 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_50 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_51 = __f0;
v_52 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_53 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_54 = __f0;
v_55 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_56 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_57 = __f0;
v_58 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_59 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_60 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_61 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_62 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_63 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_64 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_65 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_66 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_67 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_68 = __f0;
v_69 = __f1;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_70 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_71 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_72 = __f0;
v_73 = __f1;
v_74 = __f2;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_75 = __f0;
v_76 = __f1;
v_77 = __f2;
v_78 = __f3;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_79 = __f0;
v_80 = __f1;
v_81 = __f2;
v_82 = __f3;
v_83 = __f4;
v_84 = __f5;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_85 = __f0;
v_86 = __f1;
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_87 = __f0;
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_88 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_89 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_90 = __f0;
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_91 = __f0;
r_92 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_92;
}

pub fn k_strata_kernel_ui_line_problem_49f582c0_u(mut a0: Arc<String>, mut a1: u8) -> Tstd_Option_ac72a09a {
let mut t_0: u8 = 0u8;
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_9: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut t_10: u8 = 0u8;
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut r_14: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_15: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_16: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = ((a1) ^ (1u8));
t_1 = k_std_str_trim_f3b21b62(a0.clone());
t_2 = __nm_bofu(((__nm_sblen(&*{t_1})) as u128));
t_3 = Big::S(0i64);
t_4 = __nm_beq(t_2, t_3);
t_5 = ((t_0) & (t_4));
if (t_5) != 0 {
r_16 = k_strata_kernel_ui_line_problem_49f582c0_u_k3ffc1d65();
} else {
t_9 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_ui_line_problem_49f582c0_u_l_6(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
t_10 = k_std_str_any_chars_0109a723_u(a0.clone(), t_9);
if (t_10) != 0 {
r_15 = k_strata_kernel_ui_line_problem_49f582c0_u_k5816592d();
} else {
t_11 = k_strata_kernel_ui_MAX_TEXT_d209a6bf(0u8);
t_12 = __nm_bofu(((__nm_sblen(&*{a0})) as u128));
t_13 = __nm_blt(t_11, t_12);
if (t_13) != 0 {
r_14 = k_strata_kernel_ui_line_problem_49f582c0_u_k82b0415d();
} else {
r_14 = k_strata_kernel_ui_line_problem_49f582c0_u_k3fda256d();
}
r_15 = r_14;
}
r_16 = r_15;
}
return r_16;
}

fn k_strata_kernel_ui_line_problem_49f582c0_u_k3fda256d__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_ui_line_problem_49f582c0_u_k3fda256d() -> Tstd_Option_ac72a09a { __nm_konst(9237338099673157516u64, "k_strata_kernel_ui_line_problem_49f582c0_u_k3fda256d", k_strata_kernel_ui_line_problem_49f582c0_u_k3fda256d__nm_init) }

fn k_strata_kernel_ui_line_problem_49f582c0_u_k3ffc1d65__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::new(String::from("is empty")))) };
}

pub fn k_strata_kernel_ui_line_problem_49f582c0_u_k3ffc1d65() -> Tstd_Option_ac72a09a { __nm_konst(2860045246195736376u64, "k_strata_kernel_ui_line_problem_49f582c0_u_k3ffc1d65", k_strata_kernel_ui_line_problem_49f582c0_u_k3ffc1d65__nm_init) }

fn k_strata_kernel_ui_line_problem_49f582c0_u_k5816592d__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::new(String::from("has a line break")))) };
}

pub fn k_strata_kernel_ui_line_problem_49f582c0_u_k5816592d() -> Tstd_Option_ac72a09a { __nm_konst(1274339168966548773u64, "k_strata_kernel_ui_line_problem_49f582c0_u_k5816592d", k_strata_kernel_ui_line_problem_49f582c0_u_k5816592d__nm_init) }

fn k_strata_kernel_ui_line_problem_49f582c0_u_k82b0415d__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::new(String::from("is longer than 200 bytes")))) };
}

pub fn k_strata_kernel_ui_line_problem_49f582c0_u_k82b0415d() -> Tstd_Option_ac72a09a { __nm_konst(13803930160116907389u64, "k_strata_kernel_ui_line_problem_49f582c0_u_k82b0415d", k_strata_kernel_ui_line_problem_49f582c0_u_k82b0415d__nm_init) }

pub fn k_strata_kernel_ui_line_problem_49f582c0_u_l_6(mut a0: u32) -> u8 {
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
t_7 = (((a0) == (13u32)) as u8);
t_8 = (((a0) == (10u32)) as u8);
return ((t_7) | (t_8));
}

pub fn k_strata_kernel_ui_live_problems_e534179e_u(mut a0: Arc<String>, mut a1: Tstrata_types_UiLiveBinding, mut a2: Tstd_Map_2c3f6fe4, mut a3: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut x_1: Arc<String> = Arc::new(String::new());
let mut x_2: Arc<String> = Arc::new(String::new());
let mut x_3: Tstrata_types_UiLiveEvent = Tstrata_types_UiLiveEvent::__nm_zero();
let mut x_4: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_5: u8 = 0u8;
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut r_14: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_15: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: u64 = 0u64;
let mut t_19: u64 = 0u64;
let mut t_23: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_24: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_25: u8 = 0u8;
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut r_32: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_33: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut t_36: u8 = 0u8;
let mut t_37: u8 = 0u8;
let mut t_38: u8 = 0u8;
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut r_41: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_42: Big = Big::default();
let mut t_43: Big = Big::default();
let mut t_44: u8 = 0u8;
let mut t_45: u8 = 0u8;
let mut t_46: u8 = 0u8;
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut r_49: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_50: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_ui_live_problems_e534179e_u_k3bbc5398();
x_1 = __nm_cat(t_0, &*{a0});
x_2 = a1.f_0;
x_3 = a1.f_1;
x_4 = a1.f_2;
x_5 = a1.f_3;
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_7 = k_std_map_has_c9e11118_u(t_6, a2, x_2.clone());
t_8 = ((t_7) ^ (1u8));
if (t_8) != 0 {
t_9 = k_strata_kernel_ui_live_problems_e534179e_u_kee0f7d17();
t_10 = __nm_cat(x_1.clone(), &*{t_9});
t_11 = __nm_cat(t_10, &*{x_2});
t_12 = k_strata_kernel_ui_live_problems_e534179e_u_k46b7396e();
t_13 = __nm_cat(t_11, &*{t_12});
r_14 = { let mut __t = a3; let __v = t_13; __nm_push("strata.kernel.ui.live_problems", &mut __t, __v); __t };
} else {
r_14 = a3;
}
x_15 = r_14;
{ let __nm_s = x_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiLiveEvent::C0 => {
t_16 = x_15;
t_18 = 0u64;
t_19 = (x_4.len() as u64);
'l_L_20: loop {
__nm_tick("strata.kernel.ui.live_problems");
if ((((t_18) >= (t_19)) as u8)) != 0 {
break 'l_L_20;
} else {
}
t_17 = x_4[__nm_ix(t_18)].clone();
t_23 = { let __c0 = t_17.clone(); (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_ui_live_problems_e534179e_u_l_21(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_24 = k_strata_kernel_ui_NOTICE_KINDS_269dba88(0u8);
t_25 = k_std_array_any_2cbde623_u(t_23, t_24);
if (t_25) != 0 {
r_32 = t_16;
} else {
t_26 = k_strata_kernel_ui_live_problems_e534179e_u_k28843ba7();
t_27 = __nm_cat(x_1.clone(), &*{t_26});
t_28 = k_strata_kernel_debug_str_366768f8(t_17);
t_29 = __nm_cat(t_27, &*{t_28});
t_30 = k_strata_kernel_ui_live_problems_e534179e_u_k8fb252d0();
t_31 = __nm_cat(t_29, &*{t_30});
r_32 = { let mut __t = t_16; let __v = t_31; __nm_push("strata.kernel.ui.live_problems", &mut __t, __v); __t };
}
t_16 = r_32;
t_18 = (t_18).wrapping_add(1u64);
}
x_33 = t_16;
t_34 = __nm_bofu(((({x_4}.len() as u64)) as u128));
t_35 = Big::S(0i64);
t_36 = __nm_beq(t_34, t_35);
t_37 = ((x_5) ^ (1u8));
t_38 = ((t_36) & (t_37));
if (t_38) != 0 {
t_39 = k_strata_kernel_ui_live_problems_e534179e_u_k3dfdfde7();
t_40 = __nm_cat(x_1, &*{t_39});
r_41 = { let mut __t = x_33; let __v = t_40; __nm_push("strata.kernel.ui.live_problems", &mut __t, __v); __t };
} else {
r_41 = x_33;
}
r_50 = r_41;
}
__nm_Tstrata_types_UiLiveEvent::C1 => {
t_42 = __nm_bofu(((({x_4}.len() as u64)) as u128));
t_43 = Big::S(0i64);
t_44 = __nm_beq(t_42, t_43);
t_45 = ((t_44) ^ (1u8));
t_46 = ((t_45) | (x_5));
if (t_46) != 0 {
t_47 = k_strata_kernel_ui_live_problems_e534179e_u_k05d40f8a();
t_48 = __nm_cat(x_1, &*{t_47});
r_49 = { let mut __t = x_15; let __v = t_48; __nm_push("strata.kernel.ui.live_problems", &mut __t, __v); __t };
} else {
r_49 = x_15;
}
r_50 = r_49;
}
_ => {
__nm_trap();
}
}
}
return r_50;
}

fn k_strata_kernel_ui_live_problems_e534179e_u_k05d40f8a__nm_init() -> Arc<String> {
return Arc::new(String::from(": the end of a session is no notice, and names no notice kind or object"));
}

pub fn k_strata_kernel_ui_live_problems_e534179e_u_k05d40f8a() -> Arc<String> { __nm_konst(716364994367076563u64, "k_strata_kernel_ui_live_problems_e534179e_u_k05d40f8a", k_strata_kernel_ui_live_problems_e534179e_u_k05d40f8a__nm_init) }

fn k_strata_kernel_ui_live_problems_e534179e_u_k28843ba7__nm_init() -> Arc<String> {
return Arc::new(String::from(": listens to the notice kind "));
}

pub fn k_strata_kernel_ui_live_problems_e534179e_u_k28843ba7() -> Arc<String> { __nm_konst(16870402344441660373u64, "k_strata_kernel_ui_live_problems_e534179e_u_k28843ba7", k_strata_kernel_ui_live_problems_e534179e_u_k28843ba7__nm_init) }

fn k_strata_kernel_ui_live_problems_e534179e_u_k3bbc5398__nm_init() -> Arc<String> {
return Arc::new(String::from("live binding "));
}

pub fn k_strata_kernel_ui_live_problems_e534179e_u_k3bbc5398() -> Arc<String> { __nm_konst(11358508590413359056u64, "k_strata_kernel_ui_live_problems_e534179e_u_k3bbc5398", k_strata_kernel_ui_live_problems_e534179e_u_k3bbc5398__nm_init) }

fn k_strata_kernel_ui_live_problems_e534179e_u_k3dfdfde7__nm_init() -> Arc<String> {
return Arc::new(String::from(": listens to no notice"));
}

pub fn k_strata_kernel_ui_live_problems_e534179e_u_k3dfdfde7() -> Arc<String> { __nm_konst(13926469578594667591u64, "k_strata_kernel_ui_live_problems_e534179e_u_k3dfdfde7", k_strata_kernel_ui_live_problems_e534179e_u_k3dfdfde7__nm_init) }

fn k_strata_kernel_ui_live_problems_e534179e_u_k46b7396e__nm_init() -> Arc<String> {
return Arc::new(String::from(", which is not a screen of the tenant"));
}

pub fn k_strata_kernel_ui_live_problems_e534179e_u_k46b7396e() -> Arc<String> { __nm_konst(5877091109176204315u64, "k_strata_kernel_ui_live_problems_e534179e_u_k46b7396e", k_strata_kernel_ui_live_problems_e534179e_u_k46b7396e__nm_init) }

fn k_strata_kernel_ui_live_problems_e534179e_u_k8fb252d0__nm_init() -> Arc<String> {
return Arc::new(String::from(", which the live protocol does not have"));
}

pub fn k_strata_kernel_ui_live_problems_e534179e_u_k8fb252d0() -> Arc<String> { __nm_konst(17223470080579815047u64, "k_strata_kernel_ui_live_problems_e534179e_u_k8fb252d0", k_strata_kernel_ui_live_problems_e534179e_u_k8fb252d0__nm_init) }

fn k_strata_kernel_ui_live_problems_e534179e_u_kee0f7d17__nm_init() -> Arc<String> {
return Arc::new(String::from(": is on "));
}

pub fn k_strata_kernel_ui_live_problems_e534179e_u_kee0f7d17() -> Arc<String> { __nm_konst(17757115766127508458u64, "k_strata_kernel_ui_live_problems_e534179e_u_kee0f7d17", k_strata_kernel_ui_live_problems_e534179e_u_kee0f7d17__nm_init) }

pub fn k_strata_kernel_ui_live_problems_e534179e_u_l_21(mut cp_22: Arc<String>, mut a0: Arc<String>) -> u8 {
return __nm_seq(&*{a0}, &*{cp_22});
}

pub fn k_strata_kernel_ui_message_problems_3e8749d8_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>, mut a2: Tstrata_types_UiErrorMessage, mut a3: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut x_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut r_8: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_9: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_10: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut t_15: Tstd_Option_1fb2d2eb = Tstd_Option_1fb2d2eb::__nm_zero();
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut v_21: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_22: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut v_28: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut v_29: Tstrata_types_UiAction = Tstrata_types_UiAction::__nm_zero();
let mut v_30: Tstrata_types_UiLiveBinding = Tstrata_types_UiLiveBinding::__nm_zero();
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut v_36: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut v_42: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut r_48: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_49: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_50: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_ui_message_problems_3e8749d8_u_k3b4b62ff();
x_1 = __nm_cat(t_0, &*{a1});
t_2 = k_std_str_trim_f3b21b62(a2.f_2);
t_3 = __nm_bofu(((__nm_sblen(&*{t_2})) as u128));
t_4 = Big::S(0i64);
t_5 = __nm_beq(t_3, t_4);
if (t_5) != 0 {
t_6 = k_strata_kernel_ui_message_problems_3e8749d8_u_k574fa83b();
t_7 = __nm_cat(x_1.clone(), &*{t_6});
r_8 = { let mut __t = a3; let __v = t_7; __nm_push("strata.kernel.ui.message_problems", &mut __t, __v); __t };
} else {
r_8 = a3;
}
x_9 = r_8;
t_10 = x_9;
t_12 = 0u64;
t_13 = (a2.f_5.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.ui.message_problems");
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = a2.f_5[__nm_ix(t_12)].clone();
t_15 = k_strata_kernel_ui_element_745b5b04_u(a0.clone(), t_11.clone());
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1fb2d2eb::C0 => {
t_16 = k_strata_kernel_ui_message_problems_3e8749d8_u_k63f47962();
t_17 = __nm_cat(x_1.clone(), &*{t_16});
t_18 = __nm_cat(t_17, &*{t_11});
t_19 = k_strata_kernel_ui_message_problems_3e8749d8_u_k0a465d85();
t_20 = __nm_cat(t_18, &*{t_19});
r_49 = { let mut __t = t_10; let __v = t_20; __nm_push("strata.kernel.ui.message_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_1fb2d2eb::C1(__f0) => {
v_21 = __f0;
{ let __nm_s = v_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiElement::C0(__f0) => {
v_22 = __f0;
t_23 = k_strata_kernel_ui_message_problems_3e8749d8_u_k63f47962();
t_24 = __nm_cat(x_1.clone(), &*{t_23});
t_25 = __nm_cat(t_24, &*{t_11});
t_26 = k_strata_kernel_ui_message_problems_3e8749d8_u_k0a465d85();
t_27 = __nm_cat(t_25, &*{t_26});
r_48 = { let mut __t = t_10; let __v = t_27; __nm_push("strata.kernel.ui.message_problems", &mut __t, __v); __t };
}
__nm_Tstrata_types_UiElement::C1(__f0) => {
v_28 = __f0;
r_48 = t_10;
}
__nm_Tstrata_types_UiElement::C2(__f0) => {
v_29 = __f0;
r_48 = t_10;
}
__nm_Tstrata_types_UiElement::C3(__f0) => {
v_30 = __f0;
t_31 = k_strata_kernel_ui_message_problems_3e8749d8_u_k63f47962();
t_32 = __nm_cat(x_1.clone(), &*{t_31});
t_33 = __nm_cat(t_32, &*{t_11});
t_34 = k_strata_kernel_ui_message_problems_3e8749d8_u_k0a465d85();
t_35 = __nm_cat(t_33, &*{t_34});
r_48 = { let mut __t = t_10; let __v = t_35; __nm_push("strata.kernel.ui.message_problems", &mut __t, __v); __t };
}
__nm_Tstrata_types_UiElement::C4(__f0) => {
v_36 = __f0;
t_37 = k_strata_kernel_ui_message_problems_3e8749d8_u_k63f47962();
t_38 = __nm_cat(x_1.clone(), &*{t_37});
t_39 = __nm_cat(t_38, &*{t_11});
t_40 = k_strata_kernel_ui_message_problems_3e8749d8_u_k0a465d85();
t_41 = __nm_cat(t_39, &*{t_40});
r_48 = { let mut __t = t_10; let __v = t_41; __nm_push("strata.kernel.ui.message_problems", &mut __t, __v); __t };
}
__nm_Tstrata_types_UiElement::C5(__f0) => {
v_42 = __f0;
t_43 = k_strata_kernel_ui_message_problems_3e8749d8_u_k63f47962();
t_44 = __nm_cat(x_1.clone(), &*{t_43});
t_45 = __nm_cat(t_44, &*{t_11});
t_46 = k_strata_kernel_ui_message_problems_3e8749d8_u_k0a465d85();
t_47 = __nm_cat(t_45, &*{t_46});
r_48 = { let mut __t = t_10; let __v = t_47; __nm_push("strata.kernel.ui.message_problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_49 = r_48;
}
_ => {
__nm_trap();
}
}
}
t_10 = r_49;
t_12 = (t_12).wrapping_add(1u64);
}
x_50 = t_10;
return x_50;
}

fn k_strata_kernel_ui_message_problems_3e8749d8_u_k0a465d85__nm_init() -> Arc<String> {
return Arc::new(String::from(", which is not a form or an action of the tenant"));
}

pub fn k_strata_kernel_ui_message_problems_3e8749d8_u_k0a465d85() -> Arc<String> { __nm_konst(7616570774667890672u64, "k_strata_kernel_ui_message_problems_3e8749d8_u_k0a465d85", k_strata_kernel_ui_message_problems_3e8749d8_u_k0a465d85__nm_init) }

fn k_strata_kernel_ui_message_problems_3e8749d8_u_k3b4b62ff__nm_init() -> Arc<String> {
return Arc::new(String::from("error message "));
}

pub fn k_strata_kernel_ui_message_problems_3e8749d8_u_k3b4b62ff() -> Arc<String> { __nm_konst(5836281188615419074u64, "k_strata_kernel_ui_message_problems_3e8749d8_u_k3b4b62ff", k_strata_kernel_ui_message_problems_3e8749d8_u_k3b4b62ff__nm_init) }

fn k_strata_kernel_ui_message_problems_3e8749d8_u_k574fa83b__nm_init() -> Arc<String> {
return Arc::new(String::from(": has no text"));
}

pub fn k_strata_kernel_ui_message_problems_3e8749d8_u_k574fa83b() -> Arc<String> { __nm_konst(4679355709524973394u64, "k_strata_kernel_ui_message_problems_3e8749d8_u_k574fa83b", k_strata_kernel_ui_message_problems_3e8749d8_u_k574fa83b__nm_init) }

fn k_strata_kernel_ui_message_problems_3e8749d8_u_k63f47962__nm_init() -> Arc<String> {
return Arc::new(String::from(": applies to "));
}

pub fn k_strata_kernel_ui_message_problems_3e8749d8_u_k63f47962() -> Arc<String> { __nm_konst(9597947339602969256u64, "k_strata_kernel_ui_message_problems_3e8749d8_u_k63f47962", k_strata_kernel_ui_message_problems_3e8749d8_u_k63f47962__nm_init) }

pub fn k_strata_kernel_ui_operation_inputs_b2700ed8_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>) -> Tstd_Option_c8e7db2b {
let mut v_0: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>);
let mut t_2: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_3: Tstd_Option_113152d7 = Tstd_Option_113152d7::__nm_zero();
let mut v_4: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_7: Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_TenantOperationInput| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Arc<String>>);
let mut t_8: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut t_12: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_13: Tstd_Option_c8e7db2b = Tstd_Option_c8e7db2b::__nm_zero();
let mut r_14: Tstd_Option_c8e7db2b = Tstd_Option_c8e7db2b::__nm_zero();
{ let __nm_s = a0.f_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3723395b::C0 => {
r_14 = k_strata_kernel_ui_operation_inputs_b2700ed8_u_k07a148ee();
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
t_2 = Tstrata_types_TenantOperationId { f_0: a1 };
t_3 = k_std_map_get_086d788b_u(t_1, v_0, t_2);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_113152d7::C0 => {
r_13 = k_strata_kernel_ui_operation_inputs_b2700ed8_u_k07a148ee();
}
__nm_Tstd_Option_113152d7::C1(__f0) => {
v_4 = __f0;
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_7 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationInput| -> Arc<String> { k_strata_kernel_ui_operation_inputs_b2700ed8_u_l_6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Arc<String>>) };
t_8 = Arc::new(Vec::<Arc<String>>::new());
t_9 = 0u64;
t_10 = (v_4.f_2.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.ui.operation_inputs");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
{ let __v = (&*(t_7.clone()))(v_4.f_2[__nm_ix(t_9)].clone()); __nm_push("strata.kernel.ui.operation_inputs", &mut t_8, __v); }
t_9 = (t_9).wrapping_add(1u64);
}
t_12 = k_std_set_of_array_7ceb5b19_u(t_5, t_8);
r_13 = Tstd_Option_c8e7db2b { v: Arc::new(__nm_Tstd_Option_c8e7db2b::C1(t_12)) };
}
_ => {
__nm_trap();
}
}
}
r_14 = r_13;
}
_ => {
__nm_trap();
}
}
}
return r_14;
}

fn k_strata_kernel_ui_operation_inputs_b2700ed8_u_k07a148ee__nm_init() -> Tstd_Option_c8e7db2b {
return Tstd_Option_c8e7db2b { v: Arc::new(__nm_Tstd_Option_c8e7db2b::C0) };
}

pub fn k_strata_kernel_ui_operation_inputs_b2700ed8_u_k07a148ee() -> Tstd_Option_c8e7db2b { __nm_konst(4269681168285883940u64, "k_strata_kernel_ui_operation_inputs_b2700ed8_u_k07a148ee", k_strata_kernel_ui_operation_inputs_b2700ed8_u_k07a148ee__nm_init) }

pub fn k_strata_kernel_ui_operation_inputs_b2700ed8_u_l_6(mut a0: Tstrata_types_TenantOperationInput) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_kernel_ui_outcome_problems_6479cc65_u(mut a0: Arc<String>, mut a1: Tstrata_types_UiOutcome, mut a2: Tstd_Map_2c3f6fe4, mut a3: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut v_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut r_9: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_10: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_11: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_12: Arc<String> = Arc::new(String::new());
let mut t_13: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut r_18: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_19: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_20: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
{ let __nm_s = a1.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_10 = a3;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_std_map_has_c9e11118_u(t_1, a2, v_0.clone());
t_3 = ((t_2) ^ (1u8));
if (t_3) != 0 {
t_4 = k_strata_kernel_ui_outcome_problems_6479cc65_u_kef61076b();
t_5 = __nm_cat(a0.clone(), &*{t_4});
t_6 = __nm_cat(t_5, &*{v_0});
t_7 = k_strata_kernel_ui_outcome_problems_6479cc65_u_k3c4b61be();
t_8 = __nm_cat(t_6, &*{t_7});
r_9 = { let mut __t = a3; let __v = t_8; __nm_push("strata.kernel.ui.outcome_problems", &mut __t, __v); __t };
} else {
r_9 = a3;
}
r_10 = r_9;
}
_ => {
__nm_trap();
}
}
}
x_11 = r_10;
{ let __nm_s = a1.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_19 = x_11;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_12 = __f0;
t_13 = k_strata_kernel_ui_line_problem_49f582c0_u(v_12, 0u8);
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_18 = x_11;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_14 = __f0;
t_15 = k_strata_kernel_ui_outcome_problems_6479cc65_u_kcc7ed32d();
t_16 = __nm_cat(a0, &*{t_15});
t_17 = __nm_cat(t_16, &*{v_14});
r_18 = { let mut __t = x_11; let __v = t_17; __nm_push("strata.kernel.ui.outcome_problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_19 = r_18;
}
_ => {
__nm_trap();
}
}
}
x_20 = r_19;
return x_20;
}

fn k_strata_kernel_ui_outcome_problems_6479cc65_u_k3c4b61be__nm_init() -> Arc<String> {
return Arc::new(String::from(", which is not a screen of the tenant"));
}

pub fn k_strata_kernel_ui_outcome_problems_6479cc65_u_k3c4b61be() -> Arc<String> { __nm_konst(8881475867862835880u64, "k_strata_kernel_ui_outcome_problems_6479cc65_u_k3c4b61be", k_strata_kernel_ui_outcome_problems_6479cc65_u_k3c4b61be__nm_init) }

fn k_strata_kernel_ui_outcome_problems_6479cc65_u_kcc7ed32d__nm_init() -> Arc<String> {
return Arc::new(String::from(": its message after success "));
}

pub fn k_strata_kernel_ui_outcome_problems_6479cc65_u_kcc7ed32d() -> Arc<String> { __nm_konst(12655394077568992397u64, "k_strata_kernel_ui_outcome_problems_6479cc65_u_kcc7ed32d", k_strata_kernel_ui_outcome_problems_6479cc65_u_kcc7ed32d__nm_init) }

fn k_strata_kernel_ui_outcome_problems_6479cc65_u_kef61076b__nm_init() -> Arc<String> {
return Arc::new(String::from(": navigates to "));
}

pub fn k_strata_kernel_ui_outcome_problems_6479cc65_u_kef61076b() -> Arc<String> { __nm_konst(3035569002478821894u64, "k_strata_kernel_ui_outcome_problems_6479cc65_u_kef61076b", k_strata_kernel_ui_outcome_problems_6479cc65_u_kef61076b__nm_init) }

pub fn k_strata_kernel_ui_person_fields_d26a789e(mut a0: Tstrata_types_TenantSchema) -> Tstd_Map_b1363a86 {
let mut t_0: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_b1363a86 = Tstd_Map_b1363a86::__nm_zero();
let mut t_2: Tstd_Map_b1363a86 = Tstd_Map_b1363a86::__nm_zero();
let mut t_3: Tstd_Tuple2_8c469107 = Tstd_Tuple2_8c469107::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut v_7: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut v_8: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut v_9: Tstrata_types_UiAction = Tstrata_types_UiAction::__nm_zero();
let mut v_10: Tstrata_types_UiLiveBinding = Tstrata_types_UiLiveBinding::__nm_zero();
let mut v_11: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut v_12: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut t_13: Arc<Vec<Tstd_Tuple2_36398dd8>> = Arc::new(Vec::new());
let mut t_14: Tstd_Map_b1363a86 = Tstd_Map_b1363a86::__nm_zero();
let mut t_15: Tstd_Tuple2_36398dd8 = Tstd_Tuple2_36398dd8::__nm_zero();
let mut t_16: u64 = 0u64;
let mut t_17: u64 = 0u64;
let mut t_19: Tstrata_types_UiDisplayType = Tstrata_types_UiDisplayType::__nm_zero();
let mut t_20: Tstrata_types_UiDisplayType = Tstrata_types_UiDisplayType::__nm_zero();
let mut t_21: u8 = 0u8;
let mut t_22: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_23: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut x_24: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_25: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut x_26: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_27: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut r_28: Tstd_Map_b1363a86 = Tstd_Map_b1363a86::__nm_zero();
let mut r_29: Tstd_Map_b1363a86 = Tstd_Map_b1363a86::__nm_zero();
t_0 = k_strata_kernel_ui_elements_69a404f6(a0);
t_1 = k_std_map_empty_6bcee23c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.ui.person_fields");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
{ let __nm_s = t_3.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiElement::C0(__f0) => {
v_7 = __f0;
r_29 = t_2;
}
__nm_Tstrata_types_UiElement::C1(__f0) => {
v_8 = __f0;
r_29 = t_2;
}
__nm_Tstrata_types_UiElement::C2(__f0) => {
v_9 = __f0;
r_29 = t_2;
}
__nm_Tstrata_types_UiElement::C3(__f0) => {
v_10 = __f0;
r_29 = t_2;
}
__nm_Tstrata_types_UiElement::C4(__f0) => {
v_11 = __f0;
r_29 = t_2;
}
__nm_Tstrata_types_UiElement::C5(__f0) => {
v_12 = __f0;
t_13 = k_std_map_entries_00560616(v_12.f_2);
t_14 = t_2;
t_16 = 0u64;
t_17 = (t_13.len() as u64);
'l_L_18: loop {
__nm_tick("strata.kernel.ui.person_fields");
if ((((t_16) >= (t_17)) as u8)) != 0 {
break 'l_L_18;
} else {
}
t_15 = t_13[__nm_ix(t_16)].clone();
t_19 = t_15.f_1.f_0;
t_20 = k_strata_kernel_ui_person_fields_d26a789e_kcecfacc9();
t_21 = k_strata_types_UiDisplayType_eq_a402c3a0_u(t_19, t_20);
if (t_21) != 0 {
t_22 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_23 = k_std_set_empty_2e508217();
x_24 = k_std_map_get_or_34316e41_u(t_22, t_14.clone(), v_12.f_0.clone(), t_23);
t_25 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
x_26 = k_std_set_insert_7629e770_u(t_25, x_24, t_15.f_0);
t_27 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
r_28 = k_std_map_insert_85145a77_u(t_27, t_14, v_12.f_0.clone(), x_26);
} else {
r_28 = t_14;
}
t_14 = r_28;
t_16 = (t_16).wrapping_add(1u64);
}
r_29 = t_14;
}
_ => {
__nm_trap();
}
}
}
t_2 = r_29;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

fn k_strata_kernel_ui_person_fields_d26a789e_kcecfacc9__nm_init() -> Tstrata_types_UiDisplayType {
return Tstrata_types_UiDisplayType { v: Arc::new(__nm_Tstrata_types_UiDisplayType::C12) };
}

pub fn k_strata_kernel_ui_person_fields_d26a789e_kcecfacc9() -> Tstrata_types_UiDisplayType { __nm_konst(10744476694280895886u64, "k_strata_kernel_ui_person_fields_d26a789e_kcecfacc9", k_strata_kernel_ui_person_fields_d26a789e_kcecfacc9__nm_init) }

pub fn k_strata_kernel_ui_presentation_of_79e1ccba(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Option_15e9a4e0> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Tstd_Option_15e9a4e0 { k_strata_kernel_ui_presentation_of_79e1ccba_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Option_15e9a4e0>) };
}

fn k_strata_kernel_ui_presentation_of_79e1ccba_ke91208ce__nm_init() -> Tstd_Option_15e9a4e0 {
return Tstd_Option_15e9a4e0 { v: Arc::new(__nm_Tstd_Option_15e9a4e0::C0) };
}

pub fn k_strata_kernel_ui_presentation_of_79e1ccba_ke91208ce() -> Tstd_Option_15e9a4e0 { __nm_konst(15235696479699131984u64, "k_strata_kernel_ui_presentation_of_79e1ccba_ke91208ce", k_strata_kernel_ui_presentation_of_79e1ccba_ke91208ce__nm_init) }

pub fn k_strata_kernel_ui_presentation_of_79e1ccba_l_0(mut cp_1: Tstrata_types_TenantSchema, mut a0: Tstrata_types_ObjectTypeId) -> Tstd_Option_15e9a4e0 {
let mut t_2: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
let mut t_3: Tstd_Option_15e9a4e0 = Tstd_Option_15e9a4e0::__nm_zero();
let mut t_4: Tstd_Option_15e9a4e0 = Tstd_Option_15e9a4e0::__nm_zero();
let mut t_5: Tstd_Tuple2_8c469107 = Tstd_Tuple2_8c469107::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut v_9: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut v_10: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut v_11: Tstrata_types_UiAction = Tstrata_types_UiAction::__nm_zero();
let mut v_12: Tstrata_types_UiLiveBinding = Tstrata_types_UiLiveBinding::__nm_zero();
let mut v_13: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut v_14: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut t_15: u8 = 0u8;
let mut r_16: Tstd_Option_15e9a4e0 = Tstd_Option_15e9a4e0::__nm_zero();
let mut r_17: Tstd_Option_15e9a4e0 = Tstd_Option_15e9a4e0::__nm_zero();
let mut v_18: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut r_19: Tstd_Option_15e9a4e0 = Tstd_Option_15e9a4e0::__nm_zero();
t_2 = k_strata_kernel_ui_elements_69a404f6(cp_1);
t_3 = k_strata_kernel_ui_presentation_of_79e1ccba_ke91208ce();
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.ui.presentation_of");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_2[__nm_ix(t_6)].clone();
{ let __nm_s = t_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_15e9a4e0::C0 => {
{ let __nm_s = t_5.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiElement::C0(__f0) => {
v_9 = __f0;
r_17 = k_strata_kernel_ui_presentation_of_79e1ccba_ke91208ce();
}
__nm_Tstrata_types_UiElement::C1(__f0) => {
v_10 = __f0;
r_17 = k_strata_kernel_ui_presentation_of_79e1ccba_ke91208ce();
}
__nm_Tstrata_types_UiElement::C2(__f0) => {
v_11 = __f0;
r_17 = k_strata_kernel_ui_presentation_of_79e1ccba_ke91208ce();
}
__nm_Tstrata_types_UiElement::C3(__f0) => {
v_12 = __f0;
r_17 = k_strata_kernel_ui_presentation_of_79e1ccba_ke91208ce();
}
__nm_Tstrata_types_UiElement::C4(__f0) => {
v_13 = __f0;
r_17 = k_strata_kernel_ui_presentation_of_79e1ccba_ke91208ce();
}
__nm_Tstrata_types_UiElement::C5(__f0) => {
v_14 = __f0;
t_15 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_14.f_0.clone(), a0.clone());
if (t_15) != 0 {
r_16 = Tstd_Option_15e9a4e0 { v: Arc::new(__nm_Tstd_Option_15e9a4e0::C1(v_14)) };
} else {
r_16 = k_strata_kernel_ui_presentation_of_79e1ccba_ke91208ce();
}
r_17 = r_16;
}
_ => {
__nm_trap();
}
}
}
r_19 = r_17;
}
__nm_Tstd_Option_15e9a4e0::C1(__f0) => {
v_18 = __f0.clone();
r_19 = t_4;
}
_ => {
__nm_trap();
}
}
}
t_4 = r_19;
t_6 = (t_6).wrapping_add(1u64);
}
return t_4;
}

pub fn k_strata_kernel_ui_presentation_of_79e1ccba_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId) -> Tstd_Option_15e9a4e0 {
let mut t_0: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
let mut t_1: Tstd_Option_15e9a4e0 = Tstd_Option_15e9a4e0::__nm_zero();
let mut t_2: Tstd_Option_15e9a4e0 = Tstd_Option_15e9a4e0::__nm_zero();
let mut t_3: Tstd_Tuple2_8c469107 = Tstd_Tuple2_8c469107::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut v_7: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut v_8: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut v_9: Tstrata_types_UiAction = Tstrata_types_UiAction::__nm_zero();
let mut v_10: Tstrata_types_UiLiveBinding = Tstrata_types_UiLiveBinding::__nm_zero();
let mut v_11: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut v_12: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut t_13: u8 = 0u8;
let mut r_14: Tstd_Option_15e9a4e0 = Tstd_Option_15e9a4e0::__nm_zero();
let mut r_15: Tstd_Option_15e9a4e0 = Tstd_Option_15e9a4e0::__nm_zero();
let mut v_16: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut r_17: Tstd_Option_15e9a4e0 = Tstd_Option_15e9a4e0::__nm_zero();
t_0 = k_strata_kernel_ui_elements_69a404f6(a0);
t_1 = k_strata_kernel_ui_presentation_of_79e1ccba_u_k244d1dd8();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.ui.presentation_of");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
{ let __nm_s = t_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_15e9a4e0::C0 => {
{ let __nm_s = t_3.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiElement::C0(__f0) => {
v_7 = __f0;
r_15 = k_strata_kernel_ui_presentation_of_79e1ccba_u_k244d1dd8();
}
__nm_Tstrata_types_UiElement::C1(__f0) => {
v_8 = __f0;
r_15 = k_strata_kernel_ui_presentation_of_79e1ccba_u_k244d1dd8();
}
__nm_Tstrata_types_UiElement::C2(__f0) => {
v_9 = __f0;
r_15 = k_strata_kernel_ui_presentation_of_79e1ccba_u_k244d1dd8();
}
__nm_Tstrata_types_UiElement::C3(__f0) => {
v_10 = __f0;
r_15 = k_strata_kernel_ui_presentation_of_79e1ccba_u_k244d1dd8();
}
__nm_Tstrata_types_UiElement::C4(__f0) => {
v_11 = __f0;
r_15 = k_strata_kernel_ui_presentation_of_79e1ccba_u_k244d1dd8();
}
__nm_Tstrata_types_UiElement::C5(__f0) => {
v_12 = __f0;
t_13 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_12.f_0.clone(), a1.clone());
if (t_13) != 0 {
r_14 = Tstd_Option_15e9a4e0 { v: Arc::new(__nm_Tstd_Option_15e9a4e0::C1(v_12)) };
} else {
r_14 = k_strata_kernel_ui_presentation_of_79e1ccba_u_k244d1dd8();
}
r_15 = r_14;
}
_ => {
__nm_trap();
}
}
}
r_17 = r_15;
}
__nm_Tstd_Option_15e9a4e0::C1(__f0) => {
v_16 = __f0.clone();
r_17 = t_2;
}
_ => {
__nm_trap();
}
}
}
t_2 = r_17;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

fn k_strata_kernel_ui_presentation_of_79e1ccba_u_k244d1dd8__nm_init() -> Tstd_Option_15e9a4e0 {
return Tstd_Option_15e9a4e0 { v: Arc::new(__nm_Tstd_Option_15e9a4e0::C0) };
}

pub fn k_strata_kernel_ui_presentation_of_79e1ccba_u_k244d1dd8() -> Tstd_Option_15e9a4e0 { __nm_konst(8483880147375776346u64, "k_strata_kernel_ui_presentation_of_79e1ccba_u_k244d1dd8", k_strata_kernel_ui_presentation_of_79e1ccba_u_k244d1dd8__nm_init) }

pub fn k_strata_kernel_ui_presentation_problems_578e7ff2_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>, mut a2: Tstrata_types_UiPresentation, mut a3: Tstd_Set_284063f7, mut a4: Arc<Vec<Arc<String>>>) -> Tstd_Tuple2_40db81b6 {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut x_1: Arc<String> = Arc::new(String::new());
let mut x_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_3: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut x_4: Tstd_Map_b6eb4a85 = Tstd_Map_b6eb4a85::__nm_zero();
let mut x_5: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_6: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_7: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_16: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_17: Arc<String> = Arc::new(String::new());
let mut x_18: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_19: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut x_20: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_21: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_22: u8 = 0u8;
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut r_30: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_31: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_32: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_33: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_34: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut v_43: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_44: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_45: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_46: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_47: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_48: u64 = 0u64;
let mut v_49: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_50: u8 = 0u8;
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Arc<String> = Arc::new(String::new());
let mut t_54: Arc<String> = Arc::new(String::new());
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut r_58: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_59: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_60: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_61: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_62: Arc<Vec<Tstd_Tuple2_36398dd8>> = Arc::new(Vec::new());
let mut t_63: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_64: Tstd_Tuple2_36398dd8 = Tstd_Tuple2_36398dd8::__nm_zero();
let mut t_65: u64 = 0u64;
let mut t_66: u64 = 0u64;
let mut x_68: Tstrata_types_UiDisplayType = Tstrata_types_UiDisplayType::__nm_zero();
let mut x_69: Arc<String> = Arc::new(String::new());
let mut t_70: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut x_71: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: u8 = 0u8;
let mut t_74: Tstrata_types_UiDisplayType = Tstrata_types_UiDisplayType::__nm_zero();
let mut t_75: u8 = 0u8;
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Arc<String> = Arc::new(String::new());
let mut t_87: Arc<String> = Arc::new(String::new());
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Arc<String> = Arc::new(String::new());
let mut r_91: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: u8 = 0u8;
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: u8 = 0u8;
let mut t_96: u8 = 0u8;
let mut t_97: Tstrata_types_UiDisplayType = Tstrata_types_UiDisplayType::__nm_zero();
let mut t_98: u8 = 0u8;
let mut t_99: Tstrata_types_UiDisplayType = Tstrata_types_UiDisplayType::__nm_zero();
let mut t_100: u8 = 0u8;
let mut t_101: u8 = 0u8;
let mut t_102: Arc<String> = Arc::new(String::new());
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Arc<String> = Arc::new(String::new());
let mut t_106: Arc<String> = Arc::new(String::new());
let mut t_107: Arc<String> = Arc::new(String::new());
let mut t_108: Arc<String> = Arc::new(String::new());
let mut t_109: Arc<String> = Arc::new(String::new());
let mut t_110: Arc<String> = Arc::new(String::new());
let mut t_111: Arc<String> = Arc::new(String::new());
let mut t_112: Arc<String> = Arc::new(String::new());
let mut t_113: Arc<String> = Arc::new(String::new());
let mut t_114: Arc<String> = Arc::new(String::new());
let mut t_115: Arc<String> = Arc::new(String::new());
let mut t_116: Arc<String> = Arc::new(String::new());
let mut r_117: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_118: Arc<String> = Arc::new(String::new());
let mut t_119: Arc<String> = Arc::new(String::new());
let mut t_120: Arc<String> = Arc::new(String::new());
let mut t_121: Arc<String> = Arc::new(String::new());
let mut t_122: Arc<String> = Arc::new(String::new());
let mut t_123: Arc<String> = Arc::new(String::new());
let mut t_124: Arc<String> = Arc::new(String::new());
let mut t_125: Arc<String> = Arc::new(String::new());
let mut t_126: Arc<String> = Arc::new(String::new());
let mut t_127: Arc<String> = Arc::new(String::new());
let mut r_128: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_129: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_130: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_131: u8 = 0u8;
let mut t_132: Arc<String> = Arc::new(String::new());
let mut t_133: Arc<String> = Arc::new(String::new());
let mut t_134: Arc<String> = Arc::new(String::new());
let mut t_135: Arc<String> = Arc::new(String::new());
let mut t_136: Arc<String> = Arc::new(String::new());
let mut t_137: Arc<String> = Arc::new(String::new());
let mut t_138: Arc<String> = Arc::new(String::new());
let mut t_139: Arc<String> = Arc::new(String::new());
let mut t_140: Arc<String> = Arc::new(String::new());
let mut t_141: Arc<String> = Arc::new(String::new());
let mut t_142: Arc<String> = Arc::new(String::new());
let mut t_143: Arc<String> = Arc::new(String::new());
let mut t_144: Arc<String> = Arc::new(String::new());
let mut t_145: Arc<String> = Arc::new(String::new());
let mut t_146: Arc<String> = Arc::new(String::new());
let mut r_147: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_148: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_149: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_150: Tstd_Tuple2_40db81b6 = Tstd_Tuple2_40db81b6::__nm_zero();
t_0 = k_strata_kernel_ui_presentation_problems_578e7ff2_u_kf97e1f06();
x_1 = __nm_cat(t_0, &*{a1});
x_2 = a2.f_0;
x_3 = a2.f_1;
x_4 = a2.f_2;
x_5 = a0.f_1;
t_6 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_7 = k_std_map_get_72d7be2b_u(t_6, x_5, x_2.clone());
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
t_8 = k_strata_kernel_ui_presentation_problems_578e7ff2_u_kce1774a3();
t_9 = __nm_cat(t_8, &*{x_1});
t_10 = k_strata_kernel_ui_presentation_problems_578e7ff2_u_k7f6d0edf();
t_11 = __nm_cat(t_9, &*{t_10});
t_12 = __nm_cat(t_11, &*{x_2.f_0});
t_13 = k_strata_kernel_ui_presentation_problems_578e7ff2_u_k499c9e10();
t_14 = __nm_cat(t_12, &*{t_13});
t_15 = { let mut __t = a4; let __v = t_14; __nm_push("strata.kernel.ui.presentation_problems", &mut __t, __v); __t };
r_150 = Tstd_Tuple2_40db81b6 { f_0: a3, f_1: t_15 };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_16 = __f0;
x_17 = x_2.f_0;
x_18 = v_16.f_2;
t_19 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_20 = k_std_set_insert_9d1a40e7_u(t_19, a3.clone(), x_17.clone());
t_21 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_22 = k_std_set_has_d3ea80de_u(t_21, a3, x_17.clone());
if (t_22) != 0 {
t_23 = k_strata_kernel_ui_presentation_problems_578e7ff2_u_k6ffd96d8();
t_24 = __nm_cat(t_23, &*{x_1.clone()});
t_25 = k_strata_kernel_ui_presentation_problems_578e7ff2_u_ke8486e88();
t_26 = __nm_cat(t_24, &*{t_25});
t_27 = __nm_cat(t_26, &*{x_17.clone()});
t_28 = k_strata_kernel_ui_presentation_problems_578e7ff2_u_k6889d329();
t_29 = __nm_cat(t_27, &*{t_28});
r_30 = { let mut __t = a4; let __v = t_29; __nm_push("strata.kernel.ui.presentation_problems", &mut __t, __v); __t };
} else {
r_30 = a4;
}
x_31 = r_30;
{ let __nm_s = x_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_60 = x_31;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_32 = __f0;
t_33 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_34 = k_std_map_get_57f6cd71_u(t_33, x_18.clone(), v_32.clone());
{ let __nm_s = t_34;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
t_35 = k_strata_kernel_ui_presentation_problems_578e7ff2_u_kb974b390();
t_36 = __nm_cat(t_35, &*{x_1.clone()});
t_37 = k_strata_kernel_ui_presentation_problems_578e7ff2_u_k3f5ec272();
t_38 = __nm_cat(t_36, &*{t_37});
t_39 = __nm_cat(t_38, &*{v_32.f_0});
t_40 = k_strata_kernel_ui_presentation_problems_578e7ff2_u_kdc94311b();
t_41 = __nm_cat(t_39, &*{t_40});
t_42 = __nm_cat(t_41, &*{x_17.clone()});
r_59 = { let mut __t = x_31; let __v = t_42; __nm_push("strata.kernel.ui.presentation_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_43 = __f0;
{ let __nm_s = v_43.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_50 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_50 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_50 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_50 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_44 = __f0;
v_45 = __f1;
r_50 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_46 = __f0;
r_50 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_47 = __f0;
v_48 = __f1;
v_49 = __f2;
r_50 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_50 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_50) != 0 {
r_58 = x_31;
} else {
t_51 = k_strata_kernel_ui_presentation_problems_578e7ff2_u_k7ecfcdcd();
t_52 = __nm_cat(t_51, &*{x_1.clone()});
t_53 = k_strata_kernel_ui_presentation_problems_578e7ff2_u_k3f5ec272();
t_54 = __nm_cat(t_52, &*{t_53});
t_55 = __nm_cat(t_54, &*{v_32.f_0});
t_56 = k_strata_kernel_ui_presentation_problems_578e7ff2_u_k4ac91f70();
t_57 = __nm_cat(t_55, &*{t_56});
r_58 = { let mut __t = x_31; let __v = t_57; __nm_push("strata.kernel.ui.presentation_problems", &mut __t, __v); __t };
}
r_59 = r_58;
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
t_62 = k_std_map_entries_00560616(x_4);
t_63 = x_61;
t_65 = 0u64;
t_66 = (t_62.len() as u64);
'l_L_67: loop {
__nm_tick("strata.kernel.ui.presentation_problems");
if ((((t_65) >= (t_66)) as u8)) != 0 {
break 'l_L_67;
} else {
}
t_64 = t_62[__nm_ix(t_65)].clone();
x_68 = t_64.f_1.f_0;
x_69 = t_64.f_0.f_0.clone();
t_70 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
x_71 = k_std_map_get_57f6cd71_u(t_70, x_18.clone(), t_64.f_0);
{ let __nm_s = x_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
t_72 = k_strata_kernel_ui_presentation_problems_578e7ff2_u_kfafb387d();
t_73 = __nm_seq(&*{x_69.clone()}, &*{t_72});
if (t_73) != 0 {
t_74 = k_strata_kernel_ui_presentation_problems_578e7ff2_u_k60c4179b();
t_75 = k_strata_types_UiDisplayType_eq_a402c3a0_u(x_68.clone(), t_74);
if (t_75) != 0 {
r_91 = t_63;
} else {
t_76 = k_strata_kernel_ui_presentation_problems_578e7ff2_u_kfd3539ff();
t_77 = __nm_cat(t_76, &*{x_1.clone()});
t_78 = k_strata_kernel_ui_presentation_problems_578e7ff2_u_ke8486e88();
t_79 = __nm_cat(t_77, &*{t_78});
t_80 = __nm_cat(t_79, &*{x_69});
t_81 = k_strata_kernel_ui_presentation_problems_578e7ff2_u_k87a05837();
t_82 = __nm_cat(t_80, &*{t_81});
t_83 = k_strata_kernel_ui_presentation_problems_578e7ff2_u_k9dfb15cc();
t_84 = __nm_cat(t_82, &*{t_83});
t_85 = k_strata_kernel_ui_presentation_problems_578e7ff2_u_k722e67e5();
t_86 = __nm_cat(t_84, &*{t_85});
t_87 = k_strata_kernel_debug_types_UiDisplayType_3bb9891a(x_68);
t_88 = __nm_cat(t_86, &*{t_87});
t_89 = k_strata_kernel_ui_presentation_problems_578e7ff2_u_k801f661f();
t_90 = __nm_cat(t_88, &*{t_89});
r_91 = { let mut __t = t_63; let __v = t_90; __nm_push("strata.kernel.ui.presentation_problems", &mut __t, __v); __t };
}
r_129 = r_91;
} else {
t_92 = k_strata_kernel_ui_presentation_problems_578e7ff2_u_k7f4312fe();
t_93 = __nm_seq(&*{x_69.clone()}, &*{t_92});
t_94 = k_strata_kernel_ui_presentation_problems_578e7ff2_u_k48066159();
t_95 = __nm_seq(&*{x_69.clone()}, &*{t_94});
t_96 = ((t_93) | (t_95));
if (t_96) != 0 {
t_97 = k_strata_kernel_ui_presentation_problems_578e7ff2_u_k5e932ce4();
t_98 = k_strata_types_UiDisplayType_eq_a402c3a0_u(x_68.clone(), t_97);
t_99 = k_strata_kernel_ui_presentation_problems_578e7ff2_u_k6e529156();
t_100 = k_strata_types_UiDisplayType_eq_a402c3a0_u(x_68.clone(), t_99);
t_101 = ((t_98) | (t_100));
if (t_101) != 0 {
r_117 = t_63;
} else {
t_102 = k_strata_kernel_ui_presentation_problems_578e7ff2_u_kfd3539ff();
t_103 = __nm_cat(t_102, &*{x_1.clone()});
t_104 = k_strata_kernel_ui_presentation_problems_578e7ff2_u_ke8486e88();
t_105 = __nm_cat(t_103, &*{t_104});
t_106 = __nm_cat(t_105, &*{x_69});
t_107 = k_strata_kernel_ui_presentation_problems_578e7ff2_u_k87a05837();
t_108 = __nm_cat(t_106, &*{t_107});
t_109 = k_strata_kernel_ui_presentation_problems_578e7ff2_u_k9dfb15cc();
t_110 = __nm_cat(t_108, &*{t_109});
t_111 = k_strata_kernel_ui_presentation_problems_578e7ff2_u_k722e67e5();
t_112 = __nm_cat(t_110, &*{t_111});
t_113 = k_strata_kernel_debug_types_UiDisplayType_3bb9891a(x_68);
t_114 = __nm_cat(t_112, &*{t_113});
t_115 = k_strata_kernel_ui_presentation_problems_578e7ff2_u_k801f661f();
t_116 = __nm_cat(t_114, &*{t_115});
r_117 = { let mut __t = t_63; let __v = t_116; __nm_push("strata.kernel.ui.presentation_problems", &mut __t, __v); __t };
}
r_128 = r_117;
} else {
t_118 = k_strata_kernel_ui_presentation_problems_578e7ff2_u_kb974b390();
t_119 = __nm_cat(t_118, &*{x_1.clone()});
t_120 = k_strata_kernel_ui_presentation_problems_578e7ff2_u_k1eb1dca6();
t_121 = __nm_cat(t_119, &*{t_120});
t_122 = __nm_cat(t_121, &*{x_69});
t_123 = k_strata_kernel_ui_presentation_problems_578e7ff2_u_k46fd5153();
t_124 = __nm_cat(t_122, &*{t_123});
t_125 = __nm_cat(t_124, &*{x_17.clone()});
t_126 = k_strata_kernel_ui_presentation_problems_578e7ff2_u_kea7065e6();
t_127 = __nm_cat(t_125, &*{t_126});
r_128 = { let mut __t = t_63; let __v = t_127; __nm_push("strata.kernel.ui.presentation_problems", &mut __t, __v); __t };
}
r_129 = r_128;
}
r_148 = r_129;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_130 = __f0;
t_131 = k_strata_kernel_ui_display_applies_8d387fe1_u(x_68.clone(), v_130.f_2.clone());
if (t_131) != 0 {
r_147 = t_63;
} else {
t_132 = k_strata_kernel_ui_presentation_problems_578e7ff2_u_kfd3539ff();
t_133 = __nm_cat(t_132, &*{x_1.clone()});
t_134 = k_strata_kernel_ui_presentation_problems_578e7ff2_u_ke8486e88();
t_135 = __nm_cat(t_133, &*{t_134});
t_136 = __nm_cat(t_135, &*{x_69});
t_137 = k_strata_kernel_ui_presentation_problems_578e7ff2_u_k87a05837();
t_138 = __nm_cat(t_136, &*{t_137});
t_139 = k_strata_kernel_debug_types_FieldType_1c54dfc2(v_130.f_2);
t_140 = __nm_cat(t_138, &*{t_139});
t_141 = k_strata_kernel_ui_presentation_problems_578e7ff2_u_k722e67e5();
t_142 = __nm_cat(t_140, &*{t_141});
t_143 = k_strata_kernel_debug_types_UiDisplayType_3bb9891a(x_68);
t_144 = __nm_cat(t_142, &*{t_143});
t_145 = k_strata_kernel_ui_presentation_problems_578e7ff2_u_k801f661f();
t_146 = __nm_cat(t_144, &*{t_145});
r_147 = { let mut __t = t_63; let __v = t_146; __nm_push("strata.kernel.ui.presentation_problems", &mut __t, __v); __t };
}
r_148 = r_147;
}
_ => {
__nm_trap();
}
}
}
t_63 = r_148;
t_65 = (t_65).wrapping_add(1u64);
}
x_149 = t_63;
r_150 = Tstd_Tuple2_40db81b6 { f_0: x_20, f_1: x_149 };
}
_ => {
__nm_trap();
}
}
}
return r_150;
}

fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_k1eb1dca6__nm_init() -> Arc<String> {
return Arc::new(String::from(": declares "));
}

pub fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_k1eb1dca6() -> Arc<String> { __nm_konst(2334214406769909239u64, "k_strata_kernel_ui_presentation_problems_578e7ff2_u_k1eb1dca6", k_strata_kernel_ui_presentation_problems_578e7ff2_u_k1eb1dca6__nm_init) }

fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_k3f5ec272__nm_init() -> Arc<String> {
return Arc::new(String::from(": takes its title from "));
}

pub fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_k3f5ec272() -> Arc<String> { __nm_konst(15683286820750833948u64, "k_strata_kernel_ui_presentation_problems_578e7ff2_u_k3f5ec272", k_strata_kernel_ui_presentation_problems_578e7ff2_u_k3f5ec272__nm_init) }

fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_k46fd5153__nm_init() -> Arc<String> {
return Arc::new(String::from(", which "));
}

pub fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_k46fd5153() -> Arc<String> { __nm_konst(3040179092724427366u64, "k_strata_kernel_ui_presentation_problems_578e7ff2_u_k46fd5153", k_strata_kernel_ui_presentation_problems_578e7ff2_u_k46fd5153__nm_init) }

fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_k48066159__nm_init() -> Arc<String> {
return Arc::new(String::from("updated_at"));
}

pub fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_k48066159() -> Arc<String> { __nm_konst(6821500593561841773u64, "k_strata_kernel_ui_presentation_problems_578e7ff2_u_k48066159", k_strata_kernel_ui_presentation_problems_578e7ff2_u_k48066159__nm_init) }

fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_k499c9e10__nm_init() -> Arc<String> {
return Arc::new(String::from(", which is not an object type of the tenant"));
}

pub fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_k499c9e10() -> Arc<String> { __nm_konst(12050687566685676479u64, "k_strata_kernel_ui_presentation_problems_578e7ff2_u_k499c9e10", k_strata_kernel_ui_presentation_problems_578e7ff2_u_k499c9e10__nm_init) }

fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_k4ac91f70__nm_init() -> Arc<String> {
return Arc::new(String::from(", which is not a string field"));
}

pub fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_k4ac91f70() -> Arc<String> { __nm_konst(7410990886033680784u64, "k_strata_kernel_ui_presentation_problems_578e7ff2_u_k4ac91f70", k_strata_kernel_ui_presentation_problems_578e7ff2_u_k4ac91f70__nm_init) }

fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_k5e932ce4__nm_init() -> Tstrata_types_UiDisplayType {
return Tstrata_types_UiDisplayType { v: Arc::new(__nm_Tstrata_types_UiDisplayType::C2) };
}

pub fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_k5e932ce4() -> Tstrata_types_UiDisplayType { __nm_konst(14637031572818944287u64, "k_strata_kernel_ui_presentation_problems_578e7ff2_u_k5e932ce4", k_strata_kernel_ui_presentation_problems_578e7ff2_u_k5e932ce4__nm_init) }

fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_k60c4179b__nm_init() -> Tstrata_types_UiDisplayType {
return Tstrata_types_UiDisplayType { v: Arc::new(__nm_Tstrata_types_UiDisplayType::C12) };
}

pub fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_k60c4179b() -> Tstrata_types_UiDisplayType { __nm_konst(2680417169367664458u64, "k_strata_kernel_ui_presentation_problems_578e7ff2_u_k60c4179b", k_strata_kernel_ui_presentation_problems_578e7ff2_u_k60c4179b__nm_init) }

fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_k6889d329__nm_init() -> Arc<String> {
return Arc::new(String::from(" already has a presentation; an object type has one"));
}

pub fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_k6889d329() -> Arc<String> { __nm_konst(4810630750831936723u64, "k_strata_kernel_ui_presentation_problems_578e7ff2_u_k6889d329", k_strata_kernel_ui_presentation_problems_578e7ff2_u_k6889d329__nm_init) }

fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_k6e529156__nm_init() -> Tstrata_types_UiDisplayType {
return Tstrata_types_UiDisplayType { v: Arc::new(__nm_Tstrata_types_UiDisplayType::C3) };
}

pub fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_k6e529156() -> Tstrata_types_UiDisplayType { __nm_konst(3976095240655881966u64, "k_strata_kernel_ui_presentation_problems_578e7ff2_u_k6e529156", k_strata_kernel_ui_presentation_problems_578e7ff2_u_k6e529156__nm_init) }

fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_k6ffd96d8__nm_init() -> Arc<String> {
return Arc::new(String::from("ui.binding.duplicate: "));
}

pub fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_k6ffd96d8() -> Arc<String> { __nm_konst(2895235003055615555u64, "k_strata_kernel_ui_presentation_problems_578e7ff2_u_k6ffd96d8", k_strata_kernel_ui_presentation_problems_578e7ff2_u_k6ffd96d8__nm_init) }

fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_k722e67e5__nm_init() -> Arc<String> {
return Arc::new(String::from(", to which the display type "));
}

pub fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_k722e67e5() -> Arc<String> { __nm_konst(18371478972525612952u64, "k_strata_kernel_ui_presentation_problems_578e7ff2_u_k722e67e5", k_strata_kernel_ui_presentation_problems_578e7ff2_u_k722e67e5__nm_init) }

fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_k7ecfcdcd__nm_init() -> Arc<String> {
return Arc::new(String::from("ui.binding.title: "));
}

pub fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_k7ecfcdcd() -> Arc<String> { __nm_konst(7820868298279211655u64, "k_strata_kernel_ui_presentation_problems_578e7ff2_u_k7ecfcdcd", k_strata_kernel_ui_presentation_problems_578e7ff2_u_k7ecfcdcd__nm_init) }

fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_k7f4312fe__nm_init() -> Arc<String> {
return Arc::new(String::from("created_at"));
}

pub fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_k7f4312fe() -> Arc<String> { __nm_konst(15925228840000603264u64, "k_strata_kernel_ui_presentation_problems_578e7ff2_u_k7f4312fe", k_strata_kernel_ui_presentation_problems_578e7ff2_u_k7f4312fe__nm_init) }

fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_k7f6d0edf__nm_init() -> Arc<String> {
return Arc::new(String::from(": describes "));
}

pub fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_k7f6d0edf() -> Arc<String> { __nm_konst(3572203543475507383u64, "k_strata_kernel_ui_presentation_problems_578e7ff2_u_k7f6d0edf", k_strata_kernel_ui_presentation_problems_578e7ff2_u_k7f6d0edf__nm_init) }

fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_k801f661f__nm_init() -> Arc<String> {
return Arc::new(String::from(" does not apply"));
}

pub fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_k801f661f() -> Arc<String> { __nm_konst(2857297734535382514u64, "k_strata_kernel_ui_presentation_problems_578e7ff2_u_k801f661f", k_strata_kernel_ui_presentation_problems_578e7ff2_u_k801f661f__nm_init) }

fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_k87a05837__nm_init() -> Arc<String> {
return Arc::new(String::from(" is "));
}

pub fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_k87a05837() -> Arc<String> { __nm_konst(366376381465373112u64, "k_strata_kernel_ui_presentation_problems_578e7ff2_u_k87a05837", k_strata_kernel_ui_presentation_problems_578e7ff2_u_k87a05837__nm_init) }

fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_k9dfb15cc__nm_init() -> Arc<String> {
return Arc::new(String::from("a system attribute"));
}

pub fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_k9dfb15cc() -> Arc<String> { __nm_konst(14277804406679488299u64, "k_strata_kernel_ui_presentation_problems_578e7ff2_u_k9dfb15cc", k_strata_kernel_ui_presentation_problems_578e7ff2_u_k9dfb15cc__nm_init) }

fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_kb974b390__nm_init() -> Arc<String> {
return Arc::new(String::from("ui.binding.unknown-field: "));
}

pub fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_kb974b390() -> Arc<String> { __nm_konst(12236017531588648614u64, "k_strata_kernel_ui_presentation_problems_578e7ff2_u_kb974b390", k_strata_kernel_ui_presentation_problems_578e7ff2_u_kb974b390__nm_init) }

fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_kce1774a3__nm_init() -> Arc<String> {
return Arc::new(String::from("ui.binding.unknown-object: "));
}

pub fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_kce1774a3() -> Arc<String> { __nm_konst(724880726433400400u64, "k_strata_kernel_ui_presentation_problems_578e7ff2_u_kce1774a3", k_strata_kernel_ui_presentation_problems_578e7ff2_u_kce1774a3__nm_init) }

fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_kdc94311b__nm_init() -> Arc<String> {
return Arc::new(String::from(", which is not a field of "));
}

pub fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_kdc94311b() -> Arc<String> { __nm_konst(15075802175036879696u64, "k_strata_kernel_ui_presentation_problems_578e7ff2_u_kdc94311b", k_strata_kernel_ui_presentation_problems_578e7ff2_u_kdc94311b__nm_init) }

fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_ke8486e88__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_ke8486e88() -> Arc<String> { __nm_konst(13504566607040465368u64, "k_strata_kernel_ui_presentation_problems_578e7ff2_u_ke8486e88", k_strata_kernel_ui_presentation_problems_578e7ff2_u_ke8486e88__nm_init) }

fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_kea7065e6__nm_init() -> Arc<String> {
return Arc::new(String::from(" does not have"));
}

pub fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_kea7065e6() -> Arc<String> { __nm_konst(3429031649939834052u64, "k_strata_kernel_ui_presentation_problems_578e7ff2_u_kea7065e6", k_strata_kernel_ui_presentation_problems_578e7ff2_u_kea7065e6__nm_init) }

fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_kf97e1f06__nm_init() -> Arc<String> {
return Arc::new(String::from("presentation "));
}

pub fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_kf97e1f06() -> Arc<String> { __nm_konst(1565139927212450854u64, "k_strata_kernel_ui_presentation_problems_578e7ff2_u_kf97e1f06", k_strata_kernel_ui_presentation_problems_578e7ff2_u_kf97e1f06__nm_init) }

fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_kfafb387d__nm_init() -> Arc<String> {
return Arc::new(String::from("created_by"));
}

pub fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_kfafb387d() -> Arc<String> { __nm_konst(15947408987850901174u64, "k_strata_kernel_ui_presentation_problems_578e7ff2_u_kfafb387d", k_strata_kernel_ui_presentation_problems_578e7ff2_u_kfafb387d__nm_init) }

fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_kfd3539ff__nm_init() -> Arc<String> {
return Arc::new(String::from("ui.binding.display-type: "));
}

pub fn k_strata_kernel_ui_presentation_problems_578e7ff2_u_kfd3539ff() -> Arc<String> { __nm_konst(17158408849935144345u64, "k_strata_kernel_ui_presentation_problems_578e7ff2_u_kfd3539ff", k_strata_kernel_ui_presentation_problems_578e7ff2_u_kfd3539ff__nm_init) }

pub fn k_strata_kernel_ui_problems_8fa4825d_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_f7883c28 = Tstd_Map_f7883c28::__nm_zero();
let mut t_2: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_3: Tstd_Tuple3_d3bc1f12 = Tstd_Tuple3_d3bc1f12::__nm_zero();
let mut t_4: Tstd_Tuple3_d3bc1f12 = Tstd_Tuple3_d3bc1f12::__nm_zero();
let mut t_5: Tstd_Tuple2_8c469107 = Tstd_Tuple2_8c469107::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_9: u8 = 0u8;
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut r_15: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_16: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_17: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut t_18: Tstd_Tuple2_eea98499 = Tstd_Tuple2_eea98499::__nm_zero();
let mut v_19: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut t_20: Tstd_Map_2c3f6fe4 = Tstd_Map_2c3f6fe4::__nm_zero();
let mut t_21: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_22: Tstrata_types_UiAction = Tstrata_types_UiAction::__nm_zero();
let mut t_23: Tstd_Map_2c3f6fe4 = Tstd_Map_2c3f6fe4::__nm_zero();
let mut t_24: Tstd_Map_194482bc = Tstd_Map_194482bc::__nm_zero();
let mut t_25: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_26: Tstrata_types_UiLiveBinding = Tstrata_types_UiLiveBinding::__nm_zero();
let mut t_27: Tstd_Map_2c3f6fe4 = Tstd_Map_2c3f6fe4::__nm_zero();
let mut t_28: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_29: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut t_30: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_31: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut t_32: Tstd_Tuple2_40db81b6 = Tstd_Tuple2_40db81b6::__nm_zero();
let mut r_33: Tstd_Tuple3_d3bc1f12 = Tstd_Tuple3_d3bc1f12::__nm_zero();
t_0 = k_strata_kernel_ui_elements_69a404f6(a0.clone());
t_1 = k_std_map_empty_e9a3753c();
t_2 = k_std_set_empty_f00da84b();
t_3 = Tstd_Tuple3_d3bc1f12 { f_0: t_1, f_1: t_2, f_2: a1 };
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_0.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.ui.problems");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_0[__nm_ix(t_6)].clone();
t_9 = k_strata_kernel_ui_is_name_a843a340(t_5.f_0.clone());
if (t_9) != 0 {
r_15 = t_4.f_2;
} else {
t_10 = k_strata_kernel_ui_problems_8fa4825d_u_kb0c24d3e();
t_11 = k_strata_kernel_debug_str_366768f8(t_5.f_0.clone());
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = k_strata_kernel_ui_problems_8fa4825d_u_kdca4f5e5();
t_14 = __nm_cat(t_12, &*{t_13});
r_15 = { let mut __t = t_4.f_2; let __v = t_14; __nm_push("strata.kernel.ui.problems", &mut __t, __v); __t };
}
x_16 = r_15;
{ let __nm_s = t_5.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiElement::C0(__f0) => {
v_17 = __f0;
t_18 = k_strata_kernel_ui_screen_problems_05cc8810_u(a0.clone(), t_5.f_0, v_17, t_4.f_0, x_16);
r_33 = Tstd_Tuple3_d3bc1f12 { f_0: t_18.f_0, f_1: t_4.f_1, f_2: t_18.f_1 };
}
__nm_Tstrata_types_UiElement::C1(__f0) => {
v_19 = __f0;
t_20 = k_strata_kernel_ui_screens_d67afed6(a0.clone());
t_21 = k_strata_kernel_ui_form_problems_98cf43fe_u(a0.clone(), t_5.f_0, v_19, t_20, x_16);
r_33 = Tstd_Tuple3_d3bc1f12 { f_0: t_4.f_0, f_1: t_4.f_1, f_2: t_21 };
}
__nm_Tstrata_types_UiElement::C2(__f0) => {
v_22 = __f0;
t_23 = k_strata_kernel_ui_screens_d67afed6(a0.clone());
t_24 = k_strata_kernel_ui_forms_ec3a4667(a0.clone());
t_25 = k_strata_kernel_ui_action_problems_80625eac_u(a0.clone(), t_5.f_0, v_22, t_23, t_24, x_16);
r_33 = Tstd_Tuple3_d3bc1f12 { f_0: t_4.f_0, f_1: t_4.f_1, f_2: t_25 };
}
__nm_Tstrata_types_UiElement::C3(__f0) => {
v_26 = __f0;
t_27 = k_strata_kernel_ui_screens_d67afed6(a0.clone());
t_28 = k_strata_kernel_ui_live_problems_e534179e_u(t_5.f_0, v_26, t_27, x_16);
r_33 = Tstd_Tuple3_d3bc1f12 { f_0: t_4.f_0, f_1: t_4.f_1, f_2: t_28 };
}
__nm_Tstrata_types_UiElement::C4(__f0) => {
v_29 = __f0;
t_30 = k_strata_kernel_ui_message_problems_3e8749d8_u(a0.clone(), t_5.f_0, v_29, x_16);
r_33 = Tstd_Tuple3_d3bc1f12 { f_0: t_4.f_0, f_1: t_4.f_1, f_2: t_30 };
}
__nm_Tstrata_types_UiElement::C5(__f0) => {
v_31 = __f0;
t_32 = k_strata_kernel_ui_presentation_problems_578e7ff2_u(a0.clone(), t_5.f_0, v_31, t_4.f_1, x_16);
r_33 = Tstd_Tuple3_d3bc1f12 { f_0: t_4.f_0, f_1: t_32.f_0, f_2: t_32.f_1 };
}
_ => {
__nm_trap();
}
}
}
t_4 = r_33;
t_6 = (t_6).wrapping_add(1u64);
}
return t_4.f_2;
}

fn k_strata_kernel_ui_problems_8fa4825d_u_kb0c24d3e__nm_init() -> Arc<String> {
return Arc::new(String::from("interface element "));
}

pub fn k_strata_kernel_ui_problems_8fa4825d_u_kb0c24d3e() -> Arc<String> { __nm_konst(2421883718336052868u64, "k_strata_kernel_ui_problems_8fa4825d_u_kb0c24d3e", k_strata_kernel_ui_problems_8fa4825d_u_kb0c24d3e__nm_init) }

fn k_strata_kernel_ui_problems_8fa4825d_u_kdca4f5e5__nm_init() -> Arc<String> {
return Arc::new(String::from(": an id is lower-case letters, digits and underscores, beginning with a letter, at most 64 bytes"));
}

pub fn k_strata_kernel_ui_problems_8fa4825d_u_kdca4f5e5() -> Arc<String> { __nm_konst(12108148077803911382u64, "k_strata_kernel_ui_problems_8fa4825d_u_kdca4f5e5", k_strata_kernel_ui_problems_8fa4825d_u_kdca4f5e5__nm_init) }

pub fn k_strata_kernel_ui_route_params_e24cc4b6(mut a0: Arc<String>) -> Tstrata_types_Result_e190b6db {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: u8 = 0u8;
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: u64 = 0u64;
let mut x_8: Arc<String> = Arc::new(String::new());
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: u8 = 0u8;
let mut t_12: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_13: Tstrata_types_Result_e190b6db = Tstrata_types_Result_e190b6db::__nm_zero();
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut r_19: Tstrata_types_Result_e190b6db = Tstrata_types_Result_e190b6db::__nm_zero();
t_0 = k_strata_kernel_ui_route_params_e24cc4b6_k2d8778f2();
t_1 = k_std_str_starts_with_27c40306_u(a0.clone(), t_0);
if (t_1) != 0 {
t_2 = Big::S(1i64);
t_3 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_4 = Big::S(1i64);
t_5 = __nm_bsub(t_3, t_4);
t_6 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_2.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), t_2.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), t_2.clone()), t_5.clone())))))))) != 0 {
__nm_fail("strata.kernel.ui.route_params", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_7 = (((__nm_btos(t_2.clone())) as u64)).wrapping_add(((__nm_btos(t_5.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_2.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_7)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.ui.route_params", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
x_8 = __nm_sslice(&*{a0.clone()}, ((__nm_btos(t_2)) as u64), ((__nm_btos(t_5)) as u64));
t_9 = __nm_bofu(((__nm_sblen(&*{x_8.clone()})) as u128));
t_10 = Big::S(0i64);
t_11 = __nm_beq(t_9, t_10);
if (t_11) != 0 {
r_13 = k_strata_kernel_ui_route_params_e24cc4b6_k6c81a78b();
} else {
t_12 = k_strata_kernel_ui_route_params_e24cc4b6_kc7782d44();
r_13 = k_strata_kernel_ui_route_params_loop0_0980d684_u(a0, x_8, t_12);
}
r_19 = r_13;
} else {
t_14 = k_strata_kernel_ui_route_params_e24cc4b6_k6210b5ea();
t_15 = k_strata_kernel_debug_str_366768f8(a0);
t_16 = __nm_cat(t_14, &*{t_15});
t_17 = k_strata_kernel_ui_route_params_e24cc4b6_k920bd7a1();
t_18 = __nm_cat(t_16, &*{t_17});
r_19 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(t_18)) };
}
return r_19;
}

fn k_strata_kernel_ui_route_params_e24cc4b6_k2d8778f2__nm_init() -> Arc<String> {
return Arc::new(String::from("/"));
}

pub fn k_strata_kernel_ui_route_params_e24cc4b6_k2d8778f2() -> Arc<String> { __nm_konst(7086539177668721468u64, "k_strata_kernel_ui_route_params_e24cc4b6_k2d8778f2", k_strata_kernel_ui_route_params_e24cc4b6_k2d8778f2__nm_init) }

fn k_strata_kernel_ui_route_params_e24cc4b6_k6210b5ea__nm_init() -> Arc<String> {
return Arc::new(String::from("route "));
}

pub fn k_strata_kernel_ui_route_params_e24cc4b6_k6210b5ea() -> Arc<String> { __nm_konst(16585507138168215261u64, "k_strata_kernel_ui_route_params_e24cc4b6_k6210b5ea", k_strata_kernel_ui_route_params_e24cc4b6_k6210b5ea__nm_init) }

fn k_strata_kernel_ui_route_params_e24cc4b6_k6c81a78b__nm_init() -> Tstrata_types_Result_e190b6db {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
return Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C0(t_0)) };
}

pub fn k_strata_kernel_ui_route_params_e24cc4b6_k6c81a78b() -> Tstrata_types_Result_e190b6db { __nm_konst(11664469442886789037u64, "k_strata_kernel_ui_route_params_e24cc4b6_k6c81a78b", k_strata_kernel_ui_route_params_e24cc4b6_k6c81a78b__nm_init) }

fn k_strata_kernel_ui_route_params_e24cc4b6_k920bd7a1__nm_init() -> Arc<String> {
return Arc::new(String::from(" does not begin with /"));
}

pub fn k_strata_kernel_ui_route_params_e24cc4b6_k920bd7a1() -> Arc<String> { __nm_konst(3730368126264326819u64, "k_strata_kernel_ui_route_params_e24cc4b6_k920bd7a1", k_strata_kernel_ui_route_params_e24cc4b6_k920bd7a1__nm_init) }

fn k_strata_kernel_ui_route_params_e24cc4b6_kc7782d44__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_ui_route_params_e24cc4b6_kc7782d44() -> Arc<Vec<Arc<String>>> { __nm_konst(8517116175302727804u64, "k_strata_kernel_ui_route_params_e24cc4b6_kc7782d44", k_strata_kernel_ui_route_params_e24cc4b6_kc7782d44__nm_init) }

pub fn k_strata_kernel_ui_route_params_loop0_0980d684_u(mut a0: Arc<String>, mut a1: Arc<String>, mut a2: Arc<Vec<Arc<String>>>) -> Tstrata_types_Result_e190b6db {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: u64 = 0u64;
let mut r_7: Arc<String> = Arc::new(String::new());
let mut x_8: Arc<String> = Arc::new(String::new());
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: u64 = 0u64;
let mut x_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: u8 = 0u8;
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut t_23: Big = Big::default();
let mut t_24: Big = Big::default();
let mut t_25: u64 = 0u64;
let mut x_26: Arc<String> = Arc::new(String::new());
let mut t_27: u8 = 0u8;
let mut t_28: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut r_38: Tstrata_types_Result_e190b6db = Tstrata_types_Result_e190b6db::__nm_zero();
let mut t_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut t_41: u8 = 0u8;
let mut t_49: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut r_50: u8 = 0u8;
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Arc<String> = Arc::new(String::new());
let mut t_54: Arc<String> = Arc::new(String::new());
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut r_60: Tstrata_types_Result_e190b6db = Tstrata_types_Result_e190b6db::__nm_zero();
let mut r_61: Tstrata_types_Result_e190b6db = Tstrata_types_Result_e190b6db::__nm_zero();
let mut x_62: Tstrata_types_Result_e190b6db = Tstrata_types_Result_e190b6db::__nm_zero();
let mut v_63: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_64: Big = Big::default();
let mut t_65: u8 = 0u8;
let mut r_66: Tstrata_types_Result_e190b6db = Tstrata_types_Result_e190b6db::__nm_zero();
let mut v_67: Arc<String> = Arc::new(String::new());
let mut r_68: Tstrata_types_Result_e190b6db = Tstrata_types_Result_e190b6db::__nm_zero();
let mut tcp_a0: Arc<String> = Arc::new(String::new());
let mut tcp_a1: Arc<String> = Arc::new(String::new());
let mut tcp_a2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
'l_tail: loop {
__nm_tick("strata.kernel.ui.route_params/loop0");
t_0 = k_strata_kernel_ui_route_params_loop0_0980d684_u_k870ca3ed();
x_1 = k_std_str_find_f01bda8b_u(a1.clone(), t_0);
t_2 = Big::S(0i64);
t_3 = __nm_blt(x_1.clone(), t_2);
if (t_3) != 0 {
r_7 = a1.clone();
} else {
t_4 = Big::S(0i64);
t_5 = __nm_bofu(((__nm_sblen(&*{a1.clone()})) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(x_1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), t_4.clone())) | (__nm_blt(__nm_bsub(t_5.clone(), t_4.clone()), x_1.clone())))))))) != 0 {
__nm_fail("strata.kernel.ui.route_params/loop0", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_6 = (((__nm_btos(t_4.clone())) as u64)).wrapping_add(((__nm_btos(x_1.clone())) as u64));
if ((((((__nm_sbound(&*{a1.clone()}, ((__nm_btos(t_4.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a1.clone()}, t_6)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.ui.route_params/loop0", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
r_7 = __nm_sslice(&*{a1.clone()}, ((__nm_btos(t_4)) as u64), ((__nm_btos(x_1.clone())) as u64));
}
x_8 = r_7;
t_9 = Big::S(1i64);
t_10 = __nm_badd(x_1.clone(), t_9);
t_11 = __nm_bofu(((__nm_sblen(&*{a1.clone()})) as u128));
t_12 = __nm_bsub(t_11, x_1.clone());
t_13 = Big::S(1i64);
t_14 = __nm_bsub(t_12, t_13);
t_15 = __nm_bofu(((__nm_sblen(&*{a1.clone()})) as u128));
if (((__nm_blt(t_10.clone(), Big::S(0i64))) | (((__nm_blt(t_14.clone(), Big::S(0i64))) | (((__nm_blt(t_15.clone(), t_10.clone())) | (__nm_blt(__nm_bsub(t_15.clone(), t_10.clone()), t_14.clone())))))))) != 0 {
__nm_fail("strata.kernel.ui.route_params/loop0", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_16 = (((__nm_btos(t_10.clone())) as u64)).wrapping_add(((__nm_btos(t_14.clone())) as u64));
if ((((((__nm_sbound(&*{a1.clone()}, ((__nm_btos(t_10.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a1.clone()}, t_16)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.ui.route_params/loop0", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
x_17 = __nm_sslice(&*{a1}, ((__nm_btos(t_10)) as u64), ((__nm_btos(t_14)) as u64));
t_18 = k_strata_kernel_ui_route_params_loop0_0980d684_u_kd99e0725();
t_19 = k_std_str_starts_with_27c40306_u(x_8.clone(), t_18);
if (t_19) != 0 {
t_20 = Big::S(1i64);
t_21 = __nm_bofu(((__nm_sblen(&*{x_8.clone()})) as u128));
t_22 = Big::S(1i64);
t_23 = __nm_bsub(t_21, t_22);
t_24 = __nm_bofu(((__nm_sblen(&*{x_8.clone()})) as u128));
if (((__nm_blt(t_20.clone(), Big::S(0i64))) | (((__nm_blt(t_23.clone(), Big::S(0i64))) | (((__nm_blt(t_24.clone(), t_20.clone())) | (__nm_blt(__nm_bsub(t_24.clone(), t_20.clone()), t_23.clone())))))))) != 0 {
__nm_fail("strata.kernel.ui.route_params/loop0", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_25 = (((__nm_btos(t_20.clone())) as u64)).wrapping_add(((__nm_btos(t_23.clone())) as u64));
if ((((((__nm_sbound(&*{x_8.clone()}, ((__nm_btos(t_20.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_8.clone()}, t_25)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.ui.route_params/loop0", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
x_26 = __nm_sslice(&*{x_8}, ((__nm_btos(t_20)) as u64), ((__nm_btos(t_23)) as u64));
t_27 = k_strata_kernel_ui_is_name_a843a340(x_26.clone());
if (t_27) != 0 {
t_28 = { let mut __t = a2; let __v = x_26; __nm_push("strata.kernel.ui.route_params/loop0", &mut __t, __v); __t };
r_38 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C0(t_28)) };
} else {
t_29 = k_strata_kernel_ui_route_params_loop0_0980d684_u_kb2191eb8();
t_30 = k_strata_kernel_debug_str_366768f8(a0.clone());
t_31 = __nm_cat(t_29, &*{t_30});
t_32 = k_strata_kernel_ui_route_params_loop0_0980d684_u_k8352d100();
t_33 = __nm_cat(t_31, &*{t_32});
t_34 = k_strata_kernel_debug_str_366768f8(x_26);
t_35 = __nm_cat(t_33, &*{t_34});
t_36 = k_strata_kernel_ui_route_params_loop0_0980d684_u_k6863c653();
t_37 = __nm_cat(t_35, &*{t_36});
r_38 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(t_37)) };
}
r_61 = r_38;
} else {
t_39 = Big::S(0i64);
t_40 = __nm_bofu(((__nm_sblen(&*{x_8.clone()})) as u128));
t_41 = __nm_blt(t_39, t_40);
if (t_41) != 0 {
t_49 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_ui_route_params_loop0_0980d684_u_l_42(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_50 = k_std_str_all_chars_2cab6ee1_u(x_8.clone(), t_49);
} else {
r_50 = 0u8;
}
if (r_50) != 0 {
r_60 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C0(a2)) };
} else {
t_51 = k_strata_kernel_ui_route_params_loop0_0980d684_u_kb2191eb8();
t_52 = k_strata_kernel_debug_str_366768f8(a0.clone());
t_53 = __nm_cat(t_51, &*{t_52});
t_54 = k_strata_kernel_ui_route_params_loop0_0980d684_u_k6c1b893c();
t_55 = __nm_cat(t_53, &*{t_54});
t_56 = k_strata_kernel_debug_str_366768f8(x_8);
t_57 = __nm_cat(t_55, &*{t_56});
t_58 = k_strata_kernel_ui_route_params_loop0_0980d684_u_k8f0bf0f4();
t_59 = __nm_cat(t_57, &*{t_58});
r_60 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(t_59)) };
}
r_61 = r_60;
}
x_62 = r_61;
{ let __nm_s = x_62;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e190b6db::C0(__f0) => {
v_63 = __f0;
t_64 = Big::S(0i64);
t_65 = __nm_blt(x_1, t_64);
if (t_65) != 0 {
r_66 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C0(v_63)) };
} else {
tcp_a0 = a0;
tcp_a1 = x_17;
tcp_a2 = v_63;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
r_68 = r_66;
}
__nm_Tstrata_types_Result_e190b6db::C1(__f0) => {
v_67 = __f0;
r_68 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(v_67)) };
}
_ => {
__nm_trap();
}
}
}
return r_68;
}
}

fn k_strata_kernel_ui_route_params_loop0_0980d684_u_k6863c653__nm_init() -> Arc<String> {
return Arc::new(String::from(", which is not a name"));
}

pub fn k_strata_kernel_ui_route_params_loop0_0980d684_u_k6863c653() -> Arc<String> { __nm_konst(11147026709125147006u64, "k_strata_kernel_ui_route_params_loop0_0980d684_u_k6863c653", k_strata_kernel_ui_route_params_loop0_0980d684_u_k6863c653__nm_init) }

fn k_strata_kernel_ui_route_params_loop0_0980d684_u_k6c1b893c__nm_init() -> Arc<String> {
return Arc::new(String::from(" has the segment "));
}

pub fn k_strata_kernel_ui_route_params_loop0_0980d684_u_k6c1b893c() -> Arc<String> { __nm_konst(5841816100656178374u64, "k_strata_kernel_ui_route_params_loop0_0980d684_u_k6c1b893c", k_strata_kernel_ui_route_params_loop0_0980d684_u_k6c1b893c__nm_init) }

fn k_strata_kernel_ui_route_params_loop0_0980d684_u_k8352d100__nm_init() -> Arc<String> {
return Arc::new(String::from(" has the parameter "));
}

pub fn k_strata_kernel_ui_route_params_loop0_0980d684_u_k8352d100() -> Arc<String> { __nm_konst(4540124590775785858u64, "k_strata_kernel_ui_route_params_loop0_0980d684_u_k8352d100", k_strata_kernel_ui_route_params_loop0_0980d684_u_k8352d100__nm_init) }

fn k_strata_kernel_ui_route_params_loop0_0980d684_u_k870ca3ed__nm_init() -> Arc<String> {
return Arc::new(String::from("/"));
}

pub fn k_strata_kernel_ui_route_params_loop0_0980d684_u_k870ca3ed() -> Arc<String> { __nm_konst(8576672298272950774u64, "k_strata_kernel_ui_route_params_loop0_0980d684_u_k870ca3ed", k_strata_kernel_ui_route_params_loop0_0980d684_u_k870ca3ed__nm_init) }

fn k_strata_kernel_ui_route_params_loop0_0980d684_u_k8f0bf0f4__nm_init() -> Arc<String> {
return Arc::new(String::from(", which is not lower-case letters, digits, - and _"));
}

pub fn k_strata_kernel_ui_route_params_loop0_0980d684_u_k8f0bf0f4() -> Arc<String> { __nm_konst(13205854241818972418u64, "k_strata_kernel_ui_route_params_loop0_0980d684_u_k8f0bf0f4", k_strata_kernel_ui_route_params_loop0_0980d684_u_k8f0bf0f4__nm_init) }

fn k_strata_kernel_ui_route_params_loop0_0980d684_u_kb2191eb8__nm_init() -> Arc<String> {
return Arc::new(String::from("route "));
}

pub fn k_strata_kernel_ui_route_params_loop0_0980d684_u_kb2191eb8() -> Arc<String> { __nm_konst(9841683374294855904u64, "k_strata_kernel_ui_route_params_loop0_0980d684_u_kb2191eb8", k_strata_kernel_ui_route_params_loop0_0980d684_u_kb2191eb8__nm_init) }

fn k_strata_kernel_ui_route_params_loop0_0980d684_u_kd99e0725__nm_init() -> Arc<String> {
return Arc::new(String::from(":"));
}

pub fn k_strata_kernel_ui_route_params_loop0_0980d684_u_kd99e0725() -> Arc<String> { __nm_konst(10603098042138071302u64, "k_strata_kernel_ui_route_params_loop0_0980d684_u_kd99e0725", k_strata_kernel_ui_route_params_loop0_0980d684_u_kd99e0725__nm_init) }

pub fn k_strata_kernel_ui_route_params_loop0_0980d684_u_l_42(mut a0: u32) -> u8 {
let mut t_43: u8 = 0u8;
let mut t_44: u8 = 0u8;
let mut t_45: u8 = 0u8;
let mut t_46: u8 = 0u8;
let mut t_47: u8 = 0u8;
let mut t_48: u8 = 0u8;
t_43 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
t_44 = k_std_char_is_ascii_digit_17c11b4a(a0);
t_45 = (((a0) == (45u32)) as u8);
t_46 = (((a0) == (95u32)) as u8);
t_47 = ((t_45) | (t_46));
t_48 = ((t_44) | (t_47));
return ((t_43) | (t_48));
}

pub fn k_strata_kernel_ui_row_fields_25a87092_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstd_Option_85c72a05, mut a2: Arc<String>) -> Tstd_Option_c8e7db2b {
let mut v_0: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>);
let mut t_2: Tstd_Option_7596ef2f = Tstd_Option_7596ef2f::__nm_zero();
let mut v_3: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_4: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_5: Tstd_Option_52fe7aae = Tstd_Option_52fe7aae::__nm_zero();
let mut v_6: Tstrata_types_ViewSection = Tstrata_types_ViewSection::__nm_zero();
let mut t_7: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_8: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_9: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_10: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_11: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_12: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_14: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_16: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>);
let mut t_17: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_18: u64 = 0u64;
let mut t_19: u64 = 0u64;
let mut t_21: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_22: Tstd_Option_c8e7db2b = Tstd_Option_c8e7db2b::__nm_zero();
let mut r_23: Tstd_Option_c8e7db2b = Tstd_Option_c8e7db2b::__nm_zero();
let mut r_24: Tstd_Option_c8e7db2b = Tstd_Option_c8e7db2b::__nm_zero();
let mut r_25: Tstd_Option_c8e7db2b = Tstd_Option_c8e7db2b::__nm_zero();
let mut r_26: Tstd_Option_c8e7db2b = Tstd_Option_c8e7db2b::__nm_zero();
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_85c72a05::C0 => {
r_26 = k_strata_kernel_ui_row_fields_25a87092_u_k62805824();
}
__nm_Tstd_Option_85c72a05::C1(__f0) => {
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { k_strata_types_ViewId_cmp_1ee8baad(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>) };
t_2 = k_std_map_get_da988c1c_u(t_1, a0.f_9, v_0.f_1);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7596ef2f::C0 => {
r_25 = k_strata_kernel_ui_row_fields_25a87092_u_k62805824();
}
__nm_Tstd_Option_7596ef2f::C1(__f0) => {
v_3 = __f0;
t_4 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_5 = k_std_map_get_ab55f9eb_u(t_4, v_3.f_3, a2);
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_52fe7aae::C0 => {
r_24 = k_strata_kernel_ui_row_fields_25a87092_u_k62805824();
}
__nm_Tstd_Option_52fe7aae::C1(__f0) => {
v_6 = __f0;
t_7 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_8 = k_std_map_get_44a7418e_u(t_7, a0.f_8, v_6.f_0);
{ let __nm_s = t_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_23 = k_strata_kernel_ui_row_fields_25a87092_u_k62805824();
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_9 = __f0;
t_10 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_11 = k_std_map_get_72d7be2b_u(t_10, a0.f_1, v_9.f_1);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_22 = k_strata_kernel_ui_row_fields_25a87092_u_k62805824();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_12 = __f0;
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_14 = k_std_map_keys_76c50f89(v_12.f_2);
t_16 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<String> { k_strata_kernel_ui_row_fields_25a87092_u_l_15(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<String>>) };
t_17 = Arc::new(Vec::<Arc<String>>::new());
t_18 = 0u64;
t_19 = (t_14.len() as u64);
'l_L_20: loop {
__nm_tick("strata.kernel.ui.row_fields");
if ((((t_18) >= (t_19)) as u8)) != 0 {
break 'l_L_20;
} else {
}
{ let __v = (&*(t_16.clone()))(t_14[__nm_ix(t_18)].clone()); __nm_push("strata.kernel.ui.row_fields", &mut t_17, __v); }
t_18 = (t_18).wrapping_add(1u64);
}
t_21 = k_std_set_of_array_7ceb5b19_u(t_13, t_17);
r_22 = Tstd_Option_c8e7db2b { v: Arc::new(__nm_Tstd_Option_c8e7db2b::C1(t_21)) };
}
_ => {
__nm_trap();
}
}
}
r_23 = r_22;
}
_ => {
__nm_trap();
}
}
}
r_24 = r_23;
}
_ => {
__nm_trap();
}
}
}
r_25 = r_24;
}
_ => {
__nm_trap();
}
}
}
r_26 = r_25;
}
_ => {
__nm_trap();
}
}
}
return r_26;
}

fn k_strata_kernel_ui_row_fields_25a87092_u_k62805824__nm_init() -> Tstd_Option_c8e7db2b {
return Tstd_Option_c8e7db2b { v: Arc::new(__nm_Tstd_Option_c8e7db2b::C0) };
}

pub fn k_strata_kernel_ui_row_fields_25a87092_u_k62805824() -> Tstd_Option_c8e7db2b { __nm_konst(10493584580228174995u64, "k_strata_kernel_ui_row_fields_25a87092_u_k62805824", k_strata_kernel_ui_row_fields_25a87092_u_k62805824__nm_init) }

pub fn k_strata_kernel_ui_row_fields_25a87092_u_l_15(mut a0: Tstrata_types_FieldId) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_kernel_ui_screen_problems_05cc8810_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>, mut a2: Tstrata_types_UiScreen, mut a3: Tstd_Map_f7883c28, mut a4: Arc<Vec<Arc<String>>>) -> Tstd_Tuple2_eea98499 {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut x_1: Arc<String> = Arc::new(String::new());
let mut x_2: Arc<String> = Arc::new(String::new());
let mut x_3: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut x_4: Arc<String> = Arc::new(String::new());
let mut x_5: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_6: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_7: Tstrata_types_Result_e190b6db = Tstrata_types_Result_e190b6db::__nm_zero();
let mut v_8: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut r_13: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_14: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_15: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut x_16: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_17: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut x_18: Tstd_Map_f7883c28 = Tstd_Map_f7883c28::__nm_zero();
let mut v_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut r_28: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_29: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_30: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>);
let mut t_31: Tstd_Option_7596ef2f = Tstd_Option_7596ef2f::__nm_zero();
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut v_37: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut x_38: Arc<String> = Arc::new(String::new());
let mut t_39: u8 = 0u8;
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut r_49: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_50: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_51: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_52: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_53: Arc<String> = Arc::new(String::new());
let mut t_54: Arc<String> = Arc::new(String::new());
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: Arc<String> = Arc::new(String::new());
let mut r_57: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_58: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_59: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: u64 = 0u64;
let mut t_62: u64 = 0u64;
let mut t_64: u8 = 0u8;
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: Arc<String> = Arc::new(String::new());
let mut r_71: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_72: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_ui_screen_problems_05cc8810_u_k0fbdea87();
x_1 = __nm_cat(t_0, &*{a1.clone()});
x_2 = a2.f_0;
x_3 = a2.f_1;
x_4 = a2.f_2;
x_5 = a2.f_5;
x_6 = a0.f_9;
t_7 = k_strata_kernel_ui_route_params_e24cc4b6(x_2.clone());
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e190b6db::C0(__f0) => {
v_8 = __f0;
r_13 = a4;
}
__nm_Tstrata_types_Result_e190b6db::C1(__f0) => {
v_9 = __f0;
t_10 = k_strata_kernel_ui_screen_problems_05cc8810_u_k34b88564();
t_11 = __nm_cat(x_1.clone(), &*{t_10});
t_12 = __nm_cat(t_11, &*{v_9});
r_13 = { let mut __t = a4; let __v = t_12; __nm_push("strata.kernel.ui.screen_problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_14 = r_13;
t_15 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_16 = k_std_map_get_463cc6c6_u(t_15, a3.clone(), x_2.clone());
t_17 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_18 = k_std_map_insert_4382fd7b_u(t_17, a3, x_2.clone(), a1);
{ let __nm_s = x_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_28 = x_14;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_19 = __f0;
t_20 = k_strata_kernel_ui_screen_problems_05cc8810_u_k53871b28();
t_21 = __nm_cat(x_1.clone(), &*{t_20});
t_22 = __nm_cat(t_21, &*{x_2.clone()});
t_23 = k_strata_kernel_ui_screen_problems_05cc8810_u_k2c8984c9();
t_24 = __nm_cat(t_22, &*{t_23});
t_25 = __nm_cat(t_24, &*{v_19});
t_26 = k_strata_kernel_ui_screen_problems_05cc8810_u_kc6c05e8b();
t_27 = __nm_cat(t_25, &*{t_26});
r_28 = { let mut __t = x_14; let __v = t_27; __nm_push("strata.kernel.ui.screen_problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_29 = r_28;
t_30 = { (Arc::new(move |_a0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { k_strata_types_ViewId_cmp_1ee8baad(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>) };
t_31 = k_std_map_get_da988c1c_u(t_30, x_6, x_3.clone());
{ let __nm_s = t_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7596ef2f::C0 => {
t_32 = k_strata_kernel_ui_screen_problems_05cc8810_u_k21b6dc47();
t_33 = __nm_cat(x_1.clone(), &*{t_32});
t_34 = __nm_cat(t_33, &*{x_3.f_0});
t_35 = k_strata_kernel_ui_screen_problems_05cc8810_u_k3307884e();
t_36 = __nm_cat(t_34, &*{t_35});
r_50 = { let mut __t = x_29; let __v = t_36; __nm_push("strata.kernel.ui.screen_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_7596ef2f::C1(__f0) => {
v_37 = __f0;
x_38 = v_37.f_1;
t_39 = __nm_seq(&*{x_38.clone()}, &*{x_2.clone()});
if (t_39) != 0 {
r_49 = x_29;
} else {
t_40 = k_strata_kernel_ui_screen_problems_05cc8810_u_k53871b28();
t_41 = __nm_cat(x_1.clone(), &*{t_40});
t_42 = __nm_cat(t_41, &*{x_2});
t_43 = k_strata_kernel_ui_screen_problems_05cc8810_u_k6a52a2f6();
t_44 = __nm_cat(t_42, &*{t_43});
t_45 = __nm_cat(t_44, &*{x_3.f_0});
t_46 = k_strata_kernel_ui_screen_problems_05cc8810_u_k6e7d9362();
t_47 = __nm_cat(t_45, &*{t_46});
t_48 = __nm_cat(t_47, &*{x_38});
r_49 = { let mut __t = x_29; let __v = t_48; __nm_push("strata.kernel.ui.screen_problems", &mut __t, __v); __t };
}
r_50 = r_49;
}
_ => {
__nm_trap();
}
}
}
x_51 = r_50;
t_52 = k_strata_kernel_ui_line_problem_49f582c0_u(x_4, 1u8);
{ let __nm_s = t_52;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_57 = x_51;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_53 = __f0;
t_54 = k_strata_kernel_ui_screen_problems_05cc8810_u_k5fe7ea0e();
t_55 = __nm_cat(x_1.clone(), &*{t_54});
t_56 = __nm_cat(t_55, &*{v_53});
r_57 = { let mut __t = x_51; let __v = t_56; __nm_push("strata.kernel.ui.screen_problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_58 = r_57;
t_59 = x_58;
t_61 = 0u64;
t_62 = (x_5.len() as u64);
'l_L_63: loop {
__nm_tick("strata.kernel.ui.screen_problems");
if ((((t_61) >= (t_62)) as u8)) != 0 {
break 'l_L_63;
} else {
}
t_60 = x_5[__nm_ix(t_61)].clone();
t_64 = k_strata_kernel_ui_is_name_a843a340(t_60.clone());
if (t_64) != 0 {
r_71 = t_59;
} else {
t_65 = k_strata_kernel_ui_screen_problems_05cc8810_u_kbc10677e();
t_66 = __nm_cat(x_1.clone(), &*{t_65});
t_67 = k_strata_kernel_debug_str_366768f8(t_60);
t_68 = __nm_cat(t_66, &*{t_67});
t_69 = k_strata_kernel_ui_screen_problems_05cc8810_u_k0734d8fc();
t_70 = __nm_cat(t_68, &*{t_69});
r_71 = { let mut __t = t_59; let __v = t_70; __nm_push("strata.kernel.ui.screen_problems", &mut __t, __v); __t };
}
t_59 = r_71;
t_61 = (t_61).wrapping_add(1u64);
}
x_72 = t_59;
return Tstd_Tuple2_eea98499 { f_0: x_18, f_1: x_72 };
}

fn k_strata_kernel_ui_screen_problems_05cc8810_u_k0734d8fc__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a name"));
}

pub fn k_strata_kernel_ui_screen_problems_05cc8810_u_k0734d8fc() -> Arc<String> { __nm_konst(8378809368976439827u64, "k_strata_kernel_ui_screen_problems_05cc8810_u_k0734d8fc", k_strata_kernel_ui_screen_problems_05cc8810_u_k0734d8fc__nm_init) }

fn k_strata_kernel_ui_screen_problems_05cc8810_u_k0fbdea87__nm_init() -> Arc<String> {
return Arc::new(String::from("screen "));
}

pub fn k_strata_kernel_ui_screen_problems_05cc8810_u_k0fbdea87() -> Arc<String> { __nm_konst(2566708479833100269u64, "k_strata_kernel_ui_screen_problems_05cc8810_u_k0fbdea87", k_strata_kernel_ui_screen_problems_05cc8810_u_k0fbdea87__nm_init) }

fn k_strata_kernel_ui_screen_problems_05cc8810_u_k21b6dc47__nm_init() -> Arc<String> {
return Arc::new(String::from(": shows view "));
}

pub fn k_strata_kernel_ui_screen_problems_05cc8810_u_k21b6dc47() -> Arc<String> { __nm_konst(10271661429875949111u64, "k_strata_kernel_ui_screen_problems_05cc8810_u_k21b6dc47", k_strata_kernel_ui_screen_problems_05cc8810_u_k21b6dc47__nm_init) }

fn k_strata_kernel_ui_screen_problems_05cc8810_u_k2c8984c9__nm_init() -> Arc<String> {
return Arc::new(String::from(", which screen "));
}

pub fn k_strata_kernel_ui_screen_problems_05cc8810_u_k2c8984c9() -> Arc<String> { __nm_konst(7526938238315014729u64, "k_strata_kernel_ui_screen_problems_05cc8810_u_k2c8984c9", k_strata_kernel_ui_screen_problems_05cc8810_u_k2c8984c9__nm_init) }

fn k_strata_kernel_ui_screen_problems_05cc8810_u_k3307884e__nm_init() -> Arc<String> {
return Arc::new(String::from(", which the tenant does not define"));
}

pub fn k_strata_kernel_ui_screen_problems_05cc8810_u_k3307884e() -> Arc<String> { __nm_konst(11261528093976541385u64, "k_strata_kernel_ui_screen_problems_05cc8810_u_k3307884e", k_strata_kernel_ui_screen_problems_05cc8810_u_k3307884e__nm_init) }

fn k_strata_kernel_ui_screen_problems_05cc8810_u_k34b88564__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_ui_screen_problems_05cc8810_u_k34b88564() -> Arc<String> { __nm_konst(8028448898401838383u64, "k_strata_kernel_ui_screen_problems_05cc8810_u_k34b88564", k_strata_kernel_ui_screen_problems_05cc8810_u_k34b88564__nm_init) }

fn k_strata_kernel_ui_screen_problems_05cc8810_u_k53871b28__nm_init() -> Arc<String> {
return Arc::new(String::from(": answers "));
}

pub fn k_strata_kernel_ui_screen_problems_05cc8810_u_k53871b28() -> Arc<String> { __nm_konst(4662521554880643045u64, "k_strata_kernel_ui_screen_problems_05cc8810_u_k53871b28", k_strata_kernel_ui_screen_problems_05cc8810_u_k53871b28__nm_init) }

fn k_strata_kernel_ui_screen_problems_05cc8810_u_k5fe7ea0e__nm_init() -> Arc<String> {
return Arc::new(String::from(": its title "));
}

pub fn k_strata_kernel_ui_screen_problems_05cc8810_u_k5fe7ea0e() -> Arc<String> { __nm_konst(2600016090734309088u64, "k_strata_kernel_ui_screen_problems_05cc8810_u_k5fe7ea0e", k_strata_kernel_ui_screen_problems_05cc8810_u_k5fe7ea0e__nm_init) }

fn k_strata_kernel_ui_screen_problems_05cc8810_u_k6a52a2f6__nm_init() -> Arc<String> {
return Arc::new(String::from(", but its view "));
}

pub fn k_strata_kernel_ui_screen_problems_05cc8810_u_k6a52a2f6() -> Arc<String> { __nm_konst(17138513761613462347u64, "k_strata_kernel_ui_screen_problems_05cc8810_u_k6a52a2f6", k_strata_kernel_ui_screen_problems_05cc8810_u_k6a52a2f6__nm_init) }

fn k_strata_kernel_ui_screen_problems_05cc8810_u_k6e7d9362__nm_init() -> Arc<String> {
return Arc::new(String::from(" answers "));
}

pub fn k_strata_kernel_ui_screen_problems_05cc8810_u_k6e7d9362() -> Arc<String> { __nm_konst(3048965617969468659u64, "k_strata_kernel_ui_screen_problems_05cc8810_u_k6e7d9362", k_strata_kernel_ui_screen_problems_05cc8810_u_k6e7d9362__nm_init) }

fn k_strata_kernel_ui_screen_problems_05cc8810_u_kbc10677e__nm_init() -> Arc<String> {
return Arc::new(String::from(": the query parameter "));
}

pub fn k_strata_kernel_ui_screen_problems_05cc8810_u_kbc10677e() -> Arc<String> { __nm_konst(15545852136597193560u64, "k_strata_kernel_ui_screen_problems_05cc8810_u_kbc10677e", k_strata_kernel_ui_screen_problems_05cc8810_u_kbc10677e__nm_init) }

fn k_strata_kernel_ui_screen_problems_05cc8810_u_kc6c05e8b__nm_init() -> Arc<String> {
return Arc::new(String::from(" answers too"));
}

pub fn k_strata_kernel_ui_screen_problems_05cc8810_u_kc6c05e8b() -> Arc<String> { __nm_konst(17561112283265758252u64, "k_strata_kernel_ui_screen_problems_05cc8810_u_kc6c05e8b", k_strata_kernel_ui_screen_problems_05cc8810_u_kc6c05e8b__nm_init) }

pub fn k_strata_kernel_ui_screens_d67afed6(mut a0: Tstrata_types_TenantSchema) -> Tstd_Map_2c3f6fe4 {
let mut t_0: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_2c3f6fe4 = Tstd_Map_2c3f6fe4::__nm_zero();
let mut t_2: Tstd_Map_2c3f6fe4 = Tstd_Map_2c3f6fe4::__nm_zero();
let mut t_3: Tstd_Tuple2_8c469107 = Tstd_Tuple2_8c469107::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut v_7: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut v_9: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut v_10: Tstrata_types_UiAction = Tstrata_types_UiAction::__nm_zero();
let mut v_11: Tstrata_types_UiLiveBinding = Tstrata_types_UiLiveBinding::__nm_zero();
let mut v_12: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut v_13: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut r_14: Tstd_Map_2c3f6fe4 = Tstd_Map_2c3f6fe4::__nm_zero();
t_0 = k_strata_kernel_ui_elements_69a404f6(a0);
t_1 = k_std_map_empty_71813787();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.ui.screens");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
{ let __nm_s = t_3.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiElement::C0(__f0) => {
v_7 = __f0;
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
r_14 = k_std_map_insert_b7f161c6_u(t_8, t_2, t_3.f_0, v_7);
}
__nm_Tstrata_types_UiElement::C1(__f0) => {
v_9 = __f0;
r_14 = t_2;
}
__nm_Tstrata_types_UiElement::C2(__f0) => {
v_10 = __f0;
r_14 = t_2;
}
__nm_Tstrata_types_UiElement::C3(__f0) => {
v_11 = __f0;
r_14 = t_2;
}
__nm_Tstrata_types_UiElement::C4(__f0) => {
v_12 = __f0;
r_14 = t_2;
}
__nm_Tstrata_types_UiElement::C5(__f0) => {
v_13 = __f0;
r_14 = t_2;
}
_ => {
__nm_trap();
}
}
}
t_2 = r_14;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

