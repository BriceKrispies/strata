#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_char_cyc_1::*;
use nmk_std_char_cyc_2::*;
use nmk_std_char_cyc_3::*;
use nmk_std_char_cyc_4::*;
use nmk_std_cmp::*;
use nmk_std_eq::*;
use nmk_std_set::*;
use nmk_std_utf8::*;
use nmk_strata_kernel_debug_cyc_1::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

pub fn k_strata_kernel_ui_MAX_TEXT_d209a6bf(mut a0: u8) -> Big {
return Big::S(200i64);
}

pub fn k_strata_kernel_ui_NOTICE_KINDS_269dba88(mut a0: u8) -> Arc<Vec<Arc<str>>> {
let mut t_0: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<str>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::<str>::from("upsert"); __nm_push("strata.kernel.ui.NOTICE_KINDS", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::<str>::from("remove"); __nm_push("strata.kernel.ui.NOTICE_KINDS", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = Arc::<str>::from("schema"); __nm_push("strata.kernel.ui.NOTICE_KINDS", &mut __t, __v); __t };
return { let mut __t = t_3; let __v = Arc::<str>::from("membership"); __nm_push("strata.kernel.ui.NOTICE_KINDS", &mut __t, __v); __t };
}

pub fn k_strata_kernel_ui_action_problems_80625eac_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<str>, mut a2: Tstrata_types_UiAction, mut a3: Tstd_Map_2c3f6fe4, mut a4: Tstd_Map_194482bc, mut a5: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut x_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut x_3: Tstd_Option_85c72a05 = Tstd_Option_85c72a05::__nm_zero();
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut v_8: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut r_9: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_10: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut r_16: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_17: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_18: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut x_19: Arc<str> = Arc::<str>::from("");
let mut x_20: Tstd_Option_c8e7db2b = Tstd_Option_c8e7db2b::__nm_zero();
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut v_24: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_25: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_26: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_27: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_30: Tstd_Option_f0cc04c6 = Tstd_Option_f0cc04c6::__nm_zero();
let mut v_31: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: u8 = 0u8;
let mut r_35: Tstd_Option_f0cc04c6 = Tstd_Option_f0cc04c6::__nm_zero();
let mut r_36: Tstd_Option_f0cc04c6 = Tstd_Option_f0cc04c6::__nm_zero();
let mut r_37: Tstd_Option_f0cc04c6 = Tstd_Option_f0cc04c6::__nm_zero();
let mut x_38: Tstd_Option_f0cc04c6 = Tstd_Option_f0cc04c6::__nm_zero();
let mut t_39: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_42: Tstd_Option_f0cc04c6 = Tstd_Option_f0cc04c6::__nm_zero();
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut v_46: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: u8 = 0u8;
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut r_53: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_54: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_55: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_56: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_57: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut v_58: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Tstrata_types_Result_e190b6db = Tstrata_types_Result_e190b6db::__nm_zero();
let mut v_61: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_62: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_63: Arc<str> = Arc::<str>::from("");
let mut r_64: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_65: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_66: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_67: Tstd_Map_f7883c28 = Tstd_Map_f7883c28::__nm_zero();
let mut t_68: Arc<Vec<Tstd_Tuple2_c93ae201>> = Arc::new(Vec::new());
let mut t_69: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_70: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut t_71: u64 = 0u64;
let mut t_72: u64 = 0u64;
let mut v_74: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_75: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut t_77: u8 = 0u8;
let mut t_78: u8 = 0u8;
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut r_84: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_85: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_86: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut t_88: u8 = 0u8;
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Big = Big::default();
let mut t_91: Arc<str> = Arc::<str>::from("");
let mut t_92: Big = Big::default();
let mut t_93: Big = Big::default();
let mut t_94: Big = Big::default();
let mut t_95: Big = Big::default();
let mut t_96: u64 = 0u64;
let mut x_97: Arc<str> = Arc::<str>::from("");
let mut v_98: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut t_102: Arc<dyn Fn(Tstrata_types_UiField) -> u8> = (Arc::new(|_p0: Tstrata_types_UiField| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_UiField) -> u8>);
let mut t_103: Arc<Vec<Tstrata_types_UiField>> = Arc::new(Vec::new());
let mut r_104: u8 = 0u8;
let mut t_105: Arc<str> = Arc::<str>::from("");
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Arc<str> = Arc::<str>::from("");
let mut t_109: Arc<str> = Arc::<str>::from("");
let mut t_110: Arc<str> = Arc::<str>::from("");
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut r_112: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut t_114: u8 = 0u8;
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut t_116: Big = Big::default();
let mut t_117: Arc<str> = Arc::<str>::from("");
let mut t_118: Big = Big::default();
let mut t_119: Big = Big::default();
let mut t_120: Big = Big::default();
let mut t_121: Big = Big::default();
let mut t_122: u64 = 0u64;
let mut x_123: Arc<str> = Arc::<str>::from("");
let mut t_124: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_125: u8 = 0u8;
let mut t_126: Arc<str> = Arc::<str>::from("");
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut t_128: Arc<str> = Arc::<str>::from("");
let mut t_129: Arc<str> = Arc::<str>::from("");
let mut t_130: Arc<str> = Arc::<str>::from("");
let mut t_131: Arc<str> = Arc::<str>::from("");
let mut t_132: Arc<str> = Arc::<str>::from("");
let mut r_133: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_134: Arc<str> = Arc::<str>::from("");
let mut t_135: u8 = 0u8;
let mut t_136: Arc<str> = Arc::<str>::from("");
let mut t_137: Big = Big::default();
let mut t_138: Arc<str> = Arc::<str>::from("");
let mut t_139: Big = Big::default();
let mut t_140: Big = Big::default();
let mut t_141: Big = Big::default();
let mut t_142: Big = Big::default();
let mut t_143: u64 = 0u64;
let mut x_144: Arc<str> = Arc::<str>::from("");
let mut t_145: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_146: Arc<str> = Arc::<str>::from("");
let mut t_147: Arc<str> = Arc::<str>::from("");
let mut t_148: Arc<str> = Arc::<str>::from("");
let mut t_149: Arc<str> = Arc::<str>::from("");
let mut t_150: Arc<str> = Arc::<str>::from("");
let mut t_151: Arc<str> = Arc::<str>::from("");
let mut t_152: Arc<str> = Arc::<str>::from("");
let mut v_153: Arc<str> = Arc::<str>::from("");
let mut t_154: Tstd_Option_c8e7db2b = Tstd_Option_c8e7db2b::__nm_zero();
let mut t_155: Arc<str> = Arc::<str>::from("");
let mut t_156: Arc<str> = Arc::<str>::from("");
let mut t_157: Arc<str> = Arc::<str>::from("");
let mut v_158: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_159: u8 = 0u8;
let mut t_160: u8 = 0u8;
let mut t_161: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_162: u8 = 0u8;
let mut t_163: u8 = 0u8;
let mut t_164: u8 = 0u8;
let mut t_165: Arc<str> = Arc::<str>::from("");
let mut t_166: Arc<str> = Arc::<str>::from("");
let mut t_167: Arc<str> = Arc::<str>::from("");
let mut t_168: Arc<str> = Arc::<str>::from("");
let mut t_169: Arc<str> = Arc::<str>::from("");
let mut t_170: Arc<str> = Arc::<str>::from("");
let mut t_171: Arc<str> = Arc::<str>::from("");
let mut t_172: Arc<str> = Arc::<str>::from("");
let mut r_173: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_174: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_175: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_176: Arc<str> = Arc::<str>::from("");
let mut t_177: Arc<str> = Arc::<str>::from("");
let mut t_178: Arc<str> = Arc::<str>::from("");
let mut t_179: Arc<str> = Arc::<str>::from("");
let mut t_180: Arc<str> = Arc::<str>::from("");
let mut t_181: Arc<str> = Arc::<str>::from("");
let mut t_182: Arc<str> = Arc::<str>::from("");
let mut r_183: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_184: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_185: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_186: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_187: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_188: Arc<str> = Arc::<str>::from("");
let mut t_189: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_190: Arc<str> = Arc::<str>::from("");
let mut t_191: Arc<str> = Arc::<str>::from("");
let mut t_192: Arc<str> = Arc::<str>::from("");
let mut r_193: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_194: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_195: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_196: Tstrata_types_UiOutcome = Tstrata_types_UiOutcome::__nm_zero();
x_0 = __nm_cat(&*(Arc::<str>::from("action ")), &*(a1));
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a2.f_0.clone();
x_3 = k_std_map_get_a572642f_u(t_1, a3.clone(), t_2);
{ let __nm_s = x_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_85c72a05::C0 => {
t_4 = __nm_cat(&*(x_0.clone()), &*(Arc::<str>::from(": is on ")));
t_5 = a2.f_0.clone();
t_6 = __nm_cat(&*(t_4), &*(t_5));
t_7 = __nm_cat(&*(t_6), &*(Arc::<str>::from(", which is not a screen of the tenant")));
r_9 = { let mut __t = a5; let __v = t_7; __nm_push("strata.kernel.ui.action_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_85c72a05::C1(__f0) => {
v_8 = __f0.clone();
r_9 = a5;
}
_ => {
__nm_trap();
}
}
}
x_10 = r_9;
t_11 = a2.f_1.clone();
t_12 = k_strata_kernel_ui_line_problem_49f582c0_u(t_11, 0u8);
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_16 = x_10;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_13 = __f0.clone();
t_14 = __nm_cat(&*(x_0.clone()), &*(Arc::<str>::from(": its label ")));
t_15 = __nm_cat(&*(t_14), &*(v_13));
r_16 = { let mut __t = x_10; let __v = t_15; __nm_push("strata.kernel.ui.action_problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_17 = r_16;
t_18 = a2.f_2.clone();
x_19 = t_18.f_0.clone();
x_20 = k_strata_kernel_ui_operation_inputs_b2700ed8_u(a0.clone(), x_19.clone());
{ let __nm_s = x_20.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c8e7db2b::C0 => {
t_21 = __nm_cat(&*(x_0.clone()), &*(Arc::<str>::from(": invokes operation ")));
t_22 = __nm_cat(&*(t_21), &*(x_19.clone()));
t_23 = __nm_cat(&*(t_22), &*(Arc::<str>::from(", which the tenant does not define")));
r_25 = { let mut __t = x_17; let __v = t_23; __nm_push("strata.kernel.ui.action_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_c8e7db2b::C1(__f0) => {
v_24 = __f0.clone();
r_25 = x_17;
}
_ => {
__nm_trap();
}
}
}
x_26 = r_25;
t_27 = a2.f_3.clone();
{ let __nm_s = t_27;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_37 = Tstd_Option_f0cc04c6 { v: Arc::new(__nm_Tstd_Option_f0cc04c6::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_28 = __f0.clone();
t_29 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_30 = k_std_map_get_fc764b6f_u(t_29, a4.clone(), v_28);
{ let __nm_s = t_30;
match &*__nm_s.v {
__nm_Tstd_Option_f0cc04c6::C0 => {
r_36 = Tstd_Option_f0cc04c6 { v: Arc::new(__nm_Tstd_Option_f0cc04c6::C0) };
}
__nm_Tstd_Option_f0cc04c6::C1(__f0) => {
v_31 = __f0.clone();
t_32 = v_31.f_0.clone();
t_33 = a2.f_0.clone();
t_34 = __nm_seq(&*(t_32), &*(t_33));
if (t_34) != 0 {
r_35 = Tstd_Option_f0cc04c6 { v: Arc::new(__nm_Tstd_Option_f0cc04c6::C1(v_31)) };
} else {
r_35 = Tstd_Option_f0cc04c6 { v: Arc::new(__nm_Tstd_Option_f0cc04c6::C0) };
}
r_36 = r_35;
}
_ => {
__nm_trap();
}
}
}
r_37 = r_36;
}
_ => {
__nm_trap();
}
}
}
x_38 = r_37;
t_39 = a2.f_3.clone();
{ let __nm_s = t_39;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_55 = x_26;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_40 = __f0.clone();
t_41 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_42 = k_std_map_get_fc764b6f_u(t_41, a4, v_40.clone());
{ let __nm_s = t_42;
match &*__nm_s.v {
__nm_Tstd_Option_f0cc04c6::C0 => {
t_43 = __nm_cat(&*(x_0.clone()), &*(Arc::<str>::from(": reads form ")));
t_44 = __nm_cat(&*(t_43), &*(v_40));
t_45 = __nm_cat(&*(t_44), &*(Arc::<str>::from(", which is not a form of the tenant")));
r_54 = { let mut __t = x_26; let __v = t_45; __nm_push("strata.kernel.ui.action_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_f0cc04c6::C1(__f0) => {
v_46 = __f0.clone();
t_47 = v_46.f_0.clone();
t_48 = a2.f_0.clone();
t_49 = __nm_seq(&*(t_47), &*(t_48));
if (t_49) != 0 {
r_53 = x_26;
} else {
t_50 = __nm_cat(&*(x_0.clone()), &*(Arc::<str>::from(": reads form ")));
t_51 = __nm_cat(&*(t_50), &*(v_40));
t_52 = __nm_cat(&*(t_51), &*(Arc::<str>::from(", which is on another screen")));
r_53 = { let mut __t = x_26; let __v = t_52; __nm_push("strata.kernel.ui.action_problems", &mut __t, __v); __t };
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
t_57 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
{ let __nm_s = x_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_85c72a05::C0 => {
r_65 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstd_Option_85c72a05::C1(__f0) => {
v_58 = __f0.clone();
t_59 = v_58.f_0.clone();
t_60 = k_strata_kernel_ui_route_params_e24cc4b6(t_59);
{ let __nm_s = t_60;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e190b6db::C0(__f0) => {
v_61 = __f0.clone();
t_62 = v_58.f_5.clone();
r_64 = k_std_array_concat_2da9cacc_u(v_61, t_62);
}
__nm_Tstrata_types_Result_e190b6db::C1(__f0) => {
v_63 = __f0.clone();
r_64 = v_58.f_5.clone();
}
_ => {
__nm_trap();
}
}
}
r_65 = r_64;
}
_ => {
__nm_trap();
}
}
}
x_66 = k_std_set_of_array_7ceb5b19_u(t_57, r_65);
t_67 = a2.f_5.clone();
t_68 = k_std_map_entries_6e086e87(t_67);
t_69 = x_56;
t_71 = 0u64;
t_72 = (t_68.len() as u64);
'l_L_73: loop {
__nm_tick("strata.kernel.ui.action_problems");
if ((((t_71) >= (t_72)) as u8)) != 0 {
break 'l_L_73;
} else {
}
t_70 = t_68[__nm_ix(t_71)].clone();
{ let __nm_s = x_20.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c8e7db2b::C0 => {
r_85 = t_69;
}
__nm_Tstd_Option_c8e7db2b::C1(__f0) => {
v_74 = __f0.clone();
t_75 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_76 = t_70.f_0.clone();
t_77 = k_std_set_has_d3ea80de_u(t_75, v_74, t_76);
t_78 = ((t_77) ^ (1u8));
if (t_78) != 0 {
t_79 = __nm_cat(&*(x_0.clone()), &*(Arc::<str>::from(": fills ")));
t_80 = t_70.f_0.clone();
t_81 = __nm_cat(&*(t_79), &*(t_80));
t_82 = __nm_cat(&*(t_81), &*(Arc::<str>::from(", which is not an input of operation ")));
t_83 = __nm_cat(&*(t_82), &*(x_19.clone()));
r_84 = { let mut __t = t_69; let __v = t_83; __nm_push("strata.kernel.ui.action_problems", &mut __t, __v); __t };
} else {
r_84 = t_69;
}
r_85 = r_84;
}
_ => {
__nm_trap();
}
}
}
x_86 = r_85;
t_87 = t_70.f_1.clone();
t_88 = k_std_str_starts_with_27c40306_u(t_87, Arc::<str>::from("form."));
if (t_88) != 0 {
t_89 = t_70.f_1.clone();
t_90 = Big::S(5i64);
t_91 = t_70.f_1.clone();
t_92 = __nm_bofu(((__nm_sblen(&*(t_91))) as u128));
t_93 = Big::S(5i64);
t_94 = __nm_bsub(t_92, t_93);
t_95 = __nm_bofu(((__nm_sblen(&*(t_89.clone()))) as u128));
if (((__nm_blt(t_90.clone(), Big::S(0i64))) | (((__nm_blt(t_94.clone(), Big::S(0i64))) | (((__nm_blt(t_95.clone(), t_90.clone())) | (__nm_blt(__nm_bsub(t_95.clone(), t_90.clone()), t_94.clone())))))))) != 0 {
__nm_fail("strata.kernel.ui.action_problems", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_96 = (((__nm_btos(t_90.clone())) as u64)).wrapping_add(((__nm_btos(t_94.clone())) as u64));
if ((((((__nm_sbound(&*(t_89.clone()), ((__nm_btos(t_90.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_89.clone()), t_96)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.ui.action_problems", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
x_97 = __nm_sslice(&*(t_89), ((__nm_btos(t_90)) as u64), ((__nm_btos(t_94)) as u64));
{ let __nm_s = x_38.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f0cc04c6::C0 => {
r_104 = 0u8;
}
__nm_Tstd_Option_f0cc04c6::C1(__f0) => {
v_98 = __f0.clone();
t_102 = { let __c0 = x_97; (Arc::new(move |_a0: Tstrata_types_UiField| -> u8 { k_strata_kernel_ui_action_problems_80625eac_u_l_99(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_UiField) -> u8>) };
t_103 = v_98.f_2.clone();
r_104 = k_std_array_any_dd53b5a2_u(t_102, t_103);
}
_ => {
__nm_trap();
}
}
}
if (r_104) != 0 {
r_112 = x_86;
} else {
t_105 = __nm_cat(&*(x_0.clone()), &*(Arc::<str>::from(": fills ")));
t_106 = t_70.f_0.clone();
t_107 = __nm_cat(&*(t_105), &*(t_106));
t_108 = __nm_cat(&*(t_107), &*(Arc::<str>::from(" from ")));
t_109 = t_70.f_1.clone();
t_110 = __nm_cat(&*(t_108), &*(t_109));
t_111 = __nm_cat(&*(t_110), &*(Arc::<str>::from(", which is neither form.<a field of its form>, route.<a parameter of its screen> nor row.<a field of its row>")));
r_112 = { let mut __t = x_86; let __v = t_111; __nm_push("strata.kernel.ui.action_problems", &mut __t, __v); __t };
}
r_185 = r_112;
} else {
t_113 = t_70.f_1.clone();
t_114 = k_std_str_starts_with_27c40306_u(t_113, Arc::<str>::from("route."));
if (t_114) != 0 {
t_115 = t_70.f_1.clone();
t_116 = Big::S(6i64);
t_117 = t_70.f_1.clone();
t_118 = __nm_bofu(((__nm_sblen(&*(t_117))) as u128));
t_119 = Big::S(6i64);
t_120 = __nm_bsub(t_118, t_119);
t_121 = __nm_bofu(((__nm_sblen(&*(t_115.clone()))) as u128));
if (((__nm_blt(t_116.clone(), Big::S(0i64))) | (((__nm_blt(t_120.clone(), Big::S(0i64))) | (((__nm_blt(t_121.clone(), t_116.clone())) | (__nm_blt(__nm_bsub(t_121.clone(), t_116.clone()), t_120.clone())))))))) != 0 {
__nm_fail("strata.kernel.ui.action_problems", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_122 = (((__nm_btos(t_116.clone())) as u64)).wrapping_add(((__nm_btos(t_120.clone())) as u64));
if ((((((__nm_sbound(&*(t_115.clone()), ((__nm_btos(t_116.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_115.clone()), t_122)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.ui.action_problems", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
x_123 = __nm_sslice(&*(t_115), ((__nm_btos(t_116)) as u64), ((__nm_btos(t_120)) as u64));
t_124 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_125 = k_std_set_has_d3ea80de_u(t_124, x_66.clone(), x_123);
if (t_125) != 0 {
r_133 = x_86;
} else {
t_126 = __nm_cat(&*(x_0.clone()), &*(Arc::<str>::from(": fills ")));
t_127 = t_70.f_0.clone();
t_128 = __nm_cat(&*(t_126), &*(t_127));
t_129 = __nm_cat(&*(t_128), &*(Arc::<str>::from(" from ")));
t_130 = t_70.f_1.clone();
t_131 = __nm_cat(&*(t_129), &*(t_130));
t_132 = __nm_cat(&*(t_131), &*(Arc::<str>::from(", which is neither form.<a field of its form>, route.<a parameter of its screen> nor row.<a field of its row>")));
r_133 = { let mut __t = x_86; let __v = t_132; __nm_push("strata.kernel.ui.action_problems", &mut __t, __v); __t };
}
r_184 = r_133;
} else {
t_134 = t_70.f_1.clone();
t_135 = k_std_str_starts_with_27c40306_u(t_134, Arc::<str>::from("row."));
if (t_135) != 0 {
t_136 = t_70.f_1.clone();
t_137 = Big::S(4i64);
t_138 = t_70.f_1.clone();
t_139 = __nm_bofu(((__nm_sblen(&*(t_138))) as u128));
t_140 = Big::S(4i64);
t_141 = __nm_bsub(t_139, t_140);
t_142 = __nm_bofu(((__nm_sblen(&*(t_136.clone()))) as u128));
if (((__nm_blt(t_137.clone(), Big::S(0i64))) | (((__nm_blt(t_141.clone(), Big::S(0i64))) | (((__nm_blt(t_142.clone(), t_137.clone())) | (__nm_blt(__nm_bsub(t_142.clone(), t_137.clone()), t_141.clone())))))))) != 0 {
__nm_fail("strata.kernel.ui.action_problems", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_143 = (((__nm_btos(t_137.clone())) as u64)).wrapping_add(((__nm_btos(t_141.clone())) as u64));
if ((((((__nm_sbound(&*(t_136.clone()), ((__nm_btos(t_137.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_136.clone()), t_143)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.ui.action_problems", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
x_144 = __nm_sslice(&*(t_136), ((__nm_btos(t_137)) as u64), ((__nm_btos(t_141)) as u64));
t_145 = a2.f_4.clone();
{ let __nm_s = t_145;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_146 = __nm_cat(&*(x_0.clone()), &*(Arc::<str>::from(": fills ")));
t_147 = t_70.f_0.clone();
t_148 = __nm_cat(&*(t_146), &*(t_147));
t_149 = __nm_cat(&*(t_148), &*(Arc::<str>::from(" from ")));
t_150 = t_70.f_1.clone();
t_151 = __nm_cat(&*(t_149), &*(t_150));
t_152 = __nm_cat(&*(t_151), &*(Arc::<str>::from(", but it is not a row action (set row to its list section)")));
r_175 = { let mut __t = x_86; let __v = t_152; __nm_push("strata.kernel.ui.action_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_153 = __f0.clone();
t_154 = k_strata_kernel_ui_row_fields_25a87092_u(a0.clone(), x_3.clone(), v_153.clone());
{ let __nm_s = t_154;
match &*__nm_s.v {
__nm_Tstd_Option_c8e7db2b::C0 => {
t_155 = __nm_cat(&*(x_0.clone()), &*(Arc::<str>::from(": its row ")));
t_156 = __nm_cat(&*(t_155), &*(v_153));
t_157 = __nm_cat(&*(t_156), &*(Arc::<str>::from(" is not a section of its screen's view")));
r_174 = { let mut __t = x_86; let __v = t_157; __nm_push("strata.kernel.ui.action_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_c8e7db2b::C1(__f0) => {
v_158 = __f0.clone();
t_159 = __nm_seq(&*(x_144.clone()), &*(Arc::<str>::from("id")));
t_160 = ((t_159) ^ (1u8));
t_161 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_162 = k_std_set_has_d3ea80de_u(t_161, v_158, x_144);
t_163 = ((t_162) ^ (1u8));
t_164 = ((t_160) & (t_163));
if (t_164) != 0 {
t_165 = __nm_cat(&*(x_0.clone()), &*(Arc::<str>::from(": fills ")));
t_166 = t_70.f_0.clone();
t_167 = __nm_cat(&*(t_165), &*(t_166));
t_168 = __nm_cat(&*(t_167), &*(Arc::<str>::from(" from ")));
t_169 = t_70.f_1.clone();
t_170 = __nm_cat(&*(t_168), &*(t_169));
t_171 = __nm_cat(&*(t_170), &*(Arc::<str>::from(", which is not a field of the object of ")));
t_172 = __nm_cat(&*(t_171), &*(v_153));
r_173 = { let mut __t = x_86; let __v = t_172; __nm_push("strata.kernel.ui.action_problems", &mut __t, __v); __t };
} else {
r_173 = x_86;
}
r_174 = r_173;
}
_ => {
__nm_trap();
}
}
}
r_175 = r_174;
}
_ => {
__nm_trap();
}
}
}
r_183 = r_175;
} else {
t_176 = __nm_cat(&*(x_0.clone()), &*(Arc::<str>::from(": fills ")));
t_177 = t_70.f_0.clone();
t_178 = __nm_cat(&*(t_176), &*(t_177));
t_179 = __nm_cat(&*(t_178), &*(Arc::<str>::from(" from ")));
t_180 = t_70.f_1.clone();
t_181 = __nm_cat(&*(t_179), &*(t_180));
t_182 = __nm_cat(&*(t_181), &*(Arc::<str>::from(", which is neither form.<a field of its form>, route.<a parameter of its screen> nor row.<a field of its row>")));
r_183 = { let mut __t = x_86; let __v = t_182; __nm_push("strata.kernel.ui.action_problems", &mut __t, __v); __t };
}
r_184 = r_183;
}
r_185 = r_184;
}
t_69 = r_185;
t_71 = (t_71).wrapping_add(1u64);
}
x_186 = t_69;
t_187 = a2.f_6.clone();
{ let __nm_s = t_187;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_194 = x_186;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_188 = __f0.clone();
t_189 = k_strata_kernel_ui_line_problem_49f582c0_u(v_188, 0u8);
{ let __nm_s = t_189;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_193 = x_186;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_190 = __f0.clone();
t_191 = __nm_cat(&*(x_0.clone()), &*(Arc::<str>::from(": its confirmation ")));
t_192 = __nm_cat(&*(t_191), &*(v_190));
r_193 = { let mut __t = x_186; let __v = t_192; __nm_push("strata.kernel.ui.action_problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_194 = r_193;
}
_ => {
__nm_trap();
}
}
}
x_195 = r_194;
t_196 = a2.f_7.clone();
return k_strata_kernel_ui_outcome_problems_6479cc65_u(x_0, t_196, a3, x_195);
}

pub fn k_strata_kernel_ui_action_problems_80625eac_u_l_99(mut cp_101: Arc<str>, mut a0: Tstrata_types_UiField) -> u8 {
let mut t_100: Arc<str> = Arc::<str>::from("");
t_100 = a0.f_0.clone();
return __nm_seq(&*(t_100), &*(cp_101));
}

pub fn k_strata_kernel_ui_apply_a2dce99c_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SchemaChange) -> Tstd_Tuple2_19b4253f {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_6: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_12: Arc<str> = Arc::<str>::from("");
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_15: u8 = 0u8;
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_19: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_20: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_24: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_25: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_29: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_30: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_34: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_38: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_39: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_43: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_47: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_51: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_55: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_59: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_63: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_67: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_71: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_75: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_79: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_83: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_87: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_91: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_92: Arc<str> = Arc::<str>::from("");
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut t_94: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_95: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut t_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_99: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_100: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_104: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_105: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_109: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_110: Arc<str> = Arc::<str>::from("");
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut t_112: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_113: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut t_116: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_117: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut t_120: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_121: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_122: Arc<str> = Arc::<str>::from("");
let mut t_123: Arc<str> = Arc::<str>::from("");
let mut t_124: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_125: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_126: Arc<str> = Arc::<str>::from("");
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut t_128: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_129: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_130: Arc<str> = Arc::<str>::from("");
let mut t_131: Arc<str> = Arc::<str>::from("");
let mut t_132: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_133: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_134: Arc<str> = Arc::<str>::from("");
let mut t_135: Arc<str> = Arc::<str>::from("");
let mut t_136: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_137: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut t_138: Arc<str> = Arc::<str>::from("");
let mut t_139: Arc<str> = Arc::<str>::from("");
let mut t_140: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_141: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_142: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_143: Arc<str> = Arc::<str>::from("");
let mut t_144: Arc<str> = Arc::<str>::from("");
let mut t_145: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_146: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_147: Arc<str> = Arc::<str>::from("");
let mut t_148: Arc<str> = Arc::<str>::from("");
let mut t_149: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_150: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_151: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_152: Arc<str> = Arc::<str>::from("");
let mut t_153: Arc<str> = Arc::<str>::from("");
let mut t_154: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_155: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_156: Arc<str> = Arc::<str>::from("");
let mut t_157: Arc<str> = Arc::<str>::from("");
let mut t_158: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_159: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_160: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_161: Arc<str> = Arc::<str>::from("");
let mut t_162: Arc<str> = Arc::<str>::from("");
let mut t_163: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_164: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_165: Arc<str> = Arc::<str>::from("");
let mut t_166: Arc<str> = Arc::<str>::from("");
let mut t_167: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_168: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_169: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_170: Arc<str> = Arc::<str>::from("");
let mut t_171: Arc<str> = Arc::<str>::from("");
let mut t_172: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_173: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_174: Arc<str> = Arc::<str>::from("");
let mut t_175: Arc<str> = Arc::<str>::from("");
let mut t_176: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_177: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_178: u8 = 0u8;
let mut t_179: Arc<str> = Arc::<str>::from("");
let mut t_180: Arc<str> = Arc::<str>::from("");
let mut t_181: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_182: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_183: Arc<str> = Arc::<str>::from("");
let mut t_184: Arc<str> = Arc::<str>::from("");
let mut t_185: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_186: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_187: Arc<str> = Arc::<str>::from("");
let mut t_188: Arc<str> = Arc::<str>::from("");
let mut t_189: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_190: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_191: Arc<str> = Arc::<str>::from("");
let mut t_192: Arc<str> = Arc::<str>::from("");
let mut t_193: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_194: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_195: Arc<str> = Arc::<str>::from("");
let mut t_196: Arc<str> = Arc::<str>::from("");
let mut t_197: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_198: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_199: Arc<str> = Arc::<str>::from("");
let mut t_200: Arc<str> = Arc::<str>::from("");
let mut t_201: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_202: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_203: Arc<str> = Arc::<str>::from("");
let mut t_204: Arc<str> = Arc::<str>::from("");
let mut t_205: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_206: Arc<str> = Arc::<str>::from("");
let mut t_207: Arc<str> = Arc::<str>::from("");
let mut t_208: Arc<str> = Arc::<str>::from("");
let mut t_209: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_210: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_211: Arc<str> = Arc::<str>::from("");
let mut t_212: Arc<str> = Arc::<str>::from("");
let mut t_213: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_214: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_215: Arc<str> = Arc::<str>::from("");
let mut t_216: Arc<str> = Arc::<str>::from("");
let mut t_217: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_218: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_219: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_220: Arc<str> = Arc::<str>::from("");
let mut t_221: Arc<str> = Arc::<str>::from("");
let mut t_222: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_223: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_224: Arc<str> = Arc::<str>::from("");
let mut t_225: Arc<str> = Arc::<str>::from("");
let mut t_226: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_227: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_228: Arc<str> = Arc::<str>::from("");
let mut t_229: Arc<str> = Arc::<str>::from("");
let mut t_230: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_231: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_232: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_233: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_234: Arc<str> = Arc::<str>::from("");
let mut t_235: Arc<str> = Arc::<str>::from("");
let mut t_236: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_237: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_238: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_239: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_240: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_241: Arc<str> = Arc::<str>::from("");
let mut t_242: Arc<str> = Arc::<str>::from("");
let mut t_243: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_244: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_245: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_246: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_247: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_248: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_249: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_250: Arc<str> = Arc::<str>::from("");
let mut t_251: Arc<str> = Arc::<str>::from("");
let mut t_252: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_253: Arc<str> = Arc::<str>::from("");
let mut v_254: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_255: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut v_256: Tstd_Map_074347ad = Tstd_Map_074347ad::__nm_zero();
let mut r_257: Tstd_Map_074347ad = Tstd_Map_074347ad::__nm_zero();
let mut x_258: Tstd_Map_074347ad = Tstd_Map_074347ad::__nm_zero();
let mut t_259: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut x_260: Tstd_Map_074347ad = Tstd_Map_074347ad::__nm_zero();
let mut t_261: Arc<str> = Arc::<str>::from("");
let mut t_262: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_263: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_264: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_265: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_266: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_267: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_268: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_269: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_270: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_271: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_272: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_273: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_274: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_275: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_276: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_277: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_278: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_279: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_280: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_281: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_282: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_283: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_284: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_285: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_286: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_287: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_288: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_289: Arc<str> = Arc::<str>::from("");
let mut t_290: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut v_291: Tstd_Map_074347ad = Tstd_Map_074347ad::__nm_zero();
let mut t_292: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut r_293: u8 = 0u8;
let mut x_294: u8 = 0u8;
let mut t_295: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut v_296: Tstd_Map_074347ad = Tstd_Map_074347ad::__nm_zero();
let mut t_297: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut x_298: Tstd_Map_074347ad = Tstd_Map_074347ad::__nm_zero();
let mut t_299: Big = Big::default();
let mut t_300: Big = Big::default();
let mut t_301: u8 = 0u8;
let mut r_302: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut r_303: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut x_304: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_305: Arc<str> = Arc::<str>::from("");
let mut t_306: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_307: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_308: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_309: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_310: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_311: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_312: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_313: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_314: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_315: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_316: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_317: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_318: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_319: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_320: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_321: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_322: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_323: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_324: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_325: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_326: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_327: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_328: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_329: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_330: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_331: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_332: Arc<str> = Arc::<str>::from("");
let mut t_333: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_334: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_335: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_336: Arc<str> = Arc::<str>::from("");
let mut t_337: Arc<str> = Arc::<str>::from("");
let mut t_338: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_339: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_340: Arc<str> = Arc::<str>::from("");
let mut t_341: Arc<str> = Arc::<str>::from("");
let mut t_342: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_343: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_344: Arc<str> = Arc::<str>::from("");
let mut t_345: Arc<str> = Arc::<str>::from("");
let mut t_346: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_347: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_348: Arc<str> = Arc::<str>::from("");
let mut t_349: Arc<str> = Arc::<str>::from("");
let mut t_350: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_351: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
t_2 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(" is not a change of an interface element")));
t_4 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_3)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_4, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_5 = __f0.clone();
v_6 = __f1.clone();
t_7 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(" is not a change of an interface element")));
t_9 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_8)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_9, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
v_12 = __f2.clone();
v_13 = __f3.clone();
v_14 = __f4.clone();
v_15 = __f5.clone();
t_16 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_17 = __nm_cat(&*(t_16), &*(Arc::<str>::from(" is not a change of an interface element")));
t_18 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_17)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_18, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
t_21 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_22 = __nm_cat(&*(t_21), &*(Arc::<str>::from(" is not a change of an interface element")));
t_23 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_22)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_23, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_24 = __f0.clone();
v_25 = __f1.clone();
t_26 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_27 = __nm_cat(&*(t_26), &*(Arc::<str>::from(" is not a change of an interface element")));
t_28 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_27)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_28, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
t_31 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_32 = __nm_cat(&*(t_31), &*(Arc::<str>::from(" is not a change of an interface element")));
t_33 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_32)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_33, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_34 = __f0.clone();
t_35 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_36 = __nm_cat(&*(t_35), &*(Arc::<str>::from(" is not a change of an interface element")));
t_37 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_36)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_37, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_38 = __f0.clone();
v_39 = __f1.clone();
t_40 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_41 = __nm_cat(&*(t_40), &*(Arc::<str>::from(" is not a change of an interface element")));
t_42 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_41)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_42, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_43 = __f0.clone();
t_44 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_45 = __nm_cat(&*(t_44), &*(Arc::<str>::from(" is not a change of an interface element")));
t_46 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_45)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_46, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_47 = __f0.clone();
t_48 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_49 = __nm_cat(&*(t_48), &*(Arc::<str>::from(" is not a change of an interface element")));
t_50 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_49)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_50, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_51 = __f0.clone();
t_52 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_53 = __nm_cat(&*(t_52), &*(Arc::<str>::from(" is not a change of an interface element")));
t_54 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_53)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_54, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_55 = __f0.clone();
t_56 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_57 = __nm_cat(&*(t_56), &*(Arc::<str>::from(" is not a change of an interface element")));
t_58 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_57)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_58, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_59 = __f0.clone();
t_60 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_61 = __nm_cat(&*(t_60), &*(Arc::<str>::from(" is not a change of an interface element")));
t_62 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_61)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_62, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_63 = __f0.clone();
t_64 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_65 = __nm_cat(&*(t_64), &*(Arc::<str>::from(" is not a change of an interface element")));
t_66 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_65)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_66, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_67 = __f0.clone();
t_68 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_69 = __nm_cat(&*(t_68), &*(Arc::<str>::from(" is not a change of an interface element")));
t_70 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_69)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_70, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_71 = __f0.clone();
t_72 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_73 = __nm_cat(&*(t_72), &*(Arc::<str>::from(" is not a change of an interface element")));
t_74 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_73)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_74, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_75 = __f0.clone();
t_76 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_77 = __nm_cat(&*(t_76), &*(Arc::<str>::from(" is not a change of an interface element")));
t_78 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_77)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_78, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_79 = __f0.clone();
t_80 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_81 = __nm_cat(&*(t_80), &*(Arc::<str>::from(" is not a change of an interface element")));
t_82 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_81)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_82, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_83 = __f0.clone();
t_84 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_85 = __nm_cat(&*(t_84), &*(Arc::<str>::from(" is not a change of an interface element")));
t_86 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_85)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_86, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_87 = __f0.clone();
t_88 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_89 = __nm_cat(&*(t_88), &*(Arc::<str>::from(" is not a change of an interface element")));
t_90 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_89)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_90, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_91 = __f0.clone();
t_92 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_93 = __nm_cat(&*(t_92), &*(Arc::<str>::from(" is not a change of an interface element")));
t_94 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_93)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_94, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_95 = __f0.clone();
t_96 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_97 = __nm_cat(&*(t_96), &*(Arc::<str>::from(" is not a change of an interface element")));
t_98 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_97)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_98, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_99 = __f0.clone();
v_100 = __f1.clone();
t_101 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_102 = __nm_cat(&*(t_101), &*(Arc::<str>::from(" is not a change of an interface element")));
t_103 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_102)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_103, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_104 = __f0.clone();
v_105 = __f1.clone();
t_106 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_107 = __nm_cat(&*(t_106), &*(Arc::<str>::from(" is not a change of an interface element")));
t_108 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_107)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_108, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_109 = __f0.clone();
t_110 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_111 = __nm_cat(&*(t_110), &*(Arc::<str>::from(" is not a change of an interface element")));
t_112 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_111)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_112, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_113 = __f0.clone();
t_114 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_115 = __nm_cat(&*(t_114), &*(Arc::<str>::from(" is not a change of an interface element")));
t_116 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_115)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_116, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_117 = __f0.clone();
t_118 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_119 = __nm_cat(&*(t_118), &*(Arc::<str>::from(" is not a change of an interface element")));
t_120 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_119)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_120, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_121 = __f0.clone();
t_122 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_123 = __nm_cat(&*(t_122), &*(Arc::<str>::from(" is not a change of an interface element")));
t_124 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_123)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_124, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_125 = __f0.clone();
t_126 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_127 = __nm_cat(&*(t_126), &*(Arc::<str>::from(" is not a change of an interface element")));
t_128 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_127)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_128, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_129 = __f0.clone();
t_130 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_131 = __nm_cat(&*(t_130), &*(Arc::<str>::from(" is not a change of an interface element")));
t_132 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_131)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_132, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_133 = __f0.clone();
t_134 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_135 = __nm_cat(&*(t_134), &*(Arc::<str>::from(" is not a change of an interface element")));
t_136 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_135)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_136, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_137 = __f0.clone();
t_138 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_139 = __nm_cat(&*(t_138), &*(Arc::<str>::from(" is not a change of an interface element")));
t_140 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_139)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_140, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_141 = __f0.clone();
v_142 = __f1.clone();
t_143 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_144 = __nm_cat(&*(t_143), &*(Arc::<str>::from(" is not a change of an interface element")));
t_145 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_144)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_145, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_146 = __f0.clone();
t_147 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_148 = __nm_cat(&*(t_147), &*(Arc::<str>::from(" is not a change of an interface element")));
t_149 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_148)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_149, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_150 = __f0.clone();
v_151 = __f1.clone();
t_152 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_153 = __nm_cat(&*(t_152), &*(Arc::<str>::from(" is not a change of an interface element")));
t_154 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_153)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_154, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_155 = __f0.clone();
t_156 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_157 = __nm_cat(&*(t_156), &*(Arc::<str>::from(" is not a change of an interface element")));
t_158 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_157)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_158, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_159 = __f0.clone();
v_160 = __f1.clone();
t_161 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_162 = __nm_cat(&*(t_161), &*(Arc::<str>::from(" is not a change of an interface element")));
t_163 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_162)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_163, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_164 = __f0.clone();
t_165 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_166 = __nm_cat(&*(t_165), &*(Arc::<str>::from(" is not a change of an interface element")));
t_167 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_166)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_167, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_168 = __f0.clone();
v_169 = __f1.clone();
t_170 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_171 = __nm_cat(&*(t_170), &*(Arc::<str>::from(" is not a change of an interface element")));
t_172 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_171)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_172, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_173 = __f0.clone();
t_174 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_175 = __nm_cat(&*(t_174), &*(Arc::<str>::from(" is not a change of an interface element")));
t_176 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_175)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_176, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_177 = __f0.clone();
v_178 = __f1.clone();
t_179 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_180 = __nm_cat(&*(t_179), &*(Arc::<str>::from(" is not a change of an interface element")));
t_181 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_180)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_181, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_182 = __f0.clone();
t_183 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_184 = __nm_cat(&*(t_183), &*(Arc::<str>::from(" is not a change of an interface element")));
t_185 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_184)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_185, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_186 = __f0.clone();
t_187 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_188 = __nm_cat(&*(t_187), &*(Arc::<str>::from(" is not a change of an interface element")));
t_189 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_188)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_189, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_190 = __f0.clone();
t_191 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_192 = __nm_cat(&*(t_191), &*(Arc::<str>::from(" is not a change of an interface element")));
t_193 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_192)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_193, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_194 = __f0.clone();
t_195 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_196 = __nm_cat(&*(t_195), &*(Arc::<str>::from(" is not a change of an interface element")));
t_197 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_196)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_197, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_198 = __f0.clone();
t_199 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_200 = __nm_cat(&*(t_199), &*(Arc::<str>::from(" is not a change of an interface element")));
t_201 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_200)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_201, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_202 = __f0.clone();
t_203 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_204 = __nm_cat(&*(t_203), &*(Arc::<str>::from(" is not a change of an interface element")));
t_205 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_204)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_205, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_206 = __f0.clone();
t_207 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_208 = __nm_cat(&*(t_207), &*(Arc::<str>::from(" is not a change of an interface element")));
t_209 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_208)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_209, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_210 = __f0.clone();
t_211 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_212 = __nm_cat(&*(t_211), &*(Arc::<str>::from(" is not a change of an interface element")));
t_213 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_212)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_213, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_214 = __f0.clone();
t_215 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_216 = __nm_cat(&*(t_215), &*(Arc::<str>::from(" is not a change of an interface element")));
t_217 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_216)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_217, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_218 = __f0.clone();
v_219 = __f1.clone();
t_220 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_221 = __nm_cat(&*(t_220), &*(Arc::<str>::from(" is not a change of an interface element")));
t_222 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_221)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_222, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_223 = __f0.clone();
t_224 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_225 = __nm_cat(&*(t_224), &*(Arc::<str>::from(" is not a change of an interface element")));
t_226 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_225)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_226, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_227 = __f0.clone();
t_228 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_229 = __nm_cat(&*(t_228), &*(Arc::<str>::from(" is not a change of an interface element")));
t_230 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_229)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_230, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_231 = __f0.clone();
v_232 = __f1.clone();
v_233 = __f2.clone();
t_234 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_235 = __nm_cat(&*(t_234), &*(Arc::<str>::from(" is not a change of an interface element")));
t_236 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_235)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_236, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_237 = __f0.clone();
v_238 = __f1.clone();
v_239 = __f2.clone();
v_240 = __f3.clone();
t_241 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_242 = __nm_cat(&*(t_241), &*(Arc::<str>::from(" is not a change of an interface element")));
t_243 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_242)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_243, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_244 = __f0.clone();
v_245 = __f1.clone();
v_246 = __f2.clone();
v_247 = __f3.clone();
v_248 = __f4.clone();
v_249 = __f5.clone();
t_250 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_251 = __nm_cat(&*(t_250), &*(Arc::<str>::from(" is not a change of an interface element")));
t_252 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_251)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_252, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_253 = __f0.clone();
v_254 = __f1.clone();
t_255 = a0.f_20.clone();
{ let __nm_s = t_255;
match &*__nm_s.v {
__nm_Tstd_Option_edc7e578::C0 => {
r_257 = k_std_map_empty_b421d5ee();
}
__nm_Tstd_Option_edc7e578::C1(__f0) => {
v_256 = __f0.clone();
r_257 = v_256;
}
_ => {
__nm_trap();
}
}
}
x_258 = r_257;
t_259 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
x_260 = k_std_map_insert_bf87ebe7_u(t_259, x_258, v_253.clone(), v_254);
t_261 = __nm_cat(&*(Arc::<str>::from("define interface element ")), &*(v_253));
t_262 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_261)) };
t_263 = a0.f_0.clone();
t_264 = a0.f_1.clone();
t_265 = a0.f_2.clone();
t_266 = a0.f_3.clone();
t_267 = a0.f_4.clone();
t_268 = a0.f_5.clone();
t_269 = a0.f_6.clone();
t_270 = a0.f_7.clone();
t_271 = a0.f_8.clone();
t_272 = a0.f_9.clone();
t_273 = a0.f_10.clone();
t_274 = a0.f_11.clone();
t_275 = a0.f_12.clone();
t_276 = a0.f_13.clone();
t_277 = a0.f_14.clone();
t_278 = a0.f_15.clone();
t_279 = a0.f_16.clone();
t_280 = a0.f_17.clone();
t_281 = a0.f_18.clone();
t_282 = a0.f_19.clone();
t_283 = Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C1(x_260)) };
t_284 = a0.f_21.clone();
t_285 = a0.f_22.clone();
t_286 = a0.f_23.clone();
t_287 = a0.f_24.clone();
t_288 = Tstrata_types_TenantSchema { f_0: t_263, f_1: t_264, f_2: t_265, f_3: t_266, f_4: t_267, f_5: t_268, f_6: t_269, f_7: t_270, f_8: t_271, f_9: t_272, f_10: t_273, f_11: t_274, f_12: t_275, f_13: t_276, f_14: t_277, f_15: t_278, f_16: t_279, f_17: t_280, f_18: t_281, f_19: t_282, f_20: t_283, f_21: t_284, f_22: t_285, f_23: t_286, f_24: t_287 };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_262, f_1: t_288 };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_289 = __f0.clone();
t_290 = a0.f_20.clone();
{ let __nm_s = t_290;
match &*__nm_s.v {
__nm_Tstd_Option_edc7e578::C0 => {
r_293 = 0u8;
}
__nm_Tstd_Option_edc7e578::C1(__f0) => {
v_291 = __f0.clone();
t_292 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
r_293 = k_std_map_has_31559845_u(t_292, v_291, v_289.clone());
}
_ => {
__nm_trap();
}
}
}
x_294 = r_293;
t_295 = a0.f_20.clone();
{ let __nm_s = t_295;
match &*__nm_s.v {
__nm_Tstd_Option_edc7e578::C0 => {
r_303 = Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) };
}
__nm_Tstd_Option_edc7e578::C1(__f0) => {
v_296 = __f0.clone();
t_297 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
x_298 = k_std_map_remove_7860ebb6_u(t_297, v_296, v_289.clone());
t_299 = k_std_map_size_4db867b1(x_298.clone());
t_300 = Big::S(0i64);
t_301 = __nm_beq(t_299, t_300);
if (t_301) != 0 {
r_302 = Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) };
} else {
r_302 = Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C1(x_298)) };
}
r_303 = r_302;
}
_ => {
__nm_trap();
}
}
}
x_304 = r_303;
if (x_294) != 0 {
t_305 = __nm_cat(&*(Arc::<str>::from("remove interface element ")), &*(v_289));
t_306 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_305)) };
t_307 = a0.f_0.clone();
t_308 = a0.f_1.clone();
t_309 = a0.f_2.clone();
t_310 = a0.f_3.clone();
t_311 = a0.f_4.clone();
t_312 = a0.f_5.clone();
t_313 = a0.f_6.clone();
t_314 = a0.f_7.clone();
t_315 = a0.f_8.clone();
t_316 = a0.f_9.clone();
t_317 = a0.f_10.clone();
t_318 = a0.f_11.clone();
t_319 = a0.f_12.clone();
t_320 = a0.f_13.clone();
t_321 = a0.f_14.clone();
t_322 = a0.f_15.clone();
t_323 = a0.f_16.clone();
t_324 = a0.f_17.clone();
t_325 = a0.f_18.clone();
t_326 = a0.f_19.clone();
t_327 = a0.f_21.clone();
t_328 = a0.f_22.clone();
t_329 = a0.f_23.clone();
t_330 = a0.f_24.clone();
t_331 = Tstrata_types_TenantSchema { f_0: t_307, f_1: t_308, f_2: t_309, f_3: t_310, f_4: t_311, f_5: t_312, f_6: t_313, f_7: t_314, f_8: t_315, f_9: t_316, f_10: t_317, f_11: t_318, f_12: t_319, f_13: t_320, f_14: t_321, f_15: t_322, f_16: t_323, f_17: t_324, f_18: t_325, f_19: t_326, f_20: x_304, f_21: t_327, f_22: t_328, f_23: t_329, f_24: t_330 };
r_334 = Tstd_Tuple2_19b4253f { f_0: t_306, f_1: t_331 };
} else {
t_332 = __nm_cat(&*(Arc::<str>::from("no interface element ")), &*(v_289));
t_333 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_332)) };
r_334 = Tstd_Tuple2_19b4253f { f_0: t_333, f_1: a0 };
}
r_351 = r_334;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_335 = __f0.clone();
t_336 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_337 = __nm_cat(&*(t_336), &*(Arc::<str>::from(" is not a change of an interface element")));
t_338 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_337)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_338, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_339 = __f0.clone();
t_340 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_341 = __nm_cat(&*(t_340), &*(Arc::<str>::from(" is not a change of an interface element")));
t_342 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_341)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_342, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_343 = __f0.clone();
t_344 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_345 = __nm_cat(&*(t_344), &*(Arc::<str>::from(" is not a change of an interface element")));
t_346 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_345)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_346, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_347 = __f0.clone();
t_348 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_349 = __nm_cat(&*(t_348), &*(Arc::<str>::from(" is not a change of an interface element")));
t_350 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_349)) };
r_351 = Tstd_Tuple2_19b4253f { f_0: t_350, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
return r_351;
}

pub fn k_strata_kernel_ui_display_applies_8d387fe1_u(mut a0: Tstrata_types_UiDisplayType, mut a1: Tstrata_types_FieldType) -> u8 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_2: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_4: u64 = 0u64;
let mut v_5: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_6: u8 = 0u8;
let mut v_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_8: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_9: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_10: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_11: u64 = 0u64;
let mut v_12: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_13: u8 = 0u8;
let mut v_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_15: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_16: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_17: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_18: u64 = 0u64;
let mut v_19: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_20: u8 = 0u8;
let mut v_21: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_22: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_23: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_24: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_25: u64 = 0u64;
let mut v_26: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_27: u8 = 0u8;
let mut v_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_29: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_30: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_31: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_32: u64 = 0u64;
let mut v_33: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_34: u8 = 0u8;
let mut v_35: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_36: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_37: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_38: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_39: u64 = 0u64;
let mut v_40: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_41: u8 = 0u8;
let mut v_42: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_43: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_44: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_45: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_46: u64 = 0u64;
let mut v_47: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_48: u8 = 0u8;
let mut v_49: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_50: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_51: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_52: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_53: u64 = 0u64;
let mut v_54: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_55: u8 = 0u8;
let mut v_56: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_57: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_58: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_59: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_60: u64 = 0u64;
let mut v_61: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_62: u8 = 0u8;
let mut v_63: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_64: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_65: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_66: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_67: u64 = 0u64;
let mut v_68: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_69: u8 = 0u8;
let mut v_70: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_71: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_72: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_73: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_74: u64 = 0u64;
let mut v_75: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_76: u8 = 0u8;
let mut v_77: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_78: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_79: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_80: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_81: u64 = 0u64;
let mut v_82: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_83: u8 = 0u8;
let mut v_84: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_85: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_86: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_87: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_88: u64 = 0u64;
let mut v_89: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_90: u8 = 0u8;
let mut v_91: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_92: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_93: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_94: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_95: u64 = 0u64;
let mut v_96: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_97: u8 = 0u8;
let mut v_98: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_99: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_100: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_101: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_102: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_103: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_104: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_105: u64 = 0u64;
let mut v_106: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_107: u8 = 0u8;
let mut v_108: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_109: u64 = 0u64;
let mut v_110: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_111: u8 = 0u8;
let mut v_112: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_113: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_114: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_115: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_116: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_117: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_118: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_119: u64 = 0u64;
let mut v_120: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_121: u8 = 0u8;
let mut v_122: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_123: u64 = 0u64;
let mut v_124: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_125: u8 = 0u8;
let mut v_126: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_127: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_128: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_129: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_130: u64 = 0u64;
let mut v_131: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_132: u8 = 0u8;
let mut v_133: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_134: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_135: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_136: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_137: u64 = 0u64;
let mut v_138: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_139: u8 = 0u8;
let mut v_140: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_141: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_142: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_143: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_144: u64 = 0u64;
let mut v_145: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_146: u8 = 0u8;
let mut v_147: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_148: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_149: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_150: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_151: u64 = 0u64;
let mut v_152: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_153: u8 = 0u8;
let mut v_154: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_155: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_156: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_157: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_158: u64 = 0u64;
let mut v_159: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_160: u8 = 0u8;
let mut r_161: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_UiDisplayType::C0 => {
{ let __nm_s = a1;
match &*__nm_s.v {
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
v_0 = __f0.clone();
v_1 = __f1.clone();
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_2 = __f0.clone();
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
v_5 = __f2.clone();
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
match &*__nm_s.v {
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
v_7 = __f0.clone();
v_8 = __f1.clone();
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_9 = __f0.clone();
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
v_12 = __f2.clone();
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
match &*__nm_s.v {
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
v_14 = __f0.clone();
v_15 = __f1.clone();
r_20 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_16 = __f0.clone();
r_20 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
v_19 = __f2.clone();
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
match &*__nm_s.v {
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
v_21 = __f0.clone();
v_22 = __f1.clone();
r_27 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_23 = __f0.clone();
r_27 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_24 = __f0.clone();
v_25 = __f1.clone();
v_26 = __f2.clone();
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
match &*__nm_s.v {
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
v_28 = __f0.clone();
v_29 = __f1.clone();
r_34 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_30 = __f0.clone();
r_34 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_31 = __f0.clone();
v_32 = __f1.clone();
v_33 = __f2.clone();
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
match &*__nm_s.v {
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
v_35 = __f0.clone();
v_36 = __f1.clone();
r_41 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_37 = __f0.clone();
r_41 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_38 = __f0.clone();
v_39 = __f1.clone();
v_40 = __f2.clone();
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
match &*__nm_s.v {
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
v_42 = __f0.clone();
v_43 = __f1.clone();
r_48 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_44 = __f0.clone();
r_48 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_45 = __f0.clone();
v_46 = __f1.clone();
v_47 = __f2.clone();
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
match &*__nm_s.v {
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
v_49 = __f0.clone();
v_50 = __f1.clone();
r_55 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_51 = __f0.clone();
r_55 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_52 = __f0.clone();
v_53 = __f1.clone();
v_54 = __f2.clone();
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
match &*__nm_s.v {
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
v_56 = __f0.clone();
v_57 = __f1.clone();
r_62 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_58 = __f0.clone();
r_62 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_59 = __f0.clone();
v_60 = __f1.clone();
v_61 = __f2.clone();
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
match &*__nm_s.v {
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
v_63 = __f0.clone();
v_64 = __f1.clone();
r_69 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_65 = __f0.clone();
r_69 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_66 = __f0.clone();
v_67 = __f1.clone();
v_68 = __f2.clone();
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
match &*__nm_s.v {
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
v_70 = __f0.clone();
v_71 = __f1.clone();
r_76 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_72 = __f0.clone();
r_76 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_73 = __f0.clone();
v_74 = __f1.clone();
v_75 = __f2.clone();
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
match &*__nm_s.v {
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
v_77 = __f0.clone();
v_78 = __f1.clone();
r_83 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_79 = __f0.clone();
r_83 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_80 = __f0.clone();
v_81 = __f1.clone();
v_82 = __f2.clone();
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
match &*__nm_s.v {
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
v_84 = __f0.clone();
v_85 = __f1.clone();
r_90 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_86 = __f0.clone();
r_90 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_87 = __f0.clone();
v_88 = __f1.clone();
v_89 = __f2.clone();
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
match &*__nm_s.v {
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
v_91 = __f0.clone();
v_92 = __f1.clone();
r_97 = 1u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_93 = __f0.clone();
r_97 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_94 = __f0.clone();
v_95 = __f1.clone();
v_96 = __f2.clone();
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
match &*__nm_s.v {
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
v_98 = __f0.clone();
v_99 = __f1.clone();
r_111 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_100 = __f0.clone();
{ let __nm_s = v_100;
match &*__nm_s.v {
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
v_101 = __f0.clone();
v_102 = __f1.clone();
r_107 = 1u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_103 = __f0.clone();
r_107 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_104 = __f0.clone();
v_105 = __f1.clone();
v_106 = __f2.clone();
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
v_108 = __f0.clone();
v_109 = __f1.clone();
v_110 = __f2.clone();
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
match &*__nm_s.v {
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
v_112 = __f0.clone();
v_113 = __f1.clone();
r_125 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_114 = __f0.clone();
{ let __nm_s = v_114;
match &*__nm_s.v {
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
v_115 = __f0.clone();
v_116 = __f1.clone();
r_121 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_117 = __f0.clone();
r_121 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_118 = __f0.clone();
v_119 = __f1.clone();
v_120 = __f2.clone();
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
v_122 = __f0.clone();
v_123 = __f1.clone();
v_124 = __f2.clone();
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
match &*__nm_s.v {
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
v_126 = __f0.clone();
v_127 = __f1.clone();
r_132 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_128 = __f0.clone();
r_132 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_129 = __f0.clone();
v_130 = __f1.clone();
v_131 = __f2.clone();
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
match &*__nm_s.v {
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
v_133 = __f0.clone();
v_134 = __f1.clone();
r_139 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_135 = __f0.clone();
r_139 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_136 = __f0.clone();
v_137 = __f1.clone();
v_138 = __f2.clone();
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
match &*__nm_s.v {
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
v_140 = __f0.clone();
v_141 = __f1.clone();
r_146 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_142 = __f0.clone();
r_146 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_143 = __f0.clone();
v_144 = __f1.clone();
v_145 = __f2.clone();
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
match &*__nm_s.v {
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
v_147 = __f0.clone();
v_148 = __f1.clone();
r_153 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_149 = __f0.clone();
r_153 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_150 = __f0.clone();
v_151 = __f1.clone();
v_152 = __f2.clone();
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
match &*__nm_s.v {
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
v_154 = __f0.clone();
v_155 = __f1.clone();
r_160 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_156 = __f0.clone();
r_160 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_157 = __f0.clone();
v_158 = __f1.clone();
v_159 = __f2.clone();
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

pub fn k_strata_kernel_ui_element_745b5b04_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<str>) -> Tstd_Option_1fb2d2eb {
let mut t_0: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut v_1: Tstd_Map_074347ad = Tstd_Map_074347ad::__nm_zero();
let mut t_2: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut r_3: Tstd_Option_1fb2d2eb = Tstd_Option_1fb2d2eb::__nm_zero();
t_0 = a0.f_20.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_edc7e578::C0 => {
r_3 = Tstd_Option_1fb2d2eb { v: Arc::new(__nm_Tstd_Option_1fb2d2eb::C0) };
}
__nm_Tstd_Option_edc7e578::C1(__f0) => {
v_1 = __f0.clone();
t_2 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
r_3 = k_std_map_get_d3b2bf26_u(t_2, v_1, a1);
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_ui_elements_69a404f6(mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Tstd_Tuple2_8c469107>> {
let mut t_0: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut v_1: Tstd_Map_074347ad = Tstd_Map_074347ad::__nm_zero();
let mut r_2: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
t_0 = a0.f_20.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_edc7e578::C0 => {
r_2 = Arc::new(Vec::<Tstd_Tuple2_8c469107>::new());
}
__nm_Tstd_Option_edc7e578::C1(__f0) => {
v_1 = __f0.clone();
r_2 = k_std_map_entries_c6eef0b2(v_1);
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

pub fn k_strata_kernel_ui_form_problems_98cf43fe_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<str>, mut a2: Tstrata_types_UiForm, mut a3: Tstd_Map_2c3f6fe4, mut a4: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut x_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut x_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: u8 = 0u8;
let mut t_6: u8 = 0u8;
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut r_11: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_12: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_13: Tstd_Option_c8e7db2b = Tstd_Option_c8e7db2b::__nm_zero();
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut v_17: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_18: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_19: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_20: Arc<Vec<Tstrata_types_UiField>> = Arc::new(Vec::new());
let mut t_21: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_22: Tstd_Tuple2_40db81b6 = Tstd_Tuple2_40db81b6::__nm_zero();
let mut t_23: Tstd_Tuple2_40db81b6 = Tstd_Tuple2_40db81b6::__nm_zero();
let mut t_24: Tstrata_types_UiField = Tstrata_types_UiField::__nm_zero();
let mut t_25: u64 = 0u64;
let mut t_26: u64 = 0u64;
let mut t_28: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_29: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut x_31: u8 = 0u8;
let mut t_32: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_33: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut x_35: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: u8 = 0u8;
let mut t_38: u8 = 0u8;
let mut t_39: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut r_45: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_46: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut r_52: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_53: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_54: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_55: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: u8 = 0u8;
let mut t_58: u8 = 0u8;
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut r_68: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_69: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_70: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut t_72: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut r_80: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_81: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_82: Tstrata_types_UiControl = Tstrata_types_UiControl::__nm_zero();
let mut r_83: u8 = 0u8;
let mut x_84: u8 = 0u8;
let mut t_85: Tstd_Option_7b468963 = Tstd_Option_7b468963::__nm_zero();
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Arc<str> = Arc::<str>::from("");
let mut r_91: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_92: Arc<Vec<Tstrata_types_UiOption>> = Arc::new(Vec::new());
let mut t_93: Big = Big::default();
let mut t_94: Big = Big::default();
let mut t_95: u8 = 0u8;
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut t_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut r_101: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: Arc<str> = Arc::<str>::from("");
let mut t_104: Arc<str> = Arc::<str>::from("");
let mut t_105: Arc<str> = Arc::<str>::from("");
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut r_107: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_108: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_109: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_110: Tstd_Tuple2_40db81b6 = Tstd_Tuple2_40db81b6::__nm_zero();
let mut x_111: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_112: Arc<str> = Arc::<str>::from("");
let mut t_113: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut t_116: Arc<str> = Arc::<str>::from("");
let mut r_117: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_118: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_119: Tstrata_types_UiOutcome = Tstrata_types_UiOutcome::__nm_zero();
x_0 = __nm_cat(&*(Arc::<str>::from("form ")), &*(a1.clone()));
t_1 = a2.f_1.clone();
x_2 = t_1.f_0.clone();
t_3 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_4 = a2.f_0.clone();
t_5 = k_std_map_has_c9e11118_u(t_3, a3.clone(), t_4);
t_6 = ((t_5) ^ (1u8));
if (t_6) != 0 {
t_7 = __nm_cat(&*(x_0.clone()), &*(Arc::<str>::from(": is on ")));
t_8 = a2.f_0.clone();
t_9 = __nm_cat(&*(t_7), &*(t_8));
t_10 = __nm_cat(&*(t_9), &*(Arc::<str>::from(", which is not a screen of the tenant")));
r_11 = { let mut __t = a4; let __v = t_10; __nm_push("strata.kernel.ui.form_problems", &mut __t, __v); __t };
} else {
r_11 = a4;
}
x_12 = r_11;
x_13 = k_strata_kernel_ui_operation_inputs_b2700ed8_u(a0, x_2.clone());
{ let __nm_s = x_13.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c8e7db2b::C0 => {
t_14 = __nm_cat(&*(x_0.clone()), &*(Arc::<str>::from(": invokes operation ")));
t_15 = __nm_cat(&*(t_14), &*(x_2.clone()));
t_16 = __nm_cat(&*(t_15), &*(Arc::<str>::from(", which the tenant does not define")));
r_18 = { let mut __t = x_12; let __v = t_16; __nm_push("strata.kernel.ui.form_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_c8e7db2b::C1(__f0) => {
v_17 = __f0.clone();
r_18 = x_12;
}
_ => {
__nm_trap();
}
}
}
x_19 = r_18;
t_20 = a2.f_2.clone();
t_21 = k_std_set_empty_f00da84b();
t_22 = Tstd_Tuple2_40db81b6 { f_0: t_21, f_1: x_19 };
t_23 = t_22;
t_25 = 0u64;
t_26 = (t_20.len() as u64);
'l_L_27: loop {
__nm_tick("strata.kernel.ui.form_problems");
if ((((t_25) >= (t_26)) as u8)) != 0 {
break 'l_L_27;
} else {
}
t_24 = t_20[__nm_ix(t_25)].clone();
t_28 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_29 = t_23.f_0.clone();
t_30 = t_24.f_0.clone();
x_31 = k_std_set_has_d3ea80de_u(t_28, t_29, t_30);
t_32 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_33 = t_23.f_0.clone();
t_34 = t_24.f_0.clone();
x_35 = k_std_set_insert_9d1a40e7_u(t_32, t_33, t_34);
t_36 = t_24.f_0.clone();
t_37 = k_strata_kernel_ui_is_name_a843a340(t_36);
t_38 = ((t_37) ^ (1u8));
if (t_38) != 0 {
t_39 = t_23.f_1.clone();
t_40 = __nm_cat(&*(Arc::<str>::from("form ")), &*(a1.clone()));
t_41 = __nm_cat(&*(t_40), &*(Arc::<str>::from(", field ")));
t_42 = t_24.f_0.clone();
t_43 = __nm_cat(&*(t_41), &*(t_42));
t_44 = __nm_cat(&*(t_43), &*(Arc::<str>::from(": the name is not a name")));
r_45 = { let mut __t = t_39; let __v = t_44; __nm_push("strata.kernel.ui.form_problems", &mut __t, __v); __t };
} else {
r_45 = t_23.f_1.clone();
}
x_46 = r_45;
if (x_31) != 0 {
t_47 = __nm_cat(&*(Arc::<str>::from("form ")), &*(a1.clone()));
t_48 = __nm_cat(&*(t_47), &*(Arc::<str>::from(", field ")));
t_49 = t_24.f_0.clone();
t_50 = __nm_cat(&*(t_48), &*(t_49));
t_51 = __nm_cat(&*(t_50), &*(Arc::<str>::from(": two fields have this name")));
r_52 = { let mut __t = x_46; let __v = t_51; __nm_push("strata.kernel.ui.form_problems", &mut __t, __v); __t };
} else {
r_52 = x_46;
}
x_53 = r_52;
{ let __nm_s = x_13.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c8e7db2b::C0 => {
r_69 = x_53;
}
__nm_Tstd_Option_c8e7db2b::C1(__f0) => {
v_54 = __f0.clone();
t_55 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_56 = t_24.f_1.clone();
t_57 = k_std_set_has_d3ea80de_u(t_55, v_54, t_56);
t_58 = ((t_57) ^ (1u8));
if (t_58) != 0 {
t_59 = __nm_cat(&*(Arc::<str>::from("form ")), &*(a1.clone()));
t_60 = __nm_cat(&*(t_59), &*(Arc::<str>::from(", field ")));
t_61 = t_24.f_0.clone();
t_62 = __nm_cat(&*(t_60), &*(t_61));
t_63 = __nm_cat(&*(t_62), &*(Arc::<str>::from(": fills ")));
t_64 = t_24.f_1.clone();
t_65 = __nm_cat(&*(t_63), &*(t_64));
t_66 = __nm_cat(&*(t_65), &*(Arc::<str>::from(", which is not an input of operation ")));
t_67 = __nm_cat(&*(t_66), &*(x_2.clone()));
r_68 = { let mut __t = x_53; let __v = t_67; __nm_push("strata.kernel.ui.form_problems", &mut __t, __v); __t };
} else {
r_68 = x_53;
}
r_69 = r_68;
}
_ => {
__nm_trap();
}
}
}
x_70 = r_69;
t_71 = t_24.f_2.clone();
t_72 = k_strata_kernel_ui_line_problem_49f582c0_u(t_71, 0u8);
{ let __nm_s = t_72;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_80 = x_70;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_73 = __f0.clone();
t_74 = __nm_cat(&*(Arc::<str>::from("form ")), &*(a1.clone()));
t_75 = __nm_cat(&*(t_74), &*(Arc::<str>::from(", field ")));
t_76 = t_24.f_0.clone();
t_77 = __nm_cat(&*(t_75), &*(t_76));
t_78 = __nm_cat(&*(t_77), &*(Arc::<str>::from(": its label ")));
t_79 = __nm_cat(&*(t_78), &*(v_73));
r_80 = { let mut __t = x_70; let __v = t_79; __nm_push("strata.kernel.ui.form_problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_81 = r_80;
t_82 = t_24.f_3.clone();
{ let __nm_s = t_82;
match &*__nm_s.v {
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
t_85 = t_24.f_4.clone();
{ let __nm_s = t_85;
match &*__nm_s.v {
__nm_Tstd_Option_7b468963::C0 => {
if (x_84) != 0 {
t_86 = __nm_cat(&*(Arc::<str>::from("form ")), &*(a1.clone()));
t_87 = __nm_cat(&*(t_86), &*(Arc::<str>::from(", field ")));
t_88 = t_24.f_0.clone();
t_89 = __nm_cat(&*(t_87), &*(t_88));
t_90 = __nm_cat(&*(t_89), &*(Arc::<str>::from(": a select or radio has choices")));
r_91 = { let mut __t = x_81; let __v = t_90; __nm_push("strata.kernel.ui.form_problems", &mut __t, __v); __t };
} else {
r_91 = x_81;
}
r_108 = r_91;
}
__nm_Tstd_Option_7b468963::C1(__f0) => {
v_92 = __f0.clone();
if (x_84) != 0 {
t_93 = __nm_bofu((((v_92.len() as u64)) as u128));
t_94 = Big::S(0i64);
t_95 = __nm_beq(t_93, t_94);
if (t_95) != 0 {
t_96 = __nm_cat(&*(Arc::<str>::from("form ")), &*(a1.clone()));
t_97 = __nm_cat(&*(t_96), &*(Arc::<str>::from(", field ")));
t_98 = t_24.f_0.clone();
t_99 = __nm_cat(&*(t_97), &*(t_98));
t_100 = __nm_cat(&*(t_99), &*(Arc::<str>::from(": a select or radio has choices")));
r_101 = { let mut __t = x_81; let __v = t_100; __nm_push("strata.kernel.ui.form_problems", &mut __t, __v); __t };
} else {
r_101 = x_81;
}
r_107 = r_101;
} else {
t_102 = __nm_cat(&*(Arc::<str>::from("form ")), &*(a1.clone()));
t_103 = __nm_cat(&*(t_102), &*(Arc::<str>::from(", field ")));
t_104 = t_24.f_0.clone();
t_105 = __nm_cat(&*(t_103), &*(t_104));
t_106 = __nm_cat(&*(t_105), &*(Arc::<str>::from(": only a select or radio has choices")));
r_107 = { let mut __t = x_81; let __v = t_106; __nm_push("strata.kernel.ui.form_problems", &mut __t, __v); __t };
}
r_108 = r_107;
}
_ => {
__nm_trap();
}
}
}
x_109 = r_108;
t_23 = Tstd_Tuple2_40db81b6 { f_0: x_35, f_1: x_109 };
t_25 = (t_25).wrapping_add(1u64);
}
x_110 = t_23;
x_111 = x_110.f_1.clone();
t_112 = a2.f_3.clone();
t_113 = k_strata_kernel_ui_line_problem_49f582c0_u(t_112, 0u8);
{ let __nm_s = t_113;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_117 = x_111;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_114 = __f0.clone();
t_115 = __nm_cat(&*(x_0.clone()), &*(Arc::<str>::from(": its button label ")));
t_116 = __nm_cat(&*(t_115), &*(v_114));
r_117 = { let mut __t = x_111; let __v = t_116; __nm_push("strata.kernel.ui.form_problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_118 = r_117;
t_119 = a2.f_4.clone();
return k_strata_kernel_ui_outcome_problems_6479cc65_u(x_0, t_119, a3, x_118);
}

pub fn k_strata_kernel_ui_forms_ec3a4667(mut a0: Tstrata_types_TenantSchema) -> Tstd_Map_194482bc {
let mut t_0: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_194482bc = Tstd_Map_194482bc::__nm_zero();
let mut t_2: Tstd_Map_194482bc = Tstd_Map_194482bc::__nm_zero();
let mut t_3: Tstd_Tuple2_8c469107 = Tstd_Tuple2_8c469107::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_8: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut v_9: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut t_10: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut v_12: Tstrata_types_UiAction = Tstrata_types_UiAction::__nm_zero();
let mut v_13: Tstrata_types_UiLiveBinding = Tstrata_types_UiLiveBinding::__nm_zero();
let mut v_14: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut v_15: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut r_16: Tstd_Map_194482bc = Tstd_Map_194482bc::__nm_zero();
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
t_7 = t_3.f_1.clone();
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstrata_types_UiElement::C0(__f0) => {
v_8 = __f0.clone();
r_16 = t_2;
}
__nm_Tstrata_types_UiElement::C1(__f0) => {
v_9 = __f0.clone();
t_10 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_11 = t_3.f_0.clone();
r_16 = k_std_map_insert_bdf083fa_u(t_10, t_2, t_11, v_9);
}
__nm_Tstrata_types_UiElement::C2(__f0) => {
v_12 = __f0.clone();
r_16 = t_2;
}
__nm_Tstrata_types_UiElement::C3(__f0) => {
v_13 = __f0.clone();
r_16 = t_2;
}
__nm_Tstrata_types_UiElement::C4(__f0) => {
v_14 = __f0.clone();
r_16 = t_2;
}
__nm_Tstrata_types_UiElement::C5(__f0) => {
v_15 = __f0.clone();
r_16 = t_2;
}
_ => {
__nm_trap();
}
}
}
t_2 = r_16;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

pub fn k_strata_kernel_ui_is_name_a843a340(mut a0: Arc<str>) -> u8 {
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
t_1 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
t_2 = __nm_blt(t_0, t_1);
if (t_2) != 0 {
r_18 = 0u8;
} else {
t_3 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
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
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut v_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_3: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_5: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_6: Arc<str> = Arc::<str>::from("");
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
let mut v_65: Arc<str> = Arc::<str>::from("");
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
let mut v_85: Arc<str> = Arc::<str>::from("");
let mut v_86: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_87: Arc<str> = Arc::<str>::from("");
let mut v_88: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_89: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_90: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_91: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_92: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_2 = __f0.clone();
v_3 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
v_6 = __f2.clone();
v_7 = __f3.clone();
v_8 = __f4.clone();
v_9 = __f5.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_16 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_19 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_20 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_21 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_22 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_23 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_24 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_25 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_26 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_27 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_28 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_29 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_30 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_31 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_32 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_33 = __f0.clone();
v_34 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_35 = __f0.clone();
v_36 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_37 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_38 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_39 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_40 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_41 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_42 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_43 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_44 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_45 = __f0.clone();
v_46 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_47 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_48 = __f0.clone();
v_49 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_50 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_51 = __f0.clone();
v_52 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_53 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_54 = __f0.clone();
v_55 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_56 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_57 = __f0.clone();
v_58 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_59 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_60 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_61 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_62 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_63 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_64 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_65 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_66 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_67 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_68 = __f0.clone();
v_69 = __f1.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_70 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_71 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_72 = __f0.clone();
v_73 = __f1.clone();
v_74 = __f2.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_75 = __f0.clone();
v_76 = __f1.clone();
v_77 = __f2.clone();
v_78 = __f3.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_79 = __f0.clone();
v_80 = __f1.clone();
v_81 = __f2.clone();
v_82 = __f3.clone();
v_83 = __f4.clone();
v_84 = __f5.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_85 = __f0.clone();
v_86 = __f1.clone();
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_87 = __f0.clone();
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_88 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_89 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_90 = __f0.clone();
r_92 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_91 = __f0.clone();
r_92 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_92;
}

pub fn k_strata_kernel_ui_line_problem_49f582c0_u(mut a0: Arc<str>, mut a1: u8) -> Tstd_Option_ac72a09a {
let mut t_0: u8 = 0u8;
let mut t_1: Arc<str> = Arc::<str>::from("");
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
t_2 = __nm_bofu(((__nm_sblen(&*(t_1))) as u128));
t_3 = Big::S(0i64);
t_4 = __nm_beq(t_2, t_3);
t_5 = ((t_0) & (t_4));
if (t_5) != 0 {
r_16 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("is empty"))) };
} else {
t_9 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_ui_line_problem_49f582c0_u_l_6(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
t_10 = k_std_str_any_chars_0109a723_u(a0.clone(), t_9);
if (t_10) != 0 {
r_15 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("has a line break"))) };
} else {
t_11 = k_strata_kernel_ui_MAX_TEXT_d209a6bf(0u8);
t_12 = __nm_bofu(((__nm_sblen(&*(a0))) as u128));
t_13 = __nm_blt(t_11, t_12);
if (t_13) != 0 {
r_14 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("is longer than 200 bytes"))) };
} else {
r_14 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_15 = r_14;
}
r_16 = r_15;
}
return r_16;
}

pub fn k_strata_kernel_ui_line_problem_49f582c0_u_l_6(mut a0: u32) -> u8 {
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
t_7 = (((a0) == (13u32)) as u8);
t_8 = (((a0) == (10u32)) as u8);
return ((t_7) | (t_8));
}

pub fn k_strata_kernel_ui_live_problems_e534179e_u(mut a0: Arc<str>, mut a1: Tstrata_types_UiLiveBinding, mut a2: Tstd_Map_2c3f6fe4, mut a3: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut x_0: Arc<str> = Arc::<str>::from("");
let mut x_1: Arc<str> = Arc::<str>::from("");
let mut x_2: Tstrata_types_UiLiveEvent = Tstrata_types_UiLiveEvent::__nm_zero();
let mut x_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_4: u8 = 0u8;
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: u8 = 0u8;
let mut t_7: u8 = 0u8;
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut r_11: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_12: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_13: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: u64 = 0u64;
let mut t_16: u64 = 0u64;
let mut t_20: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_21: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_22: u8 = 0u8;
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut r_27: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_28: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_29: Big = Big::default();
let mut t_30: Big = Big::default();
let mut t_31: u8 = 0u8;
let mut t_32: u8 = 0u8;
let mut t_33: u8 = 0u8;
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut r_35: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut t_38: u8 = 0u8;
let mut t_39: u8 = 0u8;
let mut t_40: u8 = 0u8;
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut r_42: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_43: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
x_0 = __nm_cat(&*(Arc::<str>::from("live binding ")), &*(a0));
x_1 = a1.f_0.clone();
x_2 = a1.f_1.clone();
x_3 = a1.f_2.clone();
x_4 = a1.f_3.clone();
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = k_std_map_has_c9e11118_u(t_5, a2, x_1.clone());
t_7 = ((t_6) ^ (1u8));
if (t_7) != 0 {
t_8 = __nm_cat(&*(x_0.clone()), &*(Arc::<str>::from(": is on ")));
t_9 = __nm_cat(&*(t_8), &*(x_1));
t_10 = __nm_cat(&*(t_9), &*(Arc::<str>::from(", which is not a screen of the tenant")));
r_11 = { let mut __t = a3; let __v = t_10; __nm_push("strata.kernel.ui.live_problems", &mut __t, __v); __t };
} else {
r_11 = a3;
}
x_12 = r_11;
{ let __nm_s = x_2;
match &*__nm_s.v {
__nm_Tstrata_types_UiLiveEvent::C0 => {
t_13 = x_12;
t_15 = 0u64;
t_16 = (x_3.len() as u64);
'l_L_17: loop {
__nm_tick("strata.kernel.ui.live_problems");
if ((((t_15) >= (t_16)) as u8)) != 0 {
break 'l_L_17;
} else {
}
t_14 = x_3[__nm_ix(t_15)].clone();
t_20 = { let __c0 = t_14.clone(); (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_ui_live_problems_e534179e_u_l_18(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_21 = k_strata_kernel_ui_NOTICE_KINDS_269dba88(0u8);
t_22 = k_std_array_any_2cbde623_u(t_20, t_21);
if (t_22) != 0 {
r_27 = t_13;
} else {
t_23 = __nm_cat(&*(x_0.clone()), &*(Arc::<str>::from(": listens to the notice kind ")));
t_24 = k_strata_kernel_debug_str_366768f8(t_14);
t_25 = __nm_cat(&*(t_23), &*(t_24));
t_26 = __nm_cat(&*(t_25), &*(Arc::<str>::from(", which the live protocol does not have")));
r_27 = { let mut __t = t_13; let __v = t_26; __nm_push("strata.kernel.ui.live_problems", &mut __t, __v); __t };
}
t_13 = r_27;
t_15 = (t_15).wrapping_add(1u64);
}
x_28 = t_13;
t_29 = __nm_bofu((((x_3.len() as u64)) as u128));
t_30 = Big::S(0i64);
t_31 = __nm_beq(t_29, t_30);
t_32 = ((x_4) ^ (1u8));
t_33 = ((t_31) & (t_32));
if (t_33) != 0 {
t_34 = __nm_cat(&*(x_0), &*(Arc::<str>::from(": listens to no notice")));
r_35 = { let mut __t = x_28; let __v = t_34; __nm_push("strata.kernel.ui.live_problems", &mut __t, __v); __t };
} else {
r_35 = x_28;
}
r_43 = r_35;
}
__nm_Tstrata_types_UiLiveEvent::C1 => {
t_36 = __nm_bofu((((x_3.len() as u64)) as u128));
t_37 = Big::S(0i64);
t_38 = __nm_beq(t_36, t_37);
t_39 = ((t_38) ^ (1u8));
t_40 = ((t_39) | (x_4));
if (t_40) != 0 {
t_41 = __nm_cat(&*(x_0), &*(Arc::<str>::from(": the end of a session is no notice, and names no notice kind or object")));
r_42 = { let mut __t = x_12; let __v = t_41; __nm_push("strata.kernel.ui.live_problems", &mut __t, __v); __t };
} else {
r_42 = x_12;
}
r_43 = r_42;
}
_ => {
__nm_trap();
}
}
}
return r_43;
}

pub fn k_strata_kernel_ui_live_problems_e534179e_u_l_18(mut cp_19: Arc<str>, mut a0: Arc<str>) -> u8 {
return __nm_seq(&*(a0), &*(cp_19));
}

pub fn k_strata_kernel_ui_message_problems_3e8749d8_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<str>, mut a2: Tstrata_types_UiErrorMessage, mut a3: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut x_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut r_7: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_8: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_10: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut t_15: Tstd_Option_1fb2d2eb = Tstd_Option_1fb2d2eb::__nm_zero();
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut v_19: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_20: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut v_24: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut v_25: Tstrata_types_UiAction = Tstrata_types_UiAction::__nm_zero();
let mut v_26: Tstrata_types_UiLiveBinding = Tstrata_types_UiLiveBinding::__nm_zero();
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut v_30: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut v_34: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut r_38: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_39: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_40: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
x_0 = __nm_cat(&*(Arc::<str>::from("error message ")), &*(a1));
t_1 = a2.f_2.clone();
t_2 = k_std_str_trim_f3b21b62(t_1);
t_3 = __nm_bofu(((__nm_sblen(&*(t_2))) as u128));
t_4 = Big::S(0i64);
t_5 = __nm_beq(t_3, t_4);
if (t_5) != 0 {
t_6 = __nm_cat(&*(x_0.clone()), &*(Arc::<str>::from(": has no text")));
r_7 = { let mut __t = a3; let __v = t_6; __nm_push("strata.kernel.ui.message_problems", &mut __t, __v); __t };
} else {
r_7 = a3;
}
x_8 = r_7;
t_9 = a2.f_5.clone();
t_10 = x_8;
t_12 = 0u64;
t_13 = (t_9.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.ui.message_problems");
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = t_9[__nm_ix(t_12)].clone();
t_15 = k_strata_kernel_ui_element_745b5b04_u(a0.clone(), t_11.clone());
{ let __nm_s = t_15;
match &*__nm_s.v {
__nm_Tstd_Option_1fb2d2eb::C0 => {
t_16 = __nm_cat(&*(x_0.clone()), &*(Arc::<str>::from(": applies to ")));
t_17 = __nm_cat(&*(t_16), &*(t_11));
t_18 = __nm_cat(&*(t_17), &*(Arc::<str>::from(", which is not a form or an action of the tenant")));
r_39 = { let mut __t = t_10; let __v = t_18; __nm_push("strata.kernel.ui.message_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_1fb2d2eb::C1(__f0) => {
v_19 = __f0.clone();
{ let __nm_s = v_19;
match &*__nm_s.v {
__nm_Tstrata_types_UiElement::C0(__f0) => {
v_20 = __f0.clone();
t_21 = __nm_cat(&*(x_0.clone()), &*(Arc::<str>::from(": applies to ")));
t_22 = __nm_cat(&*(t_21), &*(t_11));
t_23 = __nm_cat(&*(t_22), &*(Arc::<str>::from(", which is not a form or an action of the tenant")));
r_38 = { let mut __t = t_10; let __v = t_23; __nm_push("strata.kernel.ui.message_problems", &mut __t, __v); __t };
}
__nm_Tstrata_types_UiElement::C1(__f0) => {
v_24 = __f0.clone();
r_38 = t_10;
}
__nm_Tstrata_types_UiElement::C2(__f0) => {
v_25 = __f0.clone();
r_38 = t_10;
}
__nm_Tstrata_types_UiElement::C3(__f0) => {
v_26 = __f0.clone();
t_27 = __nm_cat(&*(x_0.clone()), &*(Arc::<str>::from(": applies to ")));
t_28 = __nm_cat(&*(t_27), &*(t_11));
t_29 = __nm_cat(&*(t_28), &*(Arc::<str>::from(", which is not a form or an action of the tenant")));
r_38 = { let mut __t = t_10; let __v = t_29; __nm_push("strata.kernel.ui.message_problems", &mut __t, __v); __t };
}
__nm_Tstrata_types_UiElement::C4(__f0) => {
v_30 = __f0.clone();
t_31 = __nm_cat(&*(x_0.clone()), &*(Arc::<str>::from(": applies to ")));
t_32 = __nm_cat(&*(t_31), &*(t_11));
t_33 = __nm_cat(&*(t_32), &*(Arc::<str>::from(", which is not a form or an action of the tenant")));
r_38 = { let mut __t = t_10; let __v = t_33; __nm_push("strata.kernel.ui.message_problems", &mut __t, __v); __t };
}
__nm_Tstrata_types_UiElement::C5(__f0) => {
v_34 = __f0.clone();
t_35 = __nm_cat(&*(x_0.clone()), &*(Arc::<str>::from(": applies to ")));
t_36 = __nm_cat(&*(t_35), &*(t_11));
t_37 = __nm_cat(&*(t_36), &*(Arc::<str>::from(", which is not a form or an action of the tenant")));
r_38 = { let mut __t = t_10; let __v = t_37; __nm_push("strata.kernel.ui.message_problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_39 = r_38;
}
_ => {
__nm_trap();
}
}
}
t_10 = r_39;
t_12 = (t_12).wrapping_add(1u64);
}
x_40 = t_10;
return x_40;
}

pub fn k_strata_kernel_ui_operation_inputs_b2700ed8_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<str>) -> Tstd_Option_c8e7db2b {
let mut t_0: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut v_1: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>);
let mut t_3: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_4: Tstd_Option_113152d7 = Tstd_Option_113152d7::__nm_zero();
let mut v_5: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_6: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_7: Arc<Vec<Tstrata_types_TenantOperationInput>> = Arc::new(Vec::new());
let mut t_9: Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_TenantOperationInput| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Arc<str>>);
let mut t_10: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_11: u64 = 0u64;
let mut t_12: u64 = 0u64;
let mut t_14: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_15: Tstd_Option_c8e7db2b = Tstd_Option_c8e7db2b::__nm_zero();
let mut r_16: Tstd_Option_c8e7db2b = Tstd_Option_c8e7db2b::__nm_zero();
t_0 = a0.f_12.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_3723395b::C0 => {
r_16 = Tstd_Option_c8e7db2b { v: Arc::new(__nm_Tstd_Option_c8e7db2b::C0) };
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_1 = __f0.clone();
t_2 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
t_3 = Tstrata_types_TenantOperationId { f_0: a1 };
t_4 = k_std_map_get_086d788b_u(t_2, v_1, t_3);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_113152d7::C0 => {
r_15 = Tstd_Option_c8e7db2b { v: Arc::new(__nm_Tstd_Option_c8e7db2b::C0) };
}
__nm_Tstd_Option_113152d7::C1(__f0) => {
v_5 = __f0.clone();
t_6 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_7 = v_5.f_2.clone();
t_9 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationInput| -> Arc<str> { k_strata_kernel_ui_operation_inputs_b2700ed8_u_l_8(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Arc<str>>) };
t_10 = Arc::new(Vec::<Arc<str>>::new());
t_11 = 0u64;
t_12 = (t_7.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.ui.operation_inputs");
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
{ let __v = (&*(t_9.clone()))(t_7[__nm_ix(t_11)].clone()); __nm_push("strata.kernel.ui.operation_inputs", &mut t_10, __v); }
t_11 = (t_11).wrapping_add(1u64);
}
t_14 = k_std_set_of_array_7ceb5b19_u(t_6, t_10);
r_15 = Tstd_Option_c8e7db2b { v: Arc::new(__nm_Tstd_Option_c8e7db2b::C1(t_14)) };
}
_ => {
__nm_trap();
}
}
}
r_16 = r_15;
}
_ => {
__nm_trap();
}
}
}
return r_16;
}

pub fn k_strata_kernel_ui_operation_inputs_b2700ed8_u_l_8(mut a0: Tstrata_types_TenantOperationInput) -> Arc<str> {
return a0.f_0.clone();
}

pub fn k_strata_kernel_ui_outcome_problems_6479cc65_u(mut a0: Arc<str>, mut a1: Tstrata_types_UiOutcome, mut a2: Tstd_Map_2c3f6fe4, mut a3: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut t_0: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut r_8: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_9: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_10: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_11: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut r_17: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_18: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_19: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = a1.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_9 = a3;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_1 = __f0.clone();
t_2 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_3 = k_std_map_has_c9e11118_u(t_2, a2, v_1.clone());
t_4 = ((t_3) ^ (1u8));
if (t_4) != 0 {
t_5 = __nm_cat(&*(a0.clone()), &*(Arc::<str>::from(": navigates to ")));
t_6 = __nm_cat(&*(t_5), &*(v_1));
t_7 = __nm_cat(&*(t_6), &*(Arc::<str>::from(", which is not a screen of the tenant")));
r_8 = { let mut __t = a3; let __v = t_7; __nm_push("strata.kernel.ui.outcome_problems", &mut __t, __v); __t };
} else {
r_8 = a3;
}
r_9 = r_8;
}
_ => {
__nm_trap();
}
}
}
x_10 = r_9;
t_11 = a1.f_0.clone();
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_18 = x_10;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_12 = __f0.clone();
t_13 = k_strata_kernel_ui_line_problem_49f582c0_u(v_12, 0u8);
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_17 = x_10;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_14 = __f0.clone();
t_15 = __nm_cat(&*(a0), &*(Arc::<str>::from(": its message after success ")));
t_16 = __nm_cat(&*(t_15), &*(v_14));
r_17 = { let mut __t = x_10; let __v = t_16; __nm_push("strata.kernel.ui.outcome_problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_18 = r_17;
}
_ => {
__nm_trap();
}
}
}
x_19 = r_18;
return x_19;
}

pub fn k_strata_kernel_ui_person_fields_d26a789e(mut a0: Tstrata_types_TenantSchema) -> Tstd_Map_b1363a86 {
let mut t_0: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_b1363a86 = Tstd_Map_b1363a86::__nm_zero();
let mut t_2: Tstd_Map_b1363a86 = Tstd_Map_b1363a86::__nm_zero();
let mut t_3: Tstd_Tuple2_8c469107 = Tstd_Tuple2_8c469107::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_8: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut v_9: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut v_10: Tstrata_types_UiAction = Tstrata_types_UiAction::__nm_zero();
let mut v_11: Tstrata_types_UiLiveBinding = Tstrata_types_UiLiveBinding::__nm_zero();
let mut v_12: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut v_13: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut t_14: Tstd_Map_b6eb4a85 = Tstd_Map_b6eb4a85::__nm_zero();
let mut t_15: Arc<Vec<Tstd_Tuple2_36398dd8>> = Arc::new(Vec::new());
let mut t_16: Tstd_Map_b1363a86 = Tstd_Map_b1363a86::__nm_zero();
let mut t_17: Tstd_Tuple2_36398dd8 = Tstd_Tuple2_36398dd8::__nm_zero();
let mut t_18: u64 = 0u64;
let mut t_19: u64 = 0u64;
let mut t_21: Tstrata_types_UiFieldDisplay = Tstrata_types_UiFieldDisplay::__nm_zero();
let mut t_22: Tstrata_types_UiDisplayType = Tstrata_types_UiDisplayType::__nm_zero();
let mut t_23: Tstrata_types_UiDisplayType = Tstrata_types_UiDisplayType::__nm_zero();
let mut t_24: u8 = 0u8;
let mut t_25: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_26: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_27: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut x_28: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_29: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_30: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_31: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_32: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_33: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_34: Tstd_Map_b1363a86 = Tstd_Map_b1363a86::__nm_zero();
let mut r_35: Tstd_Map_b1363a86 = Tstd_Map_b1363a86::__nm_zero();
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
t_7 = t_3.f_1.clone();
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstrata_types_UiElement::C0(__f0) => {
v_8 = __f0.clone();
r_35 = t_2;
}
__nm_Tstrata_types_UiElement::C1(__f0) => {
v_9 = __f0.clone();
r_35 = t_2;
}
__nm_Tstrata_types_UiElement::C2(__f0) => {
v_10 = __f0.clone();
r_35 = t_2;
}
__nm_Tstrata_types_UiElement::C3(__f0) => {
v_11 = __f0.clone();
r_35 = t_2;
}
__nm_Tstrata_types_UiElement::C4(__f0) => {
v_12 = __f0.clone();
r_35 = t_2;
}
__nm_Tstrata_types_UiElement::C5(__f0) => {
v_13 = __f0.clone();
t_14 = v_13.f_2.clone();
t_15 = k_std_map_entries_00560616(t_14);
t_16 = t_2;
t_18 = 0u64;
t_19 = (t_15.len() as u64);
'l_L_20: loop {
__nm_tick("strata.kernel.ui.person_fields");
if ((((t_18) >= (t_19)) as u8)) != 0 {
break 'l_L_20;
} else {
}
t_17 = t_15[__nm_ix(t_18)].clone();
t_21 = t_17.f_1.clone();
t_22 = t_21.f_0.clone();
t_23 = Tstrata_types_UiDisplayType { v: Arc::new(__nm_Tstrata_types_UiDisplayType::C12) };
t_24 = k_strata_types_UiDisplayType_eq_a402c3a0_u(t_22, t_23);
if (t_24) != 0 {
t_25 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_26 = v_13.f_0.clone();
t_27 = k_std_set_empty_2e508217();
x_28 = k_std_map_get_or_34316e41_u(t_25, t_16.clone(), t_26, t_27);
t_29 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_30 = t_17.f_0.clone();
x_31 = k_std_set_insert_7629e770_u(t_29, x_28, t_30);
t_32 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_33 = v_13.f_0.clone();
r_34 = k_std_map_insert_85145a77_u(t_32, t_16, t_33, x_31);
} else {
r_34 = t_16;
}
t_16 = r_34;
t_18 = (t_18).wrapping_add(1u64);
}
r_35 = t_16;
}
_ => {
__nm_trap();
}
}
}
t_2 = r_35;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

pub fn k_strata_kernel_ui_presentation_of_79e1ccba(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Option_15e9a4e0> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Tstd_Option_15e9a4e0 { k_strata_kernel_ui_presentation_of_79e1ccba_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Option_15e9a4e0>) };
}

pub fn k_strata_kernel_ui_presentation_of_79e1ccba_l_0(mut cp_1: Tstrata_types_TenantSchema, mut a0: Tstrata_types_ObjectTypeId) -> Tstd_Option_15e9a4e0 {
let mut t_2: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
let mut t_3: Tstd_Option_15e9a4e0 = Tstd_Option_15e9a4e0::__nm_zero();
let mut t_4: Tstd_Option_15e9a4e0 = Tstd_Option_15e9a4e0::__nm_zero();
let mut t_5: Tstd_Tuple2_8c469107 = Tstd_Tuple2_8c469107::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_9: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_10: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut v_11: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut v_12: Tstrata_types_UiAction = Tstrata_types_UiAction::__nm_zero();
let mut v_13: Tstrata_types_UiLiveBinding = Tstrata_types_UiLiveBinding::__nm_zero();
let mut v_14: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut v_15: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut t_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_17: u8 = 0u8;
let mut r_18: Tstd_Option_15e9a4e0 = Tstd_Option_15e9a4e0::__nm_zero();
let mut r_19: Tstd_Option_15e9a4e0 = Tstd_Option_15e9a4e0::__nm_zero();
let mut v_20: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut r_21: Tstd_Option_15e9a4e0 = Tstd_Option_15e9a4e0::__nm_zero();
t_2 = k_strata_kernel_ui_elements_69a404f6(cp_1);
t_3 = Tstd_Option_15e9a4e0 { v: Arc::new(__nm_Tstd_Option_15e9a4e0::C0) };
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
t_9 = t_5.f_1.clone();
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstrata_types_UiElement::C0(__f0) => {
v_10 = __f0.clone();
r_19 = Tstd_Option_15e9a4e0 { v: Arc::new(__nm_Tstd_Option_15e9a4e0::C0) };
}
__nm_Tstrata_types_UiElement::C1(__f0) => {
v_11 = __f0.clone();
r_19 = Tstd_Option_15e9a4e0 { v: Arc::new(__nm_Tstd_Option_15e9a4e0::C0) };
}
__nm_Tstrata_types_UiElement::C2(__f0) => {
v_12 = __f0.clone();
r_19 = Tstd_Option_15e9a4e0 { v: Arc::new(__nm_Tstd_Option_15e9a4e0::C0) };
}
__nm_Tstrata_types_UiElement::C3(__f0) => {
v_13 = __f0.clone();
r_19 = Tstd_Option_15e9a4e0 { v: Arc::new(__nm_Tstd_Option_15e9a4e0::C0) };
}
__nm_Tstrata_types_UiElement::C4(__f0) => {
v_14 = __f0.clone();
r_19 = Tstd_Option_15e9a4e0 { v: Arc::new(__nm_Tstd_Option_15e9a4e0::C0) };
}
__nm_Tstrata_types_UiElement::C5(__f0) => {
v_15 = __f0.clone();
t_16 = v_15.f_0.clone();
t_17 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_16, a0.clone());
if (t_17) != 0 {
r_18 = Tstd_Option_15e9a4e0 { v: Arc::new(__nm_Tstd_Option_15e9a4e0::C1(v_15)) };
} else {
r_18 = Tstd_Option_15e9a4e0 { v: Arc::new(__nm_Tstd_Option_15e9a4e0::C0) };
}
r_19 = r_18;
}
_ => {
__nm_trap();
}
}
}
r_21 = r_19;
}
__nm_Tstd_Option_15e9a4e0::C1(__f0) => {
v_20 = __f0.clone();
r_21 = t_4;
}
_ => {
__nm_trap();
}
}
}
t_4 = r_21;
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
let mut t_7: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_8: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut v_9: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut v_10: Tstrata_types_UiAction = Tstrata_types_UiAction::__nm_zero();
let mut v_11: Tstrata_types_UiLiveBinding = Tstrata_types_UiLiveBinding::__nm_zero();
let mut v_12: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut v_13: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut t_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_15: u8 = 0u8;
let mut r_16: Tstd_Option_15e9a4e0 = Tstd_Option_15e9a4e0::__nm_zero();
let mut r_17: Tstd_Option_15e9a4e0 = Tstd_Option_15e9a4e0::__nm_zero();
let mut v_18: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut r_19: Tstd_Option_15e9a4e0 = Tstd_Option_15e9a4e0::__nm_zero();
t_0 = k_strata_kernel_ui_elements_69a404f6(a0);
t_1 = Tstd_Option_15e9a4e0 { v: Arc::new(__nm_Tstd_Option_15e9a4e0::C0) };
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
t_7 = t_3.f_1.clone();
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstrata_types_UiElement::C0(__f0) => {
v_8 = __f0.clone();
r_17 = Tstd_Option_15e9a4e0 { v: Arc::new(__nm_Tstd_Option_15e9a4e0::C0) };
}
__nm_Tstrata_types_UiElement::C1(__f0) => {
v_9 = __f0.clone();
r_17 = Tstd_Option_15e9a4e0 { v: Arc::new(__nm_Tstd_Option_15e9a4e0::C0) };
}
__nm_Tstrata_types_UiElement::C2(__f0) => {
v_10 = __f0.clone();
r_17 = Tstd_Option_15e9a4e0 { v: Arc::new(__nm_Tstd_Option_15e9a4e0::C0) };
}
__nm_Tstrata_types_UiElement::C3(__f0) => {
v_11 = __f0.clone();
r_17 = Tstd_Option_15e9a4e0 { v: Arc::new(__nm_Tstd_Option_15e9a4e0::C0) };
}
__nm_Tstrata_types_UiElement::C4(__f0) => {
v_12 = __f0.clone();
r_17 = Tstd_Option_15e9a4e0 { v: Arc::new(__nm_Tstd_Option_15e9a4e0::C0) };
}
__nm_Tstrata_types_UiElement::C5(__f0) => {
v_13 = __f0.clone();
t_14 = v_13.f_0.clone();
t_15 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_14, a1.clone());
if (t_15) != 0 {
r_16 = Tstd_Option_15e9a4e0 { v: Arc::new(__nm_Tstd_Option_15e9a4e0::C1(v_13)) };
} else {
r_16 = Tstd_Option_15e9a4e0 { v: Arc::new(__nm_Tstd_Option_15e9a4e0::C0) };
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
r_19 = t_2;
}
_ => {
__nm_trap();
}
}
}
t_2 = r_19;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

pub fn k_strata_kernel_ui_presentation_problems_578e7ff2_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<str>, mut a2: Tstrata_types_UiPresentation, mut a3: Tstd_Set_284063f7, mut a4: Arc<Vec<Arc<str>>>) -> Tstd_Tuple2_40db81b6 {
let mut x_0: Arc<str> = Arc::<str>::from("");
let mut x_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_2: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut x_3: Tstd_Map_b6eb4a85 = Tstd_Map_b6eb4a85::__nm_zero();
let mut x_4: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_5: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_6: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_13: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_14: Arc<str> = Arc::<str>::from("");
let mut x_15: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_16: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut x_17: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_18: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_19: u8 = 0u8;
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut r_24: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_25: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_26: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_27: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_28: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut v_35: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_36: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_37: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_38: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_39: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_40: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_41: u64 = 0u64;
let mut v_42: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_43: u8 = 0u8;
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut r_49: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_50: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_51: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_52: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_53: Arc<Vec<Tstd_Tuple2_36398dd8>> = Arc::new(Vec::new());
let mut t_54: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_55: Tstd_Tuple2_36398dd8 = Tstd_Tuple2_36398dd8::__nm_zero();
let mut t_56: u64 = 0u64;
let mut t_57: u64 = 0u64;
let mut t_59: Tstrata_types_UiFieldDisplay = Tstrata_types_UiFieldDisplay::__nm_zero();
let mut x_60: Tstrata_types_UiDisplayType = Tstrata_types_UiDisplayType::__nm_zero();
let mut t_61: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_64: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_65: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_66: u8 = 0u8;
let mut t_67: Tstrata_types_UiDisplayType = Tstrata_types_UiDisplayType::__nm_zero();
let mut t_68: u8 = 0u8;
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut r_78: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_79: u8 = 0u8;
let mut t_80: u8 = 0u8;
let mut t_81: u8 = 0u8;
let mut t_82: Tstrata_types_UiDisplayType = Tstrata_types_UiDisplayType::__nm_zero();
let mut t_83: u8 = 0u8;
let mut t_84: Tstrata_types_UiDisplayType = Tstrata_types_UiDisplayType::__nm_zero();
let mut t_85: u8 = 0u8;
let mut t_86: u8 = 0u8;
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Arc<str> = Arc::<str>::from("");
let mut t_91: Arc<str> = Arc::<str>::from("");
let mut t_92: Arc<str> = Arc::<str>::from("");
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut t_94: Arc<str> = Arc::<str>::from("");
let mut t_95: Arc<str> = Arc::<str>::from("");
let mut r_96: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut r_103: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_104: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_105: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_106: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_107: u8 = 0u8;
let mut t_108: Arc<str> = Arc::<str>::from("");
let mut t_109: Arc<str> = Arc::<str>::from("");
let mut t_110: Arc<str> = Arc::<str>::from("");
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut t_112: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut t_116: Arc<str> = Arc::<str>::from("");
let mut t_117: Arc<str> = Arc::<str>::from("");
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut r_119: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_120: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_121: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_122: Tstd_Tuple2_40db81b6 = Tstd_Tuple2_40db81b6::__nm_zero();
x_0 = __nm_cat(&*(Arc::<str>::from("presentation ")), &*(a1));
x_1 = a2.f_0.clone();
x_2 = a2.f_1.clone();
x_3 = a2.f_2.clone();
x_4 = a0.f_1.clone();
t_5 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_6 = k_std_map_get_72d7be2b_u(t_5, x_4, x_1.clone());
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_7 = __nm_cat(&*(Arc::<str>::from("ui.binding.unknown-object: ")), &*(x_0));
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(": describes ")));
t_9 = x_1.f_0.clone();
t_10 = __nm_cat(&*(t_8), &*(t_9));
t_11 = __nm_cat(&*(t_10), &*(Arc::<str>::from(", which is not an object type of the tenant")));
t_12 = { let mut __t = a4; let __v = t_11; __nm_push("strata.kernel.ui.presentation_problems", &mut __t, __v); __t };
r_122 = Tstd_Tuple2_40db81b6 { f_0: a3, f_1: t_12 };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_13 = __f0.clone();
x_14 = x_1.f_0.clone();
x_15 = v_13.f_2.clone();
t_16 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
x_17 = k_std_set_insert_9d1a40e7_u(t_16, a3.clone(), x_14.clone());
t_18 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_19 = k_std_set_has_d3ea80de_u(t_18, a3, x_14.clone());
if (t_19) != 0 {
t_20 = __nm_cat(&*(Arc::<str>::from("ui.binding.duplicate: ")), &*(x_0.clone()));
t_21 = __nm_cat(&*(t_20), &*(Arc::<str>::from(": ")));
t_22 = __nm_cat(&*(t_21), &*(x_14.clone()));
t_23 = __nm_cat(&*(t_22), &*(Arc::<str>::from(" already has a presentation; an object type has one")));
r_24 = { let mut __t = a4; let __v = t_23; __nm_push("strata.kernel.ui.presentation_problems", &mut __t, __v); __t };
} else {
r_24 = a4;
}
x_25 = r_24;
{ let __nm_s = x_2;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_51 = x_25;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_26 = __f0.clone();
t_27 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_28 = k_std_map_get_57f6cd71_u(t_27, x_15.clone(), v_26.clone());
{ let __nm_s = t_28;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_29 = __nm_cat(&*(Arc::<str>::from("ui.binding.unknown-field: ")), &*(x_0.clone()));
t_30 = __nm_cat(&*(t_29), &*(Arc::<str>::from(": takes its title from ")));
t_31 = v_26.f_0.clone();
t_32 = __nm_cat(&*(t_30), &*(t_31));
t_33 = __nm_cat(&*(t_32), &*(Arc::<str>::from(", which is not a field of ")));
t_34 = __nm_cat(&*(t_33), &*(x_14.clone()));
r_50 = { let mut __t = x_25; let __v = t_34; __nm_push("strata.kernel.ui.presentation_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_35 = __f0.clone();
t_36 = v_35.f_2.clone();
{ let __nm_s = t_36;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_43 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_43 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_43 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_43 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_37 = __f0.clone();
v_38 = __f1.clone();
r_43 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_39 = __f0.clone();
r_43 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_40 = __f0.clone();
v_41 = __f1.clone();
v_42 = __f2.clone();
r_43 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_43 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_43) != 0 {
r_49 = x_25;
} else {
t_44 = __nm_cat(&*(Arc::<str>::from("ui.binding.title: ")), &*(x_0.clone()));
t_45 = __nm_cat(&*(t_44), &*(Arc::<str>::from(": takes its title from ")));
t_46 = v_26.f_0.clone();
t_47 = __nm_cat(&*(t_45), &*(t_46));
t_48 = __nm_cat(&*(t_47), &*(Arc::<str>::from(", which is not a string field")));
r_49 = { let mut __t = x_25; let __v = t_48; __nm_push("strata.kernel.ui.presentation_problems", &mut __t, __v); __t };
}
r_50 = r_49;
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
t_53 = k_std_map_entries_00560616(x_3);
t_54 = x_52;
t_56 = 0u64;
t_57 = (t_53.len() as u64);
'l_L_58: loop {
__nm_tick("strata.kernel.ui.presentation_problems");
if ((((t_56) >= (t_57)) as u8)) != 0 {
break 'l_L_58;
} else {
}
t_55 = t_53[__nm_ix(t_56)].clone();
t_59 = t_55.f_1.clone();
x_60 = t_59.f_0.clone();
t_61 = t_55.f_0.clone();
x_62 = t_61.f_0.clone();
t_63 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_64 = t_55.f_0.clone();
x_65 = k_std_map_get_57f6cd71_u(t_63, x_15.clone(), t_64);
{ let __nm_s = x_65;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_66 = __nm_seq(&*(x_62.clone()), &*(Arc::<str>::from("created_by")));
if (t_66) != 0 {
t_67 = Tstrata_types_UiDisplayType { v: Arc::new(__nm_Tstrata_types_UiDisplayType::C12) };
t_68 = k_strata_types_UiDisplayType_eq_a402c3a0_u(x_60.clone(), t_67);
if (t_68) != 0 {
r_78 = t_54;
} else {
t_69 = __nm_cat(&*(Arc::<str>::from("ui.binding.display-type: ")), &*(x_0.clone()));
t_70 = __nm_cat(&*(t_69), &*(Arc::<str>::from(": ")));
t_71 = __nm_cat(&*(t_70), &*(x_62));
t_72 = __nm_cat(&*(t_71), &*(Arc::<str>::from(" is ")));
t_73 = __nm_cat(&*(t_72), &*(Arc::<str>::from("a system attribute")));
t_74 = __nm_cat(&*(t_73), &*(Arc::<str>::from(", to which the display type ")));
t_75 = k_strata_kernel_debug_types_UiDisplayType_3bb9891a(x_60);
t_76 = __nm_cat(&*(t_74), &*(t_75));
t_77 = __nm_cat(&*(t_76), &*(Arc::<str>::from(" does not apply")));
r_78 = { let mut __t = t_54; let __v = t_77; __nm_push("strata.kernel.ui.presentation_problems", &mut __t, __v); __t };
}
r_104 = r_78;
} else {
t_79 = __nm_seq(&*(x_62.clone()), &*(Arc::<str>::from("created_at")));
t_80 = __nm_seq(&*(x_62.clone()), &*(Arc::<str>::from("updated_at")));
t_81 = ((t_79) | (t_80));
if (t_81) != 0 {
t_82 = Tstrata_types_UiDisplayType { v: Arc::new(__nm_Tstrata_types_UiDisplayType::C2) };
t_83 = k_strata_types_UiDisplayType_eq_a402c3a0_u(x_60.clone(), t_82);
t_84 = Tstrata_types_UiDisplayType { v: Arc::new(__nm_Tstrata_types_UiDisplayType::C3) };
t_85 = k_strata_types_UiDisplayType_eq_a402c3a0_u(x_60.clone(), t_84);
t_86 = ((t_83) | (t_85));
if (t_86) != 0 {
r_96 = t_54;
} else {
t_87 = __nm_cat(&*(Arc::<str>::from("ui.binding.display-type: ")), &*(x_0.clone()));
t_88 = __nm_cat(&*(t_87), &*(Arc::<str>::from(": ")));
t_89 = __nm_cat(&*(t_88), &*(x_62));
t_90 = __nm_cat(&*(t_89), &*(Arc::<str>::from(" is ")));
t_91 = __nm_cat(&*(t_90), &*(Arc::<str>::from("a system attribute")));
t_92 = __nm_cat(&*(t_91), &*(Arc::<str>::from(", to which the display type ")));
t_93 = k_strata_kernel_debug_types_UiDisplayType_3bb9891a(x_60);
t_94 = __nm_cat(&*(t_92), &*(t_93));
t_95 = __nm_cat(&*(t_94), &*(Arc::<str>::from(" does not apply")));
r_96 = { let mut __t = t_54; let __v = t_95; __nm_push("strata.kernel.ui.presentation_problems", &mut __t, __v); __t };
}
r_103 = r_96;
} else {
t_97 = __nm_cat(&*(Arc::<str>::from("ui.binding.unknown-field: ")), &*(x_0.clone()));
t_98 = __nm_cat(&*(t_97), &*(Arc::<str>::from(": declares ")));
t_99 = __nm_cat(&*(t_98), &*(x_62));
t_100 = __nm_cat(&*(t_99), &*(Arc::<str>::from(", which ")));
t_101 = __nm_cat(&*(t_100), &*(x_14.clone()));
t_102 = __nm_cat(&*(t_101), &*(Arc::<str>::from(" does not have")));
r_103 = { let mut __t = t_54; let __v = t_102; __nm_push("strata.kernel.ui.presentation_problems", &mut __t, __v); __t };
}
r_104 = r_103;
}
r_120 = r_104;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_105 = __f0.clone();
t_106 = v_105.f_2.clone();
t_107 = k_strata_kernel_ui_display_applies_8d387fe1_u(x_60.clone(), t_106);
if (t_107) != 0 {
r_119 = t_54;
} else {
t_108 = __nm_cat(&*(Arc::<str>::from("ui.binding.display-type: ")), &*(x_0.clone()));
t_109 = __nm_cat(&*(t_108), &*(Arc::<str>::from(": ")));
t_110 = __nm_cat(&*(t_109), &*(x_62));
t_111 = __nm_cat(&*(t_110), &*(Arc::<str>::from(" is ")));
t_112 = v_105.f_2.clone();
t_113 = k_strata_kernel_debug_types_FieldType_1c54dfc2(t_112);
t_114 = __nm_cat(&*(t_111), &*(t_113));
t_115 = __nm_cat(&*(t_114), &*(Arc::<str>::from(", to which the display type ")));
t_116 = k_strata_kernel_debug_types_UiDisplayType_3bb9891a(x_60);
t_117 = __nm_cat(&*(t_115), &*(t_116));
t_118 = __nm_cat(&*(t_117), &*(Arc::<str>::from(" does not apply")));
r_119 = { let mut __t = t_54; let __v = t_118; __nm_push("strata.kernel.ui.presentation_problems", &mut __t, __v); __t };
}
r_120 = r_119;
}
_ => {
__nm_trap();
}
}
}
t_54 = r_120;
t_56 = (t_56).wrapping_add(1u64);
}
x_121 = t_54;
r_122 = Tstd_Tuple2_40db81b6 { f_0: x_17, f_1: x_121 };
}
_ => {
__nm_trap();
}
}
}
return r_122;
}

pub fn k_strata_kernel_ui_problems_8fa4825d_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_f7883c28 = Tstd_Map_f7883c28::__nm_zero();
let mut t_2: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_3: Tstd_Tuple3_d3bc1f12 = Tstd_Tuple3_d3bc1f12::__nm_zero();
let mut t_4: Tstd_Tuple3_d3bc1f12 = Tstd_Tuple3_d3bc1f12::__nm_zero();
let mut t_5: Tstd_Tuple2_8c469107 = Tstd_Tuple2_8c469107::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: u8 = 0u8;
let mut t_11: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut r_16: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_17: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_18: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_19: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Tstd_Map_f7883c28 = Tstd_Map_f7883c28::__nm_zero();
let mut t_22: Tstd_Tuple2_eea98499 = Tstd_Tuple2_eea98499::__nm_zero();
let mut t_23: Tstd_Map_f7883c28 = Tstd_Map_f7883c28::__nm_zero();
let mut t_24: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_25: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_26: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut t_27: Tstd_Map_f7883c28 = Tstd_Map_f7883c28::__nm_zero();
let mut t_28: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Tstd_Map_2c3f6fe4 = Tstd_Map_2c3f6fe4::__nm_zero();
let mut t_31: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_32: Tstrata_types_UiAction = Tstrata_types_UiAction::__nm_zero();
let mut t_33: Tstd_Map_f7883c28 = Tstd_Map_f7883c28::__nm_zero();
let mut t_34: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Tstd_Map_2c3f6fe4 = Tstd_Map_2c3f6fe4::__nm_zero();
let mut t_37: Tstd_Map_194482bc = Tstd_Map_194482bc::__nm_zero();
let mut t_38: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_39: Tstrata_types_UiLiveBinding = Tstrata_types_UiLiveBinding::__nm_zero();
let mut t_40: Tstd_Map_f7883c28 = Tstd_Map_f7883c28::__nm_zero();
let mut t_41: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Tstd_Map_2c3f6fe4 = Tstd_Map_2c3f6fe4::__nm_zero();
let mut t_44: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_45: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut t_46: Tstd_Map_f7883c28 = Tstd_Map_f7883c28::__nm_zero();
let mut t_47: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_50: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_53: Tstd_Tuple2_40db81b6 = Tstd_Tuple2_40db81b6::__nm_zero();
let mut t_54: Tstd_Map_f7883c28 = Tstd_Map_f7883c28::__nm_zero();
let mut t_55: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_56: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_57: Tstd_Tuple3_d3bc1f12 = Tstd_Tuple3_d3bc1f12::__nm_zero();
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
t_9 = t_5.f_0.clone();
t_10 = k_strata_kernel_ui_is_name_a843a340(t_9);
if (t_10) != 0 {
r_16 = t_4.f_2.clone();
} else {
t_11 = t_4.f_2.clone();
t_12 = t_5.f_0.clone();
t_13 = k_strata_kernel_debug_str_366768f8(t_12);
t_14 = __nm_cat(&*(Arc::<str>::from("interface element ")), &*(t_13));
t_15 = __nm_cat(&*(t_14), &*(Arc::<str>::from(": an id is lower-case letters, digits and underscores, beginning with a letter, at most 64 bytes")));
r_16 = { let mut __t = t_11; let __v = t_15; __nm_push("strata.kernel.ui.problems", &mut __t, __v); __t };
}
x_17 = r_16;
t_18 = t_5.f_1.clone();
{ let __nm_s = t_18;
match &*__nm_s.v {
__nm_Tstrata_types_UiElement::C0(__f0) => {
v_19 = __f0.clone();
t_20 = t_5.f_0.clone();
t_21 = t_4.f_0.clone();
t_22 = k_strata_kernel_ui_screen_problems_05cc8810_u(a0.clone(), t_20, v_19, t_21, x_17);
t_23 = t_22.f_0.clone();
t_24 = t_4.f_1.clone();
t_25 = t_22.f_1.clone();
r_57 = Tstd_Tuple3_d3bc1f12 { f_0: t_23, f_1: t_24, f_2: t_25 };
}
__nm_Tstrata_types_UiElement::C1(__f0) => {
v_26 = __f0.clone();
t_27 = t_4.f_0.clone();
t_28 = t_4.f_1.clone();
t_29 = t_5.f_0.clone();
t_30 = k_strata_kernel_ui_screens_d67afed6(a0.clone());
t_31 = k_strata_kernel_ui_form_problems_98cf43fe_u(a0.clone(), t_29, v_26, t_30, x_17);
r_57 = Tstd_Tuple3_d3bc1f12 { f_0: t_27, f_1: t_28, f_2: t_31 };
}
__nm_Tstrata_types_UiElement::C2(__f0) => {
v_32 = __f0.clone();
t_33 = t_4.f_0.clone();
t_34 = t_4.f_1.clone();
t_35 = t_5.f_0.clone();
t_36 = k_strata_kernel_ui_screens_d67afed6(a0.clone());
t_37 = k_strata_kernel_ui_forms_ec3a4667(a0.clone());
t_38 = k_strata_kernel_ui_action_problems_80625eac_u(a0.clone(), t_35, v_32, t_36, t_37, x_17);
r_57 = Tstd_Tuple3_d3bc1f12 { f_0: t_33, f_1: t_34, f_2: t_38 };
}
__nm_Tstrata_types_UiElement::C3(__f0) => {
v_39 = __f0.clone();
t_40 = t_4.f_0.clone();
t_41 = t_4.f_1.clone();
t_42 = t_5.f_0.clone();
t_43 = k_strata_kernel_ui_screens_d67afed6(a0.clone());
t_44 = k_strata_kernel_ui_live_problems_e534179e_u(t_42, v_39, t_43, x_17);
r_57 = Tstd_Tuple3_d3bc1f12 { f_0: t_40, f_1: t_41, f_2: t_44 };
}
__nm_Tstrata_types_UiElement::C4(__f0) => {
v_45 = __f0.clone();
t_46 = t_4.f_0.clone();
t_47 = t_4.f_1.clone();
t_48 = t_5.f_0.clone();
t_49 = k_strata_kernel_ui_message_problems_3e8749d8_u(a0.clone(), t_48, v_45, x_17);
r_57 = Tstd_Tuple3_d3bc1f12 { f_0: t_46, f_1: t_47, f_2: t_49 };
}
__nm_Tstrata_types_UiElement::C5(__f0) => {
v_50 = __f0.clone();
t_51 = t_5.f_0.clone();
t_52 = t_4.f_1.clone();
t_53 = k_strata_kernel_ui_presentation_problems_578e7ff2_u(a0.clone(), t_51, v_50, t_52, x_17);
t_54 = t_4.f_0.clone();
t_55 = t_53.f_0.clone();
t_56 = t_53.f_1.clone();
r_57 = Tstd_Tuple3_d3bc1f12 { f_0: t_54, f_1: t_55, f_2: t_56 };
}
_ => {
__nm_trap();
}
}
}
t_4 = r_57;
t_6 = (t_6).wrapping_add(1u64);
}
return t_4.f_2.clone();
}

pub fn k_strata_kernel_ui_route_params_e24cc4b6(mut a0: Arc<str>) -> Tstrata_types_Result_e190b6db {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: u64 = 0u64;
let mut x_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: u8 = 0u8;
let mut t_11: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_13: Tstrata_types_Result_e190b6db = Tstrata_types_Result_e190b6db::__nm_zero();
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut r_17: Tstrata_types_Result_e190b6db = Tstrata_types_Result_e190b6db::__nm_zero();
t_0 = k_std_str_starts_with_27c40306_u(a0.clone(), Arc::<str>::from("/"));
if (t_0) != 0 {
t_1 = Big::S(1i64);
t_2 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
t_3 = Big::S(1i64);
t_4 = __nm_bsub(t_2, t_3);
t_5 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
if (((__nm_blt(t_1.clone(), Big::S(0i64))) | (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), t_1.clone())) | (__nm_blt(__nm_bsub(t_5.clone(), t_1.clone()), t_4.clone())))))))) != 0 {
__nm_fail("strata.kernel.ui.route_params", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_6 = (((__nm_btos(t_1.clone())) as u64)).wrapping_add(((__nm_btos(t_4.clone())) as u64));
if ((((((__nm_sbound(&*(a0.clone()), ((__nm_btos(t_1.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(a0.clone()), t_6)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.ui.route_params", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
x_7 = __nm_sslice(&*(a0.clone()), ((__nm_btos(t_1)) as u64), ((__nm_btos(t_4)) as u64));
t_8 = __nm_bofu(((__nm_sblen(&*(x_7.clone()))) as u128));
t_9 = Big::S(0i64);
t_10 = __nm_beq(t_8, t_9);
if (t_10) != 0 {
t_11 = Arc::new(Vec::<Arc<str>>::new());
r_13 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C0(t_11)) };
} else {
t_12 = Arc::new(Vec::<Arc<str>>::new());
r_13 = k_strata_kernel_ui_route_params_loop0_0980d684_u(a0, x_7, t_12);
}
r_17 = r_13;
} else {
t_14 = k_strata_kernel_debug_str_366768f8(a0);
t_15 = __nm_cat(&*(Arc::<str>::from("route ")), &*(t_14));
t_16 = __nm_cat(&*(t_15), &*(Arc::<str>::from(" does not begin with /")));
r_17 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(t_16)) };
}
return r_17;
}

pub fn k_strata_kernel_ui_route_params_loop0_0980d684_u(mut a0: Arc<str>, mut a1: Arc<str>, mut a2: Arc<Vec<Arc<str>>>) -> Tstrata_types_Result_e190b6db {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u64 = 0u64;
let mut r_6: Arc<str> = Arc::<str>::from("");
let mut x_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: u64 = 0u64;
let mut x_16: Arc<str> = Arc::<str>::from("");
let mut t_17: u8 = 0u8;
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut t_23: u64 = 0u64;
let mut x_24: Arc<str> = Arc::<str>::from("");
let mut t_25: u8 = 0u8;
let mut t_26: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut r_33: Tstrata_types_Result_e190b6db = Tstrata_types_Result_e190b6db::__nm_zero();
let mut t_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut t_36: u8 = 0u8;
let mut t_44: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut r_45: u8 = 0u8;
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut r_52: Tstrata_types_Result_e190b6db = Tstrata_types_Result_e190b6db::__nm_zero();
let mut r_53: Tstrata_types_Result_e190b6db = Tstrata_types_Result_e190b6db::__nm_zero();
let mut x_54: Tstrata_types_Result_e190b6db = Tstrata_types_Result_e190b6db::__nm_zero();
let mut v_55: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_56: Big = Big::default();
let mut t_57: u8 = 0u8;
let mut r_58: Tstrata_types_Result_e190b6db = Tstrata_types_Result_e190b6db::__nm_zero();
let mut v_59: Arc<str> = Arc::<str>::from("");
let mut r_60: Tstrata_types_Result_e190b6db = Tstrata_types_Result_e190b6db::__nm_zero();
let mut tcp_a0: Arc<str> = Arc::<str>::from("");
let mut tcp_a1: Arc<str> = Arc::<str>::from("");
let mut tcp_a2: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
'l_tail: loop {
__nm_tick("strata.kernel.ui.route_params/loop0");
x_0 = k_std_str_find_f01bda8b_u(a1.clone(), Arc::<str>::from("/"));
t_1 = Big::S(0i64);
t_2 = __nm_blt(x_0.clone(), t_1);
if (t_2) != 0 {
r_6 = a1.clone();
} else {
t_3 = Big::S(0i64);
t_4 = __nm_bofu(((__nm_sblen(&*(a1.clone()))) as u128));
if (((__nm_blt(t_3.clone(), Big::S(0i64))) | (((__nm_blt(x_0.clone(), Big::S(0i64))) | (((__nm_blt(t_4.clone(), t_3.clone())) | (__nm_blt(__nm_bsub(t_4.clone(), t_3.clone()), x_0.clone())))))))) != 0 {
__nm_fail("strata.kernel.ui.route_params/loop0", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_5 = (((__nm_btos(t_3.clone())) as u64)).wrapping_add(((__nm_btos(x_0.clone())) as u64));
if ((((((__nm_sbound(&*(a1.clone()), ((__nm_btos(t_3.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(a1.clone()), t_5)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.ui.route_params/loop0", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
r_6 = __nm_sslice(&*(a1.clone()), ((__nm_btos(t_3)) as u64), ((__nm_btos(x_0.clone())) as u64));
}
x_7 = r_6;
t_8 = Big::S(1i64);
t_9 = __nm_badd(x_0.clone(), t_8);
t_10 = __nm_bofu(((__nm_sblen(&*(a1.clone()))) as u128));
t_11 = __nm_bsub(t_10, x_0.clone());
t_12 = Big::S(1i64);
t_13 = __nm_bsub(t_11, t_12);
t_14 = __nm_bofu(((__nm_sblen(&*(a1.clone()))) as u128));
if (((__nm_blt(t_9.clone(), Big::S(0i64))) | (((__nm_blt(t_13.clone(), Big::S(0i64))) | (((__nm_blt(t_14.clone(), t_9.clone())) | (__nm_blt(__nm_bsub(t_14.clone(), t_9.clone()), t_13.clone())))))))) != 0 {
__nm_fail("strata.kernel.ui.route_params/loop0", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_15 = (((__nm_btos(t_9.clone())) as u64)).wrapping_add(((__nm_btos(t_13.clone())) as u64));
if ((((((__nm_sbound(&*(a1.clone()), ((__nm_btos(t_9.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(a1.clone()), t_15)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.ui.route_params/loop0", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
x_16 = __nm_sslice(&*(a1), ((__nm_btos(t_9)) as u64), ((__nm_btos(t_13)) as u64));
t_17 = k_std_str_starts_with_27c40306_u(x_7.clone(), Arc::<str>::from(":"));
if (t_17) != 0 {
t_18 = Big::S(1i64);
t_19 = __nm_bofu(((__nm_sblen(&*(x_7.clone()))) as u128));
t_20 = Big::S(1i64);
t_21 = __nm_bsub(t_19, t_20);
t_22 = __nm_bofu(((__nm_sblen(&*(x_7.clone()))) as u128));
if (((__nm_blt(t_18.clone(), Big::S(0i64))) | (((__nm_blt(t_21.clone(), Big::S(0i64))) | (((__nm_blt(t_22.clone(), t_18.clone())) | (__nm_blt(__nm_bsub(t_22.clone(), t_18.clone()), t_21.clone())))))))) != 0 {
__nm_fail("strata.kernel.ui.route_params/loop0", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_23 = (((__nm_btos(t_18.clone())) as u64)).wrapping_add(((__nm_btos(t_21.clone())) as u64));
if ((((((__nm_sbound(&*(x_7.clone()), ((__nm_btos(t_18.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_7.clone()), t_23)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.ui.route_params/loop0", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
x_24 = __nm_sslice(&*(x_7), ((__nm_btos(t_18)) as u64), ((__nm_btos(t_21)) as u64));
t_25 = k_strata_kernel_ui_is_name_a843a340(x_24.clone());
if (t_25) != 0 {
t_26 = { let mut __t = a2; let __v = x_24; __nm_push("strata.kernel.ui.route_params/loop0", &mut __t, __v); __t };
r_33 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C0(t_26)) };
} else {
t_27 = k_strata_kernel_debug_str_366768f8(a0.clone());
t_28 = __nm_cat(&*(Arc::<str>::from("route ")), &*(t_27));
t_29 = __nm_cat(&*(t_28), &*(Arc::<str>::from(" has the parameter ")));
t_30 = k_strata_kernel_debug_str_366768f8(x_24);
t_31 = __nm_cat(&*(t_29), &*(t_30));
t_32 = __nm_cat(&*(t_31), &*(Arc::<str>::from(", which is not a name")));
r_33 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(t_32)) };
}
r_53 = r_33;
} else {
t_34 = Big::S(0i64);
t_35 = __nm_bofu(((__nm_sblen(&*(x_7.clone()))) as u128));
t_36 = __nm_blt(t_34, t_35);
if (t_36) != 0 {
t_44 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_ui_route_params_loop0_0980d684_u_l_37(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_45 = k_std_str_all_chars_2cab6ee1_u(x_7.clone(), t_44);
} else {
r_45 = 0u8;
}
if (r_45) != 0 {
r_52 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C0(a2)) };
} else {
t_46 = k_strata_kernel_debug_str_366768f8(a0.clone());
t_47 = __nm_cat(&*(Arc::<str>::from("route ")), &*(t_46));
t_48 = __nm_cat(&*(t_47), &*(Arc::<str>::from(" has the segment ")));
t_49 = k_strata_kernel_debug_str_366768f8(x_7);
t_50 = __nm_cat(&*(t_48), &*(t_49));
t_51 = __nm_cat(&*(t_50), &*(Arc::<str>::from(", which is not lower-case letters, digits, - and _")));
r_52 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(t_51)) };
}
r_53 = r_52;
}
x_54 = r_53;
{ let __nm_s = x_54;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e190b6db::C0(__f0) => {
v_55 = __f0.clone();
t_56 = Big::S(0i64);
t_57 = __nm_blt(x_0, t_56);
if (t_57) != 0 {
r_58 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C0(v_55)) };
} else {
tcp_a0 = a0;
tcp_a1 = x_16;
tcp_a2 = v_55;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
r_60 = r_58;
}
__nm_Tstrata_types_Result_e190b6db::C1(__f0) => {
v_59 = __f0.clone();
r_60 = Tstrata_types_Result_e190b6db { v: Arc::new(__nm_Tstrata_types_Result_e190b6db::C1(v_59)) };
}
_ => {
__nm_trap();
}
}
}
return r_60;
}
}

pub fn k_strata_kernel_ui_route_params_loop0_0980d684_u_l_37(mut a0: u32) -> u8 {
let mut t_38: u8 = 0u8;
let mut t_39: u8 = 0u8;
let mut t_40: u8 = 0u8;
let mut t_41: u8 = 0u8;
let mut t_42: u8 = 0u8;
let mut t_43: u8 = 0u8;
t_38 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
t_39 = k_std_char_is_ascii_digit_17c11b4a(a0);
t_40 = (((a0) == (45u32)) as u8);
t_41 = (((a0) == (95u32)) as u8);
t_42 = ((t_40) | (t_41));
t_43 = ((t_39) | (t_42));
return ((t_38) | (t_43));
}

pub fn k_strata_kernel_ui_row_fields_25a87092_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstd_Option_85c72a05, mut a2: Arc<str>) -> Tstd_Option_c8e7db2b {
let mut v_0: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>);
let mut t_2: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_3: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_4: Tstd_Option_7596ef2f = Tstd_Option_7596ef2f::__nm_zero();
let mut v_5: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_6: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_7: Tstd_Map_fbadeb07 = Tstd_Map_fbadeb07::__nm_zero();
let mut t_8: Tstd_Option_52fe7aae = Tstd_Option_52fe7aae::__nm_zero();
let mut v_9: Tstrata_types_ViewSection = Tstrata_types_ViewSection::__nm_zero();
let mut t_10: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_11: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_12: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_13: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_14: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_15: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_16: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_17: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_18: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_19: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_20: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_21: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_22: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_24: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>);
let mut t_25: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_26: u64 = 0u64;
let mut t_27: u64 = 0u64;
let mut t_29: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_30: Tstd_Option_c8e7db2b = Tstd_Option_c8e7db2b::__nm_zero();
let mut r_31: Tstd_Option_c8e7db2b = Tstd_Option_c8e7db2b::__nm_zero();
let mut r_32: Tstd_Option_c8e7db2b = Tstd_Option_c8e7db2b::__nm_zero();
let mut r_33: Tstd_Option_c8e7db2b = Tstd_Option_c8e7db2b::__nm_zero();
let mut r_34: Tstd_Option_c8e7db2b = Tstd_Option_c8e7db2b::__nm_zero();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_85c72a05::C0 => {
r_34 = Tstd_Option_c8e7db2b { v: Arc::new(__nm_Tstd_Option_c8e7db2b::C0) };
}
__nm_Tstd_Option_85c72a05::C1(__f0) => {
v_0 = __f0.clone();
t_1 = { (Arc::new(move |_a0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { k_strata_types_ViewId_cmp_1ee8baad(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>) };
t_2 = a0.f_9.clone();
t_3 = v_0.f_1.clone();
t_4 = k_std_map_get_da988c1c_u(t_1, t_2, t_3);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_7596ef2f::C0 => {
r_33 = Tstd_Option_c8e7db2b { v: Arc::new(__nm_Tstd_Option_c8e7db2b::C0) };
}
__nm_Tstd_Option_7596ef2f::C1(__f0) => {
v_5 = __f0.clone();
t_6 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_7 = v_5.f_3.clone();
t_8 = k_std_map_get_ab55f9eb_u(t_6, t_7, a2);
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Option_52fe7aae::C0 => {
r_32 = Tstd_Option_c8e7db2b { v: Arc::new(__nm_Tstd_Option_c8e7db2b::C0) };
}
__nm_Tstd_Option_52fe7aae::C1(__f0) => {
v_9 = __f0.clone();
t_10 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_11 = a0.f_8.clone();
t_12 = v_9.f_0.clone();
t_13 = k_std_map_get_44a7418e_u(t_10, t_11, t_12);
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstd_Option_deb6976a::C0 => {
r_31 = Tstd_Option_c8e7db2b { v: Arc::new(__nm_Tstd_Option_c8e7db2b::C0) };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_14 = __f0.clone();
t_15 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_16 = a0.f_1.clone();
t_17 = v_14.f_1.clone();
t_18 = k_std_map_get_72d7be2b_u(t_15, t_16, t_17);
{ let __nm_s = t_18;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_30 = Tstd_Option_c8e7db2b { v: Arc::new(__nm_Tstd_Option_c8e7db2b::C0) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_19 = __f0.clone();
t_20 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_21 = v_19.f_2.clone();
t_22 = k_std_map_keys_76c50f89(t_21);
t_24 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<str> { k_strata_kernel_ui_row_fields_25a87092_u_l_23(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<str>>) };
t_25 = Arc::new(Vec::<Arc<str>>::new());
t_26 = 0u64;
t_27 = (t_22.len() as u64);
'l_L_28: loop {
__nm_tick("strata.kernel.ui.row_fields");
if ((((t_26) >= (t_27)) as u8)) != 0 {
break 'l_L_28;
} else {
}
{ let __v = (&*(t_24.clone()))(t_22[__nm_ix(t_26)].clone()); __nm_push("strata.kernel.ui.row_fields", &mut t_25, __v); }
t_26 = (t_26).wrapping_add(1u64);
}
t_29 = k_std_set_of_array_7ceb5b19_u(t_20, t_25);
r_30 = Tstd_Option_c8e7db2b { v: Arc::new(__nm_Tstd_Option_c8e7db2b::C1(t_29)) };
}
_ => {
__nm_trap();
}
}
}
r_31 = r_30;
}
_ => {
__nm_trap();
}
}
}
r_32 = r_31;
}
_ => {
__nm_trap();
}
}
}
r_33 = r_32;
}
_ => {
__nm_trap();
}
}
}
r_34 = r_33;
}
_ => {
__nm_trap();
}
}
}
return r_34;
}

pub fn k_strata_kernel_ui_row_fields_25a87092_u_l_23(mut a0: Tstrata_types_FieldId) -> Arc<str> {
return a0.f_0.clone();
}

pub fn k_strata_kernel_ui_screen_problems_05cc8810_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<str>, mut a2: Tstrata_types_UiScreen, mut a3: Tstd_Map_f7883c28, mut a4: Arc<Vec<Arc<str>>>) -> Tstd_Tuple2_eea98499 {
let mut x_0: Arc<str> = Arc::<str>::from("");
let mut x_1: Arc<str> = Arc::<str>::from("");
let mut x_2: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut x_3: Arc<str> = Arc::<str>::from("");
let mut x_4: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_5: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_6: Tstrata_types_Result_e190b6db = Tstrata_types_Result_e190b6db::__nm_zero();
let mut v_7: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut r_11: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_12: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut x_14: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_15: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut x_16: Tstd_Map_f7883c28 = Tstd_Map_f7883c28::__nm_zero();
let mut v_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut r_23: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_24: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_25: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>);
let mut t_26: Tstd_Option_7596ef2f = Tstd_Option_7596ef2f::__nm_zero();
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut v_31: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut x_32: Arc<str> = Arc::<str>::from("");
let mut t_33: u8 = 0u8;
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut r_41: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_42: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_43: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_44: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut r_48: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_49: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_50: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: u64 = 0u64;
let mut t_53: u64 = 0u64;
let mut t_55: u8 = 0u8;
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut r_60: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_61: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
x_0 = __nm_cat(&*(Arc::<str>::from("screen ")), &*(a1.clone()));
x_1 = a2.f_0.clone();
x_2 = a2.f_1.clone();
x_3 = a2.f_2.clone();
x_4 = a2.f_5.clone();
x_5 = a0.f_9.clone();
t_6 = k_strata_kernel_ui_route_params_e24cc4b6(x_1.clone());
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e190b6db::C0(__f0) => {
v_7 = __f0.clone();
r_11 = a4;
}
__nm_Tstrata_types_Result_e190b6db::C1(__f0) => {
v_8 = __f0.clone();
t_9 = __nm_cat(&*(x_0.clone()), &*(Arc::<str>::from(": ")));
t_10 = __nm_cat(&*(t_9), &*(v_8));
r_11 = { let mut __t = a4; let __v = t_10; __nm_push("strata.kernel.ui.screen_problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_12 = r_11;
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
x_14 = k_std_map_get_463cc6c6_u(t_13, a3.clone(), x_1.clone());
t_15 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
x_16 = k_std_map_insert_4382fd7b_u(t_15, a3, x_1.clone(), a1);
{ let __nm_s = x_14;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_23 = x_12;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_17 = __f0.clone();
t_18 = __nm_cat(&*(x_0.clone()), &*(Arc::<str>::from(": answers ")));
t_19 = __nm_cat(&*(t_18), &*(x_1.clone()));
t_20 = __nm_cat(&*(t_19), &*(Arc::<str>::from(", which screen ")));
t_21 = __nm_cat(&*(t_20), &*(v_17));
t_22 = __nm_cat(&*(t_21), &*(Arc::<str>::from(" answers too")));
r_23 = { let mut __t = x_12; let __v = t_22; __nm_push("strata.kernel.ui.screen_problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_24 = r_23;
t_25 = { (Arc::new(move |_a0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { k_strata_types_ViewId_cmp_1ee8baad(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>) };
t_26 = k_std_map_get_da988c1c_u(t_25, x_5, x_2.clone());
{ let __nm_s = t_26;
match &*__nm_s.v {
__nm_Tstd_Option_7596ef2f::C0 => {
t_27 = __nm_cat(&*(x_0.clone()), &*(Arc::<str>::from(": shows view ")));
t_28 = x_2.f_0.clone();
t_29 = __nm_cat(&*(t_27), &*(t_28));
t_30 = __nm_cat(&*(t_29), &*(Arc::<str>::from(", which the tenant does not define")));
r_42 = { let mut __t = x_24; let __v = t_30; __nm_push("strata.kernel.ui.screen_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_7596ef2f::C1(__f0) => {
v_31 = __f0.clone();
x_32 = v_31.f_1.clone();
t_33 = __nm_seq(&*(x_32.clone()), &*(x_1.clone()));
if (t_33) != 0 {
r_41 = x_24;
} else {
t_34 = __nm_cat(&*(x_0.clone()), &*(Arc::<str>::from(": answers ")));
t_35 = __nm_cat(&*(t_34), &*(x_1));
t_36 = __nm_cat(&*(t_35), &*(Arc::<str>::from(", but its view ")));
t_37 = x_2.f_0.clone();
t_38 = __nm_cat(&*(t_36), &*(t_37));
t_39 = __nm_cat(&*(t_38), &*(Arc::<str>::from(" answers ")));
t_40 = __nm_cat(&*(t_39), &*(x_32));
r_41 = { let mut __t = x_24; let __v = t_40; __nm_push("strata.kernel.ui.screen_problems", &mut __t, __v); __t };
}
r_42 = r_41;
}
_ => {
__nm_trap();
}
}
}
x_43 = r_42;
t_44 = k_strata_kernel_ui_line_problem_49f582c0_u(x_3, 1u8);
{ let __nm_s = t_44;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_48 = x_43;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_45 = __f0.clone();
t_46 = __nm_cat(&*(x_0.clone()), &*(Arc::<str>::from(": its title ")));
t_47 = __nm_cat(&*(t_46), &*(v_45));
r_48 = { let mut __t = x_43; let __v = t_47; __nm_push("strata.kernel.ui.screen_problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_49 = r_48;
t_50 = x_49;
t_52 = 0u64;
t_53 = (x_4.len() as u64);
'l_L_54: loop {
__nm_tick("strata.kernel.ui.screen_problems");
if ((((t_52) >= (t_53)) as u8)) != 0 {
break 'l_L_54;
} else {
}
t_51 = x_4[__nm_ix(t_52)].clone();
t_55 = k_strata_kernel_ui_is_name_a843a340(t_51.clone());
if (t_55) != 0 {
r_60 = t_50;
} else {
t_56 = __nm_cat(&*(x_0.clone()), &*(Arc::<str>::from(": the query parameter ")));
t_57 = k_strata_kernel_debug_str_366768f8(t_51);
t_58 = __nm_cat(&*(t_56), &*(t_57));
t_59 = __nm_cat(&*(t_58), &*(Arc::<str>::from(" is not a name")));
r_60 = { let mut __t = t_50; let __v = t_59; __nm_push("strata.kernel.ui.screen_problems", &mut __t, __v); __t };
}
t_50 = r_60;
t_52 = (t_52).wrapping_add(1u64);
}
x_61 = t_50;
return Tstd_Tuple2_eea98499 { f_0: x_16, f_1: x_61 };
}

pub fn k_strata_kernel_ui_screens_d67afed6(mut a0: Tstrata_types_TenantSchema) -> Tstd_Map_2c3f6fe4 {
let mut t_0: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_2c3f6fe4 = Tstd_Map_2c3f6fe4::__nm_zero();
let mut t_2: Tstd_Map_2c3f6fe4 = Tstd_Map_2c3f6fe4::__nm_zero();
let mut t_3: Tstd_Tuple2_8c469107 = Tstd_Tuple2_8c469107::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_8: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut v_11: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut v_12: Tstrata_types_UiAction = Tstrata_types_UiAction::__nm_zero();
let mut v_13: Tstrata_types_UiLiveBinding = Tstrata_types_UiLiveBinding::__nm_zero();
let mut v_14: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut v_15: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut r_16: Tstd_Map_2c3f6fe4 = Tstd_Map_2c3f6fe4::__nm_zero();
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
t_7 = t_3.f_1.clone();
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstrata_types_UiElement::C0(__f0) => {
v_8 = __f0.clone();
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = t_3.f_0.clone();
r_16 = k_std_map_insert_b7f161c6_u(t_9, t_2, t_10, v_8);
}
__nm_Tstrata_types_UiElement::C1(__f0) => {
v_11 = __f0.clone();
r_16 = t_2;
}
__nm_Tstrata_types_UiElement::C2(__f0) => {
v_12 = __f0.clone();
r_16 = t_2;
}
__nm_Tstrata_types_UiElement::C3(__f0) => {
v_13 = __f0.clone();
r_16 = t_2;
}
__nm_Tstrata_types_UiElement::C4(__f0) => {
v_14 = __f0.clone();
r_16 = t_2;
}
__nm_Tstrata_types_UiElement::C5(__f0) => {
v_15 = __f0.clone();
r_16 = t_2;
}
_ => {
__nm_trap();
}
}
}
t_2 = r_16;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

